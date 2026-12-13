//! Insert > ScreenTip changes a shape's Comment cell; the window's one tip widget shows that text once the pointer has rested on the shape.

use diacraft_engine::draw::screen_tip::{self, MAX_BYTES};
use diacraft_engine::{EngineError, Result};
use egui::{Context, Id, Key, Modifiers, Pos2, RichText, ScrollArea, TextEdit, vec2};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::edit::{Cx, HIT_REACH};
use crate::theme::{self, Tokens, size};

pub(crate) struct ScreenTipDialog {
    generation: u64,
    page: u32,
    id: u32,
    initial: String,
    text: String,
    truncated: bool,
    focus: bool,
    error: Option<String>,
}

/// The tip last read from the drawing and whose it is: it is read again only when the pointer comes to another shape or the drawing changes.
pub(crate) struct ScreenTipRead {
    drawing: u64,
    revision: u64,
    page: u32,
    shape: u32,
    text: String,
}

impl ScreenTipRead {
    fn is_of(&self, drawing: u64, revision: u64, page: u32, shape: u32) -> bool {
        self.drawing == drawing && self.revision == revision && self.page == page && self.shape == shape
    }
}

impl DiacraftApp {
    pub(crate) fn screen_tip_enabled(&self) -> std::result::Result<(), String> {
        self.command_enabled("shape.set_screen_tip")?;
        self.one_shape_selected().map(|_| ()).ok_or_else(|| "select one shape to edit its ScreenTip".to_owned())
    }

    pub(crate) fn open_screen_tip(&mut self) -> Result<()> {
        if self.ui.insert.screen_tip.is_some() {
            return Ok(());
        }
        let (page, id) = self
            .one_shape_selected()
            .ok_or_else(|| EngineError::BadParams { cmd: "window.screenTip".to_owned(), msg: "select one shape to edit its ScreenTip".to_owned() })?;
        self.commit_pending_text();
        let reply = self.execute("shape.screen_tip", &json!({"page": page, "id": id}))?;
        let text = line_feeds(reply["text"].as_str().unwrap_or_default());
        self.ui.insert.screen_tip = Some(ScreenTipDialog {
            generation: self.ui.generation,
            page,
            id,
            initial: text.clone(),
            text,
            truncated: reply["truncated"].as_bool().unwrap_or(false),
            focus: true,
            error: None,
        });
        Ok(())
    }

    pub(crate) fn close_screen_tip(&mut self) {
        self.ui.insert.screen_tip = None;
    }

    pub(crate) fn screen_tip_state(&self) -> Value {
        self.ui.insert.screen_tip.as_ref().map_or(
            Value::Null,
            |dialog| json!({"page": dialog.page, "id": dialog.id, "text": dialog.text, "truncated": dialog.truncated, "error": dialog.error}),
        )
    }

    pub(crate) fn screen_tip_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut dialog) = self.ui.insert.screen_tip.take() else { return };
        if dialog.generation != self.ui.generation || self.current_page() != Some(dialog.page) {
            return;
        }

        let mut ok = false;
        let mut cancel = false;
        let mut seen = Vec::new();
        let window = ctx.content_rect();
        let width = (window.width() - 60.0).clamp(200.0, 420.0);
        // What the caption, a note under the text and the buttons leave of the window's height, up to some fifteen lines.
        let text_room = (window.height() - 200.0).clamp(60.0, 240.0);
        let modal = egui::Modal::new(Id::unique("screen_tip_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            let caption = ui.label(RichText::new("ScreenTip").font(theme::font(size::TAB + 1.0)).color(t.text));
            // A text of many lines scrolls in its box, so that the buttons stay in the window.
            let scrolled = ScrollArea::vertical().id_salt("screen_tip_text").max_height(text_room).auto_shrink([false, true]).show(ui, |ui| {
                ui.add(
                    TextEdit::multiline(&mut dialog.text).desired_rows(3).desired_width(width).char_limit(MAX_BYTES).font(theme::font(size::LABEL)),
                )
            });
            let edit = scrolled.inner.labelled_by(caption.id);
            seen.push(("screentip.text", edit.rect.intersect(scrolled.inner_rect), true));
            if dialog.focus {
                edit.request_focus();
                dialog.focus = false;
            }
            if edit.changed() {
                dialog.error = None;
            }
            let fits = dialog.text.len() <= MAX_BYTES;
            if !fits {
                ui.label(RichText::new(format!("A ScreenTip is at most {MAX_BYTES} bytes.")).color(t.notice_text));
            } else if let Some(error) = &dialog.error {
                ui.label(RichText::new(error).color(t.notice_text));
            } else if dialog.truncated {
                ui.label(
                    RichText::new("The saved tip is longer than this box can show. It is kept unless you change the text here.").color(t.text_dim),
                );
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                crate::widgets::dialog_help(ui, "screen_tip", None);
                let button = |words| egui::Button::new(RichText::new(words).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0));
                let save = ui.add_enabled(fits, button("OK"));
                let close = ui.add(button("Cancel"));
                seen.push(("screentip.ok", save.rect, fits));
                seen.push(("screentip.cancel", close.rect, true));
                ok = save.clicked();
                cancel = close.clicked();
            });
        });
        crate::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        if cancel || ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape)) {
            return;
        }
        if ok {
            // Confirming an unchanged draft leaves the original cell, including an oversized or inherited one, alone.
            if dialog.text == dialog.initial {
                return;
            }
            match self.execute("shape.set_screen_tip", &json!({"page": dialog.page, "id": dialog.id, "text": line_feeds(&dialog.text)})) {
                Ok(_) => return,
                Err(error) => dialog.error = Some(diacraft_engine::shown(&error.to_string(), 300)),
            }
        }
        self.ui.insert.screen_tip = Some(dialog);
    }

    /// The ScreenTip of the shape under the pointer at `at`, for the window's one tip widget to show once the pointer has rested (`help/tips.rs`, `drawing_tip`): the shape is the one a
    /// click would pick, found in the page's scene (made here when nothing has asked for it yet, so that the tip shows with AutoConnect off and nothing selected), and its tip is read
    /// straight from the drawing's `Comment` cell, so that a pointer resting on a shape asks the engine for no command. Nothing while a text is edited or a drag is on, nor in a
    /// frame whose click showed another page (a link followed): `cx` is still the page left, and making its scene would take away the selection made on the page shown. Where the
    /// pointer is on no shape that has a tip, a tip that a press shut is let come back (`tips::drawing_tip_left`).
    pub(crate) fn shape_screen_tip(&mut self, ctx: &Context, cx: &Cx, at: Pos2) -> Option<String> {
        if self.ui.edit.editing_text() || self.ui.edit.dragging() || self.ui.page != Some(cx.page) {
            return None;
        }
        let tip = self.screen_tip_under(cx, at);
        if tip.is_none() {
            crate::help::tips::drawing_tip_left(ctx);
        }
        tip
    }

    /// The words of the tip of the shape a click at `at` would pick, if it has any.
    fn screen_tip_under(&mut self, cx: &Cx, at: Pos2) -> Option<String> {
        self.ensure_scene(cx.page);
        let shape = self.ui.edit.scene().and_then(|scene| scene.hit(cx.page_at(at), cx.reach(HIT_REACH))).map(|item| item.id)?;
        let (drawing, revision) = (self.ui.generation, self.session().revision());
        let kept = self.ui.insert.screen_tip_hover.as_ref().filter(|read| read.is_of(drawing, revision, cx.page, shape));
        let text = match kept {
            Some(read) => read.text.clone(),
            None => {
                let text = self
                    .session()
                    .document()
                    .and_then(|doc| screen_tip::read(doc, cx.page, shape).ok())
                    .map(|tip| line_feeds(&tip.text))
                    .unwrap_or_default();
                self.ui.insert.screen_tip_hover = Some(ScreenTipRead { drawing, revision, page: cx.page, shape, text: text.clone() });
                text
            }
        };
        (!text.trim().is_empty()).then_some(text)
    }
}

/// `text` with each line ending a line feed: a tip a file holds may end its lines with a carriage return and a line feed, or a carriage return alone,
/// which the tip shows as a line break and the engine refuses in a tip it is given.
fn line_feeds(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}
