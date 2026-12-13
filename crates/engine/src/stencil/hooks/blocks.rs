//! **The cells a drop from Blocks writes on a shared connector**: the thirteen connectors and lines Blocks lists with Connectors are one master each,
//! Connectors', and what Blocks' own measurements say differently is written on the instance a drop from Blocks makes, never on the master.

use diacraft_doc::{Cell, CellAddr, RowKey, Shape, Sheet, Value};

use crate::stencil::family_general::figure::mm;
use crate::stencil::meta::{Units, exact_length};
use crate::stencil::{MasterSpec, ShapeChange, number_text};

/// The stencil whose listing writes them.
const STENCIL: &str = "blocks";

/// The thirteen connectors the Blocks stencil also lists (positions 29 to 41 of the Blocks table), in that order.
pub(in crate::stencil) const SHARED_WITH_BLOCKS: [&str; 13] = [
    "connectors.double-tree-square",
    "connectors.double-tree-sloped",
    "connectors.multi-tree-square",
    "connectors.multi-tree-sloped",
    "connectors.dynamic-connector",
    "connectors.line-curve-connector",
    "connectors.dotted-line",
    "connectors.mid-arrow",
    "connectors.mid-arrow-dotted",
    "connectors.arced-arrow",
    "connectors.dot-and-arrow",
    "connectors.single-arrowhead",
    "connectors.double-arrowhead",
];

/// The six shared connectors whose closed body Blocks' own drop fills white (the owner's exception, per master).
pub(in crate::stencil) const FILLED: [&str; 6] = [
    "connectors.dotted-line",
    "connectors.mid-arrow",
    "connectors.mid-arrow-dotted",
    "connectors.arced-arrow",
    "connectors.dot-and-arrow",
    "connectors.double-arrowhead",
];

/// The US length Blocks records for the Double tree square, in inches, and its metric one in millimetres.
pub(in crate::stencil) const TREE_US_IN: f64 = 0.75;
pub(in crate::stencil) const TREE_METRIC_MM: f64 = 20.0;

/// Writes a cell of a shape being given Blocks' cells. The names are the builder's own, so the model refuses none; a write it does refuse (a
/// row a drawing deleted) is reported and leaves the sheet as it was, never taking the drop down.
fn put(sheet: &mut Sheet, addr: &CellAddr, cell: Cell) {
    if let Err(why) = sheet.set_cell(addr, cell) {
        log::warn!("a Blocks cell at {addr:?} was refused: {why}");
    }
}

fn constant(value: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(value)))
}

fn formula(text: &str) -> Cell {
    Cell::with_formula(text, None).with_unit("IN")
}

fn in_row(section: &str, row: RowKey, cell: &str) -> CellAddr {
    CellAddr::in_row(section, None, row, cell)
}

/// The way a connector leaves a point, where Blocks records the way it arrives and Connectors records none.
fn leaving(sheet: &mut Sheet, point: u32, (x, y): (f64, f64)) {
    put(sheet, &in_row("Connection", RowKey::Ix(point), "DirX"), constant(x));
    put(sheet, &in_row("Connection", RowKey::Ix(point), "DirY"), constant(y));
}

/// The size handle Blocks places 1.5 mm from the left end, keeping that distance: the size it sets is its distance from that end, held to the least of the master (`least`, mm).
fn handle_from_the_left(sheet: &mut Sheet, least: f64) {
    put(sheet, &in_row("Control", RowKey::name("Size"), "X"), formula(&mm(1.5)));
    put(sheet, &in_row("Control", RowKey::name("Size"), "XCon"), constant(2.0));
    put(sheet, &in_row("User", RowKey::name("Size"), "Value"), formula(&format!("MAX({},ABS(Controls.Size))", mm(least))));
}

/// The ends of a Double tree square dropped on a US page, 0.75 in apart about the middle the drop gave them.
fn tree_length(shape: &mut Shape) {
    let held = |name: &str| shape.sheet.cell(name).and_then(|c| c.value.as_ref()).and_then(Value::number);
    let (Some(bx), Some(by), Some(ex), Some(ey)) = (held("BeginX"), held("BeginY"), held("EndX"), held("EndY")) else { return };
    let ratio = TREE_US_IN * 25.4 / TREE_METRIC_MM;
    let (mx, my) = ((bx + ex) / 2.0, (by + ey) / 2.0);
    let sheet = std::sync::Arc::make_mut(&mut shape.sheet);
    for (name, at, middle) in [("BeginX", bx, mx), ("BeginY", by, my), ("EndX", ex, mx), ("EndY", ey, my)] {
        put(sheet, &CellAddr::direct(name), exact_length(middle + (at - middle) * ratio));
    }
}

/// The cells a drop from Blocks writes on the instance of a shared connector.
pub(in crate::stencil) fn blocks_copy(spec: &MasterSpec, units: Units, shape: &mut Shape) {
    if spec.id == "connectors.double-tree-square" && units == Units::Us {
        tree_length(shape);
    }
    let sheet = std::sync::Arc::make_mut(&mut shape.sheet);
    put(sheet, &CellAddr::direct("LineWeight"), constant(0.75 / 72.0).with_unit("PT"));
    let filled = FILLED.contains(&spec.id);
    put(sheet, &CellAddr::direct("FillPattern"), constant(f64::from(u8::from(filled))));
    if filled {
        // Index 1 of the drawing's colours: white.
        put(sheet, &CellAddr::direct("FillForegnd"), constant(1.0));
    }
    // Points leave against the way Blocks records a connector arriving: up (0, -1), left (1, 0).
    match spec.id {
        "connectors.mid-arrow" => leaving(sheet, 1, (1.0, 0.0)),
        "connectors.dotted-line" => {
            handle_from_the_left(sheet, 0.5);
            leaving(sheet, 0, (0.0, -1.0));
        }
        "connectors.mid-arrow-dotted" => {
            handle_from_the_left(sheet, 1.2);
            leaving(sheet, 0, (0.0, -1.0));
            // The words keep below the dots as they grow: 4.605 mm under the line at the master's size.
            put(sheet, &CellAddr::direct("TxtPinY"), formula(&format!("-(ABS(Controls.Size)+{})", mm(3.105))));
        }
        "connectors.arced-arrow" => {
            handle_from_the_left(sheet, 0.5);
            leaving(sheet, 0, (0.0, -1.0));
        }
        "connectors.dot-and-arrow" => {
            handle_from_the_left(sheet, 0.8);
            leaving(sheet, 0, (0.0, -1.0));
            let item = |cell: &str| in_row("Actions", RowKey::name("Right"), cell);
            put(sheet, &item("Menu"), Cell::constant(Value::from_text("Points Left")).with_unit("STR"));
            put(sheet, &item("Checked"), Cell::with_formula("NOT(User.Right)", None).with_unit("BOOL"));
        }
        "connectors.single-arrowhead" => {
            handle_from_the_left(sheet, 0.5);
            // The point is the arrowhead's, where the handle stands.
            put(sheet, &in_row("Connection", RowKey::Ix(0), "X"), formula("Controls.Size"));
        }
        "connectors.double-arrowhead" => {
            handle_from_the_left(sheet, 0.5);
            leaving(sheet, 0, (0.0, -1.0));
        }
        _ => {}
    }
}

/// The change a drop of the master `id` from the stencil `stencil` makes, where Blocks lists it as a shared connector.
pub(super) fn change(stencil: &str, id: &str) -> Option<ShapeChange> {
    (stencil == STENCIL && SHARED_WITH_BLOCKS.contains(&id)).then_some(blocks_copy as ShapeChange)
}

/// The bytes the Blocks listing's hook data takes in the program.
#[cfg(test)]
pub(super) fn table_bytes() -> usize {
    size_of_val(&SHARED_WITH_BLOCKS) + size_of_val(&FILLED) + SHARED_WITH_BLOCKS.iter().chain(FILLED.iter()).map(|id| id.len()).sum::<usize>()
}
