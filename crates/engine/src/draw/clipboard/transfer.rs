//! Moving or copying shapes to another page of the drawing (`shape.transfer_page`).
//!
//! A transfer is a copy and a paste that leave the clipboard alone, and, for a move, the removal a cut makes of the originals; the command makes them one undo step. What leaves the
//! page is what Copy and Cut take: the shapes named with all inside them, a container with its members, a shape with the callouts tied to it
//! and the data graphics that show it, and a list of lanes with its frame. A move is refused in words, with nothing changed, when a lock keeps any of what it would take.
//!
//! The paste ([`PasteRoute::Transfer`]) keeps the shapes at their place on paper whatever the drawing scales of the two pages ([`scale_between`]): they go as one, the middle of their
//! pins to where it is as far from the page's corner on paper, with their sizes and the distances between them as they are in drawing units ([`on_paper`]), so a container still holds
//! its members. It carries the layers by name ([`carry_layers`]), gives a picture a relationship of its own on the new page ([`unbind_page_relationships`]) and moves the comments of a
//! move ([`bring_comments`]). It does not arrange the copies in the page's containers and lists. The glue between shapes that travel together stays; a connector left behind loses the
//! end that was glued to a shape that went.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Document, Shape};

use super::{Contents, Copied, CopyScope, PasteRoute, Pasted, Placement, Problem, adopt, copy_inner, paste_shapes, take_off};
use crate::draw::lift::Affine;
use crate::draw::protect::Deletable;
use crate::draw::{MAX_COORD, callouts, component_tags, container, data_graphic, protect, require_page, shapes, units_per_inch};

/// The factor that takes a place in the drawing units of a page with `from` of them to the paper inch to the same place on paper in those of a page with `to`: a number above 0, or
/// none.
fn ratio(from: f64, to: f64) -> Option<f64> {
    let k = to / from;
    (k.is_finite() && k > 0.0).then_some(k)
}

/// How far the coordinate `v` moves to keep its place on paper on a page with `k` times as many drawing units to the paper inch: to `v` times `k`, which must be within
/// [`MAX_COORD`] of the page's corner; none when it is not.
fn shift_on_paper(v: f64, k: f64) -> Option<f64> {
    let there = v * k;
    (there.is_finite() && there.abs() <= MAX_COORD).then_some(there - v)
}

/// The factor that takes a place on page `from`, in its drawing units, to the same place on paper in the drawing units of page `to`: 1 when the copies do not come by a transfer.
pub(super) fn scale_between(doc: &Document, route: PasteRoute, from: u32, to: u32) -> Result<f64, Problem> {
    if !route.transfers() {
        return Ok(1.0);
    }
    ratio(units_per_inch(doc, from), units_per_inch(doc, to))
        .ok_or_else(|| Problem::failed("the ratio between the two drawing scales is outside the supported range"))
}

/// The middle of the numbers `values`: halfway between the least and the largest, the number itself when there is one.
fn middle(values: impl Iterator<Item = f64>) -> f64 {
    let (least, largest) = values.fold((f64::INFINITY, f64::NEG_INFINITY), |(least, largest), v| (least.min(v), largest.max(v)));
    least + (largest - least) / 2.0
}

/// The one move that keeps the copies whose pins are at `pins` at their place on paper on a page with `k` times as many drawing units to the paper inch as the page they came from: the
/// middle of the pins goes to `k` times where it was, and every copy goes with it, as big as it was in drawing units and as far from the others. A move by nothing when `k` is 1.
pub(super) fn on_paper(pins: &[(f64, f64)], k: f64) -> Result<Affine, Problem> {
    if k == 1.0 || pins.is_empty() {
        return Ok(Affine::translation(0.0, 0.0));
    }
    let shift = shift_on_paper(middle(pins.iter().map(|pin| pin.0)), k).zip(shift_on_paper(middle(pins.iter().map(|pin| pin.1)), k));
    match shift {
        Some((dx, dy)) if pins.iter().all(|(x, y)| (x + dx).abs() <= MAX_COORD && (y + dy).abs() <= MAX_COORD) => Ok(Affine::translation(dx, dy)),
        _ => Err(Problem::failed(format!("a shape would be more than {MAX_COORD} drawing units from the corner of the other page"))),
    }
}

/// The copies of a transfer, on the layers of page `page` that have the names of the layers they were on; every other route leaves them as they are. A layer of the page that is locked takes
/// no new member, and the transfer is refused saying so.
pub(super) fn carry_layers(
    doc: &mut Document,
    route: PasteRoute,
    page: u32,
    c: &Contents,
    copies: Vec<Arc<Shape>>,
) -> Result<Vec<Arc<Shape>>, Problem> {
    if !route.transfers() {
        return Ok(copies);
    }
    let mut notes = Vec::new();
    let carried = adopt::carry_layers(doc, page, &c.from, c.page, copies, &mut notes)?;
    if notes.is_empty() { Ok(carried) } else { Err(Problem::failed(notes.join("; "))) }
}

/// A copy made by a transfer takes off what ties it to the page it was on: a picture's relationship (the destination gives it one of its own when the drawing is saved), and refuses what
/// cannot move: an embedded object, a picture that is not held, a relationship of the page that nothing here knows. Any other route leaves the copy as it is.
pub(super) fn unbind_page_relationships(copy: &mut Shape, transferring: bool) -> Result<(), Problem> {
    if !transferring {
        return Ok(());
    }
    if crate::stencil::refs::without_relationships(&copy.raw, &copy.passthrough).is_some() {
        return Err(Problem::failed("the selection contains an unrecognized relationship local to its page"));
    }
    let embedded = copy.ext.get().is_some();
    let Some(data) = copy.foreign.as_mut().filter(|data| data.rel_id.is_some()) else { return Ok(()) };
    let cannot_move = data.picture.is_none()
        || matches!(data.attr("ForeignType"), Some("Object" | "Ink"))
        || embedded
        || data.ext.get().is_some()
        || crate::stencil::refs::without_relationships(&data.attrs, &data.passthrough).is_some();
    if cannot_move {
        return Err(Problem::failed("the selection contains an embedded object or a picture relationship that cannot move to another page"));
    }
    Arc::make_mut(data).rel_id = None;
    Ok(())
}

/// The comments of the shapes of a move go to the copies on page `page`, each on the copy of its shape (`ids` says which `ID` each shape has now). A copy takes none.
pub(super) fn bring_comments(doc: &mut Document, page: u32, c: &Contents, ids: &HashMap<u32, u32>, moving: bool) {
    if moving {
        doc.comments.transfer_shapes(c.page, page, ids);
    }
}

/// What a move takes off page `page`, refused in words when a lock keeps any of it: a move takes all of what it names or nothing (a cut would leave the locked shapes and take the rest).
fn plan_move(doc: &Document, page: u32, ids: &[u32]) -> Result<Deletable, Problem> {
    let split = protect::deletable_for(doc, page, ids, "moved")?;
    if !split.passed.is_empty() {
        return Err(Problem::failed("a selected shape or one of its members is locked against removal"));
    }
    container::check_delete(doc, page, &split, &[], "moved")?;
    Ok(split)
}

/// Refuses a copy that names an `ID` twice on its page: the copy and the delete would not agree on what they hold.
fn check_ids(doc: &Document, page: u32, copied: &Copied) -> Result<(), Problem> {
    if copied.gone.len() != copied.clipboard.contents.shapes || shapes::named_by(doc, page, &copied.paths, &copied.gone)? != copied.gone {
        return Err(Problem::failed("the selection contains an ambiguous shape ID on its page"));
    }
    Ok(())
}

/// Refuses a move that would take off the page a shape that the copy did not take: nothing but what is copied is deleted.
fn check_taken(doc: &Document, page: u32, split: &Deletable, copied: &Copied) -> Result<(), Problem> {
    let unselected = split.taken().iter().any(|id| !copied.gone.contains(id))
        || !data_graphic::delete_extra(doc, page, &copied.gone)?.paths.is_empty()
        || !callouts::delete_extra(doc, page, &copied.paths, &copied.gone)?.paths.is_empty();
    if unselected {
        return Err(Problem::failed("moving these shapes would remove an unselected dependent shape; select it too"));
    }
    Ok(())
}

/// Moves the shapes `ids` of page `source` to page `target`, or copies them there when `copy` is set, at the same places on paper, with new `ID`s above `above` and every `ID` of
/// `target`. The clipboard is not touched. → the shapes made on `target`, as a paste says them.
pub(crate) fn transfer_shapes(doc: &mut Document, source: u32, target: u32, ids: &[u32], copy: bool, above: u32) -> Result<Pasted, Problem> {
    require_page(doc, target)?;
    let leaving = if copy { None } else { Some(plan_move(doc, source, ids)?) };
    let frames: &[u32] = match &leaving {
        Some(split) => &split.frames,
        None => &[],
    };
    let named: Vec<u32> = ids.iter().chain(frames).copied().collect();
    let copied = copy_inner(doc, source, &named, CopyScope::Transfer)?;
    check_ids(doc, source, &copied)?;
    if let Some(split) = &leaving {
        check_taken(doc, source, split, &copied)?;
    }
    let Copied { clipboard, paths, gone } = copied;
    let pasted = paste_shapes(doc, target, &clipboard, Placement::Offset(0.0, 0.0), above, PasteRoute::Transfer { move_comments: !copy })?;
    if leaving.is_some() {
        // The originals go as a cut takes them, once their copies are on the other page.
        take_off(doc, source, ids, paths, &gone, "moved")?;
    }
    // A component takes a tag number no other shape holds: a move has left its own number free by now, and a copy takes the next.
    component_tags::arrive(doc, target, &pasted.ids)?;
    Ok(pasted)
}

#[cfg(test)]
mod tests;

#[cfg(kani)]
mod kani_proofs;
