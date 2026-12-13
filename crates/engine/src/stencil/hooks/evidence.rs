//! **Evidence measured from a reference point**: the drag law of an evidence marker's measuring handle. The line and the measured rows are the
//! builder's (`family_maps_building::evidence`).

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, SheetRef};

/// The handle that measures: the first one of an evidence marker.
pub(in crate::stencil) const HANDLE: &str = "Row_1";

/// The name of the master a measuring handle holds to.
const REFERENCE: &str = "Reference point";

/// The stencil of the evidence markers, and the markers of it that measure (the rest of the stencil, the Reference point among them, do not).
const STENCIL: &str = "crime-scene-evidence.";
const MEASURING: [&str; 31] = [
    "baseball-bat",
    "blood-pool-large",
    "blood-pool-small",
    "blood-trail",
    "bullet-entrance",
    "bullet-exit",
    "claw-hammer",
    "cleaver",
    "crowbar",
    "generic-evidence",
    "hatchet",
    "ice-pick",
    "large-knife",
    "link-chain",
    "long-knife",
    "men-s-left",
    "men-s-right",
    "men-s-tracks",
    "numchuks",
    "pistol",
    "pistol-clip",
    "revolver",
    "rifle",
    "sawed-off-shotgun",
    "screwdriver",
    "shell-casing",
    "short-knife",
    "shotgun",
    "women-s-left",
    "women-s-right",
    "women-s-tracks",
];

/// Whether the master `id` is an evidence marker with a measuring handle.
pub(super) fn measures(id: &str) -> bool {
    id.strip_prefix(STENCIL).is_some_and(|local| MEASURING.contains(&local))
}

/// The bytes the evidence markers' hook data takes in the program.
#[cfg(test)]
pub(super) fn table_bytes() -> usize {
    size_of_val(&MEASURING) + MEASURING.iter().map(|id| id.len()).sum::<usize>()
}

/// The writes of a drag of an evidence marker's measuring handle that ends on a Reference point; `None` for any other drag.
pub(super) fn control_drag_writes(master: &str, doc: &Document, page: u32, id: u32, row: &str, delta: (f64, f64)) -> Option<serde_json::Value> {
    if row != HANDLE || !measures(master) {
        return None;
    }
    let at = doc.find_shape(Owner::Page(page), id)?;
    let res = Resolver::new(doc);
    let number = |sheet: &SheetRef, addr: CellAddr| res.resolve(sheet, &addr)?.value.cell?.value.as_ref()?.number();
    let me = SheetRef::Shape(at);
    let (pin_x, pin_y) = (number(&me, CellAddr::direct("PinX"))?, number(&me, CellAddr::direct("PinY"))?);
    let (loc_x, loc_y) = (number(&me, CellAddr::direct("LocPinX"))?, number(&me, CellAddr::direct("LocPinY"))?);
    let hx = number(&me, CellAddr::in_row("Control", None, RowKey::name(HANDLE), "X"))?;
    let hy = number(&me, CellAddr::in_row("Control", None, RowKey::name(HANDLE), "Y"))?;
    let (px, py) = (pin_x - loc_x + hx + delta.0, pin_y - loc_y + hy + delta.1);
    if !(px.is_finite() && py.is_finite()) {
        return None;
    }
    let page_shapes = &doc.page(page)?.shapes;
    let target = page_shapes.iter().filter(|s| s.id != id).find(|shape| {
        let is_reference =
            shape.master.and_then(|m| doc.master(m)).is_some_and(|m| m.name.as_deref().is_some_and(|n| n.eq_ignore_ascii_case(REFERENCE)));
        if !is_reference {
            return false;
        }
        let Some(found) = doc.find_shape(Owner::Page(page), shape.id) else { return false };
        let sheet = SheetRef::Shape(found);
        let cell = |name: &str| number(&sheet, CellAddr::direct(name));
        let (Some(x), Some(y), Some(w), Some(h)) = (cell("PinX"), cell("PinY"), cell("Width"), cell("Height")) else { return false };
        let (Some(lx), Some(ly)) = (cell("LocPinX"), cell("LocPinY")) else { return false };
        // Let go on the shape's box, which the page's axes give (a Reference point is not turned).
        let (left, bottom) = (x - lx, y - ly);
        (left - 1e-9..=left + w + 1e-9).contains(&px) && (bottom - 1e-9..=bottom + h + 1e-9).contains(&py)
    })?;
    let n = target.id;
    Some(serde_json::json!({"writes": [
        {"page": page, "id": id, "cell": format!("Controls.{HANDLE}.X"), "formula": format!("Sheet.{n}!PinX-PinX+LocPinX")},
        {"page": page, "id": id, "cell": format!("Controls.{HANDLE}.Y"), "formula": format!("Sheet.{n}!PinY-PinY+LocPinY")}
    ]}))
}
