//! The timeline commands (`timeline.configure`, S-R7): a timeline's dates and its interim marks by its time scale, a milestone's and an interval's dates and their place
//! on a timeline, and the forms that follow another shape.
//!
//! * Our rule: configure timeline writes the timeline's dates (`Prop.Start`, `Prop.Finish`, and their serials in `User.BeginDate` and `User.EndDate`), its time scale, the day weeks
//!   start on and the month the fiscal year starts on, and places an Interim mark (the hidden master) at its start, at its finish and at the start of each unit of its time scale between them,
//!   each showing its date and following the timeline by formula when it moves. The marks it placed before are replaced, and the milestones and intervals on it are placed again by their dates.
//! * Our rule, S-R7: a milestone or an interval dropped on a timeline (its middle within [`NEAR`] of the timeline's line) takes its date from where it lands, rounded to the day,
//!   and stays on the timeline at that date by formula (`User.Timeline`, the timeline's `ID`); one dropped anywhere else takes today's date. The today marker and the elapsed time take today.
//! * Our rule, S-R7: the synchronised milestone and interval follow the nearest milestone or interval of their kind (`User.Follows`), and the expanded timeline the nearest timeline:
//!   their drop on a page with nothing to follow is **refused in words and changes nothing**.
//! * Our rule: a timeline holds at most [`MAX_MARKS`] interim marks; a time scale that would make more is refused in words and nothing is written.

use diacraft_doc::Document;
use jiff::civil::Date;

use super::dates;
use super::parts::{self, Writes, prop, user};
use crate::draw::actions::Handler;
use crate::draw::{self, Problem};

/// The most interim marks one timeline holds.
pub const MAX_MARKS: usize = 100;

/// How far from a timeline's line a dropped milestone's middle may be and still land on it: 12 mm.
pub const NEAR: f64 = 12.0 / 25.4;

/// The time scales of a timeline, with the codes `User.TimeScale` holds (ours; the masters' M12 read 5 for months).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scale {
    Days,
    Weeks,
    Months,
    Quarters,
    Years,
}

impl Scale {
    pub const ALL: [Scale; 5] = [Scale::Days, Scale::Weeks, Scale::Months, Scale::Quarters, Scale::Years];

    pub fn code(self) -> u8 {
        match self {
            Scale::Days => 3,
            Scale::Weeks => 4,
            Scale::Months => 5,
            Scale::Quarters => 6,
            Scale::Years => 7,
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Scale::Days => "days",
            Scale::Weeks => "weeks",
            Scale::Months => "months",
            Scale::Quarters => "quarters",
            Scale::Years => "years",
        }
    }

    pub fn of_word(word: &str) -> Option<Scale> {
        Scale::ALL.into_iter().find(|s| s.word().eq_ignore_ascii_case(word.trim()))
    }

    fn of_code(n: f64) -> Option<Scale> {
        Scale::ALL.into_iter().find(|s| (f64::from(s.code()) - n).abs() < 0.5)
    }

    /// The first day of the first unit after `date`, for weeks that begin on `first` and a fiscal year that begins in the month `fiscal`.
    fn next(self, date: Date, first: u8, fiscal: u32) -> Option<Date> {
        match self {
            Scale::Days => dates::add_days(date, 1),
            Scale::Weeks => dates::week_start(date, first).and_then(|d| dates::add_days(d, 7)),
            Scale::Months => dates::next_month(date),
            Scale::Quarters | Scale::Years => {
                let step = if self == Scale::Quarters { 3 } else { 12 };
                let mut at = dates::first_of(i32::from(date.year()) - 1, fiscal.clamp(1, 12))?;
                while at <= date {
                    at = dates::add_months(at, step)?;
                }
                Some(at)
            }
        }
    }
}

/// What a call asks of a timeline, a milestone or an interval: each `None` keeps what the shape holds.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Request {
    pub start: Option<Date>,
    pub finish: Option<Date>,
    pub scale: Option<Scale>,
    /// The first day of the week, 0 Monday to 6 Sunday.
    pub first: Option<u8>,
    /// The month the fiscal year starts on, 1 to 12.
    pub fiscal: Option<u32>,
    pub description: Option<String>,
}

/// What a command did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Done {
    pub kind: &'static str,
    pub start: String,
    pub finish: String,
    /// The timeline the shape is on, if any.
    pub timeline: Option<u32>,
    pub marks: usize,
}

/// What a master is to a timeline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Role {
    Timeline,
    Expanded,
    Milestone,
    SyncMilestone,
    Interval,
    SyncInterval,
    Today,
    Elapsed,
}

impl Role {
    pub(crate) fn of(id: &str) -> Option<Role> {
        let kind = id.strip_prefix("timeline.")?;
        Some(match kind {
            "expanded-timeline" => Role::Expanded,
            "synchronized-milestone" => Role::SyncMilestone,
            "synchronized-interval" => Role::SyncInterval,
            "today-marker" => Role::Today,
            "elapsed-time" => Role::Elapsed,
            _ if kind.ends_with("-timeline") => Role::Timeline,
            _ if kind.ends_with("-milestone") => Role::Milestone,
            _ if kind.contains("-interval") => Role::Interval,
            _ => return None,
        })
    }

    fn is_timeline(self) -> bool {
        matches!(self, Role::Timeline | Role::Expanded)
    }

    fn is_milestone(self) -> bool {
        matches!(self, Role::Milestone | Role::SyncMilestone)
    }

    fn is_interval(self) -> bool {
        matches!(self, Role::Interval | Role::SyncInterval)
    }
}

/// The role of shape `id`, by its master.
fn role_of(doc: &Document, page: u32, id: u32) -> Option<Role> {
    parts::master_id(doc, page, id).and_then(Role::of)
}

/// A timeline's line and dates.
#[derive(Clone, Copy, Debug)]
struct Line {
    id: u32,
    begin: (f64, f64),
    end: (f64, f64),
    start: f64,
    finish: f64,
}

impl Line {
    /// Where `p` falls along the line, from 0 at its begin to 1 at its end, and how far from it.
    fn project(&self, p: (f64, f64)) -> (f64, f64) {
        let (dx, dy) = (self.end.0 - self.begin.0, self.end.1 - self.begin.1);
        let long = dx * dx + dy * dy;
        if long <= 0.0 {
            return (0.0, (p.0 - self.begin.0).hypot(p.1 - self.begin.1));
        }
        let f = ((p.0 - self.begin.0) * dx + (p.1 - self.begin.1) * dy) / long;
        let (fx, fy) = (self.begin.0 + f * dx, self.begin.1 + f * dy);
        (f, (p.0 - fx).hypot(p.1 - fy))
    }

    /// The point at the share `f` of the line.
    fn at(&self, f: f64) -> (f64, f64) {
        (self.begin.0 + f * (self.end.0 - self.begin.0), self.begin.1 + f * (self.end.1 - self.begin.1))
    }

    /// The line's length.
    fn length(&self) -> f64 {
        (self.end.0 - self.begin.0).hypot(self.end.1 - self.begin.1)
    }

    /// The share of the line a date (a serial) stands at.
    fn share_of(&self, serial: f64) -> f64 {
        let span = self.finish - self.start;
        if span <= 0.0 { 0.0 } else { (serial - self.start) / span }
    }

    /// The day (a serial) at the share `f`, rounded to the day.
    fn serial_at(&self, f: f64) -> f64 {
        (self.start + f * (self.finish - self.start)).round()
    }
}

/// The line and dates of the timeline `id`, if it is one.
fn line_of(doc: &Document, page: u32, id: u32) -> Option<Line> {
    if !role_of(doc, page, id)?.is_timeline() {
        return None;
    }
    let n = |name: &str| parts::frame_number(doc, page, id, name);
    let start = parts::number_of(doc, page, id, &user("BeginDate")).filter(|n| *n > 1.0)?;
    let finish = parts::number_of(doc, page, id, &user("EndDate")).filter(|n| *n > start)?;
    Some(Line { id, begin: (n("BeginX")?, n("BeginY")?), end: (n("EndX")?, n("EndY")?), start, finish })
}

/// The timelines of the page that hold dates.
fn timelines(doc: &Document, page: u32, not: u32) -> Vec<Line> {
    let Some(p) = doc.page(page) else { return Vec::new() };
    p.shapes.iter().map(|s| s.id).filter(|id| *id != not).take(10_000).filter_map(|id| line_of(doc, page, id)).collect()
}

/// The timeline whose line passes within [`NEAR`] of `at`, the nearest: the line and the share `at` falls at.
fn timeline_under(doc: &Document, page: u32, at: (f64, f64), not: u32) -> Option<(Line, f64)> {
    let k = draw::units_per_inch(doc, page);
    timelines(doc, page, not)
        .into_iter()
        .map(|line| {
            let (f, d) = line.project(at);
            (line, f, d)
        })
        .filter(|(_, f, d)| (-0.001..=1.001).contains(f) && *d <= NEAR * k)
        .min_by(|a, b| a.2.total_cmp(&b.2))
        .map(|(line, f, _)| (line, f.clamp(0.0, 1.0)))
}

/// The shapes of the page whose role passes `keep`, the nearest to `at` first.
fn nearest(doc: &Document, page: u32, at: (f64, f64), not: u32, keep: impl Fn(Role) -> bool) -> Option<u32> {
    let p = doc.page(page)?;
    p.shapes
        .iter()
        .map(|s| s.id)
        .filter(|id| *id != not)
        .take(10_000)
        .filter(|id| role_of(doc, page, *id).is_some_and(&keep))
        .filter_map(|id| {
            let x = parts::frame_number(doc, page, id, "PinX")?;
            let y = parts::frame_number(doc, page, id, "PinY")?;
            Some((id, (x - at.0).hypot(y - at.1)))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(id, _)| id)
}

/// The words of a date on a timeline: `28 Nov 2026`.
fn date_words(date: Date) -> String {
    format!("{} {} {}", date.day(), dates::short(dates::month_name(0, date), 3), date.year())
}

/// The `ID` of the last member of a group: the one that shows its words.
fn caption_of(doc: &Document, page: u32, id: u32) -> u32 {
    draw::require_shape(doc, page, id).ok().and_then(|at| doc.shape(&at)?.children.iter().next_back().map(|m| m.id)).unwrap_or(id)
}

/// Writes the formulas that keep shape `id` on the line of timeline `t` at the share `f` (its pin, and for an interval its width from the share `f0` to `f1`).
fn tie(w: &mut Writes, id: u32, line: &Line, f: f64, span: Option<(f64, f64)>) {
    // The places are numbers, worked out from the line now: an `.odg` holds no formula of one shape that reads another, and a moved timeline leaves them (gap F132).
    let (x, y) = line.at(f);
    w.direct(id, "PinX", parts::length(x));
    w.direct(id, "PinY", parts::length(y));
    if let Some((f0, f1)) = span {
        w.direct(id, "Width", parts::length(line.length() * (f1 - f0).abs()));
    }
    w.put(id, user("Timeline"), parts::number(f64::from(line.id)));
}

// ---- configure a timeline ----------------------------------------------------------------------------------------------------------

/// The settings of a timeline: the call's, else what it holds, else the defaults (the first of today's month to six months on, months, weeks from Monday, the fiscal year from January).
fn timeline_settings(doc: &Document, page: u32, id: u32, ask: &Request, today: Date) -> Result<(Date, Date, Scale, u8, u32), Problem> {
    let held = |row: &str| parts::number_of(doc, page, id, &user(row));
    let held_date = |row: &str| held(row).filter(|n| *n > 1.0).and_then(dates::date_of);
    let start = ask.start.or_else(|| held_date("BeginDate")).unwrap_or_else(|| today.first_of_month());
    let finish = ask
        .finish
        .or_else(|| if ask.start.is_none() { held_date("EndDate") } else { None })
        .unwrap_or_else(|| dates::add_months(start, 6).unwrap_or(start));
    if finish <= start {
        return Err(Problem::bad("a timeline's finish must come after its start"));
    }
    let scale = ask.scale.or_else(|| held("TimeScale").and_then(Scale::of_code)).unwrap_or(Scale::Months);
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "held to 0 to 6 and 1 to 12 at once")]
    let first = ask.first.or_else(|| held("BeginWeek").map(|n| n.clamp(0.0, 6.0) as u8)).unwrap_or(0) % 7;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "held to 1 to 12 at once")]
    let fiscal = ask.fiscal.or_else(|| held("FiscalStart").map(|n| n.clamp(1.0, 12.0) as u32)).unwrap_or(1);
    if !(1..=12).contains(&fiscal) {
        return Err(Problem::bad("the fiscal year starts in a month of 1 to 12"));
    }
    Ok((start, finish, scale, first, fiscal))
}

/// The dates of the marks of a timeline from `start` to `finish`: both ends and the start of each unit between.
fn mark_dates(start: Date, finish: Date, scale: Scale, first: u8, fiscal: u32) -> Result<Vec<Date>, Problem> {
    let mut out = vec![start];
    let mut at = scale.next(start, first, fiscal).ok_or_else(|| Problem::bad("the timeline runs past the calendar"))?;
    while at < finish {
        out.push(at);
        if out.len() + 1 > MAX_MARKS {
            return Err(Problem::bad(format!("a timeline holds at most {MAX_MARKS} interim marks: choose a larger time scale or a shorter period")));
        }
        at = scale.next(at, first, fiscal).ok_or_else(|| Problem::bad("the timeline runs past the calendar"))?;
    }
    out.push(finish);
    Ok(out)
}

/// Configures the timeline `id`.
fn configure_timeline(doc: &mut Document, page: u32, id: u32, ask: &Request, today: Date, above: u32) -> Result<Done, Problem> {
    let (start, finish, scale, first, fiscal) = timeline_settings(doc, page, id, ask, today)?;
    let marks = mark_dates(start, finish, scale, first, fiscal)?;
    let mut w = Writes::default();
    w.put(id, prop("Start"), parts::date(dates::serial(start)));
    w.put(id, prop("Finish"), parts::date(dates::serial(finish)));
    w.put(id, user("BeginDate"), parts::number(dates::serial(start)));
    w.put(id, user("EndDate"), parts::number(dates::serial(finish)));
    w.put(id, user("TimeScale"), parts::number(f64::from(scale.code())));
    w.put(id, user("BeginWeek"), parts::number(f64::from(first)));
    w.put(id, user("FiscalStart"), parts::number(f64::from(fiscal)));
    w.commit(doc, page)?;
    let old: Vec<u32> =
        parts::tied(doc, page, "Timeline", id).into_iter().filter(|m| parts::master_id(doc, page, *m) == Some("timeline.interim")).collect();
    let floor = parts::highest(doc, page, above);
    parts::delete(doc, page, &old)?;
    let line = line_of(doc, page, id).ok_or_else(|| Problem::failed("the timeline lost its dates"))?;
    let mut w = Writes::default();
    let mut words = Vec::with_capacity(marks.len());
    let mut floor = floor;
    for date in &marks {
        let f = line.share_of(dates::serial(*date));
        let at = (line.begin.0 + f * (line.end.0 - line.begin.0), line.begin.1 + f * (line.end.1 - line.begin.1));
        let mark = parts::drop_part(doc, page, "timeline", "timeline.interim", at, floor)?;
        floor = mark;
        tie(&mut w, mark, &line, f, None);
        // The mark stands under the line: its top on it.
        let high = parts::frame_number(doc, page, mark, "Height").unwrap_or(0.0);
        w.direct(mark, "PinY", parts::length(at.1 - high / 2.0));
        words.push((mark, date_words(*date)));
    }
    w.commit(doc, page)?;
    for (mark, text) in words {
        let caption = caption_of(doc, page, mark);
        draw::set_text(doc, page, caption, &text)?;
    }
    replace_riders(doc, page, &line)?;
    Ok(Done { kind: "timeline", start: dates::iso(start), finish: dates::iso(finish), timeline: Some(id), marks: marks.len() })
}

/// Places again the milestones and intervals on the timeline `line` by their dates.
fn replace_riders(doc: &mut Document, page: u32, line: &Line) -> Result<(), Problem> {
    let riders: Vec<(u32, Role)> =
        parts::tied(doc, page, "Timeline", line.id).into_iter().filter_map(|id| role_of(doc, page, id).map(|r| (id, r))).collect();
    let mut w = Writes::default();
    for (id, role) in riders {
        let start = parts::number_of(doc, page, id, &prop("Start"));
        if role.is_milestone() || role == Role::Today {
            let serial = start.or_else(|| parts::number_of(doc, page, id, &user("Date"))).unwrap_or(line.start);
            tie(&mut w, id, line, line.share_of(serial), None);
        } else if role.is_interval() {
            let (s, f) = (start.unwrap_or(line.start), parts::number_of(doc, page, id, &prop("Finish")).unwrap_or(line.finish));
            let (f0, f1) = (line.share_of(s), line.share_of(f));
            tie(&mut w, id, line, (f0 + f1) / 2.0, Some((f0, f1)));
        }
    }
    w.commit(doc, page)
}

// ---- milestones and intervals ------------------------------------------------------------------------------------------------------

/// The caption of a milestone or an interval: its date or dates over its description.
fn caption_words(start: Date, finish: Option<Date>, description: &str) -> String {
    let dates = match finish {
        Some(finish) => format!("{} – {}", date_words(start), date_words(finish)),
        None => date_words(start),
    };
    if description.is_empty() { dates } else { format!("{dates}\n{description}") }
}

/// Dates a milestone or an interval `id` (`start`, and `finish` for an interval), puts it on the timeline `line` at them, and writes its caption.
fn date_rider(
    doc: &mut Document,
    page: u32,
    id: u32,
    role: Role,
    (start, finish): (Date, Date),
    line: Option<&Line>,
    description: Option<&str>,
) -> Result<Done, Problem> {
    let mut w = Writes::default();
    w.put(id, prop("Start"), parts::date(dates::serial(start)));
    let interval = role.is_interval() || role == Role::Elapsed;
    if interval && role != Role::Elapsed {
        w.put(id, prop("Finish"), parts::date(dates::serial(finish)));
    }
    if let Some(text) = description
        && role != Role::Elapsed
        && role != Role::Today
    {
        w.put(id, prop("TaskName"), parts::string(text));
    }
    if let Some(line) = line {
        let (f0, f1) = (line.share_of(dates::serial(start)), line.share_of(dates::serial(finish)));
        if interval {
            tie(&mut w, id, line, (f0 + f1) / 2.0, Some((f0, f1)));
        } else {
            tie(&mut w, id, line, f0, None);
        }
    }
    w.commit(doc, page)?;
    if role != Role::Elapsed && role != Role::Today {
        let held = parts::text_of(doc, page, id, &prop("TaskName")).map(|(t, _)| t).unwrap_or_default();
        let words = caption_words(start, interval.then_some(finish), description.unwrap_or(&held));
        let caption = caption_of(doc, page, id);
        draw::set_text(doc, page, caption, &words)?;
    }
    let kind = match role {
        Role::Today => "today_marker",
        Role::Elapsed => "elapsed_time",
        r if r.is_interval() => "interval",
        _ => "milestone",
    };
    Ok(Done { kind, start: dates::iso(start), finish: dates::iso(finish), timeline: line.map(|l| l.id), marks: 0 })
}

/// The timeline shape `id` is tied to, if it still holds dates.
fn tied_line(doc: &Document, page: u32, id: u32) -> Option<Line> {
    let t = parts::number_of(doc, page, id, &user("Timeline")).filter(|n| *n >= 1.0)?;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "an ID is a whole number under 2^32, checked just before")]
    let t = (t < f64::from(u32::MAX)).then_some(t as u32)?;
    line_of(doc, page, t)
}

/// Configures the milestone or interval `id`: its dates and description, kept on its timeline.
fn configure_rider(doc: &mut Document, page: u32, id: u32, role: Role, ask: &Request, today: Date) -> Result<Done, Problem> {
    let held = |row: &str| parts::number_of(doc, page, id, &prop(row)).filter(|n| *n > 1.0).and_then(dates::date_of);
    let start = ask.start.or_else(|| held("Start")).unwrap_or(today);
    let finish = if role.is_interval() { ask.finish.or_else(|| held("Finish")).unwrap_or(start) } else { start };
    if finish < start {
        return Err(Problem::bad("an interval's finish must not come before its start"));
    }
    let line = tied_line(doc, page, id);
    date_rider(doc, page, id, role, (start, finish), line.as_ref(), ask.description.as_deref())
}

/// Configures the timeline, milestone or interval `id` of `page` (`timeline.configure`).
pub(crate) fn configure(doc: &mut Document, page: u32, id: u32, ask: &Request, today: Date, above: u32) -> Result<Done, Problem> {
    match role_of(doc, page, id) {
        Some(Role::Timeline | Role::Expanded) => configure_timeline(doc, page, id, ask, today, above),
        Some(role @ (Role::Milestone | Role::SyncMilestone | Role::Interval | Role::SyncInterval)) => {
            configure_rider(doc, page, id, role, ask, today)
        }
        _ => Err(Problem::bad(format!("shape {id} is no timeline, milestone or interval of Timeline Shapes"))),
    }
}

/// The word of a role, as the dialog's kind.
pub(crate) fn role_word(role: Role) -> &'static str {
    match role {
        Role::Timeline | Role::Expanded => "timeline",
        Role::Milestone | Role::SyncMilestone => "milestone",
        Role::Interval | Role::SyncInterval => "interval",
        Role::Today => "today_marker",
        Role::Elapsed => "elapsed_time",
    }
}

/// The params of `timeline.configure` that hold what the timeline, milestone or interval `id` holds now; `None` for a marker, which the command does not configure.
pub(crate) fn settings(doc: &Document, page: u32, id: u32, role: Role, today: Date) -> Option<serde_json::Value> {
    use serde_json::json;
    if role.is_timeline() {
        let (start, finish, scale, first, fiscal) = timeline_settings(doc, page, id, &Request::default(), today).ok()?;
        return Some(json!({
            "id": id,
            "page": page,
            "start": dates::iso(start),
            "finish": dates::iso(finish),
            "scale": scale.word(),
            "first_weekday": dates::WEEKDAY_ITEMS.get(usize::from(first)).copied().unwrap_or("Monday").to_ascii_lowercase(),
            "fiscal_start": fiscal,
        }));
    }
    if !(role.is_milestone() || role.is_interval()) {
        return None;
    }
    let held = |row: &str| parts::number_of(doc, page, id, &prop(row)).filter(|n| *n > 1.0).and_then(dates::date_of);
    let start = held("Start").unwrap_or(today);
    let mut out = json!({"id": id, "page": page, "start": dates::iso(start)});
    if role.is_interval() {
        out["finish"] = json!(dates::iso(held("Finish").unwrap_or(start)));
    }
    out["description"] = json!(parts::text_of(doc, page, id, &prop("TaskName")).map(|(t, _)| t).unwrap_or_default());
    Some(out)
}

// ---- drops -------------------------------------------------------------------------------------------------------------------------

/// What a drop of the timeline master `role` does with the shape `id` it made at `at` (drawing units): a timeline is configured with its defaults; a milestone, an interval and a marker take
/// their dates from where they land; a form that follows another refuses a page with nothing to follow.
pub(crate) fn on_drop(doc: &mut Document, page: u32, id: u32, role: Role, at: (f64, f64), today: Date, above: u32) -> Result<Done, Problem> {
    match role {
        Role::Timeline => configure_timeline(doc, page, id, &Request::default(), today, above),
        Role::Expanded => {
            let source = nearest(doc, page, at, id, |r| r == Role::Timeline)
                .and_then(|t| line_of(doc, page, t))
                .ok_or_else(|| Problem::bad("an expanded timeline zooms into a timeline: put a timeline on the page first"))?;
            let ask = Request { start: dates::date_of(source.start), finish: dates::date_of(source.finish), ..Request::default() };
            let mut w = Writes::default();
            w.put(id, user("Follows"), parts::number(f64::from(source.id)));
            w.commit(doc, page)?;
            configure_timeline(doc, page, id, &ask, today, above)
        }
        Role::SyncMilestone | Role::SyncInterval => {
            let want_interval = role == Role::SyncInterval;
            let followed =
                nearest(doc, page, at, id, |r| if want_interval { r == Role::Interval } else { r == Role::Milestone }).ok_or_else(|| {
                    Problem::bad(if want_interval {
                        "a synchronized interval follows another interval: put a timeline and an interval on the page first"
                    } else {
                        "a synchronized milestone follows another milestone: put a timeline and a milestone on the page first"
                    })
                })?;
            follow(doc, page, id, role, followed, at)
        }
        Role::Milestone | Role::Interval | Role::Today | Role::Elapsed => land(doc, page, id, role, at, today),
    }
}

/// A milestone, an interval or a marker dropped at `at`: its date from the timeline under it, today's elsewhere.
fn land(doc: &mut Document, page: u32, id: u32, role: Role, at: (f64, f64), today: Date) -> Result<Done, Problem> {
    let under = timeline_under(doc, page, at, id);
    let Some((line, f)) = under else {
        let finish = if role.is_interval() { dates::add_days(today, 7).unwrap_or(today) } else { today };
        return date_rider(doc, page, id, role, (today, finish), None, None);
    };
    let day = |serial: f64| dates::date_of(serial).ok_or_else(|| Problem::bad("the date is past the calendar"));
    match role {
        Role::Today => date_rider(doc, page, id, role, (today, today), Some(&line), None),
        Role::Elapsed => {
            let start = day(line.start)?;
            date_rider(doc, page, id, role, (start, today.max(start)), Some(&line), None)
        }
        _ if role.is_interval() => {
            let width = parts::frame_number(doc, page, id, "Width").unwrap_or(0.0);
            let long = (line.end.0 - line.begin.0).hypot(line.end.1 - line.begin.1).max(1e-9);
            let half = width / long / 2.0;
            let (f0, f1) = ((f - half).clamp(0.0, 1.0), (f + half).clamp(0.0, 1.0));
            date_rider(doc, page, id, role, (day(line.serial_at(f0))?, day(line.serial_at(f1))?), Some(&line), None)
        }
        _ => {
            let date = day(line.serial_at(f))?;
            date_rider(doc, page, id, role, (date, date), Some(&line), None)
        }
    }
}

/// A synchronised milestone or interval `id` follows `followed`: it takes its dates, and stands at them on the timeline under its drop point, if any.
fn follow(doc: &mut Document, page: u32, id: u32, role: Role, followed: u32, at: (f64, f64)) -> Result<Done, Problem> {
    let held = |row: &str| parts::number_of(doc, page, followed, &prop(row)).filter(|n| *n > 1.0).and_then(dates::date_of);
    let start = held("Start").ok_or_else(|| Problem::bad("the shape to follow holds no date"))?;
    let finish = held("Finish").unwrap_or(start);
    let mut w = Writes::default();
    w.put(id, user("Follows"), parts::number(f64::from(followed)));
    w.commit(doc, page)?;
    // It stands on the timeline under where it was dropped, if any; elsewhere it keeps its place and size.
    let line = timeline_under(doc, page, at, id).map(|(line, _)| line);
    date_rider(doc, page, id, role, (start, finish), line.as_ref(), None)
}

/// The menu's Synchronize Milestone and Synchronize Interval: the shape follows the nearest one of its kind; refused when there is none.
fn synchronise(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    let role = role_of(doc, page, id).ok_or_else(|| Problem::bad("no milestone or interval"))?;
    let at = (parts::frame_number(doc, page, id, "PinX").unwrap_or(0.0), parts::frame_number(doc, page, id, "PinY").unwrap_or(0.0));
    let interval = role.is_interval();
    let followed = nearest(doc, page, at, id, |r| if interval { r.is_interval() } else { r.is_milestone() }).ok_or_else(|| {
        Problem::bad(if interval { "no other interval is on the page to follow" } else { "no other milestone is on the page to follow" })
    })?;
    follow(doc, page, id, role, followed, at).map(|_| ())
}

pub(crate) const SYNCHRONISE: Handler = Handler { key: "timeline_synchronise", word: "timeline_synchronise", run: synchronise };
