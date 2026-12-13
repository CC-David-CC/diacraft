//! The move locks: where a move a person asks for meets `LockMoveX` and `LockMoveY` (owner ruling, 2026-11-30: "DiaCraft honours LockMoveX and LockMoveY
//! everywhere ... A drag, the arrow keys, Size & Position and shape.move do not move a locked shape on its locked axis, and they say so in words. A locked member inside a
//! group still moves with its group"; `docs/editing-commands.md`).
//!
//! This is the one place the rule is: every move a person asks for goes through [`MoveLock::hold`] for each shape it names.
//!
//! * **Which moves.** The moves of the shapes a person names: `shape.move` (a drag in the window, the arrow keys, a program's call), `shape.place` (the X and Y of
//!   Size & Position) and `shape.align`. What else changes a shape's place is no move of the person's and reads no lock: a connector's end that follows the shape it is
//!   glued to, a shape held to a guide that moves, the layouts (the org chart's, Auto Space, Move off Page Breaks, a container's list), a drop and its snap, a paste,
//!   a resize and a turn, and a write in the ShapeSheet (a lock does not bar the ShapeSheet).
//! * **Which axis.** `LockMoveX` holds the shape's `PinX` and `LockMoveY` its `PinY`, or the x and the y of the ends of a one-dimensional shape: the axes of the frame its
//!   pin is in, which is the page's for a shape at the top of the page and for a member of a group that is not turned or flipped, and the group's for a member of one that
//!   is. The other axis moves as asked. A cell an axis holds is **not written**, so a formula in it stays.
//! * **When a lock is on.** When its value is not 0: the value its formula works out to, on the shape or inherited from its master or a style, any number but 0.
//! * **What follows.** Only the shapes named are held. A group's members are not moved by the group's move (their pins are in its frame), so **a locked member goes with
//!   its group**; a shape that follows one named (a member of a container, a callout) follows the distance the shape named went, which its lock may have shortened, and
//!   is not held by its own lock (the project rule, which the ruling's group rule settles).
//! * **The answer.** The shapes a lock held on an axis the move asked for are listed, with words that say why ([`held_words`]); a move that every lock held to nothing is
//!   no undo step and still says why.

use std::collections::HashMap;

use diacraft_doc::{Document, ShapeRef, SheetRef};
use diacraft_sort::SharedSort as _;

use super::Problem;
use super::read::Reader;
use super::route::P;
use super::scan;
use crate::snap::{Axis, SnapMark};

/// Which axes of a shape's own move its locks hold: `LockMoveX` and `LockMoveY`, on when their value is not 0.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MoveLock {
    /// `LockMoveX`: left and right.
    pub x: bool,
    /// `LockMoveY`: up and down.
    pub y: bool,
}

impl MoveLock {
    /// No lock.
    pub const NONE: MoveLock = MoveLock { x: false, y: false };

    /// The locks of the shape `sheet` as they work out now (its own cells, its master's, its styles').
    pub(crate) fn of(reader: &Reader<'_>, sheet: &SheetRef) -> MoveLock {
        let on = |cell: &str| reader.number(sheet, cell) != 0.0;
        MoveLock { x: on("LockMoveX"), y: on("LockMoveY") }
    }

    /// Whether either axis is held.
    pub fn any(self) -> bool {
        self.x || self.y
    }

    /// The distance `d` of the shape's own move (in the frame of its parent, the frame its cells are in) with each axis this lock holds taken out → what is left of it,
    /// and the axes on which the lock took out more than nothing (an axis the move did not ask for is not said to be held).
    pub fn hold(self, d: P) -> (P, MoveLock) {
        let kept = (if self.x { 0.0 } else { d.0 }, if self.y { 0.0 } else { d.1 });
        (kept, MoveLock { x: self.x && d.0 != 0.0, y: self.y && d.1 != 0.0 })
    }

    /// The words for the axes: "left and right", "up and down", or "in any direction".
    fn words(self) -> &'static str {
        match (self.x, self.y) {
            (true, false) => "left and right",
            (false, true) => "up and down",
            _ => "in any direction",
        }
    }
}

/// A shape a move named that its locks held on an axis the move asked for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Held {
    pub id: u32,
    /// The name the shape is shown by (its name, else `Sheet.<ID>`).
    pub name: String,
    /// The axes its locks held.
    pub axes: MoveLock,
    /// Whether it did not move at all.
    pub stayed: bool,
}

impl Held {
    /// The words for one shape held: "Sheet.4 is locked against moving left and right, so it moved up or down only".
    fn words(&self) -> String {
        let tail = match (self.stayed, self.axes.x, self.axes.y) {
            (true, ..) | (false, true, true) => "so it was left where it was",
            (false, true, false) => "so it moved up or down only",
            (false, false, _) => "so it moved left or right only",
        };
        format!("{} is locked against moving {}, {tail}", self.name, self.axes.words())
    }
}

/// The most characters of a shape's name the words hold.
const NAME_CHARS: usize = 64;

/// The name a shape is shown by in the words: its name, else its universal name, else `Sheet.<ID>`, cut to [`NAME_CHARS`].
pub(crate) fn shown_name(doc: &Document, at: &ShapeRef, id: u32) -> String {
    let shape = doc.shape(at);
    let named = shape.and_then(|s| s.name.as_deref().filter(|n| !n.is_empty()).or_else(|| s.name_u.as_deref().filter(|n| !n.is_empty())));
    named.map_or_else(|| format!("Sheet.{id}"), |name| name.chars().take(NAME_CHARS).collect())
}

/// Holds a person's move of the shapes named: `paths` are the shapes, each with where it is and the distance it is to go on the page, and each distance
/// becomes what is left of it once the shape's locks have held their axes (carried into the frame of the shape's parent and back, for a member of a group). → the locks of
/// each shape, in the order of `paths` (for the writes, which leave the cells of a held axis alone), and the shapes held, with their names.
pub(crate) fn hold_named(doc: &Document, paths: &mut [(u32, ShapeRef, P)]) -> (Vec<MoveLock>, Vec<Held>) {
    let reader = Reader::new(doc);
    let mut locks = Vec::with_capacity(paths.len());
    let mut held = Vec::new();
    for (id, at, d) in paths.iter_mut() {
        let lock = MoveLock::of(&reader, &SheetRef::Shape(at.clone()));
        locks.push(lock);
        let Some((left, axes, stayed)) = held_distance(&reader, at, lock, *d) else { continue };
        *d = left;
        held.push(Held { id: *id, name: shown_name(doc, at, *id), axes, stayed });
    }
    (locks, held)
}

/// What the locks `lock` of the shape at `at` leave of a distance `d` on the page: the distance, the axes on which a lock took out more than nothing, and whether nothing is left.
/// `None` when the locks take nothing out of it.
fn held_distance(reader: &Reader<'_>, at: &ShapeRef, lock: MoveLock, d: P) -> Option<(P, MoveLock, bool)> {
    if !lock.any() {
        return None;
    }
    // The distance in the frame the shape's cells are in: the page's for a shape at the top of the page, and exactly so (no turn to carry it through).
    let top = at.path.len() <= 1;
    let own = if top { d } else { reader.vector_from_page(at, d) };
    let (kept, axes) = lock.hold(own);
    if !axes.any() {
        return None;
    }
    let left = if top { kept } else { reader.parent_vector_to_page(at, kept) };
    Some((left, axes, kept == (0.0, 0.0)))
}

/// Where a drag puts each shape it moves: the rule of [`hold_named`], read once for a drag and then asked at each distance of the pointer, so
/// that the window's ghost is where the release puts the shape. A shape with no lock goes where the pointer does.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DragHolds {
    /// For each shape a lock holds: where a distance of one along x, and of one along y, on the page takes it (the rule is linear).
    held: HashMap<u32, [P; 2]>,
    /// Whether every shape the drag moves is held all along x (and y): no ghost moves on that axis.
    all: (bool, bool),
}

impl DragHolds {
    /// How far the shape `id` goes when the pointer has gone `delta` (on the page).
    pub fn gone(&self, id: u32, delta: P) -> P {
        match self.held.get(&id) {
            Some([x, y]) => (x.0 * delta.0 + y.0 * delta.1, x.1 * delta.0 + y.1 * delta.1),
            None => delta,
        }
    }

    /// The shapes a lock holds in a drag that has gone `delta` (on the page), each with how far it goes, in the order of their `ID`s, at most [`MAX_LISTED`]: the shapes whose
    /// ghost is not where the pointer is. A shape with a lock on an axis the drag does not go along is not held by it, and is not listed.
    pub fn locked(&self, delta: P) -> Vec<(u32, P)> {
        let mut out: Vec<(u32, P)> = self.held.keys().map(|id| (*id, self.gone(*id, delta))).filter(|(_, went)| *went != delta).collect();
        out.shared_sort_by_key(|(id, _)| *id);
        out.truncate(MAX_LISTED);
        out
    }

    /// The marks of a snap that the ghosts of the drag still bear out: not a line or a gap of an axis that no ghost moves on, and no mark at all when none moves.
    pub fn marks(&self, mut marks: Vec<SnapMark>) -> Vec<SnapMark> {
        let (x, y) = self.all;
        if x || y {
            marks.retain(|mark| match mark {
                SnapMark::Line { axis, normal: None, .. } | SnapMark::Gap { axis, normal: None, .. } => !if *axis == Axis::X { x } else { y },
                _ => !(x && y),
            });
        }
        marks
    }
}

/// The most shapes [`DragHolds::locked`] lists.
pub const MAX_LISTED: usize = 512;

/// The [`DragHolds`] of the shapes `ids` of `page` that a drag moves (a copy-drag takes no lock: its copies are new shapes).
pub fn drag_holds(doc: &Document, page: u32, ids: &[u32]) -> Result<DragHolds, Problem> {
    let mut out = DragHolds::default();
    if ids.is_empty() {
        return Ok(out);
    }
    let named = scan::Named::of(doc, page, ids.iter().copied())?;
    let reader = Reader::new(doc);
    let (mut found, mut all) = (false, (true, true));
    for id in ids {
        let Some(at) = named.get(*id) else { continue };
        found = true;
        let lock = MoveLock::of(&reader, &SheetRef::Shape(at.clone()));
        let image = |d: P| held_distance(&reader, at, lock, d).map_or(d, |(left, ..)| left);
        let (x, y) = (image((1.0, 0.0)), image((0.0, 1.0)));
        all = (all.0 && x == (0.0, 0.0), all.1 && y == (0.0, 0.0));
        if lock.any() {
            out.held.insert(*id, [x, y]);
        }
    }
    out.all = (found && all.0, found && all.1);
    Ok(out)
}

/// One shape held, for a caller that plans its own writes (`shape.place`): its name read here.
pub(crate) fn held_one(doc: &Document, at: &ShapeRef, id: u32, axes: MoveLock, stayed: bool) -> Held {
    Held { id, name: shown_name(doc, at, id), axes, stayed }
}

/// The words of a move's answer for the shapes its locks held: one shape by its name, its axes and what it did; several, up to five named with their axes,
/// and how many more. `None` when none was held.
pub fn held_words(held: &[Held]) -> Option<String> {
    const NAMED: usize = 5;
    match held {
        [] => None,
        [one] => Some(one.words()),
        _ => {
            let named: Vec<String> = held.iter().take(NAMED).map(|h| format!("{} ({})", h.name, h.axes.words())).collect();
            let more = held.len().saturating_sub(NAMED);
            let tail = if more > 0 { format!(", and {more} more") } else { String::new() };
            Some(format!(
                "{} shapes are locked against moving, so each moved only along an axis it is free on, or was left where it was: {}{tail}",
                held.len(),
                named.join(", ")
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    const BOTH: MoveLock = MoveLock { x: true, y: true };
    const X: MoveLock = MoveLock { x: true, y: false };
    const Y: MoveLock = MoveLock { x: false, y: true };

    /// A lock takes its axis out of the distance, and says it held only an axis the move asked for.
    #[test]
    fn a_lock_takes_out_its_axis_and_says_so_only_where_the_move_asked_for_it() {
        assert_eq!(MoveLock::NONE.hold((1.0, 2.0)), ((1.0, 2.0), MoveLock::NONE));
        assert_eq!(X.hold((1.0, 2.0)), ((0.0, 2.0), X));
        assert_eq!(Y.hold((1.0, 2.0)), ((1.0, 0.0), Y));
        assert_eq!(BOTH.hold((1.0, 2.0)), ((0.0, 0.0), BOTH));
        assert_eq!(X.hold((0.0, 2.0)), ((0.0, 2.0), MoveLock::NONE), "an arrow up is not held by LockMoveX");
        assert_eq!(BOTH.hold((-3.0, 0.0)), ((0.0, 0.0), X));
    }

    /// The words name the shape, the axes and what it did; several shapes are named five at most and the rest counted.
    #[test]
    fn the_words_name_the_shape_its_axes_and_what_it_did() {
        let one = |axes, stayed| held_words(&[Held { id: 4, name: "Sheet.4".to_owned(), axes, stayed }]).unwrap();
        assert_eq!(one(X, false), "Sheet.4 is locked against moving left and right, so it moved up or down only");
        assert_eq!(one(Y, false), "Sheet.4 is locked against moving up and down, so it moved left or right only");
        assert_eq!(one(X, true), "Sheet.4 is locked against moving left and right, so it was left where it was");
        assert_eq!(one(BOTH, true), "Sheet.4 is locked against moving in any direction, so it was left where it was");
        assert_eq!(held_words(&[]), None);
        let many: Vec<Held> = (1..=7).map(|id| Held { id, name: format!("Sheet.{id}"), axes: X, stayed: true }).collect();
        let words = held_words(&many).unwrap();
        assert!(words.starts_with("7 shapes are locked against moving"), "{words}");
        assert!(words.contains("Sheet.5 (left and right), and 2 more") && !words.contains("Sheet.6"), "{words}");
    }
}
