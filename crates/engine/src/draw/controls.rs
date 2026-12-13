//! The control handles of a shape: its `Control` rows read as handles on the page, and the drag of one written as cells.
//! The window's handles (`ui-egui`, `edit/controls.rs`) and the commands `shape.controls` and
//! `shape.move_control` (`cmd/control.rs`) read and write through here, so every shape is dragged by one path.
//!
//! * **The handles.** A shape's handles are its own `Control` rows after inheritance (a member's are the member's), in the section's order, at most
//!   [`MAX_CONTROL_ROWS`]. `X` and `Y` are the place in the shape's own frame (drawing units, inches in the model), carried to the page through the shape's pose and those of
//!   the groups it is in (turns and flips) and divided by the page's drawing units to a paper inch: the page place is in paper inches, as
//!   every editing command has it.
//! * **The behaviours.** `X Behavior` and `Y Behavior` (`XCon`, `YCon`) are read as whole numbers: 0 proportional, 1 proportional and held
//!   (the handle does not move on that axis), 2 a distance from the left (bottom) edge, 3 from the middle, 4 from the right (top) edge, and 5 to 9 the same with the handle
//!   **hidden**. A handle is hidden when either cell says so (D9 reads `YCon` 7 as 2 hidden). Any other value (11 in files) is read as 0 and kept as it is.
//!   A missing cell is 0.
//! * **What is offered.** A shape whose `NoCtlHandles` is not 0 offers no handle, a hidden row offers none, and a row whose place is not
//!   a finite number within [`super::MAX_COORD`] of the frame is not drawn and not dragged. `CanGlue` and `Prompt` (the tip) are read and told.
//! * **A drag; ours.** The handle goes to the place asked, carried into the shape's frame, **held on each axis its behaviour holds**
//!   ([`constrained`]). An axis that moves is written so that its behaviour holds when the shape is resized: proportional as a share of `Width` (`Height`), 3 as
//!   `Width*0.5` and the distance from the middle, 4 as `Width` less the distance from the edge, 2 and the others as a length. A share of a width of 0 (a line's height) is
//!   a length. A cell whose formula is `BOUND` or `SETATREF` keeps it and passes the number on, and **a cell `GUARD` protects stays where
//!   it is** (a drag is a drawing write): the other axis still moves, and the answer names the cell kept. A drag that moves no cell is no change and no undo step.
//! * **A master's own construction.** A built-in master may answer the drag of one of its rows with writes of its own
//!   ([`crate::stencil::MasterSpec::control_drag_writes`]), given the drag's local distance as asked (not held to an axis); those writes are made in its place, through the
//!   ShapeSheet's write rules ([`super::sheet::apply`]). Silt Chain's Length is the one so far (the measured Greek border trial raised the outer height). The window's
//!   gesture is the same for every shape.
//! * The drag is a command that names its shape: one on a locked layer is refused by the registry's rule. No `Protection` lock names a
//!   control handle, and the ordinary resize locks do not stop a handle (shows a handle changing the height a resize lock holds).

use std::sync::Arc;

use crate::json_object;
use diacraft_doc::{CellAddr, CellEdit, Document, FormulaSlot, Resolver, RowKey, SectionKey, ShapeRef, SheetRef, WriteOrigin, WriteOutcome};
use diacraft_formula::Expr;
use diacraft_units::{Quantity, Unit};
use serde_json::Value;

use super::read::Reader;
use super::route::P;
use super::{MAX_COORD, Problem, settle, units_per_inch};

/// The most rows of one shape's `Control` section that are read, counted over the shape, its master and its styles before any is merged: a shape of a file may hold
/// thousands, and a person takes hold of one of the first few. A shape with more is refused in words.
pub const MAX_CONTROL_ROWS: usize = 1_024;

/// How near two places in a shape's frame are for a drag between them to move nothing, in inches: a billionth, the window's own.
const SAME_PLACE: f64 = 1.0e-9;

/// Where a handle keeps itself on one axis when the shape is resized.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keeps {
    /// In proportion to the width (height): behaviours 0, 1, 5 and 6.
    Proportion,
    /// Its distance from the left (bottom) edge: 2 and 7.
    Low,
    /// Its distance from the middle: 3 and 8.
    Middle,
    /// Its distance from the right (top) edge: 4 and 9.
    High,
}

/// One axis's behaviour (`XCon` or `YCon`), read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Behavior {
    /// The number the cell holds, rounded to a whole number when it is one within reach of the `u8`s; `None` for one that is not (it reads as 0).
    pub code: Option<u8>,
    pub keeps: Keeps,
    /// The handle does not move on this axis (1 and 6).
    pub held: bool,
    /// The handle is hidden (5 to 9).
    pub hidden: bool,
}

impl Behavior {
    /// The behaviour of the whole number `code`: 0 to 9 by the table, any other as 0.
    pub const fn of_code(code: u8) -> Behavior {
        let known = code <= 9;
        let base = if known { code % 5 } else { 0 };
        let keeps = match base {
            2 => Keeps::Low,
            3 => Keeps::Middle,
            4 => Keeps::High,
            _ => Keeps::Proportion,
        };
        Behavior { code: Some(code), keeps, held: base == 1, hidden: known && code >= 5 }
    }

    /// The behaviour a cell's number gives: a whole number of a byte by [`Behavior::of_code`], anything else (a fraction, a negative, a number too large, no number)
    /// as 0, with no code.
    pub fn of_number(n: f64) -> Behavior {
        let rounded = n.round();
        if n.is_finite() && (0.0..=255.0).contains(&rounded) && (n - rounded).abs() < 1.0e-9 {
            // A whole number from 0 to 255: the cast keeps it.
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            return Behavior::of_code(rounded as u8);
        }
        Behavior { code: None, ..Behavior::of_code(0) }
    }
}

/// The map from a shape's own frame (drawing units) to the page (paper inches): an affine map, the shape's and its groups' poses and the drawing scale in one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LocalFrame {
    /// The page place of the frame's (0, 0), and where its x and y unit vectors go, in paper inches.
    origin: P,
    ex: P,
    ey: P,
}

impl LocalFrame {
    /// The page place, in paper inches, of a point of the shape's frame.
    pub fn to_page(&self, q: P) -> P {
        (self.origin.0 + q.0 * self.ex.0 + q.1 * self.ey.0, self.origin.1 + q.0 * self.ex.1 + q.1 * self.ey.1)
    }

    /// The point of the shape's frame at a page place (paper inches). `None` when the frame has no area on the page (a shape of no width and no height turned to a line
    /// still has its axes: only a map that folds the plane has no inverse) or the answer is not a finite number.
    pub fn to_local(&self, p: P) -> Option<P> {
        let det = self.ex.0 * self.ey.1 - self.ey.0 * self.ex.1;
        if !det.is_finite() || det.abs() < 1.0e-18 {
            return None;
        }
        let (dx, dy) = (p.0 - self.origin.0, p.1 - self.origin.1);
        let q = ((dx * self.ey.1 - dy * self.ey.0) / det, (self.ex.0 * dy - self.ex.1 * dx) / det);
        (q.0.is_finite() && q.1.is_finite()).then_some(q)
    }
}

/// One `Control` row of a shape, as a handle.
#[derive(Clone, Debug, PartialEq)]
pub struct ControlHandle {
    /// The row's place in the section, from 0 (the specs' H1 is 0).
    pub index: usize,
    /// The row's key, what its cells are written by.
    pub row: RowKey,
    /// `X` and `Y` in the shape's frame (drawing units, inches in the model).
    pub local: P,
    /// Where it is on the page, in paper inches.
    pub at: P,
    pub x: Behavior,
    pub y: Behavior,
    /// Whether the handle is drawn and dragged: neither behaviour hides it and its place is a finite number within [`MAX_COORD`]. A shape that hides
    /// its handles (`NoCtlHandles`) is told by [`Controls::shown`].
    pub visible: bool,
    /// `CanGlue` is not 0 (a missing cell is 0).
    pub can_glue: bool,
    /// The row's tip (`Prompt`): what hovering it shows.
    pub tip: String,
}

impl ControlHandle {
    /// The handle moves along the shape's x axis.
    pub fn drag_x(&self) -> bool {
        !self.x.held
    }

    /// The handle moves along the shape's y axis.
    pub fn drag_y(&self) -> bool {
        !self.y.held
    }

    /// The row's name as a formula spells it after `Controls.` (`Length`, `Row_1`), or `Row_<n>` for a row keyed by its `IX` alone.
    pub fn label(&self) -> String {
        match &self.row {
            RowKey::Name(name) => name.to_string(),
            RowKey::Ix(ix) => format!("Row_{}", u64::from(*ix) + 1),
        }
    }
}

/// The control handles of one shape.
#[derive(Clone, Debug, PartialEq)]
pub struct Controls {
    pub page: u32,
    pub id: u32,
    /// The shape offers its handles: its `NoCtlHandles` is 0.
    pub shown: bool,
    /// The map from the shape's frame to the page.
    pub frame: LocalFrame,
    pub handles: Vec<ControlHandle>,
}

/// The place a handle comes to when it is asked to go to `to` (a point of the shape's frame): held on each axis its row holds.
pub fn constrained(handle: &ControlHandle, to: P) -> P {
    (if handle.drag_x() { to.0 } else { handle.local.0 }, if handle.drag_y() { to.1 } else { handle.local.1 })
}

fn control_addr(row: &RowKey, cell: &str) -> CellAddr {
    CellAddr::in_row("Control", None, row.clone(), cell)
}

/// The control handles of shape `id` of `page`.
pub fn controls_of(doc: &Document, page: u32, id: u32) -> Result<Controls, Problem> {
    let reader = Reader::new(doc);
    // The session's index of the page finds the shape, not a walk of the page (the window asks this once for each revision of the shape selected).
    let at = super::require_shape_indexed(doc, page, id)?;
    read_controls(&reader, page, id, &at)
}

fn read_controls(reader: &Reader<'_>, page: u32, id: u32, at: &ShapeRef) -> Result<Controls, Problem> {
    let sheet = SheetRef::Shape(at.clone());
    let per_inch = units_per_inch(reader.doc(), page);
    let up = |q: P| {
        let p = reader.to_page(at, q);
        (p.0 / per_inch, p.1 / per_inch)
    };
    let origin = up((0.0, 0.0));
    let (x1, y1) = (up((1.0, 0.0)), up((0.0, 1.0)));
    let frame = LocalFrame { origin, ex: (x1.0 - origin.0, x1.1 - origin.1), ey: (y1.0 - origin.0, y1.1 - origin.1) };
    let shown = reader.number(&sheet, "NoCtlHandles") == 0.0;
    let section = SectionKey::new("Control", None);
    let rows = match reader.resolver().effective_rows_within(&sheet, &section, MAX_CONTROL_ROWS) {
        None => Vec::new(),
        Some(Ok(rows)) => rows,
        Some(Err(count)) => {
            return Err(Problem::bad(format!("shape {id} has {count} control rows, more than the {MAX_CONTROL_ROWS} its handles are read from")));
        }
    };
    let res = reader.resolver();
    let mut handles = Vec::with_capacity(rows.len());
    for (index, row) in rows.iter().enumerate() {
        let number = |name: &str| {
            let addr = control_addr(&row.key, name);
            row.cells.iter().find(|(n, _)| n.as_str() == name).and_then(|(_, found)| reader.worked().number_of(&sheet, &addr, found))
        };
        let local = (number("X").unwrap_or(0.0), number("Y").unwrap_or(0.0));
        let (x, y) = (Behavior::of_number(number("XCon").unwrap_or(0.0)), Behavior::of_number(number("YCon").unwrap_or(0.0)));
        let within = |v: f64| v.is_finite() && v.abs() <= MAX_COORD;
        let at = frame.to_page(local);
        let placed = within(local.0) && within(local.1) && at.0.is_finite() && at.1.is_finite();
        let tip = tip_of(res, &sheet, &row.key);
        handles.push(ControlHandle {
            index,
            row: row.key.clone(),
            local,
            at,
            x,
            y,
            visible: placed && !x.hidden && !y.hidden,
            can_glue: number("CanGlue").is_some_and(|n| n != 0.0),
            tip,
        });
    }
    Ok(Controls { page, id, shown, frame, handles })
}

/// The text of a row's `Prompt` cell, with no quotation marks; empty when it holds none.
fn tip_of(res: &Resolver<'_>, sheet: &SheetRef, row: &RowKey) -> String {
    res.resolve(sheet, &control_addr(row, "Prompt"))
        .and_then(|found| found.value.cell.and_then(|cell| cell.value.as_ref().map(|v| v.text().to_owned())))
        .unwrap_or_default()
}

/// Which row a drag names: its name, in any letter case, or its place in the section from 0.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RowAsk {
    Name(String),
    Index(usize),
}

/// Where a drag takes the handle, in paper inches on the page: to a place, or by a distance from where it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum To {
    At(P),
    By(P),
}

/// What a drag did.
#[derive(Clone, Debug, PartialEq)]
pub struct Moved {
    pub page: u32,
    pub id: u32,
    pub index: usize,
    /// The row's name (`Length`, `Row_1`).
    pub row: String,
    /// The drag changed the drawing.
    pub changed: bool,
    /// Where the handle is now, in the shape's frame and on the page.
    pub local: P,
    pub at: P,
    /// The cells a guard kept (`X`, `Y`).
    pub guarded: Vec<&'static str>,
    /// The id of the master whose own construction answered the drag, if one did.
    pub law: Option<&'static str>,
}

/// The handle of `controls` that `row` names.
fn find_row<'c>(controls: &'c Controls, row: &RowAsk) -> Result<&'c ControlHandle, Problem> {
    let found = match row {
        RowAsk::Name(name) => controls.handles.iter().find(|h| h.label().eq_ignore_ascii_case(name.trim())),
        RowAsk::Index(index) => controls.handles.get(*index),
    };
    found.ok_or_else(|| {
        let asked = match row {
            RowAsk::Name(name) => crate::error::shown(name),
            RowAsk::Index(index) => index.to_string(),
        };
        let rows: Vec<String> = controls.handles.iter().take(16).map(ControlHandle::label).collect();
        let held = if rows.is_empty() { "none".to_owned() } else { rows.join(", ") };
        Problem::bad(format!("shape {} has no control row {asked}; its rows are {held}", controls.id))
    })
}

/// Drags the control handle `row` of shape `id` of `page` to `to`, on `doc`, which the caller edits as a copy: an error leaves nothing it keeps.
pub fn move_control(doc: &mut Document, page: u32, id: u32, row: &RowAsk, to: To) -> Result<Moved, Problem> {
    let before = doc.clone();
    let controls = controls_of(doc, page, id)?;
    if !controls.shown {
        return Err(Problem::bad(format!("shape {id} hides its control handles (NoCtlHandles is not 0): none is dragged")));
    }
    let handle = find_row(&controls, row)?.clone();
    let label = handle.label();
    if !handle.visible {
        return Err(Problem::bad(format!(
            "the control handle {label} of shape {id} is hidden (its X or Y Behavior is 5 to 9, or its place is past any page): it is not dragged"
        )));
    }
    let asked = match to {
        To::At(p) => p,
        To::By(d) => (handle.at.0 + d.0, handle.at.1 + d.1),
    };
    let limit = MAX_COORD;
    if !(asked.0.is_finite() && asked.1.is_finite() && asked.0.abs() <= limit && asked.1.abs() <= limit) {
        return Err(Problem::bad(format!("the place asked is not within {limit} inches of the page's origin")));
    }
    let target = controls.frame.to_local(asked).ok_or_else(|| Problem::failed(format!("shape {id} has no area on the page to drag a handle in")))?;
    if !(target.0.abs() <= limit && target.1.abs() <= limit) {
        return Err(Problem::bad(format!("the place asked is past {limit} inches in the shape's frame")));
    }
    let raw = (target.0 - handle.local.0, target.1 - handle.local.1);
    let mut guarded = Vec::new();
    let law = match law_writes(doc, page, id, &label, raw)? {
        Some((master, writes)) => {
            super::sheet::apply(doc, &writes, true)
                .map_err(|problem| Problem { message: format!("the drag of {label}: {}", problem.message), ..problem })?;
            Some(master)
        }
        None => {
            let to = constrained(&handle, target);
            let at = super::require_shape(doc, page, id)?;
            let sheet = SheetRef::Shape(at);
            for (axis, size, from, now) in [("X", "Width", handle.local.0, to.0), ("Y", "Height", handle.local.1, to.1)] {
                if (now - from).abs() <= SAME_PLACE {
                    continue;
                }
                let keeps = if axis == "X" { handle.x.keeps } else { handle.y.keeps };
                if write_axis(doc, &sheet, &control_addr(&handle.row, axis), keeps, size, now)? == WriteOutcome::KeptGuarded {
                    guarded.push(axis);
                }
            }
            if !super::sheet::changed_pages(&before, doc).is_empty() {
                settle(doc, &before, page, &[id], &[])?;
            }
            None
        }
    };
    let after = controls_of(doc, page, id)?;
    let now = after.handles.get(handle.index).map_or((handle.local, handle.at), |h| (h.local, h.at));
    let changed = doc != &before;
    Ok(Moved { page, id, index: handle.index, row: label, changed, local: now.0, at: now.1, guarded, law })
}

/// The writes a built-in master makes of the drag of its row `row` by `raw` (the local distance asked), with the master's id. `None` when the shape is no
/// instance of such a master, or the master leaves the row to the generic drag.
fn law_writes(doc: &Document, page: u32, id: u32, row: &str, raw: P) -> Result<Option<(&'static str, Vec<super::sheet::Write>)>, Problem> {
    let Some(spec) = crate::stencil::builtin_of_shape(doc, page, id) else { return Ok(None) };
    let Some(answer) = spec.control_drag_writes(doc, page, id, row, raw) else { return Ok(None) };
    let writes = writes_of(&answer)?;
    Ok((!writes.is_empty()).then_some((spec.id, writes)))
}

/// The writes of a `sheet.set_cells` request a master's construction gives (`{writes: [{page, id, cell, formula, force}]}`).
fn writes_of(answer: &Value) -> Result<Vec<super::sheet::Write>, Problem> {
    let items = answer.get("writes").and_then(Value::as_array).ok_or_else(|| Problem::failed("the master's construction gave no writes"))?;
    if items.len() > super::sheet::MAX_WRITES {
        return Err(Problem::failed(format!("the master's construction gives more than {} writes", super::sheet::MAX_WRITES)));
    }
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        let Value::Object(map) = item else { return Err(Problem::failed("a write of the master's construction is not an object")) };
        let keys = json_object(
            map.iter().filter(|(k, _)| matches!(k.as_str(), "page" | "id" | "master" | "style" | "document")).map(|(k, v)| (k.clone(), v.clone())),
        );
        let target = crate::sheetview::Target::from_params(&Value::Object(keys)).map_err(Problem::failed)?;
        let cell = map.get("cell").and_then(Value::as_str).ok_or_else(|| Problem::failed("a write of the master's construction names no cell"))?;
        let addr =
            diacraft_calc::cell_address(cell).map_err(|e| Problem::failed(format!("the master's construction names a cell that is none: {e}")))?;
        let text = map.get("formula").and_then(Value::as_str).unwrap_or_default().to_owned();
        let force = map.get("force").and_then(Value::as_bool).unwrap_or(false);
        out.push(super::sheet::Write { target, addr, text, force });
    }
    Ok(out)
}

/// Writes one axis of a handle at `now` (drawing units) by its behaviour: a formula that keeps the behaviour, or a length; a `BOUND` or `SETATREF` cell takes
/// the number through its own rule. → what the write did (a guard keeps the cell).
fn write_axis(doc: &mut Document, sheet: &SheetRef, addr: &CellAddr, keeps: Keeps, size_cell: &str, now: f64) -> Result<WriteOutcome, Problem> {
    let size = Reader::new(doc).number(sheet, size_cell);
    let formula = if redirects(doc, sheet, addr) { None } else { placed_formula(keeps, size_cell, size, now) };
    let outcome = match formula {
        Some(text) => {
            let parsed = diacraft_formula::parse(&text);
            doc.write_cell(sheet, addr, CellEdit::Formula { formula: Arc::new(parsed), value: None }, WriteOrigin::Drawing)?
        }
        None => diacraft_calc::write_value(doc, sheet, addr, &Quantity::new(now, Unit::Inch), WriteOrigin::Drawing)?,
    };
    Ok(outcome)
}

/// Whether the cell's formula passes a written number on (`BOUND` or `SETATREF`, as the drawing write reads it: `diacraft_calc::write_value`).
fn redirects(doc: &Document, sheet: &SheetRef, addr: &CellAddr) -> bool {
    let res = Resolver::new(doc);
    let Some(found) = res.resolve(sheet, addr) else { return false };
    let Some(cell) = found.formula.cell else { return false };
    let FormulaSlot::Local(formula) = &cell.formula else { return false };
    matches!(&formula.ast, Ok(Expr::Call(call)) if call.qualifiers.is_empty() && (call.is("BOUND") || call.is("SETATREF")))
}

/// The formula that puts a handle at `now` on an axis of `size` and keeps it there by `keeps` through a resize; `None` for a plain length (behaviour 2, and a share of a
/// size of 0). Numbers keep every digit (a residue of rounding would never be worked out again).
pub fn placed_formula(keeps: Keeps, size_cell: &str, size: f64, now: f64) -> Option<String> {
    if !(size.is_finite() && now.is_finite()) {
        return None;
    }
    match keeps {
        Keeps::Proportion => {
            let share = now / size;
            (size != 0.0 && share.is_finite()).then(|| format!("{size_cell}*{}", digits(share)))
        }
        Keeps::Middle => Some(format!("{size_cell}*0.5{} in", signed(now - size / 2.0))),
        Keeps::High => Some(format!("{size_cell}{} in", signed(now - size))),
        Keeps::Low => None,
    }
}

/// A number with every digit it needs to be read back the same, never `-0`.
fn digits(n: f64) -> String {
    let n = if n == 0.0 { 0.0 } else { n };
    format!("{n}")
}

/// A number with its sign before it, `+` or `-`.
fn signed(n: f64) -> String {
    if n < 0.0 { format!("-{}", digits(-n)) } else { format!("+{}", digits(n)) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ctrl_r3_the_ten_behaviours_and_an_unknown_one() {
        let table = [
            (0, Keeps::Proportion, false, false),
            (1, Keeps::Proportion, true, false),
            (2, Keeps::Low, false, false),
            (3, Keeps::Middle, false, false),
            (4, Keeps::High, false, false),
            (5, Keeps::Proportion, false, true),
            (6, Keeps::Proportion, true, true),
            (7, Keeps::Low, false, true),
            (8, Keeps::Middle, false, true),
            (9, Keeps::High, false, true),
            // 11 is kept and read as 0.
            (11, Keeps::Proportion, false, false),
        ];
        for (code, keeps, held, hidden) in table {
            let b = Behavior::of_code(code);
            assert_eq!((b.keeps, b.held, b.hidden), (keeps, held, hidden), "{code}");
            assert_eq!(Behavior::of_number(f64::from(code)), b);
        }
        for odd in [f64::NAN, -1.0, 2.5, 1.0e9, f64::INFINITY] {
            let b = Behavior::of_number(odd);
            assert_eq!((b.code, b.keeps, b.held, b.hidden), (None, Keeps::Proportion, false, false), "{odd}");
        }
    }

    #[test]
    fn a_frame_carries_a_point_to_the_page_and_back() {
        // Turned a quarter to the left about (3, 1), at a scale of 2 drawing inches to the paper inch.
        let frame = LocalFrame { origin: (3.0, 1.0), ex: (0.0, 0.5), ey: (-0.5, 0.0) };
        assert_eq!(frame.to_page((2.0, 0.0)), (3.0, 2.0));
        let back = frame.to_local((2.5, 2.0)).unwrap();
        assert!((back.0 - 2.0).abs() < 1e-12 && (back.1 - 1.0).abs() < 1e-12, "{back:?}");
        let flat = LocalFrame { origin: (0.0, 0.0), ex: (1.0, 0.0), ey: (2.0, 0.0) };
        assert_eq!(flat.to_local((1.0, 1.0)), None);
    }

    #[test]
    fn a_placed_formula_keeps_its_behaviour_and_every_digit() {
        assert_eq!(placed_formula(Keeps::Proportion, "Width", 2.0, 0.5).as_deref(), Some("Width*0.25"));
        assert_eq!(placed_formula(Keeps::Proportion, "Height", 0.0, 0.5), None, "a share of nothing is a length");
        assert_eq!(placed_formula(Keeps::Low, "Width", 2.0, 0.5), None);
        assert_eq!(placed_formula(Keeps::Middle, "Width", 2.0, 1.5).as_deref(), Some("Width*0.5+0.5 in"));
        assert_eq!(placed_formula(Keeps::Middle, "Width", 2.0, 0.5).as_deref(), Some("Width*0.5-0.5 in"));
        assert_eq!(placed_formula(Keeps::High, "Width", 2.0, 1.5).as_deref(), Some("Width-0.5 in"));
        assert_eq!(placed_formula(Keeps::High, "Width", 2.0, 2.5).as_deref(), Some("Width+0.5 in"));
        assert_eq!(placed_formula(Keeps::Proportion, "Width", 3.0, 1.0).as_deref(), Some(format!("Width*{}", 1.0 / 3.0)).as_deref());
        assert_eq!(placed_formula(Keeps::Middle, "Width", 2.0, f64::NAN), None);
        assert_eq!(digits(-0.0), "0");
    }

    #[test]
    fn a_width_under_the_same_place_threshold_is_still_a_share() {
        let formula = placed_formula(Keeps::Proportion, "Width", 5.0e-10, 2.5e-10).expect("a width that is not zero is still a share");
        assert!(formula.starts_with("Width*"), "{formula}");
    }

    #[test]
    fn a_plan_past_the_write_cap_is_refused_not_cut() {
        let one = serde_json::json!({ "page": 1, "cell": "Width", "formula": "1" });
        let mut items = vec![one; crate::draw::sheet::MAX_WRITES];
        items.push(serde_json::json!({ "page": 1, "cell": "Width", "formula": "1" }));
        let answer = serde_json::json!({ "writes": items });
        let refused = match writes_of(&answer) {
            Ok(writes) => panic!("a plan past the cap was cut to {} writes", writes.len()),
            Err(problem) => problem,
        };
        assert!(refused.message.contains("4096"), "{}", refused.message);
    }

    #[test]
    fn a_held_axis_stays_and_a_free_one_follows() {
        let handle = ControlHandle {
            index: 0,
            row: RowKey::name("Length"),
            local: (1.0, 0.0),
            at: (0.0, 0.0),
            x: Behavior::of_code(2),
            y: Behavior::of_code(1),
            visible: true,
            can_glue: true,
            tip: String::new(),
        };
        assert_eq!(constrained(&handle, (1.5, 0.7)), (1.5, 0.0));
        assert_eq!(handle.label(), "Length");
        let ix = ControlHandle { row: RowKey::Ix(0), ..handle };
        assert_eq!(ix.label(), "Row_1");
    }
}
