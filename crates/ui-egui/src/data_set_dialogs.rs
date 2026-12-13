//! The dialogs of the Shape Data Sets window (`panes/shape_data_sets.rs`): **Add Shape Data Set** (and its Help) and the
//! question before a set is deleted.
//!
//! **Add Shape Data Set** holds a **Name** box; three options, **Create a new set**, **Create a new set from the selected shape** (chosen when the dialog opens with one shape selected, else greyed with
//! the first chosen) and **Create a new set from an existing set** (greyed in a drawing with no set); the **Existing set** list, live with the third option only; and **OK**, **Cancel** and **Help**. OK
//! sends one `shapedata.set_add`. With the name blank it says that a name is required, in a message whose OK returns to the dialog with what was typed kept; a name the engine refuses, one another set
//! has above all, is refused in the dialog's own words. Enter in the Name box is OK. The Existing set list holds the sets of the drawing the window shows (a DiaCraft window holds one drawing).
//!
//! **Delete** asks Yes or No first, and Yes sends one `shapedata.set_delete`, which takes the fields the set gave away from the shapes that have it. When a shape the set was applied to has `LockCustProp`
//! on, Delete asks nothing: it shows **Shape Data definitions are protected**, a message with only an OK, and sends nothing (census part 34). Apply shows the same message when
//! `shapedata.set_apply` is refused for the same lock (`panes/shape_data_sets.rs`).

use std::sync::Arc;

use diacraft_engine::doc::MAX_SET_NAME_CHARS;
use diacraft_engine::draw::shapedata_sets::{PROTECTED_DETAIL, PROTECTED_HEADING, delete_is_protected};
use diacraft_engine::{EngineError, Result, shown};
use egui::{Context, Id, Key, Modifiers, RichText, TextEdit, vec2};
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::ask::Card;
use crate::insert_links::heading;
use crate::shape_data::words;
use crate::theme::{self, Tokens, size};

/// What a new set is made from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SetSource {
    New,
    Shape,
    Set,
}

impl SetSource {
    /// The word `shapedata.set_add` takes.
    fn word(self) -> &'static str {
        match self {
            SetSource::New => "new",
            SetSource::Shape => "shape",
            SetSource::Set => "set",
        }
    }
}

/// The Add Shape Data Set dialog while it is open.
#[derive(Clone, Debug)]
pub struct AddSetDialog {
    name: String,
    source: SetSource,
    /// The one shape selected when the dialog opened: its page and `ID`.
    shape: Option<(u32, u32)>,
    /// The drawing's sets when it opened, and the one chosen in Existing set.
    sets: Arc<Vec<Arc<str>>>,
    existing: usize,
    /// What the engine refused the last OK with, said in the dialog.
    error: Option<String>,
    /// The message that a name is required is up over the dialog.
    asking_name: bool,
    /// The Name box takes the keyboard in the next frame.
    focus_name: bool,
}

impl DiacraftApp {
    /// What the window state says of the dialog: `null` when it is closed.
    pub(crate) fn add_data_set_state(&self) -> Value {
        self.ui
            .shape_data
            .add_set
            .as_ref()
            .map_or(Value::Null, |d| json!({"name": d.name, "source": d.source.word(), "error": d.error, "askingName": d.asking_name}))
    }

    /// `window.addShapeDataSet`: opens the dialog. An open one stays as it is.
    pub(crate) fn open_add_data_set(&mut self) {
        if self.ui.shape_data.add_set.is_some() {
            return;
        }
        self.commit_pending_text();
        let shape = self.one_shape_selected();
        let sets = self.data_set_names();
        self.ui.shape_data.add_set = Some(AddSetDialog {
            name: String::new(),
            source: if shape.is_some() { SetSource::Shape } else { SetSource::New },
            shape,
            sets,
            existing: 0,
            error: None,
            asking_name: false,
            focus_name: true,
        });
    }

    pub(crate) fn close_add_data_set(&mut self) {
        self.ui.shape_data.add_set = None;
    }

    /// `window.deleteShapeDataSet`: asks whether to delete the set `name`, which the drawing must have. When a shape it was applied to is protected the engine would refuse the delete, so the window
    /// shows the message of that instead of the question.
    pub(crate) fn ask_delete_data_set(&mut self, name: &str) -> Result<()> {
        if !self.session.document().is_some_and(|doc| doc.shape_data_sets.set(name).is_some()) {
            return Err(EngineError::BadParams {
                cmd: "window.deleteShapeDataSet".to_owned(),
                msg: format!("the drawing has no shape data set named \"{}\"", shown(name, 60)),
            });
        }
        self.commit_pending_text();
        // A drawing too large to look through is not "protected": the question is asked and the engine's own refusal says why.
        let protected = self.session.document().is_some_and(|doc| delete_is_protected(doc, name).unwrap_or(false));
        if protected {
            self.ui.shape_data.set_protected = true;
        } else {
            self.ui.shape_data.delete_set = Some(name.to_owned());
        }
        Ok(())
    }

    /// Closes the Delete question and the message of a protected shape, sending nothing.
    pub(crate) fn close_delete_data_set(&mut self) {
        self.ui.shape_data.delete_set = None;
        self.ui.shape_data.set_protected = false;
    }

    /// The dialogs of the sets over the window.
    pub(crate) fn data_set_dialogs(&mut self, ctx: &Context, t: Tokens) {
        if self.ui.shape_data.add_set.is_some() {
            self.add_data_set_dialog(ctx, t);
        }
        if self.ui.shape_data.delete_set.is_some() {
            self.delete_data_set_card(ctx, t);
        }
        if self.ui.shape_data.set_protected {
            self.set_protected_card(ctx, t);
        }
    }

    /// OK: one `shapedata.set_add`, and the new set is the one chosen in the pane; a blank name asks for one, and a refusal is said in the dialog.
    fn apply_add_data_set(&mut self) {
        let Some(d) = self.ui.shape_data.add_set.as_mut() else { return };
        d.error = None;
        if d.name.trim().is_empty() {
            d.asking_name = true;
            return;
        }
        let mut params = Map::new();
        params.insert("name".to_owned(), json!(d.name));
        params.insert("source".to_owned(), json!(d.source.word()));
        match d.source {
            SetSource::New => {}
            SetSource::Shape => {
                if let Some((page, id)) = d.shape {
                    params.insert("shape".to_owned(), json!(id));
                    params.insert("page".to_owned(), json!(page));
                }
            }
            SetSource::Set => {
                if let Some(from) = d.sets.get(d.existing) {
                    params.insert("from".to_owned(), json!(&**from));
                }
            }
        }
        match self.execute("shapedata.set_add", &Value::Object(params)) {
            Ok(answer) => {
                self.ui.panes.sets.chosen = answer.get("name").and_then(Value::as_str).map(str::to_owned);
                self.close_add_data_set();
            }
            Err(e) => {
                if let Some(d) = self.ui.shape_data.add_set.as_mut() {
                    d.error = Some(words(&e));
                    d.focus_name = true;
                }
            }
        }
    }

    fn add_data_set_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut d) = self.ui.shape_data.add_set.take() else { return };
        let screen = ctx.content_rect();
        let width = (screen.width() - 60.0).clamp(280.0, 380.0);
        let (mut ok, mut cancel) = (false, false);
        // A list that is open closes on Escape in the frame it is pressed, before the dialog could see it; the message over the dialog takes the keys while it is up.
        let list_open = egui::Popup::is_any_open(ctx);
        let covered = d.asking_name;
        let mut seen: Vec<(String, egui::Rect, bool)> = Vec::new();
        let modal = egui::Modal::new(Id::unique("add_shape_data_set_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            ui.label(RichText::new("Add Shape Data Set").font(theme::font(size::TAB + 1.0)).color(t.text));
            ui.add_space(8.0);
            heading(ui, &t, "Name");
            let name = ui.add(
                TextEdit::singleline(&mut d.name)
                    .id(Id::unique("add_shape_data_set_name"))
                    .font(theme::font(size::LABEL))
                    .text_color(t.text)
                    .desired_width(ui.available_width())
                    .char_limit(MAX_SET_NAME_CHARS),
            );
            name.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, "Name"));
            seen.push(("setadd.name".to_owned(), name.rect, true));
            if d.focus_name && !covered {
                name.request_focus();
                d.focus_name = false;
            }
            if !covered && name.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                ok = true;
            }
            ui.add_space(8.0);
            let words_of = |text: &str| RichText::new(text).font(theme::font(size::LABEL)).color(t.text);
            let choices = [
                (SetSource::New, "setadd.source.new", "Create a new set", true),
                (SetSource::Shape, "setadd.source.shape", "Create a new set from the selected shape", d.shape.is_some()),
                (SetSource::Set, "setadd.source.set", "Create a new set from an existing set", !d.sets.is_empty()),
            ];
            for (source, key, label, enabled) in choices {
                let radio = ui.add_enabled(enabled, egui::RadioButton::new(d.source == source, words_of(label)));
                seen.push((key.to_owned(), radio.rect, enabled));
                if radio.clicked() {
                    d.source = source;
                    d.error = None;
                }
            }
            ui.add_space(4.0);
            let from_set = d.source == SetSource::Set;
            ui.indent("add_shape_data_set_existing", |ui| {
                heading(ui, &t, "Existing set");
                let chosen = d.sets.get(d.existing).map_or_else(String::new, |n| n.to_string());
                let list = ui
                    .add_enabled_ui(from_set, |ui| {
                        egui::ComboBox::from_id_salt("add_shape_data_set_from")
                            .selected_text(RichText::new(chosen).font(theme::font(size::LABEL)))
                            .width(ui.available_width() - 8.0)
                            .show_ui(ui, |ui| {
                                for (at, set) in d.sets.iter().enumerate() {
                                    let row = ui.selectable_label(at == d.existing, &**set);
                                    seen.push((format!("setadd.existing.{at}"), row.rect, true));
                                    if row.clicked() {
                                        d.existing = at;
                                    }
                                }
                            })
                    })
                    .inner;
                list.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, from_set, "Existing set"));
                seen.push(("setadd.existing".to_owned(), list.response.rect, from_set));
            });
            if let Some(error) = &d.error {
                ui.add_space(4.0);
                let said = ui.add(egui::Label::new(RichText::new(error.as_str()).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
                seen.push(("setadd.error".to_owned(), said.rect, true));
            }
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                crate::widgets::dialog_help(ui, "add_shape_data_set", None);
                for (label, key, is_ok) in [("OK", "setadd.ok", true), ("Cancel", "setadd.cancel", false)] {
                    let button = ui.add(egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
                    seen.push((key.to_owned(), button.rect, true));
                    if button.clicked() {
                        if is_ok { ok = true } else { cancel = true }
                    }
                }
            });
        });
        crate::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        if !covered && !list_open {
            if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
                cancel = true;
            }
            if ctx.memory(|m| m.focused().is_none()) && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
                ok = true;
            }
        }
        self.ui.shape_data.add_set = Some(d);
        if cancel {
            self.close_add_data_set();
        } else if ok {
            self.apply_add_data_set();
            ctx.request_repaint();
        }
        if covered {
            self.name_required_card(ctx, t);
        }
    }

    /// The message that a name is required: its OK, Enter and Escape return to the dialog.
    fn name_required_card(&mut self, ctx: &Context, t: Tokens) {
        let card = Card {
            id: "card_data_set_name",
            heading: "A name is required",
            detail: "Type a name for the new shape data set.",
            buttons: &[("OK", "setname.ok", true)],
            cancel: 0,
        };
        let entered = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
        if (self.show_card(ctx, t, &card).is_some() || entered)
            && let Some(d) = self.ui.shape_data.add_set.as_mut()
        {
            d.asking_name = false;
            d.focus_name = true;
            ctx.request_repaint();
        }
    }

    /// Delete asks first: Yes deletes the set, No and Escape change nothing.
    fn delete_data_set_card(&mut self, ctx: &Context, t: Tokens) {
        let Some(name) = self.ui.shape_data.delete_set.clone() else { return };
        let heading = format!("Delete the shape data set \"{}\" from this drawing?", shown(&name, 40));
        let card = Card {
            id: "card_delete_data_set",
            heading: &heading,
            detail: "The fields it gave to shapes are taken away from them. Their other fields stay.",
            buttons: &[("Yes", "setdelete.yes", true), ("No", "setdelete.no", true)],
            cancel: 1,
        };
        let Some(answer) = self.show_card(ctx, t, &card) else { return };
        self.close_delete_data_set();
        if answer == 0 {
            self.delete_data_set(&name);
        }
        ctx.request_repaint();
    }

    fn delete_data_set(&mut self, name: &str) {
        if let Err(e) = self.execute("shapedata.set_delete", &json!({ "name": name })) {
            self.set_notice(&words(&e));
        }
    }

    /// The message that Shape Data definitions are protected (census part 34): Delete or Apply was refused for `LockCustProp`, nothing was changed, and its OK, Enter and Escape close it.
    fn set_protected_card(&mut self, ctx: &Context, t: Tokens) {
        let card = Card {
            id: "card_shape_data_protected",
            heading: PROTECTED_HEADING,
            detail: PROTECTED_DETAIL,
            buttons: &[("OK", "setprotected.ok", true)],
            cancel: 0,
        };
        let entered = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
        if self.show_card(ctx, t, &card).is_some() || entered {
            self.ui.shape_data.set_protected = false;
            ctx.request_repaint();
        }
    }
}
