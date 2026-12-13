//! The drawing's properties: the Info page of the File view, where the summary fields are edited in place, and the dialog of the custom properties that its button opens.
//!
//! Both read `document.properties` and write through `document.set_properties`. The page sends one command for the fields a person has changed when a field is left (or
//! when something else of the window needs the drawing as it is: `commit_pending_text`), so each such edit is one undo step; Escape in a field puts back what the drawing has.
//! The dialog is a draft, and only OK sends a command.

use egui::{Context, EventFilter, Id, Key, Rect, RichText, TextEdit, Ui, UiBuilder, vec2};
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::theme::{self, Tokens, size};

/// The summary fields of the drawing, by the key of `document.properties` and the label the page shows.
const SUMMARY: [(&str, &str); 8] = [
    ("title", "Title"),
    ("subject", "Subject"),
    ("author", "Author"),
    ("manager", "Manager"),
    ("company", "Company"),
    ("category", "Category"),
    ("keywords", "Keywords"),
    ("comments", "Comments"),
];
const KINDS: [(&str, &str); 4] = [("text", "Text"), ("number", "Number"), ("date", "Date"), ("yes_no", "Yes/No")];

/// The most characters of a summary field or a value (the engine's limit).
const FIELD_CHARS: usize = 8192;
/// The most characters of a property's name (the engine's limit).
const NAME_CHARS: usize = 255;
/// The most custom properties a drawing can list through the dialog (the engine's limit).
const MAX_CUSTOM: usize = 256;

/// The Info page: the summary fields as the drawing has them and as they are typed.
#[derive(Debug, Default)]
pub struct InfoPage {
    /// The drawing and its revision the fields were read at. `None`: they are read again when the page is next on view.
    read_at: Option<(u64, u64)>,
    fields: [String; SUMMARY.len()],
    loaded: [String; SUMMARY.len()],
    readonly: [bool; SUMMARY.len()],
    custom_total: u64,
    /// Why the last edit was refused, in the engine's words.
    error: Option<String>,
    /// A field held the keyboard when the page was last drawn: the fields are not read over what is being typed.
    held: bool,
    /// An Escape ended the edit of a field, or closed the dialog, in this frame: it is not the File view's, which does not close for it.
    pub(crate) escaped: bool,
}

impl InfoPage {
    fn load(&mut self, at: (u64, u64), read: &Value) {
        let word = |key: &str| read.get(key).and_then(Value::as_str).unwrap_or_default().to_owned();
        self.loaded = SUMMARY.map(|(key, _)| word(key));
        self.fields = self.loaded.clone();
        self.readonly = SUMMARY.map(|(key, _)| read["readonly"].as_array().is_some_and(|fields| fields.iter().any(|field| field == key)));
        self.custom_total = read["custom_total"].as_u64().unwrap_or(0);
        self.read_at = Some(at);
    }

    /// Whether a field holds text that the drawing does not have yet.
    fn pending(&self) -> bool {
        self.fields != self.loaded
    }

    /// The fields that differ from the drawing's, as the parameters of `document.set_properties`.
    fn params(&self) -> Value {
        let mut params = Map::new();
        for ((key, _), (now, was)) in SUMMARY.iter().zip(self.fields.iter().zip(&self.loaded)) {
            if now != was {
                params.insert((*key).to_owned(), json!(now));
            }
        }
        Value::Object(params)
    }
}

impl DiacraftApp {
    /// The page's fields are read again when the drawing or its revision is not the one they were read at, unless a field is being typed in.
    fn read_info(&mut self) {
        let at = (self.session().document_serial(), self.session().revision());
        let info = &self.ui.info;
        if info.read_at == Some(at) || (info.held && info.read_at.is_some()) {
            return;
        }
        match self.execute("document.properties", &json!({})) {
            Ok(read) => self.ui.info.load(at, &read),
            Err(error) => {
                self.ui.info.error = Some(error.to_string());
                self.ui.info.read_at = Some(at);
            }
        }
    }

    /// Sends what is typed into the page's fields and the drawing does not have: one command, one undo step. A refusal is told on the page, and the fields go back to the drawing's.
    pub(crate) fn commit_info_edits(&mut self) {
        if !self.ui.info.pending() {
            return;
        }
        let params = self.ui.info.params();
        if self.session().document().is_none() {
            self.ui.info.read_at = None;
            self.ui.info.fields = self.ui.info.loaded.clone();
            return;
        }
        // The fields count as sent before they are: a command that changes the drawing asks `commit_pending_text` first, which comes back here and would send them again.
        let before = std::mem::replace(&mut self.ui.info.loaded, self.ui.info.fields.clone());
        match self.execute("document.set_properties", &params) {
            Ok(_) => self.ui.info.error = None,
            Err(error) => {
                self.ui.info.error = Some(error.to_string());
                self.ui.info.fields.clone_from(&before);
                self.ui.info.loaded = before;
            }
        }
    }

    /// Another page is on view: what was typed on this one is sent, and the fields are read again when it returns.
    pub(crate) fn leave_info(&mut self) {
        self.commit_info_edits();
        self.ui.info.read_at = None;
        self.ui.info.held = false;
    }

    /// The Info page: the drawing's summary fields, each one a box that is edited in place, and the button of the custom properties.
    pub(crate) fn info_page(&mut self, ui: &mut Ui, t: &Tokens, body: Rect) {
        ui.painter().text(body.left_top(), egui::Align2::LEFT_TOP, "Info", theme::font(26.0), t.text);
        let content = Rect::from_min_max(body.left_top() + vec2(0.0, 48.0), body.right_bottom());
        if self.session().document().is_none() {
            let words = "There is no drawing to show.";
            ui.painter().text(content.left_top() + vec2(0.0, 8.0), egui::Align2::LEFT_TOP, words, theme::font(size::TAB + 1.0), t.text_disabled);
            return;
        }
        self.read_info();
        ui.scope_builder(UiBuilder::new().max_rect(content), |ui| {
            egui::ScrollArea::vertical().id_salt("info_scroll").auto_shrink([false, false]).show(ui, |ui| {
                let width = (ui.available_width() - 12.0).clamp(160.0, 560.0);
                ui.set_width(width + 12.0);
                let escape = ui.input(|i| i.key_pressed(Key::Escape));
                let (mut held, mut left) = (false, false);
                for index in 0..SUMMARY.len() {
                    let (has, lost) = self.info_field(ui, t, index, width, escape);
                    (held, left) = (held || has, left || lost);
                }
                self.ui.info.held = held;
                if left {
                    self.commit_info_edits();
                }
                if let Some(error) = &self.ui.info.error {
                    ui.label(RichText::new(error.as_str()).font(theme::font(size::LABEL)).color(t.text_dim));
                }
                ui.add_space(8.0);
                ui.separator();
                let count = self.ui.info.custom_total;
                ui.label(RichText::new(format!("Custom properties: {count}")).font(theme::font(size::LABEL)).color(t.text_dim));
                let button = ui.button("Custom Properties...");
                self.note("doc-properties.custom", button.rect, true);
                // The window command sends what is typed in a field first, as every command that ends an edit of text does.
                if button.clicked()
                    && let Err(error) = self.execute("window.customProperties", &json!({}))
                {
                    self.set_notice(&error.to_string());
                }
            });
        });
    }

    /// One summary field of the Info page: its label and its box. Says whether the box holds the keyboard and whether it was left in this frame (an Escape puts the drawing's text back
    /// instead, and is not the File view's).
    fn info_field(&mut self, ui: &mut Ui, t: &Tokens, index: usize, width: f32, escape: bool) -> (bool, bool) {
        let Some((key, label)) = SUMMARY.get(index).copied() else { return (false, false) };
        let caption = ui.label(RichText::new(label).font(theme::font(size::LABEL)).color(t.text_dim));
        let (id, readonly) = (ui.scope_id().with(("info", key)), self.ui.info.readonly.get(index).copied().unwrap_or(false));
        let Some(field) = self.ui.info.fields.get_mut(index) else { return (false, false) };
        let edit = if key == "comments" { TextEdit::multiline(field).desired_rows(3) } else { TextEdit::singleline(field) };
        let response = ui.add(edit.id(id).desired_width(width).char_limit(FIELD_CHARS).interactive(!readonly)).labelled_by(caption.id);
        // Escape is the box's while it holds the keyboard: egui would take the focus from it as the frame begins.
        ui.memory_mut(|m| m.set_focus_lock_filter(id, EventFilter { tab: false, horizontal_arrows: true, vertical_arrows: true, escape: true }));
        self.note(format!("doc-properties.{key}"), response.rect, !readonly);
        ui.add_space(6.0);
        if response.has_focus() && escape {
            if let (Some(field), Some(was)) = (self.ui.info.fields.get_mut(index), self.ui.info.loaded.get(index)) {
                field.clone_from(was);
            }
            self.ui.info.escaped = true;
            response.surrender_focus();
        }
        (response.has_focus(), response.lost_focus() && !escape)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Property {
    name: String,
    kind: String,
    value: String,
}

#[derive(Debug)]
struct Row {
    index: Option<u64>,
    before: Option<Property>,
    value: Property,
    editable: bool,
    removed: bool,
    /// A row just added: its name box takes the keyboard when it is first drawn.
    fresh: bool,
}

/// The draft of the dialog of the custom properties. Only OK sends a command.
#[derive(Debug)]
pub struct DocProperties {
    revision: u64,
    rows: Vec<Row>,
    custom_total: u64,
    error: Option<String>,
}

impl DocProperties {
    fn new(revision: u64, read: &Value) -> Self {
        let word = |entry: &Value, key: &str| entry.get(key).and_then(Value::as_str).unwrap_or_default().to_owned();
        let rows = read
            .get("custom")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .map(|value| {
                let property = Property { name: word(value, "name"), kind: word(value, "type"), value: word(value, "value") };
                Row {
                    index: value["index"].as_u64(),
                    before: Some(property.clone()),
                    value: property,
                    editable: value["editable"].as_bool().unwrap_or(false),
                    removed: false,
                    fresh: false,
                }
            })
            .collect();
        Self { revision, rows, custom_total: read["custom_total"].as_u64().unwrap_or(0), error: None }
    }

    /// The operations the draft stands for, or `None` when it changes nothing.
    fn params(&self) -> Option<Value> {
        let mut custom = Vec::new();
        for row in &self.rows {
            if !row.editable {
                continue;
            }
            if row.removed {
                if let Some(index) = row.index {
                    custom.push(json!({"index":index, "remove":true}));
                }
            } else if row.before.as_ref() != Some(&row.value) {
                let mut value = json!({"name":row.value.name,"type":row.value.kind,"value":row.value.value});
                if let Some(index) = row.index {
                    value["index"] = json!(index);
                }
                custom.push(value);
            }
        }
        (!custom.is_empty()).then(|| json!({ "custom": custom }))
    }
}

impl DiacraftApp {
    /// `window.customProperties`: the dialog opens on the drawing's custom properties as `document.properties` gives them.
    pub(crate) fn open_custom_properties(&mut self) -> diacraft_engine::Result<()> {
        let read = self.execute("document.properties", &json!({}))?;
        self.ui.doc_properties = Some(DocProperties::new(self.session().revision(), &read));
        Ok(())
    }

    pub(crate) fn doc_properties_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut draft) = self.ui.doc_properties.take() else { return };
        let mut cancel = false;
        let mut apply = false;
        let modal = egui::Modal::new(Id::unique("custom_properties_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.heading("Custom Properties");
            let width = ctx.content_rect().width().min(560.0) - 48.0;
            ui.set_width(width.max(200.0));
            egui::ScrollArea::vertical().max_height((ctx.content_rect().height() - 150.0).max(130.0)).show(ui, |ui| {
                if draft.rows.iter().all(|row| row.removed) {
                    ui.label("The drawing has no custom properties.");
                }
                for (index, row) in draft.rows.iter_mut().enumerate() {
                    if row.removed {
                        continue;
                    }
                    ui.push_id(index, |ui| custom_row(ui, row));
                }
                // A row added and removed again is nothing to send: it goes, and does not count toward the limit. A row of the drawing's that is removed stays, for its removal.
                draft.rows.retain(|row| !(row.removed && row.index.is_none()));
                if draft.rows.len() < MAX_CUSTOM && draft.custom_total <= MAX_CUSTOM as u64 {
                    let add = ui.button("Add property");
                    self.note("doc-properties.add", add.rect, true);
                    if add.clicked() {
                        draft.rows.push(Row {
                            index: None,
                            before: None,
                            value: Property { kind: "text".to_owned(), ..Property::default() },
                            editable: true,
                            removed: false,
                            fresh: true,
                        });
                    }
                }
            });
            if let Some(error) = &draft.error {
                ui.label(error);
            }
            ui.horizontal(|ui| {
                crate::widgets::dialog_help(ui, "custom_properties", None);
                let ok = ui.button("OK");
                self.note("doc-properties.ok", ok.rect, true);
                apply = ok.clicked();
                let button = ui.button("Cancel");
                self.note("doc-properties.cancel", button.rect, true);
                cancel = button.clicked();
            });
        });
        if cancel || modal.should_close() {
            // Its Escape is not the File view's, which is drawn after the dialog in this frame.
            self.ui.info.escaped = ctx.input(|i| i.key_pressed(Key::Escape));
            return;
        }
        if apply {
            if self.session().revision() != draft.revision {
                draft.error = Some("The drawing changed while this dialog was open. Reopen Custom Properties to see the current values.".to_owned());
            } else if let Some(params) = draft.params() {
                match self.execute("document.set_properties", &params) {
                    Ok(_) => return,
                    Err(error) => draft.error = Some(error.to_string()),
                }
            } else {
                return;
            }
        }
        self.ui.doc_properties = Some(draft);
    }
}

fn custom_row(ui: &mut Ui, row: &mut Row) {
    ui.add_enabled_ui(row.editable, |ui| {
        ui.horizontal(|ui| {
            let caption = ui.label("Name");
            let name = ui.add(TextEdit::singleline(&mut row.value.name).desired_width(140.0).char_limit(NAME_CHARS)).labelled_by(caption.id);
            if std::mem::take(&mut row.fresh) {
                name.request_focus();
            }
            ui.label("Type");
            let label = KINDS.iter().find(|(key, _)| *key == row.value.kind).map_or("Unsupported", |(_, label)| *label);
            let kinds = egui::ComboBox::from_id_salt("type").selected_text(label).show_ui(ui, |ui| {
                for (key, label) in KINDS {
                    ui.selectable_value(&mut row.value.kind, key.to_owned(), label);
                }
            });
            kinds.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, "Type"));
        });
        ui.horizontal(|ui| {
            let caption = ui.label("Value");
            ui.add(TextEdit::singleline(&mut row.value.value).desired_width(200.0).char_limit(FIELD_CHARS)).labelled_by(caption.id);
            row.removed |= ui.button("Remove").clicked();
        });
    });
}
