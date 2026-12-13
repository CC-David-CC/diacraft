//! The finisher of the site and map stencils: what a master's shape holds besides what the generic build gives it (its outline, its connection points, its dress and its catalogue
//! rows).
//!
//! * M6: the margins and the alignment the spec gives; the text block where the spec gives one, as shares of the box, written as formulas so that it follows a resize,
//!   and never narrower than the words it holds (`TEXTWIDTH`).
//! * M8: each handle the spec counts, in its row, at its place, with its two behaviour codes. Its place is a share of the box for codes 0, 1, 5 and 6 and a
//!   length from the edge the code names otherwise, in the master's drawing units times the drop factor. What a drag does was not seen: a handle moves nothing
//!   of the drawing, except a road's width handle (`hooks::road_width`).
//! * M10: a row the spec marks hidden holds `Invisible` 1.
//! * The cells the stencils' own rules write ([`Write`]): a road's width from the page's base width and its menu, a smart road's class,
//!   a parking strip's size from its stall data, the colours the spec records where they are not the defaults, and the menu's ticks that follow the cell an item chooses.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Row, Section, Shape, Value};

use super::spec::{Extra, Handle, Write};
use crate::stencil::{MasterSpec, Units, number_text, put};

/// The factor of the drop scale on the shape itself.
const FACTOR: &str = "IF(DropOnPageScale>0,DropOnPageScale,1)";

fn constant(text: &str) -> Cell {
    Cell::constant(Value::from_text(text))
}

fn points(pt: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(pt / 72.0))).with_unit("PT")
}

fn length_of(text: &str) -> Cell {
    Cell::with_formula(text, None).with_unit("IN")
}

fn string(text: &str) -> Cell {
    Cell::constant(Value::from_text(text)).with_unit("STR")
}

/// A number written with every digit, so that a formula's constant is what it says (a nine-place cache never recalculates).
fn digits(n: f64) -> String {
    let text = format!("{n}");
    if text.contains('e') { number_text(n) } else { text }
}

/// What a master of this family holds besides the generic build.
pub(super) fn finish(spec: &MasterSpec, extra: &Extra, units: Units, shape: &mut Shape) {
    if !spec.is_fixed_1d() {
        text_cells(extra, shape);
        block_cells(extra, shape);
    }
    if !extra.handles.is_empty() {
        let size = spec.size_in(units);
        let paper = spec.master_scale(units);
        let section = controls_section(extra.handles, size, |inches| paper.drawing_of(inches));
        Arc::make_mut(&mut shape.sheet).insert_section(usize::MAX, Arc::new(section));
    }
    hide_data(extra.hidden_data, shape);
    for write in extra.writes {
        apply(write, shape);
    }
}

/// Margins and alignment.
fn text_cells(extra: &Extra, shape: &mut Shape) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (name, pt) in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"].into_iter().zip(extra.margins) {
        put(&mut sheet.cells, name, points(pt));
    }
    put(&mut sheet.cells, "VerticalAlign", constant(&extra.align.1.to_string()));
    let mut row = Row { ix: Some(0), ..Row::default() };
    let _ = row.put_cell(&CellName::new("HorzAlign"), constant(&extra.align.0.to_string()));
    let mut section = Section::new("Paragraph", None);
    section.append_row(Arc::new(row));
    sheet.remove_sections(|s| s.name.as_str() == "Paragraph");
    sheet.insert_section(usize::MAX, Arc::new(section));
}

/// The text block as shares of the box.
fn block_cells(extra: &Extra, shape: &mut Shape) {
    let Some([x, y, w, h]) = extra.block else { return };
    let cells = &mut Arc::make_mut(&mut shape.sheet).cells;
    for (name, text) in [
        ("TxtPinX", format!("Width*{}", digits(x))),
        ("TxtPinY", format!("Height*{}", digits(y))),
        // The block the spec gives is the empty one: words typed widen it.
        ("TxtWidth", format!("MAX(TEXTWIDTH(TheText),Width*{})", digits(w))),
        ("TxtHeight", format!("MAX(TEXTHEIGHT(TheText,TxtWidth),Height*{})", digits(h))),
        ("TxtLocPinX", "TxtWidth*0.5".to_owned()),
        ("TxtLocPinY", "TxtHeight*0.5".to_owned()),
    ] {
        put(cells, name, length_of(&text));
    }
}

/// The formula of a handle's place on one axis: `of` is `Width` or `Height`, `share` its place, `size` the master's size on that axis in drawing units and `code`
/// its behaviour.
fn place(of: &str, share: f64, size: f64, code: u8) -> String {
    match code % 5 {
        2 => format!("{}*{FACTOR}", digits(share * size)),
        3 => format!("{of}*0.5+{}*{FACTOR}", digits((share - 0.5) * size)),
        4 => format!("{of}-{}*{FACTOR}", digits((1.0 - share) * size)),
        _ => format!("{of}*{}", digits(share)),
    }
}

/// The `Control` section (the element's name; a formula spells it `Controls`). `drawing` turns a length on the master's paper into its drawing units.
fn controls_section(handles: &[Handle], (w, h): (f64, f64), drawing: impl Fn(f64) -> f64) -> Section {
    let mut section = Section::new("Control", None);
    for handle in handles {
        let x = place("Width", handle.x, w, handle.xcon);
        let y = if handle.y_inches { format!("{}*{FACTOR}", digits(drawing(handle.y))) } else { place("Height", handle.y, h, handle.ycon) };
        let mut row = Row { name: Some(Arc::from(handle.row)), ..Row::default() };
        for (cell, value) in [
            ("X", length_of(&x)),
            ("Y", length_of(&y)),
            ("XDyn", length_of(&format!("Controls.{}", handle.row))),
            ("YDyn", length_of(&format!("Controls.{}.Y", handle.row))),
            ("XCon", constant(&handle.xcon.to_string())),
            ("YCon", constant(&handle.ycon.to_string())),
            ("CanGlue", constant(if handle.glue { "1" } else { "0" })),
            ("Prompt", string(handle.tip)),
        ] {
            let _ = row.put_cell(&CellName::new(cell), value);
        }
        section.append_row(Arc::new(row));
    }
    section
}

/// `Invisible` 1 on the Shape Data rows the spec marks hidden.
fn hide_data(rows: &[&str], shape: &mut Shape) {
    if rows.is_empty() {
        return;
    }
    let sheet = Arc::make_mut(&mut shape.sheet);
    for section in sheet.sections.iter_mut().filter(|s| s.name.as_str() == "Property") {
        let section = Arc::make_mut(section);
        for held in section.rows.iter_mut() {
            if held.name.as_deref().is_some_and(|n| rows.contains(&n)) {
                let _ = Arc::make_mut(held).put_cell(&CellName::new("Invisible"), constant("1").with_unit("BOOL"));
            }
        }
    }
}

/// The unit a written cell shows: none for a tick, a colour or a count, inches for a length the build settles.
fn unit_of(write: &Write) -> Option<&'static str> {
    match (write.section, write.cell) {
        ("Actions", _)
        | ("Control", "XCon" | "YCon")
        | ("", "LineColor" | "FillForegnd" | "FillBkgnd" | "FillPattern" | "HideText" | "LinePattern" | "LineCap") => None,
        // A Shape Data length shows millimetres, as its spec writes it.
        ("Property", "Value") => write.formula.contains(" mm").then_some("MM"),
        _ => Some("IN"),
    }
}

/// One cell the stencils' rules write. A row the master does not hold is a fault of the tables, which the family's tests catch.
fn apply(write: &Write, shape: &mut Shape) {
    let cell = Cell::with_formula(write.formula, None);
    let cell = match unit_of(write) {
        Some(unit) => cell.with_unit(unit),
        None => cell,
    };
    let sheet = Arc::make_mut(&mut shape.sheet);
    if write.section.is_empty() {
        put(&mut sheet.cells, write.cell, cell);
        return;
    }
    for section in sheet.sections.iter_mut().filter(|s| s.name.as_str() == write.section) {
        let section = Arc::make_mut(section);
        for held in section.rows.iter_mut() {
            if held.name.as_deref().is_some_and(|n| n.eq_ignore_ascii_case(write.row)) {
                let row = Arc::make_mut(held);
                let _ = row.put_cell(&CellName::new(write.cell), cell);
                return;
            }
        }
    }
}
