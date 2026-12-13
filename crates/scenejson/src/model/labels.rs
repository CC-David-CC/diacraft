//! Temporary ownership resolution. Only native formulas survive construction.
use super::cells::formula;
use crate::{
    ImportError,
    geom::{PageTransform, Point, source_point},
    scene::Scene,
    work::Budget,
};
use diacraft_doc::Shape;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};
pub(super) struct LabelPlan(Vec<(usize, usize)>);
/// The source editor puts a label in these and no other: never in a `line`.
fn holds_label(kind: &str) -> bool {
    matches!(kind, "rectangle" | "ellipse" | "diamond" | "arrow")
}
pub(super) fn resolve(scene: &Scene, b: &mut Budget<'_>) -> Result<LabelPlan, ImportError> {
    let mut ids = BTreeMap::new();
    let mut reverse = BTreeMap::new();
    // The first shape that can hold a label and lists each text: a text with no `containerId` is its label, as the source editor fills the field in.
    let mut listed = BTreeMap::new();
    // Texts that two shapes list as their label: each keeps the owner its own `containerId` names.
    let mut conflicted = BTreeSet::new();
    for (i, e) in scene.elements.iter().enumerate().filter(|(_, e)| !e.deleted) {
        b.charge(1, 512)?;
        ids.insert(e.id.as_str(), i);
    }
    for (i, e) in scene.elements.iter().enumerate().filter(|(_, e)| !e.deleted) {
        for r in e.bound.iter().flatten().filter(|r| r.kind == "text") {
            b.charge(u64::from(ids.len().max(1).ilog2()) + 1, 384)?;
            if !ids.get(r.id.as_str()).and_then(|i| scene.elements.get(*i)).is_some_and(|target| target.kind == "text") {
                b.note("label_inconsistent", &r.id)?;
                continue;
            }
            if holds_label(&e.kind) {
                listed.entry(r.id.as_str()).or_insert(i);
            }
            if let Some(old) = reverse.insert(r.id.as_str(), i)
                && old != i
                && conflicted.insert(r.id.as_str())
            {
                b.note("label_owner_conflict", &r.id)?;
            }
        }
    }
    let mut out = Vec::new();
    for (i, e) in scene.elements.iter().enumerate().filter(|(_, e)| !e.deleted && e.kind == "text") {
        let owner = match e.container.as_deref() {
            Some(named) => ids.get(named).copied(),
            None => listed.get(e.id.as_str()).copied(),
        };
        if let Some(r) = reverse.get(e.id.as_str())
            && Some(*r) != owner
            && !conflicted.contains(e.id.as_str())
        {
            b.note("label_inconsistent", &e.id)?;
        }
        if let Some(o) = owner {
            let target = scene.elements.get(o).ok_or_else(ImportError::malformed)?;
            if holds_label(&target.kind) {
                b.charge(1, 64)?;
                out.push((i, o));
                continue;
            }
        }
        if e.container.is_some() {
            b.note("label_detached", &e.id)?;
        }
    }
    Ok(LabelPlan(out))
}
pub(super) fn apply(scene: &Scene, shapes: &mut [Shape], plan: LabelPlan, place: &PageTransform, b: &mut Budget<'_>) -> Result<(), ImportError> {
    let mut positions = BTreeMap::new();
    for (at, (i, _)) in scene.elements.iter().enumerate().filter(|(_, e)| !e.deleted).enumerate() {
        b.charge(1, 128)?;
        positions.insert(i, at);
    }
    for (label, owner) in plan.0 {
        let e = scene.elements.get(label).ok_or_else(ImportError::malformed)?;
        let target = scene.elements.get(owner).ok_or_else(ImportError::malformed)?;
        let p = place.map(Point { x: e.x + e.width * 0.5, y: e.y + e.height * 0.5 })?;
        let id = shapes.get(*positions.get(&owner).ok_or_else(ImportError::malformed)?).ok_or_else(ImportError::malformed)?.id;
        let point = if super::connectors::is_linear(target) {
            let mut points = Vec::new();
            b.charge(1, u64::try_from(target.points.len()).map_err(|_| ImportError::limit())?.saturating_mul(32))?;
            for v in &target.points {
                points.push(place.map(source_point(target, *v))?);
            }
            let total: f64 = points
                .windows(2)
                .map(|v| match v {
                    [a, z] => (z.x - a.x).hypot(z.y - a.y),
                    _ => 0.,
                })
                .sum();
            if total <= 1e-12 {
                b.note("label_detached", &e.id)?;
                continue;
            }
            let mut distance = f64::INFINITY;
            let mut travel = 0.;
            let mut walked = 0.;
            for pair in points.windows(2) {
                b.charge(1, 0)?;
                let [a, z] = pair else {
                    return Err(ImportError::malformed());
                };
                let (dx, dy) = (z.x - a.x, z.y - a.y);
                let len = dx.hypot(dy);
                if len <= 1e-12 {
                    continue;
                }
                let t = (((p.x - a.x) * dx + (p.y - a.y) * dy) / (len * len)).clamp(0., 1.);
                let d = (p.x - a.x - t * dx).hypot(p.y - a.y - t * dy);
                if d < distance {
                    distance = d;
                    travel = (walked + t * len) / total;
                }
                walked += len;
            }
            // `labelPosition` is a field of the label only.
            let t = e.label_position.unwrap_or(travel);
            let mut remain = t * total;
            let mut tangent = Point { x: 1., y: 0. };
            let mut anchor = *points.first().ok_or_else(ImportError::malformed)?;
            for pair in points.windows(2) {
                let [a, z] = pair else {
                    return Err(ImportError::malformed());
                };
                let len = (z.x - a.x).hypot(z.y - a.y);
                if len > 0. {
                    let f = (remain / len).clamp(0., 1.);
                    anchor = Point { x: a.x + (z.x - a.x) * f, y: a.y + (z.y - a.y) * f };
                    tangent = Point { x: (z.x - a.x) / len, y: (z.y - a.y) / len };
                    if remain < len - 1e-12 * total.max(1.) {
                        break;
                    }
                    remain -= len;
                }
            }
            let normal = -(p.x - anchor.x) * tangent.y + (p.y - anchor.y) * tangent.x;
            let along = (p.x - anchor.x) * tangent.x + (p.y - anchor.y) * tangent.y;
            let path = format!("POINTALONGPATH(Sheet.{id}!Geometry1.Path,{t:.17},{normal:.17})");
            let angle = format!("ANGLEALONGPATH(Sheet.{id}!Geometry1.Path,{t:.17})");
            // Both offsets belong to the owner frame, so rotation and reparenting carry them together.
            format!("PAR(PNT(PNTX({path})+({along:.17})*COS({angle}),PNTY({path})+({along:.17})*SIN({angle})))")
        } else {
            let (sin, cos) = target.angle.sin_cos();
            let (dx, dy) = (e.x + e.width * 0.5 - target.x - target.width * 0.5, e.y + e.height * 0.5 - target.y - target.height * 0.5);
            let u = (dx * cos + dy * sin + target.width * 0.5) / target.width;
            let v = (-dx * sin + dy * cos + target.height * 0.5) / target.height;
            if !u.is_finite() || !v.is_finite() || target.width / 96. < 0.5e-9 || target.height / 96. < 0.5e-9 {
                b.note("label_detached", &e.id)?;
                continue;
            }
            format!("PAR(PNT(Sheet.{id}!Width*{u:.17},Sheet.{id}!Height*{:.17}))", 1. - v)
        };
        let shape = shapes.get_mut(*positions.get(&label).ok_or_else(ImportError::malformed)?).ok_or_else(ImportError::malformed)?;
        let sheet = Arc::make_mut(&mut shape.sheet);
        formula(&mut sheet.cells, "PinX", &format!("PNTX({point})"), p.x, b)?;
        formula(&mut sheet.cells, "PinY", &format!("PNTY({point})"), p.y, b)?;
        b.note("label_approximated", &e.id)?;
    }
    Ok(())
}
