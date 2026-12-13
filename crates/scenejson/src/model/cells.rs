//! Original cell constructors, charged before allocation.
use crate::{ImportError, work::Budget};
use diacraft_doc::{Cell, CellName, Cells, Value};
pub(crate) fn put(cells: &mut Cells, name: &str, n: f64, unit: Option<&str>, budget: &mut Budget<'_>) -> Result<(), ImportError> {
    budget.model(768)?;
    // A value that is no number is refused, never kept as the text "NaN".
    if !n.is_finite() {
        return Err(crate::scene::bad_number());
    }
    // Nine places, the precision the engine writes shares in, written as the model writes any number it makes.
    let rounded = (n * 1e9).round() / 1e9 + 0.0;
    let value = Value::from_number(if rounded.is_finite() { rounded } else { n }).ok_or_else(crate::scene::bad_number)?;
    let mut cell = Cell::constant(value);
    if let Some(unit) = unit {
        cell = cell.with_unit(unit);
    }
    cells.insert(CellName::new(name), cell);
    Ok(())
}
pub(crate) fn formula(cells: &mut Cells, name: &str, source: &str, n: f64, budget: &mut Budget<'_>) -> Result<(), ImportError> {
    budget.model(2048)?;
    cells.insert(CellName::new(name), Cell::with_formula(source, Some(Value::from_text(&format!("{:.9}", n)))));
    Ok(())
}

pub(crate) fn text(cells: &mut Cells, name: &str, value: &str, budget: &mut Budget<'_>) -> Result<(), ImportError> {
    budget.model(768 + u64::try_from(value.len()).map_err(|_| ImportError::limit())? * 4)?;
    cells.insert(CellName::new(name), Cell::constant(Value::from_text(value)));
    Ok(())
}

#[cfg(test)]
mod tests;
