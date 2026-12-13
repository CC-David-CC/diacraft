//! **A valve dropped on a pipeline splits it**: the valve turns to the pipeline's direction, the pipeline ends at the valve's inlet, and a second pipeline of the same
//! master runs from the valve's outlet to where the first one ended, glued there as it was; all in the drop's one undo step.
//!
//! * Our rule: a master of Valves and Fittings with an inlet at the middle of its left side and an outlet at the middle of its right side, dropped with its centre within
//!   half its width of a straight pipeline of the Pipelines stencil (or any line whose `User.ShapeClass` is "Pipelines"; straight: its route draws the line from its begin to its end,
//!   line jumps apart), splits that pipeline. The new pipeline is a fresh drop of the same
//!   master: the first one keeps its Shape Data and text. A drop anywhere else, or of another master, changes nothing more.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, SheetRef};

use crate::draw::connector_split::{distance, runs_straight};
use crate::draw::{End, EndGlue, Follow, Problem, Which, connector_info, reconnect_connector};
use crate::stencil::{self, MasterSpec};

/// What a split made: the pipeline cut at the valve and the new one past it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Split {
    pub cut: u32,
    pub added: u32,
}

/// The most shapes of a page the search for a pipeline looks at: a page is a person's, and the search never goes past it.
const MAX_LOOKED: usize = 20_000;

/// The valve's inlet and outlet: the indexes of its connection points at the middles of its left and right sides.
pub(super) fn ports(spec: &MasterSpec) -> Option<(u32, u32)> {
    if !spec.id.starts_with("pe-valves-fittings.") {
        return None;
    }
    // The points of a box of 1 by 1 are their shares of it.
    let points = super::connection_offsets(spec, 1.0, 1.0);
    let found = |x: f64| points.iter().position(|(px, py)| (px - x).abs() < 1e-9 && (py - 0.5).abs() < 1e-9);
    let (inlet, outlet) = (found(0.0)?, found(1.0)?);
    Some((u32::try_from(inlet).ok()?, u32::try_from(outlet).ok()?))
}

fn number(doc: &Document, page: u32, id: u32, cell: &CellAddr) -> Option<f64> {
    let at = crate::draw::page_index::find_shape(doc, page, id)?;
    let found = Resolver::new(doc).resolve(&SheetRef::Shape(at), cell)?;
    found.value.cell.and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number).filter(|n| n.is_finite())
}

fn text(doc: &Document, page: u32, id: u32, cell: &CellAddr) -> Option<String> {
    let at = crate::draw::page_index::find_shape(doc, page, id)?;
    let found = Resolver::new(doc).resolve(&SheetRef::Shape(at), cell)?;
    found.value.cell.and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned())
}

/// The built-in pipeline master of shape `id`, if it is a pipeline.
fn pipeline_master(doc: &Document, page: u32, id: u32) -> Option<&'static MasterSpec> {
    let class = text(doc, page, id, &CellAddr::in_row("User", None, RowKey::name("ShapeClass"), "Value"))?;
    if class != "Pipelines" {
        return None;
    }
    let at = crate::draw::page_index::find_shape(doc, page, id)?;
    let name = doc.shape(&at)?.master.and_then(|m| doc.master(m)).and_then(|m| m.name.clone())?;
    stencil::find_master(&name).filter(|m| m.is_connector())
}

/// A valve `id` was just dropped on page `page` with its centre at `at` (drawing units): splits the pipeline under it. The document is changed only when the whole split
/// works; `Ok(None)` when there is nothing to split.
pub(super) fn on_drop(doc: &mut Document, page: u32, id: u32, spec: &MasterSpec, at: (f64, f64), above: u32) -> Result<Option<Split>, Problem> {
    let Some((inlet, outlet)) = ports(spec) else { return Ok(None) };
    let reach = number(doc, page, id, &CellAddr::direct("Width")).unwrap_or(0.0).abs() / 2.0 + 1e-9;
    let ids: Vec<u32> =
        Resolver::new(doc).shapes(Owner::Page(page)).map(|list| list.iter().take(MAX_LOOKED).map(|s| s.id).collect()).unwrap_or_default();
    let mut found = None;
    for pipe in ids.into_iter().filter(|other| *other != id) {
        let Some(master) = pipeline_master(doc, page, pipe) else { continue };
        let cell = |name: &str| number(doc, page, pipe, &CellAddr::direct(name));
        let (Some(bx), Some(by), Some(ex), Some(ey)) = (cell("BeginX"), cell("BeginY"), cell("EndX"), cell("EndY")) else { continue };
        if distance(at, (bx, by), (ex, ey)) <= reach && runs_straight(doc, page, pipe, (bx, by), (ex, ey)) {
            found = Some((pipe, master, (bx, by), (ex, ey)));
            break;
        }
    }
    let Some((pipe, master, begin, end)) = found else { return Ok(None) };
    let mut trial = doc.clone();
    let split = split(&mut trial, page, (id, inlet, outlet), (pipe, master, begin, end), above)?;
    *doc = trial;
    Ok(Some(split))
}

fn split(
    doc: &mut Document,
    page: u32,
    (valve, inlet, outlet): (u32, u32, u32),
    (pipe, master, begin, end): (u32, &'static MasterSpec, (f64, f64), (f64, f64)),
    above: u32,
) -> Result<Split, Problem> {
    // The valve turns to the pipeline's direction, its inlet toward the pipeline's begin.
    let angle = (end.1 - begin.1).atan2(end.0 - begin.0);
    let at = crate::draw::page_index::find_shape(doc, page, valve).ok_or_else(|| Problem::failed("the valve went away"))?;
    crate::draw::write_quantity(doc, &SheetRef::Shape(at), "Angle", &diacraft_units::Quantity::new(angle, diacraft_units::Unit::Radian))?;
    let old_end = connector_info(doc, page, pipe).end;
    // The second pipeline: a drop of the same master, its ends then set.
    let added = crate::draw::drop_shape_from(doc, page, master, end, above, Follow::Page, Some("pe-pipelines"))?.id;
    reconnect_connector(doc, page, pipe, Which::End, &End::Shape { id: valve, point: Some(inlet) })?;
    reconnect_connector(doc, page, added, Which::Begin, &End::Shape { id: valve, point: Some(outlet) })?;
    let target = match old_end {
        Some(EndGlue::Point { shape, index }) => End::Shape { id: shape, point: Some(index) },
        Some(EndGlue::Whole { shape }) => End::Shape { id: shape, point: None },
        None => End::Point { x: end.0, y: end.1 },
    };
    reconnect_connector(doc, page, added, Which::End, &target)?;
    Ok(Split { cut: pipe, added })
}
