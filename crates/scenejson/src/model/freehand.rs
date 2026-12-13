//! Clean editable vectors for saved strokes and closed lines.
use super::cells::{formula, put};
use crate::{
    ImportError,
    geom::{PageTransform, Point},
    scene::Element,
    work::Budget,
};
use diacraft_doc::{Row, Section, Shape};
use std::sync::Arc;
/// How near, in scene pixels, the end of a path must come to its start for the source editor to fill it.
const LOOP_PX: f64 = 8.;
/// A closed path of three points or more: a line that returns to its very start, or a line or freehand stroke with a fill colour that ends near its start.
pub(super) fn closed(e: &Element) -> bool {
    if !matches!(e.kind.as_str(), "line" | "freedraw") || e.points.len() < 3 {
        return false;
    }
    let (Some(&first), Some(&last)) = (e.points.first(), e.points.last()) else {
        return false;
    };
    let [ax, ay] = first;
    let [zx, zy] = last;
    (e.kind == "line" && first == last) || (crate::paint::fill_shows(e) && (zx - ax).hypot(zy - ay) <= LOOP_PX)
}
pub(super) fn build(e: &Element, id: u32, place: &PageTransform, b: &mut Budget<'_>) -> Result<Shape, ImportError> {
    let mut shape = super::shapes::build(e, id, place, b)?;
    // The shared shape builder supplies appearance and an editable frame; replace its stand-in outline.
    shape.text = None;
    let sheet = Arc::make_mut(&mut shape.sheet);
    sheet.sections.retain(|s| s.name.as_str() != "Geometry");
    let (mut min, mut max) = (*e.points.first().ok_or_else(ImportError::malformed)?, *e.points.first().ok_or_else(ImportError::malformed)?);
    for &[x, y] in &e.points {
        b.charge(1, 0)?;
        let [a, z] = &mut min;
        *a = a.min(x);
        *z = z.min(y);
        let [a, z] = &mut max;
        *a = a.max(x);
        *z = z.max(y);
    }
    let [lx, ly] = min;
    let [hx, hy] = max;
    let tap = e.kind == "freedraw" && hx == lx && hy == ly;
    let weight = sheet.cells.get("LineWeight").and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap_or(0.);
    let width = if tap { (weight * 96.).max(1.) } else { (hx - lx).max(1.) };
    let height = if tap { width } else { (hy - ly).max(1.) };
    let (sin, cos) = e.angle.sin_cos();
    let [cx, cy] = e.point_centre;
    let (dx, dy) = ((lx + hx) * 0.5 - cx, (ly + hy) * 0.5 - cy);
    let centre = place.map(Point { x: e.x + cx + dx * cos - dy * sin, y: e.y + cy + dx * sin + dy * cos })?;
    for (key, n) in [("Width", width / 96.), ("Height", height / 96.), ("PinX", centre.x), ("PinY", centre.y)] {
        put(&mut sheet.cells, key, n, Some("IN"), b)?;
    }
    let mut g = Section::new("Geometry", Some(0));
    b.model(2048)?;
    put(&mut g.cells, "NoFill", if closed(e) { 0. } else { 1. }, None, b)?;
    if tap {
        // A pen tap is a filled editable dot; an isolated MoveTo or zero-length butt-cap line has no ink.
        let colour = sheet.cells.get("LineColor").and_then(|c| c.value.as_ref()).map(|v| v.text()).unwrap_or("#000000").to_owned();
        let trans = sheet.cells.get("LineColorTrans").and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap_or(0.);
        super::cells::text(&mut sheet.cells, "FillForegnd", &colour, b)?;
        put(&mut sheet.cells, "FillForegndTrans", trans, None, b)?;
        put(&mut sheet.cells, "FillPattern", if weight > 0. { 1. } else { 0. }, None, b)?;
        put(&mut sheet.cells, "LinePattern", 0., None, b)?;
        put(&mut g.cells, "NoFill", if weight > 0. { 0. } else { 1. }, None, b)?;
        super::shapes::ellipse(&mut g, width / 96., height / 96., b)?;
    } else {
        // A path that ends near its start returns to it, so that the outline is closed as the fill is.
        let back = e.points.first().filter(|first| closed(e) && e.points.last() != Some(*first));
        for (at, &[x, y]) in e.points.iter().chain(back).enumerate() {
            b.model(2048)?;
            let mut row = Row {
                ix: Some(u32::try_from(at).map_err(|_| ImportError::limit())?),
                row_type: Some(Arc::from(if at == 0 { "MoveTo" } else { "LineTo" })),
                ..Default::default()
            };
            let u = if hx == lx { 0.5 } else { (x - lx) / width };
            let v = if hy == ly { 0.5 } else { (hy - y) / height };
            formula(&mut row.cells, "X", &format!("Width*{u:.17}"), width * u / 96., b)?;
            formula(&mut row.cells, "Y", &format!("Height*{v:.17}"), height * v / 96., b)?;
            g.rows.push(Arc::new(row));
        }
    }
    sheet.push_section(Arc::new(g));
    if !closed(e) && !tap {
        put(&mut sheet.cells, "FillPattern", 0., None, b)?;
    }
    if e.kind == "freedraw" {
        // Round caps.
        put(&mut sheet.cells, "LineCap", 0., None, b)?;
    }
    if closed(e) && matches!(e.roundness, crate::setting::Setting::Object) {
        b.note("curve_approximated", &e.id)?;
    }
    if e.kind == "freedraw" {
        b.note("freehand_approximated", &e.id)?;
        if !e.pressures.is_empty() {
            b.note("pressure_approximated", &e.id)?;
        }
    }
    if hx == lx && hy == ly {
        b.note("degenerate_shape", &e.id)?;
    }
    Ok(shape)
}
