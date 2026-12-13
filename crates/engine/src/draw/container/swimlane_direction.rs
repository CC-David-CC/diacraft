//! Arrange > Direction of a cross-functional flowchart (`swimlane.direction`; census F43 and census answer): a flowchart runs from left to
//! right, or from right to left. `docs/editing-commands.md` ("Swimlanes") has the rules.
//!
//! * Right to Left is the flowchart seen in a mirror that stands on the middle of its lists: the labels of the lanes go to the other end (left and right change
//!   places), the phases swap their order and keep their widths, and what the lanes hold goes to the mirrored place and keeps its size (a connector glued at both ends follows its shapes).
//!   For standing lanes the first lane is at the right, and the band of phases at their right side. **The frame keeps its box, and so do the lanes, unless its title is down a side**: the
//!   title of the Side Title styles and a pool's name strip go to the other side, the same width, and the frame's box moves by the title's width (its size and height stay), so that the lanes
//!   stay where they are (census answers; the command grows the page for the frame when its Auto Size is on, as Orientation does). The frame's title across the top stays there, with the edge band the ordinary styles have beside it (read the
//!   frame unmoved: the band is a strip a third as thick as the title along the frame's left side, and the mirror leaves it there). Left to Right is the mirror again.
//! * **The cells.** The list that runs across the page (the phases of lanes that lie across the page, the lanes that stand) says 1 in `User.msvSDListDirection` (0 from left to right);
//!   a structure with no such list (lanes across the page with no phases) says so in its frame's `User.DiaCraftSwimlaneRightToLeft`. The layout
//!   reads them (`lists::right_to_left`), so a later edit keeps the way the flowchart runs. **The frame's title says which side it is on in the row it has already**, the container's
//!   `User.DiaCraftContainerHeading`, and the layout (`lists::strips`) reads it, so a later edit and a saved and reopened drawing keep it: no cell is added for it.
//! * **The page's routing** flows the way the flowchart runs (Page Setup's Direction reads Right to Left), where its routing style takes a direction (a style that takes none, Right
//!   Angle, Straight and the others, stays) **and its lanes lie across the page**: standing lanes leave the routing as it is (read Top to Bottom kept). A pool follows the same rule
//!   (ours: a pool across the page turns the routing, a pool of standing lanes does not).
//! * A structure another program drew, whose labels are drawn by its own cells, is refused. One undo step, the command's; the direction a flowchart already has makes none.

use std::collections::HashSet;

use diacraft_doc::{CellAddr, Document};

use super::lists::{Dir, MAX_LIST_MEMBERS, Screen, across_list, direction, mirrored_side, own_role, right_to_left, side_title};
use super::page::{Page, Unique};
use super::settings::{Settings, number_cell, put as put_row};
use super::swimlane::structure_for;
use crate::draw::routing::{RoutingChange, page_routing, set_page_routing_routed};
use crate::draw::{Flow, Problem, RouteStyle, require_shape, settle, shape_mut};
use crate::stencil::container::{HEADING_ROW, Side, StyleSpec, find_style, look};
use crate::stencil::swimlane::{LIST_DIRECTION_ROW, RIGHT_TO_LEFT_ROW};

/// Arrange > Direction: the structure that `target` is a part of (the page's first when none) runs from right to left when `to_the_left`, else from left to right, and, **when its lanes lie across
/// the page**, the page's routing flows the same way. Standing lanes leave the routing as it is. → whether it changed: the direction it has already changes nothing.
pub fn set_direction(doc: &mut Document, page: u32, target: Option<u32>, to_the_left: bool) -> Result<bool, Problem> {
    let across = lies_across_the_page(doc, page, target)?;
    let changed = mirror(doc, page, target, to_the_left)?;
    if changed && across {
        turn_page_routing(doc, page, to_the_left)?;
    }
    Ok(changed)
}

/// Whether the lanes of the structure `target` is a part of lie across the page, one under the next (horizontal lanes), and not side by side.
fn lies_across_the_page(doc: &Document, page: u32, target: Option<u32>) -> Result<bool, Problem> {
    let p = Page::read(doc, page)?;
    let s = structure_for(&p, target)?;
    Ok(direction(&p, s.lanes)? == Some(Dir::Down))
}

/// The label of a lane or of a phase to move to the other side.
struct Heading {
    id: u32,
    /// Where the part is in the page's list.
    at: usize,
    style: &'static StyleSpec,
    side: Side,
    /// The part's width and height, and the thickness of its strip.
    size: (f64, f64),
    band: f64,
}

/// What the mirror writes.
struct Mirrored {
    /// The parts and what they hold, each moved across by its distance.
    moves: Vec<(u32, (f64, f64))>,
    headings: Vec<Heading>,
    /// Where the list that runs across the page is, which says the direction.
    list: Option<usize>,
    /// Where the frame is, when the frame is to say the direction.
    frame: Option<usize>,
}

/// The mirror of [`set_direction`] with the page's routing left as it is: what a turn of the orientation uses too.
pub(super) fn mirror(doc: &mut Document, page: u32, target: Option<u32>, to_the_left: bool) -> Result<bool, Problem> {
    let Some(plan) = plan(doc, page, target, to_the_left)? else { return Ok(false) };
    let before = doc.clone();
    let mut touched: Vec<u32> = plan.moves.iter().map(|(id, _)| *id).chain(plan.headings.iter().map(|h| h.id)).collect();
    touched.sort_unstable();
    touched.dedup();
    // A shape on a locked layer is not moved or edited: the refusal names it and the layer, and nothing is written.
    if let Some((id, layer)) = crate::draw::layers::first_locked(doc, page, &touched)? {
        return Err(Problem::bad(crate::draw::layers::follower_words(id, &layer, "mirrored")));
    }
    if !plan.moves.is_empty() {
        let mut paths = Vec::with_capacity(plan.moves.len());
        for (id, d) in &plan.moves {
            paths.push((*id, require_shape(doc, page, *id)?, *d));
        }
        crate::draw::shapes::write_moves(doc, page, &paths)?;
    }
    for heading in &plan.headings {
        move_heading(doc, page, heading)?;
    }
    let flag = if to_the_left { 1.0 } else { 0.0 };
    if let Some(at) = plan.list {
        put_row(doc, page, at, LIST_DIRECTION_ROW, number_cell(flag))?;
    }
    if let Some(at) = plan.frame {
        put_row(doc, page, at, RIGHT_TO_LEFT_ROW, number_cell(flag))?;
    }
    settle(doc, &before, page, &touched, &[])?;
    Ok(true)
}

/// Reads the structure and says what the mirror writes; `None` when it runs that way already.
fn plan(doc: &Document, page: u32, target: Option<u32>, to_the_left: bool) -> Result<Option<Mirrored>, Problem> {
    let p = Page::read(doc, page)?;
    let s = structure_for(&p, target)?;
    let dir = direction(&p, s.lanes)?.ok_or_else(|| Problem::bad(format!("shape {} is not a list of lanes DiaCraft lays out", s.lanes)))?;
    if right_to_left(&p, &s, dir)? == to_the_left {
        return Ok(None);
    }
    let lanes = p.list_members_of(s.lanes)?;
    let phases = match s.phases {
        Some(list) => p.list_members_of(list)?,
        None => Vec::new(),
    };
    if lanes.len() > MAX_LIST_MEMBERS || phases.len() > MAX_LIST_MEMBERS {
        return Err(Problem::failed(format!("a list of more than {MAX_LIST_MEMBERS} members is not mirrored")));
    }
    let mut parts = Unique::new();
    for id in std::iter::once(s.lanes).chain(s.phases).chain(lanes.iter().copied()).chain(phases.iter().copied()) {
        parts.push(id);
    }
    let parts = parts.into_vec();
    // A part another program drew has its label, and the look of its sides, in its own cells: a mirror would leave them where they are.
    for part in s.frame.iter().chain(&parts) {
        if own_role(&p, *part)?.is_none() {
            return Err(Problem::bad(format!(
                "shape {part} of this cross-functional flowchart was drawn by another program, and its label and sides are drawn by its own cells, which a mirror would leave where they are: \
                 Direction mirrors the swimlanes DiaCraft made"
            )));
        }
    }
    let mut boxes: Vec<(u32, Screen)> = Vec::with_capacity(parts.len());
    for part in &parts {
        let b =
            p.bounds(*part)?.map(Screen::of).ok_or_else(|| Problem::failed(format!("shape {part} has no box, so the structure is not mirrored")))?;
        if p.sheet(*part).is_some_and(|sheet| p.reader.pose(&sheet).is_turned_or_flipped()) {
            return Err(Problem::failed(format!("shape {part} is turned or flipped, so the structure is not mirrored")));
        }
        boxes.push((*part, b));
    }
    let whole = boxes.iter().map(|(_, b)| *b).reduce(Screen::union).ok_or_else(|| Problem::failed("a structure with no shape"))?;
    // Twice the middle of the lists, where the mirror stands: a box from `l` to `r` goes to the box from `axis - r` to `axis - l`, a move across of `axis - l - r`.
    let axis = whole.l + whole.r;
    let across = |b: Screen| axis - b.l - b.r;
    let mut moves: Vec<(u32, (f64, f64))> = boxes.iter().map(|(id, b)| (*id, (across(*b), 0.0))).collect();
    // What the lanes and the phases hold, nested ones too: each shape's middle goes to the mirrored place, and it keeps its size and its turn.
    let holders: Vec<u32> = lanes.iter().chain(&phases).copied().collect();
    let part_set: HashSet<u32> = parts.iter().chain(s.frame.iter()).copied().collect();
    for held in p.contents(&holders)?.into_iter().filter(|h| !part_set.contains(h)) {
        let Some(b) = p.bounds(held)?.map(Screen::of) else { continue };
        moves.push((held, (across(b), 0.0)));
    }
    let mut headings = Vec::new();
    for (id, b) in boxes.iter().filter(|(id, _)| lanes.contains(id) || phases.contains(id)) {
        let settings = Settings::read(&p, *id)?;
        let side = mirrored_side(settings.heading);
        if side == settings.heading {
            continue;
        }
        let (Some(style), Some(at)) = (settings.style.as_deref().and_then(find_style), p.at(*id)) else { continue };
        headings.push(Heading { id: *id, at, style, side, size: (b.width(), b.height()), band: settings.band });
    }
    // The frame's title, where it is down a side (a pool's name strip, a Side Title style's bar), goes to the other side, and the frame's box moves by its thickness (its size stays), so that the
    // lanes stay where they are. A title across the top stays, with the frame's edge band.
    if let Some(frame) = s.frame
        && let Some((side, depth)) = side_title(&p, frame)?
    {
        let b =
            p.bounds(frame)?.map(Screen::of).ok_or_else(|| Problem::failed(format!("shape {frame} has no box, so the structure is not mirrored")))?;
        if p.sheet(frame).is_some_and(|sheet| p.reader.pose(&sheet).is_turned_or_flipped()) {
            return Err(Problem::failed(format!("shape {frame} is turned or flipped, so the structure is not mirrored")));
        }
        let settings = Settings::read(&p, frame)?;
        if let (Some(style), Some(at)) = (settings.style.as_deref().and_then(find_style), p.at(frame)) {
            let to = mirrored_side(side);
            headings.push(Heading { id: frame, at, style, side: to, size: (b.width(), b.height()), band: settings.band });
            moves.push((frame, (if to == Side::Right { depth } else { -depth }, 0.0)));
        }
    }
    let list = across_list(&s, dir).and_then(|list| p.at(list));
    // The frame says the direction where no list does, and keeps in step where it has said it before.
    let frame = match s.frame {
        Some(frame) if list.is_none() || p.sheet(frame).is_some_and(|sheet| p.reader.is_set(&sheet, &row_of(RIGHT_TO_LEFT_ROW))) => p.at(frame),
        _ => None,
    };
    if list.is_none() && frame.is_none() {
        return Err(Problem::failed(format!("the list of lanes {} is in no frame, so nothing can hold its direction", s.lanes)));
    }
    Ok(Some(Mirrored { moves, headings, list, frame }))
}

fn row_of(name: &str) -> CellAddr {
    CellAddr::in_row("User", None, diacraft_doc::RowKey::name(name), "Value")
}

/// Puts the label of a lane or a phase on the other side: its outline and the text block of its label, and nothing else of its look ([`super::set_heading`] would put the line and the fill of
/// the container style back over the flowchart style's).
fn move_heading(doc: &mut Document, page: u32, h: &Heading) -> Result<(), Problem> {
    let new = look(h.style, h.side, h.size, h.band);
    let index = u32::try_from(h.at).map_err(|_| Problem::failed("a shape's place is out of range"))?;
    {
        let shape = shape_mut(doc, page, &[index]).ok_or_else(|| Problem::failed("a shape went away"))?;
        let mut counted = shape.counted_sheet();
        for (name, cell) in new.cells.into_iter().filter(|(name, _)| name.starts_with("Txt")) {
            counted.set_cell(&CellAddr::direct(name), cell).map_err(|e| Problem::failed(e.to_string()))?;
        }
        super::put_geometry(&mut counted, new.geometry);
    }
    put_row(doc, page, h.at, HEADING_ROW, number_cell(f64::from(h.side.number())))
}

/// The page's routing flows the way the flowchart runs, where its style takes a direction, and its connectors that follow the page are routed again.
fn turn_page_routing(doc: &mut Document, page: u32, to_the_left: bool) -> Result<(), Problem> {
    let flow = if to_the_left { Flow::RightToLeft } else { Flow::LeftToRight };
    let style = match page_routing(doc, page).style {
        RouteStyle::OrgChart(_) => RouteStyle::OrgChart(flow),
        RouteStyle::Flowchart(_) => RouteStyle::Flowchart(flow),
        RouteStyle::Tree(_) => RouteStyle::Tree(flow),
        RouteStyle::Simple(_) => RouteStyle::Simple(flow),
        RouteStyle::RightAngle
        | RouteStyle::Straight
        | RouteStyle::Network
        | RouteStyle::CentreToCentre
        | RouteStyle::SimpleLevelFirst
        | RouteStyle::SimpleUprightFirst => return Ok(()),
    };
    set_page_routing_routed(doc, page, &RoutingChange { style: Some(style), ..RoutingChange::default() })?;
    Ok(())
}
