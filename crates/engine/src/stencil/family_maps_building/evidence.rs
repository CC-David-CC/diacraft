//! **Evidence measured from a reference point** (item 10): an evidence marker's handle "Connect to Reference Point"
//! draws a measuring line from the marker's middle, and the marker's data hold the distance and the angle to the handle and its horizontal and vertical offsets.
//!
//! * Our rule: the four rows are formulas of the handle (`Prop.Distance`, `Prop.Angle`, `Prop.horizontal`, `Prop.Vertical`), so they follow every drag and every
//!   move of what the handle holds to. Hide Reference Line turns the line off and keeps the data.
//! * `hooks::evidence`; ours: the reference glues the handle, which DiaCraft's handles do not do: a drag of the handle that ends on a shape whose master is a Reference point
//!   writes the handle's place as formulas of that shape's pin, so the line and the data follow the reference point when it moves. The place is taken in the page's axes from the
//!   marker's box: a marker turned or flipped measures as if it were upright (named in `docs/gaps.md`). A drag that ends anywhere else is the generic one.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, RowKey, Shape};

use crate::stencil::hooks::evidence::HANDLE;
use crate::stencil::{flagged_section, put, row};

/// The `User` cell that hides the measuring line.
pub(super) const HIDE: &str = "HideReferenceLine";

fn length(text: &str, unit: &str) -> Cell {
    Cell::with_formula(text, None).with_unit(unit)
}

/// The measuring line and the measured rows of an evidence marker.
pub(super) fn finish(shape: &mut Shape) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    let at = sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").count();
    let mut section = flagged_section(u32::try_from(at).unwrap_or(0), false);
    put(&mut section.cells, "NoShow", Cell::with_formula(&format!("User.{HIDE}"), None));
    section.append_row(row(1, Some("MoveTo"), vec![("X", length("Width*0.5", "IN")), ("Y", length("Height*0.5", "IN"))]));
    section.append_row(row(
        2,
        Some("LineTo"),
        vec![("X", length(&format!("Controls.{HANDLE}"), "IN")), ("Y", length(&format!("Controls.{HANDLE}.Y"), "IN"))],
    ));
    sheet.insert_section(usize::MAX, Arc::new(section));
    let dx = format!("(Controls.{HANDLE}-Width*0.5)");
    let dy = format!("(Controls.{HANDLE}.Y-Height*0.5)");
    for (name, formula, unit) in [
        ("Distance", format!("SQRT({dx}^2+{dy}^2)"), "MM"),
        ("Angle", format!("ATAN2({dy},{dx})"), "DEG"),
        ("horizontal", dx.clone(), "MM"),
        ("Vertical", dy.clone(), "MM"),
    ] {
        let held = sheet.sections.iter().any(|s| s.name.as_str() == "Property" && s.rows.iter().any(|r| r.name.as_deref() == Some(name)));
        if held {
            let written = sheet.set_cell(&CellAddr::in_row("Property", None, RowKey::name(name), "Value"), length(&formula, unit));
            debug_assert!(written.is_ok(), "{written:?}");
        }
    }
}
