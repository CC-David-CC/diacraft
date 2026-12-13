//! Native saved routes and point glue. Import never invokes a router.
use super::cells::{formula, put};
use crate::{
    ImportError,
    geom::{PageTransform, Point, source_point},
    scene::{Element, Scene, memory},
    setting::Setting,
    work::Budget,
};
use diacraft_doc::{Connect, Links, Row, Section, Shape, Sheet};
use std::{collections::BTreeMap, sync::Arc};
pub(super) fn is_linear(e: &Element) -> bool {
    matches!(e.kind.as_str(), "line" | "arrow")
}
pub(super) fn build(e: &Element, id: u32, place: &PageTransform, b: &mut Budget<'_>) -> Result<Shape, ImportError> {
    b.model(8192)?;
    let mut points = Vec::new();
    b.charge(1, u64::try_from(e.points.len().max(2)).map_err(|_| ImportError::limit())?.checked_mul(32).ok_or_else(ImportError::limit)?)?;
    points.try_reserve(e.points.len().max(2)).map_err(|_| memory())?;
    for p in &e.points {
        b.charge(1, 0)?;
        points.push(place.map(source_point(e, *p))?);
    }
    let begin = points.first().copied().ok_or_else(ImportError::malformed)?;
    let end = points.last().copied().ok_or_else(ImportError::malformed)?;
    if points.len() == 1 {
        points.push(begin);
    }
    let width = (end.x - begin.x).hypot(end.y - begin.y);
    let angle = (end.y - begin.y).atan2(end.x - begin.x);
    let (sin, cos) = angle.sin_cos();
    let mut sheet = Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Default::default() };
    for (name, n) in [("BeginX", begin.x), ("BeginY", begin.y), ("EndX", end.x), ("EndY", end.y)] {
        put(&mut sheet.cells, name, n, Some("IN"), b)?;
    }
    for (name, source, n) in [
        ("PinX", "(BeginX+EndX)/2", (begin.x + end.x) * 0.5),
        ("PinY", "(BeginY+EndY)/2", (begin.y + end.y) * 0.5),
        ("Width", "SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)", width),
        ("LocPinX", "Width*0.5", width * 0.5),
        ("LocPinY", "Height*0.5", 0.),
        ("Angle", "IF(Width=0,0,ATAN2(EndY-BeginY,EndX-BeginX))", angle),
    ] {
        formula(&mut sheet.cells, name, source, n, b)?;
    }
    put(&mut sheet.cells, "Height", 0., Some("IN"), b)?;
    let mut geometry = Section::new("Geometry", Some(0));
    b.model(2048)?;
    put(&mut geometry.cells, "NoFill", 1., None, b)?;
    let last = points.len().saturating_sub(1);
    for (at, p) in points.iter().enumerate() {
        b.model(2048)?;
        let mut row = Row {
            ix: Some(u32::try_from(at).map_err(|_| ImportError::limit())?.checked_add(1).ok_or_else(ImportError::limit)?),
            row_type: Some(Arc::from(if at == 0 { "MoveTo" } else { "LineTo" })),
            ..Default::default()
        };
        let dx = p.x - begin.x;
        let dy = p.y - begin.y;
        let x = dx * cos + dy * sin;
        let y = -dx * sin + dy * cos;
        if at == last {
            formula(&mut row.cells, "X", "Width*1", x, b)?;
        } else {
            put(&mut row.cells, "X", x, Some("IN"), b)?;
        }
        put(&mut row.cells, "Y", y, Some("IN"), b)?;
        geometry.rows.push(Arc::new(row));
    }
    sheet.push_section(Arc::new(geometry));
    super::styles::apply(&mut sheet, e, b)?;
    // A route is open, regardless of the appearance metadata on it.
    if let Some(g) = sheet.sections.iter_mut().find(|g| g.name.as_str() == "Geometry") {
        put(&mut Arc::make_mut(g).cells, "NoFill", 1., None, b)?;
    }
    for (name, n) in [("FillPattern", 0.), ("ObjType", 2.), ("GlueType", 2.), ("ConFixedCode", 3.), ("ShapeRouteStyle", 2.), ("ConLineRouteExt", 1.)]
    {
        put(&mut sheet.cells, name, n, None, b)?;
    }
    for (name, value, default) in [("BeginArrow", &e.start_arrow, 0.), ("EndArrow", &e.end_arrow, if e.kind == "arrow" { 1. } else { 0. })] {
        let mark = arrow(value, default, e, b)?;
        put(&mut sheet.cells, name, mark, None, b)?;
    }
    if matches!(e.roundness, Setting::Object) {
        b.note("curve_approximated", &e.id)?;
    } else if !matches!(e.roundness, Setting::Missing | Setting::Null) {
        b.note("style_defaulted", &e.id)?;
    }
    b.model(4096)?;
    let mut user = Section::new("User", None);
    let mut row = Row { name: Some(Arc::from("DiaCraftRoute")), ..Default::default() };
    put(&mut row.cells, "Value", 1., None, b)?;
    user.rows.push(Arc::new(row));
    sheet.push_section(Arc::new(user));
    let mut shape = Shape::new(id);
    shape.kind = diacraft_doc::ShapeType::Shape;
    shape.sheet = Arc::new(sheet);
    Ok(shape)
}
fn arrow(value: &Setting, default: f64, e: &Element, b: &mut Budget<'_>) -> Result<f64, ImportError> {
    Ok(match value {
        Setting::Missing => default,
        Setting::Null => 0.,
        Setting::Text(s) => match s.as_str() {
            "arrow" => 1.,
            // The editor's bar is at the very end of the line; the crossbar here sits 1.5 line weights back.
            "bar" => {
                b.note("arrow_approximated", &e.id)?;
                24.
            }
            // The `crowfoot_*` names are older files' spelling of the cardinality ends.
            "cardinality_one" | "crowfoot_one" => 24.,
            "dot" | "circle" => 10.,
            "circle_outline" => 20.,
            "triangle" => 4.,
            "triangle_outline" => 16.,
            "diamond_outline" => 22.,
            "diamond" => {
                b.note("arrow_approximated", &e.id)?;
                22.
            }
            "cardinality_exactly_one" => 25.,
            "cardinality_many" | "crowfoot_many" => 27.,
            "cardinality_one_or_many" | "crowfoot_one_or_many" => 28.,
            "cardinality_zero_or_one" => 30.,
            "cardinality_zero_or_many" => 29.,
            _ => {
                b.note("arrow_approximated", &e.id)?;
                1.
            }
        },
        _ => {
            b.note("arrow_approximated", &e.id)?;
            default
        }
    })
}
/// Add connection rows after all leaf shapes exist, so later targets resolve identically.
pub(super) fn attach(scene: &Scene, shapes: &mut [Shape], b: &mut Budget<'_>) -> Result<Vec<Connect>, ImportError> {
    let mut ids = BTreeMap::new();
    let mut positions = BTreeMap::new();
    let mut at = 0usize;
    for (source, e) in scene.elements.iter().enumerate() {
        b.charge(1, 256)?;
        ids.insert(e.id.as_str(), source);
        if !e.deleted {
            positions.insert(source, at);
            at = at.checked_add(1).ok_or_else(ImportError::limit)?;
        }
    }
    let mut rows = BTreeMap::new();
    let mut connects = Vec::new();
    // Only an arrow binds: the source editor drops the bindings of a `line`.
    for (source, e) in scene.elements.iter().enumerate().filter(|(_, e)| !e.deleted && e.kind == "arrow") {
        for (binding, begin) in [(&e.start_binding, true), (&e.end_binding, false)] {
            let Some(binding) = binding else {
                continue;
            };
            b.charge(1, 0)?;
            let from = positions.get(&source).copied().ok_or_else(ImportError::malformed)?;
            let target = ids.get(binding.target.as_str()).copied().and_then(|i| positions.get(&i).copied().map(|at| (i, at)));
            let Some((target_source, target_at)) = target else {
                b.note("binding_unresolved", &e.id)?;
                continue;
            };
            let target_element = scene.elements.get(target_source).ok_or_else(ImportError::malformed)?;
            if target_element.degenerate || !matches!(target_element.kind.as_str(), "rectangle" | "ellipse" | "diamond" | "text") {
                b.note("binding_unresolved", &e.id)?;
                continue;
            }
            let names = if begin { ("BeginX", "BeginY") } else { ("EndX", "EndY") };
            let from_shape = shapes.get(from).ok_or_else(ImportError::malformed)?;
            let p = Point { x: number(&from_shape.sheet, names.0)?, y: number(&from_shape.sheet, names.1)? };
            let target_shape = shapes.get(target_at).ok_or_else(ImportError::malformed)?;
            let sheet = &target_shape.sheet;
            let w = number(sheet, "Width")?;
            let h = number(sheet, "Height")?;
            if w <= 0. || h <= 0. {
                b.note("binding_unresolved", &e.id)?;
                continue;
            }
            let (sin, cos) = number(sheet, "Angle")?.sin_cos();
            let dx = p.x - number(sheet, "PinX")?;
            let dy = p.y - number(sheet, "PinY")?;
            let x = dx * cos + dy * sin + number(sheet, "LocPinX")?;
            let y = -dx * sin + dy * cos + number(sheet, "LocPinY")?;
            let u = x / w;
            let v = y / h;
            if !u.is_finite() || !v.is_finite() {
                b.note("binding_unresolved", &e.id)?;
                continue;
            }
            let key = (target_at, x.to_bits(), y.to_bits());
            b.charge(1, 128)?;
            let ix = if let Some(ix) = rows.get(&key) {
                *ix
            } else {
                let target = shapes.get_mut(target_at).ok_or_else(ImportError::malformed)?;
                let sheet = Arc::make_mut(&mut target.sheet);
                let section = if let Some(at) = sheet.sections.iter().position(|s| s.name.as_str() == "Connection") {
                    at
                } else {
                    b.model(2048)?;
                    sheet.push_section(Arc::new(Section::new("Connection", None)));
                    sheet.sections.len().checked_sub(1).ok_or_else(ImportError::malformed)?
                };
                let section = Arc::make_mut(sheet.sections.get_mut(section).ok_or_else(ImportError::malformed)?);
                if section.rows.len() >= diacraft_doc::MAX_ROWS_PER_SECTION {
                    return Err(ImportError::limit());
                }
                let ix = u32::try_from(section.rows.len()).map_err(|_| ImportError::limit())?;
                b.model(2048)?;
                let mut row = Row { ix: Some(ix), ..Default::default() };
                formula(&mut row.cells, "X", &format!("Width*{u:.17}"), x, b)?;
                formula(&mut row.cells, "Y", &format!("Height*{v:.17}"), y, b)?;
                for name in ["DirX", "DirY", "Type"] {
                    put(&mut row.cells, name, 0., None, b)?;
                }
                section.rows.push(Arc::new(row));
                rows.insert(key, ix);
                ix
            };
            let target_id = shapes.get(target_at).ok_or_else(ImportError::malformed)?.id;
            let from_shape = shapes.get_mut(from).ok_or_else(ImportError::malformed)?;
            let from_id = from_shape.id;
            let sheet = Arc::make_mut(&mut from_shape.sheet);
            let row_number = u64::from(ix) + 1;
            let glue = format!("PAR(PNT(Sheet.{target_id}!Connections.X{row_number},Sheet.{target_id}!Connections.Y{row_number}))");
            formula(&mut sheet.cells, names.0, &glue, p.x, b)?;
            formula(&mut sheet.cells, names.1, &glue, p.y, b)?;
            b.model(1024)?;
            connects.try_reserve(1).map_err(|_| memory())?;
            connects.push(Connect {
                from_sheet: from_id,
                from_cell: Some(Arc::from(names.0)),
                from_part: Some(if begin { 9 } else { 12 }),
                to_sheet: target_id,
                to_cell: Some(Arc::from(format!("Connections.X{row_number}"))),
                to_part: Some(100u32.checked_add(ix).ok_or_else(ImportError::limit)?),
                ..Default::default()
            });
            b.note("binding_approximated", &e.id)?;
        }
    }
    Ok(connects)
}
fn number(sheet: &Sheet, name: &str) -> Result<f64, ImportError> {
    sheet.cells.get(name).and_then(|c| c.value.as_ref()).and_then(|v| v.number()).ok_or_else(ImportError::malformed)
}

#[cfg(test)]
mod allocation_tests {
    #![allow(clippy::unwrap_used, clippy::panic)]
    use super::*;
    #[test]
    fn point_capacity_is_admitted_before_processing_any_point() {
        for count in [1usize, 1000] {
            let e: Element = serde_json::from_value(
                serde_json::json!({"id":"line","type":"line","x":0,"y":0,"width":96,"height":96,"points":vec![[0.,0.];count]}),
            )
            .unwrap();
            let limits = crate::Limits { max_live_bytes: 8192 + (count.max(2) * 32) as u64 - 1, ..Default::default() };
            let mut b = Budget::new(&limits, crate::Form::Scene);
            let bounds = crate::geom::Bounds { min: Point { x: 0., y: 0. }, max: Point { x: 96., y: 96. } };
            let place = PageTransform::for_bounds(bounds, &limits).unwrap();
            let error = build(&e, 1, &place, &mut b).unwrap_err();
            assert!(error.words.contains("memory"), "{error}");
            assert_eq!(b.report.work.total, 1, "no point walk before capacity admission");
        }
    }
}
