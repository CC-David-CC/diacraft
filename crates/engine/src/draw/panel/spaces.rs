//! **Which part is in which space**, and what an edit does to that.
//!
//! **The truth is the cells.** Nothing keeps a list: a part is in a space when its pin is aimed at it ([`enclosure::aim`]), it is not marked with a conflict, and no part before it in the
//! page's order is there. A space a part left is therefore free.
//!
//! **After an edit** of a page, in the edit's own undo step:
//! 1. A part that was in a space of an enclosure the edit moved, and that the edit did not move, moves with it by the same distance. An enclosure that is resized or deleted
//!    carries nothing.
//! 2. The parts that stood in a space before the edit and still do keep it, first and in the page's order. Then the others that are aimed at a space take theirs one after another, from the
//!    back of the page to the front (the order for a paste): the place it is aimed at when it is free, else the nearest free place of the same enclosure ([`nearest`]), else none,
//!    and then the part stays where it was put with `User.Conflict` 1. A part marked so before, which the edit did not move, stays marked until it is moved onto a free space.
//! 3. A part in a space is put on its middle; a part aimed at none, and one whose enclosure is gone, is in none and is not marked.
//!
//! A part whose pin a `GUARD` protects is never moved: it holds the space it is aimed at when that is free, and is marked when it is not.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{CellAddr, CellEdit, CellName, CellWrite, Document, Owner, RowKey, SheetRef, Value, WriteOrigin};

use super::enclosure::{Budget, PageParts, Part, Place, Word, aim, read_page, same_point};
use super::nearest::nearest_free;
use super::{Edits, listed};
use crate::draw::read::Reader;
use crate::draw::route::P;
use crate::draw::settle::{settle, settle_cells};
use crate::draw::shapes::move_each;
use crate::draw::{Problem, require_shape, shape_mut};

/// The enclosure and place a part is in or aimed at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Standing {
    pub grid: u32,
    pub place: Place,
}

/// The parts in the spaces of one page.
#[derive(Clone, Debug, Default)]
pub(super) struct Seats {
    /// By part `ID`, where it is.
    pub of: HashMap<u32, Standing>,
    /// By enclosure and space, the part in it.
    pub taken: HashMap<(u32, u32), u32>,
}

impl Seats {
    fn free(&self, grid: u32, place: Place) -> bool {
        place.spaces().all(|space| !self.taken.contains_key(&(grid, space)))
    }

    fn claim(&mut self, part: u32, at: Standing) {
        for space in at.place.spaces() {
            self.taken.insert((at.grid, space), part);
        }
        self.of.insert(part, at);
    }
}

/// The place a part is aimed at on its page: none for a part that takes no space, that is turned or has no pin, or whose pin is near no space.
pub(super) fn aimed(page: &PageParts, part: &Part) -> Option<Standing> {
    if !part.word.takes_a_space() || part.turned {
        return None;
    }
    let (index, place) = aim(&page.grids, part.pin?, part.word.is_double())?;
    Some(Standing { grid: page.grids.get(index)?.id, place })
}

/// The parts of a page that are in a space as the drawing stands: each in the page's order that is not marked takes the place it is aimed at, when it is free.
pub(super) fn standing(page: &PageParts) -> Seats {
    let mut seats = Seats::default();
    for part in page.parts.iter().filter(|part| !part.conflict) {
        if let Some(at) = aimed(page, part)
            && seats.free(at.grid, at.place)
        {
            seats.claim(part.id, at);
        }
    }
    seats
}

/// What the edit does to one part.
#[derive(Clone, Copy, Debug)]
enum Fate {
    /// It stood in this place before the edit and has not moved from it.
    Settled(Standing),
    /// It is put on this place: new, moved, pasted, or sharing a space with an earlier part.
    Arrived(Standing),
    /// Marked before, not moved: it stays marked.
    Marked,
    /// Aimed at no space.
    Loose,
}

/// Whether the part stands to its enclosure as it did: the same word, no new turn, the same place aimed at, and the same distance from the enclosure's corner.
fn unmoved(old: &PageParts, now: &PageParts, was: &Part, part: &Part, at: Standing) -> bool {
    let (Some(old_pin), Some(pin)) = (was.pin, part.pin) else { return false };
    let (Some(old_grid), Some(grid)) = (old.grid(at.grid), now.grid(at.grid)) else { return false };
    was.word == part.word
        && was.turned == part.turned
        && aimed(old, was) == Some(at)
        && same_point((old_pin.0 - old_grid.left, old_pin.1 - old_grid.bottom), (pin.0 - grid.left, pin.1 - grid.bottom))
}

/// The distance the enclosures the edit moved carry the parts of `old` by that it did not move itself.
fn carried(old: &PageParts, old_seats: &Seats, now: &PageParts) -> Vec<(u32, P)> {
    let before: HashMap<u32, &Part> = old.parts.iter().map(|p| (p.id, p)).collect();
    let mut moved: HashMap<u32, P> = HashMap::new();
    for grid in &now.grids {
        let Some(was) = old.grid(grid.id) else { continue };
        // A box that is another size was resized, not moved.
        if was.spaces != grid.spaces || !same_point((was.width, was.height), (grid.width, grid.height)) {
            continue;
        }
        let by = (grid.left - was.left, grid.bottom - was.bottom);
        if !same_point(by, (0.0, 0.0)) {
            moved.insert(grid.id, by);
        }
    }
    if moved.is_empty() {
        return Vec::new();
    }
    now.parts
        .iter()
        .filter(|part| !part.held)
        .filter_map(|part| {
            let by = *moved.get(&old_seats.of.get(&part.id)?.grid)?;
            let was = before.get(&part.id)?;
            let still = was.word == part.word && same_point(was.pin?, part.pin?);
            still.then_some((part.id, by))
        })
        .collect()
}

/// The words a part is named by in a notice: its circuit, "a filler" or "a breaker with no name".
fn named(part: Option<&Part>) -> &str {
    match part {
        Some(part) if part.word == Word::Filler => "a filler",
        Some(part) if !part.circuit.is_empty() => &part.circuit,
        _ => "a breaker with no name",
    }
}

fn noun(word: Word) -> &'static str {
    if word == Word::Filler { "filler" } else { "breaker" }
}

/// "space 5" or "spaces 5 and 7".
fn spaces_of(place: Place) -> String {
    let spaces: Vec<u32> = place.spaces().collect();
    format!("{} {}", if spaces.len() == 1 { "space" } else { "spaces" }, listed(&spaces))
}

/// What the rules decide for the parts of a page, before anything is written.
#[derive(Debug, Default)]
struct Plan {
    /// Parts to be on a place.
    seated: Vec<(u32, Standing)>,
    /// Parts to be marked.
    marked: Vec<u32>,
    notes: Vec<String>,
}

fn plan(old: &PageParts, old_seats: &Seats, now: &PageParts) -> Plan {
    let before: HashMap<u32, &Part> = old.parts.iter().map(|p| (p.id, p)).collect();
    let by_id: HashMap<u32, &Part> = now.parts.iter().map(|p| (p.id, p)).collect();
    let mut fates: Vec<(&Part, Fate)> = now
        .parts
        .iter()
        .filter(|part| part.word.takes_a_space())
        .map(|part| {
            let Some(at) = aimed(now, part) else { return (part, Fate::Loose) };
            let still = before.get(&part.id).filter(|was| unmoved(old, now, was, part, at));
            let fate = match still {
                Some(_) if old_seats.of.get(&part.id) == Some(&at) && !part.conflict => Fate::Settled(at),
                Some(was) if was.conflict && part.conflict => Fate::Marked,
                _ => Fate::Arrived(at),
            };
            (part, fate)
        })
        .collect();
    let mut plan = Plan::default();
    let mut seats = Seats::default();
    // The parts that were there keep their spaces; of two that share one, the first in the page's order.
    for (part, fate) in &mut fates {
        if let Fate::Settled(at) = *fate {
            if seats.free(at.grid, at.place) {
                seats.claim(part.id, at);
                plan.seated.push((part.id, at));
            } else {
                *fate = Fate::Arrived(at);
            }
        }
    }
    for (part, fate) in &fates {
        match *fate {
            Fate::Arrived(at) => {
                if seats.free(at.grid, at.place) {
                    seats.claim(part.id, at);
                    plan.seated.push((part.id, at));
                    continue;
                }
                let taken = at.place.spaces().find_map(|space| seats.taken.get(&(at.grid, space)).map(|holder| (space, *holder)));
                let Some((space, holder)) = taken else { continue };
                let held_by = format!("Space {space} is taken by {}", named(by_id.get(&holder).copied()));
                let nearest = now
                    .grid(at.grid)
                    .zip(part.pin)
                    .filter(|_| !part.held)
                    .and_then(|(grid, pin)| nearest_free(grid, pin, part.word.is_double(), |place| seats.free(at.grid, place)));
                match nearest {
                    Some(place) => {
                        let to = Standing { grid: at.grid, place };
                        let verb = if old_seats.of.get(&part.id) == Some(&to) { "stayed in" } else { "went to" };
                        plan.notes.push(format!("{held_by}. The {} {verb} {}.", noun(part.word), spaces_of(place)));
                        seats.claim(part.id, to);
                        plan.seated.push((part.id, to));
                    }
                    None => {
                        plan.notes.push(format!("{held_by}, and no other space is free for this {}.", noun(part.word)));
                        plan.marked.push(part.id);
                    }
                }
            }
            Fate::Marked => plan.marked.push(part.id),
            Fate::Settled(_) | Fate::Loose => {}
        }
    }
    plan
}

/// Gives the parts of `ids` the pin cells they had in `before`: a part that a rule puts back where it was holds the cells it held, so that the drawing is as it was.
fn put_back(doc: &mut Document, before: &Document, page: u32, ids: &[u32]) -> Result<(), Problem> {
    let was = doc.clone();
    for id in ids {
        let Some(old) = before.find_shape(Owner::Page(page), *id).and_then(|at| before.shape(&at)) else { continue };
        let cells: Vec<_> =
            ["PinX", "PinY"].into_iter().map(|name| (CellAddr::direct(name), old.sheet.cells.get(&CellName::new(name)).cloned())).collect();
        let at = require_shape(doc, page, *id)?;
        let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the shape went away"))?;
        let sheet = Arc::make_mut(&mut shape.sheet);
        for (addr, cell) in cells {
            match cell {
                Some(cell) => {
                    sheet.set_cell(&addr, cell)?;
                }
                None => {
                    sheet.remove_cell(&addr);
                }
            }
        }
    }
    settle(doc, &was, page, ids, &[])
}

/// Puts the seated parts of the plan on the middles of their places and marks the marked ones.
fn apply(doc: &mut Document, before: &Document, page: u32, old: &PageParts, now: &PageParts, plan: &Plan, edits: &mut Edits) -> Result<(), Problem> {
    let before_parts: HashMap<u32, &Part> = old.parts.iter().map(|p| (p.id, p)).collect();
    let by_id: HashMap<u32, &Part> = now.parts.iter().map(|p| (p.id, p)).collect();
    let mut moves: Vec<(u32, P)> = Vec::new();
    let mut back: Vec<u32> = Vec::new();
    for (id, at) in &plan.seated {
        let Some(part) = by_id.get(id).filter(|part| !part.held) else { continue };
        let Some((grid, pin)) = now.grid(at.grid).zip(part.pin) else { continue };
        let centre = grid.centre(at.place);
        if same_point(pin, centre) || !edits.allow(2) {
            continue;
        }
        if before_parts.get(id).is_some_and(|was| was.pin.is_some_and(|old_pin| same_point(old_pin, centre))) {
            back.push(*id);
        } else {
            moves.push((*id, (centre.0 - pin.0, centre.1 - pin.1)));
        }
    }
    if !moves.is_empty() {
        move_each(doc, page, &moves)?;
    }
    if !back.is_empty() {
        put_back(doc, before, page, &back)?;
        edits.put_back = true;
    }
    let marked: std::collections::HashSet<u32> = plan.marked.iter().copied().collect();
    let mut writes: Vec<(SheetRef, CellWrite)> = Vec::new();
    for part in now.parts.iter().filter(|part| part.word.takes_a_space()) {
        let mark = marked.contains(&part.id);
        if mark == part.conflict || !edits.allow(1) {
            continue;
        }
        let at = require_shape(doc, page, part.id)?;
        let addr = CellAddr::in_row("User", None, RowKey::name("Conflict"), "Value");
        let edit = CellEdit::Value(Value::from_text(if mark { "1" } else { "0" }));
        writes.push((SheetRef::Shape(at), CellWrite { addr, edit, origin: WriteOrigin::AutomationForce }));
    }
    if !writes.is_empty() {
        let changed: Vec<(SheetRef, CellAddr)> = writes.iter().map(|(sheet, write)| (sheet.clone(), write.addr.clone())).collect();
        doc.write_batch(writes)?;
        settle_cells(doc, page, changed)?;
    }
    Ok(())
}

/// The rules of the spaces for page `page` after an edit of it, `before` the drawing as the edit found it. `old_budget` and `budget` are the limits of the edit's reading of the two.
pub(super) fn follow_page(
    after: &mut Document,
    before: &Document,
    page: u32,
    old_budget: &mut Budget,
    budget: &mut Budget,
    edits: &mut Edits,
) -> Result<(), Problem> {
    let old = read_page(&Reader::new(before), before, page, old_budget);
    let old_seats = standing(&old);
    let mut rest = *budget;
    let mut now = read_page(&Reader::new(after), after, page, &mut rest);
    let moves = carried(&old, &old_seats, &now);
    if !moves.is_empty() && edits.allow(moves.len().saturating_mul(2)) {
        move_each(after, page, &moves)?;
        rest = *budget;
        now = read_page(&Reader::new(after), after, page, &mut rest);
    }
    *budget = rest;
    let plan = plan(&old, &old_seats, &now);
    apply(after, before, page, &old, &now, &plan, edits)?;
    edits.notes.extend(plan.notes);
    Ok(())
}
