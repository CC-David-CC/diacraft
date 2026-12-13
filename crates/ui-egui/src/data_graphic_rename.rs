//! The Rename Data Graphic dialog (census): Rename... in a data graphic tile's menu of the Data Graphics gallery opens it, `window.renameDataGraphic` is its command.
//!
//! The dialog is titled **Rename Data Graphic**. Its **Name** box holds the current name, selected, with the keyboard; the buttons are **Help** (the data graphics topic), **OK** and
//! **Cancel**. OK sends one `data_graphic.rename` (the undo step "Rename Data Graphic"), Cancel and Escape send nothing. What the census did not read, an empty name or a name another master
//! has, is as built (provisional): the engine refuses it in words and the dialog stays open with the words under the box.

use diacraft_engine::draw::data_graphic::definition;
use diacraft_engine::{EngineError, Result, shown};
use egui::{Context, Id, Key, Modifiers, RichText, TextEdit, vec2};
use serde_json::json;

use crate::app::DiacraftApp;
use crate::insert_links::heading;
use crate::shape_data::words;
use crate::theme::{self, Tokens, size};

/// The Rename Data Graphic dialog while it is open.
#[derive(Clone, Debug)]
pub struct RenameDialog {
    /// The data graphic being renamed, as the drawing names it.
    from: String,
    /// The name in the box.
    name: String,
    /// What the engine refused the last OK with, said in the dialog.
    error: Option<String>,
    /// How many more frames the Name box is given the keyboard: a menu that closes as the dialog opens takes the focus back in its own frame.
    focus_frames: u8,
    /// The box's text has been selected.
    selected: bool,
}

/// The frames the Name box asks for the keyboard after the dialog opens or a refusal is shown.
const FOCUS_FRAMES: u8 = 4;

/// The box's `Id`: the text typed lives under it between frames.
fn name_id() -> Id {
    Id::unique("rename_data_graphic_name")
}

impl DiacraftApp {
    /// `window.renameDataGraphic`: opens the dialog for the data graphic `name`, which the drawing must have. An open one is replaced.
    pub(crate) fn open_rename_data_graphic(&mut self, name: &str) -> Result<()> {
        const ID: &str = "window.renameDataGraphic";
        let Some(doc) = self.session.document() else {
            return Err(EngineError::Disabled { cmd: ID.to_owned(), reason: "no drawing is open".to_owned() });
        };
        let Some(found) = definition::find(doc, name) else {
            return Err(EngineError::BadParams { cmd: ID.to_owned(), msg: format!("the drawing has no data graphic called `{}`", shown(name, 64)) });
        };
        self.commit_pending_text();
        self.ui.data_graphics.renaming =
            Some(RenameDialog { name: found.name.clone(), from: found.name, error: None, focus_frames: FOCUS_FRAMES, selected: false });
        Ok(())
    }

    pub(crate) fn close_rename_data_graphic(&mut self) {
        self.ui.data_graphics.renaming = None;
    }

    /// OK: one `data_graphic.rename`; a refusal is said in the dialog, which stays.
    fn apply_rename_data_graphic(&mut self) {
        let Some(d) = self.ui.data_graphics.renaming.as_mut() else { return };
        d.error = None;
        let params = json!({"name": d.from, "to": d.name});
        match self.execute("data_graphic.rename", &params) {
            Ok(_) => self.close_rename_data_graphic(),
            Err(e) => {
                if let Some(d) = self.ui.data_graphics.renaming.as_mut() {
                    d.error = Some(words(&e));
                    d.focus_frames = FOCUS_FRAMES;
                }
            }
        }
    }

    pub(crate) fn rename_data_graphic_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut d) = self.ui.data_graphics.renaming.take() else { return };
        if !d.selected {
            // The text is selected, so that typing a name replaces the one shown.
            let mut state = egui::text_edit::TextEditState::load(ctx, name_id()).unwrap_or_default();
            let end = egui::text::CCursor::new(d.name.chars().count());
            state.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(0), end)));
            state.store(ctx, name_id());
            d.selected = true;
        }
        if d.focus_frames > 0 {
            ctx.memory_mut(|m| m.request_focus(name_id()));
            d.focus_frames -= 1;
            ctx.request_repaint();
        }
        let width = (ctx.content_rect().width() - 60.0).clamp(280.0, 380.0);
        let (mut ok, mut cancel) = (false, false);
        let mut seen: Vec<(String, egui::Rect, bool)> = Vec::new();
        let modal = egui::Modal::new(Id::unique("rename_data_graphic_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            ui.label(RichText::new("Rename Data Graphic").font(theme::font(size::TAB + 1.0)).color(t.text));
            ui.add_space(8.0);
            heading(ui, &t, "Name");
            let name = ui.add(
                TextEdit::singleline(&mut d.name)
                    .id(name_id())
                    .font(theme::font(size::LABEL))
                    .text_color(t.text)
                    .desired_width(ui.available_width())
                    .char_limit(definition::MAX_DETAIL_NAME_CHARS),
            );
            name.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, "Name"));
            seen.push(("dgrename.name".to_owned(), name.rect, true));
            if name.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                ok = true;
            }
            if let Some(error) = &d.error {
                ui.add_space(4.0);
                let said = ui.add(egui::Label::new(RichText::new(error.as_str()).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
                seen.push(("dgrename.error".to_owned(), said.rect, true));
            }
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                crate::widgets::dialog_help(ui, "rename_data_graphic", None);
                for (label, key, is_ok) in [("OK", "dgrename.ok", true), ("Cancel", "dgrename.cancel", false)] {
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
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            cancel = true;
        }
        self.ui.data_graphics.renaming = Some(d);
        if cancel {
            self.close_rename_data_graphic();
        } else if ok {
            self.apply_rename_data_graphic();
            ctx.request_repaint();
        }
    }
}
