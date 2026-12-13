//! Validate the source hierarchy and preserve only contiguous laminar groups.
//! Assembly uses an interval stack; no recursive walk or repeated scan of scene elements.
use super::cells::{formula, put};
use crate::{
    ErrorKind, ImportError,
    geom::{Bounds, PageTransform, Point},
    scene::{Scene, memory},
    work::Budget,
};
use diacraft_doc::{Links, Shape, ShapeList, ShapeType, Sheet};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};
struct Group {
    parent: Option<usize>,
    seen: bool,
    broken: bool,
    parents: Vec<usize>,
    bounds: Option<Bounds>,
    first: usize,
    last: usize,
    count: usize,
    name: String,
}
pub(super) struct GroupPlan {
    groups: Vec<Group>,
    members: Vec<Vec<usize>>,
    first_id: u32,
}
pub(super) fn plan(scene: &Scene, world_bounds: &[Option<Bounds>], b: &mut Budget<'_>) -> Result<GroupPlan, ImportError> {
    let mut ids = BTreeMap::<String, usize>::new();
    let mut groups = Vec::<Group>::new();
    let mut members = Vec::new();
    let mut edges = BTreeSet::new();
    let mut order = 0usize;
    for (element, e) in scene.elements.iter().enumerate() {
        // Transient selection helpers have no hierarchy; real deleted elements still validate theirs.
        if e.kind == "selection" {
            continue;
        }
        let bounds = world_bounds.get(element).copied().ok_or_else(ImportError::malformed)?;
        b.charge(1, 512)?;
        let mut chain = Vec::new();
        chain.try_reserve(e.groups.len()).map_err(|_| memory())?;
        for name in &e.groups {
            b.charge(1, 0)?;
            let index = match ids.get(name) {
                Some(i) => *i,
                None => {
                    b.charge(1, 4096)?;
                    let i = groups.len();
                    groups.try_reserve(1).map_err(|_| memory())?;
                    groups.push(Group {
                        parent: None,
                        seen: false,
                        broken: false,
                        parents: Vec::new(),
                        bounds: None,
                        first: usize::MAX,
                        last: 0,
                        count: 0,
                        name: name.clone(),
                    });
                    ids.insert(name.clone(), i);
                    i
                }
            };
            chain.push(index);
        }
        for (at, &index) in chain.iter().enumerate() {
            b.charge(1, 0)?;
            let parent = chain.get(at + 1).copied();
            let group = groups.get_mut(index).ok_or_else(ImportError::malformed)?;
            if group.seen && group.parent != parent {
                group.broken = true;
            } else {
                group.parent = parent;
                group.seen = true;
            }
            if let Some(parent) = parent {
                b.charge(1, 128)?;
                if edges.insert((index, parent)) {
                    group.parents.try_reserve(1).map_err(|_| memory())?;
                    group.parents.push(parent);
                }
            }
            if !e.deleted {
                group.first = group.first.min(order);
                group.last = order;
                group.count = group.count.checked_add(1).ok_or_else(ImportError::limit)?;
                let bounds = bounds.ok_or_else(ImportError::malformed)?;
                if let Some(current) = &mut group.bounds { current.include(bounds) } else { group.bounds = Some(bounds) }
            }
        }
        if !e.deleted {
            members.try_reserve(1).map_err(|_| memory())?;
            members.push(chain);
            order = order.checked_add(1).ok_or_else(ImportError::limit)?;
        }
    }
    check_cycles(&groups, b)?;
    for group in &mut groups {
        b.charge(1, 0)?;
        if group.count > 0 && group.last.checked_sub(group.first).and_then(|n| n.checked_add(1)) != Some(group.count) {
            group.broken = true;
        }
    }
    // Removing a conflicting ancestor can expose conflicting parents below it.
    // Each changing pass removes a level; the source depth bounds the number of passes.
    b.charge(1, u64::try_from(groups.len()).map_err(|_| ImportError::limit())?.checked_mul(32).ok_or_else(ImportError::limit)?)?;
    let mut parents = vec![None; groups.len()];
    let mut stable = false;
    for _ in 0..=b.limits.max_group_depth.min(64) {
        b.charge(u64::try_from(groups.len()).map_err(|_| ImportError::limit())?, 0)?;
        parents.fill(None);
        let mut changed = false;
        for chain in &mut members {
            b.charge(u64::try_from(chain.len()).map_err(|_| ImportError::limit())?, 0)?;
            chain.retain(|i| groups.get(*i).is_some_and(|g| !g.broken));
            for (at, &index) in chain.iter().enumerate() {
                b.charge(1, 0)?;
                let parent = chain.get(at + 1).copied();
                let seen = parents.get_mut(index).ok_or_else(ImportError::malformed)?;
                if let Some((previous, conflict)) = seen {
                    *conflict |= *previous != parent;
                } else {
                    *seen = Some((parent, false));
                }
            }
        }
        // Every chain in this pass must see the same retained hierarchy.
        b.charge(u64::try_from(groups.len()).map_err(|_| ImportError::limit())?, 0)?;
        for (group, seen) in groups.iter_mut().zip(&parents) {
            if seen.is_some_and(|(_, conflict)| conflict) {
                group.broken = true;
                changed = true;
            }
        }
        if !changed {
            stable = true;
            break;
        }
    }
    if !stable {
        return Err(ImportError::limit());
    }
    for group in &groups {
        if group.broken && group.count > 0 {
            b.note("group_flattened", &group.name)?;
        }
    }
    let first_id = u32::try_from(scene.elements.len()).map_err(|_| ImportError::limit())?.checked_add(1).ok_or_else(ImportError::limit)?;
    Ok(GroupPlan { groups, members, first_id })
}
fn check_cycles(groups: &[Group], b: &mut Budget<'_>) -> Result<(), ImportError> {
    b.charge(
        u64::try_from(groups.len()).map_err(|_| ImportError::limit())?,
        u64::try_from(groups.len()).map_err(|_| ImportError::limit())?.saturating_mul(64),
    )?;
    let mut colours = Vec::<u8>::new();
    colours.try_reserve_exact(groups.len()).map_err(|_| memory())?;
    colours.resize(groups.len(), 0);
    let mut depths = vec![1usize; groups.len()];
    let mut stack = Vec::new();
    stack.try_reserve(b.limits.max_group_depth.min(64).saturating_add(1)).map_err(|_| memory())?;
    for start in 0..groups.len() {
        if colours.get(start) != Some(&0) {
            continue;
        }
        if let Some(c) = colours.get_mut(start) {
            *c = 1;
        }
        stack.push((start, 0usize));
        while let Some((at, next)) = stack.last_mut() {
            b.charge(1, 0)?;
            let parent = groups.get(*at).and_then(|g| g.parents.get(*next)).copied();
            if let Some(parent) = parent {
                *next = next.checked_add(1).ok_or_else(ImportError::limit)?;
                match colours.get(parent).copied().ok_or_else(ImportError::malformed)? {
                    1 => {
                        return Err(ImportError::new(
                            ErrorKind::InvalidReference,
                            "scenejson_group_cycle",
                            "the scene group hierarchy contains a cycle",
                        ));
                    }
                    0 => {
                        if stack.len() >= b.limits.max_group_depth.min(64) {
                            return Err(ImportError::limit());
                        }
                        if let Some(c) = colours.get_mut(parent) {
                            *c = 1;
                        }
                        stack.push((parent, 0));
                    }
                    _ => {
                        let depth = depths.get(parent).copied().ok_or_else(ImportError::malformed)?.checked_add(1).ok_or_else(ImportError::limit)?;
                        let own = depths.get_mut(*at).ok_or_else(ImportError::malformed)?;
                        *own = (*own).max(depth);
                    }
                }
            } else {
                let depth = depths.get(*at).copied().ok_or_else(ImportError::malformed)?;
                if depth > b.limits.max_group_depth.min(64) {
                    return Err(ImportError::limit());
                }
                if let Some(c) = colours.get_mut(*at) {
                    *c = 2;
                }
                stack.pop();
                if let Some((parent, _)) = stack.last() {
                    let own = depths.get_mut(*parent).ok_or_else(ImportError::malformed)?;
                    *own = (*own).max(depth.checked_add(1).ok_or_else(ImportError::limit)?);
                }
            }
        }
    }
    Ok(())
}
struct Frame {
    index: usize,
    children: ShapeList,
}
pub(super) fn assemble(shapes: Vec<Shape>, plan: GroupPlan, place: &PageTransform, b: &mut Budget<'_>) -> Result<ShapeList, ImportError> {
    if shapes.len() != plan.members.len() {
        return Err(ImportError::malformed());
    }
    let mut output = ShapeList::new();
    let mut stack = Vec::<Frame>::new();
    stack.try_reserve(b.limits.max_group_depth.min(64)).map_err(|_| memory())?;
    for (shape, chain) in shapes.into_iter().zip(&plan.members) {
        b.charge(1, 0)?;
        let common = stack.iter().zip(chain.iter().rev()).take_while(|(f, i)| f.index == **i).count();
        while stack.len() > common {
            close(&mut stack, &mut output, &plan, place, b)?;
        }
        for &index in chain.iter().rev().skip(common) {
            b.model(512)?;
            stack.push(Frame { index, children: ShapeList::new() });
        }
        insert(shape, &mut stack, &mut output, &plan, place, b)?;
    }
    while !stack.is_empty() {
        close(&mut stack, &mut output, &plan, place, b)?;
    }
    Ok(output)
}
fn origin(plan: &GroupPlan, index: usize, place: &PageTransform) -> Result<(Point, f64, f64), ImportError> {
    let bounds = plan.groups.get(index).and_then(|g| g.bounds).ok_or_else(ImportError::malformed)?;
    let origin = place.map(Point { x: bounds.min.x, y: bounds.max.y })?;
    Ok((origin, (bounds.max.x - bounds.min.x).max(1.) / 96., (bounds.max.y - bounds.min.y).max(1.) / 96.))
}
fn insert(
    mut shape: Shape,
    stack: &mut [Frame],
    out: &mut ShapeList,
    plan: &GroupPlan,
    place: &PageTransform,
    b: &mut Budget<'_>,
) -> Result<(), ImportError> {
    if let Some(frame) = stack.last_mut() {
        let (origin, _, _) = origin(plan, frame.index, place)?;
        let sheet = Arc::make_mut(&mut shape.sheet);
        for (name, offset) in
            [("PinX", origin.x), ("PinY", origin.y), ("BeginX", origin.x), ("BeginY", origin.y), ("EndX", origin.x), ("EndY", origin.y)]
        {
            if let Some(n) = sheet.cells.get(name).and_then(|c| c.value.as_ref()).and_then(|v| v.number()) {
                let source = sheet.cells.get(name).and_then(|c| c.formula.text()).map(str::to_owned);
                if let Some(source) = source {
                    formula(&mut sheet.cells, name, &source, n - offset, b)?;
                } else {
                    put(&mut sheet.cells, name, n - offset, Some("IN"), b)?;
                }
            }
        }
        frame.children.push(Arc::new(shape));
    } else {
        out.push(Arc::new(shape));
    }
    Ok(())
}
fn close(stack: &mut Vec<Frame>, out: &mut ShapeList, plan: &GroupPlan, place: &PageTransform, b: &mut Budget<'_>) -> Result<(), ImportError> {
    let frame = stack.pop().ok_or_else(ImportError::malformed)?;
    b.model(8192)?;
    let (origin, w, h) = origin(plan, frame.index, place)?;
    let id = plan.first_id.checked_add(u32::try_from(frame.index).map_err(|_| ImportError::limit())?).ok_or_else(ImportError::limit)?;
    let mut shape = Shape::new(id);
    shape.kind = ShapeType::Group;
    shape.children = frame.children;
    let mut sheet = Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Default::default() };
    for (name, n) in [("PinX", origin.x + w * 0.5), ("PinY", origin.y + h * 0.5), ("Width", w), ("Height", h)] {
        put(&mut sheet.cells, name, n, Some("IN"), b)?;
    }
    put(&mut sheet.cells, "Angle", 0., Some("DEG"), b)?;
    formula(&mut sheet.cells, "LocPinX", "Width*0.5", w * 0.5, b)?;
    formula(&mut sheet.cells, "LocPinY", "Height*0.5", h * 0.5, b)?;
    shape.sheet = Arc::new(sheet);
    insert(shape, stack, out, plan, place, b)
}
