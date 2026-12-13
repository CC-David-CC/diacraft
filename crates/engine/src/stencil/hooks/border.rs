//! **Silt Chain's Length grip**: the drag law of the functional border of the Embellishments. Its members and frame are the builder's (`embellishments::strip`).

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, SheetRef};

use crate::stencil::MasterSpec;

impl MasterSpec {
    /// The two actual cell writes for a local drag of Silt Chain's top Length grip, suitable for a single `sheet.set_cells` call.
    /// This operates on the selected actual page instance. Document-local predecessors without the Length row and selected members have no such operation.
    /// The native strip takes signed local travel as its thickness change. The measured metric example does not establish a universal transfer law.
    pub fn border_control_writes(
        &self,
        doc: &Document,
        page: u32,
        shape_id: u32,
        member: Option<u32>,
        row: &str,
        delta: (f64, f64),
    ) -> Option<serde_json::Value> {
        if self.id != "embellishments.silt-chain" || member.is_some() || row != "Length" {
            return None;
        }
        let at = doc.find_shape(Owner::Page(page), shape_id)?;
        let shape = doc.shape(&at)?;
        if shape.children.is_empty() {
            return None;
        }
        let master = doc.master(shape.master?)?;
        let guid = self.guid();
        if ![master.unique_id.as_deref(), master.raw.get("BaseID")].into_iter().flatten().any(|id| id.eq_ignore_ascii_case(&guid)) {
            return None;
        }
        let res = Resolver::new(doc);
        let sheet = SheetRef::Shape(at);
        let number = |addr: CellAddr| res.resolve(&sheet, &addr)?.value.cell?.value.as_ref()?.number();
        let (w, h) = (number(CellAddr::direct("Width"))?, number(CellAddr::direct("Height"))?);
        let grip_x = number(CellAddr::in_row("Control", None, RowKey::name("Length"), "X"))?;
        let (dx, dy) = delta;
        let limit = crate::draw::MAX_COORD;
        if ![w, h, grip_x, dx, dy].iter().all(|n| n.is_finite() && n.abs() <= limit) || w <= 0.0 || h <= 0.0 || (dx == 0.0 && dy == 0.0) {
            return None;
        }
        let moved = (grip_x + dx).clamp(0.0, w);
        let sign = if dx.abs() >= dy.abs() { dx.signum() } else { dy.signum() };
        let thickness = (h + sign * dx.hypot(dy)).clamp(h.min(1.0 / 254.0), limit);
        Some(serde_json::json!({"writes":[
            {"page":page,"id":shape_id,"cell":"Controls.Length.X","formula":format!("{moved} in")},
            {"page":page,"id":shape_id,"cell":"Height","formula":format!("GUARD({thickness} in)"),"force":true}
        ]}))
    }
}
