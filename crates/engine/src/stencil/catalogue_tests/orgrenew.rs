//! `docs/editing-commands.md`: the org chart positions whose `name` member 0.2.7 unlocked (the
//! owner's ruling Q48 (a) of 2026-12-07) changed under the identities 0.2.6 ships, so they take new ones, the next free ordinals of their series, and keep none of the old.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::*;

/// Whether `shape` holds the org chart `name` member of a position's band: the member `name_member` makes, which holds the inner band's three move and rotation locks and no `LockWidth`.
/// A Compact card's own `name` member is no band member: it takes the position members' locks, `LockWidth` among them.
fn holds_band_name(shape: &Shape) -> bool {
    let is_band_name = shape.name.as_deref() == Some("name") && !shape.sheet.cells.contains_key(&CellName::new("LockWidth"));
    is_band_name || shape.children.iter().any(|child| holds_band_name(child))
}

#[test]
fn every_org_master_that_holds_the_name_member_writes_an_ordinal_resized_gives_it() {
    // The member that changed under 0.2.6's identity is found by the shape tree, not by a list of ids: a master built with it must write an ordinal `RESIZED` gives it,
    // which is not the ordinal its descriptor declares (the one 0.2.6 wrote).
    let mut found = Vec::new();
    let mut wrong = Vec::new();
    for spec in all_masters().filter(|m| crate::stencil::hooks::family_of(m).is_some()) {
        if !build_master(spec, 1).shapes.iter().any(|shape| holds_band_name(shape)) {
            continue;
        }
        found.push(spec.id);
        let (series, was) = spec.identity;
        match crate::stencil::meta::renewed::resized_ordinal_of(spec.id) {
            Some(now) if now != was && spec.written_identity() == (series, now) => {}
            Some(now) => wrong.push(format!("{}: writes ({series}, {now}), not the declared ({series}, {was})", spec.id)),
            None => wrong.push(format!("{}: holds the name member and writes its 0.2.6 identity ({series}, {was})", spec.id)),
        }
    }
    assert!(!found.is_empty(), "no org master holds the name member: the search reads the wrong shape");
    assert!(
        wrong.is_empty(),
        "{} of {} masters that hold the org name member write no new identity:\n{}",
        wrong.len(),
        found.len(),
        wrong.join("\n")
    );
}
