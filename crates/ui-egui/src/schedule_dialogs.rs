//! The drop dialogs of the Schedule stencils: **Calendar** for the calendars and the events of Calendar Shapes, **Gantt Chart** for the Gantt Chart frame and
//! **Timeline** for the timelines, milestones and intervals of Timeline Shapes. DiaCraft's own dialogs: their fields are the options the schedule commands take, filled with what the shape holds
//! (`diacraft_engine::schedule::settings`), and nothing more.
//!
//! A person's drop builds the shape with its defaults (the drop's own undo step) and opens the dialog; **OK sends one command** (`calendar.configure`, `gantt.chart` or
//! `timeline.configure`), which builds again in one more undo step, and a refusal stays in the dialog in the engine's words. **Cancel** and Escape keep the shape as the drop built it and record
//! nothing. The menu rows Configure..., Options... and Configure Timeline... open the same dialog. A program uses the commands and never sees the dialog.

use egui::{Context, Id, Key, Modifiers, RichText, Ui, vec2};
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::theme::{self, Tokens, size};

const WEEKDAYS: [&str; 7] = ["monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday"];
const WEEKDAY_NAMES: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const LANGUAGES: [&str; 7] = ["English", "Deutsch", "Español", "Français", "Italiano", "Nederlands", "Português"];

/// One field of a dialog: the param it gives and how a person sets it.
#[derive(Clone, Debug)]
enum Field {
    /// A line of text (a date `YYYY-MM-DD`, a time `hh:mm`, a subject).
    Text { key: &'static str, label: &'static str, value: String },
    /// A whole number or a number of hours, typed.
    Number { key: &'static str, label: &'static str, value: String },
    /// One of a list: the words the command takes and the words shown.
    Choice { key: &'static str, label: &'static str, words: &'static [&'static str], shown: &'static [&'static str], at: usize, number: bool },
    /// On or off.
    Check { key: &'static str, label: &'static str, on: bool },
    /// The working days, Monday to Sunday.
    Days { key: &'static str, label: &'static str, on: [bool; 7] },
}

impl Field {
    fn key(&self) -> &'static str {
        match self {
            Field::Text { key, .. } | Field::Number { key, .. } | Field::Choice { key, .. } | Field::Check { key, .. } | Field::Days { key, .. } => {
                key
            }
        }
    }

    /// The label of a number box that holds something that is no finite number; `None` for a box that is empty or holds one.
    fn not_a_number(&self) -> Option<&'static str> {
        match self {
            Field::Number { label, value, .. } if !value.trim().is_empty() && number(value).is_none() => Some(label),
            _ => None,
        }
    }

    /// The value the command takes; `None` for a number left empty.
    fn param(&self) -> Option<Value> {
        Some(match self {
            Field::Text { value, .. } => json!(value.trim()),
            Field::Number { value, .. } => {
                let n = number(value)?;
                if n.fract() == 0.0 && n >= 0.0 { json!(n as u64) } else { json!(n) }
            }
            Field::Choice { words, at, number, .. } => {
                if *number {
                    json!(at + 1)
                } else {
                    json!(words.get(*at).copied().unwrap_or(""))
                }
            }
            Field::Check { on, .. } => json!(on),
            Field::Days { on, .. } => json!(WEEKDAYS.iter().zip(on).filter(|(_, on)| **on).map(|(d, _)| *d).collect::<Vec<_>>()),
        })
    }
}

/// The number a box holds, when it holds a finite one.
fn number(value: &str) -> Option<f64> {
    value.trim().parse::<f64>().ok().filter(|n| n.is_finite())
}

/// The dialog while it is open.
#[derive(Clone, Debug)]
pub struct ScheduleDialog {
    page: u32,
    id: u32,
    /// The command OK sends.
    command: String,
    /// The shape's kind, which the title says.
    kind: String,
    fields: Vec<Field>,
    /// The engine's words for a refused OK.
    error: Option<String>,
}

fn text(params: &Value, key: &str) -> String {
    match params.get(key) {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Null) | None => String::new(),
        Some(other) => other.to_string(),
    }
}

fn choice(params: &Value, key: &'static str, label: &'static str, words: &'static [&'static str], shown: &'static [&'static str]) -> Field {
    let held = text(params, key).to_ascii_lowercase();
    let at = words.iter().position(|w| w.eq_ignore_ascii_case(&held)).unwrap_or(0);
    Field::Choice { key, label, words, shown, at, number: false }
}

/// The fields of the Calendar dialog for a shape of `kind`.
fn calendar_fields(kind: &str, p: &Value) -> Vec<Field> {
    let t = |key: &'static str, label: &'static str| Field::Text { key, label, value: text(p, key) };
    let mut out = Vec::new();
    match kind {
        "month" | "thumbnail-month" => {
            let month = p.get("month").and_then(Value::as_u64).unwrap_or(1).clamp(1, 12);
            out.push(Field::Choice {
                key: "month",
                label: "Month",
                words: &MONTHS,
                shown: &MONTHS,
                at: usize::try_from(month - 1).unwrap_or(0),
                number: true,
            });
            out.push(Field::Number { key: "year", label: "Year", value: text(p, "year") });
        }
        "year" => out.push(Field::Number { key: "year", label: "Year", value: text(p, "year") }),
        "day" => out.push(t("date", "Date (YYYY-MM-DD)")),
        "appointment" => {
            out.push(t("subject", "Subject"));
            out.push(t("location", "Location"));
            out.push(t("date", "Date (YYYY-MM-DD)"));
            out.push(t("start_time", "Starts at (hh:mm)"));
            out.push(t("end_time", "Ends at (hh:mm)"));
            return out;
        }
        "multi-day-event" => {
            out.push(t("subject", "Subject"));
            out.push(t("location", "Location"));
            out.push(t("start", "First day (YYYY-MM-DD)"));
            out.push(t("end", "Last day (YYYY-MM-DD)"));
            return out;
        }
        _ => {
            out.push(t("start", "First day (YYYY-MM-DD)"));
            if kind == "multiple-week" {
                out.push(t("end", "Last day (YYYY-MM-DD)"));
            }
        }
    }
    if kind != "day" {
        out.push(choice(p, "first_weekday", "Weeks begin on", &WEEKDAYS, &WEEKDAY_NAMES));
    }
    if p.get("language").is_some() {
        out.push(choice(p, "language", "Language of the names", &LANGUAGES, &LANGUAGES));
    }
    if let Some(on) = p.get("shade_weekends").and_then(Value::as_bool) {
        out.push(Field::Check { key: "shade_weekends", label: "Shade weekends", on });
    }
    if let Some(on) = p.get("title").and_then(Value::as_bool) {
        out.push(Field::Check { key: "title", label: "Show the title", on });
    }
    out
}

const MINOR: [&str; 4] = ["days", "weeks", "months", "years"];
const MINOR_SHOWN: [&str; 4] = ["Days", "Weeks", "Months", "Years"];
const DURATION: [&str; 2] = ["days", "weeks"];
const DURATION_SHOWN: [&str; 2] = ["Days", "Weeks"];

/// The fields of the Gantt Chart dialog.
fn gantt_fields(p: &Value) -> Vec<Field> {
    let held: Vec<String> =
        p.get("working_days").and_then(Value::as_array).map(|a| a.iter().filter_map(|d| d.as_str().map(str::to_owned)).collect()).unwrap_or_default();
    let mut on = [false; 7];
    for (k, day) in WEEKDAYS.iter().enumerate() {
        if let Some(slot) = on.get_mut(k) {
            *slot = held.iter().any(|h| h == day);
        }
    }
    vec![
        Field::Number { key: "tasks", label: "Tasks", value: text(p, "tasks") },
        Field::Text { key: "start", label: "Timescale starts (YYYY-MM-DD)", value: text(p, "start") },
        Field::Text { key: "finish", label: "Timescale ends before (YYYY-MM-DD)", value: text(p, "finish") },
        Field::Days { key: "working_days", label: "Working days", on },
        Field::Number { key: "day_start", label: "Working day starts (hour)", value: text(p, "day_start") },
        Field::Number { key: "day_end", label: "Working day ends (hour)", value: text(p, "day_end") },
        choice(p, "minor", "Lower timescale row", &MINOR, &MINOR_SHOWN),
        choice(p, "major", "Upper timescale row", &MINOR, &MINOR_SHOWN),
        choice(p, "duration", "Durations in", &DURATION, &DURATION_SHOWN),
    ]
}

const SCALE: [&str; 5] = ["days", "weeks", "months", "quarters", "years"];
const SCALE_SHOWN: [&str; 5] = ["Days", "Weeks", "Months", "Quarters", "Years"];

/// The fields of the Timeline dialog for a shape of `kind`.
fn timeline_fields(kind: &str, p: &Value) -> Vec<Field> {
    let t = |key: &'static str, label: &'static str| Field::Text { key, label, value: text(p, key) };
    match kind {
        "timeline" => {
            let fiscal = p.get("fiscal_start").and_then(Value::as_u64).unwrap_or(1).clamp(1, 12);
            vec![
                t("start", "Starts (YYYY-MM-DD)"),
                t("finish", "Finishes (YYYY-MM-DD)"),
                choice(p, "scale", "Marks every", &SCALE, &SCALE_SHOWN),
                choice(p, "first_weekday", "Weeks begin on", &WEEKDAYS, &WEEKDAY_NAMES),
                Field::Choice {
                    key: "fiscal_start",
                    label: "Fiscal year begins in",
                    words: &MONTHS,
                    shown: &MONTHS,
                    at: usize::try_from(fiscal - 1).unwrap_or(0),
                    number: true,
                },
            ]
        }
        "interval" => vec![t("start", "Starts (YYYY-MM-DD)"), t("finish", "Finishes (YYYY-MM-DD)"), t("description", "Description")],
        _ => vec![t("start", "Date (YYYY-MM-DD)"), t("description", "Description")],
    }
}

/// The dialog's title for the shape's kind.
fn title(kind: &str) -> &'static str {
    match kind {
        "gantt_chart" => "Gantt Chart",
        "timeline" => "Timeline",
        "milestone" => "Milestone",
        "interval" => "Interval",
        "appointment" => "Appointment",
        "multi-day-event" => "Multi-day Event",
        _ => "Calendar",
    }
}

impl ScheduleDialog {
    /// The params of the command OK sends.
    fn params(&self) -> Value {
        let mut map = Map::new();
        map.insert("id".to_owned(), json!(self.id));
        map.insert("page".to_owned(), json!(self.page));
        for field in &self.fields {
            if let Some(value) = field.param() {
                map.insert(field.key().to_owned(), value);
            }
        }
        Value::Object(map)
    }
}

impl DiacraftApp {
    /// The dialog's state for the window state and tests: `null` when it is closed, else the command, the kind and the params OK would send.
    pub(crate) fn schedule_dialog_state(&self) -> Value {
        let Some(d) = &self.ui.schedule_dialog else { return Value::Null };
        json!({"id": d.id, "command": d.command, "kind": d.kind, "params": d.params(), "error": d.error})
    }

    /// Opens the dialog of the schedule shape `id` of `page` (the openers of `drop_dialogs::OWN`): the Calendar, Gantt Chart or Timeline dialog by its master. A shape no schedule command works
    /// on opens nothing.
    pub(crate) fn open_schedule_dialog(&mut self, page: u32, id: u32) {
        let Some(doc) = self.session.document() else { return };
        let Some(settings) = diacraft_engine::schedule::settings(doc, page, id, self.session.now()) else {
            self.set_notice("This shape has no calendar, chart or timeline settings.");
            return;
        };
        let command = text(&settings, "command");
        let kind = text(&settings, "kind");
        let params = settings.get("params").cloned().unwrap_or(Value::Null);
        let target = params.get("id").and_then(Value::as_u64).and_then(|n| u32::try_from(n).ok()).unwrap_or(id);
        let fields = match command.as_str() {
            "gantt.chart" => gantt_fields(&params),
            "timeline.configure" => timeline_fields(&kind, &params),
            _ => calendar_fields(&kind, &params),
        };
        self.ui.schedule_dialog = Some(ScheduleDialog { page, id: target, command, kind, fields, error: None });
    }

    pub(crate) fn close_schedule_dialog(&mut self) {
        self.ui.schedule_dialog = None;
    }

    /// OK: one command with the fields; a refusal stays in the dialog. A number box that holds no number is refused here: left out of the command, it would be a
    /// value the person never saw sent.
    fn apply_schedule_dialog(&mut self) {
        if let Some(dialog) = self.ui.schedule_dialog.as_mut()
            && let Some(label) = dialog.fields.iter().find_map(Field::not_a_number)
        {
            dialog.error = Some(format!("{label}: type a number, or leave the box empty."));
            return;
        }
        let Some((command, params)) = self.ui.schedule_dialog.as_ref().map(|d| (d.command.clone(), d.params())) else { return };
        match self.execute(&command, &params) {
            Ok(_) => self.close_schedule_dialog(),
            Err(e) => {
                if let Some(d) = self.ui.schedule_dialog.as_mut() {
                    d.error = Some(e.to_string());
                }
            }
        }
    }

    pub(crate) fn schedule_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut dialog) = self.ui.schedule_dialog.take() else { return };
        let screen = ctx.content_rect();
        let width = (screen.width() - 60.0).clamp(280.0, 440.0);
        let (mut ok, mut cancel) = (false, false);
        if !egui::Popup::is_any_open(ctx) && ctx.memory(|m| m.focused().is_none()) && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
            ok = true;
        }
        let mut seen: Vec<(String, egui::Rect, bool)> = Vec::new();
        let modal = egui::Modal::new(Id::unique("schedule_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            ui.label(RichText::new(title(&dialog.kind)).font(theme::font(size::TAB + 1.0)).color(t.text));
            ui.add_space(6.0);
            for (at, field) in dialog.fields.iter_mut().enumerate() {
                field_row(ui, &t, at, field, &mut seen);
            }
            if let Some(error) = &dialog.error {
                ui.add_space(4.0);
                let said = ui.add(egui::Label::new(RichText::new(error.as_str()).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
                seen.push(("schedule.error".to_owned(), said.rect, true));
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                crate::widgets::dialog_help(ui, "schedule", None);
                for (label, key, is_ok) in [("OK", "schedule.ok", true), ("Cancel", "schedule.cancel", false)] {
                    let b = ui.add(egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
                    seen.push((key.to_owned(), b.rect, true));
                    if b.clicked() {
                        if is_ok { ok = true } else { cancel = true }
                    }
                }
            });
        });
        crate::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        if !egui::Popup::is_any_open(ctx) && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            cancel = true;
        }
        self.ui.schedule_dialog = Some(dialog);
        if cancel {
            self.close_schedule_dialog();
        } else if ok {
            self.apply_schedule_dialog();
        }
    }
}

/// One field: its label and its control, named `schedule.<key>` for tests and for a person who cannot see it.
fn field_row(ui: &mut Ui, t: &Tokens, at: usize, field: &mut Field, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let key = format!("schedule.{}", field.key());
    ui.horizontal(|ui| {
        let label_of = |field: &Field| match field {
            Field::Text { label, .. }
            | Field::Number { label, .. }
            | Field::Choice { label, .. }
            | Field::Check { label, .. }
            | Field::Days { label, .. } => *label,
        };
        let label = label_of(field);
        match field {
            Field::Text { value, .. } | Field::Number { value, .. } => {
                let caption = ui.label(RichText::new(label).font(theme::font(size::LABEL)).color(t.text));
                ui.add_space((200.0 - caption.rect.width()).max(4.0));
                let edit = ui
                    .add(egui::TextEdit::singleline(value).desired_width(160.0).char_limit(200).font(theme::font(size::LABEL)))
                    .labelled_by(caption.id);
                seen.push((key, edit.rect, true));
            }
            Field::Choice { shown, at: chosen, .. } => {
                let caption = ui.label(RichText::new(label).font(theme::font(size::LABEL)).color(t.text));
                ui.add_space((200.0 - caption.rect.width()).max(4.0));
                let now = shown.get(*chosen).copied().unwrap_or("");
                let combo = egui::ComboBox::from_id_salt(("schedule_choice", at))
                    .selected_text(RichText::new(now).font(theme::font(size::LABEL)))
                    .width(160.0);
                let out = combo.show_ui(ui, |ui| {
                    for (k, word) in shown.iter().enumerate() {
                        let resp = ui.selectable_label(k == *chosen, *word);
                        seen.push((format!("{key}.item.{k}"), resp.rect, true));
                        if resp.clicked() {
                            *chosen = k;
                        }
                    }
                });
                out.response.widget_info(|| egui::WidgetInfo {
                    current_text_value: Some(now.to_owned()),
                    ..egui::WidgetInfo::labeled(egui::Role::ComboBox, true, label)
                });
                seen.push((key, out.response.rect, true));
            }
            Field::Check { on, .. } => {
                let b = ui.checkbox(on, RichText::new(label).font(theme::font(size::LABEL)));
                seen.push((key, b.rect, true));
            }
            Field::Days { on, .. } => {
                let caption = ui.label(RichText::new(label).font(theme::font(size::LABEL)).color(t.text));
                ui.add_space(4.0);
                for (k, day) in WEEKDAY_NAMES.iter().enumerate() {
                    if let Some(slot) = on.get_mut(k) {
                        let b = ui.checkbox(slot, RichText::new(day.get(..3).unwrap_or(day)).font(theme::font(size::LABEL)));
                        seen.push((format!("{key}.{}", WEEKDAYS.get(k).copied().unwrap_or("")), b.rect, true));
                    }
                }
                seen.push((key, caption.rect, true));
            }
        }
    });
    ui.add_space(2.0);
}
