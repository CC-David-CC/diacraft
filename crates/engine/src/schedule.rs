//! **What the Schedule stencils build**: calendars ([`calendar`]), Gantt charts ([`gantt`]) and timelines ([`timeline`]). Each builder is an engine command with params and no
//! dialog, whose result is cell writes and shapes in **one undo step** (`cmd/schedule.rs`); a window's drop dialog only gathers the params and calls the command.
//!
//! * Our rule: a drop of a calendar, a Gantt Chart frame or a timeline builds it with its defaults in the drop's own undo step, and a program's drop opens no dialog; a
//!   milestone, an interval, a marker, an appointment or a multi-day event takes its dates from where it lands; a form that follows another refuses a page with nothing to follow, and the drop
//!   changes nothing.
//! * Our rule, AGENTS.md: every date goes through `jiff`, and the default dates are the session's clock's day in UTC: nothing reads the machine's time zone or language.

pub(crate) mod calendar;
pub(crate) mod dates;
pub(crate) mod gantt;
pub(crate) mod parts;
pub(crate) mod timeline;

use diacraft_doc::Document;
use jiff::civil::Date;
use serde_json::{Value, json};

use crate::draw::Problem;

/// What the window's drop dialog of the shape `id` of `page` starts from (ours): the command that builds it (`calendar.configure`, `gantt.chart` or
/// `timeline.configure`), the shape's kind, and the params that command takes, holding what the shape holds now (for a part of a Gantt chart, its chart's frame). `None` for a shape no
/// schedule command works on. `now` is the session's clock (seconds since 1970), for the defaults of a shape that holds no dates yet.
pub fn settings(doc: &Document, page: u32, id: u32, now: Option<i64>) -> Option<Value> {
    let today = dates::today(now).unwrap_or(Date::constant(2000, 1, 1));
    let master = parts::master_id(doc, page, id)?;
    if let Some(kind) = calendar::Kind::of(master) {
        return Some(
            json!({"command": "calendar.configure", "kind": master.trim_start_matches("calendar."), "params": calendar::settings(doc, page, id, kind, today)}),
        );
    }
    if master.starts_with("gantt.") {
        let frame = gantt::frame_of(doc, page, id).ok()?;
        return Some(json!({"command": "gantt.chart", "kind": "gantt_chart", "params": gantt::settings(doc, page, frame, today)}));
    }
    let role = timeline::Role::of(master)?;
    Some(json!({"command": "timeline.configure", "kind": timeline::role_word(role), "params": timeline::settings(doc, page, id, role, today)?}))
}

/// Whether the built-in master `id` follows another shape and so refuses a drop on a page with nothing to follow: the expanded timeline and the synchronised milestone and
/// interval. A test that drops every master on a bare page passes them over, as it passes over a Separator.
pub fn follows_another(id: &str) -> bool {
    matches!(timeline::Role::of(id), Some(timeline::Role::Expanded | timeline::Role::SyncMilestone | timeline::Role::SyncInterval))
}

/// Whether a drop of the built-in master `id` builds more than the master draws: a calendar's cells, a Gantt chart's parts. A test that holds a master's tile to what a drop
/// draws on the page passes them over, as it passes over the Swimlane's structure.
pub fn builds_on_drop(id: &str) -> bool {
    matches!(calendar::Kind::of(id), Some(kind) if !matches!(kind, calendar::Kind::Appointment | calendar::Kind::Event))
        || id == "gantt.gantt-chart-frame"
        // A wireframe bar or list fills itself with its items, a task list with its tasks, and UML Class, Interface and Enumeration
        // and Crow's Foot's entities make their items.
        || crate::stencil::hooks::fills_on_drop(id)
}

/// What a drop built, in words for the drop's answer.
pub(crate) fn on_drop(
    doc: &mut Document,
    page: u32,
    id: u32,
    master: &str,
    at: (f64, f64),
    today: Date,
    above: u32,
) -> Result<Option<String>, Problem> {
    if let Some(kind) = calendar::Kind::of(master) {
        let ask = match kind {
            calendar::Kind::Appointment | calendar::Kind::Event => drop_dates(doc, page, id, kind, at)?,
            // A new calendar is of today's period, whatever its master's Shape Data held when it was made.
            _ => calendar::Request::of_today(kind, today),
        };
        let built = calendar::configure(doc, page, id, kind, &ask, today)?;
        return Ok(Some(format!("built a {} calendar from {} to {}", built.kind.replace('_', " "), built.first, built.last)));
    }
    if master == "gantt.gantt-chart-frame" {
        let made = gantt::chart(doc, page, id, &gantt::Change::default(), today, above)?;
        return Ok(Some(format!("built a Gantt chart of {} tasks", made.tasks)));
    }
    if let Some(role) = timeline::Role::of(master) {
        let done = timeline::on_drop(doc, page, id, role, at, today, above)?;
        return Ok(Some(match done.timeline {
            Some(t) if t != id => format!("dated {} on timeline {t}", done.start),
            _ => format!("dated {} to {}", done.start, done.finish),
        }));
    }
    Ok(None)
}

/// The dates an appointment or an event takes from the calendar day it was dropped on, and a multi-day event the day's width.
fn drop_dates(doc: &mut Document, page: u32, id: u32, kind: calendar::Kind, at: (f64, f64)) -> Result<calendar::Request, Problem> {
    let Some((day, width)) = calendar::dropped_on(doc, page, id, at) else { return Ok(calendar::Request::default()) };
    if kind == calendar::Kind::Event {
        let mut w = parts::Writes::default();
        w.direct(id, "Width", parts::length(width));
        w.commit(doc, page)?;
        return Ok(calendar::Request { start: Some(day), end: Some(day), ..calendar::Request::default() });
    }
    Ok(calendar::Request { date: Some(day), ..calendar::Request::default() })
}
