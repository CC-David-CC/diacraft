//! The menu items of a dimension (of S-R7): Set As Page Default, Revert To Page Default and
//! Reset Text Position. The masters' figures and `User` rows are the family's (`family_drawing_aids/dims.rs`), which reads [`UNITS`] here.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Owner, Resolver, RowKey, ShapeRef, SheetRef, Value};

use crate::draw::actions::Handler;
use crate::draw::{Problem, Reader, settle_pages};
use crate::stencil::{number_text, stencil_of_guid};

/// The items of the Units row, in order (M10); the index of an item is the unit the text formulas read.
pub(in crate::stencil) const UNITS: &str =
    "Use Drawing Page's Units;Feet-Inch (1'-0\");Feet (1.00');Inches;Feet (1.00ft);Miles;Millimeters;Centimeters;Meters;Kilometers";

/// The unit DiaCraft adds for a foot page's own units: feet with decimal inches.
pub(in crate::stencil) const FEET_DECIMAL_INCHES: u8 = 10;

fn number(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n)))
}

fn formula(text: &str) -> Cell {
    Cell::with_formula(text, None)
}

fn missing(id: u32, page: u32) -> Problem {
    Problem::bad(format!("shape {id} is not on page {page}"))
}

/// Where shape `id` of `page` is, and the stencil of its master.
fn read(doc: &Document, page: u32, id: u32) -> Result<(ShapeRef, Option<&'static str>), Problem> {
    let at = doc.find_shape(Owner::Page(page), id).ok_or_else(|| missing(id, page))?;
    let stencil = doc
        .shape(&at)
        .and_then(|s| s.master)
        .and_then(|m| doc.master(m))
        .and_then(|m| m.raw.get("BaseID").or(m.unique_id.as_deref()).and_then(stencil_of_guid));
    Ok((at, stencil))
}

/// The value of a cell of a sheet, as it is held or inherited.
fn held<'a>(doc: &'a Document, sheet: &SheetRef, addr: &CellAddr) -> Option<&'a Value> {
    Resolver::new(doc).resolve(sheet, addr)?.value.cell?.value.as_ref()
}

fn prop_text(doc: &Document, sheet: &SheetRef, row: &str) -> String {
    held(doc, sheet, &CellAddr::in_row("Property", None, RowKey::name(row), "Value")).map(|v| v.text().to_owned()).unwrap_or_default()
}

fn user_number(doc: &Document, sheet: &SheetRef, row: &str) -> f64 {
    Reader::new(doc).addr_number(sheet, &CellAddr::in_row("User", None, RowKey::name(row), "Value"))
}

/// The page rows a shape of `stencil` reads.
fn prefix_of(stencil: Option<&str>) -> &'static str {
    if stencil == Some("dimensioning-architectural") { "DimArch" } else { "DimEng" }
}

/// Set As Page Default: the shape's unit, precision and unit display become the page's for its stencil.
fn set_page_default(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    let (at, stencil) = read(doc, page, id)?;
    let sheet = SheetRef::Shape(at);
    let prefix = prefix_of(stencil);
    let chosen = user_number(doc, &sheet, "UnitIndex");
    // The page's own unit where the shape takes it: its drawing unit, as the shape reads it.
    let unit = if chosen > 0.0 { chosen } else { page_drawing_unit(doc, page) };
    let precision = prop_text(doc, &sheet, "Precision");
    let show = user_number(doc, &sheet, "ShowUnit");
    let before = doc.clone();
    let slot = doc.pages.iter().position(|p| p.id == page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    let target = doc.pages.get_mut(slot).ok_or_else(|| Problem::failed("the page went away"))?;
    let sheet = Arc::make_mut(&mut Arc::make_mut(target).sheet);
    for (row, cell) in
        [("Units", number(unit)), ("Precision", Cell::constant(Value::from_text(&precision)).with_unit("STR")), ("ShowUnits", number(show))]
    {
        sheet
            .set_cell(&CellAddr::in_row("User", None, RowKey::name(&format!("{prefix}{row}")), "Value"), cell)
            .map_err(|e| Problem::failed(e.to_string()))?;
    }
    settle_pages(doc, &before)?;
    super::fields::refresh_page(doc, page);
    Ok(())
}

/// The index of the drawing unit of `page` in the list of [`UNITS`].
fn page_drawing_unit(doc: &Document, page: u32) -> f64 {
    let unit =
        doc.page(page).and_then(|p| p.sheet.cell("DrawingScale").and_then(|c| c.unit.as_deref().map(str::to_ascii_uppercase))).unwrap_or_default();
    match unit.as_str() {
        "FT" | "F_I" => f64::from(FEET_DECIMAL_INCHES),
        "MI" => 5.0,
        "MM" => 6.0,
        "CM" => 7.0,
        "M" => 8.0,
        "KM" => 9.0,
        _ => 3.0,
    }
}

/// Revert To Page Default: the page's precision and unit display become the shape's, unless its Units names a unit of its own that is not the page's default: that
/// dimension keeps its rows. The Units row is never written.
fn revert_to_page_default(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    let (at, stencil) = read(doc, page, id)?;
    let sheet = SheetRef::Shape(at.clone());
    let prefix = prefix_of(stencil);
    let Some(page_sheet) = doc.page(page).map(|p| SheetRef::Page(p.id)) else { return Err(Problem::bad(format!("there is no page {page}"))) };
    let reader = Reader::new(doc);
    let row = |name: &str| CellAddr::in_row("User", None, RowKey::name(&format!("{prefix}{name}")), "Value");
    if !reader.is_set(&page_sheet, &row("Units")) {
        // No default of the stencil on the page: nothing to take.
        return Ok(());
    }
    let unit = reader.addr_number(&page_sheet, &row("Units"));
    let precision = held(doc, &page_sheet, &row("Precision")).map(|v| v.text().to_owned()).unwrap_or_else(|| "0.00".to_owned());
    let show = reader.addr_number(&page_sheet, &row("ShowUnits"));
    let items: Vec<&str> = UNITS.split(';').collect();
    let unit_item = items.get(unit as usize).filter(|_| unit >= 1.0 && unit < items.len() as f64).copied().unwrap_or(items[0]);
    let own_units = prop_text(doc, &sheet, "Units");
    if !own_units.is_empty() && own_units != items[0] && own_units != unit_item {
        // An explicit unit of its own: its text stays as it is.
        return Ok(());
    }
    let writes = [("Precision", precision), ("UnitsDisplay", if show > 0.0 { "Show Units".to_owned() } else { "Don't Show Units".to_owned() })];
    let before = doc.clone();
    let mut changed = false;
    let now: Vec<String> = writes.iter().map(|(name, _)| prop_text(doc, &sheet, name)).collect();
    {
        let shape = crate::draw::shape_mut(doc, page, &at.path).ok_or_else(|| missing(id, page))?;
        for ((name, text), was) in writes.into_iter().zip(now) {
            let addr = CellAddr::in_row("Property", None, RowKey::name(name), "Value");
            let same = was == text;
            if !same {
                Arc::make_mut(&mut shape.sheet)
                    .set_cell(&addr, Cell::constant(Value::from_text(&text)).with_unit("STR"))
                    .map_err(|e| Problem::failed(e.to_string()))?;
                changed = true;
            }
        }
    }
    if changed {
        settle_pages(doc, &before)?;
        super::fields::refresh_page(doc, page);
    }
    Ok(())
}

/// Reset Text Position: the text handle back to its place over the middle of the dimension line.
fn reset_text_position(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    let (at, _) = read(doc, page, id)?;
    let before = doc.clone();
    {
        let shape = crate::draw::shape_mut(doc, page, &at.path).ok_or_else(|| missing(id, page))?;
        let sheet = Arc::make_mut(&mut shape.sheet);
        for (cell, text) in [("X", "Width*0.5"), ("Y", "Controls.Row_1.Y")] {
            sheet
                .set_cell(&CellAddr::in_row("Control", None, RowKey::name("Row_2"), cell), formula(text).with_unit("IN"))
                .map_err(|e| Problem::failed(e.to_string()))?;
        }
    }
    settle_pages(doc, &before)
}

pub(in crate::stencil) const SET_PAGE_DEFAULT: Handler = Handler { key: "set_as_page_default", word: "set_as_page_default", run: set_page_default };
pub(in crate::stencil) const REVERT_TO_PAGE_DEFAULT: Handler =
    Handler { key: "revert_to_page_default", word: "revert_to_page_default", run: revert_to_page_default };
pub(in crate::stencil) const RESET_TEXT_POSITION: Handler =
    Handler { key: "reset_text_position", word: "reset_text_position", run: reset_text_position };
