//! Remove Theme (`docs/editing-commands.md`): the Quick Styles menu item that takes the theme off the shapes selected.
//!
//! On each shape named, and each shape inside it, that **shows a theme** (one of its five scheme numbers reads other than 0, as Allow Themes reads them):
//!
//! * the eight cells of [`REMOVED_CELLS`], the seven that select a theme and `EmbellishmentIndex`, take a plain **0** with no unit and no formula. 0 reads as no theme, so the shape is
//!   drawn with the look of no theme, while its page and the other shapes keep theirs;
//! * the shape's own `LineWeight`, where it is a plain value, is taken away (a formula, a guard among them, is a person's own and stays);
//! * nothing else is written.
//!
//! A shape whose Allow Themes is cleared (one of the six theme locks reads on) keeps its theme and is listed. A later theme or variant of the page takes the eight cells away again
//! (`apply.rs`, [`holds_removed`]), so the shape follows its page once more. The line weight that was taken away does not come back: nothing in the drawing keeps it.
//!
//! One edit, so one undo step ("Remove Theme", `undo_label.rs`). A call that writes nothing is no step. The shapes looked at are bounded by [`MAX_THEMED_SHAPES`].

use std::collections::HashSet;

use diacraft_calc::{Budget, Since};
use diacraft_doc::{
    Cell, CellAddr, CellEdit, CellWrite, Document, FormulaSlot, MAX_SHAPE_DEPTH, Owner, Shape, ShapeRef, SheetRef, Value, WriteOrigin, WriteOutcome,
};

use super::allow::{Reading, named_shapes};
use super::apply::{MAX_THEMED_SHAPES, recalculate_page, route_changed};
use crate::draw::Problem;

/// The eight cells Remove Theme writes 0 in: what selects a theme for a shape, and the embellishment level.
pub const REMOVED_CELLS: [&str; 8] = [
    "ColorSchemeIndex",
    "ConnectorSchemeIndex",
    "EffectSchemeIndex",
    "EmbellishmentIndex",
    "FontSchemeIndex",
    "ThemeIndex",
    "VariationColorIndex",
    "VariationStyleIndex",
];

const LINE_WEIGHT: &str = "LineWeight";

/// What a call did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Removed {
    /// How many of the shapes named had a cell written or taken away, on themselves or on a shape inside them.
    pub changed: usize,
    /// The shapes named whose Allow Themes is cleared: they keep their theme.
    pub cleared: Vec<u32>,
    /// The shapes named with a cell that a guard kept as it was.
    pub kept: Vec<u32>,
}

/// Whether the shape holds the cell itself as a plain 0.
fn holds_plain_zero(shape: &Shape, name: &str) -> bool {
    shape.sheet.cell(name).is_some_and(|c| c.formula == FormulaSlot::Absent && c.value.as_ref().and_then(Value::number) == Some(0.0))
}

/// Whether `shape` holds all of [`REMOVED_CELLS`] as a plain 0: what Remove Theme leaves, and what a later theme or variant takes away (`apply.rs`).
pub(super) fn holds_removed(shape: &Shape) -> bool {
    REMOVED_CELLS.iter().all(|name| holds_plain_zero(shape, name))
}

/// A shape Remove Theme acts on, and the shape named that it is or is inside.
struct Target {
    named: u32,
    at: ShapeRef,
}

/// The shapes among those named, and inside them, that show a theme and whose Allow Themes is ticked; and the named shapes whose Allow Themes is cleared.
fn find(doc: &Document, page: u32, shapes: &[(u32, ShapeRef)]) -> Result<(Vec<Target>, Vec<u32>), Problem> {
    let reading = Reading::new(doc, page)?;
    let mut targets = Vec::new();
    let mut cleared = Vec::new();
    // A shape named and a shape inside another that is named too is looked at once.
    let mut seen: HashSet<Vec<u32>> = HashSet::new();
    for (named, at) in shapes {
        if reading.is_locked(at) {
            cleared.push(*named);
            continue;
        }
        let mut work = vec![at.path.clone()];
        while let Some(path) = work.pop() {
            if !seen.insert(path.clone()) {
                continue;
            }
            if seen.len() > MAX_THEMED_SHAPES {
                return Err(Problem::failed(format!("a theme is removed from at most {MAX_THEMED_SHAPES} shapes at a time")));
            }
            let here = ShapeRef { owner: at.owner, path };
            let Some(shape) = doc.shape(&here).filter(|shape| !shape.del) else { continue };
            if here.path.len() < MAX_SHAPE_DEPTH {
                for k in 0..shape.children.len() {
                    let mut inside = here.path.clone();
                    inside.push(u32::try_from(k).unwrap_or(u32::MAX));
                    work.push(inside);
                }
            }
            if !reading.is_locked(&here) && reading.shows_a_theme(&here) {
                targets.push(Target { named: *named, at: here });
            }
        }
    }
    Ok((targets, cleared))
}

/// Whether Remove Theme has something to do for the shapes `ids` of page `page`: one of them, or a shape inside one, shows a theme and its Allow Themes is ticked. Shapes the page does not
/// hold and a page that is not there have none.
pub fn can_remove_theme(doc: &Document, page: u32, ids: &[u32]) -> bool {
    let present: Vec<u32> = ids.iter().copied().filter(|id| doc.find_shape(Owner::Page(page), *id).is_some()).collect();
    named_shapes(doc, page, &present).and_then(|shapes| find(doc, page, &shapes)).is_ok_and(|(targets, _)| !targets.is_empty())
}

/// Takes the theme off the shapes `ids` of page `page` (see the module documentation). A shape that is not on the page is an error and nothing changes.
pub fn remove_theme(doc: &mut Document, page: u32, ids: &[u32]) -> Result<Removed, Problem> {
    let shapes = named_shapes(doc, page, ids)?;
    let (targets, cleared) = find(doc, page, &shapes)?;
    let mut writes: Vec<(SheetRef, CellWrite)> = Vec::new();
    let mut owners: Vec<u32> = Vec::new();
    let mut weights: Vec<(u32, ShapeRef)> = Vec::new();
    for target in &targets {
        let Some(shape) = doc.shape(&target.at) else { continue };
        for name in REMOVED_CELLS {
            if holds_plain_zero(shape, name) {
                continue;
            }
            // A whole cell, so that no unit and no formula stays from what the shape held.
            let edit = CellEdit::Cell(Cell::constant(Value::from_text("0")));
            writes.push((SheetRef::Shape(target.at.clone()), CellWrite { addr: CellAddr::direct(name), edit, origin: WriteOrigin::Drawing }));
            owners.push(target.named);
        }
        if shape.sheet.cell(LINE_WEIGHT).is_some_and(|c| c.formula == FormulaSlot::Absent) {
            weights.push((target.named, target.at.clone()));
        }
    }
    let mut out = Removed { cleared, ..Removed::default() };
    if writes.is_empty() && weights.is_empty() {
        return Ok(out);
    }
    let before = Since::of(doc);
    let outcomes = doc.write_batch(writes)?;
    let mut changed: HashSet<u32> = HashSet::new();
    for (id, outcome) in owners.into_iter().zip(outcomes) {
        match outcome {
            WriteOutcome::Written => {
                changed.insert(id);
            }
            WriteOutcome::KeptGuarded | WriteOutcome::Skipped => {
                if !out.kept.contains(&id) {
                    out.kept.push(id);
                }
            }
        }
    }
    for (id, at) in weights {
        let mut counted = doc.counted_mut(&SheetRef::Shape(at)).ok_or_else(|| Problem::failed("the shape went away"))?;
        counted.remove_cell(&CellAddr::direct(LINE_WEIGHT));
        changed.insert(id);
    }
    out.changed = changed.len();
    if out.changed > 0 {
        // The shapes draw with no theme now: what they draw is worked out again, and the connectors glued to a shape that changed size are routed again.
        recalculate_page(doc, &before, page)?;
        route_changed(doc, &before, &[page], &Budget::default())?;
    }
    Ok(out)
}
