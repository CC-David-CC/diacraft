//! The Paste Special dialog (vector V10): Home › Clipboard ›
//! Paste › Paste Special..., the right-click menu of an empty part of the page and of a picture, and Ctrl+Alt+V.
//!
//! **What it shows.** Title Paste Special. An **As** list of the formats the system clipboard holds that DiaCraft reads, one entry for each kind, in the order
//! a plain Paste tries them, with the first selected: the one a plain Paste takes (`system_clipboard/special.rs`). Under the list a **Result** line says in one
//! sentence what the selected entry makes. Two choices, **Paste** (selected) and **Paste link**, and a **Display as icon** box: the last two are shown and
//! always quiet, as the census saw them, since DiaCraft makes no link to another program's data and no embedded object. Then **OK** and **Cancel**.
//!
//! **OK** runs `window.pasteSpecial {format}`, which reads the selected format alone and pastes it where a plain Paste would, as one undo step, and selects
//! what it made. A refusal of that format is said in the dialog in words, which stays open; no other format takes its place. A clipboard that changed since
//! it was listed pastes nothing, and the dialog says so and lists it again. **Cancel** and Escape change nothing.
//!
//! **Reading the clipboard never blocks the window**: the list and the read are the host's, on its own thread, and are polled each frame
//! (`advance_paste_special`). A host that cannot list (the browser's, none at all) leaves the command quiet, and so does a program's call over the control
//! channel, which reads nothing of the system clipboard. A program that wants a format pasted names it (`format`), and no dialog opens.

use diacraft_engine::EngineError;
use diacraft_engine::doc::{Owner, ShapeType};
use egui::{Context, Id, Key, Modifiers, RichText, vec2};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::system_clipboard::{Ask, Listed, OneRead, PasteFormat, PendingAnswer, ShapesOffer};
use crate::theme::{self, Tokens, size};

const COMMAND: &str = "window.pasteSpecial";

/// What the dialog says when the clipboard changed between its list and OK.
pub const CHANGED: &str = "The clipboard changed after its formats were listed, so nothing was pasted. The list shows what it holds now.";

/// What the dialog says when the clipboard holds nothing DiaCraft reads.
pub const NOTHING: &str = "The clipboard holds nothing DiaCraft can paste.";

/// The height of the As list, in points: six rows show at once, and more scroll.
const LIST_H: f32 = 6.0 * 22.0;

/// Where the dialog is.
enum Phase {
    /// The formats are being listed.
    Listing(Box<dyn PendingAnswer<Result<Listed, String>>>),
    /// What the clipboard held when it was listed.
    Listed(Listed),
    /// Nothing could be listed; the dialog says why.
    Unlisted,
}

/// The Paste Special dialog while it is open.
pub(crate) struct SpecialDialog {
    /// Where the paste goes: the page, and the right click that opened it.
    ask: Ask,
    phase: Phase,
    selected: Option<PasteFormat>,
    /// Why nothing was pasted, or why nothing could be listed.
    said: Option<String>,
    /// The session's count of drawings when it opened: another drawing closes it.
    document: u64,
}

/// A read of one format on its way.
pub(crate) struct OneReading {
    pending: Box<dyn PendingAnswer<OneRead>>,
    ask: Ask,
    /// Whether the dialog's OK asked for it: Cancel drops it, and what it ends with is said in the dialog.
    dialog: bool,
    document: u64,
}

fn failed(msg: impl Into<String>) -> EngineError {
    EngineError::Failed { cmd: COMMAND.to_owned(), msg: msg.into() }
}

/// An engine error as the dialog says it: its words, as a sentence.
fn sentence(e: &EngineError) -> String {
    let words = match e {
        EngineError::Failed { msg, .. }
        | EngineError::BadParams { msg, .. }
        | EngineError::StencilUnavailable { msg, .. }
        | EngineError::NotLoaded { msg, .. } => msg.clone(),
        EngineError::Disabled { reason, .. } => reason.clone(),
        other => other.to_string(),
    };
    let mut chars = words.chars();
    let first = chars.next().map(|c| c.to_uppercase().collect::<String>()).unwrap_or_default();
    let mut out = first + chars.as_str();
    if !out.ends_with('.') {
        out.push('.');
    }
    out
}

impl DiacraftApp {
    /// Whether Paste Special can run now, and if not why: a drawing, no text box, and a system clipboard that lists its formats, for the person (a program's
    /// call reads nothing of the system clipboard).
    pub(crate) fn paste_special_enabled(&self) -> Result<(), String> {
        if self.session().document().is_none() {
            Err("no document open".to_owned())
        } else if self.ui.edit.editing_text() {
            Err("a text box is open: its text is pasted by its own key".to_owned())
        } else if self.automated() {
            Err("a program's call does not read the system clipboard: clipboard.paste pastes the window's own copy".to_owned())
        } else if !self.system_clipboard.as_ref().is_some_and(|host| host.lists_formats()) {
            Err("there is no system clipboard here whose formats can be listed".to_owned())
        } else {
            Ok(())
        }
    }

    /// Whether shape `id` of `page` is a picture (one inserted or pasted: a foreign shape that holds a picture), whose right-click menu has Paste Special.
    pub(crate) fn shape_is_picture(&self, page: u32, id: u32) -> bool {
        let Some(doc) = self.session().document() else { return false };
        doc.find_shape(Owner::Page(page), id)
            .and_then(|at| doc.shape(&at))
            .is_some_and(|shape| shape.kind == ShapeType::Foreign && shape.foreign.as_ref().is_some_and(|f| f.picture.is_some()))
    }

    /// Whether the dialog is open.
    pub(crate) fn paste_special_open(&self) -> bool {
        self.board.special.is_some()
    }

    /// Whether an answer of the host is awaited: the list, or a read of one format.
    pub(crate) fn paste_special_waiting(&self) -> bool {
        self.board.one.is_some() || self.board.special.as_ref().is_some_and(|d| matches!(d.phase, Phase::Listing(_)))
    }

    /// The dialog for the window state: `null` when closed, else where it is (`listing`, `listed`, `unlisted` or `reading`), the formats listed by their
    /// words and names, the one selected, its Result line and what the dialog says.
    pub fn paste_special_state(&self) -> Value {
        let Some(dialog) = &self.board.special else { return Value::Null };
        let reading = self.board.one.as_ref().is_some_and(|r| r.dialog);
        let (phase, formats) = match &dialog.phase {
            Phase::Listing(_) => ("listing", &[][..]),
            Phase::Listed(listed) if reading => ("reading", listed.formats.as_slice()),
            Phase::Listed(listed) => ("listed", listed.formats.as_slice()),
            Phase::Unlisted => ("unlisted", &[][..]),
        };
        json!({
            "phase": phase,
            "formats": formats.iter().map(|f| f.id()).collect::<Vec<_>>(),
            "names": formats.iter().map(|f| f.name()).collect::<Vec<_>>(),
            "selected": dialog.selected.map(PasteFormat::id),
            "result": dialog.selected.map(PasteFormat::result),
            "said": dialog.said,
        })
    }

    /// Opens the dialog and starts the list of the formats; one that is open stays as it is.
    pub(crate) fn open_paste_special(&mut self, at: Option<(f64, f64)>) -> diacraft_engine::Result<()> {
        if self.board.special.is_some() {
            return Ok(());
        }
        let page = self.current_page().ok_or_else(|| failed("no document open"))?;
        let wake = self.clipboard_wake();
        let pending =
            self.system_clipboard.as_mut().and_then(|host| host.list_formats(wake)).ok_or_else(|| failed("the system clipboard cannot be listed"))?;
        self.board.special = Some(SpecialDialog {
            ask: Ask { page, at },
            phase: Phase::Listing(pending),
            selected: None,
            said: None,
            document: self.session.document_serial(),
        });
        Ok(())
    }

    /// Closes the dialog: nothing is pasted, and a read its OK started is given up.
    pub(crate) fn close_paste_special(&mut self) {
        self.board.special = None;
        if self.board.one.as_ref().is_some_and(|r| r.dialog) {
            self.board.one = None;
        }
    }

    /// Reads `format` alone from the system clipboard and pastes it. From the open dialog (its OK) the clipboard must be as the dialog listed it; else
    /// (a call that names the format) it is read as it is now, at `at` if given.
    pub(crate) fn paste_special_as(&mut self, format: PasteFormat, at: Option<(f64, f64)>) -> diacraft_engine::Result<()> {
        if self.board.one.is_some() {
            return Err(failed("a paste is still reading the system clipboard"));
        }
        let page = self.current_page().ok_or_else(|| failed("no document open"))?;
        // With no place asked, where a plain Paste would put it: at a click on empty paper that still stands.
        let click = self.click_to_paste_at();
        let (ask, snapshot, dialog) = match &self.board.special {
            Some(open) => match &open.phase {
                Phase::Listed(listed) if listed.formats.contains(&format) => {
                    (Ask { page: open.ask.page, at: at.or(open.ask.at).or(click) }, Some(listed.snapshot.clone()), true)
                }
                Phase::Listed(_) => return Err(failed(format!("the clipboard holds no {}", format.name()))),
                Phase::Listing(_) | Phase::Unlisted => return Err(failed("the formats of the clipboard are not listed")),
            },
            None => (Ask { page, at: at.or(click) }, None, false),
        };
        let wake = self.clipboard_wake();
        let pending = self
            .system_clipboard
            .as_mut()
            .and_then(|host| host.read_format(format, snapshot, wake))
            .ok_or_else(|| failed("the system clipboard cannot be read"))?;
        self.board.one = Some(OneReading { pending, ask, dialog, document: self.session.document_serial() });
        if let Some(open) = self.board.special.as_mut() {
            open.said = None;
        }
        Ok(())
    }

    /// The frame's look at the answers of the host: the list, and a read of one format, which is pasted.
    pub(crate) fn advance_paste_special(&mut self) {
        let document = self.session.document_serial();
        // The dialog and its read go with the drawing they were about.
        if self.board.special.as_ref().is_some_and(|d| d.document != document) {
            self.close_paste_special();
        }
        if let Some(dialog) = self.board.special.as_mut()
            && let Phase::Listing(pending) = &mut dialog.phase
            && let Some(answer) = pending.poll()
        {
            match answer {
                Ok(listed) => {
                    dialog.selected = listed.formats.first().copied();
                    dialog.phase = Phase::Listed(listed);
                }
                Err(why) => {
                    dialog.said = Some(format!("The system clipboard could not be read: {why}"));
                    dialog.phase = Phase::Unlisted;
                }
            }
        }
        let Some(mut reading) = self.board.one.take() else { return };
        if reading.document != document {
            log::debug!("a Paste Special read was dropped: another drawing");
            return;
        }
        match reading.pending.poll() {
            None => self.board.one = Some(reading),
            Some(answer) => self.one_read_ended(answer, reading.ask, reading.dialog),
        }
    }

    /// Lists the clipboard again, saying `said`.
    fn list_again(&mut self, said: &str) {
        let wake = self.clipboard_wake();
        let pending = self.system_clipboard.as_mut().and_then(|host| host.list_formats(wake));
        if let Some(dialog) = self.board.special.as_mut() {
            dialog.said = Some(said.to_owned());
            dialog.selected = None;
            dialog.phase = match pending {
                Some(pending) => Phase::Listing(pending),
                None => Phase::Unlisted,
            };
        }
    }

    fn one_read_ended(&mut self, answer: OneRead, ask: Ask, dialog: bool) {
        // Cancel gives up the read of its OK; a dialog closed meanwhile wants nothing pasted.
        if dialog && self.board.special.is_none() {
            return;
        }
        let pasted = match answer {
            OneRead::Changed if dialog => {
                self.list_again(CHANGED);
                return;
            }
            OneRead::Changed => Err("Nothing was pasted: the system clipboard changed while it was read".to_owned()),
            OneRead::Read(offer) => self.paste_one(&offer, ask),
        };
        match pasted {
            Ok(()) if dialog => self.board.special = None,
            Ok(()) => {}
            Err(words) => match self.board.special.as_mut().filter(|_| dialog) {
                Some(open) => open.said = Some(words),
                None => self.set_notice(&words),
            },
        }
    }

    /// Pastes what one format held where `ask` says: the shapes by `edit.paste`, another program's content by `edit.paste_external`; a refusal in words.
    fn paste_one(&mut self, offer: &ShapesOffer, ask: Ask) -> Result<(), String> {
        if *offer == ShapesOffer::Unavailable {
            return Err("The system clipboard cannot be reached.".to_owned());
        }
        self.paste_offer_at(offer, ask).map_err(|e| sentence(&e))
    }

    /// The dialog over the window, and its keys: Escape is Cancel, Enter is OK, and the arrows move the selection in the list.
    pub(crate) fn paste_special_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut dialog) = self.board.special.take() else { return };
        let reading = self.board.one.as_ref().is_some_and(|r| r.dialog);
        let screen = ctx.content_rect();
        let width = (screen.width() - 60.0).clamp(260.0, 380.0);
        let list_h = (screen.height() - 290.0).clamp(44.0, LIST_H);
        let formats: Vec<PasteFormat> = match &dialog.phase {
            Phase::Listed(listed) => listed.formats.clone(),
            Phase::Listing(_) | Phase::Unlisted => Vec::new(),
        };
        let can_ok = !reading && dialog.selected.is_some_and(|f| formats.contains(&f));
        let mut asked = Asked::default();
        let mut seen: Vec<(String, egui::Rect, bool)> = Vec::new();
        let modal = egui::Modal::new(Id::unique("paste_special_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            ui.label(RichText::new("Paste Special").font(theme::font(size::TAB + 1.0)).color(t.text));
            ui.add_space(4.0);
            ui.label(RichText::new("Source: the system clipboard").font(theme::font(size::LABEL)).color(t.text_dim));
            ui.add_space(6.0);
            choices(ui, t, &mut seen);
            ui.add_space(4.0);
            ui.label(RichText::new("As:").font(theme::font(size::LABEL)).color(t.text_dim));
            let mut list = List { dialog: &mut dialog, formats: &formats, reading, t, seen: &mut seen };
            let frame = egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.set_width(ui.available_width());
                egui::ScrollArea::vertical()
                    .id_salt("paste_special_list")
                    .min_scrolled_height(list_h)
                    .max_height(list_h)
                    .auto_shrink([false, false])
                    .show(ui, |ui| list.rows(ui))
                    .inner
            });
            asked.ok |= frame.inner;
            seen.push(("paste_special.list".to_owned(), frame.response.rect, true));
            ui.add_space(4.0);
            // Shown and always quiet: DiaCraft makes no embedded object.
            let mut icon = false;
            let icon_box = ui.add_enabled(false, egui::Checkbox::new(&mut icon, label(t, "Display as icon")));
            seen.push(("paste_special.icon".to_owned(), icon_box.rect, false));
            ui.add_space(6.0);
            said_lines(ui, t, &dialog, &formats, reading, &mut seen);
            ui.add_space(8.0);
            asked = asked.or(buttons(ui, can_ok, &mut seen));
        });
        crate::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        if !egui::Popup::is_any_open(ctx) {
            asked = asked.or(keys(ctx, &mut dialog, &formats, reading));
        }
        self.board.special = Some(dialog);
        if asked.cancel {
            self.close_paste_special();
        } else if asked.ok && can_ok {
            self.paste_the_selected();
        }
    }

    /// OK: `window.pasteSpecial` of the entry selected; a refusal of the command itself is said in the dialog.
    fn paste_the_selected(&mut self) {
        let Some(format) = self.board.special.as_ref().and_then(|d| d.selected) else { return };
        if let Err(e) = self.execute(COMMAND, &json!({"format": format.id()}))
            && let Some(open) = self.board.special.as_mut()
        {
            open.said = Some(sentence(&e));
        }
    }
}

/// What the person asked of the dialog in a frame.
#[derive(Clone, Copy, Default)]
struct Asked {
    ok: bool,
    cancel: bool,
}

impl Asked {
    fn or(self, other: Asked) -> Asked {
        Asked { ok: self.ok || other.ok, cancel: self.cancel || other.cancel }
    }
}

fn label(t: Tokens, words: &str) -> RichText {
    RichText::new(words).font(theme::font(size::LABEL)).color(t.text)
}

/// Paste, chosen, and Paste link, shown and always quiet: DiaCraft links to no other program's data.
fn choices(ui: &mut egui::Ui, t: Tokens, seen: &mut Vec<(String, egui::Rect, bool)>) {
    ui.horizontal(|ui| {
        let paste = ui.radio(true, label(t, "Paste"));
        seen.push(("paste_special.paste".to_owned(), paste.rect, true));
        ui.add_space(12.0);
        let link = ui.add_enabled(false, egui::RadioButton::new(false, label(t, "Paste link")));
        seen.push(("paste_special.link".to_owned(), link.rect, false));
    });
}

/// The As list's rows.
struct List<'a> {
    dialog: &'a mut SpecialDialog,
    formats: &'a [PasteFormat],
    reading: bool,
    t: Tokens,
    seen: &'a mut Vec<(String, egui::Rect, bool)>,
}

impl List<'_> {
    /// The rows; whether one was double-clicked (OK).
    fn rows(&mut self, ui: &mut egui::Ui) -> bool {
        ui.set_width(ui.available_width());
        let dim = |words: &str| RichText::new(words).font(theme::font(size::LABEL)).color(self.t.text_dim);
        match &self.dialog.phase {
            Phase::Listing(_) => {
                ui.label(dim("Reading what the clipboard holds…"));
            }
            Phase::Listed(_) if self.formats.is_empty() => {
                let r = ui.add(egui::Label::new(dim(NOTHING)).wrap());
                self.seen.push(("paste_special.nothing".to_owned(), r.rect, false));
            }
            Phase::Listed(_) | Phase::Unlisted => {}
        }
        // Each row as wide as the list, its name at the left.
        ui.with_layout(egui::Layout::top_down_justified(egui::Align::LEFT), |ui| {
            let mut ok = false;
            for format in self.formats {
                let row =
                    ui.add_enabled(!self.reading, egui::Button::selectable(self.dialog.selected == Some(*format), label(self.t, format.name())));
                self.seen.push((format!("paste_special.as.{}", format.id()), row.rect, !self.reading));
                if row.clicked() {
                    self.dialog.selected = Some(*format);
                    self.dialog.said = None;
                }
                ok |= row.double_clicked();
            }
            ok
        })
        .inner
    }
}

/// The Result line of the entry selected, a line while a format is read, and what the dialog says.
fn said_lines(
    ui: &mut egui::Ui,
    t: Tokens,
    dialog: &SpecialDialog,
    formats: &[PasteFormat],
    reading: bool,
    seen: &mut Vec<(String, egui::Rect, bool)>,
) {
    if let Some(format) = dialog.selected.filter(|f| formats.contains(f)) {
        let r = ui.add(egui::Label::new(label(t, &format!("Result: {}", format.result()))).wrap());
        seen.push(("paste_special.result".to_owned(), r.rect, true));
    }
    if reading {
        ui.label(RichText::new("Reading the format chosen…").font(theme::font(size::LABEL)).color(t.text_dim));
    }
    if let Some(said) = &dialog.said {
        ui.add_space(4.0);
        let r = ui.add(egui::Label::new(RichText::new(said).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
        seen.push(("paste_special.said".to_owned(), r.rect, true));
    }
}

/// OK, enabled with an entry selected and no read on its way, and Cancel.
fn buttons(ui: &mut egui::Ui, can_ok: bool, seen: &mut Vec<(String, egui::Rect, bool)>) -> Asked {
    let mut asked = Asked::default();
    ui.horizontal(|ui| {
        crate::widgets::dialog_help(ui, "paste_special", None);
        for (words, key, primary) in [("OK", "paste_special.ok", true), ("Cancel", "paste_special.cancel", false)] {
            let enabled = !primary || can_ok;
            let b = ui.add_enabled(enabled, egui::Button::new(RichText::new(words).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
            seen.push((key.to_owned(), b.rect, enabled));
            if b.clicked() {
                if primary { asked.ok = true } else { asked.cancel = true }
            }
        }
    });
    asked
}

/// The dialog's keys: Escape is Cancel, Enter is OK, and Up and Down move the selection in the list.
fn keys(ctx: &Context, dialog: &mut SpecialDialog, formats: &[PasteFormat], reading: bool) -> Asked {
    let cancel = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
    let ok = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
    let down = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowDown));
    let up = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowUp));
    if (down || up) && !reading {
        let at = dialog.selected.and_then(|f| formats.iter().position(|g| *g == f));
        let next = match at {
            Some(i) if down => formats.get(i.saturating_add(1)).or(formats.get(i)),
            Some(i) => i.checked_sub(1).and_then(|j| formats.get(j)).or(formats.get(i)),
            None => formats.first(),
        };
        if let Some(next) = next {
            dialog.selected = Some(*next);
            dialog.said = None;
        }
    }
    Asked { ok, cancel }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_engine_error_is_said_as_a_sentence() {
        let e = EngineError::Failed { cmd: "edit.paste".to_owned(), msg: "nothing was pasted: the PNG picture is broken".to_owned() };
        assert_eq!(sentence(&e), "Nothing was pasted: the PNG picture is broken.");
        let e = EngineError::Failed { cmd: "edit.paste".to_owned(), msg: String::new() };
        assert_eq!(sentence(&e), ".");
        let e = EngineError::Disabled { cmd: "x".to_owned(), reason: "Ünïcødé first.".to_owned() };
        assert_eq!(sentence(&e), "Ünïcødé first.");
    }
}
