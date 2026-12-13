//! Frame boundaries use ordinary cells; grouping never changes source draw order.
use crate::{ErrorKind, ImportError, paint::is_frame, scene::Scene, work::Budget};
use std::collections::{BTreeMap, BTreeSet};
fn invalid(words: &str) -> ImportError {
    ImportError::new(ErrorKind::InvalidReference, "scenejson_frame_invalid", words)
}
pub(super) struct FramePlan(Vec<(String, Vec<usize>)>);
pub(super) fn plan(scene: &Scene, b: &mut Budget<'_>) -> Result<FramePlan, ImportError> {
    let mut frames = BTreeMap::new();
    let mut positions = BTreeMap::new();
    let mut used = BTreeSet::new();
    for (visible, (i, e)) in scene.elements.iter().enumerate().filter(|(_, e)| !e.deleted).enumerate() {
        b.charge(1, 1024)?;
        positions.insert(i, visible);
        if is_frame(&e.kind) {
            frames.insert(e.id.as_str(), i);
        }
        for g in &e.groups {
            b.charge(1, 128)?;
            used.insert(g.as_str());
        }
    }
    // A bounded walk also validates nested frames which cannot safely share a native group.
    for index in frames.values() {
        let mut chain = BTreeSet::new();
        let mut at = Some(*index);
        while let Some(i) = at {
            b.charge(1, 256)?;
            if !chain.insert(i) {
                return Err(invalid("the scene contains a frame reference cycle"));
            }
            if chain.len() > b.limits.max_group_depth.min(64) {
                return Err(invalid("the scene exceeds the frame depth limit"));
            }
            let e = scene.elements.get(i).ok_or_else(ImportError::malformed)?;
            at = e.frame.as_deref().and_then(|id| frames.get(id)).copied();
        }
    }
    let mut members: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for i in frames.values() {
        b.charge(1, 128)?;
        members.insert(*i, vec![*i]);
    }
    for (i, e) in scene.elements.iter().enumerate().filter(|(_, e)| !e.deleted) {
        if let Some(id) = &e.frame {
            b.charge(1, 128)?;
            if let Some(owner) = frames.get(id.as_str()) {
                members.get_mut(owner).ok_or_else(ImportError::malformed)?.push(i);
            } else {
                b.note("frame_membership_unresolved", &e.id)?;
            }
        }
    }
    let mut groups = Vec::new();
    for (frame, mut members) in members {
        let e = scene.elements.get(frame).ok_or_else(ImportError::malformed)?;
        b.note("frame_clipping_approximated", &e.id)?;
        if members.len() < 2 {
            continue;
        }
        b.charge(u64::try_from(members.len()).map_err(|_| ImportError::limit())?.saturating_mul(20), 0)?;
        members.sort_unstable();
        let first = members.first().and_then(|i| positions.get(i)).copied().ok_or_else(ImportError::malformed)?;
        let last = members.last().and_then(|i| positions.get(i)).copied().ok_or_else(ImportError::malformed)?;
        let safe = last.checked_sub(first).and_then(|v| v.checked_add(1)) == Some(members.len())
            && e.frame.is_none()
            && members.iter().all(|i| scene.elements.get(*i).is_some_and(|v| v.groups.is_empty() && (*i == frame || !is_frame(&v.kind))));
        if !safe {
            b.note("frame_coupling_approximated", &e.id)?;
            continue;
        }
        b.charge(1, 1024)?;
        let mut name = format!("__scene_frame_{frame}");
        while used.contains(name.as_str()) {
            b.charge(1, 512)?;
            if name.len() >= 256 {
                return Err(ImportError::limit());
            }
            name.push('_');
        }
        groups.push((name, members));
    }
    Ok(FramePlan(groups))
}
pub(super) fn apply(scene: &mut Scene, plan: FramePlan, b: &mut Budget<'_>) -> Result<(), ImportError> {
    for (name, members) in plan.0 {
        for i in members {
            b.charge(1, 512)?;
            scene.elements.get_mut(i).ok_or_else(ImportError::malformed)?.groups.push(name.clone());
        }
    }
    Ok(())
}
