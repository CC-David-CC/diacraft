//! The Save as Web Page card: what Export asks, after the name of a `.html` file is chosen, before the engine's `file.export`
//! writes the drawing as one web page.
//!
//! **The card** is a modal over the window, as the Zoom dialog is. It offers **Pages to publish** (All, the default; Current page; From and To, the numbers the page tabs show), **Page
//! title** (the drawing's name without its type), **Include shape data** (ticked), **Text** (As text, the default; As outlines) and, on the desktop, **Open in browser after saving**
//! (ticked, as the reference's Automatically open Web page in browser), then OK and Cancel. Escape is Cancel and Enter is OK while no box has the keyboard. The choices but the title
//! are kept for the session ([`WebPageOptions`]).
//!
//! **The window only asks.** OK sends `file.export` the parameters the card made ([`params_for`]): `pages` as `all` or a list of ids, `page` for the one on view, `title`, `details`
//! and `text`. The export runs off the window's thread with the work notice and says "Exported <file name>." as every export does (`export.rs`); the drawing is never changed.
//!
//! **Open in browser** is the desktop's: after a good write the window hands the file it wrote to the opener the app gave it ([`FileOpener`], `with_file_opener`), on a thread of its own.
//! The opener is given a path DiaCraft made and wrote, **never an address from the drawing** (`link_open.rs`'s opener is for the addresses a drawing holds and follows only the schemes a
//! click follows). A browser that could not be started is said in words, and the file stays. The browser version has no opener, so the card has no such tick and the file is handed over
//! as every export is.

use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use diacraft_engine::{guard, shown};
use egui::{Context, Id, Key, Modifiers, RichText, vec2};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::link_open::OpenError;
use crate::save_kinds::stem_of;
use crate::theme::{self, Tokens, size};

/// What shows a file the window wrote in the browser (the desktop app's is `webbrowser`, with a `file:` address made from the path): it is given the path DiaCraft wrote, may block, and
/// is called on a thread of its own.
pub type FileOpener = Arc<dyn Fn(&Path) -> Result<(), OpenError> + Send + Sync>;

/// The most characters the Page title box takes.
const TITLE_CHARS: usize = 200;

/// The most characters a page number box takes: a drawing has far fewer pages than a million.
const NUMBER_CHARS: usize = 6;

/// Which pages the web page holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PagesToPublish {
    /// Every page that is not a background.
    All,
    /// The page on view.
    Current,
    /// The pages From and To name, by the numbers the tabs show.
    Range,
}

/// What the card keeps for the session, but the title (which starts as the drawing's name each time).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WebPageOptions {
    pub pages: PagesToPublish,
    /// Include shape data.
    pub details: bool,
    /// Text: As outlines (else As text).
    pub outlines: bool,
    /// Open in browser after saving.
    pub open: bool,
}

impl Default for WebPageOptions {
    fn default() -> WebPageOptions {
        WebPageOptions { pages: PagesToPublish::All, details: true, outlines: false, open: true }
    }
}

/// The card while it is open.
pub(crate) struct WebPageCard {
    /// The file the web page is written to.
    path: PathBuf,
    options: WebPageOptions,
    from: String,
    to: String,
    title: String,
    error: Option<String>,
}

/// A browser being started for the file just written: the name, for the words, and the opener's answer to come.
struct Opening {
    name: String,
    answer: Receiver<Result<(), OpenError>>,
}

/// What the window keeps of exporting a web page.
#[derive(Default)]
pub(crate) struct WebExport {
    card: Option<WebPageCard>,
    kept: WebPageOptions,
    opener: Option<FileOpener>,
    opening: Option<Opening>,
}

/// Which pages the engine is asked for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Which {
    All,
    One(u32),
    Ids(Vec<u32>),
}

/// Whether `path` names a web page: it ends in `.html` or `.htm`, in any case.
pub(crate) fn is_web_page(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("html") || e.eq_ignore_ascii_case("htm"))
}

/// The pages From and To name, as a range of numbers from 1 to `count` (the pages the tabs number, backgrounds apart): whole numbers, From not after To. The refusal is the words the card says.
pub(crate) fn range_of(from: &str, to: &str, count: usize) -> Result<RangeInclusive<usize>, String> {
    let refuse = || format!("Type page numbers from 1 to {count}, with From not after To.");
    let number = |text: &str| {
        let text = text.trim();
        (!text.is_empty() && text.bytes().all(|b| b.is_ascii_digit())).then(|| text.parse::<usize>().ok()).flatten()
    };
    match (number(from), number(to)) {
        (Some(from), Some(to)) if (1..=to).contains(&from) && to <= count => Ok(from..=to),
        _ => Err(refuse()),
    }
}

/// The parameters of `file.export` for the web page at `path`: the pages, the title when there is one, the shape data and the text.
pub(crate) fn params_for(path: &str, options: &WebPageOptions, title: &str, which: &Which) -> Value {
    let mut params = json!({ "path": path, "details": options.details, "text": if options.outlines { "outlines" } else { "text" } });
    match which {
        Which::All => params["pages"] = json!("all"),
        Which::One(id) => params["page"] = json!(id),
        Which::Ids(ids) => params["pages"] = json!(ids),
    }
    if !title.trim().is_empty() {
        params["title"] = json!(title.trim());
    }
    params
}

impl DiacraftApp {
    /// Gives the window the way to show a file it wrote in the browser. Without one (the browser version) the card has no Open in browser tick.
    #[must_use]
    pub fn with_file_opener(mut self, opener: FileOpener) -> DiacraftApp {
        self.exporting.web.opener = Some(opener);
        self
    }

    /// Whether the Save as Web Page card is on the screen.
    pub fn web_page_card_open(&self) -> bool {
        self.exporting.web.card.is_some()
    }

    /// What the card keeps for the session: the choices the next card starts with.
    pub fn web_page_options(&self) -> WebPageOptions {
        self.exporting.web.kept.clone()
    }

    /// Whether a browser is being started for a file just written.
    pub fn opening_web_page(&self) -> bool {
        self.exporting.web.opening.is_some()
    }

    /// Opens the card for the web page to be written at `path`: the choices of the last card, the drawing's name as the title, and every page from 1 to the last.
    pub(crate) fn open_web_page_card(&mut self, ctx: &Context, path: PathBuf) {
        let count = self.numbered_foreground_ids().len();
        let title = stem_of(&self.display_name()).to_owned();
        let mut options = self.exporting.web.kept.clone();
        // A drawing of backgrounds alone has no range to name.
        if count == 0 && options.pages == PagesToPublish::Range {
            options.pages = PagesToPublish::All;
        }
        self.exporting.web.card = Some(WebPageCard { path, options, from: "1".to_owned(), to: count.max(1).to_string(), title, error: None });
        ctx.request_repaint();
    }

    /// The `ID`s of the pages that are not backgrounds, in the order the tabs number them.
    fn numbered_foreground_ids(&self) -> Vec<u32> {
        self.session().document().map(|doc| doc.numbered_pages().filter(|p| !p.background).map(|p| p.id).collect()).unwrap_or_default()
    }

    pub(crate) fn close_web_page_card(&mut self) {
        self.exporting.web.card = None;
    }

    /// OK: checks the range, keeps the choices for the session and runs the export. A range that is not one is said in words and the card stays.
    fn apply_web_page_card(&mut self, ctx: &Context) {
        let Some(card) = self.exporting.web.card.as_ref() else { return };
        let (options, title, from, to, path) = (card.options.clone(), card.title.clone(), card.from.clone(), card.to.clone(), card.path.clone());
        // A title the person cleared is the drawing's name again.
        let title = if title.trim().is_empty() { stem_of(&self.display_name()).to_owned() } else { title };
        let fail = |app: &mut DiacraftApp, words: String| {
            if let Some(card) = app.exporting.web.card.as_mut() {
                card.error = Some(words);
            }
        };
        let which = match options.pages {
            PagesToPublish::All => Which::All,
            PagesToPublish::Current => match self.current_page() {
                Some(id) => Which::One(id),
                None => return fail(self, "There is no page on view.".to_owned()),
            },
            PagesToPublish::Range => {
                let ids = self.numbered_foreground_ids();
                match range_of(&from, &to, ids.len()) {
                    Ok(range) => Which::Ids(ids.get(range.start().saturating_sub(1)..*range.end()).map(<[u32]>::to_vec).unwrap_or_default()),
                    Err(words) => return fail(self, words),
                }
            }
        };
        let Some(text) = path.to_str().map(str::to_owned) else {
            return fail(self, "That file name is not text DiaCraft can use.".to_owned());
        };
        let params = params_for(&text, &options, &title, &which);
        // The tick is the desktop's: with no opener the choice is kept and nothing opens.
        let open = options.open && self.exporting.web.opener.is_some();
        self.exporting.web.kept = options;
        self.close_web_page_card();
        self.export_run(ctx, &text, params, open);
    }

    /// Shows the file just written in the browser, on a thread of its own: the opener's answer is taken by [`DiacraftApp::advance_web_page_opening`].
    pub(crate) fn open_written_page(&mut self, ctx: &Context, path: &Path) {
        let Some(opener) = self.exporting.web.opener.clone() else { return };
        let name = path.file_name().map_or_else(|| "the web page".to_owned(), |n| shown(&n.to_string_lossy(), 64));
        let (tx, rx) = channel();
        let wake = ctx.clone();
        let written = path.to_path_buf();
        let spawned = std::thread::Builder::new().name("diacraft-open-page".into()).spawn(move || {
            // An opener that panics could not open it.
            let result = guard::catch_panic(|| opener(&written)).unwrap_or_else(|why| Err(OpenError::NotStarted(why)));
            // A window that was closed meanwhile has nobody to tell.
            let _ = tx.send(result);
            wake.request_repaint();
        });
        match spawned {
            Ok(_) => self.exporting.web.opening = Some(Opening { name, answer: rx }),
            Err(e) => self.say_page_not_shown(&name, &e.to_string()),
        }
    }

    /// Takes the answer of the thread that started the browser, when it has come. Runs before every frame.
    pub(crate) fn advance_web_page_opening(&mut self, ctx: &Context) {
        let Some(opening) = &self.exporting.web.opening else { return };
        let result = match opening.answer.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => {
                ctx.request_repaint_after(std::time::Duration::from_millis(250));
                return;
            }
            Err(TryRecvError::Disconnected) => Err(OpenError::NotStarted("the opener stopped".to_owned())),
        };
        let Some(Opening { name, .. }) = self.exporting.web.opening.take() else { return };
        match result {
            Ok(()) => {}
            Err(OpenError::Refused(why) | OpenError::NotStarted(why)) => self.say_page_not_shown(&name, &why),
        }
        ctx.request_repaint();
    }

    /// The file is written and stays; the browser could not show it. The reason goes to the log, as for an address.
    fn say_page_not_shown(&mut self, name: &str, why: &str) {
        log::warn!("the web page could not be shown in a browser: {why}");
        self.set_notice(&format!("Exported {name}, but no web browser could be started to show it."));
    }

    /// The Save as Web Page card over the window.
    pub(crate) fn web_page_card(&mut self, ctx: &Context, t: Tokens) {
        let screen = ctx.content_rect();
        let width = (screen.width() - 60.0).clamp(260.0, 400.0);
        let typing = ctx.text_edit_focused();
        let can_open = self.exporting.web.opener.is_some();
        let count = self.numbered_foreground_ids().len();
        let Some(mut card) = self.exporting.web.card.take() else { return };
        let (mut ok, mut cancel) = (false, false);
        let mut seen: Seen = Vec::new();
        let modal = egui::Modal::new(Id::unique("web_page")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            ui.label(RichText::new("Save as Web Page").font(theme::font(size::TAB + 1.0)).color(t.text));
            ui.add_space(6.0);
            pages_group(ui, &mut card, count, &t, &mut seen);
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(words(&t, "Page title:"));
                let edit = ui.add(
                    egui::TextEdit::singleline(&mut card.title).desired_width(width - 90.0).char_limit(TITLE_CHARS).font(theme::font(size::LABEL)),
                );
                edit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, "webpage.title"));
                seen.push(("webpage.title".to_owned(), edit.rect, true));
            });
            ui.add_space(4.0);
            options_group(ui, &mut card, can_open, &t, &mut seen);
            ui.add_space(8.0);
            if let Some(error) = &card.error {
                let said = ui.add(egui::Label::new(RichText::new(error).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
                seen.push(("webpage.error".to_owned(), said.rect, true));
                ui.add_space(4.0);
            }
            (ok, cancel) = buttons(ui, &mut seen);
        });
        crate::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        if !egui::Popup::is_any_open(ctx) {
            cancel |= ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
            ok |= !typing && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
        }
        self.exporting.web.card = Some(card);
        if cancel {
            self.close_web_page_card();
        } else if ok {
            self.apply_web_page_card(ctx);
        }
    }
}

/// What the card names for the tests and the help: each control's name, where it is and whether it can be used.
type Seen = Vec<(String, egui::Rect, bool)>;

/// A word of the card, in the card's text colour.
fn words(t: &Tokens, text: &str) -> RichText {
    RichText::new(text.to_owned()).font(theme::font(size::LABEL)).color(t.text)
}

/// Pages to publish: All, Current page, and From and To with the numbers of the pages, which choose their radio button as they are typed in.
fn pages_group(ui: &mut egui::Ui, card: &mut WebPageCard, count: usize, t: &Tokens, seen: &mut Seen) {
    ui.label(RichText::new("Pages to publish").font(theme::font(size::LABEL)).color(t.text_dim));
    ui.add_space(2.0);
    ui.spacing_mut().item_spacing.y = 3.0;
    for (choice, key, caption) in
        [(PagesToPublish::All, "webpage.pages.all", "All"), (PagesToPublish::Current, "webpage.pages.current", "Current page")]
    {
        let radio = ui.radio(card.options.pages == choice, words(t, caption));
        seen.push((key.to_owned(), radio.rect, true));
        if radio.clicked() {
            card.options.pages = choice;
            card.error = None;
        }
    }
    ui.horizontal(|ui| {
        let on = count > 0;
        let range = ui.add_enabled(on, egui::RadioButton::new(card.options.pages == PagesToPublish::Range, words(t, "From")));
        seen.push(("webpage.pages.range".to_owned(), range.rect, on));
        if range.clicked() {
            card.options.pages = PagesToPublish::Range;
            card.error = None;
        }
        for (text, key, caption) in [(&mut card.from, "webpage.from", None), (&mut card.to, "webpage.to", Some("To"))] {
            if let Some(caption) = caption {
                ui.label(words(t, caption));
            }
            // Typing in a page box, or the keyboard coming to it, chooses the range.
            if number_box(ui, text, key, on, seen) {
                card.options.pages = PagesToPublish::Range;
                card.error = None;
            }
        }
    });
}

/// A box for a page number. `true` when the person typed in it or the keyboard came to it, which chooses the range.
fn number_box(ui: &mut egui::Ui, text: &mut String, key: &str, enabled: bool, seen: &mut Seen) -> bool {
    let edit = ui.add_enabled(enabled, egui::TextEdit::singleline(text).desired_width(44.0).char_limit(NUMBER_CHARS).font(theme::font(size::LABEL)));
    edit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, key));
    seen.push((key.to_owned(), edit.rect, enabled));
    edit.changed() || edit.gained_focus()
}

/// Include shape data, Text, and (where the app can start a browser) Open in browser after saving.
fn options_group(ui: &mut egui::Ui, card: &mut WebPageCard, can_open: bool, t: &Tokens, seen: &mut Seen) {
    let details = ui.checkbox(&mut card.options.details, words(t, "Include shape data"));
    seen.push(("webpage.details".to_owned(), details.rect, true));
    ui.add_space(2.0);
    ui.horizontal(|ui| {
        ui.label(words(t, "Text:"));
        for (outlines, key, caption) in [(false, "webpage.text.text", "As text"), (true, "webpage.text.outlines", "As outlines")] {
            let radio = ui.radio(card.options.outlines == outlines, words(t, caption));
            seen.push((key.to_owned(), radio.rect, true));
            if radio.clicked() {
                card.options.outlines = outlines;
            }
        }
    });
    if can_open {
        ui.add_space(2.0);
        let open = ui.checkbox(&mut card.options.open, words(t, "Open in browser after saving"));
        seen.push(("webpage.open".to_owned(), open.rect, true));
    }
}

/// Help, OK and Cancel: whether OK or Cancel was pressed.
fn buttons(ui: &mut egui::Ui, seen: &mut Seen) -> (bool, bool) {
    let (mut ok, mut cancel) = (false, false);
    ui.horizontal(|ui| {
        // The card's help button and F1 open the topic's section on the card (`help/context.rs`).
        crate::widgets::dialog_help(ui, "web_page", None);
        for (caption, key) in [("OK", "webpage.ok"), ("Cancel", "webpage.cancel")] {
            let button = ui.add(egui::Button::new(RichText::new(caption).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
            seen.push((key.to_owned(), button.rect, true));
            if button.clicked() {
                if key == "webpage.ok" { ok = true } else { cancel = true }
            }
        }
    });
    (ok, cancel)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_web_page_is_a_name_that_ends_in_html_or_htm_in_any_case() {
        for yes in ["a.html", "a.HTML", "x/y.Htm", "a.b.htm"] {
            assert!(is_web_page(Path::new(yes)), "{yes}");
        }
        for no in ["a.png", "a.html.png", "html", "a.", "a.xhtml", ""] {
            assert!(!is_web_page(Path::new(no)), "{no}");
        }
    }

    #[test]
    fn a_range_is_two_whole_numbers_from_1_to_the_last_page_and_from_is_not_after_to() {
        assert_eq!(range_of("1", "3", 3), Ok(1..=3));
        assert_eq!(range_of(" 2 ", "2", 5), Ok(2..=2));
        let words = "Type page numbers from 1 to 3, with From not after To.".to_owned();
        for (from, to) in [
            ("0", "2"),
            ("1", "4"),
            ("3", "2"),
            ("", "2"),
            ("1", ""),
            ("a", "2"),
            ("1.5", "2"),
            ("-1", "2"),
            ("+1", "2"),
            ("1", "99999999999999999999999"),
        ] {
            assert_eq!(range_of(from, to, 3), Err(words.clone()), "{from:?} {to:?}");
        }
        assert!(range_of("1", "1", 0).is_err(), "no page to name");
    }

    #[test]
    fn the_parameters_name_the_pages_the_title_the_data_and_the_text() {
        let options = WebPageOptions::default();
        assert_eq!(
            params_for("a.html", &options, "Plan", &Which::All),
            json!({"path": "a.html", "pages": "all", "title": "Plan", "details": true, "text": "text"})
        );
        let outlines = WebPageOptions { details: false, outlines: true, ..WebPageOptions::default() };
        assert_eq!(
            params_for("a.html", &outlines, "  ", &Which::One(4)),
            json!({"path": "a.html", "page": 4, "details": false, "text": "outlines"}),
            "a blank title is left out"
        );
        assert_eq!(params_for("a.html", &options, "t", &Which::Ids(vec![2, 5]))["pages"], json!([2, 5]));
    }

    #[test]
    fn the_card_starts_as_the_reference_defaults_say() {
        let options = WebPageOptions::default();
        assert_eq!((options.pages, options.details, options.outlines, options.open), (PagesToPublish::All, true, false, true));
    }
}
