//! Source Properties: what a data set is and where its rows came from, and the rule for linking a row to a shape that already holds a row of the data set.
//!
//! **The read-only lines**: Type, in DiaCraft's words (Workbook (.xlsx) or Delimited text (.csv)), Location, Refreshed (the time the rows were last read, told in the local time
//! zone, or Never), Total Rows, and Linked Rows (the rows linked to at least one shape).
//!
//! **What OK sends** is a draft until then, and Cancel drops it. A new name is `data.set {rename}`, with the refusal of Rename (`data_source.rs`: not empty, no other data set's), and a
//! new rule is `data.set {replace_links}`. When both changed they are sent as one step of Undo called Data Properties, which is what the census read after a change of the rule (
//! 2026-12-13), and a change of one alone is the step its own command makes (Rename Data Set, or Data Properties). OK with nothing changed sends nothing.
//!
//! **Ours**, not read: that a name changed alone is Rename Data Set, and that Rename's refusal is the same in this box.

use diacraft_engine::doc::MAX_NAME_CHARS;
use diacraft_engine::doc::data_sets::{DataSet, LinkReplace, Source, SourceKind};
use diacraft_engine::{EngineError, Result};
use egui::{Context, Id, Key, Modifiers, Sense, TextEdit, Ui, WidgetInfo, vec2};
use serde_json::{Value, json};

use super::data_source::{name_refusal, words};
use crate::app::DiacraftApp;
use crate::shape_data::words as refusal_words;
use crate::theme::{self, Tokens, size};

type Seen = Vec<(String, egui::Rect, bool)>;

/// The title of the dialog.
const TITLE: &str = "Source Properties";
/// The name of the dialog's step of Undo when it changes both the name and the rule: the name of the rule's own.
const STEP: &str = "Data Properties";
/// The most characters of a location the dialog writes before it cuts the middle out; the whole path is in the tooltip.
const LOCATION_CHARS: usize = 56;

/// What a button of the dialog asked.
#[derive(Clone, Copy)]
enum Press {
    Ok,
    Cancel,
}

/// The dialog, while it is open.
pub(super) struct SourceProperties {
    set: u32,
    kind: &'static str,
    location: String,
    refreshed: String,
    total: usize,
    linked: usize,
    was_name: String,
    name: String,
    was_rule: LinkReplace,
    rule: LinkReplace,
    error: Option<String>,
}

impl SourceProperties {
    /// What the window state says of the dialog.
    pub(super) fn state(&self) -> Value {
        json!({
            "set": self.set,
            "name": self.name,
            "type": self.kind,
            "location": self.location,
            "refreshed": self.refreshed,
            "totalRows": self.total,
            "linkedRows": self.linked,
            "replace": self.rule.word(),
            "error": self.error,
        })
    }
}

/// The words for the kind of source a data set was read from; none for a data set that holds no source.
fn kind_words(source: Option<&Source>) -> &'static str {
    match source.map(|s| s.kind) {
        Some(SourceKind::Csv) => "Delimited text (.csv)",
        Some(SourceKind::Xlsx) => "Workbook (.xlsx)",
        None => "",
    }
}

/// The time the rows were last read, as the stored text gives it (UTC, `2026-12-11T08:30:00`), told in `zone` as `2026-12-11 08:30`; Never for a data set with none. A text that is
/// no time is shown as it is, cut short.
fn refreshed_words(stored: Option<&str>, zone: &jiff::tz::TimeZone) -> String {
    let Some(stored) = stored.map(str::trim).filter(|text| !text.is_empty()) else { return "Never".to_owned() };
    let at = stored.parse::<jiff::Timestamp>().or_else(|_| format!("{stored}Z").parse::<jiff::Timestamp>());
    match at {
        Ok(at) => {
            let local = zone.to_datetime(at);
            format!("{:04}-{:02}-{:02} {:02}:{:02}", local.year(), local.month(), local.day(), local.hour(), local.minute())
        }
        Err(_) => diacraft_engine::shown(stored, 40),
    }
}

/// `text` cut to `most` characters by taking the middle out and putting an ellipsis there, so that the folder and the file's name both show.
fn middle_cut(text: &str, most: usize) -> String {
    let count = text.chars().count();
    if count <= most {
        return text.to_owned();
    }
    let kept = most.saturating_sub(1);
    let tail = kept / 2;
    let head = kept.saturating_sub(tail);
    let start: String = text.chars().take(head).collect();
    let end: String = text.chars().skip(count.saturating_sub(tail)).collect();
    format!("{start}\u{2026}{end}")
}

/// The lines of the dialog for the data set `data`.
fn opened_for(data: &DataSet, zone: &jiff::tz::TimeZone) -> SourceProperties {
    SourceProperties {
        set: data.id(),
        kind: kind_words(data.source()),
        location: data.source().map(|s| s.path.to_string()).unwrap_or_default(),
        refreshed: refreshed_words(data.settings().time_refreshed.as_deref(), zone),
        total: data.rows().len(),
        linked: data.shapes_by_row().len(),
        was_name: data.name().to_owned(),
        name: data.name().to_owned(),
        was_rule: data.settings().replace_links,
        rule: data.settings().replace_links,
        error: None,
    }
}

impl DiacraftApp {
    /// `window.sourceProperties {set?}`: opens Source Properties for the data set `set`, or for the one whose tab is in front.
    pub(crate) fn open_source_properties(&mut self, set: Option<u32>) -> Result<()> {
        const ID: &str = "window.sourceProperties";
        let bad = |msg: String| EngineError::BadParams { cmd: ID.to_owned(), msg };
        let id = set.or_else(|| self.external_data_front()).ok_or_else(|| bad("the drawing holds no data set".to_owned()))?;
        let zone = self.time_zone();
        let doc = self.session.document().ok_or_else(|| bad("no document open".to_owned()))?;
        let data = doc.data_sets.get(id).ok_or_else(|| bad(format!("no data set has id {id}")))?;
        self.ui.external_data.properties = Some(opened_for(data, &zone));
        Ok(())
    }

    /// Closes Source Properties without sending anything.
    pub(crate) fn close_source_properties(&mut self) {
        self.ui.external_data.properties = None;
    }

    /// Draws Source Properties while it is open, and does what a button asks.
    pub(super) fn source_properties_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut d) = self.ui.external_data.properties.take() else { return };
        // A script or an agent can take the data set away under the dialog, which is then about nothing.
        if self.session.document().is_none_or(|doc| doc.data_sets.get(d.set).is_none()) {
            return;
        }
        match self.source_properties_card(ctx, t, &mut d) {
            Some(Press::Cancel) => ctx.request_repaint(),
            Some(Press::Ok) => self.ui.external_data.properties = self.apply_source_properties(d),
            None => self.ui.external_data.properties = Some(d),
        }
    }

    /// OK: sends what changed, or says why not. → the dialog, when it stays open.
    fn apply_source_properties(&mut self, mut d: SourceProperties) -> Option<SourceProperties> {
        let wanted = d.name.trim().to_owned();
        let renamed = wanted != d.was_name;
        if renamed && let Some(why) = self.session.document().and_then(|doc| name_refusal(doc, d.set, &wanted)) {
            d.error = Some(why);
            return Some(d);
        }
        let mut calls = Vec::new();
        if renamed {
            calls.push(json!({"command": "data.set", "params": {"set": d.set, "rename": wanted}}));
        }
        if d.rule != d.was_rule {
            calls.push(json!({"command": "data.set", "params": {"set": d.set, "replace_links": d.rule.word()}}));
        }
        let sent = match calls.as_slice() {
            [] => Ok(Value::Null),
            [one] => self.execute("data.set", &one["params"]),
            _ => self.execute("command.batch", &json!({"commands": calls, "label": STEP})),
        };
        match sent {
            Ok(_) => None,
            Err(e) => {
                d.error = Some(refusal_words(&e));
                Some(d)
            }
        }
    }

    /// Draws Source Properties. → what was pressed in it.
    fn source_properties_card(&mut self, ctx: &Context, t: Tokens, d: &mut SourceProperties) -> Option<Press> {
        let width = (ctx.content_rect().width() - 60.0).clamp(340.0, 480.0);
        let mut pressed = None;
        let mut seen = Seen::new();
        let modal = egui::Modal::new(Id::unique("source_properties_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            ui.label(words(TITLE).font(theme::font(size::TAB + 1.0)).color(t.text));
            ui.add_space(8.0);
            property_lines(ui, &t, d, &mut seen);
            ui.add_space(8.0);
            ui.label(words("Source display name").color(t.text_dim));
            if name_box(ui, &t, d, &mut seen) {
                pressed = Some(Press::Ok);
            }
            ui.add_space(8.0);
            replace_choices(ui, &t, d, &mut seen);
            if let Some(error) = &d.error {
                ui.add_space(4.0);
                let said = ui.add(egui::Label::new(words(error.as_str()).color(t.notice_text)).wrap());
                seen.push(("externaldata.source.error".to_owned(), said.rect, true));
            }
            ui.add_space(10.0);
            pressed = buttons(ui, &mut seen).or(pressed);
        });
        crate::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        // Enter with the keyboard on the card and in no box is OK, and Escape is Cancel.
        let idle = !egui::Popup::is_any_open(ctx) && ctx.memory(|m| m.focused().is_none());
        if pressed.is_none() && idle && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
            pressed = Some(Press::Ok);
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            pressed = Some(Press::Cancel);
        }
        pressed
    }
}

/// The read-only lines: Type, Location, Refreshed, Total Rows and Linked Rows. A path cut in the middle is whole in its tooltip.
fn property_lines(ui: &mut Ui, t: &Tokens, d: &SourceProperties, seen: &mut Seen) {
    let location = middle_cut(&d.location, LOCATION_CHARS);
    let (total, linked) = (d.total.to_string(), d.linked.to_string());
    egui::Grid::new("external_data_source_lines").num_columns(2).spacing([14.0, 4.0]).show(ui, |ui| {
        for (label, value, name, whole) in [
            ("Type", d.kind, "type", None),
            ("Location", location.as_str(), "location", Some(d.location.as_str())),
            ("Refreshed", d.refreshed.as_str(), "refreshed", None),
            ("Total Rows", total.as_str(), "total", None),
            ("Linked Rows", linked.as_str(), "linked", None),
        ] {
            ui.label(words(label).color(t.text_dim));
            let said = ui.add(egui::Label::new(words(value).color(t.text)).sense(Sense::hover()));
            seen.push((format!("externaldata.source.{name}"), said.rect, true));
            if let Some(path) = whole.filter(|path| *path != value) {
                said.on_hover_text(path);
            }
            ui.end_row();
        }
    });
}

/// The box for the display name. → whether Enter was pressed in it.
fn name_box(ui: &mut Ui, t: &Tokens, d: &mut SourceProperties, seen: &mut Seen) -> bool {
    let typed = TextEdit::singleline(&mut d.name)
        .id_salt("external_data_source_name")
        .font(theme::font(size::LABEL))
        .text_color(t.text)
        .desired_width(ui.available_width())
        .char_limit(MAX_NAME_CHARS)
        .show(ui)
        .response;
    typed.widget_info(|| WidgetInfo::labeled(egui::Role::TextInput, true, "Source display name"));
    seen.push(("externaldata.source.name".to_owned(), typed.rect, true));
    typed.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter))
}

/// The three choices for linking a row to a shape that holds another row of the data set.
fn replace_choices(ui: &mut Ui, t: &Tokens, d: &mut SourceProperties, seen: &mut Seen) {
    for (rule, label, name) in [
        (LinkReplace::Prompt, "Prompt on existing link", "prompt"),
        (LinkReplace::Always, "Always replace existing links", "always"),
        (LinkReplace::Never, "Never replace existing links", "never"),
    ] {
        let on = d.rule == rule;
        let choice = ui.add(egui::RadioButton::new(on, words(label).color(t.text)));
        choice.widget_info(|| WidgetInfo::selected(egui::Role::RadioButton, true, on, label));
        seen.push((format!("externaldata.source.replace.{name}"), choice.rect, true));
        if choice.clicked() {
            d.rule = rule;
        }
    }
}

/// Help, OK and Cancel. → the one of the last two that was pressed.
fn buttons(ui: &mut Ui, seen: &mut Seen) -> Option<Press> {
    let mut pressed = None;
    ui.horizontal(|ui| {
        crate::widgets::dialog_help(ui, "source_properties", None);
        for (label, name, press) in [("OK", "externaldata.source.ok", Press::Ok), ("Cancel", "externaldata.source.cancel", Press::Cancel)] {
            let button = ui.add(egui::Button::new(words(label)).min_size(vec2(84.0, 26.0)));
            seen.push((name.to_owned(), button.rect, true));
            if button.clicked() {
                pressed = Some(press);
            }
        }
    });
    pressed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_location_loses_its_middle_and_keeps_the_ends() {
        assert_eq!(middle_cut("/home/ada/parts.csv", 56), "/home/ada/parts.csv");
        let cut = middle_cut("/home/ada/a-very-long-folder-name/another-long-folder/and-one-more/parts-list-2026.csv", 30);
        assert_eq!(cut.chars().count(), 30);
        assert!(cut.starts_with("/home/ada/a") && cut.ends_with("-2026.csv") && cut.contains('\u{2026}'), "{cut}");
        assert_eq!(middle_cut("", 0), "");
        assert_eq!(middle_cut("abc", 0).chars().count(), 1, "nothing is left of the ends, only the ellipsis");
        assert_eq!(middle_cut("åäö-日本語-ñ", 5).chars().count(), 5, "characters, not bytes");
    }

    #[test]
    fn the_time_refreshed_is_told_in_the_zone_given_and_a_missing_one_is_never() {
        let utc = jiff::tz::TimeZone::UTC;
        let plus_five = jiff::tz::TimeZone::fixed(jiff::tz::Offset::from_seconds(5 * 3_600).unwrap());
        assert_eq!(refreshed_words(Some("2026-12-11T08:30:00"), &utc), "2026-12-11 08:30");
        assert_eq!(refreshed_words(Some("2026-12-11T23:30:00"), &plus_five), "2026-12-12 04:30", "across midnight");
        assert_eq!(refreshed_words(Some("2026-12-11T08:30:00Z"), &utc), "2026-12-11 08:30");
        assert_eq!(refreshed_words(None, &utc), "Never");
        assert_eq!(refreshed_words(Some("  "), &utc), "Never");
        assert_eq!(refreshed_words(Some("last Tuesday"), &utc), "last Tuesday", "a text that is no time stays as it is");
    }
}
