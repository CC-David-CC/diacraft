//! The cells that follow a call that answers for the shape: **the one question a reader of cells asks of a cell**.
//!
//! A cell an instance inherits holds, as its value, what the sheet that holds the formula came to: the master's cache. Where the formula calls a function whose answer is the
//! shape's (`diacraft_doc::INSTANCE_ANSWERED_CALLS`), that cache is not the instance's answer, and a reader works the cell out on the instance
//! (`diacraft_doc::Resolved::inherits_instance_cache`). **A cell that reads such a cell is no different**: its cache was made from the master's answer, so it is worked out on
//! the instance as well, however long the chain of cells between the two, on the same shape or on another shape of the same instance (a member that names its group by
//! `Sheet.N` reads the instance's group). A gauge's text and needle read a number that reads `DOCLASTSAVE()`: they show the number of the day, and not the
//! number of the day the master was saved.
//!
//! The chain stops at a cell that holds a value of its own: that is what the file holds, and where the shape's own value is, a recalculation put it (the drop holds the answers it
//! worked out as the instance's own cells, the owner's ruling of 2026-12-09 on where a drop holds its answers). It stops too at a cell with no formula. `THEMEVAL` starts no chain: it answers only where the
//! shape selects a theme, and the cells that read a themed cell are written when the theme is applied.
//!
//! **One rule for all readers.** The renderer's reading, the engine's readers of values, the ShapeSheet, Shape Data and the exports ask [`Evaluator::needs_working_out`] and work
//! the cell out as [`Evaluator::evaluate_worked_out`] says; the cells that working out reads are read as the reader would read them ([`Evaluator::read_as_worked`]).
//!
//! **The cost.** A cell is asked once for each context: the answer is kept ([`crate::EvalCtx`]), the walk follows only the cells the formulas name (the facts of each formula are
//! found once) and takes a step for each cell it goes through, with an explicit stack, and it ends at [`MAX_CHAIN`] cells.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{CellAddr, Document, FormulaSlot, INSTANCE_ANSWERED_CALLS, Resolved, Resolver, ShapeRef, SheetRef};

use crate::cells::CellKey;
use crate::eval::{CellAddress, EvalCtx, Evaluator};
use crate::recalc::for_each_formula_cell;
use crate::rules::KEY_BYTES;

/// The most cells [`answering_cells`] names: the commit that follows is bounded by its own steps as well.
const MAX_ANSWERING: usize = 100_000;

/// The units of work [`answering_cells`] may spend in all, a shape looked at and a cell of a master shape looked at each costing one. A drop of a hostile master may list a shape for
/// each of a great many.
const MAX_ANSWERING_WORK: usize = 2_000_000;

/// The most cells one walk of a chain visits. A project rule: a hostile file may chain every cell of a page to the next, and the walk of each is bounded by the steps of the
/// evaluator as well. Past it the cell is not taken to follow a call that answers for the shape.
const MAX_CHAIN: usize = 100_000;

impl Evaluator<'_, '_> {
    /// **The question of a reader of cells**: whether the cell at `at`, which the reader resolved as `found`, is worked out on its shape in place of read as saved: it holds a
    /// formula and no value anywhere on the way, or a cache of another sheet beside a call that answers for the shape, or such a cache of a formula that reads, through any chain of
    /// such cells, a cell that calls one..
    pub fn needs_working_out(&mut self, at: &CellAddress, found: &Resolved<'_>) -> bool {
        found.needs_working_out() || (found.inherits_formula_cache() && self.reads_answered_cell(at))
    }

    /// [`Evaluator::needs_working_out`] with the walk of the chain made in `own`, a context that is not the evaluator's: for the time of the call `own` is the evaluator's
    /// context, so the steps, the memory and the answers kept are `own`'s, as for [`Evaluator::evaluate_worked_out_in`].
    pub fn needs_working_out_in(&mut self, own: &mut EvalCtx, at: &CellAddress, found: &Resolved<'_>) -> bool {
        if found.needs_working_out() {
            return true;
        }
        if !found.inherits_formula_cache() {
            return false;
        }
        std::mem::swap(&mut *self.ctx, own);
        let reads = self.reads_answered_cell(at);
        std::mem::swap(&mut *self.ctx, own);
        reads
    }

    /// Whether a reader reads the cell at `sheet`, `addr` worked out, when the cell is read as one of the operands of a cell the reader works out: the question of
    /// [`Evaluator::needs_working_out`] for a cell found by the evaluator itself, and a cell that follows the theme (its value is the marker) too.
    pub(crate) fn read_as_worked(&mut self, sheet: &SheetRef, addr: &CellAddr) -> bool {
        let Some(found) = self.res.resolve(sheet, addr) else { return true };
        if found.needs_working_out() || found.reads_theme() {
            return true;
        }
        found.inherits_formula_cache() && self.reads_answered_cell(&CellAddress::new(sheet.clone(), addr.clone()))
    }

    /// Whether the formula of the cell at `at`, a cache of another sheet's, reads through other such cells a cell that calls a function that answers for the shape, found
    /// once for the cell. Only the cells the formulas name are followed (a cell reached by a call that chooses its sheet at run time is not).
    pub(crate) fn reads_answered_cell(&mut self, at: &CellAddress) -> bool {
        let root: CellKey = (at.sheet.clone(), at.addr.clone());
        if let Some(known) = self.ctx.answered.get(&root) {
            return *known;
        }
        let mut held = 0;
        let found = self.walk_to_an_answer(&root, &mut held);
        self.ctx.release_bytes(held);
        // A walk the budget cut short answers nothing, and nothing of it is kept.
        if !self.ctx.stats.budget_exhausted && self.ctx.hold_bytes(2 * KEY_BYTES) {
            self.ctx.answered.insert(root, found);
        }
        found
    }

    /// The walk of [`Evaluator::reads_answered_cell`]: the cells `root` reads by name, and the cells they read, through the cells that hold no value of their own and have a
    /// formula; `true` at the first cell that calls a function that answers for the shape. `held` is the memory the walk holds, as accounted, for the caller to give back.
    fn walk_to_an_answer(&mut self, root: &CellKey, held: &mut u64) -> bool {
        let mut seen: HashSet<CellKey> = HashSet::new();
        seen.insert(root.clone());
        let mut stack: Vec<CellKey> = vec![root.clone()];
        let mut deps: Vec<CellKey> = Vec::new();
        while let Some(key) = stack.pop() {
            if !self.steps(1) {
                return false;
            }
            deps.clear();
            self.static_deps(&key, &mut deps);
            for dep in deps.drain(..) {
                if seen.contains(&dep) {
                    continue;
                }
                let Some(found) = self.res.resolve(&dep.0, &dep.1) else { continue };
                if found.answers_for_the_shape() {
                    return true;
                }
                let follows = !found.holds_own_value() && found.formula.cell.is_some_and(|c| matches!(c.formula, FormulaSlot::Local(_)));
                if !follows {
                    continue;
                }
                if seen.len() >= MAX_CHAIN || !self.ctx.hold_bytes(2 * KEY_BYTES) {
                    return false;
                }
                *held += 2 * KEY_BYTES;
                seen.insert(dep.clone());
                stack.push(dep);
            }
        }
        false
    }
}

/// **The cells of a new instance that follow the drawing, to be worked out when it is dropped** (the owner's ruling of 2026-12-09 on where a
/// drop holds its answers): the cells of the instance `at` and of every shape below it whose formula, found on its master shape, calls a function that answers for the shape other than
/// `THEMEVAL` (`DOCLASTSAVE`, `CONTAINERSHEETREF`). A commit of these cells works them out and what reads them, through any chain, and gives the instance its own cell (`F` `Inh`, the new
/// `V`) where the answer differs from its master's cache, as a file that was saved after the drop holds it.
///
/// **The work is bounded as a whole**: each shape looked at and each cell of a master shape looked at is a unit of [`MAX_ANSWERING_WORK`], the cells of a master shape are looked at once
/// however many shapes share it, and the walk ends when the units are spent or [`MAX_ANSWERING`] cells are named.
pub fn answering_cells(doc: &Document, at: &ShapeRef) -> Vec<(SheetRef, CellAddr)> {
    let res = Resolver::new(doc);
    let mut out: Vec<(SheetRef, CellAddr)> = Vec::new();
    // For each master shape, the cells of it that call such a function, found once.
    let mut by_master: HashMap<ShapeRef, Vec<CellAddr>> = HashMap::new();
    let mut stack: Vec<ShapeRef> = vec![at.clone()];
    let mut work = 0_usize;
    while let Some(shape) = stack.pop() {
        work = work.saturating_add(1);
        if work > MAX_ANSWERING_WORK || out.len() >= MAX_ANSWERING {
            break;
        }
        if let Some(found) = doc.shape(&shape) {
            for k in 0..found.children.len() {
                if let Ok(k) = u32::try_from(k) {
                    stack.push(shape.child(k));
                }
            }
        }
        let Ok(Some(step)) = res.master_step(&shape) else { continue };
        if !by_master.contains_key(&step.shape) {
            let master = SheetRef::Shape(step.shape.clone());
            let mut found: Vec<CellAddr> = Vec::new();
            if let Some(sheet) = res.sheet(&master) {
                let mut cells: Vec<CellAddr> = Vec::new();
                for_each_formula_cell(sheet, |addr, _| cells.push(addr));
                work = work.saturating_add(cells.len());
                for addr in cells {
                    let calls = res
                        .resolve(&master, &addr)
                        .and_then(|held| {
                            held.formula.cell.map(|c| matches!(&c.formula, FormulaSlot::Local(f) if f.calls_any(&INSTANCE_ANSWERED_CALLS[1..])))
                        })
                        .unwrap_or(false);
                    if calls {
                        found.push(addr);
                    }
                }
            }
            by_master.insert(step.shape.clone(), found);
        }
        for addr in by_master.get(&step.shape).into_iter().flatten() {
            work = work.saturating_add(1);
            if out.len() >= MAX_ANSWERING {
                break;
            }
            out.push((SheetRef::Shape(shape.clone()), addr.clone()));
        }
    }
    out
}
