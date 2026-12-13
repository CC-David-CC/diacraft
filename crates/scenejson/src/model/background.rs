//! Stored page appearance is a native background page, never a foreground overlay.
use super::cells::{formula, put, text};
use crate::{ImportError, paint, setting::Setting, work::Budget};
use diacraft_color::Rgba;
use diacraft_doc::{Document, Page, Row, Section, Shape, ShapeList, ShapeType};
use std::sync::Arc;
pub(super) fn apply(doc: &mut Document, colour: &Setting, b: &mut Budget<'_>) -> Result<(), ImportError> {
    let value = super::styles::colour(colour, Rgba::WHITE, b)?;
    if !paint::shows(value) {
        b.note("page_background_approximated", "transparent page")?;
        return Ok(());
    }
    // White, however opaque, is the paper.
    if value.hex() == Rgba::WHITE.hex() {
        return Ok(());
    }
    b.model(65536)?;
    let foreground = Arc::make_mut(doc.pages.get_mut(0).ok_or_else(ImportError::malformed)?);
    let n = |key| foreground.sheet.cells.get(key).and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap_or(1.);
    let (w, h) = (n("PageWidth"), n("PageHeight"));
    foreground.back_page = Some(2);
    let mut back = Page::new(2, "Scene background");
    back.background = true;
    back.sheet = Arc::clone(&foreground.sheet);
    // A numeric universal name is resolved without the mutable display-name aliases.
    foreground.name_u = Some(Arc::from("1"));
    let prefix = "Pages[1]!";
    for (key, value) in [("PageWidth", w), ("PageHeight", h)] {
        formula(&mut Arc::make_mut(&mut back.sheet).cells, key, &format!("{prefix}{key}"), value, b)?;
    }
    let mut shape = Shape::new(1);
    shape.kind = ShapeType::Shape;
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (key, source, v) in
        [("Width", "ThePage!PageWidth", w), ("Height", "ThePage!PageHeight", h), ("PinX", "Width*0.5", w * 0.5), ("PinY", "Height*0.5", h * 0.5)]
    {
        formula(&mut sheet.cells, key, source, v, b)?;
    }
    for (key, f, v) in [("LocPinX", "Width*0.5", w * 0.5), ("LocPinY", "Height*0.5", h * 0.5)] {
        formula(&mut sheet.cells, key, f, v, b)?;
    }
    text(&mut sheet.cells, "FillForegnd", &paint::cell_text(value), b)?;
    if value.a < u8::MAX {
        put(&mut sheet.cells, "FillForegndTrans", 1. - paint::alpha(value), None, b)?;
    }
    for (key, v) in [("FillPattern", 1.), ("LinePattern", 0.), ("LockSelect", 1.), ("LockDelete", 1.)] {
        put(&mut sheet.cells, key, v, None, b)?;
    }
    let mut g = Section::new("Geometry", Some(0));
    b.model(2048)?;
    for (at, (x, y)) in [(0., 0.), (1., 0.), (1., 1.), (0., 1.), (0., 0.)].into_iter().enumerate() {
        b.model(2048)?;
        let mut r = Row {
            ix: Some(u32::try_from(at).map_err(|_| ImportError::limit())?),
            row_type: Some(Arc::from(if at == 0 { "MoveTo" } else { "LineTo" })),
            ..Default::default()
        };
        formula(&mut r.cells, "X", &format!("Width*{x}"), w * x, b)?;
        formula(&mut r.cells, "Y", &format!("Height*{y}"), h * y, b)?;
        g.rows.push(Arc::new(r));
    }
    sheet.push_section(Arc::new(g));
    back.shapes = ShapeList::from_vec(vec![Arc::new(shape)]);
    doc.pages.push(Arc::new(back));
    Ok(())
}
