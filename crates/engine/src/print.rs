//! Printing: what a print of the drawing is, planned and written as a PDF.
//!
//! The engine never reaches a printer. It works out which sheets of which paper a print takes ([`plan`]), describes them for a program
//! ([`describe`], `file.print_preview`), and writes what would be sent as a PDF with a page for each sheet ([`pdf`], `file.print`). A window
//! hands those bytes to the system's spooler, a program to a file; the plan and the bytes are the same either way, so a test of the file is a
//! test of the print. The rules are in `diacraft_render::print`.
//!
//! **What a print covers** ([`Pages`]) is the Print view's **Print What**: every page
//! that prints, the current page, the part of a page in view (**Current View**), the shapes selected on a page (**Print Selection**) or a range of
//! the pages that print (**Custom Print**). A program names it with `scope` and its own params ([`Pages::from_params`], [`Pages::params`]); the
//! window gives its page on view, its view and its selection. No command of this file opens the Print view.

use std::collections::HashSet;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use craft_i18n::{CalendarDate, DateFormat, DateLength, DateStyle, Region, TimePrecision};
use diacraft_doc::Document;
use diacraft_render::export::ExportError;
use diacraft_render::print::{PrintFields, job_of, plan_job, plan_page, plan_view};
use diacraft_render::{Renderer, WorkedCache};
use jiff::tz::TimeZone;
pub use kurbo::Rect;
use serde_json::{Map, Value, json};

use crate::error::{Result as CmdResult, bad};

pub use diacraft_pdf::{PrintOptions, Printed, TextMode};
pub use diacraft_render::print::{
    JobPlan, MAX_PAGES_PER_JOB, MAX_SHEETS_PER_JOB, MAX_SHEETS_PER_PAGE, Orientation, PagePlan, Paper, PrintColor, PrintError, Run, Sheet, paper,
    printable_pages,
};

/// What a print covers: the Print view's **Print What**.
#[derive(Clone, Debug, PartialEq)]
pub enum Pages {
    /// **Print All Pages**: every page that prints, the foreground pages, in file order, but not a page that is hidden.
    All,
    /// **Print Current Page**: this one page, whichever kind it is.
    One(u32),
    /// **Custom Print**: the pages numbered `from` to `to` among those [`Pages::All`] covers, counted from 1 (**ours**: the numbers of the pages
    /// that print, so that Custom Print from 1 to their count is Print All Pages). A number past them, or a range that runs backwards, is refused
    /// in words.
    Custom { from: u32, to: u32 },
    /// **Current View**: the part `area` of the page `page`, in its paper inches from its lower left corner (y up): what the window shows of it
    /// (`diacraft_render::print::plan_view`).
    View { page: u32, area: Rect },
    /// **Print Selection**: the shapes `shapes` of the page `page` and nothing else (no other shape, no background page), at their places on
    /// it, on the sheets of the page that what they draw reaches. A member of a group prints with its group (**ours**: the walk draws a top
    /// shape with what is in it). With no shape it is refused in words.
    Selection { page: u32, shapes: Vec<u32> },
}

/// The most shapes a print of a selection names: more than a page can hold.
pub const MAX_PRINT_SHAPES: usize = 1 << 20;

/// How far past the box of what the shapes selected draw a sheet may lie and still be printed, in paper inches: room for the line ends,
/// the shadows and a text that the box does not hold (**ours**).
const SELECTION_REACH: f64 = 0.5;

/// The original drawing's name and time. A worker keeps this snapshot even if a document is saved
/// under another name or the window has changed pages before printing finishes.
#[derive(Clone, Debug, Default)]
pub struct PrintOrigin {
    pub source: Option<PathBuf>,
    pub unix_seconds: Option<i64>,
    /// The zone the date and time fields are told in. `None` is the computer's own, asked when a field needs it (owner's ruling of 2026-12-12: the local
    /// date and time).
    pub zone: Option<TimeZone>,
    /// For a drawing with no file, the name its Save offers (`Drawing1.diacraft`), whose stem and extension `&f` and `&e` print. The window gives it;
    /// with none, `&f` is the drawing's title and `&e` empty.
    pub unsaved_name: Option<String>,
    /// The region whose formats the date and the time are written in, a BCP 47 tag (`en-US`); `None` is the system's (owner's ruling of 2026-12-12:
    /// the system's regional formats).
    pub region: Option<String>,
}

/// The forms of the fields ((f); owner's ruling of 2026-12-12): the region's short date for `&d`, its full date for `&D` and its
/// time with seconds for `&t`, as CLDR writes them; hours and minutes on the 24-hour clock for `&T` in every region.
const SHORT_DATE: DateStyle = DateStyle { date: Some(DateLength::Short), time: None };
const FULL_DATE: DateStyle = DateStyle { date: Some(DateLength::Full), time: None };
const TIME: DateStyle = DateStyle { date: None, time: Some(TimePrecision::Seconds) };
const SHORT_TIME: &str = "%H:%M";

thread_local! {
    /// The system's regional formats, read once on each thread that prints.
    static SYSTEM_FORMATS: DateFormat = DateFormat::new(&Region::system());
}

/// The moment as the regional formats take it; none for a year they cannot hold.
fn regional_time(at: &jiff::civil::DateTime) -> Option<craft_i18n::DateTime> {
    let date = CalendarDate::new(i64::from(at.year()), u8::try_from(at.month()).ok()?, u8::try_from(at.day()).ok()?)?;
    let (hour, minute, second) = (u8::try_from(at.hour()).ok()?, u8::try_from(at.minute()).ok()?, u8::try_from(at.second()).ok()?);
    Some(craft_i18n::DateTime { date, hour, minute, second })
}

/// The short date, the full date and the time with seconds of `at` in `formats`. CLDR's narrow no-break space (before AM and PM in English) is written
/// as a plain space, which every print font has.
fn regional_fields(formats: &DateFormat, at: craft_i18n::DateTime) -> [String; 3] {
    [SHORT_DATE, FULL_DATE, TIME].map(|style| formats.format(at, style).replace('\u{202f}', " "))
}

impl PrintOrigin {
    pub fn from_session(s: &crate::Session) -> Self {
        Self { source: s.path().map(Path::to_path_buf), unix_seconds: s.now(), zone: None, unsaved_name: None, region: None }
    }

    /// The moment of the print as the fields tell it.
    fn local_datetime(&self) -> Option<jiff::civil::DateTime> {
        let instant = jiff::Timestamp::from_second(self.unix_seconds?).ok()?;
        let zone = self.zone.clone().unwrap_or_else(local_zone);
        Some(zone.to_datetime(instant))
    }

    /// The timestamp as fine as the unescaped fields in the preview need it.
    pub fn preview_clock_key(&self, doc: &Document) -> Option<String> {
        let (mut uses_date, mut uses_time) = (false, false);
        for slot in doc.print_header_footer().text.into_iter().flatten() {
            let mut chars = slot.chars();
            while let Some(c) = chars.next() {
                if c == '&' {
                    match chars.next() {
                        Some('d' | 'D') => uses_date = true,
                        Some('t' | 'T') => uses_time = true,
                        _ => {}
                    }
                }
            }
        }
        let format = match (uses_date, uses_time) {
            (true, true) => "%Y-%m-%dT%H:%M:%S",
            (true, false) => "%Y-%m-%d",
            (false, true) => "%H:%M:%S",
            (false, false) => return None,
        };
        Some(self.local_datetime()?.strftime(format).to_string())
    }

    fn fields(&self, doc: &Document) -> PrintFields {
        let path = self.source.as_deref().or_else(|| self.unsaved_name.as_deref().map(Path::new));
        let safe_text = |text: &str| text.chars().take(256).filter(|c| !c.is_control()).collect::<String>();
        let file_stem = path.and_then(Path::file_stem).map(|name| safe_text(&name.to_string_lossy())).unwrap_or_else(|| safe_text(&doc.title));
        let file_extension = path.and_then(Path::extension).map(|name| format!(".{}", safe_text(&name.to_string_lossy()))).unwrap_or_default();
        let mut fields = PrintFields { file_stem, file_extension, ..PrintFields::default() };
        let Some(at) = self.local_datetime() else { return fields };
        fields.short_time = at.strftime(SHORT_TIME).to_string();
        if let Some(moment) = regional_time(&at) {
            let [short_date, long_date, time] = match &self.region {
                Some(tag) => regional_fields(&DateFormat::from_tag(tag), moment),
                None => SYSTEM_FORMATS.with(|formats| regional_fields(formats, moment)),
            };
            (fields.short_date, fields.long_date, fields.time) = (short_date, long_date, time);
        }
        fields
    }
}

/// The computer's time zone: the system's, or UTC when the system names none jiff can read.
#[cfg(not(target_arch = "wasm32"))]
fn local_zone() -> TimeZone {
    TimeZone::system()
}

/// The browser's offset from UTC now, which is the offset of the print's moment: the web build carries no zone database. UTC if the browser gives none.
#[cfg(target_arch = "wasm32")]
fn local_zone() -> TimeZone {
    // `getTimezoneOffset` is in minutes west of UTC.
    let minutes = js_sys::Date::new_0().get_timezone_offset();
    let east = -minutes * 60.0;
    if !(east.is_finite() && east.abs() <= 86_400.0) {
        return TimeZone::UTC;
    }
    // A finite value of at most a day of seconds.
    let seconds = east.round() as i32;
    jiff::tz::Offset::from_seconds(seconds).map_or(TimeZone::UTC, TimeZone::fixed)
}

pub use crate::cmd::print_snapshot;

/// Plans a print of `pages`.
pub fn plan(doc: &Document, pages: Pages) -> Result<JobPlan, PrintError> {
    plan_with_origin(doc, pages, &PrintOrigin::default())
}

/// Plans the sheets and attaches the original drawing's field values.
pub fn plan_with_origin(doc: &Document, pages: Pages, origin: &PrintOrigin) -> Result<JobPlan, PrintError> {
    let mut plan = match pages {
        Pages::All => plan_job(doc, &printable_pages(doc)),
        Pages::One(id) => plan_job(doc, &[id]),
        Pages::Custom { from, to } => {
            let all = printable_pages(doc);
            if all.is_empty() {
                return Err(PrintError::NothingToPrint);
            }
            let chosen = custom_range(from, to, all.len()).and_then(|range| all.get(range));
            plan_job(doc, chosen.ok_or(PrintError::PagesOutOfRange { from, to, count: all.len() })?)
        }
        Pages::View { page, area } => job_of(vec![plan_view(doc, page, area)?]),
        Pages::Selection { page, shapes } => plan_selection(doc, page, &shapes),
    }?;
    plan.prepare_header_footer(doc, origin.fields(doc));
    Ok(plan)
}

/// **Custom Print**'s pages `from` to `to` (counted from 1) among `count`, as indices from 0: `None` for a range that starts at 0, runs backwards
/// or goes past `count`. The window's spinners and `print.set` judge a range by it too.
pub fn custom_range(from: u32, to: u32, count: usize) -> Option<Range<usize>> {
    let (first, last) = (usize::try_from(from).ok()?, usize::try_from(to).ok()?);
    (first >= 1 && first <= last && last <= count).then(|| first - 1..last)
}

/// **Print Selection**: the page's plan, its sheets kept where the box of what the shapes draw reaches them (by [`SELECTION_REACH`]), each
/// drawing only those shapes' top shapes.
fn plan_selection(doc: &Document, page: u32, shapes: &[u32]) -> Result<JobPlan, PrintError> {
    if shapes.is_empty() {
        return Err(PrintError::NothingSelected);
    }
    let found = doc.page(page).ok_or(PrintError::NoSuchPage(page))?;
    let name = found.name.to_string();
    let wanted: HashSet<u32> = shapes.iter().copied().take(MAX_PRINT_SHAPES).collect();
    let at = crate::draw::find_named(doc, page, &wanted).map_err(|_| PrintError::NoSuchPage(page))?;
    let mut tops: Vec<u32> = Vec::with_capacity(wanted.len());
    for id in shapes.iter().take(MAX_PRINT_SHAPES) {
        let shape = at.get(id).ok_or_else(|| PrintError::NoShape { page: name.clone(), id: *id })?;
        // A member prints with the top shape it is in.
        let top = shape.path.first().and_then(|i| usize::try_from(*i).ok()).and_then(|i| found.shapes.get(i)).map(|s| s.id);
        tops.push(top.ok_or_else(|| PrintError::NoShape { page: name.clone(), id: *id })?);
    }
    tops.sort_unstable();
    tops.dedup();
    let mut plan = plan_page(doc, page)?;
    if plan.sheets.len() > 1
        && let Some(drawn) = crate::draw::drawn_extent(doc, page, &tops, crate::draw::units_per_inch(doc, page))
    {
        let reach = Rect::new(drawn.left, drawn.bottom, drawn.right, drawn.top).inflate(SELECTION_REACH, SELECTION_REACH);
        let touched: Vec<_> = plan.sheets.iter().filter(|s| s.clip_rect_in_page().overlaps(reach)).cloned().collect();
        // Shapes off every sheet print as the page does: on no fewer sheets than one.
        if !touched.is_empty() {
            plan.sheets = touched;
        }
    }
    // Each sheet draws those top shapes and nothing else (a print sheet's list, not the page's: `places_guard` lists this write).
    let list: Arc<[u32]> = Arc::from(tops);
    for sheet in &mut plan.sheets {
        sheet.shapes = Some(Arc::clone(&list));
    }
    job_of(vec![plan])
}

impl Pages {
    /// The scope that params of `file.print` and `file.print_preview` name: `scope` (`all`, `current`, `view`, `selection` or `custom`) with
    /// the params it needs (`page`; `view` as `{left, bottom, right, top}`; `shapes`; `from` and `to`) and no other. With no `scope`, `page`
    /// alone is Print Current Page and nothing is Print All Pages, as before scopes were.
    pub(crate) fn from_params(p: &Value, cmd: &str) -> CmdResult<Pages> {
        let given = |key: &str| p.get(key).is_some_and(|v| !v.is_null());
        let whole = |key: &str| -> CmdResult<Option<u32>> {
            match p.get(key) {
                None | Some(Value::Null) => Ok(None),
                Some(v) => {
                    v.as_u64().and_then(|n| u32::try_from(n).ok()).map(Some).ok_or_else(|| bad(cmd, format!("`{key}` must be a whole number")))
                }
            }
        };
        let scope = match p.get("scope") {
            None | Some(Value::Null) => None,
            Some(Value::String(s)) => Some(s.as_str()),
            Some(_) => return Err(bad(cmd, "`scope` must be all, current, view, selection or custom")),
        };
        // The params each scope takes; any other is refused, so that a mistyped scope's params are not silently left out.
        let takes: &[&str] = match scope {
            None => &["page"],
            Some("all") => &[],
            Some("current") => &["page"],
            Some("view") => &["page", "view"],
            Some("selection") => &["page", "shapes"],
            Some("custom") => &["from", "to"],
            Some(_) => return Err(bad(cmd, "`scope` must be all, current, view, selection or custom")),
        };
        for key in ["page", "view", "shapes", "from", "to"] {
            if given(key) && !takes.contains(&key) {
                let which = scope.unwrap_or("left out, which prints every page or the page named,");
                return Err(bad(cmd, format!("`{key}` is not a param of the scope {which}")));
            }
        }
        let page = |what: &str| whole("page")?.ok_or_else(|| bad(cmd, format!("{what} needs `page`, the ID of the page")));
        Ok(match scope {
            None => whole("page")?.map_or(Pages::All, Pages::One),
            Some("all") => Pages::All,
            Some("current") => Pages::One(page("the scope current")?),
            Some("custom") => match (whole("from")?, whole("to")?) {
                (Some(from), Some(to)) => Pages::Custom { from, to },
                _ => return Err(bad(cmd, "the scope custom needs `from` and `to`, the first and the last page to print, counted from 1")),
            },
            Some("view") => {
                let page = page("the scope view")?;
                let Some(Value::Object(view)) = p.get("view") else {
                    return Err(bad(cmd, "the scope view needs `view`, the part in view as {left, bottom, right, top} in inches"));
                };
                let side = |key: &str| {
                    view.get(key)
                        .and_then(Value::as_f64)
                        .filter(|n| n.is_finite())
                        .ok_or_else(|| bad(cmd, format!("`view` must hold `{key}`, a number of inches from the page's lower left corner")))
                };
                if let Some(other) = view.keys().find(|k| !["left", "bottom", "right", "top"].contains(&k.as_str())) {
                    return Err(bad(cmd, format!("`view` holds left, bottom, right and top, and not `{}`", crate::shown(other, 32))));
                }
                Pages::View { page, area: Rect::new(side("left")?, side("bottom")?, side("right")?, side("top")?) }
            }
            Some(_) => {
                let page = page("the scope selection")?;
                let Some(Value::Array(items)) = p.get("shapes") else {
                    return Err(bad(cmd, "the scope selection needs `shapes`, the IDs of the shapes to print"));
                };
                if items.len() > MAX_PRINT_SHAPES {
                    return Err(bad(cmd, format!("`shapes` holds at most {MAX_PRINT_SHAPES} IDs")));
                }
                let shapes = items
                    .iter()
                    .map(|v| {
                        v.as_u64().and_then(|n| u32::try_from(n).ok()).ok_or_else(|| bad(cmd, "`shapes` must be whole numbers, the IDs of shapes"))
                    })
                    .collect::<CmdResult<Vec<u32>>>()?;
                Pages::Selection { page, shapes }
            }
        })
    }

    /// The params of `file.print` and `file.print_preview` that name this scope: what [`Pages::from_params`] reads back.
    pub fn params(&self) -> Map<String, Value> {
        let mut map = Map::new();
        match self {
            Pages::All => {
                map.insert("scope".to_owned(), json!("all"));
            }
            Pages::One(page) => {
                map.insert("scope".to_owned(), json!("current"));
                map.insert("page".to_owned(), json!(page));
            }
            Pages::Custom { from, to } => {
                map.insert("scope".to_owned(), json!("custom"));
                map.insert("from".to_owned(), json!(from));
                map.insert("to".to_owned(), json!(to));
            }
            Pages::View { page, area } => {
                map.insert("scope".to_owned(), json!("view"));
                map.insert("page".to_owned(), json!(page));
                map.insert("view".to_owned(), area_json(*area));
            }
            Pages::Selection { page, shapes } => {
                map.insert("scope".to_owned(), json!("selection"));
                map.insert("page".to_owned(), json!(page));
                map.insert("shapes".to_owned(), json!(shapes));
            }
        }
        map
    }

    /// The word of the scope, as `scope` and the Print view's state give it.
    pub fn word(&self) -> &'static str {
        match self {
            Pages::All => "all",
            Pages::One(_) => "current",
            Pages::Custom { .. } => "custom",
            Pages::View { .. } => "view",
            Pages::Selection { .. } => "selection",
        }
    }
}

/// A part of a page as JSON: `{left, bottom, right, top}`, inches from the page's lower left corner.
pub fn area_json(area: Rect) -> Value {
    json!({ "left": area.x0, "bottom": area.y0, "right": area.x1, "top": area.y1 })
}

/// Writes the sheets `range` of `plan` (numbers from 0) as a PDF, drawn with `renderer`, which holds the fonts the text is laid out in. A
/// range past the plan's sheets is cut to them. **The sheets are drawn from one value of the document, with one cache** of what they work out for the cells that hold a formula and
/// no saved value ([`with_worked_cache`]): a page that takes twenty sheets works each of its cells out once and spends the document's steps in all, where a frame for
/// each sheet worked a cell that two sheets draw out twice and spent the steps of a frame twenty times. (A one-page export draws one frame, so its frame's steps are its whole
/// budget, and it keeps no cache.)
pub fn pdf(renderer: &mut Renderer, doc: &Document, plan: &JobPlan, range: Range<usize>, options: &PrintOptions) -> Result<Printed, ExportError> {
    let sheets: Vec<Sheet> = plan.sheets().skip(range.start).take(range.end.saturating_sub(range.start)).map(|(_, s)| s.clone()).collect();
    with_worked_cache(renderer, doc, |renderer, shared| diacraft_pdf::export_sheets(renderer, shared, &sheets, options))
}

/// Runs `draw` with the renderer keeping the answers of the cells that hold a formula and no saved value for the document it is given, which is **the document as one value held
/// by an `Arc`** (a [`WorkedCache`] is for the very document it holds, and a frame uses it only for that one): the copy of `doc` is the document's chunks shared by reference, which is
/// cheap, and the renderer's own cache is put back when `draw` ends.
fn with_worked_cache<R>(renderer: &mut Renderer, doc: &Document, draw: impl FnOnce(&mut Renderer, &Document) -> R) -> R {
    let shared = Arc::new(doc.clone());
    let kept = renderer.worked_cache().cloned();
    renderer.set_worked_cache(Some(WorkedCache::new(Arc::clone(&shared))));
    let out = draw(renderer, &shared);
    renderer.set_worked_cache(kept);
    out
}

/// What to tell a person of a print that failed: the words of the failure, without the export's "too large to export:" in front of a print's.
pub fn failure_words(error: &ExportError) -> String {
    match error {
        ExportError::TooLarge(what) => format!("this print is too large: {what}"),
        other => other.to_string(),
    }
}

/// The plan as JSON, for `file.print_preview` and for the reply of `file.print`: for each page its paper, orientation, scale and tiles, and
/// the runs of sheets that take the same paper (what a print to one printer sends as one job).
pub fn describe(plan: &JobPlan) -> Value {
    let pages: Vec<Value> = plan
        .pages
        .iter()
        .map(|p| {
            let sheets: Vec<Value> = p.sheets.iter().map(|s| json!({ "number": s.number, "column": s.col, "row": s.row })).collect();
            let mut page = json!({
                "page": { "id": p.page, "name": p.name },
                "paper": { "kind": p.paper.kind, "name": p.paper.name, "known": p.paper_known, "width": p.paper.width, "height": p.paper.height },
                "orientation": p.orientation.name(),
                "sheet": { "width": p.sheet_size.0, "height": p.sheet_size.1 },
                "printable": {
                    "left": p.setup.left, "top": p.setup.top, "width": p.printable_size.0, "height": p.printable_size.1,
                },
                "page_size": { "width": p.page_size.0, "height": p.page_size.1 },
                "scale": p.scale,
                "across": p.across,
                "down": p.down,
                "sheets": sheets,
            });
            // What a print of a part or of a selection keeps of the page.
            if let Some(map) = page.as_object_mut() {
                if let Some(area) = p.area {
                    map.insert("area".to_owned(), area_json(area));
                }
                if let Some(shapes) = p.sheets.first().and_then(|s| s.shapes.as_ref()) {
                    map.insert("shapes".to_owned(), json!(shapes.as_ref()));
                }
            }
            page
        })
        .collect();
    let jobs: Vec<Value> =
        plan.runs().iter().map(|r| json!({ "first": r.first, "sheets": r.count, "paper": { "width": r.paper.0, "height": r.paper.1 } })).collect();
    json!({ "sheet_count": plan.sheet_count(), "pages": pages, "jobs": jobs })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    /// 1 July 2009 at 23:30 UTC: a day whose date is a single digit, on which most zones are not at UTC's date or hour.
    fn a_summer_night() -> i64 {
        "2009-07-01T23:30:00Z".parse::<jiff::Timestamp>().unwrap().as_second()
    }

    /// A print told in the United States' formats.
    fn us(origin: PrintOrigin) -> PrintOrigin {
        PrintOrigin { region: Some("en-US".to_owned()), ..origin }
    }

    /// Owner's rulings of 2026-12-12: the date and time fields are the computer's local date and time, written in the region's formats: in the United
    /// States the short date `7/1/09`, the full date `Wednesday, July 1, 2009` (no zero before the day) and the time with seconds `11:30:00 PM`.
    #[test]
    fn the_date_and_time_fields_are_the_computers_local_ones_in_the_regions_formats() {
        let at = a_summer_night();
        let fields = us(PrintOrigin { unix_seconds: Some(at), ..PrintOrigin::default() }).fields(&Document::new_blank());
        let local = TimeZone::system().to_datetime(jiff::Timestamp::from_second(at).unwrap());
        let short = format!("{}/{}/{:02}", local.month(), local.day(), local.year() % 100);
        assert_eq!(fields.short_date, short);
        assert_eq!(fields.long_date, local.strftime("%A, %B %-d, %Y").to_string());
        assert_eq!(fields.time, local.strftime("%-I:%M:%S %p").to_string());
        assert_eq!(fields.short_time, local.strftime("%H:%M").to_string());
    }

    #[test]
    fn the_fields_are_told_in_the_zone_the_print_names() {
        let doc = Document::new_blank();
        let told = |hours: i8| {
            let zone = TimeZone::fixed(jiff::tz::Offset::from_hours(hours).unwrap());
            let fields = us(PrintOrigin { unix_seconds: Some(a_summer_night()), zone: Some(zone), ..PrintOrigin::default() }).fields(&doc);
            (fields.short_date, fields.long_date, fields.time)
        };
        let owned = |a: &str, b: &str, c: &str| (a.to_owned(), b.to_owned(), c.to_owned());
        assert_eq!(told(0), owned("7/1/09", "Wednesday, July 1, 2009", "11:30:00 PM"));
        assert_eq!(told(-5), owned("7/1/09", "Wednesday, July 1, 2009", "6:30:00 PM"));
        assert_eq!(told(3), owned("7/2/09", "Thursday, July 2, 2009", "2:30:00 AM"));
        // No time, no date: a print with no clock fills only the names.
        let fields = PrintOrigin::default().fields(&doc);
        assert!(fields.short_date.is_empty() && fields.long_date.is_empty() && fields.time.is_empty());
    }

    /// F: `&t` prints the time with seconds and `&T` hours and minutes, both on the 24-hour clock (owner's ruling of 2026-12-12).
    #[test]
    fn the_time_has_seconds_and_the_short_time_hours_and_minutes() {
        let zone = TimeZone::fixed(jiff::tz::Offset::from_hours(0).unwrap());
        let fields =
            us(PrintOrigin { unix_seconds: Some(a_summer_night()), zone: Some(zone), ..PrintOrigin::default() }).fields(&Document::new_blank());
        assert_eq!((fields.time.as_str(), fields.short_time.as_str()), ("11:30:00 PM", "23:30"));
    }

    /// The formats follow the region: German writes its own month and day names and a 24-hour clock, Japanese its own date order; `&T` is hours and
    /// minutes on the 24-hour clock in every region. The space CLDR puts before AM or PM (U+202F) is written as a plain space, which every print font has.
    #[test]
    fn the_date_and_time_follow_the_regions_formats() {
        let zone = TimeZone::fixed(jiff::tz::Offset::from_hours(0).unwrap());
        let told = |tag: &str| {
            let origin = PrintOrigin {
                unix_seconds: Some(a_summer_night()),
                zone: Some(zone.clone()),
                region: Some(tag.to_owned()),
                ..PrintOrigin::default()
            };
            origin.fields(&Document::new_blank())
        };
        let german = told("de-DE");
        assert!(
            german.long_date.contains("Mittwoch") && german.long_date.contains("Juli") && german.long_date.contains("2009"),
            "{}",
            german.long_date
        );
        assert!(german.short_date.contains("07") && german.short_date.contains("09"), "{}", german.short_date);
        assert_eq!((german.time.as_str(), german.short_time.as_str()), ("23:30:00", "23:30"));
        let japanese = told("ja-JP");
        assert!(japanese.long_date.contains("2009年7月1日") && japanese.long_date.contains("水曜日"), "{}", japanese.long_date);
        assert!(japanese.short_date.starts_with("2009/"), "{}", japanese.short_date);
        assert_eq!(japanese.short_time, "23:30");
        let american = told("en-US");
        assert!(!american.time.contains('\u{202f}') && american.time.ends_with(" PM"), "{:?}", american.time);
    }

    /// F: `&f` and `&e` of a drawing never saved print the name the window gives it and the extension its Save offers first: the name Save
    /// offers, which the window gives the print. A file's own name comes first; with neither, the drawing's title and no extension.
    #[test]
    fn an_unsaved_drawing_prints_the_name_its_save_offers() {
        let doc = Document::new_blank();
        let named = |source: Option<&str>, unsaved: Option<&str>| {
            let origin = PrintOrigin { source: source.map(PathBuf::from), unsaved_name: unsaved.map(str::to_owned), ..PrintOrigin::default() };
            let fields = origin.fields(&doc);
            (fields.file_stem, fields.file_extension)
        };
        let pair = |stem: &str, extension: &str| (stem.to_owned(), extension.to_owned());
        assert_eq!(named(None, Some("Drawing3.diacraft")), pair("Drawing3", ".diacraft"));
        assert_eq!(named(None, Some("plan.v2.drawio")), pair("plan.v2", ".drawio"));
        assert_eq!(named(Some("/notes/field.vsdx"), Some("Drawing3.diacraft")), pair("field", ".vsdx"));
        assert_eq!(named(None, None), pair(&doc.title, ""));
    }

    #[test]
    fn the_sheets_of_a_print_are_drawn_with_a_cache_for_the_document_drawn_and_the_renderers_own_is_put_back() {
        let doc = Document::new_blank();
        let mut renderer = Renderer::new();
        assert!(renderer.worked_cache().is_none());
        let own = WorkedCache::new(Arc::new(doc.clone()));
        renderer.set_worked_cache(Some(Arc::clone(&own)));
        let seen = with_worked_cache(&mut renderer, &doc, |renderer, shared| {
            let cache = renderer.worked_cache().cloned().expect("a cache while the sheets are drawn");
            (cache.is_for(shared), cache.is_for(&doc), Arc::ptr_eq(&cache, &own))
        });
        assert_eq!(seen, (true, false, false), "a cache for the value the sheets are drawn from, and no other");
        assert!(renderer.worked_cache().is_some_and(|c| Arc::ptr_eq(c, &own)), "the renderer's own cache is back");
        let mut bare = Renderer::new();
        with_worked_cache(&mut bare, &doc, |_, _| ());
        assert!(bare.worked_cache().is_none(), "and a renderer that had none has none");
    }
}
