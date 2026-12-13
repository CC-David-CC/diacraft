//! Native model assembly after identities and world bounds have been checked.
mod background;
mod cells;
mod connectors;
mod frames;
mod freehand;
mod groups;
pub(crate) mod images;
mod labels;
mod shapes;
mod styles;
mod text;
use crate::{
    ImportError,
    geom::{Bounds, PageTransform},
    scene::Scene,
    work::Budget,
};
use diacraft_doc::Document;
use std::sync::Arc;
pub(crate) use text::family_number;

pub(crate) fn build(mut scene: Scene, media: images::MediaTable, budget: &mut Budget<'_>) -> Result<Document, ImportError> {
    budget.model(65536)?;
    let mut doc = Document::new_blank();
    let mut bounds = None;
    budget.charge(1, u64::try_from(scene.elements.len()).map_err(|_| ImportError::limit())?.checked_mul(64).ok_or_else(ImportError::limit)?)?;
    let mut world_bounds = Vec::new();
    world_bounds.try_reserve_exact(scene.elements.len()).map_err(|_| crate::scene::memory())?;
    for e in &scene.elements {
        if e.deleted {
            world_bounds.push(None);
            continue;
        }
        budget.charge(1, 0)?;
        let b = Bounds::of(e, budget)?;
        world_bounds.push(Some(b));
        // Keep group frames geometric; only page fitting includes the painted stroke.
        let mut painted = b;
        if !matches!(e.kind.as_str(), "text" | "image") && !(e.kind == "freedraw" && e.degenerate) && crate::paint::stroke_shows(e) {
            let radius = crate::paint::line_px(e) * 0.5;
            painted.min.x -= radius;
            painted.min.y -= radius;
            painted.max.x += radius;
            painted.max.y += radius;
        }
        match &mut bounds {
            Some(current) => Bounds::include(current, painted),
            None => bounds = Some(painted),
        }
    }
    let frame_plan = frames::plan(&scene, budget)?;
    frames::apply(&mut scene, frame_plan, budget)?;
    let group_plan = groups::plan(&scene, &world_bounds, budget)?;
    let label_plan = labels::resolve(&scene, budget)?;
    let Some(bounds) = bounds else {
        background::apply(&mut doc, &scene.background, budget)?;
        return Ok(doc);
    };
    let place = PageTransform::for_bounds(bounds, budget.limits)?;
    let mut made = Vec::new();
    let page = Arc::make_mut(doc.pages.get_mut(0).ok_or_else(ImportError::malformed)?);
    let (w, h) = place.page_inches();
    let sheet = Arc::make_mut(&mut page.sheet);
    cells::put(&mut sheet.cells, "PageWidth", w, Some("IN"), budget)?;
    cells::put(&mut sheet.cells, "PageHeight", h, Some("IN"), budget)?;
    for (at, e) in scene.elements.iter().enumerate() {
        if e.deleted {
            continue;
        }
        let id = u32::try_from(at).map_err(|_| ImportError::limit())?.checked_add(1).ok_or_else(ImportError::limit)?;
        made.try_reserve(1).map_err(|_| crate::scene::memory())?;
        made.push(if e.kind == "image" {
            images::build(e, id, &place, &media, budget)?
        } else if e.kind == "freedraw" || freehand::closed(e) {
            freehand::build(e, id, &place, budget)?
        } else if connectors::is_linear(e) {
            connectors::build(e, id, &place, budget)?
        } else {
            shapes::build(e, id, &place, budget)?
        });
    }
    page.connects = diacraft_doc::Connects::from_vec(connectors::attach(&scene, &mut made, budget)?);
    labels::apply(&scene, &mut made, label_plan, &place, budget)?;
    page.shapes = groups::assemble(made, group_plan, &place, budget)?;
    for e in scene.elements.iter().filter(|e| !e.deleted && e.kind == "text") {
        if let Some(name) = text::font(e)
            && !doc.fonts.iter().any(|f| f.name_u.as_ref() == name)
        {
            budget.model(2048)?;
            Arc::make_mut(&mut doc.fonts).push(diacraft_doc::FaceName { name_u: Arc::from(name), raw: Default::default(), ext: Default::default() });
        }
    }
    background::apply(&mut doc, &scene.background, budget)?;
    doc.check_limits().map_err(|_| ImportError::limit())?;
    Ok(doc)
}
