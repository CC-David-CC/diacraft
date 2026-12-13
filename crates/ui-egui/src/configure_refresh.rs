//! Configure Refresh: how one data set refreshes. The box (`window.configureRefresh {set?}`) has four parts. **Data
//! Source** shows the data set's name, the file's location, its range and its filter, and **Change Data Source...**, which first warns that replacing the source might break existing shape
//! links and then opens the Data Selector on the file page; the file chosen is kept in the box and read by no one until the next refresh. **Automatic Refresh** has **Refresh every**, ticked
//! or not, and **Interval in minutes** (1 to 1,440, greyed until the box is ticked; 60 when it is first ticked). **Unique Identifier** has **Match by selected column values** with a list of the
//! columns to tick, or **Match by row order**. **Options** has **Overwrite user changes to shape data**. **OK** sends one `data.configure_refresh` with all of it (one undo step, Configure Data
//! Refresh, none when nothing changed), **Cancel** changes nothing.
//!
//! A data set whose file says its key and its overwrite box cannot change (option bit 4) shows them greyed. In the browser Refresh every is greyed: nothing refreshes by the clock
//! there.

use diacraft_engine::doc::data_sets::OPTION_KEY_FIXED;
use diacraft_engine::{Result, shown};
use egui::{Context, Id, Key, Modifiers, RichText, TextEdit, Ui, vec2};
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::ask::Card;
use crate::data_file::{FileKind, Seen};
use crate::insert_links::heading;
use crate::refresh_data::{bad, id_of, truth, whole};
use crate::shape_data::words;
use crate::theme::{self, Tokens, size};

/// The longest interval of an automatic refresh, in minutes: a day.
const MOST_INTERVAL: u32 = 1_440;
/// What the interval is when the box is first ticked.
const FIRST_INTERVAL: u32 = 60;
/// The most characters of a value a readout repeats.
const SHOWN_CHARS: usize = 120;
const NAME_CHARS: usize = 40;

/// The box while it is open.
#[derive(Clone, Debug)]
struct Configure {
    set: u32,
    name: String,
    location: String,
    range: String,
    filter: String,
    /// The kind of file the source is, which the Data Selector of Change Data Source starts with.
    kind: FileKind,
    every: bool,
    interval: String,
    by_columns: bool,
    /// Each column's identity, its heading and whether the key holds it.
    columns: Vec<(String, String, bool)>,
    overwrite: bool,
    /// The file says the key and the overwrite box cannot change.
    locked: bool,
    /// The source Change Data Source chose, as `data.configure_refresh` takes it.
    source: Option<Value>,
    error: Option<String>,
}

/// Configure Refresh and the warning before Change Data Source, while they are open.
#[derive(Default)]
pub struct ConfigureState {
    dialog: Option<Configure>,
    warning: bool,
}

impl ConfigureState {
    pub(crate) fn is_open(&self) -> bool {
        self.dialog.is_some() || self.warning
    }
}

/// What a press in the box asks for.
enum Press {
    Ok,
    Cancel,
    ChangeSource,
}

/// The box made from one data set of the `data.sets` answer.
fn configure_of(entry: &Value) -> Option<Configure> {
    let set = id_of(entry, "id")?;
    let text = |v: &Value| v.as_str().map(str::to_owned);
    let source = entry.get("source").filter(|v| !v.is_null());
    let location = source.and_then(|s| s.get("path")).and_then(text).unwrap_or_default();
    let range = source.and_then(|s| s.get("selection")).and_then(text).filter(|s| !s.is_empty()).unwrap_or_else(|| "Whole file".to_owned());
    let left_out = source.and_then(|s| s.get("rows_left_out")).and_then(Value::as_u64).unwrap_or(0);
    let filter = match left_out {
        0 => "None".to_owned(),
        1 => "1 row left out".to_owned(),
        n => format!("{n} rows left out"),
    };
    let settings = entry.get("settings");
    let interval = settings.and_then(|s| s.get("interval")).and_then(Value::as_u64).unwrap_or(0);
    let options = settings.and_then(|s| s.get("options")).and_then(Value::as_u64).unwrap_or(0);
    let key = entry.get("key");
    let key_columns: Vec<String> =
        key.and_then(|k| k.get("columns")).and_then(Value::as_array).map(|list| list.iter().filter_map(text).collect()).unwrap_or_default();
    let by_columns = key.and_then(|k| k.get("by")).and_then(Value::as_str) == Some("columns");
    let columns = entry
        .get("columns")
        .and_then(Value::as_array)
        .map(|list| {
            list.iter()
                .filter_map(|c| {
                    let identity = c.get("identity").and_then(text)?;
                    let heading = c.get("display_name").and_then(text).unwrap_or_else(|| identity.clone());
                    let ticked = key_columns.contains(&identity);
                    Some((identity, heading, ticked))
                })
                .collect()
        })
        .unwrap_or_default();
    Some(Configure {
        set,
        name: entry.get("name").and_then(text).unwrap_or_default(),
        kind: FileKind::of_path(&location),
        location,
        range,
        filter,
        every: interval > 0,
        interval: if interval > 0 { interval.to_string() } else { FIRST_INTERVAL.to_string() },
        by_columns,
        columns,
        overwrite: settings.and_then(|s| s.get("overwrite")).and_then(Value::as_bool).unwrap_or(false),
        locked: options & u64::from(OPTION_KEY_FIXED) != 0,
        source: None,
        error: None,
    })
}

impl DiacraftApp {
    /// Whether Configure Refresh can open: the drawing holds a data set.
    pub(crate) fn configure_refresh_enabled(&self) -> std::result::Result<(), String> {
        self.command_enabled("data.configure_refresh")
    }

    /// `window.configureRefresh {set?, close?}`: opens Configure Refresh for the data set `set`, or the one whose tab is in front. An open box stays as it is.
    pub(crate) fn configure_refresh_command(&mut self, p: &Map<String, Value>) -> Result<()> {
        const ID: &str = "window.configureRefresh";
        if truth(p, "close", ID)?.unwrap_or(false) {
            self.ui.refresh.configure = ConfigureState::default();
            return Ok(());
        }
        let set = whole(p, "set", ID)?;
        if self.ui.refresh.configure.dialog.is_some() {
            return Ok(());
        }
        let answer = self.session.execute("data.sets", &json!({}))?;
        let front = answer.get("active").and_then(Value::as_u64).and_then(|n| u32::try_from(n).ok());
        let first =
            answer.get("order").and_then(Value::as_array).and_then(|order| order.first()).and_then(Value::as_u64).and_then(|n| u32::try_from(n).ok());
        let wanted = set.or(front).or(first).ok_or_else(|| bad(ID, "the drawing holds no data set"))?;
        let sets = answer.get("sets").and_then(Value::as_array);
        let entry = sets
            .and_then(|list| list.iter().find(|s| id_of(s, "id") == Some(wanted)))
            .ok_or_else(|| bad(ID, format!("no data set has id {wanted}")))?;
        let dialog = configure_of(entry).ok_or_else(|| bad(ID, format!("the data set {wanted} could not be read")))?;
        self.ui.refresh.configure.dialog = Some(dialog);
        Ok(())
    }

    /// Change Data Source chose a file: Configure Refresh keeps it, to send with OK. Nothing is read until a refresh.
    pub(crate) fn chose_new_source(&mut self, source: Value, path: &str, selection: Option<&str>) {
        if let Some(c) = self.ui.refresh.configure.dialog.as_mut() {
            c.location = path.to_owned();
            c.range = selection.filter(|s| !s.is_empty()).map_or_else(|| "Whole file".to_owned(), str::to_owned);
            c.kind = FileKind::of_path(path);
            c.source = Some(source);
            c.error = None;
        }
    }

    /// What the window says of Configure Refresh for the tests and the control channel: `null` while it is closed.
    pub(crate) fn configure_refresh_state(&self) -> Value {
        self.ui.refresh.configure.dialog.as_ref().map_or(Value::Null, |c| {
            let ticked: Vec<&str> = c.columns.iter().filter(|(_, _, on)| *on).map(|(identity, _, _)| identity.as_str()).collect();
            json!({
                "set": c.set,
                "name": c.name,
                "location": c.location,
                "range": c.range,
                "filter": c.filter,
                "every": c.every,
                "interval": c.interval,
                "key": if c.by_columns { json!(ticked) } else { json!("row_order") },
                "overwrite": c.overwrite,
                "keyLocked": c.locked,
                "source": c.source,
                "error": c.error,
                "warning": self.ui.refresh.configure.warning,
            })
        })
    }

    /// Configure Refresh and the warning before Change Data Source, which stands over it.
    pub(crate) fn configure_refresh_dialogs(&mut self, ctx: &Context, t: Tokens) {
        if self.ui.refresh.configure.dialog.is_some() {
            self.configure_refresh_dialog(ctx, t);
        }
        if self.ui.refresh.configure.warning {
            self.change_source_card(ctx, t);
        }
    }

    fn change_source_card(&mut self, ctx: &Context, t: Tokens) {
        let card = Card {
            id: "card_change_source",
            heading: "Replacing the data source might break existing shape links.",
            detail: "Choose OK to pick the new file. Nothing is read until you refresh.",
            buttons: &[("OK", "change_source.ok", true), ("Cancel", "change_source.cancel", true)],
            cancel: 1,
        };
        match self.show_card(ctx, t, &card) {
            Some(0) => {
                self.ui.refresh.configure.warning = false;
                let kind = self.ui.refresh.configure.dialog.as_ref().map_or(FileKind::Workbook, |c| c.kind);
                self.ui.data.quick = None;
                self.ui.data.selector = Some(Box::new(crate::data_selector::Selector::changing(kind)));
            }
            Some(_) => self.ui.refresh.configure.warning = false,
            None => {}
        }
    }

    fn configure_refresh_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut c) = self.ui.refresh.configure.dialog.take() else { return };
        let web = self.hosting.host.is_some();
        // The warning and the Data Selector are drawn over this box and take the keys first.
        let covered = self.ui.refresh.configure.warning || self.ui.data.is_open();
        let screen = ctx.content_rect();
        let width = (screen.width() - 60.0).clamp(340.0, 520.0);
        let mut press = None;
        let mut seen = Seen::new();
        let modal = egui::Modal::new(Id::unique("configure_refresh_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            let title = format!("Configure Refresh - {}", shown(&c.name, NAME_CHARS));
            ui.add(egui::Label::new(RichText::new(title).font(theme::font(size::TAB + 1.0)).color(t.text)).wrap());
            ui.add_space(8.0);
            source_part(ui, &t, &c, &mut press, &mut seen);
            ui.add_space(6.0);
            refresh_part(ui, &t, &mut c, web, &mut seen);
            ui.add_space(6.0);
            key_part(ui, &t, &mut c, screen.height(), &mut seen);
            ui.add_space(6.0);
            heading(ui, &t, "Options");
            let overwrite = ui.add_enabled(
                !c.locked,
                egui::Checkbox::new(&mut c.overwrite, RichText::new("Overwrite user changes to shape data").font(theme::font(size::LABEL))),
            );
            seen.push(("configure.overwrite".to_owned(), overwrite.rect, !c.locked));
            if let Some(error) = &c.error {
                ui.add_space(4.0);
                let said = ui.add(egui::Label::new(RichText::new(error.as_str()).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
                seen.push(("configure.error".to_owned(), said.rect, true));
            }
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                crate::widgets::dialog_help(ui, "configure_refresh", None);
                for (label, name, action) in [("OK", "configure.ok", Press::Ok), ("Cancel", "configure.cancel", Press::Cancel)] {
                    let b = ui.add(egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(76.0, 26.0)));
                    seen.push((name.to_owned(), b.rect, true));
                    if b.clicked() {
                        press = Some(action);
                    }
                }
            });
        });
        crate::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        if !covered {
            if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
                press = Some(Press::Cancel);
            } else if ctx.memory(|m| m.focused().is_none()) && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
                press = Some(Press::Ok);
            }
        }
        match press {
            // The box is not put back: it is closed.
            Some(Press::Cancel) => {}
            Some(Press::Ok) => {
                self.ui.refresh.configure.dialog = Some(c);
                self.configure_ok();
            }
            Some(Press::ChangeSource) => {
                self.ui.refresh.configure.dialog = Some(c);
                self.ui.refresh.configure.warning = true;
            }
            None => self.ui.refresh.configure.dialog = Some(c),
        }
    }

    /// OK: one `data.configure_refresh` with the interval, the key, the overwrite box and the source the person chose. A refusal is said in the box, which stays.
    fn configure_ok(&mut self) {
        let Some(c) = self.ui.refresh.configure.dialog.clone() else { return };
        let said = |app: &mut DiacraftApp, text: String| {
            if let Some(open) = app.ui.refresh.configure.dialog.as_mut() {
                open.error = Some(text);
            }
        };
        let interval = if c.every {
            match c.interval.trim().parse::<u32>() {
                Ok(n) if (1..=MOST_INTERVAL).contains(&n) => n,
                _ => return said(self, format!("The interval is a whole number of minutes from 1 to {MOST_INTERVAL}.")),
            }
        } else {
            0
        };
        let mut params = json!({"set": c.set, "interval": interval});
        if !c.locked {
            params["overwrite"] = json!(c.overwrite);
            if c.by_columns {
                let ticked: Vec<&str> = c.columns.iter().filter(|(_, _, on)| *on).map(|(identity, _, _)| identity.as_str()).collect();
                if ticked.is_empty() {
                    return said(self, "Tick at least one column that tells the rows apart, or match by row order.".to_owned());
                }
                params["key"] = json!(ticked);
            } else {
                params["key"] = json!("row_order");
            }
        }
        if let Some(source) = &c.source {
            params["source"] = source.clone();
        }
        match self.execute("data.configure_refresh", &params) {
            Ok(answer) => {
                self.ui.refresh.configure.dialog = None;
                if answer.get("changed").and_then(Value::as_bool) == Some(true) {
                    self.set_drawing_notice(&format!("Changed how {} refreshes.", shown(&c.name, NAME_CHARS)));
                }
            }
            Err(e) => said(self, words(&e)),
        }
    }
}

/// The interval one press of the spinner gives: a minute more or less, kept from 1 to [`MOST_INTERVAL`] whatever was typed.
fn stepped(now: u32, up: bool) -> u32 {
    if up { now.saturating_add(1).min(MOST_INTERVAL) } else { now.saturating_sub(1).clamp(1, MOST_INTERVAL) }
}

/// A line of text with its label, noted as `name`.
fn readout(ui: &mut Ui, t: &Tokens, label: &str, value: &str, name: &str, seen: &mut Seen) {
    ui.horizontal(|ui| {
        ui.add_sized([72.0, 20.0], egui::Label::new(RichText::new(label).font(theme::font(size::LABEL)).color(t.text_dim)));
        let said = ui.add(egui::Label::new(RichText::new(shown(value, SHOWN_CHARS)).font(theme::font(size::LABEL)).color(t.text)).truncate());
        seen.push((name.to_owned(), said.rect, true));
    });
}

/// Data Source: the readouts and Change Data Source....
fn source_part(ui: &mut Ui, t: &Tokens, c: &Configure, press: &mut Option<Press>, seen: &mut Seen) {
    heading(ui, t, "Data Source");
    readout(ui, t, "Name", &c.name, "configure.name", seen);
    readout(ui, t, "Location", &c.location, "configure.location", seen);
    readout(ui, t, "Range", &c.range, "configure.range", seen);
    readout(ui, t, "Filter", &c.filter, "configure.filter", seen);
    let change = ui.add(egui::Button::new(RichText::new("Change Data Source...").font(theme::font(size::LABEL))).min_size(vec2(150.0, 26.0)));
    seen.push(("configure.change_source".to_owned(), change.rect, true));
    if change.clicked() {
        *press = Some(Press::ChangeSource);
    }
}

/// Automatic Refresh: Refresh every, and the interval with its spinner.
fn refresh_part(ui: &mut Ui, t: &Tokens, c: &mut Configure, web: bool, seen: &mut Seen) {
    heading(ui, t, "Automatic Refresh");
    let every = ui.add_enabled(!web, egui::Checkbox::new(&mut c.every, RichText::new("Refresh every").font(theme::font(size::LABEL))));
    seen.push(("configure.every".to_owned(), every.rect, !web));
    if every.changed() && c.every && c.interval.trim().parse::<u32>().ok().is_none_or(|n| n == 0) {
        c.interval = FIRST_INTERVAL.to_string();
    }
    let on = c.every && !web;
    ui.horizontal(|ui| {
        ui.label(RichText::new("Interval in minutes").font(theme::font(size::LABEL)).color(crate::widgets::label_colour(t, on)));
        let edit = ui.add_enabled(on, TextEdit::singleline(&mut c.interval).desired_width(56.0).char_limit(4).font(theme::font(size::LABEL)));
        crate::widgets::name_button(&edit, on, "Interval in minutes");
        seen.push(("configure.interval".to_owned(), edit.rect, on));
        let now = c.interval.trim().parse::<u32>().unwrap_or(FIRST_INTERVAL);
        for (label, name, up) in [("-", "configure.interval.down", false), ("+", "configure.interval.up", true)] {
            let b = ui.add_enabled(on, egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(26.0, 22.0)));
            seen.push((name.to_owned(), b.rect, on));
            if b.clicked() {
                c.interval = stepped(now, up).to_string();
            }
        }
    });
}

/// Unique Identifier: the key by columns, with the list of columns, or by the order of the rows.
fn key_part(ui: &mut Ui, t: &Tokens, c: &mut Configure, screen_height: f32, seen: &mut Seen) {
    heading(ui, t, "Unique Identifier");
    let free = !c.locked;
    let by_columns = c.by_columns;
    let columns =
        ui.add_enabled(free, egui::RadioButton::new(by_columns, RichText::new("Match by selected column values").font(theme::font(size::LABEL))));
    seen.push(("configure.key.columns".to_owned(), columns.rect, free));
    if columns.clicked() {
        c.by_columns = true;
    }
    let height = (screen_height - 520.0).clamp(60.0, 120.0);
    let listing = free && c.by_columns;
    egui::ScrollArea::vertical().id_salt("configure_refresh_key").max_height(height).show(ui, |ui| {
        for (n, (_, heading, ticked)) in c.columns.iter_mut().enumerate() {
            let tick = ui.add_enabled(listing, egui::Checkbox::new(ticked, RichText::new(shown(heading, NAME_CHARS)).font(theme::font(size::LABEL))));
            seen.push((format!("configure.key.column.{n}"), tick.rect, listing));
        }
    });
    let order = ui.add_enabled(free, egui::RadioButton::new(!c.by_columns, RichText::new("Match by row order").font(theme::font(size::LABEL))));
    seen.push(("configure.key.order".to_owned(), order.rect, free));
    if order.clicked() {
        c.by_columns = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_spinner_keeps_the_interval_from_one_minute_to_a_day() {
        assert_eq!((stepped(60, true), stepped(60, false)), (61, 59));
        assert_eq!((stepped(0, true), stepped(0, false), stepped(1, false)), (1, 1, 1));
        assert_eq!((stepped(MOST_INTERVAL, true), stepped(MOST_INTERVAL, false)), (MOST_INTERVAL, MOST_INTERVAL - 1));
        assert_eq!((stepped(u32::MAX, true), stepped(u32::MAX, false)), (MOST_INTERVAL, MOST_INTERVAL));
    }
}

#[cfg(kani)]
mod kani_proofs {
    //! The interval one press of the Configure Refresh spinner gives (`stepped`), for every number the box may hold.
    use super::*;

    /// `stepped` for **every** `u32` and both directions: the interval stays from 1 to [`MOST_INTERVAL`] (1,440); up gives one more, or 1,440 at and past it; down gives one less, or 1
    /// from 0 and 1, or 1,440 from past 1,441. Worked in `u64`, where nothing saturates.
    #[kani::proof]
    fn a_press_of_the_spinner_keeps_the_interval_from_a_minute_to_a_day() {
        let now: u32 = kani::any();
        let up: bool = kani::any();
        let got = stepped(now, up);
        assert!((1..=MOST_INTERVAL).contains(&got));
        let (now, most) = (u64::from(now), u64::from(MOST_INTERVAL));
        let want = if up {
            (now + 1).min(most)
        } else if now <= 1 {
            1
        } else {
            (now - 1).min(most)
        };
        assert!(u64::from(got) == want);
        kani::cover!(up & (now == most), "up from a day stays a day");
        kani::cover!(!up & (now == 0), "down from nothing gives a minute");
        kani::cover!(!up & (now == u64::from(u32::MAX)), "down from the largest number gives a day");
        kani::cover!(up & (now == 5), "up moves by a minute");
    }
}
