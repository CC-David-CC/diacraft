//! **A legend mark that rides**: the drag law of a mark's handle let go on a connection point. Every mark of the Legend Shapes stencil has it;
//! the Legend box has none.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, SheetRef};
use serde_json::{Value, json};

/// How near a connection point a mark's handle must end for the mark to ride on it, in inches on the page.
const REACH: f64 = 0.1;
/// The most shapes of a page a drag looks at for a point to ride on.
const MAX_LOOKED: usize = 4_096;

/// The writes that make a legend mark ride on the connection point nearest the place its handle is dragged to, within [`REACH`]: its pin follows the point of the
/// other shape, with the handle at the mark's bottom-left corner on it. `None` where no point is near, which leaves the drag to the generic rule.
pub(super) fn ride_writes(master: &str, doc: &Document, page: u32, id: u32, row: &str, delta: (f64, f64)) -> Option<Value> {
    let mark = master.starts_with("legend.") && master != "legend.legend";
    if !mark || (row != "Row_1" && row != "0") {
        return None;
    }
    let mark = doc.find_shape(Owner::Page(page), id)?;
    let resolver = Resolver::new(doc);
    let cell = |addr: CellAddr| -> Option<f64> { resolver.resolve(&SheetRef::Shape(mark.clone()), &addr)?.value.cell?.value.as_ref()?.number() };
    let (pin_x, pin_y) = (cell(CellAddr::direct("PinX"))?, cell(CellAddr::direct("PinY"))?);
    let (loc_x, loc_y) = (cell(CellAddr::direct("LocPinX"))?, cell(CellAddr::direct("LocPinY"))?);
    let hx = cell(CellAddr::in_row("Control", None, RowKey::name("Row_1"), "X")).unwrap_or(0.0);
    let hy = cell(CellAddr::in_row("Control", None, RowKey::name("Row_1"), "Y")).unwrap_or(0.0);
    // Where the handle is let go, on the page (the mark is not turned: its frame is the page's less its pin).
    let target = (pin_x - loc_x + hx + delta.0, pin_y - loc_y + hy + delta.1);
    let shapes: Vec<u32> = doc.page(page)?.shapes.iter().map(|s| s.id).filter(|other| *other != id).take(MAX_LOOKED).collect();
    let (other, index, _) = shapes
        .into_iter()
        .flat_map(|other| {
            crate::draw::connection_points(doc, page, other).into_iter().map(move |p| (other, p.index, (p.x - target.0).hypot(p.y - target.1)))
        })
        .filter(|(_, _, far)| *far <= REACH)
        .min_by(|a, b| a.2.total_cmp(&b.2))?;
    let point = |axis: &str| format!("Sheet.{other}!Connections.{axis}{}", index + 1);
    // The point is in the other shape's frame: its place on the page is the other shape's pin, less its local pin, plus the point.
    let to_page = |axis: &str, pin: &str, loc: &str| format!("Sheet.{other}!{pin}-Sheet.{other}!{loc}+{}", point(axis));
    let writes = [
        ("PinX", format!("{}+LocPinX-Controls.Row_1", to_page("X", "PinX", "LocPinX"))),
        ("PinY", format!("{}+LocPinY-Controls.Row_1.Y", to_page("Y", "PinY", "LocPinY"))),
    ];
    Some(
        json!({"writes": writes.iter().map(|(cell, formula)| json!({"page": page, "id": id, "cell": cell, "formula": formula})).collect::<Vec<_>>()}),
    )
}
