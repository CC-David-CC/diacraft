//! The Configure Callout dialog of the three data callouts (S-R8): the Shape Data rows of the shape the callout
//! is tied to with a box each, whether the labels are shown and what stands between a label and its value. **The reference's dialog is an add-in's, which no tester saw: this one is
//! DiaCraft's own.**
//!
//! The dialog asks `callout.fields` for what the callout shows and could show, and **OK sends one `callout.fields`** with the rows ticked: the rows the callout showed keep their order and
//! a row ticked now follows them in the order of the list. Cancel and Escape change nothing, Enter is OK. A program uses the command and never sees the dialog. A callout tied to no shape
//! opens no dialog: the notice says what to do, in the engine's words.

use std::collections::HashSet;

use diacraft_engine::{EngineError, Result};
use egui::{Context, Id, Key, Modifiers, RichText, Ui, vec2};
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::theme::{self, Tokens, size};

const COMMAND: &str = "window.calloutFields";

/// A Shape Data row of the tied shape.
#[derive(Clone, Debug)]
struct FieldRow {
    row: String,
    /// What the row's box says: its label and what it shows now, made once for the opening.
    words: String,
    on: bool,
}

/// The dialog while it is open.
#[derive(Clone, Debug)]
pub struct CalloutFieldsDialog {
    page: u32,
    id: u32,
    rows: Vec<FieldRow>,
    /// The rows the callout showed when the dialog opened, in order.
    chosen: Vec<String>,
    labels: bool,
    separator: String,
}

impl CalloutFieldsDialog {
    /// The params of the `callout.fields` that OK sends. The rows are matched by name through sets, so that many rows cost many looks and not their square.
    fn params(&self) -> Value {
        let on: HashSet<&str> = self.rows.iter().filter(|r| r.on).map(|r| r.row.as_str()).collect();
        let mut rows: Vec<&str> = self.chosen.iter().map(String::as_str).filter(|name| on.contains(name)).collect();
        let mut taken: HashSet<&str> = rows.iter().copied().collect();
        for r in self.rows.iter().filter(|r| r.on) {
            if taken.insert(&r.row) {
                rows.push(&r.row);
            }
        }
        json!({"id": self.id, "page": self.page, "rows": rows, "labels": self.labels, "separator": self.separator})
    }
}

fn bad(msg: impl Into<String>) -> EngineError {
    EngineError::BadParams { cmd: COMMAND.to_owned(), msg: msg.into() }
}

/// What the engine answered, read for the dialog.
fn read(page: u32, id: u32, answer: &Value) -> CalloutFieldsDialog {
    let text = |v: &Value, key: &str| v.get(key).and_then(Value::as_str).unwrap_or("").to_owned();
    let rows = answer
        .get("rows")
        .and_then(Value::as_array)
        .map(|list| {
            list.iter()
                .map(|r| {
                    let (label, shown) = (text(r, "label"), text(r, "value"));
                    let words = if shown.is_empty() { label } else { format!("{label} ({shown})") };
                    FieldRow { row: text(r, "row"), words, on: r.get("chosen").and_then(Value::as_bool).unwrap_or(false) }
                })
                .collect()
        })
        .unwrap_or_default();
    let chosen = answer
        .get("chosen")
        .and_then(Value::as_array)
        .map(|list| list.iter().filter_map(|v| v.as_str().map(str::to_owned)).collect())
        .unwrap_or_default();
    CalloutFieldsDialog {
        page,
        id,
        rows,
        chosen,
        labels: answer.get("labels").and_then(Value::as_bool).unwrap_or(true),
        separator: text(answer, "separator"),
    }
}

impl DiacraftApp {
    /// The dialog's state for the window state and tests: `null` when it is closed, else the rows ticked and the settings.
    pub(crate) fn callout_fields_state(&self) -> Value {
        let Some(d) = &self.ui.callout_fields else { return Value::Null };
        let ticked: Vec<&str> = d.rows.iter().filter(|r| r.on).map(|r| r.row.as_str()).collect();
        json!({"id": d.id, "rows": ticked, "labels": d.labels, "separator": d.separator})
    }

    /// Opens the dialog for the data callout `id` of page `page`, as its menu item does. A callout with nothing to ask of (tied to no shape) opens none and the notice says why.
    pub(crate) fn open_callout_fields(&mut self, page: u32, id: u32) {
        if let Err(e) = self.try_open_callout_fields(page, id) {
            self.set_notice(&e.to_string());
        }
    }

    /// Asks the engine what the callout shows and could show, and opens the dialog on it.
    fn try_open_callout_fields(&mut self, page: u32, id: u32) -> Result<()> {
        let answer = self.execute("callout.fields", &json!({"id": id, "page": page}))?;
        self.ui.callout_fields = Some(read(page, id, &answer));
        Ok(())
    }

    /// `window.calloutFields {id?}`: opens the dialog for the data callout named, or for the one shape selected on the page on view.
    pub(crate) fn callout_fields_command(&mut self, p: &Map<String, Value>) -> Result<()> {
        let page = self.current_page().ok_or_else(|| bad("no document open"))?;
        let id = match p.get("id") {
            Some(v) => v.as_u64().and_then(|n| u32::try_from(n).ok()).ok_or_else(|| bad("`id` is a shape's number"))?,
            None => match self.selection() {
                [one] => *one,
                _ => return Err(bad("select one data callout, or give its `id`")),
            },
        };
        self.try_open_callout_fields(page, id)
    }

    pub(crate) fn close_callout_fields(&mut self) {
        self.ui.callout_fields = None;
    }

    /// OK: one `callout.fields` with what is ticked, and the dialog closes.
    fn apply_callout_fields(&mut self) {
        let Some(params) = self.ui.callout_fields.as_ref().map(CalloutFieldsDialog::params) else { return };
        self.close_callout_fields();
        if let Err(e) = self.execute("callout.fields", &params) {
            self.set_notice(&e.to_string());
        }
    }

    pub(crate) fn callout_fields_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut dialog) = self.ui.callout_fields.take() else { return };
        let screen = ctx.content_rect();
        let width = (screen.width() - 60.0).clamp(260.0, 420.0);
        let content_h = (screen.height() - 240.0).clamp(80.0, 320.0);
        let (mut ok, mut cancel) = (false, false);
        // Enter is OK while no control has the keyboard; one that has it (reached by Tab) takes Enter as a press of its own.
        if !egui::Popup::is_any_open(ctx) && ctx.memory(|m| m.focused().is_none()) && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
            ok = true;
        }
        let mut seen: Vec<(String, egui::Rect, bool)> = Vec::new();
        let modal = egui::Modal::new(Id::unique("callout_fields_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            ui.label(RichText::new("Configure Callout").font(theme::font(size::TAB + 1.0)).color(t.text));
            ui.add_space(6.0);
            ui.label(RichText::new("Shape data the callout shows").font(theme::font(size::LABEL)).color(t.text_dim));
            ui.style_mut().spacing.scroll = egui::style::ScrollStyle::solid();
            egui::ScrollArea::vertical().id_salt("callout_fields_rows").max_height(content_h).auto_shrink([false, true]).show(ui, |ui| {
                rows(ui, &t, &mut dialog, &mut seen);
            });
            ui.add_space(6.0);
            let labels = ui.checkbox(&mut dialog.labels, RichText::new("Show labels").font(theme::font(size::LABEL)));
            seen.push(("callout_fields.labels".to_owned(), labels.rect, true));
            ui.horizontal(|ui| {
                let caption = ui.label(RichText::new("Between label and value").font(theme::font(size::LABEL)).color(t.text));
                let field = ui
                    .add_enabled(
                        dialog.labels,
                        egui::TextEdit::singleline(&mut dialog.separator).desired_width(80.0).char_limit(16).font(theme::font(size::LABEL)),
                    )
                    .labelled_by(caption.id);
                seen.push(("callout_fields.separator".to_owned(), field.rect, dialog.labels));
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                crate::widgets::dialog_help(ui, "callout_fields", None);
                for (label, key, is_ok) in [("OK", "callout_fields.ok", true), ("Cancel", "callout_fields.cancel", false)] {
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
        self.ui.callout_fields = Some(dialog);
        if cancel {
            self.close_callout_fields();
        } else if ok {
            self.apply_callout_fields();
        }
    }
}

/// A box for each row, with the row's label and what it shows now.
fn rows(ui: &mut Ui, t: &Tokens, dialog: &mut CalloutFieldsDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    if dialog.rows.is_empty() {
        ui.label(RichText::new("The shape it points at has no shape data.").font(theme::font(size::LABEL)).color(t.text));
    }
    for (n, row) in dialog.rows.iter_mut().enumerate() {
        let box_ = ui.checkbox(&mut row.on, RichText::new(row.words.as_str()).font(theme::font(size::LABEL)).color(t.text));
        seen.push((format!("callout_fields.row{n}"), box_.rect, true));
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::clock::Clock;

    /// A dialog on `count` rows, every one ticked and in `chosen`, last first.
    fn crowded(count: usize) -> CalloutFieldsDialog {
        let name = |n: usize| format!("row{n:06}");
        CalloutFieldsDialog {
            page: 1,
            id: 2,
            rows: (0..count).map(|n| FieldRow { row: name(n), words: name(n), on: true }).collect(),
            chosen: (0..count).rev().map(name).collect(),
            labels: true,
            separator: ":".to_owned(),
        }
    }

    /// CodeRabbit s5-12 #2: OK matches the rows by a map. Matching each name against every row takes seconds at this count. The machine's own time is measured, on
    /// purpose, through the real clock.
    #[test]
    fn the_rows_of_ok_are_matched_by_name_without_a_look_at_every_row_for_each() {
        let dialog = crowded(100_000);
        let clock = Clock::real();
        let params = dialog.params();
        let took = clock.now();
        let rows = params["rows"].as_array().unwrap();
        assert_eq!(rows.len(), 100_000);
        assert_eq!(rows[0], "row099999", "the rows the callout showed keep their order");
        assert!(took < Duration::from_secs(2), "took {took:?}");
    }
}
