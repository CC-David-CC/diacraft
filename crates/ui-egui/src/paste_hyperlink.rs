//! Paste as Hyperlink (vector V11):
//! Home › Clipboard › Paste › Paste as Hyperlink.
//!
//! **What it makes** (ours where the reference application is silent). DiaCraft's shapes on the system clipboard come first, as a
//! plain Paste takes them first: when they were copied from a saved drawing, their fragment names its file (fragment version 2), and the
//! command makes a new text shape that shows the file's name, with one hyperlink whose address is the file's path and whose description is its name. The
//! shapes themselves are not pasted. With no shapes there, the clipboard's plain text, when it is one web, FTP, mail or file address (the blanks at its ends
//! trimmed), becomes a new text shape that shows it, with one hyperlink to it that it describes. Either is `edit.paste_hyperlink`: one undo step, the new
//! shape selected, a shape that was selected left as it was, placed where pasted text goes or where a right click asked.
//!
//! **What it refuses, in words**, pasting nothing: shapes that name no file (copied from a drawing never saved, in a browser, whose copy never names one),
//! text that is not one address, and anything else. The shape's text, the link's description, the link having no
//! sub-address and the refusal for an unsaved drawing are provisional until the census answers.
//!
//! **When the item is quiet.** With no drawing, a text box open, a program's call (which reads nothing of the system clipboard: `edit.paste_hyperlink` takes
//! the address it is given), or no host whose formats can be listed (the browser). And while the Paste menu is open: the window lists the clipboard's
//! formats then (a list reads no content), and the item is quiet until the list comes and when it holds neither DiaCraft shapes nor text. Which text and
//! which shapes give a link is known only once they are read, and the command reads them: a read when a menu opens would read the clipboard with no paste
//! asked for.
//!
//! **Never blocks the window**: the list and the read are the host's, on its own thread, and are polled each frame (`advance_paste_hyperlink`).

use diacraft_engine::EngineError;
use diacraft_engine::draw::links::address_in;
use diacraft_engine::external::Content;
use diacraft_engine::native_fragment;
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::system_clipboard::{Ask, Listed, OneRead, PasteFormat, PendingAnswer, ShapesOffer};

const COMMAND: &str = "window.pasteAsHyperlink";

/// What is said when the clipboard holds neither DiaCraft shapes nor an address.
pub const NOTHING: &str = "Nothing was pasted: the clipboard holds no address and no DiaCraft shapes to link to";

/// What is said when the clipboard's text is not one address.
pub const NOT_AN_ADDRESS: &str = "Nothing was pasted: the clipboard's text is not one web, FTP, mail or file address";

/// What is said when the shapes on the clipboard name no file (provisional until a later change(b)).
pub const NO_FILE: &str =
    "Nothing was pasted: the shapes on the clipboard name no drawing file to link to (they were copied from a drawing never saved, or in a browser)";

/// What is said when the clipboard changed while it was read.
pub const CHANGED: &str = "Nothing was pasted: the system clipboard changed while it was read";

/// A Paste as Hyperlink on its way: the list of the clipboard's formats, then the read of the one that gives the link.
pub(crate) struct LinkReading {
    phase: Phase,
    ask: Ask,
    /// The session's count of drawings when it was asked: another drawing drops it.
    document: u64,
}

enum Phase {
    Listing(Box<dyn PendingAnswer<Result<Listed, String>>>),
    Reading(Box<dyn PendingAnswer<OneRead>>),
}

/// The list of the clipboard's formats the open Paste menu asked for, which says whether the item is quiet.
pub(crate) struct LinkProbe {
    pending: Option<Box<dyn PendingAnswer<Result<Listed, String>>>>,
    /// Whether it holds a format that may give a link, once listed; why it could not be listed.
    linkable: Option<Result<bool, String>>,
    document: u64,
    /// The pass of the window that last drew the item: one that is not drawn drops it.
    kept: u64,
}

fn failed(msg: impl Into<String>) -> EngineError {
    EngineError::Failed { cmd: COMMAND.to_owned(), msg: msg.into() }
}

/// Whether `listed` holds a format that may give a link: DiaCraft's shapes, or plain text.
fn linkable(listed: &Listed) -> bool {
    listed.formats.iter().any(|f| matches!(f, PasteFormat::Shapes | PasteFormat::Text))
}

/// The format Paste as Hyperlink reads: DiaCraft's shapes when they are there, as a plain Paste takes them first, else the plain text.
fn format_to_read(listed: &Listed) -> Option<PasteFormat> {
    [PasteFormat::Shapes, PasteFormat::Text].into_iter().find(|f| listed.formats.contains(f))
}

/// The name of the file `path` names, without its folder: what follows the last `/` or `\`. The path as it is when it ends in one.
pub(crate) fn file_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().filter(|name| !name.is_empty()).unwrap_or(path)
}

/// The address and the text of the link what one read found gives, or why it gives none, as a sentence.
fn link_of(offer: &ShapesOffer) -> Result<(String, String), String> {
    match offer {
        ShapesOffer::Shapes(bytes) => match native_fragment::source_of(bytes) {
            Ok(Some(path)) => {
                let name = file_name(&path).to_owned();
                Ok((path, name))
            }
            Ok(None) => Err(NO_FILE.to_owned()),
            Err(why) => Err(format!("Nothing was pasted: {why}")),
        },
        ShapesOffer::External(content) => match &content.content {
            Content::Text(text) => address_in(text).map(|address| (address.to_owned(), address.to_owned())).ok_or_else(|| NOT_AN_ADDRESS.to_owned()),
            Content::Picture(_) | Content::Shapes(_) | Content::Files(_) => Err(NOTHING.to_owned()),
        },
        ShapesOffer::Refused(why) => Err(format!("Nothing was pasted: {why}")),
        ShapesOffer::Unreadable(why) => Err(format!("Nothing was pasted: the system clipboard could not be read: {why}")),
        ShapesOffer::Unavailable => Err("Nothing was pasted: the system clipboard cannot be reached".to_owned()),
        ShapesOffer::Own | ShapesOffer::Other | ShapesOffer::Empty => Err(NOTHING.to_owned()),
    }
}

impl DiacraftApp {
    /// Whether Paste as Hyperlink can run now, and if not why: a drawing, no text box, a person's call, a system clipboard whose formats can be listed, and,
    /// while the Paste menu lists them, a clipboard that holds DiaCraft shapes or text.
    pub(crate) fn paste_hyperlink_enabled(&self) -> Result<(), String> {
        if self.session().document().is_none() {
            return Err("no document open".to_owned());
        }
        if self.ui.edit.editing_text() {
            return Err("a text box is open: its text is pasted by its own key".to_owned());
        }
        if self.automated() {
            return Err(
                "a program's call does not read the system clipboard: edit.paste_hyperlink makes a link to the address it is given".to_owned()
            );
        }
        if !self.system_clipboard.as_ref().is_some_and(|host| host.lists_formats()) {
            return Err("there is no system clipboard here whose formats can be listed".to_owned());
        }
        match self.board.link_probe.as_ref().filter(|probe| probe.document == self.session.document_serial()).map(|probe| &probe.linkable) {
            Some(None) => Err("reading what the clipboard holds".to_owned()),
            Some(Some(Ok(false))) => Err("the clipboard holds no address and no DiaCraft shapes to link to".to_owned()),
            // Not listed (the menu is closed), listed with something to read, or a list that failed: the command reads and says what it found.
            None | Some(Some(Ok(true) | Err(_))) => Ok(()),
        }
    }

    /// The open Paste menu draws the item in this pass: its list of the clipboard's formats is kept, and started when there is none.
    pub(crate) fn keep_link_probe(&mut self, ctx: &egui::Context) {
        let pass = ctx.cumulative_pass_nr();
        let document = self.session.document_serial();
        if let Some(probe) = self.board.link_probe.as_mut().filter(|probe| probe.document == document) {
            probe.kept = pass;
            return;
        }
        let wake = self.clipboard_wake();
        let pending = if self.paste_hyperlink_lists() { self.system_clipboard.as_mut().and_then(|host| host.list_formats(wake)) } else { None };
        // A host that cannot list leaves the item quiet by its own rule: nothing is kept.
        self.board.link_probe = pending.map(|pending| LinkProbe { pending: Some(pending), linkable: None, document, kept: pass });
    }

    /// Whether the item would be listed for: everything [`Self::paste_hyperlink_enabled`] asks but what the clipboard holds.
    fn paste_hyperlink_lists(&self) -> bool {
        self.session().document().is_some()
            && !self.ui.edit.editing_text()
            && !self.automated()
            && self.system_clipboard.as_ref().is_some_and(|host| host.lists_formats())
    }

    /// Starts Paste as Hyperlink: the clipboard's formats are listed, then the one that gives the link is read (`advance_paste_hyperlink`). It goes where
    /// `at` says (paper inches), else where pasted text goes.
    pub(crate) fn paste_as_hyperlink(&mut self, at: Option<(f64, f64)>) -> diacraft_engine::Result<()> {
        if self.board.link.is_some() {
            return Err(failed("a Paste as Hyperlink is still reading the system clipboard"));
        }
        let page = self.current_page().ok_or_else(|| failed("no document open"))?;
        let wake = self.clipboard_wake();
        let pending =
            self.system_clipboard.as_mut().and_then(|host| host.list_formats(wake)).ok_or_else(|| failed("the system clipboard cannot be listed"))?;
        self.board.link = Some(LinkReading { phase: Phase::Listing(pending), ask: Ask { page, at }, document: self.session.document_serial() });
        Ok(())
    }

    /// Whether an answer of the host is awaited: the Paste menu's list, or a Paste as Hyperlink on its way.
    pub(crate) fn paste_hyperlink_waiting(&self) -> bool {
        self.board.link.is_some() || self.board.link_probe.as_ref().is_some_and(|probe| probe.pending.is_some())
    }

    /// The frame's look at the answers of the host: the Paste menu's list, dropped once the menu is no longer drawn, and a Paste as Hyperlink on its way.
    pub(crate) fn advance_paste_hyperlink(&mut self, ctx: &egui::Context) {
        let document = self.session.document_serial();
        let pass = ctx.cumulative_pass_nr();
        if self.board.link_probe.as_ref().is_some_and(|probe| probe.document != document || probe.kept < pass) {
            self.board.link_probe = None;
        }
        if let Some(probe) = self.board.link_probe.as_mut()
            && let Some(answer) = probe.pending.as_mut().and_then(|pending| pending.poll())
        {
            probe.pending = None;
            probe.linkable = Some(answer.map(|listed| linkable(&listed)));
        }
        let Some(reading) = self.board.link.take() else { return };
        if reading.document != document {
            log::debug!("a Paste as Hyperlink was dropped: another drawing");
            return;
        }
        let LinkReading { phase, ask, .. } = reading;
        match phase {
            Phase::Listing(mut pending) => match pending.poll() {
                None => self.board.link = Some(LinkReading { phase: Phase::Listing(pending), ask, document }),
                Some(Err(why)) => self.set_notice(&format!("Nothing was pasted: the system clipboard could not be read: {why}")),
                Some(Ok(listed)) => {
                    let Some(format) = format_to_read(&listed) else {
                        self.set_notice(NOTHING);
                        return;
                    };
                    let wake = self.clipboard_wake();
                    match self.system_clipboard.as_mut().and_then(|host| host.read_format(format, Some(listed.snapshot), wake)) {
                        Some(pending) => self.board.link = Some(LinkReading { phase: Phase::Reading(pending), ask, document }),
                        None => self.set_notice("Nothing was pasted: the system clipboard cannot be read"),
                    }
                }
            },
            Phase::Reading(mut pending) => match pending.poll() {
                None => self.board.link = Some(LinkReading { phase: Phase::Reading(pending), ask, document }),
                Some(OneRead::Changed) => self.set_notice(CHANGED),
                Some(OneRead::Read(offer)) => {
                    let made = link_of(&offer).and_then(|(address, text)| self.paste_link(&address, &text, ask).map_err(|e| e.to_string()));
                    if let Err(words) = made {
                        self.set_notice(&words);
                    }
                }
            },
        }
    }

    /// `edit.paste_hyperlink` of `address` showing `text` where `ask` says; the shape made is selected.
    fn paste_link(&mut self, address: &str, text: &str, ask: Ask) -> diacraft_engine::Result<()> {
        let mut params = ask.params();
        if let Some(map) = params.as_object_mut() {
            map.insert("address".to_owned(), json!(address));
            map.insert("description".to_owned(), json!(text));
        }
        let answer = self.execute("edit.paste_hyperlink", &params)?;
        let ids: Vec<u32> = answer
            .get("ids")
            .and_then(Value::as_array)
            .map(|list| list.iter().filter_map(|v| v.as_u64().and_then(|n| u32::try_from(n).ok())).collect())
            .unwrap_or_default();
        self.select(&ids);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_name_is_what_follows_the_last_separator() {
        assert_eq!(file_name("/home/a/plan.diacraft"), "plan.diacraft");
        assert_eq!(file_name(r"C:\Users\a\plan.diacraft"), "plan.diacraft");
        assert_eq!(file_name("plan.diacraft"), "plan.diacraft");
        assert_eq!(file_name("/home/a/"), "/home/a/", "a path that ends in a separator is shown whole");
        assert_eq!(file_name(""), "");
    }
}
