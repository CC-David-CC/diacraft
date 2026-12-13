//! The formatting the next shapes drawn take (the census's F388 and F390; owner ruling Q31, 2026-11-29).
//!
//! **What a press does with nothing selected**: the Font, Paragraph and Shape Styles controls set what the next shapes drawn take, each press one undo step named after the control,
//! and a shape already on the page is not changed. Which cells hold it the census did not see, so the design is ours:
//!
//! * **Our rule: the place.** The formatting is a DiaCraft-owned default style: **ShapeSheet cells held in DiaCraft's own data**, the child [`NEXT_SHAPE_CHILD`] of the `Data`
//!   element, written as a sheet is written (`Cell` elements with `N`, `V`, `U`, `E` and `F`, and `Section` elements of `Row`s of them), in DiaCraft's
//!   namespace. It holds only what was set: direct cells (the fill, the line, the vertical alignment) and the cells of the rows of the sections a format writes ([`SECTIONS`]: `Character`
//!   row 0, `Paragraph` row 0, the `User` row of a dash style, the stops of a gradient), at most [`MAX_NEXT_CELLS`]. **It is no style sheet of the drawing** (lead's ruling, 2026-11-29: other
//!   programs must not list it among the drawing's styles), and **no shape is linked to it**: a shape drawn takes a copy of its cells, so a later press never changes a shape already drawn.
//!   It travels with the drawing as DiaCraft's data does: `.diacraft` holds the whole model, a VSDX file holds it in DiaCraft's solution part, and an `.odg` file in DiaCraft's extension. A
//!   cell the data holds that is not of that list (another section, a frame cell, an event) is not read.
//! * **Our rule: what a press writes.** The press is made on a **probe**: the shape the Rectangle tool would draw now, on a page of a copy of the drawing that has the page's sheet and
//!   background (so its theme and its scale) and no shape, with the page's theme put on it as a drawn shape takes it and the next shape's cells. The format commands' own code
//!   (`format_shapes`, `format_text`) formats the probe, and each cell of the probe that the format changed or added is written into the data. So a press with nothing selected writes exactly
//!   what the same press writes on a shape, a toggle reads what the next shape has, a step of the size or the indent goes from it, and a face or a line end's master the press needs is added to
//!   the drawing as the press on a shape adds it.
//! * **Our rule, provisional: which shapes take it.** A shape drawn with a tool of Drawing Tools (Rectangle, Ellipse, Line, Freeform, Arc and Pencil: `shape.draw`) takes the cells,
//!   in the step that draws it, after the page's theme. A shape dropped from a stencil, pasted, inserted, or made by the Text, Connector or Text Block tool does not: the census drew a
//!   rectangle, and whether a dropped shape takes it is still being checked (census). A path carried on with `continue` is not a new shape and takes nothing.
//! * **What the controls show with nothing selected** is the probe's look ([`next_shape_look`]): the Font Size box shows 12 in a new drawing and 18 after 18 is set, and Bold shows pressed after
//!   Bold.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Lookup, Page, RawAttrs, RawElement, RawNode, RowKey, Sheet};

use super::{ShapeFormat, ShapeLook, TextFormat, format_shapes, format_text, look_of, recalculate};
use crate::draw::pen::edit::add_drawn_shape_above;
use crate::draw::pen::{self, Settings, Tool};
use crate::draw::{Problem, require_shape, shape_mut};

/// The child of DiaCraft's data that holds the next shape's cells.
pub const NEXT_SHAPE_CHILD: &str = "next_shape";

/// The most cells the next shape holds. The controls write a few dozen; a press that would pass this is refused in words, and a file's data is read up to it.
pub const MAX_NEXT_CELLS: usize = 512;

/// The most formula nodes the read of the next shape's cells may parse, for all of them.
const FORMULA_BUDGET: usize = 65_536;

/// The most elements of the data's child a read looks at, whatever they are.
const MOST_ELEMENTS: usize = 4 * MAX_NEXT_CELLS;

/// The sections whose rows the next shape holds: those a format of the controls writes (the runs and paragraphs of the text, the `User` row that names a dash style, the stops of a
/// gradient whose transparency is set, the tab stops a paragraph has).
const SECTIONS: &[&str] = &["Character", "Paragraph", "User", "FillGradient", "LineGradient", "Tabs"];

/// The cells of a drawn shape's frame and text block (`stencil/drawn.rs`), which no format writes: never taken from the probe or given to a shape.
const FRAME_CELLS: &[&str] = &[
    "PinX",
    "PinY",
    "Width",
    "Height",
    "LocPinX",
    "LocPinY",
    "Angle",
    "FlipX",
    "FlipY",
    "ResizeMode",
    "TxtPinX",
    "TxtPinY",
    "TxtWidth",
    "TxtHeight",
    "TxtLocPinX",
    "TxtLocPinY",
    "TxtAngle",
];

/// The cells that say what a style is and are not a shape's to take.
const STYLE_ONLY_CELLS: &[&str] = &["EnableLineProps", "EnableFillProps", "EnableTextProps", "HideForApply"];

/// Whether a direct cell called `name` is one the next shape holds: not the frame, not a style's own, not an event.
fn taken_direct(name: &str) -> bool {
    !FRAME_CELLS.contains(&name) && !STYLE_ONLY_CELLS.contains(&name) && !name.starts_with("Event")
}

/// A name without its prefix.
fn local(name: &str) -> &str {
    name.rsplit_once(':').map_or(name, |(_, local)| local)
}

/// The cells `sheet` holds itself that a shape takes (the direct cells [`taken_direct`] allows, and the cells of the rows of [`SECTIONS`]), each with its address, at most `most`.
fn held_cells(sheet: &Sheet, most: usize) -> Vec<(CellAddr, Cell)> {
    let mut out: Vec<(CellAddr, Cell)> = Vec::new();
    for (name, cell) in &sheet.cells {
        if out.len() >= most {
            return out;
        }
        if taken_direct(name.as_str()) {
            out.push((CellAddr::direct(name.as_str()), cell.clone()));
        }
    }
    for section in &sheet.sections {
        let name = section.name.as_str();
        if section.del || !SECTIONS.contains(&name) {
            continue;
        }
        for (cell_name, cell) in &section.cells {
            if out.len() >= most {
                return out;
            }
            out.push((CellAddr::in_section(name, section.ix, cell_name.as_str()), cell.clone()));
        }
        for row in section.rows.iter() {
            if row.del {
                continue;
            }
            let Some(key) = row.key(name) else { continue };
            for (cell_name, cell) in &row.cells {
                if out.len() >= most {
                    return out;
                }
                out.push((CellAddr::in_row(name, section.ix, key.clone(), cell_name.as_str()), cell.clone()));
            }
        }
    }
    out
}

/// A cell of the data as the model holds a cell: its `F`, `V`, `U` and `E`, the formula parsed within `budget`.
fn cell_of(el: &RawElement, budget: &mut usize) -> Cell {
    let get = |name: &str| el.attrs.get(name);
    Cell::read(get("F"), get("V"), get("U"), get("E"), budget)
}

/// The key of a `Row` element of the data: its `IX` when it has a number there, else its `N`.
fn row_key(el: &RawElement) -> Option<RowKey> {
    match el.attrs.get("IX").and_then(|ix| ix.trim().parse::<u32>().ok()) {
        Some(ix) => Some(RowKey::Ix(ix)),
        None => el.attrs.get("N").filter(|n| !n.is_empty()).map(RowKey::name),
    }
}

/// The elements among `nodes`.
fn elements(nodes: &[RawNode]) -> impl Iterator<Item = &RawElement> {
    nodes.iter().filter_map(|node| match node {
        RawNode::Element(el) => Some(el),
        _ => None,
    })
}

/// The next shape's cells as DiaCraft's data holds them, as a sheet. **The data is a file's, so hostile**: at most [`MOST_ELEMENTS`] elements are looked at and
/// [`MAX_NEXT_CELLS`] cells kept, a formula is parsed within one budget for all, a cell with no name or a name the model refuses is left out, and a cell that is not of the list a
/// shape takes is not read. A drawing with no such data has an empty sheet.
pub(crate) fn next_sheet(doc: &Document) -> Sheet {
    let mut sheet = Sheet::default();
    let Some(child) = doc.diacraft_child(NEXT_SHAPE_CHILD) else { return sheet };
    let mut budget = FORMULA_BUDGET;
    let mut looked = 0_usize;
    let mut kept = 0_usize;
    let put = |sheet: &mut Sheet, addr: CellAddr, cell: Cell, kept: &mut usize| {
        if *kept >= MAX_NEXT_CELLS {
            return;
        }
        // A cell the model refuses (a name too long, a section past the limits) is left out, as a cell of no use.
        if sheet.set_cell(&addr, cell).is_ok() {
            *kept = kept.saturating_add(1);
        }
    };
    for el in elements(&child.children) {
        looked = looked.saturating_add(1);
        if looked > MOST_ELEMENTS {
            break;
        }
        match local(&el.name) {
            "Cell" => {
                let Some(name) = el.attrs.get("N").filter(|n| taken_direct(n)) else { continue };
                let cell = cell_of(el, &mut budget);
                put(&mut sheet, CellAddr::direct(name), cell, &mut kept);
            }
            "Section" => {
                let Some(section) = el.attrs.get("N").filter(|n| SECTIONS.contains(n)) else { continue };
                let ix = el.attrs.get("IX").and_then(|ix| ix.trim().parse::<u32>().ok());
                for inner in elements(&el.children) {
                    looked = looked.saturating_add(1);
                    if looked > MOST_ELEMENTS {
                        break;
                    }
                    match local(&inner.name) {
                        "Cell" => {
                            let Some(name) = inner.attrs.get("N").filter(|n| !n.is_empty()) else { continue };
                            let cell = cell_of(inner, &mut budget);
                            put(&mut sheet, CellAddr::in_section(section, ix, name), cell, &mut kept);
                        }
                        "Row" => {
                            let Some(key) = row_key(inner) else { continue };
                            for cell_el in elements(&inner.children) {
                                looked = looked.saturating_add(1);
                                if looked > MOST_ELEMENTS {
                                    break;
                                }
                                if local(&cell_el.name) != "Cell" {
                                    continue;
                                }
                                let Some(name) = cell_el.attrs.get("N").filter(|n| !n.is_empty()) else { continue };
                                let cell = cell_of(cell_el, &mut budget);
                                put(&mut sheet, CellAddr::in_row(section, ix, key.clone(), name), cell, &mut kept);
                            }
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }
    sheet
}

/// A `Cell` element for the data, named `name`: `N`, then `V`, `U`, `E` and `F` where the cell has them.
fn cell_node(name: &str, cell: &Cell) -> RawNode {
    let mut attrs: Vec<(&str, String)> = vec![("N", name.to_owned())];
    if let Some(value) = &cell.value {
        attrs.push(("V", value.text().to_owned()));
    }
    if let Some(unit) = &cell.unit {
        attrs.push(("U", unit.to_string()));
    }
    if let Some(error) = &cell.error {
        attrs.push(("E", error.to_string()));
    }
    if let Some(formula) = cell.formula.text() {
        attrs.push(("F", formula.to_owned()));
    }
    RawNode::Element(RawElement { name: Arc::from("Cell"), attrs: RawAttrs::from_pairs(attrs), children: Vec::new() })
}

/// The next shape's cells of `sheet` (those [`held_cells`] gives) as the elements of the data's child, as a sheet is written: the direct cells, then a `Section` for each section with
/// its cells and its `Row`s.
fn next_nodes(sheet: &Sheet) -> Vec<RawNode> {
    let mut nodes: Vec<RawNode> =
        sheet.cells.iter().filter(|(name, _)| taken_direct(name.as_str())).map(|(name, cell)| cell_node(name.as_str(), cell)).collect();
    for section in &sheet.sections {
        let name = section.name.as_str();
        if section.del || !SECTIONS.contains(&name) {
            continue;
        }
        let mut children: Vec<RawNode> = section.cells.iter().map(|(cell_name, cell)| cell_node(cell_name.as_str(), cell)).collect();
        for row in section.rows.iter().filter(|row| !row.del) {
            let key = match row.key(name) {
                Some(RowKey::Ix(ix)) => ("IX", ix.to_string()),
                Some(RowKey::Name(n)) => ("N", n.to_string()),
                None => continue,
            };
            let cells = row.cells.iter().map(|(cell_name, cell)| cell_node(cell_name.as_str(), cell)).collect();
            children.push(RawNode::Element(RawElement { name: Arc::from("Row"), attrs: RawAttrs::from_pairs([key]), children: cells }));
        }
        let mut attrs = vec![("N", name.to_owned())];
        if let Some(ix) = section.ix {
            attrs.push(("IX", ix.to_string()));
        }
        nodes.push(RawNode::Element(RawElement { name: Arc::from("Section"), attrs: RawAttrs::from_pairs(attrs), children }));
    }
    nodes
}

/// What the next shape holds, as the writes that put it on a shape: at most [`MAX_NEXT_CELLS`]. Nothing where the drawing has none.
pub fn next_cells(doc: &Document) -> Vec<(CellAddr, Cell)> {
    held_cells(&next_sheet(doc), MAX_NEXT_CELLS)
}

/// Puts the next shape's formatting on the shape `id` of a page, which a drawing tool has just made: each cell is written on the shape as its own, and the cells written are
/// worked out again. A drawing with none changes nothing.
pub(crate) fn take_next_format(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    let cells = next_cells(doc);
    if cells.is_empty() {
        return Ok(());
    }
    let at = crate::draw::require_shape_indexed(doc, page, id)?;
    let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the shape went away"))?;
    let mut written = Vec::with_capacity(cells.len());
    {
        let mut sheet = shape.counted_sheet();
        for (addr, cell) in cells {
            sheet.set_cell(&addr, cell)?;
            written.push((diacraft_doc::SheetRef::Shape(at.clone()), addr));
        }
    }
    recalculate(doc, page, written)
}

/// A copy of the drawing that holds the shape the Rectangle tool would draw on `page` now: on a page of its own, with `page`'s sheet and background page and no other shape,
/// given the page's theme as a drawn shape is (with `follow`, Apply Theme to New Shapes) and the next shape's cells. → the copy, the probe's page and the probe's `ID`.
fn probe(doc: &Document, page: u32, follow: bool) -> Result<(Document, u32, u32), Problem> {
    let source = doc.page(page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    let probe_page = doc.pages.iter().map(|p| p.id).max().unwrap_or(0).checked_add(1).ok_or_else(|| Problem::failed("no page ids are left"))?;
    let mut own = Page::new(probe_page, "Next shape");
    own.sheet = Arc::clone(&source.sheet);
    own.back_page = source.back_page;
    let mut copy = doc.clone();
    copy.pages.push(Arc::new(own));
    let drawn = pen::draw(Tool::Rectangle, &[(0.0, 0.0), (1.0, 1.0)], &Settings::default())?;
    let made = add_drawn_shape_above(&mut copy, probe_page, Tool::Rectangle, &drawn, 0)?;
    crate::theme::new_shapes(&mut copy, probe_page, &[made.id], follow)?;
    take_next_format(&mut copy, probe_page, made.id)?;
    Ok((copy, probe_page, made.id))
}

/// What the next shape drawn on `page` looks like: the look ([`look_of`]) of the shape the Rectangle tool would draw there now, with the page's theme where `follow` (Apply Theme to New
/// Shapes) is on. What the controls show with nothing selected.
pub fn next_shape_look(doc: &Document, page: u32, follow: bool) -> Result<ShapeLook, Problem> {
    let (copy, probe_page, id) = probe(doc, page, follow)?;
    let mut looks = look_of(&copy, probe_page, &[id])?;
    if looks.is_empty() {
        return Err(Problem::failed("the next shape has no look"));
    }
    Ok(looks.swap_remove(0))
}

/// The sheet of the shape `id` on a page of `doc`.
fn sheet_of(doc: &Document, page: u32, id: u32) -> Result<Arc<Sheet>, Problem> {
    let at = require_shape(doc, page, id)?;
    doc.shape(&at).map(|shape| Arc::clone(&shape.sheet)).ok_or_else(|| Problem::failed("the shape went away"))
}

/// The cells `after` holds that a shape takes and that `before` does not hold the same.
fn changed_cells(before: &Sheet, after: &Sheet) -> Vec<(CellAddr, Cell)> {
    held_cells(after, MAX_NEXT_CELLS.saturating_mul(4))
        .into_iter()
        .filter(|(addr, cell)| !matches!(before.lookup(addr), Lookup::Found(old) if old == cell))
        .collect()
}

/// Sets what the next shapes drawn take: `shape` and `text` are put on the probe of `page` as `shape.format` and `text.format` put them on a shape, and what they
/// changed is written into DiaCraft's data. → whether the drawing changed: a press that changes nothing on the probe (Bold on a next shape that is bold) writes nothing. `follow` is
/// Apply Theme to New Shapes, as [`next_shape_look`] takes it.
pub fn format_next_shape(doc: &mut Document, page: u32, shape: &ShapeFormat, text: &TextFormat, follow: bool) -> Result<bool, Problem> {
    let (mut copy, probe_page, id) = probe(doc, page, follow)?;
    let before = sheet_of(&copy, probe_page, id)?;
    if *shape != ShapeFormat::default() {
        format_shapes(&mut copy, probe_page, &[id], shape)?;
    }
    if !text.is_empty() {
        format_text(&mut copy, probe_page, &[id], None, text)?;
    }
    let after = sheet_of(&copy, probe_page, id)?;
    let changed = changed_cells(&before, &after);
    if changed.is_empty() {
        return Ok(false);
    }
    let mut sheet = next_sheet(doc);
    for (addr, cell) in changed {
        sheet.set_cell(&addr, cell)?;
    }
    if held_cells(&sheet, MAX_NEXT_CELLS.saturating_add(1)).len() > MAX_NEXT_CELLS {
        return Err(Problem::failed(format!("the next shape holds at most {MAX_NEXT_CELLS} cells")));
    }
    // What the format added to the drawing's tables goes with it: a face to the font table, a line end's master.
    doc.fonts = Arc::clone(&copy.fonts);
    doc.masters = copy.masters.clone();
    if !doc.set_diacraft_child_with(NEXT_SHAPE_CHILD, Some((&[], next_nodes(&sheet)))) {
        return Err(Problem::failed(
            "the drawing holds DiaCraft data of another version, which this build keeps as it is, so the next shape's formatting has no place to be kept",
        ));
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use diacraft_doc::Value;

    fn with_data(children: Vec<RawNode>) -> Document {
        let mut doc = Document::new_blank();
        assert!(doc.set_diacraft_child_with(NEXT_SHAPE_CHILD, Some((&[], children))));
        doc
    }

    fn el(name: &str, attrs: &[(&str, &str)], children: Vec<RawNode>) -> RawNode {
        RawNode::Element(RawElement { name: Arc::from(name), attrs: RawAttrs::from_pairs(attrs.iter().copied()), children })
    }

    #[test]
    fn the_cells_written_are_the_cells_read() {
        let mut sheet = Sheet::default();
        sheet.set_cell(&CellAddr::direct("FillForegnd"), Cell::with_formula("RGB(255,0,0)", Some(Value::from_text("#ff0000")))).unwrap();
        sheet.set_cell(&CellAddr::in_row("Character", None, RowKey::Ix(0), "Style"), Cell::constant(Value::from_text("1"))).unwrap();
        sheet.set_cell(&CellAddr::in_row("User", None, RowKey::name("dash"), "Value"), Cell::constant(Value::from_text("x"))).unwrap();
        let doc = with_data(next_nodes(&sheet));
        assert_eq!(held_cells(&next_sheet(&doc), 100), held_cells(&sheet, 100));
        // In DiaCraft's prefix, to any depth.
        let child = doc.diacraft_child(NEXT_SHAPE_CHILD).unwrap();
        assert!(elements(&child.children).all(|e| e.name.starts_with("dc:")), "{child:?}");
    }

    #[test]
    fn a_hostile_child_is_read_within_its_caps_and_only_for_what_a_shape_takes() {
        // Cells a shape does not take: the frame, an event, a section no format writes, a cell with no name.
        let doc = with_data(vec![
            el("Cell", &[("N", "PinX"), ("V", "99")], vec![]),
            el("Cell", &[("N", "EventDblClick"), ("F", "RUNMACRO(\"x\")")], vec![]),
            el("Cell", &[("V", "1")], vec![]),
            el("Section", &[("N", "Geometry"), ("IX", "0")], vec![el("Row", &[("IX", "1")], vec![el("Cell", &[("N", "X"), ("V", "1")], vec![])])]),
            el("Section", &[("N", "Character")], vec![el("Row", &[("IX", "zero")], vec![el("Cell", &[("N", "Style"), ("V", "1")], vec![])])]),
            el("Cell", &[("N", "FillForegnd"), ("V", "#00ff00")], vec![]),
        ]);
        let cells = next_cells(&doc);
        assert_eq!(cells.len(), 1, "{cells:?}");
        assert_eq!(cells[0].0, CellAddr::direct("FillForegnd"));
        // Thousands of cells: at most the cap is kept.
        let many: Vec<RawNode> = (0..5_000).map(|n| el("Cell", &[("N", &format!("Cell{n}")), ("V", "1")], vec![])).collect();
        assert_eq!(next_cells(&with_data(many)).len(), MAX_NEXT_CELLS);
    }
}
