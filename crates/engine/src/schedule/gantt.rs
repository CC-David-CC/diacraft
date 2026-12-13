//! The Gantt chart command (`gantt.chart`, S-R7) and the task commands (`gantt.task`, S-R8): a chart is the frame and the parts it holds, rebuilt whole from its
//! **model** (the frame's options and the tasks' data) in one undo step.
//!
//! * Our rule: the frame's command builds, from the frame's top-left corner, data columns (ID, Task Name, Start, Finish, Duration) and a timescale column; a row for each task
//!   with its number, four text entries (name, start, finish, duration) and its bar (a milestone for a task of no duration, `TimebarType` 2); a primary scale cell for each primary unit and a
//!   secondary one for each secondary unit; and a non-working-time band over each run of days the working days leave out. Every part is on the layer Gantt, ties itself to its frame
//!   (`User.GanttChart`, the frame's `ID`) and follows the frame by formula when it moves. The frame takes the size of the chart.
//! * Our rule: a task is its bar's Shape Data (`Prop.Name`, `StartDate`, `EndDate`, `Duration`, `PercentComplete`, `OutlineLevel`, and its row number in `Prop.TaskID`);
//!   the chart's options are the frame's `User` rows; a link is a Link lines shape holding the numbers of its two tasks (`User.FromTask`, `User.ToTask`), and lines that hold the same two
//!   numbers are the one link. A command reads that model, changes it, and builds the chart again from it, so a saved and reopened chart takes every command as a new one does.
//! * Our rule, S-R8: Link Tasks links each task to the next one named (finish to start: the later task starts the day after the earlier one finishes, keeping its duration,
//!   and a task that follows the later one and would then start before it ends moves after it, and so on along the links);
//!   Unlink Tasks takes away the links between the tasks named (from the menu: every link of the task); Outdent and Indent move a task one outline level up or down (never below 1, never
//!   more than one below the task above); New Task adds a task after the one named (one day at the chart's start); Delete Task deletes the task, its row and its links; Scroll To Task,
//!   Scroll to Start Date, Scroll to Finish Date and Scroll One Unit Left or Right move the timescale and keep its length.
//! * Our rule: a chart holds at most [`MAX_TASKS`] tasks and [`MAX_SCALE_CELLS`] cells in a timescale row; a request past either is refused in words and nothing is written.

use std::collections::HashSet;

use diacraft_doc::Document;
use diacraft_sort::SharedSort as _;
use jiff::civil::Date;

use super::dates;
use super::parts::{self, Writes, prop, user};
use crate::draw::actions::Handler;
use crate::draw::{self, Problem};

/// The most tasks a chart holds.
pub const MAX_TASKS: usize = 200;
/// The most cells one row of a timescale holds.
pub const MAX_SCALE_CELLS: usize = 400;

/// The units a timescale counts in, with the codes the frame's `User.PriScaleUnitsType` and `User.SecScaleUnitsType` hold (ours, after the frame's M12: 3 days, 5 weeks).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Days,
    Weeks,
    Months,
    Years,
}

impl Unit {
    pub fn code(self) -> u8 {
        match self {
            Unit::Days => 3,
            Unit::Weeks => 5,
            Unit::Months => 6,
            Unit::Years => 8,
        }
    }

    pub fn of_code(code: f64) -> Option<Unit> {
        [Unit::Days, Unit::Weeks, Unit::Months, Unit::Years].into_iter().find(|u| (f64::from(u.code()) - code).abs() < 0.5)
    }

    pub fn word(self) -> &'static str {
        match self {
            Unit::Days => "days",
            Unit::Weeks => "weeks",
            Unit::Months => "months",
            Unit::Years => "years",
        }
    }

    pub fn of_word(word: &str) -> Option<Unit> {
        [Unit::Days, Unit::Weeks, Unit::Months, Unit::Years].into_iter().find(|u| u.word().eq_ignore_ascii_case(word.trim()))
    }

    /// The first day of the unit that holds `date`.
    fn start_of(self, date: Date) -> Date {
        match self {
            Unit::Days => date,
            Unit::Weeks => dates::week_start(date, 0).unwrap_or(date),
            Unit::Months => date.first_of_month(),
            Unit::Years => date.first_of_year(),
        }
    }

    /// The first day of the next unit after the one that begins on `date`.
    fn next(self, date: Date) -> Option<Date> {
        match self {
            Unit::Days => dates::add_days(date, 1),
            Unit::Weeks => dates::add_days(date, 7),
            Unit::Months => dates::next_month(date),
            Unit::Years => dates::add_months(date, 12),
        }
    }

    /// Its length in days, as a timescale lays it out.
    fn days(self) -> f64 {
        match self {
            Unit::Days => 1.0,
            Unit::Weeks => 7.0,
            Unit::Months => 30.4375,
            Unit::Years => 365.25,
        }
    }
}

/// The chart's options (the frame's `User` rows) as a call or the dialog gives them.
#[derive(Clone, Debug, PartialEq)]
pub struct Options {
    pub start: Date,
    pub end: Date,
    /// Monday to Sunday.
    pub working: [bool; 7],
    pub day_start: f64,
    pub day_end: f64,
    pub primary: Unit,
    pub secondary: Unit,
    /// The unit a duration is written in (days or weeks).
    pub duration: Unit,
}

impl Options {
    /// The defaults (the frame's M12): working days Monday to Friday, 8 to 16 hours, from `today` to two weeks on, in days and weeks.
    pub fn defaults(today: Date) -> Options {
        Options {
            start: today,
            end: dates::add_days(today, 14).unwrap_or(today),
            working: [true, true, true, true, true, false, false],
            day_start: 8.0,
            day_end: 16.0,
            primary: Unit::Days,
            secondary: Unit::Weeks,
            duration: Unit::Days,
        }
    }
}

/// One task of the model.
#[derive(Clone, Debug, PartialEq)]
pub struct Task {
    pub name: String,
    pub start: Date,
    /// The last day of the task (its finish); the start for a milestone.
    pub finish: Date,
    pub milestone: bool,
    pub level: u32,
    pub done: f64,
}

/// A chart: its options, its tasks in order and its links (task places, from 0).
#[derive(Clone, Debug, PartialEq)]
pub struct Chart {
    pub options: Options,
    pub tasks: Vec<Task>,
    pub links: Vec<(usize, usize)>,
}

/// What a build made, for a command's answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Made {
    pub frame: u32,
    pub tasks: usize,
    pub links: usize,
    pub parts: usize,
    pub primary_cells: usize,
    pub secondary_cells: usize,
    pub non_working: usize,
}

// ---- the layout (inches) ---------------------------------------------------------------------------------------------------------------

/// The data columns: name, width and what each row shows there.
/// Their widths add up to 131.25 mm, so that the chart of the frame's drop (14 days of 6.3291 mm) is the 219.86 mm the frame's M5 records.
const COLUMNS: [(&str, f64); 5] =
    [("ID", 12.7 / 25.4), ("Task Name", 50.8 / 25.4), ("Start", 22.86 / 25.4), ("Finish", 22.86 / 25.4), ("Duration", 22.0326 / 25.4)];
/// The header band: 12.5 mm (the frame's `User.HeaderHeight`), the secondary row over the primary one.
const HEADER: f64 = 12.5 / 25.4;
/// A task row: 7.5 mm (the Row master's height).
const ROW: f64 = 7.5 / 25.4;
/// A primary scale cell: 6.3291 mm (the frame's `User.Scalar`).
const CELL: f64 = 6.3291 / 25.4;
/// How far an outline level indents a task's name: 5.08 mm (the Text Entry's `User.TextSummaryIndent`).
const INDENT_STEP: f64 = 5.08 / 25.4;

fn data_width() -> f64 {
    COLUMNS.iter().map(|(_, w)| w).sum()
}

/// The days from `a` to `b`.
fn days_between(a: Date, b: Date) -> i64 {
    a.until(b).map_or(0, |s| i64::from(s.get_days()))
}

/// The cells of a timescale row in `unit` from `start` up to `end` (the day after the last): each cell's first day and the day after its last, held to the range.
fn cells(unit: Unit, start: Date, end: Date) -> Result<Vec<(Date, Date)>, Problem> {
    let mut out = Vec::new();
    // Weeks count from the chart's first day (the frame's M12: two weeks over a timescale of fourteen days); months and years from the calendar's.
    let mut at = if unit == Unit::Weeks { start } else { unit.start_of(start) };
    while at < end {
        let next = unit.next(at).ok_or_else(|| Problem::bad("the timescale runs past the calendar"))?;
        out.push((at.max(start), next.min(end)));
        if out.len() > MAX_SCALE_CELLS {
            return Err(Problem::bad(format!("a timescale row holds at most {MAX_SCALE_CELLS} cells: choose a larger unit or a shorter range")));
        }
        at = next;
    }
    Ok(out)
}

/// What a layout places: the x of a date in the timescale, from the frame's left.
struct Layout {
    start: Date,
    per_day: f64,
    scale_left: f64,
    scale_width: f64,
    height: f64,
}

impl Layout {
    /// A primary unit is one cell wide: a day is a cell over the days in the unit.
    fn of(chart: &Chart) -> Layout {
        let span = days_between(chart.options.start, chart.options.end).max(1) as f64;
        let per_day = CELL / chart.options.primary.days();
        Layout {
            start: chart.options.start,
            per_day,
            scale_left: data_width(),
            scale_width: span * per_day,
            height: HEADER + ROW * chart.tasks.len() as f64,
        }
    }

    /// The x of the start of `date`, from the frame's left.
    fn x(&self, date: Date) -> f64 {
        self.scale_left + days_between(self.start, date) as f64 * self.per_day
    }

    fn width(&self) -> f64 {
        self.scale_left + self.scale_width
    }

    /// The y of the middle of the row of task `k`, from the frame's top (downwards).
    fn row_y(k: usize) -> f64 {
        HEADER + ROW * (k as f64 + 0.5)
    }
}

// ---- reading the model -----------------------------------------------------------------------------------------------------------------

/// The frame of the chart that `id` belongs to: itself, or the one its `User.GanttChart` names.
pub(crate) fn frame_of(doc: &Document, page: u32, id: u32) -> Result<u32, Problem> {
    if parts::master_id(doc, page, id) == Some("gantt.gantt-chart-frame") {
        return Ok(id);
    }
    let frame = parts::number_of(doc, page, id, &user("GanttChart")).filter(|n| *n >= 1.0);
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "an ID is a whole number held below 2^32 just after")]
    let frame = frame.filter(|n| *n < f64::from(u32::MAX)).map(|n| n as u32);
    match frame {
        Some(frame) if parts::master_id(doc, page, frame) == Some("gantt.gantt-chart-frame") => Ok(frame),
        _ => Err(Problem::bad(format!("shape {id} is no part of a Gantt chart"))),
    }
}

fn date_cell(doc: &Document, page: u32, id: u32, addr: &diacraft_doc::CellAddr) -> Option<Date> {
    parts::number_of(doc, page, id, addr).filter(|n| *n > 1.0).and_then(dates::date_of)
}

/// The options the frame holds, the defaults where it holds none.
fn read_options(doc: &Document, page: u32, frame: u32, today: Date) -> Options {
    let d = Options::defaults(today);
    let start = date_cell(doc, page, frame, &user("StartDate")).unwrap_or(d.start);
    let end = date_cell(doc, page, frame, &user("EndDate")).filter(|e| *e > start).unwrap_or_else(|| dates::add_days(start, 14).unwrap_or(start));
    let working = parts::text_of(doc, page, frame, &user("WorkingDays")).map_or(d.working, |(t, _)| working_days(&t).unwrap_or(d.working));
    let number = |row: &str| parts::number_of(doc, page, frame, &user(row));
    Options {
        start,
        end,
        working,
        day_start: number("DayStartTime").unwrap_or(d.day_start),
        day_end: number("DayEndTime").unwrap_or(d.day_end),
        primary: number("PriScaleUnitsType").and_then(Unit::of_code).unwrap_or(d.primary),
        secondary: number("SecScaleUnitsType").and_then(Unit::of_code).unwrap_or(d.secondary),
        duration: number("DurationFormat").map_or(Unit::Days, |n| if (n - 2.0).abs() < 0.5 { Unit::Weeks } else { Unit::Days }),
    }
}

/// The working days of `User.WorkingDays` (`0;1;1;1;1;1;0`, Sunday first): Monday to Sunday.
pub fn working_days(text: &str) -> Option<[bool; 7]> {
    let flags: Vec<bool> = text.split(';').map(str::trim).filter(|t| !t.is_empty()).map(|t| t != "0").collect();
    let sunday_first: [bool; 7] = flags.get(..7)?.try_into().ok()?;
    let mut out = [false; 7];
    for (k, on) in sunday_first.iter().enumerate() {
        if let Some(slot) = out.get_mut((k + 6) % 7) {
            *slot = *on;
        }
    }
    Some(out)
}

/// `User.WorkingDays`'s text of the working days Monday to Sunday.
fn working_text(working: &[bool; 7]) -> String {
    let mut out = Vec::with_capacity(7);
    for k in 0..7 {
        let on = working.get((k + 6) % 7).copied().unwrap_or(false);
        out.push(if on { "1" } else { "0" });
    }
    out.join(";")
}

/// The parts of the chart `frame`, by master: `(ID, master id)`.
fn chart_parts(doc: &Document, page: u32, frame: u32) -> Vec<(u32, &'static str)> {
    parts::tied(doc, page, "GanttChart", frame).into_iter().filter_map(|id| parts::master_id(doc, page, id).map(|m| (id, m))).collect()
}

/// The model of the chart `frame`: its options, its tasks in the order of their numbers, and its links.
pub(crate) fn read(doc: &Document, page: u32, frame: u32, today: Date) -> Chart {
    let options = read_options(doc, page, frame, today);
    let found = chart_parts(doc, page, frame);
    let mut bars: Vec<(f64, Task)> = found
        .iter()
        .filter(|(_, m)| matches!(*m, "gantt.task-bar" | "gantt.milestone"))
        .map(|(id, m)| {
            let start = date_cell(doc, page, *id, &prop("StartDate")).unwrap_or(options.start);
            let finish = date_cell(doc, page, *id, &prop("EndDate")).filter(|f| *f >= start).unwrap_or(start);
            let level = parts::number_of(doc, page, *id, &prop("OutlineLevel")).unwrap_or(1.0).clamp(1.0, 64.0);
            let task = Task {
                name: parts::text_of(doc, page, *id, &prop("Name")).map(|(t, _)| t).unwrap_or_default(),
                start,
                finish,
                // A task of no duration is a milestone (S-R8): a bar whose `Prop.Duration` a person set to 0 becomes one when the chart is built again.
                milestone: *m == "gantt.milestone" || no_duration(doc, page, *id),
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "held to 1 to 64 just above")]
                level: level as u32,
                done: parts::number_of(doc, page, *id, &prop("PercentComplete")).unwrap_or(0.0).clamp(0.0, 100.0),
            };
            (parts::number_of(doc, page, *id, &prop("TaskID")).unwrap_or(f64::MAX), task)
        })
        .collect();
    bars.shared_sort_by(|a, b| a.0.total_cmp(&b.0));
    let count = bars.len();
    // A copy of a link line is the same link: each pair is taken once, so copies add no work to a command.
    let mut taken = HashSet::new();
    let links = found
        .iter()
        .filter(|(_, m)| *m == "gantt.link-lines")
        .filter_map(|(id, _)| {
            let place = |row: &str| -> Option<usize> {
                let n = parts::number_of(doc, page, *id, &user(row))?;
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a task's number is held to the tasks just after")]
                let k = (n.round() as i64 - 1).max(0) as usize;
                (n >= 1.0 && k < count).then_some(k)
            };
            Some((place("FromTask")?, place("ToTask")?))
        })
        .filter(|link| taken.insert(*link))
        .collect();
    Chart { options, tasks: bars.into_iter().map(|(_, t)| t).collect(), links }
}

/// Whether the bar `id`'s `Prop.Duration` says no time at all (`0`, `0d`, `0 w`).
fn no_duration(doc: &Document, page: u32, id: u32) -> bool {
    parts::text_of(doc, page, id, &prop("Duration")).is_some_and(|(text, _)| {
        let figure: String = text.trim().chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
        figure.parse::<f64>().is_ok_and(|n| n == 0.0)
    })
}

/// The default task `k` (from 0) of a chart starting on `start`: one day.
fn default_task(k: usize, start: Date) -> Task {
    Task { name: format!("Task {}", k + 1), start, finish: start, milestone: false, level: 1, done: 0.0 }
}

/// A new chart of `tasks` default tasks with the options `options`.
pub fn new_chart(options: Options, tasks: usize) -> Result<Chart, Problem> {
    if tasks > MAX_TASKS {
        return Err(Problem::bad(format!("a Gantt chart holds at most {MAX_TASKS} tasks, and {tasks} were asked")));
    }
    let start = options.start;
    Ok(Chart { options, tasks: (0..tasks).map(|k| default_task(k, start)).collect(), links: Vec::new() })
}

// ---- building ----------------------------------------------------------------------------------------------------------------------------

/// The words of a date in a cell: `28 Nov 2026`.
fn date_words(date: Date) -> String {
    format!("{} {} {}", date.day(), dates::short(dates::month_name(0, date), 3), date.year())
}

/// The duration of a task in the chart's unit: `3d`, `1w`, `0d` for a milestone.
fn duration_words(task: &Task, unit: Unit) -> String {
    let days = if task.milestone { 0 } else { days_between(task.start, task.finish) + 1 };
    match unit {
        Unit::Weeks => format!("{}w", crate::stencil::number_text((days as f64 / 7.0 * 100.0).round() / 100.0)),
        _ => format!("{days}d"),
    }
}

/// The words of a primary or secondary scale cell beginning on `date`.
fn scale_words(unit: Unit, date: Date) -> String {
    match unit {
        Unit::Days => format!("{}", date.day()),
        Unit::Weeks => format!("{} {}", dates::short(dates::month_name(0, date), 3), date.day()),
        Unit::Months => format!("{} {}", dates::short(dates::month_name(0, date), 3), date.year()),
        Unit::Years => date.year().to_string(),
    }
}

/// The runs of days the working days leave out, from `start` up to `end`: each run's first day and the day after its last.
fn non_working(options: &Options) -> Vec<(Date, Date)> {
    let mut out: Vec<(Date, Date)> = Vec::new();
    let mut day = options.start;
    let mut guard = 0;
    while day < options.end && guard < 10_000 {
        guard += 1;
        let off = !options.working.get(usize::from(dates::weekday_index(day))).copied().unwrap_or(true);
        let next = dates::add_days(day, 1).unwrap_or(options.end);
        if off {
            match out.last_mut() {
                Some(run) if run.1 == day => run.1 = next,
                _ => out.push((day, next)),
            }
        }
        day = next;
    }
    out
}

/// Builds the chart `chart` on the frame `frame` of `page` in place of the parts it had: the IDs are above `above`. → what it made.
pub(crate) fn build(doc: &mut Document, page: u32, frame: u32, chart: &Chart, above: u32) -> Result<Made, Problem> {
    if chart.tasks.len() > MAX_TASKS {
        return Err(Problem::bad(format!("a Gantt chart holds at most {MAX_TASKS} tasks, and {} were asked", chart.tasks.len())));
    }
    if chart.options.end <= chart.options.start {
        return Err(Problem::bad("the timescale's finish must come after its start"));
    }
    if !(0.0..=24.0).contains(&chart.options.day_start)
        || !(0.0..=24.0).contains(&chart.options.day_end)
        || chart.options.day_end <= chart.options.day_start
    {
        return Err(Problem::bad("a working day runs from an hour of 0 to 24 to a later one"));
    }
    let primary = cells(chart.options.primary, chart.options.start, chart.options.end)?;
    let secondary = cells(chart.options.secondary, chart.options.start, chart.options.end)?;
    let old: Vec<u32> = parts::tied(doc, page, "GanttChart", frame);
    let floor = parts::highest(doc, page, above);
    parts::delete(doc, page, &old)?;
    let layout = Layout::of(chart);
    let (left, top) = frame_corner(doc, page, frame)?;
    // A frame dropped beyond the range of eight of the page's drawing scale holds its size on paper: so does its chart.
    let k =
        parts::number_of(doc, page, frame, &diacraft_doc::CellAddr::direct("DropOnPageScale")).filter(|v| v.is_finite() && *v > 0.0).unwrap_or(1.0);
    let mut b = Builder { doc, page, frame, above: floor, writes: Writes::default(), texts: Vec::new(), made: 0, left, top, k };
    b.frame_cells(chart, &layout);
    b.rows(chart, &layout)?;
    let bands = non_working(&chart.options);
    b.bands(&bands, &layout)?;
    b.columns(&layout)?;
    b.entries(chart)?;
    let bars = b.bars(chart, &layout)?;
    b.links(chart, &bars)?;
    b.scale(&primary, chart.options.primary, &layout, true)?;
    b.scale(&secondary, chart.options.secondary, &layout, false)?;
    let made = b.made;
    b.finish()?;
    Ok(Made {
        frame,
        tasks: chart.tasks.len(),
        links: chart.links.len(),
        parts: made,
        primary_cells: primary.len(),
        secondary_cells: secondary.len(),
        non_working: bands.len(),
    })
}

/// The frame's top-left corner on the page, drawing units.
fn frame_corner(doc: &Document, page: u32, frame: u32) -> Result<(f64, f64), Problem> {
    let n = |name: &str| parts::frame_number(doc, page, frame, name).ok_or_else(|| Problem::failed("the frame has no place"));
    Ok((n("PinX")? - n("LocPinX")?, n("PinY")? - n("LocPinY")? + n("Height")?))
}

/// Where a bar's ends are on the page: a link runs from one's right end to the next one's left end.
struct Bar {
    left: (f64, f64),
    right: (f64, f64),
}

/// The state of one build.
struct Builder<'a> {
    doc: &'a mut Document,
    page: u32,
    frame: u32,
    above: u32,
    writes: Writes,
    texts: Vec<(u32, String)>,
    made: usize,
    left: f64,
    top: f64,
    /// Drawing units per paper inch of the chart: the frame's drop factor.
    k: f64,
}

impl Builder<'_> {
    /// Drops the part `master` with its middle at `(x, y)` inches from the frame's top-left (y downwards), sized `(w, h)`, tied to the frame and following it.
    fn part(&mut self, master: &str, (x, y): (f64, f64), (w, h): (f64, f64)) -> Result<u32, Problem> {
        let k = self.k;
        let (at, (w, h)) = (self.place((x, y)), (w * k, h * k));
        let id = parts::drop_part(self.doc, self.page, "gantt", master, at, self.above)?;
        self.above = id;
        self.made += 1;
        let f = self.frame;
        // The places are numbers: an `.odg` holds no formula of one shape that reads another, so a part does not follow a moved frame (gap F131).
        self.writes.direct(id, "PinX", parts::length(at.0));
        self.writes.direct(id, "PinY", parts::length(at.1));
        self.writes.direct(id, "Width", parts::length(w));
        self.writes.direct(id, "Height", parts::length(h));
        self.writes.put(id, user("GanttChart"), parts::number(f64::from(f)));
        Ok(id)
    }

    /// The page's point of `(x, y)` paper inches from the frame's top-left corner (y downwards).
    fn place(&self, (x, y): (f64, f64)) -> (f64, f64) {
        (self.left + x * self.k, self.top - y * self.k)
    }

    fn frame_cells(&mut self, chart: &Chart, layout: &Layout) {
        let (f, o) = (self.frame, &chart.options);
        let (w, h) = (layout.width() * self.k, layout.height * self.k);
        self.writes.direct(f, "Width", parts::length(w));
        self.writes.direct(f, "Height", parts::length(h));
        self.writes.direct(f, "PinX", parts::length(self.left + w / 2.0));
        self.writes.direct(f, "PinY", parts::length(self.top - h / 2.0));
        self.writes.put(f, user("StartDate"), parts::number(dates::serial(o.start)));
        self.writes.put(f, user("EndDate"), parts::number(dates::serial(o.end)));
        self.writes.put(f, user("WorkingDays"), parts::string(&working_text(&o.working)));
        self.writes.put(f, user("DayStartTime"), parts::number(o.day_start));
        self.writes.put(f, user("DayEndTime"), parts::number(o.day_end));
        self.writes.put(f, user("PriScaleUnitsType"), parts::number(f64::from(o.primary.code())));
        self.writes.put(f, user("SecScaleUnitsType"), parts::number(f64::from(o.secondary.code())));
        self.writes.put(f, user("DurationFormat"), parts::number(if o.duration == Unit::Weeks { 2.0 } else { 1.0 }));
    }

    fn rows(&mut self, chart: &Chart, layout: &Layout) -> Result<(), Problem> {
        let w = layout.width();
        for k in 0..chart.tasks.len() {
            let id = self.part("gantt.row", (w / 2.0, Layout::row_y(k)), (w, ROW))?;
            self.writes.put(id, user("Task"), parts::number((k + 1) as f64));
            self.texts.push((id, (k + 1).to_string()));
        }
        Ok(())
    }

    fn bands(&mut self, bands: &[(Date, Date)], layout: &Layout) -> Result<(), Problem> {
        let h = layout.height - HEADER;
        for (from, to) in bands {
            let (x0, x1) = (layout.x(*from), layout.x(*to));
            self.part("gantt.non-working-time", ((x0 + x1) / 2.0, HEADER + h / 2.0), ((x1 - x0).max(0.0), h.max(0.0)))?;
        }
        Ok(())
    }

    fn columns(&mut self, layout: &Layout) -> Result<(), Problem> {
        let mut x = 0.0;
        let h = layout.height;
        for (name, w) in COLUMNS {
            let id = self.part("gantt.column", (x + w / 2.0, h / 2.0), (w, h))?;
            self.writes.direct(id, "FillPattern", parts::number(0.0));
            self.texts.push((id, name.to_owned()));
            x += w;
        }
        let id = self.part("gantt.column", (x + layout.scale_width / 2.0, h / 2.0), (layout.scale_width, h))?;
        self.writes.direct(id, "FillPattern", parts::number(0.0));
        self.texts.push((id, String::new()));
        Ok(())
    }

    fn entries(&mut self, chart: &Chart) -> Result<(), Problem> {
        for (k, task) in chart.tasks.iter().enumerate() {
            let y = Layout::row_y(k);
            let finish = if task.milestone { task.start } else { task.finish };
            let words = [task.name.clone(), date_words(task.start), date_words(finish), duration_words(task, chart.options.duration)];
            let mut x = COLUMNS.first().map_or(0.0, |(_, w)| *w);
            for ((field, w), text) in COLUMNS.iter().skip(1).zip(words) {
                let id = self.part("gantt.text-entry", (x + w / 2.0, y), (*w, ROW))?;
                self.writes.put(id, user("Task"), parts::number((k + 1) as f64));
                self.writes.put(id, user("Field"), parts::string(field));
                self.writes.direct(id, "FillPattern", parts::number(0.0));
                self.writes.direct(id, "LinePattern", parts::number(0.0));
                if *field == "Task Name" {
                    let indent = INDENT_STEP * f64::from(task.level.saturating_sub(1));
                    self.writes.direct(id, "LeftMargin", parts::length(indent + 2.0 / 72.0));
                    self.writes.put(
                        id,
                        diacraft_doc::CellAddr::in_row("Paragraph", None, diacraft_doc::RowKey::Ix(0), "HorzAlign"),
                        parts::number(0.0),
                    );
                }
                self.texts.push((id, text));
                x += w;
            }
        }
        Ok(())
    }

    /// The bars, in the order of the tasks → their `ID`s.
    fn bars(&mut self, chart: &Chart, layout: &Layout) -> Result<Vec<Bar>, Problem> {
        let mut out = Vec::with_capacity(chart.tasks.len());
        for (k, task) in chart.tasks.iter().enumerate() {
            let y = Layout::row_y(k);
            let (x0, x1) = if task.milestone {
                let x = layout.x(task.start);
                (x, x)
            } else {
                (layout.x(task.start), layout.x(dates::add_days(task.finish, 1).unwrap_or(task.finish)))
            };
            let master = if task.milestone { "gantt.milestone" } else { "gantt.task-bar" };
            let id = self.part(master, ((x0 + x1) / 2.0, y), ((x1 - x0).max(0.0), ROW))?;
            let w = &mut self.writes;
            w.put(id, prop("Name"), parts::string(&task.name));
            w.put(id, prop("StartDate"), parts::date(dates::serial(task.start)));
            w.put(id, prop("EndDate"), parts::date(dates::serial(if task.milestone { task.start } else { task.finish })));
            w.put(id, prop("Duration"), parts::string(&duration_words(task, chart.options.duration)));
            w.put(id, prop("PercentComplete"), parts::number(task.done));
            w.put(id, prop("OutlineLevel"), parts::number(f64::from(task.level)));
            w.put(id, prop("TaskID"), parts::number((k + 1) as f64));
            out.push(Bar { left: self.place((x0, y)), right: self.place((x1, y)) });
        }
        Ok(out)
    }

    /// A Link lines shape for each link, from the earlier bar's right end to the later bar's left end, following both.
    fn links(&mut self, chart: &Chart, bars: &[Bar]) -> Result<(), Problem> {
        for (from, to) in &chart.links {
            let (Some(a), Some(b)) = (bars.get(*from), bars.get(*to)) else { continue };
            let id = parts::drop_part(self.doc, self.page, "gantt", "gantt.link-lines", (self.left, self.top), self.above)?;
            self.above = id;
            self.made += 1;
            let w = &mut self.writes;
            for (name, value) in [("BeginX", a.right.0), ("BeginY", a.right.1), ("EndX", b.left.0), ("EndY", b.left.1)] {
                w.direct(id, name, parts::length(value));
            }
            w.put(id, user("GanttChart"), parts::number(f64::from(self.frame)));
            w.put(id, user("FromTask"), parts::number((*from + 1) as f64));
            w.put(id, user("ToTask"), parts::number((*to + 1) as f64));
        }
        Ok(())
    }

    /// A scale cell for each unit of a row of the timescale: the primary row is the lower half of the header, the secondary the upper.
    fn scale(&mut self, cells: &[(Date, Date)], unit: Unit, layout: &Layout, primary: bool) -> Result<(), Problem> {
        let (master, y) = if primary { ("gantt.pri-scale-cell", HEADER * 0.75) } else { ("gantt.sec-scale-cell", HEADER * 0.25) };
        for (from, to) in cells {
            let (x0, x1) = (layout.x(*from), layout.x(*to));
            let id = self.part(master, ((x0 + x1) / 2.0, y), ((x1 - x0).max(0.0), HEADER / 2.0))?;
            self.writes.put(id, user("StartDate"), parts::number(dates::serial(*from)));
            self.texts.push((id, scale_words(unit, *from)));
        }
        Ok(())
    }

    /// Makes the writes and puts the words.
    fn finish(self) -> Result<(), Problem> {
        let Builder { doc, page, writes, texts, .. } = self;
        writes.commit(doc, page)?;
        for (id, text) in texts {
            draw::set_text(doc, page, id, &text)?;
        }
        Ok(())
    }
}

// ---- what the commands change ------------------------------------------------------------------------------------------------------

/// What a task command does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Link,
    Unlink,
    Outdent,
    Indent,
    New,
    Delete,
    ScrollToTask,
    ScrollToStart,
    ScrollToFinish,
    ScrollLeft,
    ScrollRight,
}

impl Action {
    pub const ALL: [(&'static str, Action); 11] = [
        ("link", Action::Link),
        ("unlink", Action::Unlink),
        ("outdent", Action::Outdent),
        ("indent", Action::Indent),
        ("new", Action::New),
        ("delete", Action::Delete),
        ("scroll_to_task", Action::ScrollToTask),
        ("scroll_to_start", Action::ScrollToStart),
        ("scroll_to_finish", Action::ScrollToFinish),
        ("scroll_left", Action::ScrollLeft),
        ("scroll_right", Action::ScrollRight),
    ];

    pub fn of_word(word: &str) -> Option<Action> {
        Action::ALL.iter().find(|(w, _)| *w == word).map(|(_, a)| *a)
    }
}

/// The place (from 0) of the task the shape `id` stands for: a bar's `Prop.TaskID`, a row's or a text entry's `User.Task`; `None` for the frame, a column or a scale cell.
fn task_of(doc: &Document, page: u32, id: u32) -> Option<usize> {
    let n = parts::number_of(doc, page, id, &prop("TaskID"))
        .filter(|n| *n >= 1.0)
        .or_else(|| parts::number_of(doc, page, id, &user("Task")).filter(|n| *n >= 1.0))?;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a task's number is at least 1 and held to the tasks by the caller")]
    let k = (n.round() as usize).saturating_sub(1);
    Some(k)
}

/// Moves the timescale so that it begins on `start`, keeping its length.
fn scroll(chart: &mut Chart, start: Date) -> Result<(), Problem> {
    let span = days_between(chart.options.start, chart.options.end);
    chart.options.start = start;
    chart.options.end = dates::add_days(start, span).ok_or_else(|| Problem::bad("the timescale runs past the calendar"))?;
    Ok(())
}

/// The task `k`, or a refusal.
fn task_at(chart: &Chart, k: usize) -> Result<&Task, Problem> {
    chart.tasks.get(k).ok_or_else(|| Problem::bad(format!("the chart has no task {}", k + 1)))
}

/// Changes the model as `action` asks for the tasks `tasks` (places from 0, in the order given).
pub fn apply(chart: &mut Chart, action: Action, tasks: &[usize]) -> Result<(), Problem> {
    let first = tasks.first().copied();
    let need = || first.ok_or_else(|| Problem::bad("name a task: a task bar, a row or a text entry of the chart"));
    match action {
        Action::Link => link(chart, tasks)?,
        Action::Unlink => match tasks {
            // One task named (its menu): every link of the task goes.
            [one] => chart.links.retain(|(a, b)| a != one && b != one),
            _ => chart.links.retain(|(a, b)| !(tasks.contains(a) && tasks.contains(b))),
        },
        Action::Outdent => {
            let k = need()?;
            let task = chart.tasks.get_mut(k).ok_or_else(|| Problem::bad("no such task"))?;
            task.level = task.level.saturating_sub(1).max(1);
        }
        Action::Indent => indent(chart, need()?)?,
        Action::New => {
            let at = first.map_or(chart.tasks.len(), |k| (k + 1).min(chart.tasks.len()));
            if chart.tasks.len() >= MAX_TASKS {
                return Err(Problem::bad(format!("a Gantt chart holds at most {MAX_TASKS} tasks")));
            }
            let level = first.and_then(|k| chart.tasks.get(k)).map_or(1, |t| t.level);
            let task = Task { level, ..default_task(chart.tasks.len(), chart.options.start) };
            chart.tasks.insert(at, task);
            chart.links = chart.links.iter().map(|(a, b)| (if *a >= at { a + 1 } else { *a }, if *b >= at { b + 1 } else { *b })).collect();
        }
        Action::Delete => {
            let k = need()?;
            task_at(chart, k)?;
            chart.tasks.remove(k);
            chart.links = chart
                .links
                .iter()
                .filter(|(a, b)| *a != k && *b != k)
                .map(|(a, b)| (if *a > k { a - 1 } else { *a }, if *b > k { b - 1 } else { *b }))
                .collect();
        }
        Action::ScrollToTask => {
            // From a scale cell, which names no task: the first task.
            let start = task_at(chart, first.unwrap_or(0))?.start;
            scroll(chart, start)?;
        }
        Action::ScrollToStart => {
            let start = chart.tasks.iter().map(|t| t.start).min().unwrap_or(chart.options.start);
            scroll(chart, start)?;
        }
        Action::ScrollToFinish => {
            let span = days_between(chart.options.start, chart.options.end);
            let finish = chart.tasks.iter().map(|t| t.finish).max().unwrap_or(chart.options.end);
            let start = dates::add_days(finish, 1 - span).ok_or_else(|| Problem::bad("the timescale runs past the calendar"))?;
            scroll(chart, start)?;
        }
        Action::ScrollLeft | Action::ScrollRight => {
            let unit = chart.options.primary;
            let start = if action == Action::ScrollRight {
                unit.next(unit.start_of(chart.options.start))
            } else {
                unit.start_of(chart.options.start).checked_sub(jiff::Span::new().days(1)).ok().map(|d| unit.start_of(d))
            };
            scroll(chart, start.ok_or_else(|| Problem::bad("the timescale runs past the calendar"))?)?;
        }
    }
    Ok(())
}

/// Moves `task` so that it starts the day after `finish`, keeping its length.
fn start_after(task: &mut Task, finish: Date) -> Result<(), Problem> {
    let length = days_between(task.start, task.finish);
    task.start = dates::add_days(finish, 1).ok_or_else(|| Problem::bad("the task runs past the calendar"))?;
    task.finish = dates::add_days(task.start, length).ok_or_else(|| Problem::bad("the task runs past the calendar"))?;
    Ok(())
}

/// Moves the tasks that follow `root` (finish to start, along the chart's links) where they would start before a task they follow ends, as far as the links go.
/// `held` is the task `root` has just been linked from: it is not moved, nor is anything beyond it by way of it. A link back to a task already on the path is not followed, so a
/// ring of links ends. At most [`MAX_TASKS`] tasks, each placed once.
fn push_followers(chart: &mut Chart, root: usize, held: usize) -> Result<(), Problem> {
    // The links by task, made once: what comes after each task and what each follows. A link that names no task of the chart is left out.
    let mut after: Vec<Vec<usize>> = vec![Vec::new(); chart.tasks.len()];
    let mut before: Vec<Vec<usize>> = vec![Vec::new(); chart.tasks.len()];
    for &(from, to) in &chart.links {
        if from < chart.tasks.len() && to < chart.tasks.len() {
            if let Some(list) = after.get_mut(from) {
                list.push(to);
            }
            if let Some(list) = before.get_mut(to) {
                list.push(from);
            }
        }
    }
    // The tasks after `root` in an order in which each comes after the ones it follows (a walk of the links, depth first, each task listed once all after it are).
    let mut seen = vec![false; chart.tasks.len()];
    if let Some(held) = seen.get_mut(held) {
        *held = true;
    }
    let mut order = Vec::new();
    let mut stack = vec![(root, false)];
    while let Some((task, done)) = stack.pop() {
        if done {
            order.push(task);
            continue;
        }
        match seen.get_mut(task) {
            Some(seen) if !*seen => *seen = true,
            _ => continue,
        }
        stack.push((task, true));
        let next = after.get(task).into_iter().flatten().filter(|to| !seen.get(**to).copied().unwrap_or(true));
        stack.extend(next.map(|to| (*to, false)));
    }
    let mut placed = vec![false; chart.tasks.len()];
    for &task in order.iter().rev() {
        if task != root {
            let latest = before
                .get(task)
                .into_iter()
                .flatten()
                .filter(|from| placed.get(**from).copied().unwrap_or(false))
                .filter_map(|from| chart.tasks.get(*from).map(|t| t.finish))
                .max();
            if let Some(finish) = latest
                && let Some(follower) = chart.tasks.get_mut(task)
                && follower.start <= finish
            {
                start_after(follower, finish)?;
            }
        }
        if let Some(placed) = placed.get_mut(task) {
            *placed = true;
        }
    }
    Ok(())
}

/// Links each task named to the next one named, finish to start.
fn link(chart: &mut Chart, tasks: &[usize]) -> Result<(), Problem> {
    if tasks.len() < 2 {
        return Err(Problem::bad("link at least two tasks"));
    }
    for pair in tasks.windows(2) {
        let [a, b] = [pair.first().copied().unwrap_or(0), pair.get(1).copied().unwrap_or(0)];
        if a == b {
            continue;
        }
        let finish = task_at(chart, a)?.finish;
        let later = chart.tasks.get_mut(b).ok_or_else(|| Problem::bad(format!("the chart has no task {}", b + 1)))?;
        start_after(later, finish)?;
        if !chart.links.contains(&(a, b)) {
            chart.links.push((a, b));
        }
        push_followers(chart, b, a)?;
    }
    Ok(())
}

/// Indents the task `k`: one level below the task above at the most.
fn indent(chart: &mut Chart, k: usize) -> Result<(), Problem> {
    let above = k
        .checked_sub(1)
        .and_then(|j| chart.tasks.get(j))
        .map(|t| t.level)
        .ok_or_else(|| Problem::bad("the first task cannot be indented: no task is above it"))?;
    let task = chart.tasks.get_mut(k).ok_or_else(|| Problem::bad("no such task"))?;
    if task.level > above {
        return Err(Problem::bad(format!("task {} is already one level below the task above", k + 1)));
    }
    task.level += 1;
    Ok(())
}

/// Runs the task command `action` on the chart of the shapes `ids` of `page` and builds it again. → what it made.
pub(crate) fn run(doc: &mut Document, page: u32, ids: &[u32], action: Action, today: Date, above: u32) -> Result<Made, Problem> {
    let first = *ids.first().ok_or_else(|| Problem::bad("name the shapes of a Gantt chart: `ids`"))?;
    let frame = frame_of(doc, page, first)?;
    let mut tasks = Vec::with_capacity(ids.len());
    for id in ids {
        if frame_of(doc, page, *id)? != frame {
            return Err(Problem::bad("the shapes named are parts of more than one Gantt chart"));
        }
        if let Some(k) = task_of(doc, page, *id) {
            tasks.push(k);
        }
    }
    let mut chart = read(doc, page, frame, today);
    if let Some(k) = tasks.iter().find(|k| **k >= chart.tasks.len()) {
        return Err(Problem::bad(format!("the chart has no task {}", k + 1)));
    }
    apply(&mut chart, action, &tasks)?;
    build(doc, page, frame, &chart, above)
}

/// The menu's handler for `action` on the shape `id`: Link Tasks links the task above to this one, Unlink Tasks takes this task's links away, and the rest work on this task (or on the chart
/// for a frame or a scale cell).
fn from_menu(doc: &mut Document, page: u32, id: u32, action: Action) -> Result<(), Problem> {
    let ids = match (action, task_of(doc, page, id)) {
        (Action::Link, Some(k)) => {
            let frame = frame_of(doc, page, id)?;
            let above = k.checked_sub(1).ok_or_else(|| Problem::bad("the first task has no task above it to link from"))?;
            let bar = parts::tied(doc, page, "GanttChart", frame)
                .into_iter()
                .find(|b| {
                    matches!(parts::master_id(doc, page, *b), Some("gantt.task-bar" | "gantt.milestone")) && task_of(doc, page, *b) == Some(above)
                })
                .ok_or_else(|| Problem::bad("the task above has no bar"))?;
            vec![bar, id]
        }
        _ => vec![id],
    };
    // A handler runs with no clock: a chart that holds no dates yet takes the epoch's day, which a built chart never needs.
    let today = dates::date_of(1.0).unwrap_or(Date::constant(1900, 1, 1));
    run(doc, page, &ids, action, today, 0).map(|_| ())
}

macro_rules! handler {
    ($name:ident, $word:literal, $action:expr) => {
        pub(crate) const $name: Handler = Handler {
            key: $word,
            word: $word,
            run: {
                fn run(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
                    from_menu(doc, page, id, $action)
                }
                run
            },
        };
    };
}

handler!(LINK, "gantt_link", Action::Link);
handler!(UNLINK, "gantt_unlink", Action::Unlink);
handler!(OUTDENT, "gantt_outdent", Action::Outdent);
handler!(INDENT, "gantt_indent", Action::Indent);
handler!(NEW_TASK, "gantt_new_task", Action::New);
handler!(DELETE_TASK, "gantt_delete_task", Action::Delete);
handler!(SCROLL_TO_TASK, "gantt_scroll_to_task", Action::ScrollToTask);
handler!(SCROLL_TO_START, "gantt_scroll_to_start", Action::ScrollToStart);
handler!(SCROLL_TO_FINISH, "gantt_scroll_to_finish", Action::ScrollToFinish);
handler!(SCROLL_LEFT, "gantt_scroll_left", Action::ScrollLeft);
handler!(SCROLL_RIGHT, "gantt_scroll_right", Action::ScrollRight);

/// The params of `gantt.chart` that hold what the chart of `frame` holds now: 5 tasks for a frame with no chart.
pub(crate) fn settings(doc: &Document, page: u32, frame: u32, today: Date) -> serde_json::Value {
    let held = !parts::tied(doc, page, "GanttChart", frame).is_empty();
    let chart = read(doc, page, frame, today);
    let o = &chart.options;
    let days: Vec<String> =
        dates::WEEKDAY_ITEMS.iter().zip(o.working.iter()).filter(|(_, on)| **on).map(|(day, _)| day.to_ascii_lowercase()).collect();
    serde_json::json!({
        "id": frame,
        "page": page,
        "tasks": if held { chart.tasks.len() } else { 5 },
        "start": dates::iso(o.start),
        "finish": dates::iso(o.end),
        "working_days": days,
        "day_start": o.day_start,
        "day_end": o.day_end,
        "minor": o.primary.word(),
        "major": o.secondary.word(),
        "duration": o.duration.word(),
    })
}

/// The options a call gives over the ones the chart holds (the `gantt.chart` command and the dialog): each `None` keeps the chart's.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Change {
    pub tasks: Option<usize>,
    pub start: Option<Date>,
    pub end: Option<Date>,
    pub working: Option<[bool; 7]>,
    pub day_start: Option<f64>,
    pub day_end: Option<f64>,
    pub primary: Option<Unit>,
    pub secondary: Option<Unit>,
    pub duration: Option<Unit>,
}

/// Builds the chart of the frame `frame` with the options `change` gives over what it holds: a frame with no chart yet makes the number of tasks asked (5 by default); one with a chart keeps
/// its tasks, adding default ones or taking the last ones away to make the number asked.
pub(crate) fn chart(doc: &mut Document, page: u32, frame: u32, change: &Change, today: Date, above: u32) -> Result<Made, Problem> {
    if parts::master_id(doc, page, frame) != Some("gantt.gantt-chart-frame") {
        return Err(Problem::bad(format!("shape {frame} is no Gantt Chart frame")));
    }
    let held = !parts::tied(doc, page, "GanttChart", frame).is_empty();
    let mut chart = if held { read(doc, page, frame, today) } else { new_chart(Options::defaults(today), 0)? };
    let o = &mut chart.options;
    o.start = change.start.unwrap_or(o.start);
    o.end = change.end.unwrap_or(if change.start.is_some() && !held { dates::add_days(o.start, 14).unwrap_or(o.start) } else { o.end });
    o.working = change.working.unwrap_or(o.working);
    o.day_start = change.day_start.unwrap_or(o.day_start);
    o.day_end = change.day_end.unwrap_or(o.day_end);
    o.primary = change.primary.unwrap_or(o.primary);
    o.secondary = change.secondary.unwrap_or(o.secondary);
    o.duration = change.duration.unwrap_or(o.duration);
    let want = change.tasks.unwrap_or(if held { chart.tasks.len() } else { 5 });
    if want > MAX_TASKS {
        return Err(Problem::bad(format!("a Gantt chart holds at most {MAX_TASKS} tasks, and {want} were asked")));
    }
    let start = chart.options.start;
    while chart.tasks.len() < want {
        let k = chart.tasks.len();
        chart.tasks.push(default_task(k, start));
    }
    chart.tasks.truncate(want);
    chart.links.retain(|(a, b)| *a < want && *b < want);
    build(doc, page, frame, &chart, above)
}

#[cfg(test)]
mod link_tests {
    use super::*;

    fn day(month: i8, day: i8) -> Date {
        Date::constant(2030, month, day)
    }

    fn dates(chart: &Chart) -> Vec<(Date, Date)> {
        chart.tasks.iter().map(|t| (t.start, t.finish)).collect()
    }

    /// A task that Link Tasks moves later takes the tasks that follow it with it (finish to start).
    #[test]
    fn linking_a_later_finishing_task_to_a_task_moves_the_tasks_after_it_too() {
        let mut chart = new_chart(Options::defaults(day(4, 1)), 5).unwrap();
        // A (0) then B (1) then C (2); E (4) follows B with a gap of its own; D (3) finishes on the 5th.
        apply(&mut chart, Action::Link, &[0, 1, 2]).unwrap();
        apply(&mut chart, Action::Link, &[1, 4]).unwrap();
        chart.tasks[4].start = day(4, 20);
        chart.tasks[4].finish = day(4, 21);
        chart.tasks[3].finish = day(4, 5);
        apply(&mut chart, Action::Link, &[3, 0]).unwrap();
        assert_eq!(dates(&chart)[0], (day(4, 6), day(4, 6)), "A starts the day after D");
        assert_eq!(dates(&chart)[1], (day(4, 7), day(4, 7)), "B moves with A");
        assert_eq!(dates(&chart)[2], (day(4, 8), day(4, 8)), "C moves with B");
        assert_eq!(dates(&chart)[4], (day(4, 20), day(4, 21)), "a task that starts later than its link asks stays");
    }

    /// A ring of links stops: the task a link is made from is not moved by it, and nothing loops.
    #[test]
    fn a_ring_of_links_is_not_followed_round() {
        let mut chart = new_chart(Options::defaults(day(4, 1)), 3).unwrap();
        apply(&mut chart, Action::Link, &[0, 1, 2]).unwrap();
        apply(&mut chart, Action::Link, &[2, 0]).unwrap();
        assert_eq!(dates(&chart)[2], (day(4, 3), day(4, 3)), "the task linked from stays");
        assert_eq!(dates(&chart)[0], (day(4, 4), day(4, 4)));
        assert_eq!(dates(&chart)[1], (day(4, 5), day(4, 5)), "the task after the one moved follows it");
    }
}
