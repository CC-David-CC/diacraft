//! Types and Units: how a column's values become shape data. The dialog is a draft over Column Settings (`column_settings.rs`): its OK hands the choice to the draft of
//! that dialog, which sends it with `data.columns` when its own OK is pressed, and its Cancel discards it.
//!
//! **Which fields are live** follows the type chosen, at once (the table). A greyed list says None, but Duration units says Days, and Calendar is empty while the type is a
//! string. The Calendar and the Language boxes are the Define Shape Data dialog's.
//!
//! **The Type list follows the column** (census, 2026-12-13): the type the column has in the drawing comes first, marked "(default)", and the others follow in alphabetical order.
//! Choosing another type moves nothing in the list while the dialog is open. The order of the units is the one the same census read. **Provisional** until their codes are read: the three
//! angle forms, which are listed greyed (`diacraft_engine::data_units`).

use std::sync::Arc;

use diacraft_engine::data_units::{DEFAULT_DURATION_UNIT, DURATION_UNITS, DataUnit, NUMBER_UNITS, UnitCode};
use diacraft_engine::doc::data_sets::{Column, ColumnType};
use diacraft_engine::draw::shapedata::offered_calendars;
use egui::{Context, Id, Key, Modifiers, RichText, Ui, WidgetInfo, vec2};
use serde_json::{Map, Value, json};

use super::currency_names::currencies;
use crate::app::DiacraftApp;
use crate::language_list::{LanguageBox, language_box, languages};
use crate::shape_data::{CalendarBox, calendar_combo, calendar_shown};
use crate::theme::{self, Tokens, size};

/// The types the Type list offers every column, in alphabetical order (census, 2026-12-13); the column's own comes before them ([`offered_types`]).
const TYPES: [ColumnType; 6] =
    [ColumnType::Boolean, ColumnType::Currency, ColumnType::Date, ColumnType::Duration, ColumnType::Number, ColumnType::String];

/// What a greyed list says.
const NONE: &str = "None";

/// The room the popup of a list has, so that all the units show at once on a window tall enough.
const POPUP_H: f32 = 520.0;

/// What the Type list and its box call `kind` for a column whose own type is `own`.
fn type_words(kind: ColumnType, own: ColumnType) -> String {
    let name = match kind {
        ColumnType::String => "String",
        ColumnType::Boolean => "Boolean",
        ColumnType::Currency => "Currency",
        ColumnType::Date => "Date",
        ColumnType::Duration => "Duration",
        ColumnType::Number => "Number",
        ColumnType::FixedList => "Fixed list",
        ColumnType::VariableList => "Variable list",
    };
    if kind == own { format!("{name} (default)") } else { name.to_owned() }
}

/// The types the Type list offers a column whose own type is `own`, in its order: its own, and then the others by name. A list type, which only a file gives a column, is offered to
/// the column that has it (ours).
fn offered_types(own: ColumnType) -> impl Iterator<Item = ColumnType> {
    std::iter::once(own).chain(TYPES.into_iter().filter(move |kind| *kind != own))
}

/// The words a units list gives the unit `code`, or the code where it names none of them (a unit a file gave).
fn unit_name(list: &[DataUnit], code: &str) -> String {
    let found = list.iter().find(|u| matches!(u.code, UnitCode::Code(c) if c.eq_ignore_ascii_case(code)));
    found.map_or_else(|| code.to_owned(), |u| u.name.to_owned())
}

/// What a column's type and its settings are, as the dialog holds them: each field holds what the dialog would show if its type were chosen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Typing {
    pub kind: ColumnType,
    /// A number column's unit by its code, `None` for a plain number.
    pub unit: Option<String>,
    /// A duration column's unit by its code.
    pub duration: String,
    /// A currency column's currency by its code.
    pub currency: String,
    pub calendar: u32,
    /// The language tag shown.
    pub language: String,
    pub hyperlink: bool,
}

impl Typing {
    /// What the dialog shows for `column`. A column with no language shows the drawing's, and a currency column with no code the first of the list.
    pub(super) fn of(column: &Column, drawing_language: &str, first_currency: &str) -> Typing {
        let held = |kind: ColumnType| column.kind == kind;
        let unit = column.unit.as_deref().map(str::to_owned);
        Typing {
            kind: column.kind,
            unit: unit.clone().filter(|_| held(ColumnType::Number)),
            duration: unit.filter(|_| held(ColumnType::Duration)).unwrap_or_else(|| DEFAULT_DURATION_UNIT.to_owned()),
            currency: column.currency.as_deref().filter(|_| held(ColumnType::Currency)).unwrap_or(first_currency).to_owned(),
            calendar: column.calendar.filter(|_| held(ColumnType::Date)).unwrap_or(0),
            language: column.language().unwrap_or(drawing_language).to_owned(),
            hyperlink: column.hyperlink && held(ColumnType::String),
        }
    }

    /// Puts in `params` the keys of `data.columns` that take `column` to this typing: `type` when it is another, and, of the keys the type reads, those whose value is not the one
    /// the column holds. `shown` is what the dialog showed when it opened for the column: a language not changed there is left as it is.
    pub(super) fn write(&self, column: &Column, shown: &Typing, params: &mut Map<String, Value>) {
        let mut put = |key: &str, value: Value| {
            params.insert(key.to_owned(), value);
        };
        if self.kind != column.kind {
            put("type", json!(self.kind.word()));
        }
        let language = (self.language != shown.language).then(|| json!(self.language));
        match self.kind {
            ColumnType::Number => {
                if self.unit.as_deref() != column.unit.as_deref() {
                    put("unit", json!(self.unit));
                }
            }
            ColumnType::Duration => {
                // A duration column with no unit is in days already.
                let held = column.unit.as_deref().unwrap_or(DEFAULT_DURATION_UNIT);
                if !held.eq_ignore_ascii_case(&self.duration) {
                    put("unit", json!(self.duration));
                }
            }
            ColumnType::Currency => {
                if column.currency.as_deref() != Some(self.currency.as_str()) {
                    put("currency", json!(self.currency));
                }
            }
            ColumnType::Date => {
                if self.calendar != column.calendar.unwrap_or(0) {
                    put("calendar", json!(self.calendar));
                }
                if let Some(language) = language {
                    put("lang_id", language);
                }
            }
            ColumnType::String => {
                if let Some(language) = language {
                    put("lang_id", language);
                }
                if self.hyperlink != column.hyperlink {
                    put("hyperlink", json!(self.hyperlink));
                }
            }
            ColumnType::FixedList | ColumnType::VariableList => {
                if let Some(language) = language {
                    put("lang_id", language);
                }
            }
            ColumnType::Boolean => {}
        }
    }
}

/// Which fields of the dialog are live for a type (the table; the two list types read a language, as their shape data types do).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Live {
    units: bool,
    duration: bool,
    currency: bool,
    calendar: bool,
    language: bool,
    hyperlink: bool,
}

fn live(kind: ColumnType) -> Live {
    Live {
        units: kind == ColumnType::Number,
        duration: kind == ColumnType::Duration,
        currency: kind == ColumnType::Currency,
        calendar: kind == ColumnType::Date,
        language: matches!(kind, ColumnType::String | ColumnType::FixedList | ColumnType::VariableList | ColumnType::Date),
        hyperlink: kind == ColumnType::String,
    }
}

/// The Types and Units dialog, while it is open.
pub(super) struct TypesUnits {
    /// The line of Column Settings it is for.
    pub line: usize,
    /// The column's name, as Column Settings shows it.
    column: String,
    /// The type the column has in the drawing, which the Type list names first.
    own: ColumnType,
    pub draft: Typing,
    calendars: Vec<(u32, String)>,
    languages: Arc<Vec<(String, String)>>,
    currencies: Arc<Vec<(&'static str, &'static str)>>,
    /// What is typed in the Language list's find box.
    filter: String,
}

/// What the dialog was told in a frame.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Outcome {
    Open,
    Chosen,
    Cancelled,
}

type Seen = Vec<(String, egui::Rect, bool)>;

fn words(text: impl Into<String>) -> RichText {
    RichText::new(text).font(theme::font(size::LABEL))
}

/// A box that holds a list: its name among the elements and for assistive technology, what it says, whether it applies (one that does not is greyed) and its width.
struct ListBox<'a> {
    name: &'static str,
    label: &'a str,
    shown: &'a str,
    enabled: bool,
    width: f32,
}

/// Draws a list box. `entries` draws the rows of its popup.
fn list_box(ui: &mut Ui, this: &ListBox<'_>, seen: &mut Seen, entries: impl FnOnce(&mut Ui, &mut Seen)) {
    let out = ui
        .add_enabled_ui(this.enabled, |ui| {
            let combo = egui::ComboBox::from_id_salt(this.name).selected_text(words(this.shown)).width(this.width).height(POPUP_H);
            combo.show_ui(ui, |ui| entries(ui, seen))
        })
        .inner;
    out.response.widget_info(|| {
        let mut info = WidgetInfo::labeled(egui::Role::ComboBox, this.enabled, this.label);
        info.current_text_value = Some(this.shown.to_owned());
        info
    });
    seen.push((this.name.to_owned(), out.response.rect, this.enabled));
}

/// One row of a list's popup. → whether it was pressed.
fn entry(ui: &mut Ui, name: String, text: &str, chosen: bool, enabled: bool, seen: &mut Seen) -> bool {
    let row = ui.add_enabled(enabled, egui::Button::selectable(chosen, words(text)).min_size(vec2(160.0, 18.0)));
    seen.push((name, row.rect, enabled));
    row.clicked()
}

impl TypesUnits {
    /// The dialog for the column of line `line`, which Column Settings calls `name`, showing `draft`. `held` is the column as the drawing has it: its type is the one the Type list names
    /// first, and its calendar is offered beside Gregorian.
    pub(super) fn new(line: usize, name: &str, draft: Typing, held: &Column) -> TypesUnits {
        TypesUnits {
            line,
            column: name.to_owned(),
            own: held.kind,
            draft,
            calendars: offered_calendars(held.calendar).into_iter().map(|(code, name)| (code, name.to_owned())).collect(),
            languages: Arc::new(languages()),
            currencies: Arc::new(currencies()),
            filter: String::new(),
        }
    }

    /// What the Measurement units box says.
    fn units_shown(&self) -> String {
        match self.draft.unit.as_deref().filter(|_| live(self.draft.kind).units) {
            None => NONE.to_owned(),
            Some(code) => unit_name(&NUMBER_UNITS, code),
        }
    }

    /// What the Duration units box says.
    fn duration_shown(&self) -> String {
        let code = if live(self.draft.kind).duration { self.draft.duration.as_str() } else { DEFAULT_DURATION_UNIT };
        unit_name(&DURATION_UNITS, code)
    }

    /// What the Currency box says.
    fn currency_shown(&self) -> String {
        if !live(self.draft.kind).currency {
            return NONE.to_owned();
        }
        let found = self.currencies.iter().find(|(code, _)| *code == self.draft.currency);
        found.map_or_else(|| self.draft.currency.clone(), |(_, name)| (*name).to_owned())
    }

    /// What the Calendar box says.
    fn calendar_words(&self) -> String {
        if live(self.draft.kind).calendar {
            calendar_shown(&self.calendars, self.draft.calendar)
        } else if self.draft.kind == ColumnType::String {
            String::new()
        } else {
            NONE.to_owned()
        }
    }

    /// What the Language box says.
    fn language_shown(&self) -> String {
        if !live(self.draft.kind).language {
            return NONE.to_owned();
        }
        let found = self.languages.iter().find(|(tag, _)| *tag == self.draft.language);
        found.map_or_else(|| self.draft.language.clone(), |(_, name)| name.clone())
    }

    /// What the window state says of the dialog: the type, what each box says and which of them are live.
    pub(super) fn state(&self) -> Value {
        let live = live(self.draft.kind);
        json!({
            "type": self.draft.kind.word(),
            "units": self.units_shown(),
            "durationUnits": self.duration_shown(),
            "currency": self.currency_shown(),
            "calendar": self.calendar_words(),
            "language": self.language_shown(),
            "hyperlink": live.hyperlink && self.draft.hyperlink,
            "live": {
                "units": live.units,
                "durationUnits": live.duration,
                "currency": live.currency,
                "calendar": live.calendar,
                "language": live.language,
                "hyperlink": live.hyperlink,
            },
        })
    }

    fn type_row(&mut self, ui: &mut Ui, t: &Tokens, width: f32, seen: &mut Seen) {
        ui.label(words("Type").color(t.text));
        let own = self.own;
        let shown = type_words(self.draft.kind, own);
        let kind = &mut self.draft.kind;
        list_box(ui, &ListBox { name: "types.type", label: "Type", shown: &shown, enabled: true, width }, seen, |ui, seen| {
            for offered in offered_types(own) {
                if entry(ui, format!("types.type.{}", offered.word()), &type_words(offered, own), *kind == offered, true, seen) {
                    *kind = offered;
                }
            }
        });
        ui.end_row();
    }

    fn units_row(&mut self, ui: &mut Ui, t: &Tokens, width: f32, seen: &mut Seen) {
        ui.label(words("Measurement units").color(t.text));
        let shown = self.units_shown();
        let enabled = live(self.draft.kind).units;
        let unit = &mut self.draft.unit;
        let this = ListBox { name: "types.units", label: "Measurement units", shown: &shown, enabled, width };
        list_box(ui, &this, seen, |ui, seen| {
            for (at, offered) in NUMBER_UNITS.iter().enumerate() {
                let (code, known) = match offered.code {
                    UnitCode::Plain => (None, true),
                    UnitCode::Code(code) => (Some(code), true),
                    UnitCode::Unknown => (None, false),
                };
                let chosen = known && unit.as_deref() == code;
                if entry(ui, format!("types.units.{at}"), offered.name, chosen, known, seen) {
                    *unit = code.map(str::to_owned);
                }
            }
        });
        ui.end_row();
    }

    fn duration_row(&mut self, ui: &mut Ui, t: &Tokens, width: f32, seen: &mut Seen) {
        ui.label(words("Duration units").color(t.text));
        let shown = self.duration_shown();
        let enabled = live(self.draft.kind).duration;
        let duration = &mut self.draft.duration;
        let this = ListBox { name: "types.duration", label: "Duration units", shown: &shown, enabled, width };
        list_box(ui, &this, seen, |ui, seen| {
            for (at, offered) in DURATION_UNITS.iter().enumerate() {
                let UnitCode::Code(code) = offered.code else { continue };
                if entry(ui, format!("types.duration.{at}"), offered.name, duration.eq_ignore_ascii_case(code), true, seen) {
                    code.clone_into(duration);
                }
            }
        });
        ui.end_row();
    }

    fn currency_row(&mut self, ui: &mut Ui, t: &Tokens, width: f32, seen: &mut Seen) {
        ui.label(words("Currency").color(t.text));
        let shown = self.currency_shown();
        let enabled = live(self.draft.kind).currency;
        let currencies = Arc::clone(&self.currencies);
        let chosen = &mut self.draft.currency;
        let this = ListBox { name: "types.currency", label: "Currency", shown: &shown, enabled, width };
        list_box(ui, &this, seen, |ui, seen| {
            for (code, name) in currencies.iter() {
                if entry(ui, format!("types.currency.{code}"), name, chosen.as_str() == *code, true, seen) {
                    (*code).clone_into(chosen);
                }
            }
        });
        ui.end_row();
    }

    fn calendar_row(&mut self, ui: &mut Ui, t: &Tokens, width: f32, seen: &mut Seen) {
        ui.label(words("Calendar").color(t.text));
        let enabled = live(self.draft.kind).calendar;
        let this = CalendarBox {
            name: "types.calendar",
            calendars: &self.calendars,
            chosen: enabled.then_some(self.draft.calendar),
            shown: self.calendar_words(),
            enabled,
            width,
        };
        if let Some(code) = calendar_combo(ui, &this, seen) {
            self.draft.calendar = code;
        }
        ui.end_row();
    }

    fn language_row(&mut self, ui: &mut Ui, t: &Tokens, width: f32, seen: &mut Seen) {
        ui.label(words("Language").color(t.text));
        let enabled = live(self.draft.kind).language;
        let this = LanguageBox {
            name: "types.language",
            languages: &self.languages,
            kept: [Some(&self.draft.language), None],
            chosen: Some(if enabled { self.draft.language.as_str() } else { NONE }),
            enabled,
            width,
        };
        if let Some(tag) = language_box(ui, &this, &mut self.filter, seen) {
            self.draft.language = tag;
        }
        ui.end_row();
    }

    fn hyperlink_row(&mut self, ui: &mut Ui, t: &Tokens, seen: &mut Seen) {
        ui.label(words("Hyperlink").color(t.text));
        let enabled = live(self.draft.kind).hyperlink;
        let mut on = enabled && self.draft.hyperlink;
        let tick = ui.add_enabled(enabled, egui::Checkbox::new(&mut on, ""));
        tick.widget_info(|| WidgetInfo::selected(egui::Role::CheckBox, enabled, on, "Hyperlink"));
        seen.push(("types.hyperlink".to_owned(), tick.rect, enabled));
        if tick.changed() {
            self.draft.hyperlink = on;
        }
        ui.end_row();
    }
}

impl DiacraftApp {
    /// Draws Types and Units over the window. → what it was told.
    pub(super) fn types_units_dialog(&mut self, ctx: &Context, t: Tokens, d: &mut TypesUnits) -> Outcome {
        let width = (ctx.content_rect().width() - 80.0).clamp(300.0, 440.0);
        let box_w = (width - 150.0).max(130.0);
        let mut outcome = Outcome::Open;
        // A list that is open closes on Escape in the frame it is pressed, before the dialog could see it: whether one is open is asked before the dialog is drawn.
        let list_open = egui::Popup::is_any_open(ctx);
        if !list_open && ctx.memory(|m| m.focused().is_none()) && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
            outcome = Outcome::Chosen;
        }
        let mut seen = Seen::new();
        let modal = egui::Modal::new(Id::unique("types_and_units_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            ui.label(words("Types and Units").font(theme::font(size::TAB + 1.0)).color(t.text));
            ui.add(egui::Label::new(words(format!("Column: {}", diacraft_engine::shown(&d.column, 60))).color(t.text_dim)).truncate());
            ui.add_space(8.0);
            egui::Grid::new("types_and_units").num_columns(2).spacing(vec2(10.0, 6.0)).show(ui, |ui| {
                d.type_row(ui, &t, box_w, &mut seen);
                d.units_row(ui, &t, box_w, &mut seen);
                d.duration_row(ui, &t, box_w, &mut seen);
                d.currency_row(ui, &t, box_w, &mut seen);
                d.calendar_row(ui, &t, box_w, &mut seen);
                d.language_row(ui, &t, box_w, &mut seen);
                d.hyperlink_row(ui, &t, &mut seen);
            });
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                crate::widgets::dialog_help(ui, "types_and_units", None);
                for (label, name, then) in [("OK", "types.ok", Outcome::Chosen), ("Cancel", "types.cancel", Outcome::Cancelled)] {
                    let button = ui.add(egui::Button::new(words(label)).min_size(vec2(84.0, 26.0)));
                    seen.push((name.to_owned(), button.rect, true));
                    if button.clicked() {
                        outcome = then;
                    }
                }
            });
        });
        crate::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        if !list_open && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            outcome = Outcome::Cancelled;
        }
        outcome
    }
}
