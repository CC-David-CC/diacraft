//! **A label laid along its line**. A draw.io connector's label cell whose own `rotation` is within 3 degrees of
//! the connector's line (taken modulo 180) is laid exactly along the path at its anchor, and follows the path whenever the connector is routed again:
//!
//! * the connector's text is given `TxtAngle` = `IF(FlipX=FlipY,0 deg,180 deg)+ANGLEALONGPATH(Geometry1.Path,<t>)+<h> deg`, and keeps its anchor in the four
//!   `User` rows even where it is the default, so that puts the block back at the share `<t>` that the angle reads;
//! * a label that is a text shape tied to the route is given `Angle` = `ANGLETOPAR(ANGLEALONGPATH(Sheet.<c>!Geometry1.Path,<t>),Sheet.<c>!PinX,PinX)+<h> deg`;
//! * a label shape past the page's tied labels is given the value of that heading, which does not follow.
//!
//! `<h>` is 0 when the label reads along the path's way and 180 when it reads back, whichever is nearer the file's turn. The test is made **once**, on the path the
//! finished drawing shows (the engine's route for a right-angle connector with no waypoints), so a later route does not make it again. An anchor within 1/100 px of
//! a corner is tested against the leg before and the leg after, and takes the nearer (the earlier on a tie). A path of no length has no direction.
//!
//! **Cost.** Each label is two to four evaluations on its connector's cached cells, charged to the finish's budget of steps (a path of many rows costs its length for
//! each), and one write and recalculation for the page. Past the budget the labels left keep the turn the file gave them.

use diacraft_calc::{Budget, Changes, EvalOptions, EvalResult, OperandMode, Value as Calc, evaluate_text_with};
use diacraft_doc::{Cell, CellAddr, CellEdit, CellWrite, Document, SheetRef, Value, WriteOrigin};

use super::Problem;
use super::label::{self, Anchored};
use super::scan::Located;
use super::settle::commit_within;

/// How far a label's turn may be from its line, degrees, 3 included (the owner's ruling).
const NEAR: f64 = 3.0;
/// What the arithmetic of a turn that is exactly 3 degrees off may be wrong by, degrees.
const SLACK: f64 = 1e-9;
/// An anchor this near a corner of the path, inches (1/100 px), is at it.
const CORNER: f64 = 1e-4;
/// Directions of two legs further apart than this, degrees, are a corner and not the bend of a curve.
const A_CORNER: f64 = 0.1;

/// A turned label of a connector to test against its line.
pub(crate) struct TurnedLabel {
    /// The connector's `ID`.
    pub connector: u32,
    /// The `ID` of the label's own shape, or `None` for the connector's text.
    pub label: Option<u32>,
    /// The label cell's `rotation`: degrees clockwise on the page.
    pub rotation: f64,
    /// Where the label sits along the route.
    pub anchor: Anchored,
    /// Whether a label shape is tied to the route by formula.
    pub tied: bool,
}

/// Lays along their lines those of `turns`, on page `page`, that are near enough, within the `steps` of the evaluator left (taken off as they are used).
///
/// # Errors
/// The words of a page that cannot be read or written.
pub(crate) fn lay_along(doc: &mut Document, page: u32, turns: &[TurnedLabel], steps: &mut u64) -> Result<(), Problem> {
    let mut located = Located::default();
    located.find(doc, page, turns.iter().flat_map(|turn| [Some(turn.connector), turn.label]).flatten())?;
    let mut writes: Vec<(SheetRef, CellWrite)> = Vec::new();
    // The label shapes that take their heading as a value and not as a formula.
    let mut fixed: Vec<SheetRef> = Vec::new();
    for turn in turns {
        if *steps == 0 {
            break;
        }
        let Some(connector) = located.get(&turn.connector).map(|at| SheetRef::Shape(at.clone())) else { continue };
        let Some((share, half)) = line_at(doc, &connector, turn, steps) else { continue };
        match turn.label {
            None => {
                let formula = format!("IF(FlipX=FlipY,0 deg,180 deg)+ANGLEALONGPATH(Geometry1.Path,{share})+{half} deg");
                writes.push(formula_write(doc, &connector, "TxtAngle", &formula));
                writes.extend(label::anchor_writes(&connector, &turn.anchor));
            }
            Some(id) => {
                let Some(shape) = located.get(&id).map(|at| SheetRef::Shape(at.clone())) else { continue };
                let c = turn.connector;
                let formula = format!("ANGLETOPAR(ANGLEALONGPATH(Sheet.{c}!Geometry1.Path,{share}),Sheet.{c}!PinX,PinX)+{half} deg");
                writes.push(formula_write(doc, &shape, "Angle", &formula));
                if !turn.tied {
                    fixed.push(shape);
                }
            }
        }
    }
    if writes.is_empty() {
        return Ok(());
    }
    let changed = writes.iter().map(|(sheet, write)| (sheet.clone(), write.addr.clone())).collect();
    label::write(doc, writes)?;
    // A page past the budget holds the values the cells had, as the finish leaves any page.
    commit_within(doc, page, &Changes { cells: changed, ..Changes::default() }, steps).ok();
    let values = fixed
        .into_iter()
        .filter_map(|sheet| {
            let value = held(doc, &sheet, "Angle")?;
            let cell = Cell::constant(value).with_unit("DEG");
            Some((sheet, CellWrite { addr: CellAddr::direct("Angle"), edit: CellEdit::Cell(cell), origin: WriteOrigin::Drawing }))
        })
        .collect();
    label::write(doc, values)
}

/// The write of `formula` to the angle cell `name` of `sheet`, holding the value the cell had until it is worked out.
fn formula_write(doc: &Document, sheet: &SheetRef, name: &str, formula: &str) -> (SheetRef, CellWrite) {
    let cell = Cell::with_formula(formula, held(doc, sheet, name)).with_unit("DEG");
    (sheet.clone(), CellWrite { addr: CellAddr::direct(name), edit: CellEdit::Cell(cell), origin: WriteOrigin::Drawing })
}

/// The value the cell `name` of the shape at `sheet` holds.
fn held(doc: &Document, sheet: &SheetRef, name: &str) -> Option<Value> {
    let SheetRef::Shape(at) = sheet else { return None };
    doc.shape(at)?.sheet.cell(name)?.value.clone()
}

/// The share of the path whose direction `turn` is laid along and its half turn `<h>`, degrees, or `None` for a label further than 3 degrees from its line, a path with
/// no length and a budget that ran out.
fn line_at(doc: &Document, connector: &SheetRef, turn: &TurnedLabel, steps: &mut u64) -> Option<(f64, u32)> {
    let length = measure(doc, connector, "PATHLENGTH(Geometry1.Path)", steps)?;
    if !(length > 0.0 && length.is_finite()) {
        return None;
    }
    let t = turn.anchor.t.clamp(0.0, 1.0);
    // The direction of the path on the page at a share of it, degrees clockwise with y down, as `rotation` is.
    let direction = |share: f64, steps: &mut u64| {
        let text = format!("ANGLETOPAR(ANGLEALONGPATH(Geometry1.Path,{}),Width,ThePage!PageWidth)", rounded(share));
        measure(doc, connector, &text, steps).map(|a| -a.to_degrees())
    };
    let step = CORNER / length;
    let (before, after) = ((t - step).max(0.0), (t + step).min(1.0));
    let (earlier, later) = (direction(before, steps)?, direction(after, steps)?);
    let (share, chosen) = if distance(turn.rotation, earlier) <= distance(turn.rotation, later) { (before, earlier) } else { (after, later) };
    if distance(turn.rotation, chosen) > NEAR + SLACK {
        return None;
    }
    // The anchor's own share reads the same leg unless it is at a corner, where it reads the leg that leaves it.
    let own = if (earlier - later).abs() > SLACK { direction(t, steps)? } else { chosen };
    let share = if wrapped(own - chosen).abs() > A_CORNER { share } else { t };
    let half = if wrapped(turn.rotation - chosen).abs() <= 90.0 { 0 } else { 180 };
    Some((rounded(share), half))
}

/// What `text` works out to on the cached cells of `sheet`, a number, within the steps left.
fn measure(doc: &Document, sheet: &SheetRef, text: &str, steps: &mut u64) -> Option<f64> {
    let options = EvalOptions { operands: OperandMode::Cached, ..crate::measure::eval_options() };
    let done = evaluate_text_with(doc, sheet, None, text, &options, &Budget { steps: *steps, bytes: Budget::DEFAULT_BYTES });
    *steps = steps.saturating_sub(done.steps);
    if done.budget_exhausted {
        *steps = 0;
        return None;
    }
    match done.result {
        EvalResult::Value(Calc::Number(q)) if q.stored.is_finite() => Some(q.stored),
        _ => None,
    }
}

/// A share of a path as the formula holds it, to nine places as the reader writes the others.
fn rounded(share: f64) -> f64 {
    (share * 1e9).round() / 1e9
}

/// An angle in degrees brought to the range from just over -180 to 180.
fn wrapped(degrees: f64) -> f64 {
    let r = degrees.rem_euclid(360.0);
    if r > 180.0 { r - 360.0 } else { r }
}

/// How far the turn `rotation` is from a line running at `direction`, both in degrees, taken modulo 180: from 0 to 90.
fn distance(rotation: f64, direction: f64) -> f64 {
    let e = (rotation - direction).rem_euclid(180.0);
    e.min(180.0 - e)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    #[test]
    fn the_distance_from_a_line_is_taken_modulo_180() {
        for (rotation, direction, expected) in
            [(-50.0, 127.7757, 2.2243), (130.0, -52.2243, 2.2243), (310.0, 127.7757, 2.2243), (177.0, 0.0, 3.0), (-3.0, 0.0, 3.0), (45.0, 90.0, 45.0)]
        {
            assert!((distance(rotation, direction) - expected).abs() < 1e-9, "{rotation} {direction}");
        }
    }

    #[test]
    fn a_share_is_written_to_nine_places() {
        assert_eq!(format!("{}", rounded((-0.0709 + 1.0) / 2.0)), "0.46455");
        assert_eq!(format!("{}", rounded(1.0 - 0.46455)), "0.53545");
    }
}
