//! The drag law of an arm of a backbone: dropped on a shape, the handle glues to that shape's centre and follows it. The drawing of the arms is
//! the builder's (`family_network::arms`).

use serde_json::{Value, json};

/// Each backbone and how many arms it has: its first `Control` rows, `Row_1` and on.
const ARMS: [(&str, usize); 5] = [
    ("network.ethernet", 64),
    ("network.ring-network", 64),
    ("network-3d.ethernet", 64),
    ("network-3d.ring-network", 64),
    ("network-locations-3d.cloud", 8),
];

/// The arm table of the hooks, for the tests that compare it with the family's facts.
#[cfg(test)]
pub(super) fn table() -> &'static [(&'static str, usize)] {
    &ARMS
}

/// The bytes the backbones' hook data takes in the program.
#[cfg(test)]
pub(super) fn table_bytes() -> usize {
    size_of_val(&ARMS) + ARMS.iter().map(|(id, _)| id.len()).sum::<usize>()
}

/// The number of the arm the row `row` (`Row_1` and on) is, if it is one of the master's arms.
fn arm_of(master: &str, row: &str) -> Option<usize> {
    let count = ARMS.iter().find(|(id, _)| *id == master)?.1;
    let n: usize = row.strip_prefix("Row_")?.parse().ok()?;
    let at = n.checked_sub(1)?;
    (at < count).then_some(at)
}

/// Whether the place `p` is inside the four corners `c` (a convex quadrilateral, in either turn).
fn inside(c: &[(f64, f64); 4], p: (f64, f64)) -> bool {
    let mut sign = 0.0_f64;
    for k in 0..4 {
        let (a, b) = (c[k], c[(k + 1) % 4]);
        let cross = (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0);
        if cross.abs() < 1.0e-12 {
            continue;
        }
        if sign == 0.0 {
            sign = cross.signum();
        } else if cross.signum() != sign {
            return false;
        }
    }
    sign != 0.0
}

/// The writes of the drag of an arm of a backbone that ends on another shape: the handle's `X` and `Y` read that shape's centre, carried into the backbone's frame. `None`
/// for a row that is no arm, a master that has none, and a drag that ends on no shape (the generic drag then moves the handle).
pub(super) fn arm_writes(master: &str, doc: &diacraft_doc::Document, page: u32, id: u32, row: &str, delta: (f64, f64)) -> Option<Value> {
    let arm = arm_of(master, row)?;
    let controls = crate::draw::controls::controls_of(doc, page, id).ok()?;
    let handle = controls.handles.get(arm)?;
    let target = (handle.local.0 + delta.0, handle.local.1 + delta.1);
    if !(target.0.is_finite() && target.1.is_finite()) {
        return None;
    }
    // The backbone's corners map its frame to the page; the handle's place on the page is found the same way.
    let own = crate::draw::shape_corners(doc, page, id)?;
    let at = doc.find_shape(diacraft_doc::Owner::Page(page), id)?;
    let res = diacraft_doc::Resolver::new(doc);
    let sheet = diacraft_doc::SheetRef::Shape(at.clone());
    let number = |name: &str| res.resolve(&sheet, &diacraft_doc::CellAddr::direct(name))?.value.cell?.value.as_ref()?.number();
    let (width, height) = (number("Width")?, number("Height")?);
    if width <= 0.0 || height <= 0.0 {
        return None;
    }
    let (u, v) = (target.0 / width, target.1 / height);
    let point = (own[0].0 + u * (own[1].0 - own[0].0) + v * (own[3].0 - own[0].0), own[0].1 + u * (own[1].1 - own[0].1) + v * (own[3].1 - own[0].1));
    let page_shapes = doc.pages.iter().find(|p| p.id == page)?;
    // The shape on top that holds the place: the last one drawn, not the backbone, not a line (a line's ends may be its master's, as a file holds them).
    // Each is read where it stands in the page's list: the page is not searched again for it.
    let reader = crate::draw::Reader::new(doc);
    let other = page_shapes.shapes.iter().enumerate().rev().filter(|(_, s)| s.id != id).find(|(index, _)| {
        let Ok(index) = u32::try_from(*index) else { return false };
        let place = diacraft_doc::ShapeRef::top(diacraft_doc::Owner::Page(page), index);
        !reader.is_one_d(&diacraft_doc::SheetRef::Shape(place.clone())) && inside(&reader.corners(&place), point)
    })?;
    let n = other.1.id;
    let centre = format!("LOCTOLOC(PNT(Sheet.{n}!Width*0.5,Sheet.{n}!Height*0.5),Sheet.{n}!Width,Width)");
    Some(json!({"writes": [
        {"page": page, "id": id, "cell": format!("Controls.{row}.X"), "formula": format!("PNTX({centre})")},
        {"page": page, "id": id, "cell": format!("Controls.{row}.Y"), "formula": format!("PNTY({centre})")},
    ]}))
}

#[cfg(test)]
mod tests {
    use super::inside;

    #[test]
    fn a_place_is_inside_a_square_and_outside_past_its_edge() {
        let square = [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)];
        assert!(inside(&square, (1.0, 1.0)));
        assert!(!inside(&square, (3.0, 1.0)));
        assert!(!inside(&square, (1.0, -0.1)));
        let turned = [(0.0, 0.0), (0.0, 2.0), (2.0, 2.0), (2.0, 0.0)];
        assert!(inside(&turned, (1.0, 1.0)), "either turn");
    }
}
