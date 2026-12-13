//! The Define Shape Data dialog and the question a drop asks: Data, Show/Hide, Shape Data Window, and the shape's right-click menu, Data, Define Shape Data
//! ("Fields are added with right-click, Data, **Define Shape Data** (dialog: New, then Label, Type, Format, Prompt, and OK; the Format choices follow the chosen type; the
//! Prompt shows when the pointer rests on a field)").
//!
//! **The same dialog defines a shape data set**: the Define... button of the Shape Data Sets window opens it on the chosen set's fields, titled with the set's
//! name, and OK sends one `shapedata.set_define`. The shapes the set was applied to do not change.
//!
//! **The dialog works on a draft**, as the Hyperlinks and Layer Properties dialogs do: nothing is sent until OK, and then **one `shapedata.define`** (one undo step, "Define shape data") with the
//! whole list: a field kept by its row name, a field made here with none, and a field left out taken away. The list on the left holds every field of the one shape selected, **hidden ones too**
//! (the dialog is where a hidden field is shown again), in the order the Shape Data window lists them; **New** and **Delete** change it. The boxes at the right are the chosen field's, in this order:
//! **Label**, **Type** (the engine's eight types; a row whose `Type` cell holds another number says **Unknown (n)**), **Language**, **Format** with the **List formats** button beside it (a list's
//! `Format` is its items, apart at semicolons), **Calendar**, **Value**, **Prompt** and the boxes **Hidden** and **Ask on drop** (the `Verify` cell). A refusal of the engine is said in the
//! dialog, which stays open. **A box that is not changed sends nothing**, and **a box that is greyed sends nothing**: a type, a value, a language and a calendar the person leaves
//! are kept as the file wrote them, so a `Type` the dialog does not know or a language a file holds as a number survives an OK.
//!
//! * **Developer mode** (the setting of File, Options, Advanced) shows the **Name** box (the row's name, formulas read it as `Prop.<name>`: typed for a
//!   field made here, and read-only for one the shape has, since a row is never renamed), the **Sort key** box, the list's **Name** and **Sort Key** columns and the buttons **Move Up** and
//!   **Move Down**. With it off none of them is there, and a field made here is named from its label.
//! * **What is live for a type** is the engine's answer (`shapedata.types`): a control that does not apply is shown greyed, and a type the dialog does not know has a string's. The
//!   dialog asks each time it opens, because a number's examples in the List formats menu are in the unit of the shape's page and a date field's Calendar list holds the calendar it has.
//! * **Language** is a list of every language by its English name; a text a file holds that the list does not (such as 1033) has an
//!   entry of its own. A field made here shows the drawing's language, and OK writes it when the box is live. **Calendar** is a list of Gregorian and the calendar the field holds.
//! * **Move Up and Move Down** change the order by the sort key ("fields with a SortKey list first in that order... Rows themselves cannot be moved"): the two fields change places
//!   in the list, and **every field's sort key is written as its place, `0001`, `0002` and so on** (ours: the keys are compared as text, so they are padded to four digits; a list of more than 9,999
//!   fields cannot be held, and the engine holds at most 512).
//!
//! **Ask on drop** ("with Ask on drop set on a field, creating, duplicating or copying the shape prompts for its value"): after a master is dropped by the Shapes window, the
//! window asks `shapedata.list` for the new shape, and when a field has the box ticked a small **Shape Data** card lists those fields with an editor of their type. **OK** sends one `shapedata.set`
//! of the values changed (its own undo step, after the drop's), and **Cancel** leaves the shape as it was dropped. Creating by a paste or a duplicate does not ask yet: the specifications
//! name them, and the window has no place yet where they end.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::sync::Arc;

use diacraft_engine::doc::lang;
use diacraft_engine::draw::shapedata::{MAX_FIELDS, MAX_NAME_CHARS, calendar_name};
use diacraft_engine::{EngineError, Result};
use egui::{Align2, Context, CornerRadius, Id, Key, Modifiers, RichText, Sense, Stroke, StrokeKind, TextEdit, Ui, vec2};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::insert_links::{MAX_CHARS, ROW_H, edit_row, heading, list_row};
use crate::language_list::{LanguageBox, language_box, languages};
use crate::theme::{self, Tokens, size};

/// What the dialogs of Shape Data keep.
#[derive(Default)]
pub struct DataState {
    pub define: Option<DefineDialog>,
    pub ask: Option<AskDialog>,
    /// The Add Shape Data Set dialog (`data_set_dialogs.rs`).
    pub add_set: Option<crate::data_set_dialogs::AddSetDialog>,
    /// The set the Delete question asks about.
    pub delete_set: Option<String>,
    /// The message that a shape's Shape Data definitions are protected is up (`data_set_dialogs.rs`): Delete or Apply was refused by `LockCustProp`.
    pub set_protected: bool,
}

/// A type of the Define dialog's list, as the engine gives it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TypeInfo {
    id: String,
    label: String,
    list: bool,
    /// The menu of the List formats button: the picture a pick writes and its words.
    formats: Vec<(String, String)>,
    live: Live,
}

/// Which of the Language, Calendar and List formats controls apply to a type (`shapedata.types`, `live`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Live {
    language: bool,
    calendar: bool,
    list_formats: bool,
}

/// What `shapedata.types` offered a dialog when it opened.
#[derive(Clone, Debug, Default)]
struct Offered {
    /// The eight types, whose number examples are in the unit of the shape's page.
    types: Vec<TypeInfo>,
    /// The Calendar list of a date field by the calendar the field holds ([`calendar_key`]), `(number, name)`.
    calendars: BTreeMap<u32, Vec<(u32, String)>>,
}

impl Offered {
    /// The type `kind` names, or a string's for a type the engine does not list.
    fn type_of(&self, kind: &str) -> Option<&TypeInfo> {
        self.types.iter().find(|t| t.id == kind).or_else(|| self.types.iter().find(|t| t.id == "string"))
    }

    /// The controls that apply to a field of the type `kind`.
    fn live(&self, kind: &str) -> Live {
        self.type_of(kind).map_or_else(Live::default, |t| t.live)
    }
}

/// The calendar a field holds, as its Calendar list is asked for: its number when the engine names it, and 0 for none or for a number past the table, whose list is the same.
fn calendar_key(held: Option<u32>) -> u32 {
    held.filter(|n| calendar_name(*n).is_some()).unwrap_or(0)
}

/// A field of the draft: a row of the shape as it was (`row`), or one made in the dialog.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Draft {
    pub row: Option<String>,
    /// The name of a field made here.
    pub name: String,
    pub label: String,
    /// The type's word (`unknown` for a `Type` cell that holds no number of the eight), and the word it had when the dialog opened: a type that is not changed is not sent.
    pub kind: String,
    pub was_kind: String,
    /// The whole number the row's `Type` cell holds, for a type the dialog does not know.
    pub type_code: Option<i64>,
    pub format: String,
    pub value: String,
    /// The value the row had when the dialog opened: a value that is not changed is not sent.
    pub was_value: String,
    pub prompt: String,
    pub sort_key: String,
    pub invisible: bool,
    pub ask: bool,
    /// The `LangID` cell's text, and what it was when the dialog opened.
    pub lang_id: String,
    pub was_lang_id: String,
    /// The calendar's number, and what it was when the dialog opened.
    pub calendar: Option<u32>,
    pub was_calendar: Option<u32>,
}

impl Draft {
    /// A field made in the dialog, whose Language box shows the drawing's language `language`.
    fn made(language: &str) -> Draft {
        Draft {
            row: None,
            name: String::new(),
            label: String::new(),
            kind: "string".to_owned(),
            was_kind: "string".to_owned(),
            type_code: Some(0),
            format: String::new(),
            value: String::new(),
            was_value: String::new(),
            prompt: String::new(),
            sort_key: String::new(),
            invisible: false,
            ask: false,
            lang_id: language.to_owned(),
            was_lang_id: String::new(),
            calendar: None,
            was_calendar: None,
        }
    }

    fn of(field: &Value) -> Draft {
        let text = |key: &str| field.get(key).and_then(Value::as_str).unwrap_or("").to_owned();
        let calendar = field.get("calendar").and_then(Value::as_u64).and_then(|n| u32::try_from(n).ok());
        // A value that shows nothing is typed as nothing (a date never set holds a plain 0); a truth value is typed as its words, the others as the engine stores them (which a person can type
        // back whatever the format shows).
        let value = if text("shown").is_empty() {
            String::new()
        } else if text("type") == "boolean" {
            text("shown")
        } else {
            text("value")
        };
        Draft {
            row: Some(text("row")),
            name: text("row"),
            label: text("label"),
            kind: text("type"),
            was_kind: text("type"),
            type_code: field.get("type_code").and_then(Value::as_i64),
            format: text("format"),
            was_value: value.clone(),
            value,
            prompt: text("prompt"),
            sort_key: text("sort_key"),
            invisible: field.get("invisible").and_then(Value::as_bool).unwrap_or(false),
            ask: field.get("ask").and_then(Value::as_bool).unwrap_or(false),
            lang_id: text("lang_id"),
            was_lang_id: text("lang_id"),
            calendar,
            was_calendar: calendar,
        }
    }

    /// What the list says of the field.
    fn caption(&self) -> String {
        let mut text = if self.label.trim().is_empty() { "(new field)".to_owned() } else { self.label.trim().to_owned() };
        if self.invisible {
            text.push_str("  (hidden)");
        }
        text
    }

    /// The field as `shapedata.define` takes it: a box of a field the shape has is sent only when it was changed, a box that is greyed for the field's type (`live`) not at all, and the engine
    /// checks what is sent.
    fn json(&self, live: Live) -> Value {
        let new = self.row.is_none();
        let mut map = serde_json::Map::new();
        match &self.row {
            Some(row) => {
                map.insert("row".to_owned(), json!(row));
                // A value that was not typed over is left as it is.
                if self.value != self.was_value {
                    map.insert("value".to_owned(), json!(self.value));
                }
            }
            None => {
                if !self.name.trim().is_empty() {
                    map.insert("name".to_owned(), json!(self.name.trim()));
                }
                map.insert("value".to_owned(), json!(self.value));
            }
        }
        if !self.label.trim().is_empty() || self.row.is_some() {
            map.insert("label".to_owned(), json!(self.label.trim()));
        }
        if new || self.kind != self.was_kind {
            map.insert("type".to_owned(), json!(self.kind));
        }
        map.insert("format".to_owned(), json!(self.format));
        map.insert("prompt".to_owned(), json!(self.prompt));
        map.insert("sort_key".to_owned(), json!(self.sort_key));
        map.insert("invisible".to_owned(), json!(self.invisible));
        map.insert("ask".to_owned(), json!(self.ask));
        if live.language && self.lang_id != self.was_lang_id {
            map.insert("lang_id".to_owned(), json!(self.lang_id.trim()));
        }
        if live.calendar
            && self.calendar != self.was_calendar
            && let Some(n) = self.calendar
        {
            map.insert("calendar".to_owned(), json!(n));
        }
        Value::Object(map)
    }
}

/// What a Define dialog works on: the fields of one shape, or those of a shape data set.
#[derive(Clone, Debug, PartialEq)]
enum Defines {
    Shape(u32),
    Set(String),
}

/// A row name made of a label.
fn name_of(label: &str) -> String {
    let mut out = String::new();
    let mut gap = false;
    for c in label.trim().chars() {
        if c.is_alphanumeric() || c == '_' {
            if gap && !out.is_empty() {
                out.push('_');
            }
            gap = false;
            out.push(c);
        } else {
            gap = true;
        }
    }
    if out.starts_with(|c: char| c.is_ascii_digit()) {
        out.insert(0, '_');
    }
    out.chars().take(MAX_NAME_CHARS).collect()
}

/// The first of `base`, `base_2`, `base_3`... that `taken` (lower case) does not hold.
fn free_name(base: &str, taken: &HashSet<String>) -> String {
    if !taken.contains(&base.to_lowercase()) {
        return base.to_owned();
    }
    let room = MAX_NAME_CHARS.saturating_sub(12);
    let base: String = base.chars().take(room).collect();
    let mut n = 2u64;
    loop {
        let name = format!("{base}_{n}");
        if !taken.contains(&name.to_lowercase()) {
            return name;
        }
        n += 1;
    }
}

/// The first of `base1`, `base2`... that `taken` (lower case) does not hold.
fn free_numbered_name(base: &str, taken: &HashSet<String>) -> String {
    let mut k = 1u64;
    loop {
        let name = format!("{base}{k}");
        if !taken.contains(&name.to_lowercase()) {
            return name;
        }
        k += 1;
    }
}

/// The name `shapedata.define` gives the field `draft`, which is added to the names `taken` (lower case).
fn given_name(draft: &Draft, taken: &mut HashSet<String>) -> String {
    let name = if !draft.name.trim().is_empty() {
        draft.name.trim().to_owned()
    } else {
        let base = name_of(&draft.label);
        if base.is_empty() { free_numbered_name("Property", taken) } else { free_name(&base, taken) }
    };
    taken.insert(name.to_lowercase());
    name
}

/// The Define Shape Data dialog while it is open.
#[derive(Clone, Debug)]
pub struct DefineDialog {
    /// The page of the shape, or for a set the page on view: a number's examples in the List formats menu are in its unit.
    page: u32,
    of: Defines,
    /// The shape's or the set's name, for the title.
    name: String,
    drafts: Vec<Draft>,
    /// The field the boxes show.
    selected: usize,
    offered: Arc<Offered>,
    /// Every language the Language box lists.
    languages: Arc<Vec<(String, String)>>,
    /// What is typed in the find box of the Language list.
    language_filter: String,
    /// The drawing's language, which a field made here shows.
    drawing_language: String,
    /// What the engine refused the last OK with, said in the dialog.
    error: Option<String>,
}

/// A field the drop's question asks for.
#[derive(Clone, Debug, PartialEq)]
struct AskRow {
    row: String,
    label: String,
    kind: String,
    items: Vec<String>,
    prompt: String,
    value: String,
    start: String,
}

/// The question a drop asks, while it is open.
#[derive(Clone, Debug)]
pub struct AskDialog {
    page: u32,
    id: u32,
    /// Remaining shapes in this insertion, discarded with the card if the drawing changes.
    remaining: std::vec::IntoIter<u32>,
    shape: String,
    rows: Vec<AskRow>,
    error: Option<String>,
}

/// What a press in the Define dialog chose, taken after the card is drawn.
#[derive(Default)]
struct Pressed {
    ok: bool,
    cancel: bool,
    new: bool,
    delete: bool,
    up: bool,
    down: bool,
}

/// What a refusal says, without the name of the command that gave it: the words the person reads in the pane and the dialogs.
pub(crate) fn words(error: &EngineError) -> String {
    match error {
        EngineError::BadParams { msg, .. }
        | EngineError::Failed { msg, .. }
        | EngineError::StencilUnavailable { msg, .. }
        | EngineError::NotLoaded { msg, .. } => msg.clone(),
        other => other.to_string(),
    }
}

fn bad(cmd: &str, msg: impl Into<String>) -> EngineError {
    EngineError::BadParams { cmd: cmd.to_owned(), msg: msg.into() }
}

impl DiacraftApp {
    /// The dialogs' state for the window state and the tests: `null` when closed, else the shape, the fields and the one chosen.
    pub(crate) fn shape_data_state(&self) -> Value {
        let define = self.ui.shape_data.define.as_ref().map(|d| {
            let (id, set) = match &d.of {
                Defines::Shape(id) => (Some(*id), None),
                Defines::Set(name) => (None, Some(name.as_str())),
            };
            json!({
                "id": id,
                "set": set,
                "page": d.page,
                "selected": d.selected,
                "error": d.error,
                "fields": d.drafts.iter().map(|f| json!({
                    "row": f.row, "name": f.name, "label": f.label, "type": f.kind, "format": f.format, "value": f.value, "prompt": f.prompt,
                    "sort_key": f.sort_key, "invisible": f.invisible, "ask": f.ask, "lang_id": f.lang_id, "calendar": f.calendar,
                })).collect::<Vec<_>>(),
            })
        });
        let ask = self.ui.shape_data.ask.as_ref().map(|d| {
            json!({
                "id": d.id,
                "page": d.page,
                "error": d.error,
                "fields": d.rows.iter().map(|r| json!({"row": r.row, "label": r.label, "type": r.kind, "value": r.value})).collect::<Vec<_>>(),
            })
        });
        json!({
            "define": define,
            "ask": ask,
            "addSet": self.add_data_set_state(),
            "deleteSet": self.ui.shape_data.delete_set,
            "setProtected": self.ui.shape_data.set_protected,
        })
    }

    /// Whether Define Shape Data can run now, and if not why.
    pub(crate) fn define_data_enabled(&self) -> std::result::Result<(), String> {
        self.command_enabled("shapedata.define")?;
        if self.one_shape_selected().is_none() {
            return Err("select one shape to define its shape data".to_owned());
        }
        Ok(())
    }

    /// What `shapedata.types` offers a dialog on the shape's page `page` with the fields `drafts`: asked each time the dialog opens, because a number's examples are in the unit of the page and
    /// a date field's Calendar list holds the calendar the field has. One question for the page, and one more for each other calendar the fields hold (the table has fourteen).
    fn data_types(&mut self, page: u32, drafts: &[Draft]) -> Offered {
        let text = |v: &Value, key: &str| v.get(key).and_then(Value::as_str).unwrap_or("").to_owned();
        let calendars_of = |answer: &Value| -> Vec<(u32, String)> {
            let named = |c: &Value| -> Option<(u32, String)> { Some((u32::try_from(c.get("code").and_then(Value::as_u64)?).ok()?, text(c, "name"))) };
            answer.get("date_calendars").and_then(Value::as_array).map(|list| list.iter().filter_map(named).collect()).unwrap_or_default()
        };
        let mut offered = Offered::default();
        if let Ok(answer) = self.session.execute("shapedata.types", &json!({"page": page})) {
            offered.types = answer.get("types").and_then(Value::as_array).map_or_else(Vec::new, |list| {
                list.iter()
                    .map(|t| {
                        let live = |key: &str| t.get("live").and_then(|l| l.get(key)).and_then(Value::as_bool).unwrap_or(false);
                        TypeInfo {
                            id: text(t, "id"),
                            label: text(t, "label"),
                            list: t.get("list").and_then(Value::as_bool).unwrap_or(false),
                            formats: t
                                .get("formats")
                                .and_then(Value::as_array)
                                .map(|f| f.iter().map(|p| (text(p, "picture"), text(p, "label"))).collect())
                                .unwrap_or_default(),
                            live: Live { language: live("language"), calendar: live("calendar"), list_formats: live("list_formats") },
                        }
                    })
                    .collect()
            });
            offered.calendars.insert(0, calendars_of(&answer));
        }
        let held: BTreeSet<u32> = drafts.iter().map(|d| calendar_key(d.was_calendar)).filter(|n| *n != 0).collect();
        for calendar in held {
            if let Ok(answer) = self.session.execute("shapedata.types", &json!({"page": page, "calendar": calendar})) {
                offered.calendars.insert(calendar, calendars_of(&answer));
            }
        }
        offered
    }

    /// Opens the dialog for the one shape selected: its fields are asked of the engine, hidden ones too. An open dialog stays as it is.
    pub(crate) fn open_define_shape_data(&mut self) -> Result<()> {
        const ID: &str = "window.defineShapeData";
        if self.ui.shape_data.define.is_some() {
            return Ok(());
        }
        let (page, id) = self.one_shape_selected().ok_or_else(|| bad(ID, "select one shape to define its shape data"))?;
        self.commit_pending_text();
        let answer = self.execute("shapedata.list", &json!({"id": id, "page": page, "hidden": true}))?;
        let drafts = drafts_of(&answer);
        let name = answer.get("name").and_then(Value::as_str).unwrap_or("").to_owned();
        self.show_define_dialog(page, Defines::Shape(id), name, drafts);
        Ok(())
    }

    /// Opens the dialog on the fields of the shape data set `name`. An open dialog stays as it is.
    pub(crate) fn open_define_data_set(&mut self, name: &str) -> Result<()> {
        const ID: &str = "window.defineShapeData";
        if self.ui.shape_data.define.is_some() {
            return Ok(());
        }
        let page = self.current_page().ok_or_else(|| bad(ID, "no document open"))?;
        self.commit_pending_text();
        let answer = self.execute("shapedata.sets", &json!({}))?;
        let set = answer
            .get("sets")
            .and_then(Value::as_array)
            .and_then(|sets| sets.iter().find(|s| s.get("name").and_then(Value::as_str) == Some(name)))
            .ok_or_else(|| bad(ID, format!("the drawing has no shape data set named \"{}\"", diacraft_engine::shown(name, 60))))?;
        let drafts = drafts_of(set);
        self.show_define_dialog(page, Defines::Set(name.to_owned()), name.to_owned(), drafts);
        Ok(())
    }

    fn show_define_dialog(&mut self, page: u32, of: Defines, name: String, drafts: Vec<Draft>) {
        let offered = Arc::new(self.data_types(page, &drafts));
        let drawing_language = self.session.document().map(|doc| lang::document_language(doc, None).to_string()).unwrap_or_default();
        self.ui.shape_data.define = Some(DefineDialog {
            page,
            of,
            name,
            drafts,
            selected: 0,
            offered,
            languages: Arc::new(languages()),
            language_filter: String::new(),
            drawing_language,
            error: None,
        });
    }

    pub(crate) fn close_define_shape_data(&mut self) {
        self.ui.shape_data.define = None;
    }

    /// OK: one `shapedata.define` (or `shapedata.set_define` for a set) with the draft, and the dialog closes; a refusal is said in the dialog, which stays.
    fn apply_define_shape_data(&mut self) {
        let Some(dialog) = self.ui.shape_data.define.clone() else { return };
        let fields: Vec<Value> = dialog.drafts.iter().map(|f| f.json(dialog.offered.live(&f.kind))).collect();
        let sent = match &dialog.of {
            Defines::Shape(id) => self.execute("shapedata.define", &json!({"id": id, "page": dialog.page, "fields": fields})),
            Defines::Set(name) => self.execute("shapedata.set_define", &json!({"name": name, "fields": fields})),
        };
        match sent {
            Ok(_) => self.close_define_shape_data(),
            Err(e) => {
                if let Some(open) = self.ui.shape_data.define.as_mut() {
                    open.error = Some(words(&e));
                }
            }
        }
    }

    pub(crate) fn define_data_dialog(&mut self, ctx: &Context, t: Tokens) {
        let developer = self.developer_mode();
        let Some(mut d) = self.ui.shape_data.define.take() else { return };
        let screen = ctx.content_rect();
        let width = (screen.width() - 60.0).clamp(340.0, 700.0);
        // Developer mode's list has three columns, so it is wider.
        let list_w = if developer { (width * 0.42).clamp(150.0, 300.0) } else { (width * 0.34).clamp(130.0, 210.0) };
        // The boxes of a field are tall: the dialog takes the room the window has, and scrolls where it has less.
        let boxes_h = (screen.height() - 230.0).clamp(220.0, 580.0);
        let mut pressed = Pressed::default();
        // A list that is open closes on Escape in the frame it is pressed, before the dialog could see it: whether one is open is asked before the dialog is drawn.
        let list_open = egui::Popup::is_any_open(ctx);
        if !list_open && ctx.memory(|m| m.focused().is_none()) && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
            pressed.ok = true;
        }
        let mut seen: Vec<(String, egui::Rect, bool)> = Vec::new();
        let modal = egui::Modal::new(Id::unique("define_shape_data_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            let title = if d.name.is_empty() {
                "Define Shape Data".to_owned()
            } else {
                format!("Define Shape Data - {}", diacraft_engine::shown(&d.name, 40))
            };
            ui.label(RichText::new(title).font(theme::font(size::TAB + 1.0)).color(t.text));
            ui.add_space(8.0);
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(list_w);
                    heading(ui, &t, "Fields");
                    if developer {
                        column_header(ui, &t, list_w - 8.0, &mut seen);
                    }
                    // The list takes what the buttons under it, and developer mode's header, leave. It is that tall from the first frame, whatever room the card's
                    // last place left it: a list that grew with the card took more frames to settle the fewer buttons stood under it.
                    let list_h = boxes_h - if developer { 80.0 } else { 30.0 };
                    egui::ScrollArea::vertical()
                        .id_salt("define_data_list")
                        .min_scrolled_height(list_h)
                        .max_height(list_h)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.set_width(list_w - 8.0);
                            ui.spacing_mut().item_spacing.y = 2.0;
                            for (at, draft) in d.drafts.iter().enumerate() {
                                let key = format!("data.field.{at}");
                                let chosen = at == d.selected;
                                let hit = if developer {
                                    column_row(ui, &t, [&draft.caption(), draft.name.trim(), draft.sort_key.trim()], chosen, key, &mut seen)
                                } else {
                                    list_row(ui, &t, &draft.caption(), chosen, key, &mut seen)
                                };
                                if hit {
                                    d.selected = at;
                                }
                            }
                        });
                    ui.add_space(6.0);
                    // Rows of two buttons, as wide as half the list. Move Up and Move Down are developer mode's.
                    let each = ((list_w - 8.0) / 2.0).max(60.0);
                    let rows = [[("New", "data.new", 0), ("Delete", "data.delete", 1)], [("Move Up", "data.up", 2), ("Move Down", "data.down", 3)]];
                    for row in rows.iter().take(if developer { 2 } else { 1 }) {
                        ui.horizontal(|ui| {
                            for &(label, key, press) in row {
                                let enabled = match press {
                                    0 => d.drafts.len() < MAX_FIELDS,
                                    1 => at_least_one(&d),
                                    2 => d.selected > 0,
                                    _ => d.selected + 1 < d.drafts.len(),
                                };
                                let b = ui.add_enabled(
                                    enabled,
                                    egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(each, 24.0)),
                                );
                                seen.push((key.to_owned(), b.rect, enabled));
                                if b.clicked() {
                                    match press {
                                        0 => pressed.new = true,
                                        1 => pressed.delete = true,
                                        2 => pressed.up = true,
                                        _ => pressed.down = true,
                                    }
                                }
                            }
                        });
                    }
                });
                ui.add_space(10.0);
                ui.vertical(|ui| {
                    ui.set_width(width - list_w - 24.0);
                    let boxes = Boxes { offered: Arc::clone(&d.offered), languages: Arc::clone(&d.languages), developer };
                    let selected = d.selected;
                    let none = match d.of {
                        Defines::Shape(_) => "This shape has no shape data. New adds a field.",
                        Defines::Set(_) => "This set has no fields. New adds a field.",
                    };
                    egui::ScrollArea::vertical().id_salt("define_data_boxes").max_height(boxes_h).auto_shrink([false, true]).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        match d.drafts.get_mut(selected) {
                            Some(draft) => field_boxes(ui, &t, draft, &boxes, &mut d.language_filter, &mut seen),
                            None => {
                                ui.label(RichText::new(none).font(theme::font(size::LABEL)).color(t.text_dim));
                            }
                        }
                    });
                });
            });
            if let Some(error) = &d.error {
                ui.add_space(4.0);
                let said = ui.add(egui::Label::new(RichText::new(error.as_str()).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
                seen.push(("data.error".to_owned(), said.rect, true));
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                crate::widgets::dialog_help(ui, "define_shape_data", None);
                for (label, key, ok) in [("OK", "data.ok", true), ("Cancel", "data.cancel", false)] {
                    let b = ui.add(egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
                    seen.push((key.to_owned(), b.rect, true));
                    if b.clicked() {
                        if ok { pressed.ok = true } else { pressed.cancel = true }
                    }
                }
            });
        });
        crate::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        if !list_open && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            pressed.cancel = true;
        }
        // The engine holds at most 512 fields: so does the draft.
        if pressed.new && d.drafts.len() < MAX_FIELDS {
            let mut taken: HashSet<String> = d.drafts.iter().filter_map(|f| f.row.as_deref()).map(str::to_lowercase).collect();
            for made in d.drafts.iter().filter(|f| f.row.is_none()) {
                given_name(made, &mut taken);
            }
            let mut draft = Draft::made(&d.drawing_language);
            draft.label = given_name(&draft, &mut taken);
            d.drafts.push(draft);
            d.selected = d.drafts.len() - 1;
            d.error = None;
        }
        if pressed.delete && d.selected < d.drafts.len() {
            d.drafts.remove(d.selected);
            d.selected = d.selected.min(d.drafts.len().saturating_sub(1));
            d.error = None;
        }
        if (pressed.up && d.selected > 0) || (pressed.down && d.selected + 1 < d.drafts.len()) {
            let to = if pressed.up { d.selected - 1 } else { d.selected + 1 };
            d.drafts.swap(d.selected, to);
            d.selected = to;
            // Every field's sort key is its place: the keys are text, so they are padded to four digits (the dialog's own rule).
            for (n, draft) in d.drafts.iter_mut().enumerate() {
                draft.sort_key = format!("{:04}", n + 1);
            }
            d.error = None;
        }
        self.ui.shape_data.define = Some(d);
        if pressed.cancel {
            self.close_define_shape_data();
        } else if pressed.ok {
            self.apply_define_shape_data();
        }
    }

    /// Asks for the values of the fields of shape `id` that have Ask on drop, when it has any (`shapedata.list`): the card opens over the window.
    pub(crate) fn ask_for_data(&mut self, page: u32, id: u32) {
        self.ask_for_rows(page, id, &[]);
    }

    /// The card for the fields of shape `id` named in `wanted` (in any letter case), or with none named, those that have Ask on drop. Nothing where the shape has none of them, and nothing while the
    /// card is open.
    pub(crate) fn ask_for_rows(&mut self, page: u32, id: u32, wanted: &[&str]) {
        if self.ui.shape_data.ask.is_some() {
            return;
        }
        let Ok(answer) = self.session.execute("shapedata.list", &json!({"id": id, "page": page})) else { return };
        let text = |v: &Value, key: &str| v.get(key).and_then(Value::as_str).unwrap_or("").to_owned();
        let rows: Vec<AskRow> = answer
            .get("fields")
            .and_then(Value::as_array)
            .map(|list| {
                list.iter()
                    .filter(|f| {
                        if wanted.is_empty() {
                            f.get("ask").and_then(Value::as_bool).unwrap_or(false)
                        } else {
                            let row = text(f, "row");
                            wanted.iter().any(|name| name.eq_ignore_ascii_case(&row))
                        }
                    })
                    .map(|f| AskRow {
                        row: text(f, "row"),
                        label: text(f, "label"),
                        kind: text(f, "type"),
                        items: f
                            .get("items")
                            .and_then(Value::as_array)
                            .map(|i| i.iter().filter_map(|s| s.as_str().map(str::to_owned)).collect())
                            .unwrap_or_default(),
                        prompt: text(f, "prompt"),
                        value: text(f, "shown"),
                        start: text(f, "shown"),
                    })
                    .collect()
            })
            .unwrap_or_default();
        if rows.is_empty() {
            return;
        }
        self.ui.shape_data.ask = Some(AskDialog { page, id, remaining: Default::default(), shape: text(&answer, "name"), rows, error: None });
    }

    /// Show the first question in the batch, keeping only the IDs still to check.
    pub(crate) fn ask_for_inserted_data(&mut self, page: u32, mut ids: std::vec::IntoIter<u32>) {
        for id in ids.by_ref() {
            self.ask_for_data(page, id);
            if let Some(card) = &mut self.ui.shape_data.ask {
                card.remaining = ids;
                break;
            }
        }
    }

    pub(crate) fn close_ask_data(&mut self) {
        if let Some(card) = self.ui.shape_data.ask.take() {
            self.ask_for_inserted_data(card.page, card.remaining);
        }
    }

    /// OK: one `shapedata.set` of the values changed; a refusal is said in the card, which stays.
    fn apply_ask_data(&mut self) {
        let Some(dialog) = self.ui.shape_data.ask.clone() else { return };
        let values: Vec<Value> = dialog.rows.iter().filter(|r| r.value != r.start).map(|r| json!({"row": r.row, "value": r.value})).collect();
        if values.is_empty() {
            self.close_ask_data();
            return;
        }
        match self.execute("shapedata.set", &json!({"id": dialog.id, "page": dialog.page, "values": values})) {
            Ok(_) => self.close_ask_data(),
            Err(e) => {
                if let Some(open) = self.ui.shape_data.ask.as_mut() {
                    open.error = Some(words(&e));
                }
            }
        }
    }

    pub(crate) fn ask_data_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut d) = self.ui.shape_data.ask.take() else { return };
        let screen = ctx.content_rect();
        let width = (screen.width() - 60.0).clamp(280.0, 420.0);
        let (mut ok, mut cancel) = (false, false);
        let typing = ctx.text_edit_focused();
        // A list that is open closes on Escape in the frame it is pressed, before the card could see it: whether one is open is asked before the card is drawn.
        let list_open = egui::Popup::is_any_open(ctx);
        let mut seen: Vec<(String, egui::Rect, bool)> = Vec::new();
        let modal = egui::Modal::new(Id::unique("ask_shape_data_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            let title = if d.shape.is_empty() { "Shape Data".to_owned() } else { format!("Shape Data - {}", diacraft_engine::shown(&d.shape, 40)) };
            ui.label(RichText::new(title).font(theme::font(size::TAB + 1.0)).color(t.text));
            ui.add_space(8.0);
            egui::ScrollArea::vertical().id_salt("ask_data_rows").max_height(280.0).auto_shrink([false, true]).show(ui, |ui| {
                ui.set_width(ui.available_width());
                for row in d.rows.iter_mut() {
                    heading(ui, &t, &row.label);
                    let key = format!("ask.{}", row.row);
                    let choices: Vec<String> = match row.kind.as_str() {
                        "boolean" => vec!["TRUE".to_owned(), "FALSE".to_owned()],
                        "fixed_list" | "variable_list" => row.items.clone(),
                        _ => Vec::new(),
                    };
                    if choices.is_empty() {
                        let out = TextEdit::singleline(&mut row.value)
                            .font(theme::font(size::LABEL))
                            .text_color(t.text)
                            .desired_width(ui.available_width())
                            .char_limit(4_096)
                            .show(ui);
                        out.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, &row.label));
                        let rect = out.response.rect;
                        if !row.prompt.is_empty() {
                            let response: &egui::Response = &out.response;
                            response.clone().screen_tip(&row.prompt);
                        }
                        seen.push((key, rect, true));
                    } else {
                        let combo = egui::ComboBox::from_id_salt(("ask_data_combo", &row.row))
                            .selected_text(RichText::new(if row.value.is_empty() { " " } else { row.value.as_str() }).font(theme::font(size::LABEL)))
                            .width(ui.available_width() - 8.0);
                        let shown = combo.show_ui(ui, |ui| {
                            for (at, choice) in choices.iter().enumerate() {
                                let resp = ui.selectable_label(*choice == row.value, choice);
                                seen.push((format!("{key}.item.{at}"), resp.rect, true));
                                if resp.clicked() {
                                    row.value.clone_from(choice);
                                }
                            }
                        });
                        shown.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, &row.label));
                        seen.push((key, shown.response.rect, true));
                    }
                    ui.add_space(4.0);
                }
            });
            if let Some(error) = &d.error {
                ui.add_space(4.0);
                let said = ui.add(egui::Label::new(RichText::new(error.as_str()).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
                seen.push(("ask.error".to_owned(), said.rect, true));
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                crate::widgets::dialog_help(ui, "ask_shape_data", None);
                for (label, key, is_ok) in [("OK", "ask.ok", true), ("Cancel", "ask.cancel", false)] {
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
        if !list_open && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            cancel = true;
        }
        if !typing && !list_open && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
            ok = true;
        }
        self.ui.shape_data.ask = Some(d);
        if cancel {
            self.close_ask_data();
        } else if ok {
            self.apply_ask_data();
        }
    }

    /// The dialogs of Shape Data over the window.
    pub(crate) fn shape_data_dialogs(&mut self, ctx: &Context, t: Tokens) {
        if self.ui.shape_data.define.is_some() {
            self.define_data_dialog(ctx, t);
        }
        if self.ui.shape_data.ask.is_some() {
            self.ask_data_dialog(ctx, t);
        }
        self.data_set_dialogs(ctx, t);
        self.data_graphic_delete_card(ctx, t);
        self.rename_data_graphic_dialog(ctx, t);
    }
}

/// The fields of a draft, from the `fields` of what `shapedata.list` says of a shape or `shapedata.sets` of a set.
fn drafts_of(answer: &Value) -> Vec<Draft> {
    answer.get("fields").and_then(Value::as_array).map(|list| list.iter().map(Draft::of).collect()).unwrap_or_default()
}

fn at_least_one(d: &DefineDialog) -> bool {
    d.selected < d.drafts.len()
}

/// The parts of the list's width its columns take in developer mode, with their headings.
static COLUMNS: [(&str, &str, f32); 3] =
    [("data.column.label", "Label", 0.42), ("data.column.name", "Name", 0.34), ("data.column.sort_key", "Sort Key", 0.24)];

/// The rectangles of the three columns of a row `rect`.
fn columns(rect: egui::Rect) -> impl Iterator<Item = (usize, egui::Rect)> {
    let mut left = rect.left();
    COLUMNS.iter().enumerate().map(move |(at, (_, _, part))| {
        let cell = egui::Rect::from_min_size(egui::pos2(left, rect.top()), vec2(rect.width() * part, rect.height()));
        left = cell.right();
        (at, cell)
    })
}

/// The headings over the list's columns.
fn column_header(ui: &mut Ui, t: &Tokens, width: f32, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let (rect, _) = ui.allocate_exact_size(vec2(width, 18.0), Sense::hover());
    for (at, cell) in columns(rect) {
        let Some((key, words, _)) = COLUMNS.get(at) else { continue };
        ui.painter_at(cell).text(egui::pos2(cell.left() + 8.0, cell.center().y), Align2::LEFT_CENTER, words, theme::font(size::LABEL), t.text_dim);
        ui.interact(cell, ui.scope_id().with(key), Sense::hover()).widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, words));
        seen.push(((*key).to_owned(), cell, true));
    }
}

/// A selectable row of the list in developer mode: the field's label, name and sort key, each cut at the edge of its column. → whether it was pressed.
fn column_row(ui: &mut Ui, t: &Tokens, cells: [&str; 3], on: bool, key: String, seen: &mut Vec<(String, egui::Rect, bool)>) -> bool {
    // An overlay's rows sense the drag as well as the click, so that a press on one never reaches the drawing under the dialog.
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width().max(60.0), ROW_H), Sense::click_and_drag());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::ListItem, true, on, cells.join(", ")));
    let painter = ui.painter_at(rect);
    if on {
        painter.rect_filled(rect, CornerRadius::same(3), t.accent_soft);
    } else if resp.hovered() {
        painter.rect_filled(rect, CornerRadius::same(3), t.hover);
    }
    if resp.has_focus() {
        painter.rect_stroke(rect.shrink(0.5), CornerRadius::same(3), Stroke::new(1.0, t.accent), StrokeKind::Inside);
    }
    for ((_, cell), text) in columns(rect).zip(cells) {
        ui.painter_at(cell.shrink2(vec2(2.0, 0.0))).text(
            egui::pos2(cell.left() + 8.0, cell.center().y),
            Align2::LEFT_CENTER,
            text,
            theme::font(size::LABEL),
            t.text,
        );
    }
    seen.push((key, rect, true));
    resp.clicked()
}

/// What the boxes of a field are drawn from.
struct Boxes {
    offered: Arc<Offered>,
    languages: Arc<Vec<(String, String)>>,
    /// Whether the Name and Sort key boxes are shown.
    developer: bool,
}

/// The boxes of the field the list has chosen, in the order a person meets them. `filter` is the find box of the Language list.
fn field_boxes(ui: &mut Ui, t: &Tokens, draft: &mut Draft, boxes: &Boxes, filter: &mut String, seen: &mut Vec<(String, egui::Rect, bool)>) {
    edit_row(ui, t, "Label", &mut draft.label, "data.label", seen);
    if boxes.developer {
        name_box(ui, t, draft, seen);
    }
    type_box(ui, t, draft, &boxes.offered, seen);
    let live = boxes.offered.live(&draft.kind);
    heading(ui, t, "Language");
    let picked = {
        let this = LanguageBox {
            name: "data.language",
            languages: &boxes.languages,
            kept: [Some(&draft.was_lang_id), Some(&draft.lang_id)],
            chosen: (!draft.lang_id.is_empty()).then_some(draft.lang_id.as_str()),
            enabled: live.language,
            width: ui.available_width() - 8.0,
        };
        language_box(ui, &this, filter, seen)
    };
    if let Some(tag) = picked {
        draft.lang_id = tag;
    }
    ui.add_space(4.0);
    format_box(ui, t, draft, &boxes.offered, seen);
    calendar_box(ui, t, draft, &boxes.offered, seen);
    edit_row(ui, t, "Value", &mut draft.value, "data.value", seen);
    edit_row(ui, t, "Prompt", &mut draft.prompt, "data.prompt", seen);
    if boxes.developer {
        edit_row(ui, t, "Sort key", &mut draft.sort_key, "data.sort_key", seen);
    }
    let hidden = ui.checkbox(&mut draft.invisible, RichText::new("Hidden").font(theme::font(size::LABEL)).color(t.text));
    seen.push(("data.hidden".to_owned(), hidden.rect, true));
    let asked = ui.checkbox(&mut draft.ask, RichText::new("Ask on drop").font(theme::font(size::LABEL)).color(t.text));
    seen.push(("data.ask".to_owned(), asked.rect, true));
}

/// The Name box: typed for a field made here, and read-only for a field the shape has, whose row is never renamed.
fn name_box(ui: &mut Ui, t: &Tokens, draft: &mut Draft, seen: &mut Vec<(String, egui::Rect, bool)>) {
    match &draft.row {
        None => edit_row(ui, t, "Name (formulas read it as Prop.<name>; empty makes one of the label)", &mut draft.name, "data.name", seen),
        Some(row) => {
            heading(ui, t, "Name");
            let shown = ui.label(RichText::new(format!("Prop.{row}")).font(theme::font(size::LABEL)).color(t.text_dim));
            seen.push(("data.name".to_owned(), shown.rect, false));
            ui.add_space(4.0);
        }
    }
}

fn type_box(ui: &mut Ui, t: &Tokens, draft: &mut Draft, offered: &Offered, seen: &mut Vec<(String, egui::Rect, bool)>) {
    heading(ui, t, "Type");
    let current = offered.types.iter().find(|ty| ty.id == draft.kind);
    // A type the engine does not list is a `Type` cell that holds another number, or none.
    let unknown = draft.type_code.map_or_else(|| "Unknown".to_owned(), |n| format!("Unknown ({n})"));
    let combo = egui::ComboBox::from_id_salt("define_data_type")
        .selected_text(RichText::new(current.map_or(unknown.as_str(), |ty| ty.label.as_str())).font(theme::font(size::LABEL)))
        .width(ui.available_width() - 8.0);
    let shown = combo.show_ui(ui, |ui| {
        for ty in &offered.types {
            let resp = ui.selectable_label(ty.id == draft.kind, &ty.label);
            seen.push((format!("data.type.{}", ty.id), resp.rect, true));
            if resp.clicked() {
                draft.kind.clone_from(&ty.id);
            }
        }
    });
    shown.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, "Type"));
    seen.push(("data.type".to_owned(), shown.response.rect, true));
    ui.add_space(4.0);
}

/// The Format box, a picture or a list's items, with the **List formats** button beside it: its menu holds the examples the engine made, and a pick puts the picture into the box.
fn format_box(ui: &mut Ui, t: &Tokens, draft: &mut Draft, offered: &Offered, seen: &mut Vec<(String, egui::Rect, bool)>) {
    const BUTTON_W: f32 = 96.0;
    let list = offered.types.iter().any(|ty| ty.id == draft.kind && ty.list);
    let words = if list { "List items, apart at semicolons" } else { "Format" };
    heading(ui, t, words);
    let formats = offered.type_of(&draft.kind).map_or(&[][..], |ty| ty.formats.as_slice());
    let live = offered.live(&draft.kind).list_formats && !formats.is_empty();
    ui.horizontal(|ui| {
        let out = TextEdit::singleline(&mut draft.format)
            .font(theme::font(size::LABEL))
            .text_color(t.text)
            .desired_width((ui.available_width() - BUTTON_W - 24.0).max(60.0))
            .char_limit(MAX_CHARS)
            .show(ui);
        out.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, words));
        seen.push(("data.format".to_owned(), out.response.rect, true));
        let button =
            ui.add_enabled(live, egui::Button::new(RichText::new("List formats").font(theme::font(size::LABEL))).min_size(vec2(BUTTON_W, 22.0)));
        seen.push(("data.formats".to_owned(), button.rect, live));
        egui::Popup::menu(&button).show(|ui| {
            egui::ScrollArea::vertical().id_salt("define_data_formats").max_height(420.0).show(ui, |ui| {
                for (at, (picture, label)) in formats.iter().enumerate() {
                    let r = ui.add(
                        egui::Button::selectable(*picture == draft.format, RichText::new(label).font(theme::font(size::LABEL)))
                            .min_size(vec2(180.0, 18.0)),
                    );
                    seen.push((format!("data.format.{at}"), r.rect, true));
                    if r.clicked() {
                        draft.format.clone_from(picture);
                        ui.close();
                    }
                }
            });
        });
    });
    ui.add_space(4.0);
}

/// A Calendar box: what it offers and says, and the names its parts are noted under. Types and Units of the External Data window draws it too.
pub(crate) struct CalendarBox<'a> {
    /// The names of the parts: `<name>` the box and `<name>.<code>` an entry.
    pub name: &'static str,
    /// The calendars offered, `(code, name)`.
    pub calendars: &'a [(u32, String)],
    /// The calendar whose entry shows as chosen.
    pub chosen: Option<u32>,
    /// What the box says.
    pub shown: String,
    /// A box that does not apply is shown greyed.
    pub enabled: bool,
    pub width: f32,
}

/// What a Calendar box says of calendar `code`: its name among those offered or the engine's, and Unknown for a number neither names.
pub(crate) fn calendar_shown(calendars: &[(u32, String)], code: u32) -> String {
    calendars
        .iter()
        .find(|(c, _)| *c == code)
        .map(|(_, name)| name.clone())
        .unwrap_or_else(|| calendar_name(code).map_or_else(|| format!("Unknown ({code})"), str::to_owned))
}

/// Draws the Calendar box. → the calendar picked in this frame.
pub(crate) fn calendar_combo(ui: &mut Ui, this: &CalendarBox<'_>, seen: &mut Vec<(String, egui::Rect, bool)>) -> Option<u32> {
    let mut picked = None;
    let out = ui
        .add_enabled_ui(this.enabled, |ui| {
            let combo = egui::ComboBox::from_id_salt((this.name, "calendar"))
                .selected_text(RichText::new(this.shown.as_str()).font(theme::font(size::LABEL)))
                .width(this.width);
            combo.show_ui(ui, |ui| {
                for (code, name) in this.calendars {
                    let resp = ui.selectable_label(this.chosen == Some(*code), name);
                    seen.push((format!("{}.{code}", this.name), resp.rect, true));
                    if resp.clicked() {
                        picked = Some(*code);
                    }
                }
            })
        })
        .inner;
    out.response.widget_info(|| {
        let mut info = egui::WidgetInfo::labeled(egui::Role::ComboBox, this.enabled, "Calendar");
        info.current_text_value = Some(this.shown.clone());
        info
    });
    seen.push((this.name.to_owned(), out.response.rect, this.enabled));
    picked
}

/// The Calendar list: Gregorian and the calendar the field holds, greyed for a type that reads no calendar. A number the engine does not name says Unknown.
fn calendar_box(ui: &mut Ui, t: &Tokens, draft: &mut Draft, offered: &Offered, seen: &mut Vec<(String, egui::Rect, bool)>) {
    heading(ui, t, "Calendar");
    let live = offered.live(&draft.kind).calendar;
    let calendars = offered.calendars.get(&calendar_key(draft.was_calendar)).map_or(&[][..], Vec::as_slice);
    let current = draft.calendar.unwrap_or(0);
    let shown = calendar_shown(calendars, current);
    let this = CalendarBox { name: "data.calendar", calendars, chosen: Some(current), shown, enabled: live, width: ui.available_width() - 8.0 };
    if let Some(code) = calendar_combo(ui, &this, seen) {
        draft.calendar = Some(code);
    }
    ui.add_space(4.0);
}

#[cfg(kani)]
mod kani_proofs {
    //! The calendar a field's Calendar list is asked for (`calendar_key`) and the columns of the list in developer mode (`columns`).
    //! Harness: `a_fields_calendar_key_is_its_named_calendar_or_none`.
    //!
    //! **Found:** the last column of a row can end past the row's right edge by rounding, also for a row whose edges are whole or half points (the
    //! three parts, 0.42, 0.34 and 0.24, are each rounded, and so is each sum): a row from x = -61,440 to 3,840 gives a last right edge of 3,840.002. The harness of the
    //! bound without rounding, `the_columns_of_a_row_at_half_points_end_inside_it`, is on the branch `task/KANI.027.K7-red`. Out of reach: the bound up to rounding (three
    //! cells side by side, contiguous, ending at the row's right edge and bottom within 8 times `f32::EPSILON` of the sum of the sizes of the edge's coordinates), which ran
    //! out of time (600 s) over any finite edges within 10^30 points and again over whole or half points within 1,048,576 points.
    use super::*;
    use diacraft_engine::draw::shapedata::CALENDARS;

    /// `calendar_key` for **any** calendar a field may hold, or none: the calendar itself when the engine names it (a number under the table's 14), else 0 (Western); either
    /// way a calendar the engine names.
    #[kani::proof]
    fn a_fields_calendar_key_is_its_named_calendar_or_none() {
        let held: Option<u32> = kani::any();
        let key = calendar_key(held);
        assert!(calendar_name(key).is_some());
        match held {
            Some(n) if usize::try_from(n).is_ok_and(|n| n < CALENDARS.len()) => {
                assert!(key == n);
            }
            _ => {
                assert!(key == 0);
            }
        }
        kani::cover!(held == Some(13), "the last calendar of the table");
        kani::cover!(held == Some(14), "the first number past the table");
        kani::cover!(held.is_none(), "no calendar");
    }
}
