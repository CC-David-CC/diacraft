//! Native box-relative outlines; no source geometry is retained beside cells.
use super::cells::{formula, put};
use crate::{
    ImportError,
    geom::{PageTransform, Point},
    scene::{Element, EllipseArc},
    work::Budget,
};
use diacraft_doc::{Links, Row, Section, Shape, ShapeType, Sheet, Text, TextPart};
use std::f64::consts::{PI, TAU};
use std::sync::Arc;

/// A frame's name is a one-line caption: 12 pt at the format's default 1.2 line spacing.
const FRAME_NAME_HEIGHT_IN: f64 = 0.2;

pub(super) fn build(e: &Element, id: u32, place: &PageTransform, budget: &mut Budget<'_>) -> Result<Shape, ImportError> {
    budget.model(8192)?;
    let mut shape = Shape::new(id);
    shape.kind = ShapeType::Shape;
    let mut sheet = Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Default::default() };
    let w = e.width / 96.0;
    let h = e.height / 96.0;
    let centre = place.map(Point { x: e.x + e.width * 0.5, y: e.y + e.height * 0.5 })?;
    for (name, n) in [("PinX", centre.x), ("PinY", centre.y), ("Width", w), ("Height", h)] {
        put(&mut sheet.cells, name, n, Some("IN"), budget)?;
    }
    put(&mut sheet.cells, "Angle", -e.angle, Some("DEG"), budget)?;
    formula(&mut sheet.cells, "LocPinX", "Width*0.5", w * 0.5, budget)?;
    formula(&mut sheet.cells, "LocPinY", "Height*0.5", h * 0.5, budget)?;
    let mut section = Section::new("Geometry", Some(0));
    budget.model(2048)?;
    put(&mut section.cells, "NoFill", 1.0, None, budget)?;
    match e.kind.as_str() {
        "ellipse" => match e.arc {
            EllipseArc::Wedge { start, sweep } => wedge(&mut section, w, h, [start, sweep], budget)?,
            EllipseArc::Whole => ellipse(&mut section, w, h, budget)?,
            EllipseArc::Unreadable => {
                budget.note("style_defaulted", &e.id)?;
                ellipse(&mut section, w, h, budget)?;
            }
        },
        "diamond" => polygon(&mut section, &[(0.5, 0.0), (1.0, 0.5), (0.5, 1.0), (0.0, 0.5), (0.5, 0.0)], w, h, budget)?,
        _ => polygon(&mut section, &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)], w, h, budget)?,
    }
    sheet.push_section(Arc::new(section));
    if let Some(radius) = crate::paint::corner_radius(e) {
        // A circular arc of the editor's radius, where the editor draws a quadratic curve.
        put(&mut sheet.cells, "Rounding", radius / 96.0, Some("IN"), budget)?;
        budget.note("corner_approximated", &e.id)?;
    }
    if crate::paint::is_frame(&e.kind) {
        // The fixed frame style: corners of radius 8 px, whatever the element's own roundness field says.
        put(&mut sheet.cells, "Rounding", crate::paint::FRAME_RADIUS_PX / 96.0, Some("IN"), budget)?;
        let unnamed = if e.kind == "magicframe" { "AI Frame" } else { "Frame" };
        let original = e.name.as_deref().unwrap_or(unnamed);
        budget.model(8192 + u64::try_from(original.len()).map_err(|_| ImportError::limit())?.saturating_mul(8))?;
        let clean = super::text::sanitize(original);
        if clean != original {
            budget.note("text_sanitized", &e.id)?;
        }
        shape.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(clean))], ..Default::default() }));
        // The name is a caption above the frame's top-left corner, outside the box and left-aligned on its left edge.
        put(&mut sheet.cells, "TxtPinX", 0., Some("IN"), budget)?;
        put(&mut sheet.cells, "TxtLocPinX", 0., Some("IN"), budget)?;
        put(&mut sheet.cells, "TxtHeight", FRAME_NAME_HEIGHT_IN, Some("IN"), budget)?;
        formula(&mut sheet.cells, "TxtPinY", "Height+TxtHeight", h + FRAME_NAME_HEIGHT_IN, budget)?;
        formula(&mut sheet.cells, "TxtLocPinY", "TxtHeight", FRAME_NAME_HEIGHT_IN, budget)?;
        let mut paras = Section::new("Paragraph", None);
        let mut r = Row { ix: Some(0), ..Default::default() };
        put(&mut r.cells, "HorzAlign", 0., None, budget)?;
        paras.rows.push(Arc::new(r));
        sheet.push_section(Arc::new(paras));
    } else if e.kind == "stickynote" {
        // A sticky note is drawn as the filled rectangle it is saved as; its label is a text of its own and stays free.
        budget.note("sticky_approximated", &e.id)?;
    } else if !matches!(e.kind.as_str(), "rectangle" | "ellipse" | "diamond" | "text" | "freedraw" | "line" | "image") {
        budget.note("element_approximated", &e.kind)?;
        let source = e.text.as_deref().or(e.original_text.as_deref()).unwrap_or("");
        budget.model(8192 + u64::try_from(source.len()).map_err(|_| ImportError::limit())?.saturating_mul(8))?;
        let clean = super::text::sanitize(source);
        if clean != source {
            budget.note("text_sanitized", &e.id)?;
        }
        shape.text = Some(Arc::new(Text {
            parts: vec![TextPart::Chars(Arc::from(format!(
                "{}{}{}",
                super::text::sanitize(&e.kind),
                if clean.is_empty() { "" } else { "\n" },
                clean
            )))],
            ..Default::default()
        }));
    }
    super::styles::apply(&mut sheet, e, budget)?;
    shape.sheet = Arc::new(sheet);
    super::text::apply(&mut shape, e, budget)?;
    Ok(shape)
}
fn polygon(section: &mut Section, points: &[(f64, f64)], w: f64, h: f64, budget: &mut Budget<'_>) -> Result<(), ImportError> {
    for (at, &(x, y)) in points.iter().enumerate() {
        budget.model(2048)?;
        let mut row = Row {
            ix: Some(u32::try_from(at).map_err(|_| ImportError::limit())?),
            row_type: Some(Arc::from(if at == 0 { "MoveTo" } else { "LineTo" })),
            ..Default::default()
        };
        formula(&mut row.cells, "X", &format!("Width*{x}"), w * x, budget)?;
        formula(&mut row.cells, "Y", &format!("Height*{y}"), h * y, budget)?;
        section.rows.push(Arc::new(row));
    }
    Ok(())
}
/// The wedge between the centre of an ellipse and an arc of it. The arc's start and sweep are angles as seen from the centre, in radians,
/// clockwise on screen from three o'clock.
fn wedge(section: &mut Section, w: f64, h: f64, [start, sweep]: [f64; 2], budget: &mut Budget<'_>) -> Result<(), ImportError> {
    let from = parameter(start, w, h);
    let turn = parameter(start + sweep, w, h) - from;
    // One row draws at most half a turn, so that the point it passes through stays well apart from its ends.
    let pieces: u32 = if turn > PI { 2 } else { 1 };
    let step = turn / f64::from(pieces);
    // The point of a parameter, as shares of the box with y upward.
    let share = |t: f64| [0.5 + 0.5 * t.cos(), 0.5 - 0.5 * t.sin()];
    let centre = [0.5, 0.5];
    let mut rows = vec![("MoveTo", centre, None), ("LineTo", share(from), None)];
    for piece in 0..pieces {
        let begin = from + step * f64::from(piece);
        rows.push(("EllipticalArcTo", share(begin + step), Some(share(begin + step * 0.5))));
    }
    rows.push(("LineTo", centre, None));
    for (at, (kind, [x, y], through)) in rows.into_iter().enumerate() {
        budget.model(2048)?;
        let mut row = Row { ix: Some(u32::try_from(at).map_err(|_| ImportError::limit())?), row_type: Some(Arc::from(kind)), ..Default::default() };
        formula(&mut row.cells, "X", &format!("Width*{x:.17}"), w * x, budget)?;
        formula(&mut row.cells, "Y", &format!("Height*{y:.17}"), h * y, budget)?;
        if let Some([a, b]) = through {
            formula(&mut row.cells, "A", &format!("Width*{a:.17}"), w * a, budget)?;
            formula(&mut row.cells, "B", &format!("Height*{b:.17}"), h * b, budget)?;
            // The ellipse's axes lie along the box's: no turn, and their ratio is the box's.
            put(&mut row.cells, "C", 0., None, budget)?;
            formula(&mut row.cells, "D", "Width/Height", w / h, budget)?;
        }
        section.rows.push(Arc::new(row));
    }
    Ok(())
}
/// The parameter of the point of a `w` by `h` ellipse that lies in the direction `angle` from its centre. It is within a quarter turn of `angle`.
fn parameter(angle: f64, w: f64, h: f64) -> f64 {
    let (sin, cos) = angle.sin_cos();
    let t = (w * sin).atan2(h * cos);
    angle + (t - angle + PI).rem_euclid(TAU) - PI
}
pub(super) fn ellipse(section: &mut Section, w: f64, h: f64, budget: &mut Budget<'_>) -> Result<(), ImportError> {
    budget.model(2048)?;
    let mut row = Row { ix: Some(0), row_type: Some(Arc::from("Ellipse")), ..Default::default() };
    for (name, source, n) in [
        ("X", "Width*0.5", w * 0.5),
        ("Y", "Height*0.5", h * 0.5),
        ("A", "Width", w),
        ("B", "Height*0.5", h * 0.5),
        ("C", "Width*0.5", w * 0.5),
        ("D", "Height", h),
    ] {
        formula(&mut row.cells, name, source, n, budget)?;
    }
    section.rows.push(Arc::new(row));
    Ok(())
}
