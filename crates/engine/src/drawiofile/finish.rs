//! The finish of an import (the design's 5.2 and 5.3): what the engine does to a drawing the reader made before it becomes the session's, so that it is a drawing the
//! engine edits like one made in DiaCraft and every cell holds what the evaluator gives.
//!
//! * **Every page is worked out once**, every formula cell of it, as `calc::commit_in` does (the reader writes the formulas and the values it can compute; `TEXTWIDTH(TheText)` is one it
//!   cannot, and is worked out here). The pages share one budget of the evaluator's steps, an edit's ([`Budget::DEFAULT_STEPS`]), which a drawing past it leaves with the values the reader
//!   gave on the pages it did not reach, counted ([`Finished::values_left`]) and said on the card (`drawio_values_not_worked_out`).
//! * **The right-angle connectors the reader lists** (`Report::to_route`: no waypoints, both ends placed) **are routed**, page by page, as `connector.reset` routes a connector: the ends
//!   placed where the engine's rule puts them, the route makes (the router `plan_route` is the one the engine has, and a better one reaches the import the day it is behind
//!   it), and **the cells that read the new routes worked out again** (a label tied to a route by `POINTALONGPATH`, a text that shows a length): they are worked out in the routing's own
//!   finish (`draw::settle`), where every edit that routes needs it, and not here. A connector's own label is put at its anchor along the new route, as the file puts it, and not on the middle
//!   leg. At most [`MAX_ROUTED_PER_EDIT`] connectors are routed for the whole open, **in the order of the file**: the rest keep the route the reader gave them, and the card says how many.
//! * **The turned labels the reader lists** (`Report::label_turns`) are tested against the lines the routes above leave, once, and those within 3 degrees are laid along them
//!   by formula (`draw::lay_along`), within the same budget of steps.
//! * **A connector on a connector** (`Report::on_connectors`) is taken after the one it is on, a link of a chain at a time: its end follows the route that one was
//!   given by its formulas, so it is routed then, when the reader listed it, and else the legs it has are followed to the end. Past [`MOST_LINKS`] links the rest are taken
//!   together. A page with such connectors is taken **twice**: the end of one is where the reader put it until its target is routed, and a line jump made over it there would stay in the
//!   target's path, which the middle of that path counts.
//!
//! **What it costs**: the evaluator's steps (bounded by the budget above, each page's commit charged as it is made) and the routing's (the same budget, as an edit's routing takes it), and
//! one pass over `to_route` and `on_connectors` that groups them by page, whose lengths the reader's memory budget bounds, then at most [`MOST_LINKS`] and one routings a page, twice over for a page with connectors on connectors. A page whose routing the engine refuses is left as the reader made it, its connectors
//! counted as not routed.

use std::collections::{BTreeMap, HashMap, HashSet};

use diacraft_calc::{Budget, Scope, commit_in};
use diacraft_doc::Document;
use diacraft_mxfile::{Report, ToRoute};

use crate::calc_index::{InUse, KeptIndex};
use crate::draw::{self, LabelAnchor, MAX_ROUTED_PER_EDIT};

/// The most links of a chain of connectors on connectors that are taken one at a time: a connector further from one that ends on none is taken with those at this link.
const MOST_LINKS: u32 = 16;

/// What the finish did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Finished {
    /// The connectors that were routed.
    pub routed: u64,
    /// The connectors the reader listed that were not: past the most one open routes, on a page the engine would not route, or for which the router made no route. They keep the reader's.
    pub left_unrouted: u64,
    /// The pages whose values were not all worked out, because the budget of the evaluator's steps was spent: they hold the values the reader gave.
    pub values_left: u32,
    /// The steps of the evaluator the finish took, the recalculation of every page and the routing's.
    pub steps: u64,
}

/// [`finish_within`] with an edit's budget of steps.
pub fn finish(doc: &mut Document, report: &Report) -> Finished {
    finish_within(doc, report, Budget::DEFAULT_STEPS)
}

/// Finishes the drawing `doc` the reader made, which `report` describes, within `steps` of the evaluator (see the module documentation). Never refuses: a page it cannot finish is left as
/// the reader made it, and the answer says so.
pub fn finish_within(doc: &mut Document, report: &Report, steps: u64) -> Finished {
    let mut left = steps;
    // A connector on a connector is followed from where the reader put it, so that drawing is kept while the finish changes this one.
    let read = (!report.on_connectors.is_empty()).then(|| doc.clone());
    let _read = read.as_ref().and_then(super::room::snapshot);
    let pages: Vec<u32> = doc.pages.iter().map(|page| page.id).collect();
    let mut values_left: u32 = 0;
    let mut spent = false;
    for id in &pages {
        if spent {
            values_left = values_left.saturating_add(1);
            continue;
        }
        let budget = Budget { steps: left, bytes: Budget::DEFAULT_BYTES };
        let done = commit_in(doc, &budget, crate::measure::eval_options(), Scope::Page(*id));
        left = left.saturating_sub(done.stats.steps);
        if super::room::observe(doc).is_err() {
            spent = true;
            break;
        }
        if done.budget_exhausted || done.memory_exhausted {
            spent = true;
            values_left = values_left.saturating_add(1);
        }
    }
    let routed = if spent { 0 } else { route(doc, read.as_ref(), report, &pages, &mut left) };
    if !spent {
        lay_labels(doc, report, &pages, &mut left);
    }
    let listed = u64::try_from(report.to_route.len()).unwrap_or(u64::MAX);
    Finished { routed, left_unrouted: listed.saturating_sub(routed), values_left, steps: steps.saturating_sub(left) }
}

/// The connectors of one page the finish takes, each with its link: how far it is from a connector that ends on none (0 for such a one).
#[derive(Default)]
struct PageWork<'r> {
    /// To be routed, as the reader listed them.
    routes: Vec<(u32, &'r ToRoute)>,
    /// On a connector and not listed: their legs are followed to their ends.
    follows: Vec<(u32, u32)>,
}

/// What the finish takes of each page, by the page's position.
fn work(report: &Report) -> BTreeMap<u32, PageWork<'_>> {
    // The reader lists a connector after those it is on, so one pass finds each one's link.
    let mut links: HashMap<(u32, u32), u32> = HashMap::new();
    for on in &report.on_connectors {
        let furthest = on.targets.iter().flatten().map(|target| links.get(&(on.page, *target)).copied().unwrap_or(0)).max().unwrap_or(0);
        links.insert((on.page, on.id), furthest.saturating_add(1).min(MOST_LINKS));
    }
    let mut pages: BTreeMap<u32, PageWork<'_>> = BTreeMap::new();
    let listed: HashSet<(u32, u32)> = report.to_route.iter().map(|next| (next.page, next.id)).collect();
    for next in &report.to_route {
        pages.entry(next.page).or_default().routes.push((links.get(&(next.page, next.id)).copied().unwrap_or(0), next));
    }
    for on in report.on_connectors.iter().filter(|on| !listed.contains(&(on.page, on.id))) {
        pages.entry(on.page).or_default().follows.push((links.get(&(on.page, on.id)).copied().unwrap_or(0), on.id));
    }
    pages
}

/// Lays the turned labels of `report.label_turns` along their lines, a page at a time, taking the steps off `steps`. A page that cannot be laid keeps the turns
/// the reader gave its labels.
fn lay_labels(doc: &mut Document, report: &Report, pages: &[u32], steps: &mut u64) {
    let mut turns: BTreeMap<u32, Vec<draw::TurnedLabel>> = BTreeMap::new();
    for turn in &report.label_turns {
        let anchor = LabelAnchor { t: turn.anchor.t, d: turn.anchor.d, offset: turn.anchor.offset };
        let turned = draw::TurnedLabel { connector: turn.connector, label: turn.label, rotation: turn.rotation, anchor, tied: turn.tied };
        turns.entry(turn.page).or_default().push(turned);
    }
    // As the routing, so that the commits of many pages do not each walk the whole drawing for the cells that read across pages.
    let kept = KeptIndex::default();
    let _index = InUse::enter(&kept);
    for (position, turns) in turns {
        let Some(page) = usize::try_from(position).ok().and_then(|at| pages.get(at)) else { continue };
        draw::lay_along(doc, *page, &turns, steps).ok();
        if super::room::observe(doc).is_err() {
            return;
        }
    }
}

/// Routes the connectors of `report.to_route`, a page at a time and a link of a chain at a time, and follows the connectors on connectors that are not listed from where `read`, the drawing
/// the reader made, has them; at most [`MAX_ROUTED_PER_EDIT`] connectors in all, taking the steps of the routing off `steps`. → how many were routed.
pub(super) fn route(doc: &mut Document, read: Option<&Document>, report: &Report, pages: &[u32], steps: &mut u64) -> u64 {
    // Share the cross-page reader index across routing commits. Rebuilding it for each page would repeatedly scan the whole drawing.
    let kept = KeptIndex::default();
    let _index = InUse::enter(&kept);
    let mut tries = MAX_ROUTED_PER_EDIT;
    let mut routed: u64 = 0;
    for (position, work) in work(report) {
        let Some(page) = usize::try_from(position).ok().and_then(|at| pages.get(at)) else { continue };
        let anchors: HashMap<u32, LabelAnchor> = work
            .routes
            .iter()
            .filter_map(|(_, next)| next.label.as_ref().map(|a| (next.id, LabelAnchor { t: a.t, d: a.d, offset: a.offset })))
            .collect();
        let twice = !work.follows.is_empty() || work.routes.iter().any(|(link, _)| *link > 0);
        for again in [false, true] {
            if again && !twice {
                break;
            }
            for link in 0..=MOST_LINKS {
                // The connectors of a link, in the order of the file.
                let forced: Vec<u32> = work.routes.iter().filter(|(at, _)| *at == link).map(|(_, next)| next.id).take(tries).collect();
                tries = tries.saturating_sub(forced.len());
                // A page the engine will not route is as it was (`route_imported`): its connectors are counted as not routed.
                if !forced.is_empty()
                    && let Ok(done) = draw::route_imported(doc, *page, &forced, &anchors, steps)
                    && !again
                {
                    routed = routed.saturating_add(u64::try_from(done.routed).unwrap_or(u64::MAX));
                }
                let follow: Vec<u32> = work.follows.iter().filter(|(at, _)| *at == link).map(|(_, id)| *id).take(tries).collect();
                tries = tries.saturating_sub(follow.len());
                if !follow.is_empty()
                    && let Some(read) = read
                {
                    // A connector the engine will not follow keeps the legs the reader gave it.
                    draw::follow_imported(doc, read, *page, &follow, &anchors, steps).ok();
                }
                if super::room::observe(doc).is_err() {
                    return routed;
                }
            }
        }
    }
    routed
}
