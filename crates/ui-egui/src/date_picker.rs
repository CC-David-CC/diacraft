//! The date picker of the Shape Data window: the button `...` beside a date value that has the
//! keyboard, and the calendar it opens.
//!
//! **The calendar** shows, top to bottom, the month and year with **Previous Month** and **Next Month**, seven weekday headers, 42 days (six whole weeks, from the first day of the week on
//! or before the month's 1st) and **Today**. The weeks begin on the day of the system's region (`lang::first_weekday`), read as the calendar opens. Every date it names is in words,
//! so that a system that writes the day first cannot read one as the other: the heading is `March 2026`, and a day's name and tip are `Thursday, March 12, 2026`.
//!
//! **A pick** writes that day with the time of day the value held (midnight for a field with none) as one `shapedata.set`, which is one undo step, and closes the calendar. **Today** does
//! the same for today's date in the machine's own time zone. Escape and a click outside close the calendar and write nothing. A day before 30 December 1899, the first the date serial
//! holds, is greyed. What a pick writes is the project's rule until the reference application's own pick has been read.
//!
//! Choices no specification settles (ours): Previous Month stops at December 1899, as no earlier month has a day to pick, and Next Month at December 9999, the last month a date holds.

use egui::{Align, Align2, CornerRadius, Id, Layout, Response, RichText, Sense, Stroke, StrokeKind, Ui, Vec2, pos2, vec2};
use jiff::Span;
use jiff::civil::{Date, DateTime, Time, Weekday};
use serde_json::json;

use diacraft_engine::doc::lang;
use diacraft_units::Unit;

use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::theme::{self, Tokens, size};

/// The room a date's box leaves at its right for the button, in points: the button and the space before it.
pub(crate) const BUTTON_ROOM: f32 = 32.0;
const BUTTON: Vec2 = vec2(24.0, 20.0);
/// A day of the grid, in points.
const CELL: Vec2 = vec2(30.0, 24.0);
const WEEK: usize = 7;
/// Six whole weeks.
const DAYS: usize = 6 * WEEK;

/// The first day the date serial holds, day 0: no day before it can be picked.
const FIRST_DAY: Date = Date::constant(1899, 12, 30);
/// The 1st of the first and of the last month the calendar shows.
const FIRST_MONTH: Date = Date::constant(1899, 12, 1);
const LAST_MONTH: Date = Date::constant(9999, 12, 1);

/// The headers of the weekdays and their whole names, from Monday.
const WEEKDAYS: [(&str, &str); WEEK] =
    [("Mo", "Monday"), ("Tu", "Tuesday"), ("We", "Wednesday"), ("Th", "Thursday"), ("Fr", "Friday"), ("Sa", "Saturday"), ("Su", "Sunday")];

/// The date field a picker is for.
pub(crate) struct DateValue<'a> {
    pub page: u32,
    pub id: u32,
    pub row: &'a str,
    /// The name of its box in `ui.elements` (`pane.data.<row>`).
    pub name: &'a str,
    /// Its `Value` cell's text and unit.
    pub value: &'a str,
    pub unit: Option<&'a str>,
}

/// What the pane keeps for the picker.
#[derive(Default)]
pub(crate) struct PickerState {
    /// The date value that has, or has just had, the keyboard (its page, shape and row): its button is drawn.
    armed: Option<(u32, u32, String)>,
    /// The calendar that is open.
    open: Option<Calendar>,
}

/// What an open calendar shows.
#[derive(Clone, Copy)]
struct Calendar {
    /// The 1st of the month on view.
    month: Date,
    week_start: Weekday,
}

/// What a date field's value holds, as the calendar reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Held {
    /// The 1st of the month the calendar opens at.
    month: Date,
    /// The day the value is; `None` for a date never set and for a value that is no date.
    day: Option<Date>,
    /// The time of day a pick keeps: the value's, midnight where it has none.
    time: Time,
}

impl Held {
    const NOTHING: Held = Held { month: FIRST_MONTH, day: None, time: Time::midnight() };
}

/// Reads a date field's `Value` cell: its text `value` and its `unit`. A date never set (a plain 0) opens December 1899. A value before day 0 opens it too, and one past the
/// end of 9999 opens December 9999: the month of the nearest day the calendar holds.
fn held(value: &str, unit: Option<&str>) -> Held {
    let unit = unit.map(str::trim).filter(|u| !u.is_empty());
    if unit.is_none() && diacraft_calc::parse_decimal(value.trim()) == Some(0.0) {
        return Held::NOTHING;
    }
    let diacraft_calc::Value::Number(quantity) = diacraft_calc::decode(value, unit.or(Some("DATE")), None) else { return Held::NOTHING };
    if quantity.unit != Unit::Date {
        return Held::NOTHING;
    }
    let serial = quantity.stored;
    match diacraft_calc::serial_to_iso(serial).and_then(|iso| DateTime::strptime("%Y-%m-%dT%H:%M:%S", iso).ok()) {
        Some(when) => Held { month: when.date().max(FIRST_DAY).first_of_month(), day: Some(when.date()), time: when.time() },
        None => Held { month: if serial > 0.0 { LAST_MONTH } else { FIRST_MONTH }, ..Held::NOTHING },
    }
}

/// The days of the grid for the month that begins on `month`: six whole weeks from the day `week_start` on or before it. A day past the end of 9999 is `None`.
fn grid(month: Date, week_start: Weekday) -> [Option<Date>; DAYS] {
    let before = i64::from(month.weekday().since(week_start));
    let first = Span::new().try_days(before).ok().and_then(|span| month.checked_sub(span).ok());
    std::array::from_fn(|n| {
        let span = Span::new().try_days(i64::try_from(n).ok()?).ok()?;
        first?.checked_add(span).ok()
    })
}

/// The month before `month`, if the calendar shows it.
fn month_before(month: Date) -> Option<Date> {
    if month <= FIRST_MONTH {
        return None;
    }
    month.checked_sub(Span::new().months(1)).ok()
}

/// The month after `month`, if the calendar shows it.
fn month_after(month: Date) -> Option<Date> {
    if month >= LAST_MONTH {
        return None;
    }
    month.checked_add(Span::new().months(1)).ok()
}

/// `date` written by `format`.
fn written(format: &str, date: Date) -> String {
    jiff::fmt::strtime::format(format, date).unwrap_or_else(|_| date.to_string())
}

/// `March 2026`.
fn month_words(month: Date) -> String {
    written("%B %Y", month)
}

/// `Thursday, March 12, 2026`.
fn day_words(day: Date) -> String {
    written("%A, %B %-d, %Y", day)
}

/// The header and the whole name of the weekday in column `column` of weeks that begin on `week_start`.
fn weekday_column(week_start: Weekday, column: usize) -> (&'static str, &'static str) {
    let from_monday = usize::try_from(week_start.to_monday_zero_offset()).unwrap_or(0);
    WEEKDAYS.get((from_monday + column % WEEK) % WEEK).copied().unwrap_or(("", ""))
}

fn weekday_of(day: lang::Weekday) -> Weekday {
    match day {
        lang::Weekday::Monday => Weekday::Monday,
        lang::Weekday::Tuesday => Weekday::Tuesday,
        lang::Weekday::Wednesday => Weekday::Wednesday,
        lang::Weekday::Thursday => Weekday::Thursday,
        lang::Weekday::Friday => Weekday::Friday,
        lang::Weekday::Saturday => Weekday::Saturday,
        lang::Weekday::Sunday => Weekday::Sunday,
    }
}

/// The value a pick writes: `day` at `time`, in the form a date's cell holds (`2026-03-12T14:30:00`), in which no day can be read as a month.
fn picked_value(day: Date, time: Time) -> Option<String> {
    jiff::fmt::strtime::format("%Y-%m-%dT%H:%M:%S", day.to_datetime(time)).ok()
}

impl DiacraftApp {
    /// The day a week begins on in the system's region.
    fn week_start(&self) -> Weekday {
        let tag = self.date_locale.date_tag().and_then(|text| lang::parse(&text).ok());
        weekday_of(lang::first_weekday(tag.as_ref()))
    }

    /// Today's date: the session's clock in the machine's own time zone, which is UTC where the system gives none.
    fn today_here(&self) -> Option<Date> {
        let now = jiff::Timestamp::from_second(self.session.now()?).ok()?;
        Some(self.time_zone().to_datetime(now).date())
    }

    /// The button beside the box of the date field `field`, drawn in the box's row while the value has the keyboard or the calendar is open, and the calendar. `value_box` is the box.
    pub(crate) fn date_picker_button(&mut self, ui: &mut Ui, t: &Tokens, field: DateValue<'_>, value_box: &Response, enabled: bool) {
        let popup = Id::unique(("shape_data_date_picker", field.page, field.id, field.row));
        let key = (field.page, field.id, field.row.to_owned());
        if value_box.has_focus() {
            self.ui.panes.data.picker.armed = Some(key.clone());
        }
        let open = egui::Popup::is_id_open(ui.ctx(), popup);
        if !open && self.ui.panes.data.picker.armed.as_ref() != Some(&key) {
            return;
        }
        let button = ui.add_enabled(enabled, egui::Button::new(RichText::new("...").font(theme::font(size::LABEL))).min_size(BUTTON));
        crate::widgets::name_button(&button, enabled, "Pick a date");
        self.note(format!("{}.pick", field.name), button.rect, enabled);
        let button = button.screen_tip("Pick a date");
        let held = held(field.value, field.unit);
        if button.clicked() && !open {
            self.ui.panes.data.picker.open = Some(Calendar { month: held.month, week_start: self.week_start() });
        }
        let mut picked = None;
        egui::Popup::from_toggle_button_response(&button)
            .id(popup)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| picked = self.calendar(ui, t, held.day));
        if let Some(day) = picked {
            egui::Popup::close_id(ui.ctx(), popup);
            self.pick_date(&field, day, held.time);
        }
        // The button goes once the value has let go of the keyboard and nothing holds the button: not its calendar, and not the pointer, whose press on it is a frame before the click.
        let held_on = egui::Popup::is_id_open(ui.ctx(), popup)
            || value_box.has_focus()
            || button.has_focus()
            || button.clicked()
            || ui.input(|i| i.pointer.any_down());
        if !held_on && self.ui.panes.data.picker.armed.as_ref() == Some(&key) {
            self.ui.panes.data.picker.armed = None;
        }
    }

    /// What is in the calendar. Gives the day picked, when a day or Today was clicked. `chosen` is the day the value holds.
    fn calendar(&mut self, ui: &mut Ui, t: &Tokens, chosen: Option<Date>) -> Option<Date> {
        let shown = self.ui.panes.data.picker.open?;
        let today = self.today_here();
        ui.spacing_mut().item_spacing = vec2(0.0, 2.0);
        ui.set_width(CELL.x * WEEK as f32);
        let turn = self.calendar_heading(ui, t, shown.month);
        self.weekday_headers(ui, t, shown.week_start);
        let day = self.calendar_days(ui, t, shown, chosen, today);
        let todays = self.today_button(ui, today);
        let picked = day.or(todays);
        if let Some(month) = turn
            && let Some(open) = self.ui.panes.data.picker.open.as_mut()
        {
            open.month = month;
            ui.ctx().request_repaint();
        }
        picked
    }

    /// The month and year, with Previous Month and Next Month at the right. Gives the month to turn to, when one of the two was clicked.
    fn calendar_heading(&mut self, ui: &mut Ui, t: &Tokens, month: Date) -> Option<Date> {
        let mut turn = None;
        ui.horizontal(|ui| {
            let heading = month_words(month);
            self.note_shown("datepicker.month", &heading);
            ui.label(RichText::new(heading).font(theme::font_strong(size::LABEL)).color(t.text));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                // From the right: Next Month, then Previous Month at its left.
                let after = month_after(month);
                if self.month_button(ui, t, "datepicker.next", "Next Month", 1.0, after.is_some()) {
                    turn = after;
                }
                let before = month_before(month);
                if self.month_button(ui, t, "datepicker.prev", "Previous Month", -1.0, before.is_some()) {
                    turn = before;
                }
            });
        });
        turn
    }

    /// The seven weekday headers of weeks that begin on `week_start`.
    fn weekday_headers(&mut self, ui: &mut Ui, t: &Tokens, week_start: Weekday) {
        ui.horizontal(|ui| {
            for column in 0..WEEK {
                let (header, name) = weekday_column(week_start, column);
                self.note_shown(&format!("datepicker.weekday.{column}"), header);
                let (rect, response) = ui.allocate_exact_size(vec2(CELL.x, 18.0), Sense::hover());
                response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, name));
                ui.painter().text(rect.center(), Align2::CENTER_CENTER, header, theme::font(size::LABEL - 1.0), t.text_dim);
            }
        });
    }

    /// The six weeks of days. Gives the day clicked.
    fn calendar_days(&mut self, ui: &mut Ui, t: &Tokens, shown: Calendar, chosen: Option<Date>, today: Option<Date>) -> Option<Date> {
        let mut picked = None;
        for (week, days) in grid(shown.month, shown.week_start).chunks(WEEK).enumerate() {
            ui.horizontal(|ui| {
                for (column, day) in days.iter().enumerate() {
                    if self.day_cell(ui, t, week * WEEK + column, *day, shown.month, chosen, today) {
                        picked = *day;
                    }
                }
            });
        }
        picked
    }

    /// The **Today** button. Gives today's date when it was clicked.
    fn today_button(&mut self, ui: &mut Ui, today: Option<Date>) -> Option<Date> {
        ui.add_space(4.0);
        let today = today.filter(|day| *day >= FIRST_DAY);
        let can = today.is_some();
        let button =
            ui.add_enabled(can, egui::Button::new(RichText::new("Today").font(theme::font(size::LABEL))).min_size(vec2(ui.available_width(), 22.0)));
        crate::widgets::name_button(&button, can, "Today");
        self.note("datepicker.today", button.rect, can);
        let day = today?;
        button.screen_tip(day_words(day)).clicked().then_some(day)
    }

    /// **Previous Month** or **Next Month**: an arrow pointing the way `to` says (-1 left, 1 right).
    fn month_button(&mut self, ui: &mut Ui, t: &Tokens, element: &str, label: &str, to: f32, enabled: bool) -> bool {
        let (rect, response) = ui.allocate_exact_size(vec2(22.0, 20.0), if enabled { Sense::click() } else { Sense::hover() });
        crate::widgets::name_button(&response, enabled, label);
        crate::widgets::paint_button_bg(ui, rect, &response, enabled, false, t, 4);
        let (c, ink) = (rect.center(), Stroke::new(1.5, crate::widgets::label_colour(t, enabled)));
        let tip = pos2(c.x + 2.5 * to, c.y);
        for end in [pos2(c.x - 2.0 * to, c.y - 4.5), pos2(c.x - 2.0 * to, c.y + 4.5)] {
            ui.painter().line_segment([end, tip], ink);
        }
        self.note(element, rect, enabled);
        response.screen_tip(label).clicked() && enabled
    }

    /// Day `n` of the grid. Gives whether it was clicked and can be picked.
    #[allow(clippy::too_many_arguments)]
    fn day_cell(&mut self, ui: &mut Ui, t: &Tokens, n: usize, day: Option<Date>, month: Date, chosen: Option<Date>, today: Option<Date>) -> bool {
        let live = day.is_some_and(|day| day >= FIRST_DAY);
        let (rect, response) = ui.allocate_exact_size(CELL, if live { Sense::click() } else { Sense::hover() });
        let Some(day) = day else { return false };
        let words = day_words(day);
        let selected = chosen == Some(day);
        crate::widgets::name_toggle(&response, live, selected, &words);
        crate::widgets::paint_button_bg(ui, rect, &response, live, selected, t, 3);
        if today == Some(day) && !selected {
            ui.painter().rect_stroke(rect.shrink(1.0), CornerRadius::same(3), Stroke::new(1.0, t.accent), StrokeKind::Inside);
        }
        let ink = if !live {
            t.text_disabled
        } else if day.first_of_month() != month {
            t.text_dim
        } else {
            t.text
        };
        ui.painter().text(rect.center(), Align2::CENTER_CENTER, day.day().to_string(), theme::font(size::LABEL), ink);
        self.note(format!("datepicker.day.{n}"), rect, live);
        response.screen_tip(words).clicked() && live
    }

    /// Writes `day` at `time` into the field: one `shapedata.set`, one undo step. A refusal is said under the field, as for a value typed in it.
    fn pick_date(&mut self, field: &DateValue<'_>, day: Date, time: Time) {
        let Some(value) = picked_value(day, time) else { return };
        match self.execute("shapedata.set", &json!({"id": field.id, "page": field.page, "row": field.row, "value": value})) {
            Ok(_) => self.field_accepted(),
            Err(e) => self.field_refused(field.name, crate::shape_data::words(&e), field.page, &[field.id]),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(y: i16, m: i8, d: i8) -> Date {
        Date::constant(y, m, d)
    }

    /// The calendar opens at the month of the value, with the day it holds and the time a pick keeps.
    #[test]
    fn a_value_opens_its_month_and_keeps_its_time() {
        assert_eq!(
            held("2026-11-29T00:00:00", Some("DATE")),
            Held { month: date(2026, 11, 1), day: Some(date(2026, 11, 29)), time: Time::midnight() }
        );
        assert_eq!(held("2026-03-10T14:30:00", Some("DATE")).time, Time::constant(14, 30, 0, 0));
        // A time of day alone is day 0.
        let time_alone = held("1899-12-30T08:00:00", Some("DATE"));
        assert_eq!((time_alone.month, time_alone.day), (FIRST_MONTH, Some(FIRST_DAY)));
        // A number with the unit of a date, as a file may hold it: 1.5 is noon on 31 December 1899.
        assert_eq!(held("1.5", Some("DATE")), Held { month: FIRST_MONTH, day: Some(date(1899, 12, 31)), time: Time::constant(12, 0, 0, 0) });
    }

    /// A date never set, a value that is no date, and a value outside what the calendar holds.
    #[test]
    fn what_is_no_day_the_calendar_holds_opens_its_nearest_month() {
        assert_eq!(held("0", None), Held::NOTHING);
        assert_eq!(held("0", Some("")), Held::NOTHING);
        assert_eq!(held("", None), Held::NOTHING);
        assert_eq!(held("next week", Some("DATE")), Held::NOTHING);
        assert_eq!(held("next week", Some("STR")), Held::NOTHING);
        // Before day 0.
        let before = held("-400", Some("DATE"));
        assert_eq!((before.month, before.day), (FIRST_MONTH, Some(date(1898, 11, 25))));
        // Past the end of 9999, and past what jiff holds the other way.
        assert_eq!(held("3000000", Some("DATE")).month, LAST_MONTH);
        assert_eq!(held("1e300", Some("DATE")).month, LAST_MONTH);
        assert_eq!(held("-1e300", Some("DATE")).month, FIRST_MONTH);
    }

    /// 42 days, six whole weeks from the first day of the week on or before the 1st.
    #[test]
    fn the_grid_is_six_weeks_from_the_first_day_of_the_week() {
        let sunday = grid(date(2026, 3, 1), Weekday::Sunday);
        assert_eq!((sunday[0], sunday[41]), (Some(date(2026, 3, 1)), Some(date(2026, 4, 11))));
        let monday = grid(date(2026, 3, 1), Weekday::Monday);
        assert_eq!((monday[0], monday[41]), (Some(date(2026, 2, 23)), Some(date(2026, 4, 5))));
        let saturday = grid(date(2026, 3, 1), Weekday::Saturday);
        assert_eq!(saturday[0], Some(date(2026, 2, 28)));
        for start in [Weekday::Monday, Weekday::Wednesday, Weekday::Sunday] {
            for month in [FIRST_MONTH, date(2000, 2, 1), date(2026, 11, 1)] {
                let days = grid(month, start);
                assert_eq!(days.len(), 42);
                assert_eq!(days[0].map(|d| d.weekday()), Some(start));
                assert!(days[0].is_some_and(|d| d <= month), "the grid starts on or before the 1st");
                assert!(days.windows(2).all(|w| w[0].and_then(|d| d.tomorrow().ok()) == w[1]), "one day after the other");
            }
        }
        // The last month a date holds has days past the end of it, which are no dates.
        let last = grid(LAST_MONTH, Weekday::Monday);
        assert_eq!(last.iter().flatten().last(), Some(&date(9999, 12, 31)));
        assert!(last[41].is_none());
    }

    #[test]
    fn the_calendar_goes_from_december_1899_to_december_9999() {
        assert_eq!(month_before(FIRST_MONTH), None);
        assert_eq!(month_before(date(1900, 1, 1)), Some(FIRST_MONTH));
        assert_eq!(month_after(LAST_MONTH), None);
        assert_eq!(month_after(date(2026, 12, 1)), Some(date(2027, 1, 1)));
        assert_eq!(month_before(date(2027, 1, 1)), Some(date(2026, 12, 1)));
    }

    /// Dates are said in words, and the headers follow the first day of the week.
    #[test]
    fn dates_are_in_words_and_the_headers_start_on_the_first_day() {
        assert_eq!(month_words(date(2026, 3, 1)), "March 2026");
        assert_eq!(day_words(date(2026, 3, 12)), "Thursday, March 12, 2026");
        assert_eq!(day_words(date(1899, 12, 2)), "Saturday, December 2, 1899");
        let headers = |start| (0..7).map(|n| weekday_column(start, n).0).collect::<Vec<_>>();
        assert_eq!(headers(Weekday::Monday), ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"]);
        assert_eq!(headers(Weekday::Sunday), ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"]);
        assert_eq!(headers(Weekday::Saturday), ["Sa", "Su", "Mo", "Tu", "We", "Th", "Fr"]);
        assert_eq!(picked_value(date(2026, 3, 12), Time::constant(14, 30, 0, 0)).as_deref(), Some("2026-03-12T14:30:00"));
    }
}
