//! Allow Themes: the Quick Styles menu's check item, which keeps a theme off the shapes selected.
//!
//! * **Clearing it** ([`set_allowed`] with `allow` false) **pins** each shape named to the theme it shows and locks it, and writes nothing else, so that the shape looks as it did and a
//!   later theme, variant or colour set leaves it (the planner of `apply.rs` passes over a shape whose matching lock is set). On the shape itself, as plain
//!   values with no formula: **1** in the six locks ([`LOCKS`]: `LockThemeColors`, `LockThemeEffects`, `LockThemeConnectors`, `LockThemeFonts`, `LockThemeIndex` and `LockVariation`), and in the
//!   seven cells that select a theme (`apply::SELECTORS`) **what the shape reads now** (the number its own cells and styles give, or, where those say "the page's" (65534), the nearest
//!   enclosing group's, as `calc` reads them, else the page's; 0 where none says one). A shape that shows a custom colour set keeps the formula that names the set's master in its colour
//!   scheme cell (ours: a bare 65535 names no master and would show the theme's own colours instead).
//! * **Ticking it again** (`allow` true; the reference's gesture) takes the six locks and the seven numbers away from each shape that reads as cleared (any of the locks on), where they are
//!   plain values, so the shape holds none of them and follows its page again; a shape with no lock on is left as it is. A lock that a formula holds stays and the shape is named in the
//!   answer; one that a master or a style gives is answered with a 0 of the shape's own, because nothing of the shape's own can be taken away.
//!
//! One edit, so one undo step ("Allow Themes", `undo_label.rs`). A call that writes nothing is no step. Bounded by the number of shapes named (the command's `MAX_IDS`).

use std::collections::HashSet;

use diacraft_calc::Since;
use diacraft_doc::{Cell, CellAddr, CellEdit, CellWrite, Document, FormulaSlot, Resolver, ShapeRef, SheetRef, Value, WriteOrigin, WriteOutcome};

use super::apply::{SELECTORS, locked, recalculate_page, selection_of};
use super::custom::CUSTOM_SCHEME;
use crate::draw::protection::{self, Lock};
use crate::draw::worked::Worked;
use crate::draw::{Problem, require_shape_ref};

/// The six locks that clearing Allow Themes sets: the Protection dialog's theme boxes (From theme colors, effects, connectors, fonts and index) and `LockVariation`.
pub const LOCKS: [&str; 6] = ["LockThemeColors", "LockThemeEffects", "LockThemeConnectors", "LockThemeFonts", "LockThemeIndex", "LockVariation"];

/// The same six, as the Protection code names them, in the order of [`LOCKS`].
const LOCK_KINDS: [Lock; 6] = [Lock::ThemeColors, Lock::ThemeEffects, Lock::ThemeConnectors, Lock::ThemeFonts, Lock::ThemeIndex, Lock::Variation];

/// The number that says "the page's".
const FOLLOW_PAGE: f64 = 65_534.0;

/// What a call did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Allowed {
    /// How many shapes had a cell written or taken away.
    pub changed: usize,
    /// The shapes with a cell that a guard kept as it was.
    pub kept: Vec<u32>,
}

/// The shapes `ids` of page `page`, each once, with where it is. A shape that is not on the page is an error.
pub(super) fn named_shapes(doc: &Document, page: u32, ids: &[u32]) -> Result<Vec<(u32, ShapeRef)>, Problem> {
    let mut seen: HashSet<u32> = HashSet::with_capacity(ids.len());
    let mut shapes: Vec<(u32, ShapeRef)> = Vec::with_capacity(ids.len());
    for &id in ids {
        if seen.insert(id) {
            shapes.push((id, require_shape_ref(doc, page, id)?));
        }
    }
    Ok(shapes)
}

/// Clears (`allow` false) or ticks (`allow` true) Allow Themes for the shapes `ids` of page `page`. A shape that is not on the page is an error and nothing changes.
pub fn set_allowed(doc: &mut Document, page: u32, ids: &[u32], allow: bool) -> Result<Allowed, Problem> {
    let shapes = named_shapes(doc, page, ids)?;
    if allow { tick(doc, page, &shapes) } else { clear(doc, page, &shapes) }
}

/// For each shape of `ids`, whether any of the six locks reads as on, as the Protection dialog reads them (its value, worked out, is not 0).
fn is_cleared(doc: &Document, page: u32, ids: &[u32]) -> Result<Vec<(u32, bool)>, Problem> {
    let locks = protection::shape_locks(doc, page, ids)?;
    Ok(locks.iter().map(|shape| (shape.id, LOCK_KINDS.iter().any(|lock| shape.is_on(*lock)))).collect())
}

/// Whether Allow Themes reads as ticked for the shapes `ids` of page `page`: none of them holds one of the six locks on (ours for a mixed selection: one shape with a lock
/// clears it). Shapes the page does not hold and a page that is not there read as ticked.
pub fn themes_allowed(doc: &Document, page: u32, ids: &[u32]) -> bool {
    match is_cleared(doc, page, ids) {
        Ok(read) => read.iter().all(|(_, cleared)| !cleared),
        Err(_) => true,
    }
}

/// What `at` reads of the seven selector cells: its own chain's number, else the group's, else the page's.
pub(super) struct Reading<'a> {
    doc: &'a Document,
    resolver: Resolver<'a>,
    worked: Worked<'a>,
    page: [u32; 7],
}

impl<'a> Reading<'a> {
    pub(super) fn new(doc: &'a Document, page: u32) -> Result<Reading<'a>, Problem> {
        let selection = selection_of(doc, page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
        Ok(Reading { doc, resolver: Resolver::new(doc), worked: Worked::new(doc), page: selection.numbers() })
    }

    /// The number a cell holds on the shape's chain: its own cell, its master's, its styles'. `None` where no cell is found or it holds no number.
    fn chain(&self, at: &ShapeRef, name: &str) -> Option<f64> {
        let (sheet, addr) = (SheetRef::Shape(at.clone()), CellAddr::direct(name));
        let found = self.resolver.resolve(&sheet, &addr)?;
        self.worked.number_of(&sheet, &addr, &found)
    }

    /// The number the nearest enclosing group hands a member that holds none of the five scheme cells itself: the first group above whose own sheet holds all five as numbers other than
    /// 0 and 65534 (`calc`'s `find_scheme_group`). `None` for a shape at the top or one that holds a scheme cell.
    fn group_cell(&self, at: &ShapeRef, name: &str) -> Option<f64> {
        if at.path.len() < 2 {
            return None;
        }
        let shape = self.doc.shape(at)?;
        if SELECTORS[..5].iter().any(|n| shape.sheet.cell(n).is_some()) {
            return None;
        }
        let number = |group: &ShapeRef, cell: &str| {
            let sheet = SheetRef::Shape(group.clone());
            let addr = CellAddr::direct(cell);
            self.doc.shape(group)?.sheet.cell(cell)?;
            let found = self.resolver.resolve(&sheet, &addr)?;
            self.worked.number_of(&sheet, &addr, &found)
        };
        for depth in (1..at.path.len()).rev() {
            let group = ShapeRef { owner: at.owner, path: at.path.get(..depth)?.to_vec() };
            if SELECTORS[..5].iter().all(|n| number(&group, n).is_some_and(|x| x != 0.0 && x != FOLLOW_PAGE)) {
                return number(&group, name).filter(|x| *x != FOLLOW_PAGE);
            }
        }
        None
    }

    /// Whether Allow Themes reads as cleared for the shape: one of the six locks, found along its masters and styles, is on.
    pub(super) fn is_locked(&self, at: &ShapeRef) -> bool {
        LOCKS.iter().any(|lock| locked(&self.resolver, &self.worked, at, lock))
    }

    /// Whether the shape shows a theme: one of its five scheme numbers reads other than 0.
    pub(super) fn shows_a_theme(&self, at: &ShapeRef) -> bool {
        self.shown(at).iter().take(5).any(|number| *number != 0)
    }

    /// The seven numbers the shape shows now: a whole number its chain gives, the group's or the page's where the chain says 65534, 0 where it gives none.
    fn shown(&self, at: &ShapeRef) -> [u32; 7] {
        let mut out = [0_u32; 7];
        for (i, name) in SELECTORS.iter().enumerate() {
            let own = self.chain(at, name);
            let number = match own {
                None => 0.0,
                Some(n) if n == FOLLOW_PAGE => match self.group_cell(at, name) {
                    Some(held) => held,
                    None => f64::from(self.page.get(i).copied().unwrap_or(0)),
                },
                Some(n) => n,
            };
            if let Some(slot) = out.get_mut(i) {
                *slot = whole(number);
            }
        }
        out
    }
}

/// A number as a whole number of a selector cell: 0 for one that is not.
fn whole(n: f64) -> u32 {
    if n.is_finite() && n >= 0.0 && n.fract() == 0.0 && n <= f64::from(u32::MAX) { n as u32 } else { 0 }
}

/// Whether the shape holds the cell itself as a plain value, which reads as `number`.
fn holds_value(doc: &Document, at: &ShapeRef, name: &str, number: u32) -> bool {
    doc.shape(at)
        .and_then(|shape| shape.sheet.cell(name))
        .is_some_and(|cell| cell.formula == FormulaSlot::Absent && cell.value.as_ref().and_then(Value::number) == Some(f64::from(number)))
}

fn value_write(at: &ShapeRef, name: &str, number: u32) -> (SheetRef, CellWrite) {
    let edit = CellEdit::Value(Value::from_text(&number.to_string()));
    (SheetRef::Shape(at.clone()), CellWrite { addr: CellAddr::direct(name), edit, origin: WriteOrigin::Drawing })
}

/// The page's colour scheme cell and the formula a custom colour set puts in it.
const COLOURS: &str = "ColorSchemeIndex";

/// The writes that pin one shape: what it does not hold already of the six locks and the seven numbers. `page_formula` is the formula of the page's colour scheme cell, which names a custom set.
fn pin_writes(doc: &Document, reading: &Reading<'_>, at: &ShapeRef, page_formula: Option<&str>) -> Vec<(SheetRef, CellWrite)> {
    let mut writes: Vec<(SheetRef, CellWrite)> = Vec::new();
    for lock in LOCKS {
        if !holds_value(doc, at, lock, 1) {
            writes.push(value_write(at, lock, 1));
        }
    }
    let shown = reading.shown(at);
    for (name, number) in SELECTORS.iter().zip(shown) {
        if *name == COLOURS && number == CUSTOM_SCHEME {
            // A shape that holds the cell keeps it. One that reads the page's takes the page's formula, which names the set (a bare 65535 names no master).
            if doc.shape(at).is_some_and(|shape| shape.sheet.cell(name).is_some()) {
                continue;
            }
            if let Some(source) = page_formula {
                let cell = Cell::with_formula(source, Some(Value::from_text(&number.to_string())));
                let write = CellWrite { addr: CellAddr::direct(name), edit: CellEdit::Cell(cell), origin: WriteOrigin::Drawing };
                writes.push((SheetRef::Shape(at.clone()), write));
                continue;
            }
        }
        if !holds_value(doc, at, name, number) {
            writes.push(value_write(at, name, number));
        }
    }
    writes
}

/// Clearing: the six locks and the seven numbers, on each shape, as plain values.
fn clear(doc: &mut Document, page: u32, shapes: &[(u32, ShapeRef)]) -> Result<Allowed, Problem> {
    let mut writes: Vec<(SheetRef, CellWrite)> = Vec::new();
    let mut owners: Vec<u32> = Vec::new();
    {
        let reading = Reading::new(doc, page)?;
        let page_formula = doc.page(page).and_then(|p| p.sheet.cell(COLOURS)).and_then(|c| c.formula.text().map(str::to_owned));
        for (id, at) in shapes {
            let mine = pin_writes(doc, &reading, at, page_formula.as_deref());
            owners.extend(std::iter::repeat_n(*id, mine.len()));
            writes.extend(mine);
        }
    }
    if writes.is_empty() {
        return Ok(Allowed::default());
    }
    let outcomes = doc.write_batch(writes)?;
    let mut out = Allowed::default();
    let mut last: Option<u32> = None;
    for (id, outcome) in owners.into_iter().zip(outcomes) {
        match outcome {
            WriteOutcome::Written if last != Some(id) => {
                out.changed = out.changed.saturating_add(1);
                last = Some(id);
            }
            WriteOutcome::Written => {}
            WriteOutcome::KeptGuarded | WriteOutcome::Skipped => {
                if !out.kept.contains(&id) {
                    out.kept.push(id);
                }
            }
        }
    }
    Ok(out)
}

/// Takes the six locks and the seven numbers away from each shape of `shapes` that is in `cleared`, where they are plain values (a formula is a person's own and stays). The shapes that
/// lost one.
fn take_away(doc: &mut Document, shapes: &[(u32, ShapeRef)], cleared: &HashSet<u32>) -> Result<HashSet<u32>, Problem> {
    let mut touched: HashSet<u32> = HashSet::new();
    for (id, at) in shapes.iter().filter(|(id, _)| cleared.contains(id)) {
        let gone: Vec<&str> = LOCKS
            .iter()
            .chain(SELECTORS.iter())
            .copied()
            .filter(|name| doc.shape(at).and_then(|s| s.sheet.cell(name)).is_some_and(|c| c.formula == FormulaSlot::Absent))
            .collect();
        if gone.is_empty() {
            continue;
        }
        let mut counted = doc.counted_mut(&SheetRef::Shape(at.clone())).ok_or_else(|| Problem::failed("the shape went away"))?;
        for name in gone {
            counted.remove_cell(&CellAddr::direct(name));
        }
        touched.insert(*id);
    }
    Ok(touched)
}

/// A shape and the locks it is to turn off.
type LocksOff = (u32, Vec<(Lock, bool)>);

/// For the shapes of `named` that still read as cleared once their own cells are gone: the locks that no cell of their own holds, which a master or a style gives and which the shape can
/// only answer with a 0 of its own.
fn inherited_locks(doc: &Document, page: u32, shapes: &[(u32, ShapeRef)], named: &[u32]) -> Result<Vec<LocksOff>, Problem> {
    let read = protection::shape_locks(doc, page, named)?;
    let mut out = Vec::new();
    for shape in &read {
        let Some((id, at)) = shapes.iter().find(|(id, _)| *id == shape.id) else { continue };
        let change: Vec<(Lock, bool)> = LOCK_KINDS
            .iter()
            .zip(LOCKS)
            .filter(|(kind, name)| shape.is_on(**kind) && doc.shape(at).is_some_and(|s| s.sheet.cell(name).is_none()))
            .map(|(kind, _)| (*kind, false))
            .collect();
        if !change.is_empty() {
            out.push((*id, change));
        }
    }
    Ok(out)
}

/// Ticking it again: the six locks and the seven numbers taken away from the shapes that read as cleared, so that they follow their page again.
fn tick(doc: &mut Document, page: u32, shapes: &[(u32, ShapeRef)]) -> Result<Allowed, Problem> {
    let ids: Vec<u32> = shapes.iter().map(|(id, _)| *id).collect();
    let cleared: HashSet<u32> = is_cleared(doc, page, &ids)?.into_iter().filter(|(_, on)| *on).map(|(id, _)| id).collect();
    if cleared.is_empty() {
        return Ok(Allowed::default());
    }
    let before = Since::of(doc);
    let named: Vec<u32> = ids.iter().copied().filter(|id| cleared.contains(id)).collect();
    let mut touched = take_away(doc, shapes, &cleared)?;
    for (id, change) in inherited_locks(doc, page, shapes, &named)? {
        if protection::protect(doc, page, &[id], &change)?.changed > 0 {
            touched.insert(id);
        }
    }
    // A lock that still reads on is one a formula holds (a guard): the shape is named in the answer.
    let kept = is_cleared(doc, page, &named)?.into_iter().filter(|(_, on)| *on).map(|(id, _)| id).collect();
    let out = Allowed { changed: touched.len(), kept };
    if out.changed > 0 {
        // The shapes follow their page again: what they draw is worked out from it.
        recalculate_page(doc, &before, page)?;
    }
    Ok(out)
}

#[cfg(kani)]
mod kani_proofs {
    //! A selector cell's whole number.
    use super::*;

    /// `whole` for **every** number, NaN and both infinities included: the number itself when it is a whole number from 0 to `u32::MAX`, else 0. Never a panic.
    #[kani::proof]
    fn a_selector_cells_number_is_its_whole_number_or_0() {
        let n: f64 = kani::any();
        let got = whole(n);
        let in_range = n.is_finite() && n >= 0.0 && n <= f64::from(u32::MAX) && n.fract() == 0.0;
        if in_range {
            assert!(f64::from(got) == n);
        } else {
            assert!(got == 0);
        }
        kani::cover!(in_range & (got == u32::MAX), "the largest");
        kani::cover!(n == 2.5, "not whole");
        kani::cover!(n == -1.0, "below 0");
        kani::cover!(n.is_nan(), "not a number");
    }
}
