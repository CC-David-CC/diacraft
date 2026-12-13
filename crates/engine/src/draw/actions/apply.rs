//! Running a declared behaviour (ours): the writes of an effect on the shape whose menu was chosen, all or nothing, on a copy of the drawing the caller drops on an error.
//!
//! * A shape on a locked layer is refused, and so is a group with a member on one.
//! * A cell an effect writes must be on the shape; `GUARD` is honoured (the write of the ShapeSheet window, without `force`); a cell that holds what the effect would write is not written.
//! * A `Checked` cell follows a choice or a toggle only where it holds a constant: a formula follows what it names.
//! * Every number read from the drawing is held to a finite range before it is used.

use diacraft_doc::{CellAddr, Document, Resolver, RowKey, SectionKey, SheetRef};
use diacraft_formula::Expr;

use super::own::{Behaviour, Bound, Literal, Local, MAX_STEP, RowBehaviour};
use crate::draw::sheet::{self, Write};
use crate::draw::worked::Worked;
use crate::draw::{MAX_COORD, Problem, Reader, require_shape};
use crate::sheetview::Target;
use crate::text::shown;

/// A size within this of the default one is the default one.
const SAME_SIZE: f64 = 1e-9;

/// The shape an effect edits.
#[derive(Clone, Copy)]
struct On {
    page: u32,
    id: u32,
}

/// Does what `behaviour` says to the shape `id` of `page`; `rows` are the declared rows of its menu (the group of a choice is among them) and `above` the floor of the `ID`s of any shape it
/// makes (`Session::id_floor`). → the containers on locked layers a resize passed over. A dialog writes nothing.
pub(crate) fn run(
    doc: &mut Document,
    (page, id): (u32, u32),
    row: &str,
    behaviour: Behaviour,
    rows: &[RowBehaviour],
    above: u32,
) -> Result<Vec<u32>, Problem> {
    let on = On { page, id };
    if matches!(behaviour, Behaviour::Open(_)) {
        return Ok(Vec::new());
    }
    refuse_locked(doc, on)?;
    match behaviour {
        Behaviour::Open(_) => {}
        Behaviour::RestoreDefaultSize => return restore_default_size(doc, on),
        Behaviour::Choose { cell, value } => {
            let mut writes = Vec::new();
            put(doc, on, cell, value, &mut writes)?;
            for other in rows {
                if let Behaviour::Choose { cell: theirs, .. } = other.behaviour
                    && theirs == cell
                {
                    check(doc, on, other.row, other.row.eq_ignore_ascii_case(row), &mut writes)?;
                }
            }
            write(doc, writes)?;
        }
        Behaviour::Toggle { cell } => {
            let turned = number(doc, on, cell)? == 0.0;
            let mut writes = Vec::new();
            put(doc, on, cell, Literal::Bool(turned), &mut writes)?;
            check(doc, on, row, turned, &mut writes)?;
            write(doc, writes)?;
        }
        Behaviour::Step { cell, by, low, high, wrap } => {
            let next = stepped(doc, on, cell, by, low, high, wrap)?;
            let mut writes = Vec::new();
            put(doc, on, cell, Literal::Number(next), &mut writes)?;
            write(doc, writes)?;
        }
        Behaviour::Run(handler) => {
            let before = doc.clone();
            (handler.run)(doc, page, id)?;
            crate::draw::settle(doc, &before, page, &[id], &[])?;
        }
        Behaviour::Make(maker) => {
            let before = doc.clone();
            (maker.run)(doc, page, id, above)?;
            crate::draw::settle(doc, &before, page, &[id], &[])?;
        }
    }
    Ok(Vec::new())
}

/// Writes each value to its cell of the shape `id` of `page`, all or nothing, leaving a cell that holds its value already: what a [`Behaviour::Run`] handler does that sets more than one cell.
pub(crate) fn set(doc: &mut Document, page: u32, id: u32, values: &[(Local, Literal)]) -> Result<(), Problem> {
    let on = On { page, id };
    let mut writes = Vec::new();
    for &(cell, value) in values {
        put(doc, on, cell, value, &mut writes)?;
    }
    write(doc, writes)
}

/// Refuses a shape on a locked layer, and a group that holds a member on one.
fn refuse_locked(doc: &Document, on: On) -> Result<(), Problem> {
    if let Some((id, layer)) = crate::draw::layers::first_locked(doc, on.page, &[on.id])? {
        return Err(Problem::bad(crate::draw::layers::locked_words(id, &layer)));
    }
    crate::draw::layers::refuse_locked_member(doc, on.page, &[on.id], "changed")
}

/// The address of the `Value` cell of a local row.
fn address(local: Local) -> CellAddr {
    let (section, row) = match local {
        Local::User(row) => ("User", row),
        Local::Prop(row) => ("Property", row),
    };
    CellAddr::in_row(section, None, RowKey::name(row), "Value")
}

/// The words a refusal names a local cell by.
fn label(local: Local) -> String {
    match local {
        Local::User(row) => format!("User.{}", shown(row, 64)),
        Local::Prop(row) => format!("Prop.{}", shown(row, 64)),
    }
}

/// The number and the text a cell holds, each `None` where it holds none.
type Holds = (Option<f64>, Option<String>);

/// What the cell at `addr` of the shape holds: `None` when the shape has no such cell.
fn held(doc: &Document, on: On, addr: &CellAddr) -> Result<Option<Holds>, Problem> {
    let sheet = SheetRef::Shape(require_shape(doc, on.page, on.id)?);
    let res = Resolver::new(doc);
    let Some(found) = res.resolve(&sheet, addr) else { return Ok(None) };
    if found.formula.cell.is_none() && found.value.cell.is_none() {
        return Ok(None);
    }
    let worked = Worked::new(doc);
    Ok(Some((worked.number_of(&sheet, addr, &found), worked.text_of(&sheet, addr, &found))))
}

/// Whether the cell of a choice holds its value.
pub(super) fn holds(doc: &Document, page: u32, id: u32, local: Local, value: Literal) -> Result<bool, Problem> {
    Ok(held(doc, On { page, id }, &address(local))?.is_some_and(|(number, text)| same(value, number, text.as_deref())))
}

fn same(value: Literal, number: Option<f64>, text: Option<&str>) -> bool {
    match value {
        Literal::Number(n) => number == Some(n),
        Literal::Bool(b) => number == Some(f64::from(u8::from(b))),
        Literal::Text(t) => text == Some(t),
    }
}

/// The finite number a local cell holds, or why there is none.
fn number(doc: &Document, on: On, local: Local) -> Result<f64, Problem> {
    let found = held(doc, on, &address(local))?.ok_or_else(|| Problem::failed(format!("the shape has no cell {}", label(local))))?;
    found.0.filter(|n| n.is_finite()).ok_or_else(|| Problem::failed(format!("the cell {} holds no number", label(local))))
}

fn one_write(on: On, addr: CellAddr, text: String) -> Write {
    Write { target: Target::Shape { id: on.id, page: Some(on.page), master: None }, addr, text, force: false }
}

/// Adds the write of `value` to a local cell, unless the cell holds it. A cell the shape lacks is refused.
fn put(doc: &Document, on: On, local: Local, value: Literal, writes: &mut Vec<Write>) -> Result<(), Problem> {
    let addr = address(local);
    let (number, text) = held(doc, on, &addr)?.ok_or_else(|| Problem::failed(format!("the shape has no cell {}", label(local))))?;
    if !same(value, number, text.as_deref()) {
        let written = match value {
            Literal::Number(n) => crate::stencil::number_text(n),
            Literal::Bool(b) => u8::from(b).to_string(),
            Literal::Text(t) => format!("\"{}\"", t.replace('"', "\"\"")),
        };
        writes.push(one_write(on, addr, written));
    }
    Ok(())
}

/// Adds the write that makes the `Checked` cell of the menu row `row` say `checked`, where the row has one that holds a constant.
fn check(doc: &Document, on: On, row: &str, checked: bool, writes: &mut Vec<Write>) -> Result<(), Problem> {
    let sheet = SheetRef::Shape(require_shape(doc, on.page, on.id)?);
    let res = Resolver::new(doc);
    let section = SectionKey::new("Actions", None);
    let rows = match res.effective_rows_within(&sheet, &section, super::MAX_ACTIONS) {
        None => return Ok(()),
        Some(Err(n)) => {
            return Err(Problem::failed(format!("the shape's Actions section has {n} rows, and at most {} are read", super::MAX_ACTIONS)));
        }
        Some(Ok(rows)) => rows,
    };
    let worked = Worked::new(doc);
    for effective in &rows {
        let RowKey::Name(name) = &effective.key else { continue };
        if !name.eq_ignore_ascii_case(row) {
            continue;
        }
        let view = worked.row(&sheet, &section, effective);
        let Some(found) = view.found("Checked") else { continue };
        if found.value.cell.is_none() && found.formula.cell.is_none() {
            continue;
        }
        if found.formula.cell.is_some_and(|c| c.formula.text().is_some()) {
            continue;
        }
        if super::truth(&view, "Checked") != checked {
            let addr = CellAddr::in_row("Actions", None, effective.key.clone(), "Checked");
            writes.push(one_write(on, addr, u8::from(checked).to_string()));
        }
    }
    Ok(())
}

/// Makes the writes, all or nothing.
fn write(doc: &mut Document, writes: Vec<Write>) -> Result<(), Problem> {
    if writes.is_empty() {
        return Ok(());
    }
    sheet::apply(doc, &writes, true).map(|_| ())
}

/// The value a step comes to: the cell's whole number held to the range, moved by `by`, and held to the range again or wrapped round it.
fn stepped(doc: &Document, on: On, cell: Local, by: i16, low: u16, high: Bound, wrap: bool) -> Result<f64, Problem> {
    let low = f64::from(low.min(MAX_STEP));
    // The upper end, and the cell a refusal of it names.
    let (high, from) = match high {
        Bound::Fixed(n) => (f64::from(n.min(MAX_STEP)), cell),
        Bound::Cell(other) => (number(doc, on, other)?.floor().min(f64::from(MAX_STEP)), other),
    };
    if high < low {
        return Err(Problem::failed(format!("the cell {} leaves the step no room", label(from))));
    }
    let now = number(doc, on, cell)?.clamp(low, high).round();
    let moved = now + f64::from(by);
    Ok(if wrap { low + (moved - low).rem_euclid(high - low + 1.0) } else { moved.clamp(low, high) })
}

/// The default size a `User` cell holds: a constant is a size on paper and follows `DropOnPageScale`, a formula is taken as worked out.
fn default_size(doc: &Document, on: On, row: &'static str, scale: f64) -> Result<f64, Problem> {
    let local = Local::User(row);
    let addr = address(local);
    let sheet = SheetRef::Shape(require_shape(doc, on.page, on.id)?);
    let value = number(doc, on, local)?;
    let res = Resolver::new(doc);
    let constant = res.resolve(&sheet, &addr).and_then(|found| found.formula.cell.and_then(|c| c.formula.text())).is_none_or(is_number_literal);
    let size = if constant { value * scale } else { value };
    if size > MAX_COORD || !size.is_finite() {
        return Err(Problem::failed(format!("the cell {} holds a size past what a page takes", label(local))));
    }
    if size <= 0.0 {
        return Err(Problem::failed(format!("the cell {} must hold a size more than 0", label(local))));
    }
    Ok(size)
}

/// Whether a formula is a number alone, signed or not, with or without a unit.
fn is_number_literal(text: &str) -> bool {
    let text = text.trim().trim_start_matches('=');
    match diacraft_formula::parse_with_budget(text, 4).ast {
        Ok(Expr::Number(_)) => true,
        Ok(Expr::Unary(_, operand) | Expr::Percent(operand)) => matches!(*operand, Expr::Number(_)),
        _ => false,
    }
}

/// `Width` and `Height` back to the default size, the pin where it is; one resize, as the resize command makes it.
fn restore_default_size(doc: &mut Document, on: On) -> Result<Vec<u32>, Problem> {
    let at = require_shape(doc, on.page, on.id)?;
    let sheet = SheetRef::Shape(at.clone());
    let (now, locks) = {
        let reader = Reader::new(doc);
        if reader.is_one_d(&sheet) {
            return Err(Problem::failed("a connector has no default size to go back to"));
        }
        let on_lock = |name: &str| reader.number(&sheet, name) != 0.0;
        ((reader.number(&sheet, "Width"), reader.number(&sheet, "Height")), (on_lock("LockWidth"), on_lock("LockHeight"), on_lock("LockAspect")))
    };
    let scale = {
        let factor = Reader::new(doc).number(&sheet, "DropOnPageScale");
        if factor.is_finite() && factor > 0.0 { factor } else { 1.0 }
    };
    let width = default_size(doc, on, "DefaultWidth", scale)?;
    let height = default_size(doc, on, "DefaultHeight", scale)?;
    let (new_width, new_height) = ((width - now.0).abs() > SAME_SIZE, (height - now.1).abs() > SAME_SIZE);
    if !new_width && !new_height {
        return Ok(Vec::new());
    }
    let (lock_width, lock_height, lock_aspect) = locks;
    for (held, cell) in [(lock_width && new_width, "LockWidth"), (lock_height && new_height, "LockHeight")] {
        if held {
            return Err(Problem::failed(format!("the shape's {cell} is set, so its size is not changed")));
        }
    }
    if lock_aspect && (now.0 * height - now.1 * width).abs() > SAME_SIZE * now.0.abs().max(width) {
        return Err(Problem::failed("the shape's LockAspect is set, and the default size has other proportions"));
    }
    let holds = crate::snap::hold::holds_of(doc, on.page, on.id);
    // The corner that keeps the pin: the local pin of the new size, worked out on a copy.
    let corner = {
        let mut trial = doc.clone();
        crate::draw::write_length(&mut trial, &sheet, "Width", width)?;
        crate::draw::write_length(&mut trial, &sheet, "Height", height)?;
        let local =
            |name: &str| crate::draw::shapes::evaluate_number(&trial, &sheet, name).unwrap_or_else(|| Reader::new(&trial).number(&sheet, name));
        let loc = (local("LocPinX"), local("LocPinY"));
        let reader = Reader::new(doc);
        let pose = reader.pose(&sheet);
        let back = pose.up_vector(loc);
        reader.parent_to_page(&at, (pose.pin.0 - back.0, pose.pin.1 - back.1))
    };
    crate::draw::resize_shape(doc, on.page, on.id, corner.0, corner.1, width, height)?;
    crate::draw::fit_page(doc, on.page, &[on.id])?;
    let passed = crate::draw::container::changed(doc, on.page, &[on.id])?.locked;
    crate::snap::hold::hold_shapes(doc, on.page, &[on.id], &holds)?;
    Ok(passed)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;
    use diacraft_doc::{Cell, CellAddr, RowKey};
    use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

    #[test]
    fn an_actions_section_past_the_cap_is_refused_not_read_as_no_section() {
        let mut shape = ShapeBuilder::new(1);
        for i in 0..=crate::draw::actions::MAX_ACTIONS {
            let name = format!("R{i}");
            shape = shape.set(CellAddr::in_row("Actions", None, RowKey::name(&name), "Action"), Cell::constant(diacraft_doc::Value::from_text("0")));
        }
        let doc = DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build();
        let refused = match check(&doc, On { page: 1, id: 1 }, "R0", true, &mut Vec::new()) {
            Ok(()) => panic!("an Actions section past the cap was read as no section"),
            Err(problem) => problem,
        };
        assert!(refused.message.contains("256"), "{}", refused.message);
    }
}
