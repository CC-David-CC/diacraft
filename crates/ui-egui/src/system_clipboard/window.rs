//! The window's copy and paste through a host's system clipboard (ours).
//!
//! **A copy** puts the shapes, the browser's custom format of them, the copy's pictures (`picture.rs`) and, when the copy is text alone, the labels' text on the
//! system clipboard (`offer.rs`) at the end of the frame that made it. A copy that holds shapes or a picture offers no plain text (the item 6, the owner's
//! ruling of 2026-11-29). A host that cannot answer at once answers later: meanwhile nothing else is claimed, and a paste takes the
//! session's copy, which is the one on its way. Only a definite failure gives the labels' text to egui, and only while no newer copy was made. A copy egui
//! makes from a text field gives up a copy still on its way that has not begun. **A copy of selected label text** is an item of its own (`label_text.rs`): it holds
//! nothing of the session's, so a paste made while it is on its way reads the system clipboard.
//!
//! **A paste** asks the host what the system clipboard holds, which may come back later; presses made meanwhile paste with the same answer. A newer copy or cut,
//! and another drawing, drop the waiting paste. What the session does with the answer is its rule (`Session::receive_clipboard`): DiaCraft's
//! shapes are pasted by `edit.paste`, another program's content by `edit.paste_external`. A drawing among pasted files, with nothing else to
//! paste, is offered in a card and opened only if the person says so, after the question about unsaved changes (`paste_offer.rs`).
//!
//! **A cut** copies first. The shapes leave the page, in one undo step, only once the host says the system clipboard took them in the shapes format, and only
//! if they are still as they were, in the same drawing, with no newer copy, text box or drag. A refusal, a copy that went as text only or cannot leave this
//! program, a newer copy, or no answer within [`SAY_AFTER`] leaves them and the selection, and says so. Nothing is ever undone to put them back.
//!
//! **The control channel** (a request, and input it hands to the window) copies, cuts and pastes the session's copy: it reads nothing of the system clipboard
//! and puts no shapes on it (for programs). Its copies keep putting the labels' text there, as before.
//!
//! **Raw keys** (a desktop whose host says so): the window system's Ctrl+C, X and V arrive as keys, since a clipboard that holds shapes and no text would raise no
//! paste of egui's own. Copy and cut, and every key in a text box, are asked of egui as its own events (so that Wayland's claim is made on that key's input);
//! a paste on the drawing is the window's. A repeat of a held key does nothing.

use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;

use diacraft_clipboard::{ClipboardError, Format, Written};
use diacraft_engine::doc::Shape;
use diacraft_engine::draw::ClipboardPicture;
use diacraft_engine::formatting::TextOffers;
use diacraft_engine::{ClipboardOffer, Received};
use egui::os::OperatingSystem;
use egui::{Event, Key, Modifiers, ViewportCommand};
use serde_json::{Value, json};

use super::label_text::text_item;
use super::offer::{Platform, copy_item, page_picture_item, shapes_format, web_data_format, web_map_format};
use super::paste_offer::Offered;
use super::{PendingOffer, PendingPut, Put, ShapesOffer, Wake};
use crate::app::DiacraftApp;

/// The most pastes asked for while one read waits.
const MAX_ASKS: usize = 8;
/// How long the system clipboard has to answer before the window says it is waiting.
const SAY_AFTER: Duration = Duration::from_secs(3);
/// How often a window with an answer on its way looks for it, beside the wake the host gives.
const LOOK_EVERY: Duration = Duration::from_millis(100);

/// A copy a window is to put on the system clipboard.
pub(crate) struct SystemCopy {
    /// The labels' text, or the characters copied from a label.
    pub labels: String,
    /// The offers of a copy of selected label text, which make the item in place of the labels and the shapes (`label_text.rs`).
    pub label: Option<TextOffers>,
    /// Whether the shapes go too: not for a copy the control channel made.
    pub shapes: bool,
    /// The session's count of copies when it was made.
    pub serial: u64,
    /// The cut that waits for the system clipboard to take it.
    pub cut: Option<Cut>,
    /// The page whose pictures alone this copy puts there (Copy Page as Picture): with it the shapes, the labels and the text are none.
    pub page: Option<PageCopy>,
}

/// The page Copy Page as Picture puts on the system clipboard as pictures alone.
pub(crate) struct PageCopy {
    /// The pictures of the page as it was when the command ran: made when the clipboard asks for them.
    pub picture: ClipboardPicture,
    /// The page's name, as the status bar says it.
    pub name: String,
}

/// A cut waiting for the system clipboard to take its shapes.
pub(crate) struct Cut {
    pub page: u32,
    pub ids: Vec<u32>,
    /// The shapes it takes, as they were when it was asked.
    pub takes: Vec<Arc<Shape>>,
    /// The session's count of drawings when it was asked.
    pub document: u64,
    /// A reading of the window's clock when it was asked: past [`SAY_AFTER`] from it, it takes nothing off.
    pub asked: Duration,
}

/// A copy handed to the host, whose answer is still to come.
struct Putting {
    pending: Box<dyn PendingPut>,
    copy: Sent,
    /// A reading of the window's clock when the copy was handed over.
    since: Duration,
    said: bool,
}

/// What was handed over.
struct Sent {
    labels: String,
    /// Whether it is characters of a label: the session's own copy is not what the system clipboard is given.
    of_label: bool,
    fragment: Option<Vec<u8>>,
    serial: u64,
    cut: Option<Cut>,
    /// The page of a Copy Page as Picture, with what the item's builder left out, in words.
    page: Option<PageSent>,
}

/// What a Copy Page as Picture handed over.
struct PageSent {
    name: String,
    notes: Vec<String>,
}

/// A paste asked for: where it goes.
#[derive(Clone, Copy)]
pub(crate) struct Ask {
    pub page: u32,
    pub at: Option<(f64, f64)>,
}

impl Ask {
    /// The params of a paste command where this asks.
    pub(crate) fn params(self) -> Value {
        let mut params = json!({"page": self.page});
        if let (Some((x, y)), Some(map)) = (self.at, params.as_object_mut()) {
            map.insert("x".to_owned(), json!(x));
            map.insert("y".to_owned(), json!(y));
        }
        params
    }
}

/// The `ids` a paste answered.
fn made(answer: &Value) -> Vec<u32> {
    answer
        .get("ids")
        .and_then(Value::as_array)
        .map(|list| list.iter().filter_map(|v| v.as_u64().and_then(|n| u32::try_from(n).ok())).collect())
        .unwrap_or_default()
}

/// `words` with its first letter a capital, for a notice that is a sentence.
fn capitalised(words: &str) -> String {
    let mut chars = words.chars();
    chars.next().map_or_else(String::new, |first| first.to_uppercase().collect::<String>() + chars.as_str())
}

/// A read of the system clipboard on its way, and the pastes waiting for it.
struct Reading {
    pending: Box<dyn PendingOffer>,
    asks: Vec<Ask>,
    /// The session's counts of copies and drawings when it was asked: a change drops it.
    serials: (u64, u64),
    /// A reading of the window's clock when it was asked.
    since: Duration,
    said: bool,
}

/// What a window holds of its system clipboard.
#[derive(Default)]
pub(crate) struct Board {
    putting: Option<Putting>,
    reading: Option<Reading>,
    /// A drawing among pasted files, offered to be opened (`paste_offer.rs`).
    pub offered: Option<Offered>,
    /// The Paste Special dialog, while it is open (`paste_special.rs`).
    pub special: Option<crate::paste_special::SpecialDialog>,
    /// Paste Special's read of one format, on its way.
    pub one: Option<crate::paste_special::OneReading>,
    /// Paste as Hyperlink's list and read, on their way (`paste_hyperlink.rs`).
    pub link: Option<crate::paste_hyperlink::LinkReading>,
    /// The list of the clipboard's formats the open Paste menu asked for, which says whether Paste as Hyperlink is quiet.
    pub link_probe: Option<crate::paste_hyperlink::LinkProbe>,
    /// Whether the window system's clipboard keys arrive as keys.
    pub raw_keys: bool,
    /// The system whose clipboard formats a copy offers, in its order: this one's unless a test names another (`DiacraftApp::with_copy_platform`).
    pub copy_platform: Option<Platform>,
    /// A paste the page raised this frame (the browser's paste event): taken by the frame's clipboard events, and dropped at its end.
    pub page_paste: bool,
    /// The window's context, as the last frame had it: what a host's wake asks a frame of.
    ctx: Option<egui::Context>,
}

impl Board {
    /// Whether a paste's read of the system clipboard is still waiting for its answer.
    pub(crate) fn waits_for_a_read(&self) -> bool {
        self.reading.is_some() || self.one.is_some()
    }
}

/// What a key asks of the clipboard.
#[derive(Clone, Copy)]
enum Asked {
    Copy,
    Cut,
    Paste,
}

/// What `key` with `modifiers` asks of the clipboard on `os`: the keys egui-winit makes its clipboard events of. On a Mac, Control+Command+C,
/// Control+Command+X and Control+Command+V are the Mac's keys to copy and apply formatting to the selection, so there the command key counts only
/// with Control up.
fn clipboard_key(key: Key, modifiers: Modifiers, os: OperatingSystem) -> Option<Asked> {
    let command = modifiers.command && !modifiers.shift && !modifiers.alt && !(os == OperatingSystem::Mac && modifiers.ctrl);
    let windows = os == OperatingSystem::Windows;
    match key {
        Key::Copy => Some(Asked::Copy),
        Key::Cut => Some(Asked::Cut),
        Key::Paste => Some(Asked::Paste),
        Key::C if command => Some(Asked::Copy),
        Key::X if command => Some(Asked::Cut),
        Key::V if command => Some(Asked::Paste),
        Key::Insert if windows && modifiers.ctrl && !modifiers.alt && !modifiers.shift => Some(Asked::Copy),
        Key::Insert if windows && modifiers.shift && !modifiers.ctrl && !modifiers.alt => Some(Asked::Paste),
        Key::Delete if windows && modifiers.shift && !modifiers.ctrl && !modifiers.alt => Some(Asked::Cut),
        _ => None,
    }
}

/// Whether `format` of a copy's item is one of its pictures: not the shapes' own formats and not the text.
fn picture_format(format: &Format) -> bool {
    *format != Format::Text && [shapes_format(), web_map_format(), web_data_format(0)].iter().all(|own| own.as_ref() != Some(format))
}

/// The compact name a picture format goes by in the status bar; `None` for a format that is not one of a copy's pictures.
fn picture_name(format: &Format) -> Option<String> {
    if !picture_format(format) {
        return None;
    }
    Some(match format {
        Format::Png => "PNG".to_owned(),
        // `Dib` is only read from another program and a copy never offers it; were it named, it is a bitmap like `DibV5`.
        Format::DibV5 | Format::Dib => "bitmap".to_owned(),
        Format::Emf => "EMF".to_owned(),
        Format::Custom(custom) => match custom.mime() {
            "image/svg+xml" => "SVG".to_owned(),
            "application/pdf" => "PDF".to_owned(),
            "image/tiff" => "TIFF".to_owned(),
            "text/html" => "HTML".to_owned(),
            other => other.to_owned(),
        },
        // A list of files is no picture (and, like `Dib`, only ever read from another program).
        Format::Text | Format::FileList => return None,
    })
}

/// What of a copy's pictures the system clipboard left off, in words, when it did: each picture format it did not take, with the reason it was left off.
///
/// An EMF left out has a sentence of its own, first, in the writer's words. Then the names of the others come first, in the order the formats
/// were left off, so that the status bar's bound cuts the reasons and never a name; a later format's reason is still said when it fits.
fn what_was_left_out(written: &Written) -> Option<String> {
    let mut seen = HashSet::new();
    // Each format's name and the reason it was left off, in the order they were left off.
    let mut omitted: Vec<(String, String)> = Vec::new();
    let mut emf: Option<String> = None;
    for (format, why) in &written.left_out {
        // A format it also offered was taken: only what is not there is said to be left off.
        if written.offered.contains(format) || !seen.insert(format.clone()) {
            continue;
        }
        if *format == Format::Emf {
            // The words of the writer's refusal as it gave them, or the clipboard's own.
            emf = Some(match why {
                ClipboardError::Render(words) => words.clone(),
                other => other.to_string(),
            });
            continue;
        }
        let Some(name) = picture_name(format) else { continue };
        omitted.push((name, why.to_string()));
    }
    let emf = emf.map(|why| format!("The EMF picture was left out: {why}"));
    let others = omitted.first().map(|(_, first_why)| {
        let names = omitted.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>().join(", ");
        if omitted.iter().all(|(_, why)| why == first_why) {
            format!("Part of the picture was left off the system clipboard: {names} ({first_why})")
        } else {
            let reasons: Vec<String> = omitted.iter().map(|(name, why)| format!("{name}: {why}")).collect();
            format!("Part of the picture was left off the system clipboard: {names} ({})", reasons.join("; "))
        }
    });
    match (emf, others) {
        (Some(emf), Some(others)) => Some(format!("{emf}. {others}")),
        (Some(text), None) | (None, Some(text)) => Some(text),
        (None, None) => None,
    }
}

fn wake(ctx: &egui::Context) -> Wake {
    let ctx = ctx.clone();
    Box::new(move || ctx.request_repaint())
}

impl DiacraftApp {
    /// Whether the command or the input being handled is a program's (the control channel's) and not the person's.
    pub(crate) fn automated(&self) -> bool {
        self.synthetic_frame || self.in_control_request
    }

    /// Whether a paste asks the system clipboard first: a window with a host, for the person.
    pub(crate) fn pastes_from_the_system(&self) -> bool {
        self.system_clipboard.is_some() && !self.automated()
    }

    /// Notes the copy just made, to be put on the system clipboard at the end of the frame.
    pub(crate) fn queue_system_copy(&mut self, labels: String) {
        let shapes = self.system_clipboard.is_some() && !self.automated();
        if shapes || !labels.is_empty() {
            self.ui.system_copy = Some(SystemCopy { labels, label: None, shapes, serial: self.session.copy_serial(), cut: None, page: None });
        }
    }

    /// Notes the copy a person's cut just made, to be put on the system clipboard at the end of the frame; `cut` waits for it to be taken.
    pub(crate) fn queue_system_cut(&mut self, labels: String, cut: Cut) {
        self.ui.system_copy = Some(SystemCopy { labels, label: None, shapes: true, serial: self.session.copy_serial(), cut: Some(cut), page: None });
    }

    /// Notes a copy of selected label text, whose offers the system clipboard is given at the end of the frame; offers with no text write nothing. What the
    /// session's own copy put there before is no longer what the clipboard holds.
    pub(crate) fn queue_label_copy(&mut self, offers: TextOffers) {
        if offers.text.is_empty() {
            return;
        }
        self.session.clipboard_handed_over();
        let (labels, serial) = (offers.text.clone(), self.session.copy_serial());
        self.ui.system_copy = Some(SystemCopy { labels, label: Some(offers), shapes: false, serial, cut: None, page: None });
    }

    /// Says why a cut, if one waited, takes nothing off the page.
    fn keep_the_shapes(&mut self, cut: Option<Cut>, why: &str) {
        if cut.is_some() {
            self.set_notice(&format!("The shapes were not cut and stay on the page: {why}"));
        }
    }

    /// Takes off the page the shapes of a cut the system clipboard now has, if nothing has overtaken it; whether it did.
    fn cut_what_was_taken(&mut self, ctx: &egui::Context, cut: Cut, serial: u64) -> bool {
        let done = match self.cut_now(&cut, serial) {
            Ok(()) => true,
            Err(why) => {
                self.keep_the_shapes(Some(cut), &why);
                false
            }
        };
        ctx.request_repaint();
        done
    }

    /// Says what of a copy's pictures the system clipboard left off, when it did: each picture format it did not take, with the reason it was left off.
    fn say_what_was_left_out(&mut self, written: &Written) {
        if let Some(text) = what_was_left_out(written) {
            self.set_notice(&text);
        }
    }

    fn cut_now(&mut self, cut: &Cut, serial: u64) -> Result<(), String> {
        if self.clock.now().saturating_sub(cut.asked) >= SAY_AFTER {
            return Err("the system clipboard did not take them in time".to_owned());
        }
        if cut.document != self.session.document_serial() {
            return Err("another drawing is open".to_owned());
        }
        if serial != self.session.copy_serial() {
            return Err("a newer copy took their place".to_owned());
        }
        if self.ui.edit.editing_text() || self.ui.edit.dragging() {
            return Err("the drawing was being edited when the system clipboard took them".to_owned());
        }
        let now = self.session.cut_takes(cut.page, &cut.ids).map_err(|e| e.to_string())?;
        if now != cut.takes {
            return Err("they changed while the system clipboard took them".to_owned());
        }
        let params = json!({"ids": cut.ids, "page": cut.page, "keep_clipboard": true});
        let answer = self.execute("edit.cut", &params).map_err(|e| e.to_string())?;
        // Only what the engine says went leaves the selection: a shape its locks kept stays selected, and the one it says to select after is selected, as on the
        // other routes.
        self.ui.edit.after_removal(cut.page, &answer, &cut.ids);
        Ok(())
    }

    /// The fragment of the session's copy to put on the system clipboard, and why a cut cannot go with it.
    fn fragment_to_put(&mut self, cut: bool) -> (Option<Vec<u8>>, Option<String>) {
        match self.session.clipboard_fragment() {
            Ok(Some(made)) => {
                let stays = made.not_carried.as_ref().map(|why| format!("they cannot leave this DiaCraft: {why}"));
                if let Some(why) = &made.not_carried
                    && !cut
                {
                    self.set_notice(&format!("The shapes stay in this DiaCraft: {why}"));
                }
                (Some(made.fragment), stays)
            }
            Ok(None) => (None, Some("there is nothing to put there".to_owned())),
            Err(why) => {
                if !cut {
                    self.set_notice(&format!("The shapes were not put on the system clipboard: {why}"));
                }
                (None, Some(why.to_string()))
            }
        }
    }

    /// Runs the clipboard keys of a window whose keys arrive raw, before anything else reads them.
    pub(crate) fn run_raw_clipboard_keys(&mut self, ctx: &egui::Context) {
        if !self.board.raw_keys || self.synthetic_frame {
            return;
        }
        let os = ctx.os();
        let mut asked = Vec::new();
        ctx.input_mut(|input| {
            input.events.retain(|event| {
                let Event::Key { key, pressed, repeat, modifiers, .. } = event else { return true };
                let Some(what) = clipboard_key(*key, *modifiers, os) else { return true };
                if *pressed && !*repeat {
                    asked.push(what);
                }
                false
            });
        });
        for what in asked {
            match what {
                Asked::Copy => ctx.send_viewport_cmd(ViewportCommand::RequestCopy),
                Asked::Cut => ctx.send_viewport_cmd(ViewportCommand::RequestCut),
                Asked::Paste if self.drawing_takes_the_clipboard(ctx) => {
                    if self.command_enabled("clipboard.paste").is_ok()
                        && let Err(e) = self.execute("clipboard.paste", &Value::Null)
                    {
                        self.set_notice(&e.to_string());
                    }
                }
                Asked::Paste => ctx.send_viewport_cmd(ViewportCommand::RequestPaste),
            }
            ctx.request_repaint();
        }
    }

    /// Takes a paste the page raised since the last frame, for this frame's clipboard events: a person's paste on the drawing, which the frame
    /// pastes as it pastes egui's own paste event.
    pub(crate) fn take_page_paste(&mut self) {
        let raised = self.system_clipboard.as_mut().is_some_and(|host| host.take_page_paste());
        self.board.page_paste = raised && !self.automated();
    }

    /// Puts a copy on the system clipboard: on the host's, else its text (the labels', or the characters copied from one) through egui. **One of the two, never
    /// both**: egui's text would take the clipboard from the item.
    pub(crate) fn send_system_copy(&mut self, ctx: &egui::Context, copy: SystemCopy) {
        // A newer copy takes the place of one on its way, which is given up if it has not begun.
        if let Some(mut old) = self.board.putting.take() {
            old.pending.cancel();
            self.keep_the_shapes(old.copy.cut, "a newer copy took their place");
        }
        if let Some(page) = copy.page {
            self.send_page_picture(ctx, page, copy.serial);
            return;
        }
        let mut cut = copy.cut;
        if self.system_clipboard.is_none() {
            self.keep_the_shapes(cut, "there is no system clipboard");
            if !copy.labels.is_empty() {
                ctx.copy_text(copy.labels);
            }
            return;
        }
        let (fragment, stays) = if copy.shapes { self.fragment_to_put(cut.is_some()) } else { (None, None) };
        // The pictures are of the copy the fragment is of: made when the clipboard asks for them.
        let picture = if copy.shapes { self.session.clipboard_picture() } else { None };
        if let Some(why) = &stays {
            self.keep_the_shapes(cut.take(), why);
        }
        if let Some(fragment) = &fragment
            && let Err(why) = self.session.clipboard_offered(fragment)
        {
            self.set_notice(&why.to_string());
        }
        let platform = self.board.copy_platform.unwrap_or_else(Platform::current);
        let (item, notes) = match &copy.label {
            Some(offers) => text_item(offers, platform, self.in_browser()),
            None => copy_item(fragment.as_deref(), &copy.labels, picture.as_ref(), platform),
        };
        if !notes.is_empty() {
            self.set_notice(&notes.join("; "));
        }
        if item.is_empty() {
            self.keep_the_shapes(cut, "they could not be put on the system clipboard");
            return;
        }
        let sent = Sent { labels: copy.labels, of_label: copy.label.is_some(), fragment, serial: copy.serial, cut, page: None };
        self.put_on_the_host(ctx, item, sent);
    }

    /// Puts an item on the host's system clipboard: how it began is how it goes on (a put that is still under way is polled by the frame).
    fn put_on_the_host(&mut self, ctx: &egui::Context, item: diacraft_clipboard::Item, sent: Sent) {
        let Some(host) = self.system_clipboard.as_mut() else { return };
        match host.put(item, wake(ctx)) {
            Put::Done(written) => self.put_ended(ctx, sent, Ok(written)),
            Put::Failed(why) => self.put_ended(ctx, sent, Err(why)),
            Put::Running(pending) => self.board.putting = Some(Putting { pending, copy: sent, since: self.clock.now(), said: false }),
        }
    }

    /// Copy Page as Picture: the pictures of the page alone go on the system clipboard, in the item of
    /// [`page_picture_item`], with no shapes, no labels and no text. The shapes of the session's copy are not on the clipboard now: a paste reads what is there.
    fn send_page_picture(&mut self, ctx: &egui::Context, page: PageCopy, serial: u64) {
        if self.system_clipboard.is_none() {
            self.set_notice(&format!("The picture of page {} was not copied: there is no system clipboard", page.name));
            return;
        }
        let platform = self.board.copy_platform.unwrap_or_else(Platform::current);
        let (item, notes) = page_picture_item(&page.picture, platform);
        if item.is_empty() {
            let why = if notes.is_empty() { "nothing of it could be offered".to_owned() } else { notes.join("; ") };
            self.set_notice(&format!("The picture of page {} was not copied: {why}", page.name));
            return;
        }
        let sent =
            Sent { labels: String::new(), of_label: false, fragment: None, serial, cut: None, page: Some(PageSent { name: page.name, notes }) };
        self.put_on_the_host(ctx, item, sent);
    }

    /// What the status bar says once a Copy Page as Picture has gone to the system clipboard: the page, then what of it the item or the clipboard left out.
    fn say_page_picture(&mut self, page: &PageSent, written: &Written) {
        if written.offered.is_empty() {
            let why = what_was_left_out(written).or_else(|| page.notes.first().cloned()).unwrap_or_else(|| "nothing of it was taken".to_owned());
            self.set_notice(&format!("The picture of page {} was not copied: {why}", page.name));
            return;
        }
        let mut said = format!("Copied page {} as a picture", page.name);
        for more in page.notes.iter().cloned().chain(what_was_left_out(written)) {
            said.push_str(". ");
            said.push_str(&capitalised(&more));
        }
        self.set_notice(&said);
    }

    fn put_ended(&mut self, ctx: &egui::Context, sent: Sent, answer: Result<Written, String>) {
        match answer {
            Ok(written) => {
                for (format, why) in &written.left_out {
                    log::warn!("{format:?} was left off the clipboard: {why}");
                }
                if let Some(page) = &sent.page {
                    self.say_page_picture(page, &written);
                    return;
                }
                let Some(fragment) = &sent.fragment else {
                    self.keep_the_shapes(sent.cut, "they are not on the system clipboard");
                    return;
                };
                let shapes: Option<Format> = shapes_format();
                if shapes.is_some_and(|format| written.offered.contains(&format)) {
                    if let Err(why) = self.session.clipboard_published(fragment) {
                        self.set_notice(&why.to_string());
                    }
                    let kept = sent.cut.is_some_and(|cut| !self.cut_what_was_taken(ctx, cut, sent.serial));
                    // A cut that kept its shapes said so; that stands.
                    if !kept {
                        self.say_what_was_left_out(&written);
                    }
                } else {
                    let why = written.left_out.first().map_or_else(|| "it was not offered".to_owned(), |(_, why)| why.to_string());
                    if sent.cut.is_some() {
                        self.keep_the_shapes(sent.cut, &why);
                    } else {
                        self.set_notice(&format!("The shapes were not put on the system clipboard: {why}"));
                    }
                }
            }
            Err(why) => {
                // A newer copy was made meanwhile: nothing of this one is wanted.
                if sent.serial != self.session.copy_serial() {
                    log::debug!("an older copy did not reach the system clipboard: {why}");
                    self.keep_the_shapes(sent.cut, "a newer copy took their place");
                    return;
                }
                if let Some(page) = &sent.page {
                    self.set_notice(&format!("The picture of page {} was not copied: the system clipboard did not take it: {why}", page.name));
                    return;
                }
                if sent.cut.is_some() {
                    self.keep_the_shapes(sent.cut, &format!("the system clipboard did not take them: {why}"));
                } else if sent.fragment.is_some() {
                    self.set_notice(&format!("The shapes could not be put on the system clipboard: {why}"));
                } else {
                    log::debug!("the labels go through egui's clipboard: {why}");
                }
                if !sent.labels.is_empty() {
                    ctx.copy_text(sent.labels);
                }
            }
        }
    }

    /// The frame's look at the system clipboard: the answers that have come, and a copy a text field made, which a copy still on its way must not cover.
    pub(crate) fn advance_system_clipboard(&mut self, ctx: &egui::Context) {
        if self.board.ctx.is_none() {
            self.board.ctx = Some(ctx.clone());
        }
        let text_copied =
            ctx.output(|o| o.commands.iter().any(|c| matches!(c, egui::OutputCommand::CopyText(_) | egui::OutputCommand::CopyImage(_))));
        if text_copied && let Some(mut old) = self.board.putting.take() {
            old.pending.cancel();
            self.keep_the_shapes(old.copy.cut, "a newer copy took their place");
        }
        if let Some(mut putting) = self.board.putting.take() {
            match putting.pending.poll() {
                Some(answer) => self.put_ended(ctx, putting.copy, answer),
                None => {
                    if !putting.said && self.clock.now().saturating_sub(putting.since) >= SAY_AFTER {
                        putting.said = true;
                        match putting.copy.cut.take() {
                            // The copy goes on; the cut does not wait for it any longer.
                            Some(cut) => self.keep_the_shapes(Some(cut), "the system clipboard has not taken them yet"),
                            None => self.set_notice("The system clipboard has not taken the copy yet"),
                        }
                    }
                    self.board.putting = Some(putting);
                }
            }
        }
        if let Some(mut reading) = self.board.reading.take() {
            if reading.serials != (self.session.copy_serial(), self.session.document_serial()) {
                log::debug!("a paste waiting for the system clipboard was dropped: a newer copy or another drawing");
            } else if let Some(offer) = reading.pending.poll() {
                self.read_ended(offer, reading.asks);
            } else {
                if !reading.said && self.clock.now().saturating_sub(reading.since) >= SAY_AFTER {
                    reading.said = true;
                    self.set_notice("Waiting for the system clipboard");
                }
                self.board.reading = Some(reading);
            }
        }
        self.advance_paste_special();
        self.advance_paste_hyperlink(ctx);
        if self.board.putting.is_some() || self.board.reading.is_some() || self.paste_special_waiting() || self.paste_hyperlink_waiting() {
            ctx.request_repaint_after(LOOK_EVERY);
        }
        // A page's paste the frame did not take (a question, a text box or the File view had the keys) is gone with it: it never pastes in a later frame.
        self.board.page_paste = false;
        let takes = self.drawing_takes_the_clipboard(ctx) && !self.automated();
        if let Some(host) = self.system_clipboard.as_mut() {
            host.drawing_takes_clipboard(takes);
        }
    }

    /// What a host's answer wakes: a frame of the window, once it has drawn one.
    pub(crate) fn clipboard_wake(&self) -> Wake {
        match &self.board.ctx {
            Some(ctx) => wake(ctx),
            None => Box::new(|| {}),
        }
    }

    /// A paste of the person's, through the system clipboard: whether it waits for the clipboard's answer, or the session's copy is to be pasted now.
    pub(crate) fn paste_through_the_system(&mut self, ask: Ask) -> bool {
        // The copy on its way is the newest there is: it is what a paste gives. Characters of a label on their way are not in the session, and are read from
        // the system clipboard, after them.
        if self.board.putting.as_ref().is_some_and(|putting| !putting.copy.of_label) {
            return false;
        }
        if let Some(reading) = &mut self.board.reading {
            if reading.asks.len() < MAX_ASKS {
                reading.asks.push(ask);
            }
            return true;
        }
        let trust = self.session.holds_published_copy();
        let serials = (self.session.copy_serial(), self.session.document_serial());
        let wake = self.clipboard_wake();
        let Some(host) = self.system_clipboard.as_mut() else { return false };
        let Some(pending) = host.read_shapes(trust, wake) else { return false };
        self.board.reading = Some(Reading { pending, asks: vec![ask], serials, since: self.clock.now(), said: false });
        true
    }

    /// What the session makes of what the system clipboard held (`Session::receive_clipboard`).
    fn received(&mut self, offer: &ShapesOffer) -> diacraft_engine::Result<Received> {
        let offer = match offer {
            ShapesOffer::Own => ClipboardOffer::Own,
            ShapesOffer::Shapes(bytes) => ClipboardOffer::Shapes(bytes),
            ShapesOffer::Other => ClipboardOffer::Other,
            ShapesOffer::Empty => ClipboardOffer::Empty,
            ShapesOffer::Unreadable(why) => ClipboardOffer::Unreadable(why),
            ShapesOffer::Unavailable => ClipboardOffer::Unavailable,
            ShapesOffer::External(content) => ClipboardOffer::External(content),
            ShapesOffer::Refused(why) => ClipboardOffer::Refused(why),
        };
        self.session.receive_clipboard(offer)
    }

    /// Pastes `offer`, what one read of the system clipboard found, where `ask` says (Paste Special): the shapes by `edit.paste`, another program's content by
    /// `edit.paste_external`, each one undo step with what it made selected. An error says why nothing was pasted.
    pub(crate) fn paste_offer_at(&mut self, offer: &ShapesOffer, ask: Ask) -> diacraft_engine::Result<()> {
        match self.received(offer)? {
            Received::Local | Received::Replaced => self.paste_the_sessions_copy(ask),
            Received::External => {
                self.paste_the_external_content(ask)?;
                if let ShapesOffer::External(content) = offer {
                    self.offer_the_drawing(content);
                }
                Ok(())
            }
            Received::Stale => Err(diacraft_engine::EngineError::Failed {
                cmd: "edit.paste".to_owned(),
                msg: "the system clipboard holds nothing DiaCraft can paste".to_owned(),
            }),
        }
    }

    fn read_ended(&mut self, offer: ShapesOffer, asks: Vec<Ask>) {
        let received = self.received(&offer);
        match received {
            Ok(Received::Local | Received::Replaced) => {
                for ask in asks {
                    if let Err(e) = self.paste_the_sessions_copy(ask) {
                        self.set_notice(&e.to_string());
                        break;
                    }
                }
            }
            Ok(Received::External) => {
                for ask in asks {
                    if let Err(e) = self.paste_the_external_content(ask) {
                        self.set_notice(&e.to_string());
                        break;
                    }
                }
                if let ShapesOffer::External(content) = &offer {
                    self.offer_the_drawing(content);
                }
            }
            Ok(Received::Stale) => self.set_notice("The system clipboard holds nothing DiaCraft can paste"),
            Err(e) => self.set_notice(&e.to_string()),
        }
    }

    /// `edit.paste_external` of what the session received where `ask` says; the shapes made are selected and what was left out is said.
    fn paste_the_external_content(&mut self, ask: Ask) -> diacraft_engine::Result<()> {
        let answer = self.execute("edit.paste_external", &ask.params())?;
        let shapes = made(&answer);
        self.use_up_click(&shapes);
        self.select(&shapes);
        let notes: Vec<&str> = answer.get("notes").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).collect();
        if !notes.is_empty() {
            self.set_notice(&capitalised(&notes.join("; ")));
        }
        Ok(())
    }

    /// `edit.paste` of the session's copy where `ask` says, with the shapes selected on that page, for a paste with no place (a paste with the originals selected steps from them, R23,
    /// census answer); the shapes pasted are selected.
    pub(crate) fn paste_the_sessions_copy(&mut self, ask: Ask) -> diacraft_engine::Result<()> {
        let mut params = ask.params();
        let selection = self.ui.edit.selection();
        if self.ui.edit.selection_page() == Some(ask.page)
            && !selection.is_empty()
            && let Some(map) = params.as_object_mut()
        {
            map.insert("selected".to_owned(), json!(selection));
        }
        let answer = self.execute("edit.paste", &params)?;
        let shapes = made(&answer);
        self.use_up_click(&shapes);
        self.select(&shapes);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The clipboard's keys as the window system gives them: Ctrl+V, or Command+V on a Mac, is a paste; with Alt (Paste Special off a Mac) or Shift (Paste
    /// Special on a Mac, `shortcuts.rs`) it is not.
    #[test]
    fn a_paste_key_is_the_command_key_and_v_alone() {
        let none = Modifiers::NONE;
        let ctrl = Modifiers { ctrl: true, command: true, ..none };
        let cmd = Modifiers { mac_cmd: true, command: true, ..none };
        for os in [OperatingSystem::Windows, OperatingSystem::Nix] {
            assert!(matches!(clipboard_key(Key::V, ctrl, os), Some(Asked::Paste)), "{os:?}");
            assert!(clipboard_key(Key::V, Modifiers { alt: true, ..ctrl }, os).is_none(), "{os:?}: Ctrl+Alt+V is Paste Special");
            assert!(clipboard_key(Key::V, Modifiers { shift: true, ..ctrl }, os).is_none(), "{os:?}");
        }
        let mac = OperatingSystem::Mac;
        assert!(matches!(clipboard_key(Key::V, cmd, mac), Some(Asked::Paste)));
        assert!(clipboard_key(Key::V, Modifiers { shift: true, ..cmd }, mac).is_none(), "Shift+Command+V is Paste Special");
        assert!(clipboard_key(Key::V, Modifiers { alt: true, ..cmd }, mac).is_none());
        assert!(matches!(clipboard_key(Key::C, cmd, mac), Some(Asked::Copy)));
    }

    /// On a Mac, Control+Command+V is the Mac's key to apply formatting to the selection: the raw path
    /// must not paste on it, nor copy or cut on Control+Command+C and Control+Command+X. Command+V still pastes, Shift+Command+V
    /// is Paste Special's, and off a Mac Control is the command key itself, so Ctrl+V and Ctrl+Alt+V keep their meaning.
    #[test]
    fn control_command_is_not_a_clipboard_key_on_a_mac() {
        let none = Modifiers::NONE;
        let mac = OperatingSystem::Mac;
        let ctrl_cmd = Modifiers { ctrl: true, mac_cmd: true, command: true, ..none };
        assert!(clipboard_key(Key::V, ctrl_cmd, mac).is_none(), "Control+Command+V applies formatting on a Mac");
        assert!(clipboard_key(Key::C, ctrl_cmd, mac).is_none(), "Control+Command+C copies the formatting on a Mac");
        assert!(clipboard_key(Key::X, ctrl_cmd, mac).is_none());
        let cmd = Modifiers { mac_cmd: true, command: true, ..none };
        assert!(matches!(clipboard_key(Key::V, cmd, mac), Some(Asked::Paste)));
        assert!(clipboard_key(Key::V, Modifiers { shift: true, ..cmd }, mac).is_none(), "Shift+Command+V is Paste Special");
        assert!(clipboard_key(Key::V, Modifiers { alt: true, ..cmd }, mac).is_none());
        for os in [OperatingSystem::Windows, OperatingSystem::Nix] {
            let ctrl = Modifiers { ctrl: true, command: true, ..none };
            assert!(matches!(clipboard_key(Key::V, ctrl, os), Some(Asked::Paste)), "{os:?}");
            assert!(clipboard_key(Key::V, Modifiers { alt: true, ..ctrl }, os).is_none(), "{os:?}: Ctrl+Alt+V is Paste Special");
        }
    }
}
