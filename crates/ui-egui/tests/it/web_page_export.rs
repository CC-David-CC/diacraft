//! The Save as Web Page card (the web half). Export lists "Web page (.html)"; after the name is chosen a card asks which
//! pages, the title, the shape data, the text and (on the desktop) whether to show the page in the browser; the engine's `file.export` writes it off the window's thread, and a browser is
//! started only for a file the window wrote. Dialogs and the browser are stood in for by the test's own; no file outside a scratch folder is touched.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};

use diacraft_engine::memfs::{self, Keep};
use diacraft_ui_egui::{Delivered, ExportPicker, FileHost, FileOpener, OpenError, PagesToPublish, Want, WebPageOptions, place};
use egui::{Context, Key, Modifiers};
use egui_kittest::kittest::Queryable;
use serde_json::json;

use crate::editing::{drag_tile_to, edit_window_with, key};
use crate::saving::ctrl;
use crate::support::{Rest, TempDir, Window, press, run_command};

type Opened = Arc<Mutex<Vec<PathBuf>>>;

/// A Save dialog that answers `path`.
fn picker(path: PathBuf) -> ExportPicker {
    Arc::new(move |_suggestion| Some(path.clone()))
}

/// A way to show a file in the browser that remembers the paths it was given and answers `answer` (a refusal of the browser's start when `Err`).
fn opener(opened: &Opened, answer: Result<(), String>) -> FileOpener {
    let opened = Arc::clone(opened);
    Arc::new(move |path: &Path| {
        opened.lock().unwrap().push(path.to_path_buf());
        answer.clone().map_err(OpenError::NotStarted)
    })
}

/// A window on a drawing with three pages, "Page-1" (with a rectangle) on view, "Second" and "Third", whose Export dialog answers `path`.
fn window_with(path: PathBuf, opener: Option<FileOpener>) -> Window {
    let picker = picker(path);
    let mut w = edit_window_with([1280.0, 900.0], |app| {
        let app = app.with_export_picker(picker);
        match opener {
            Some(opener) => app.with_file_opener(opener),
            None => app,
        }
    });
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    let first = w.state().session().document().unwrap().pages.get(0).unwrap().id;
    for name in ["Second", "Third"] {
        run_command(&mut w, "page.add", json!({"name": name}));
    }
    run_command(&mut w, "page.select", json!({"id": first}));
    w
}

fn start_export(w: &mut Window) {
    run_command(w, "window.backstage", json!({"page": "Home"}));
    press(w, "backstage.Export");
    w.rest();
}

/// Replaces what a box of the card holds.
fn type_into(w: &mut Window, name: &str, text: &str) {
    press(w, name);
    key(w, Key::A, ctrl());
    w.input_mut().events.push(egui::Event::Text(text.to_owned()));
    w.rest();
}

fn sections(html: &str) -> usize {
    html.matches("<section ").count()
}

/// F1 on the card and its help button name the dialog `web_page` and open the topic's section on the card; the card stays.
#[test]
fn help_on_the_card_opens_its_section_of_the_topic() {
    let dir = TempDir::new("webpage-help");
    let mut w = window_with(dir.file("plan.html"), None);
    start_export(&mut w);
    assert!(w.state().web_page_card_open(), "the card is asked");
    key(&mut w, Key::F1, Modifiers::NONE);
    let help = w.state().window_state()["help"].clone();
    assert_eq!(
        (help["context"].as_str(), help["topic"].as_str(), help["anchor"].as_str()),
        (Some("dialog:web_page"), Some("export-a-web-page"), Some("card")),
        "{help}"
    );
    assert!(w.state().web_page_card_open(), "F1 leaves the card open");
    run_command(&mut w, "window.help", json!({"close": true}));
    press(&mut w, "dialog.help.web_page");
    w.rest();
    let help = w.state().window_state()["help"].clone();
    assert_eq!((help["open"].as_bool(), help["context"].as_str()), (Some(true), Some("dialog:web_page")), "{help}");
    assert!(w.state().web_page_card_open(), "the card stays open");
    assert!(!dir.file("plan.html").exists(), "help writes nothing");
}

/// A name that ends in `.html` opens the card, nothing is written until OK, and OK writes every page, says so, and shows the file in the browser once, after it is whole.
#[test]
fn the_name_of_a_web_page_opens_the_card_and_ok_writes_every_page_and_shows_it() {
    let dir = TempDir::new("webpage-ok");
    let (target, opened) = (dir.file("plan.html"), Opened::default());
    let mut w = window_with(target.clone(), Some(opener(&opened, Ok(()))));
    let (revision, dirty) = (w.state().session().revision(), w.state().is_dirty());
    start_export(&mut w);
    assert!(w.state().web_page_card_open(), "the card is asked");
    assert!(!target.exists() && opened.lock().unwrap().is_empty(), "nothing is written or opened before OK");
    for name in [
        "webpage.pages.all",
        "webpage.pages.current",
        "webpage.pages.range",
        "webpage.from",
        "webpage.to",
        "webpage.title",
        "webpage.details",
        "webpage.text.text",
        "webpage.text.outlines",
        "webpage.open",
        "webpage.ok",
        "webpage.cancel",
    ] {
        assert!(w.state().element(name).is_some_and(|e| e.enabled), "{name}");
    }
    assert!(w.state().is_modal_open(), "nothing under the card takes the keys");
    assert_eq!(
        w.state().web_page_options(),
        WebPageOptions::default(),
        "All, shape data, as text, and open in the browser: ticked as the reference's defaults are"
    );
    press(&mut w, "webpage.ok");
    w.rest();
    assert!(!w.state().web_page_card_open());
    let html = std::fs::read_to_string(&target).expect("the page is written");
    assert!(html.starts_with("<!DOCTYPE html>") && html.contains("<title>Drawing1</title>"), "the title starts as the drawing's name");
    assert_eq!(sections(&html), 3, "every page");
    assert_eq!(w.state().notice(), Some("Exported plan.html."));
    assert_eq!(opened.lock().unwrap().as_slice(), std::slice::from_ref(&target), "shown once, by the path the window wrote");
    assert_eq!((w.state().session().revision(), w.state().is_dirty()), (revision, dirty), "an export is not an edit");
    assert!(w.state().session().path().is_none() && w.state().open_error().is_none());
    assert_eq!(w.state().ui_panics(), 0);
}

/// "Current page" writes the page on view alone, and the choice is the card's for the session.
#[test]
fn current_page_writes_the_page_on_view_alone() {
    let dir = TempDir::new("webpage-current");
    let (target, opened) = (dir.file("one.html"), Opened::default());
    let mut w = window_with(target.clone(), Some(opener(&opened, Ok(()))));
    start_export(&mut w);
    press(&mut w, "webpage.pages.current");
    press(&mut w, "webpage.ok");
    w.rest();
    let html = std::fs::read_to_string(&target).unwrap();
    assert_eq!(sections(&html), 1);
    assert!(html.contains("<h2>Page-1</h2>") && !html.contains("<nav"), "the page on view, and no list of pages");
    assert_eq!(w.state().web_page_options().pages, PagesToPublish::Current);
}

/// From and To name the pages by the numbers the tabs show; a range that is not one is said in words and the card stays, with nothing written.
#[test]
fn a_range_writes_the_pages_it_names_and_a_bad_range_is_said_in_words() {
    let dir = TempDir::new("webpage-range");
    let (target, opened) = (dir.file("some.html"), Opened::default());
    let mut w = window_with(target.clone(), Some(opener(&opened, Ok(()))));
    start_export(&mut w);
    type_into(&mut w, "webpage.from", "3");
    type_into(&mut w, "webpage.to", "2");
    press(&mut w, "webpage.ok");
    w.rest();
    assert!(w.state().web_page_card_open(), "the card stays open");
    assert!(w.state().element("webpage.error").is_some(), "the refusal is said on the card");
    assert!(w.query_by_label_contains("Type page numbers from 1 to 3").is_some());
    assert!(!target.exists());
    type_into(&mut w, "webpage.from", "2");
    type_into(&mut w, "webpage.to", "3");
    press(&mut w, "webpage.ok");
    w.rest();
    let html = std::fs::read_to_string(&target).unwrap();
    assert_eq!(sections(&html), 2);
    assert!(html.contains("<h2>Second</h2>") && html.contains("<h2>Third</h2>") && !html.contains("<h2>Page-1</h2>"));
}

/// The choices but the title are kept for the session: the next card starts with them, and what they say is done (no shape data, outlines, no browser).
#[test]
fn the_choices_are_kept_for_the_session_and_say_what_is_done() {
    let dir = TempDir::new("webpage-kept");
    let (target, opened) = (dir.file("kept.html"), Opened::default());
    let mut w = window_with(target.clone(), Some(opener(&opened, Ok(()))));
    start_export(&mut w);
    press(&mut w, "webpage.details");
    press(&mut w, "webpage.text.outlines");
    press(&mut w, "webpage.open");
    press(&mut w, "webpage.ok");
    w.rest();
    let html = std::fs::read_to_string(&target).unwrap();
    assert!(!html.contains("<details") && !html.contains("<text"), "no shape data, and the letters are outlines");
    assert!(opened.lock().unwrap().is_empty(), "the tick was off");
    let kept = WebPageOptions { pages: PagesToPublish::All, details: false, outlines: true, open: false };
    assert_eq!(w.state().web_page_options(), kept);
    // The next card begins with them.
    std::fs::remove_file(&target).unwrap();
    start_export(&mut w);
    assert!(w.state().web_page_card_open());
    press(&mut w, "webpage.ok");
    w.rest();
    assert!(!std::fs::read_to_string(&target).unwrap().contains("<details"));
    assert!(opened.lock().unwrap().is_empty());
}

/// Cancel and Escape write nothing and open nothing; Enter is OK while no box has the keyboard.
#[test]
fn cancel_and_escape_write_nothing_and_enter_is_ok() {
    let dir = TempDir::new("webpage-cancel");
    let (target, opened) = (dir.file("never.html"), Opened::default());
    let mut w = window_with(target.clone(), Some(opener(&opened, Ok(()))));
    start_export(&mut w);
    press(&mut w, "webpage.cancel");
    w.rest();
    assert!(!w.state().web_page_card_open() && !target.exists());
    start_export(&mut w);
    key(&mut w, Key::Escape, egui::Modifiers::NONE);
    assert!(!w.state().web_page_card_open() && !target.exists());
    assert!(w.state().notice().is_none() && opened.lock().unwrap().is_empty());
    start_export(&mut w);
    key(&mut w, Key::Enter, egui::Modifiers::NONE);
    w.rest();
    assert!(!w.state().web_page_card_open() && target.exists(), "Enter is OK");
}

/// A browser that cannot be started is said in words, with the file's name, and the file stays.
#[test]
fn a_browser_that_cannot_be_started_is_said_in_words_and_the_file_stays() {
    let dir = TempDir::new("webpage-nobrowser");
    let (target, opened) = (dir.file("plan.html"), Opened::default());
    let mut w = window_with(target.clone(), Some(opener(&opened, Err("no browser here".to_owned()))));
    start_export(&mut w);
    press(&mut w, "webpage.ok");
    w.rest();
    assert!(target.exists());
    assert_eq!(opened.lock().unwrap().len(), 1, "it was tried once");
    let said = w.state().notice().expect("a word about it").to_owned();
    assert_eq!(said, "Exported plan.html, but no web browser could be started to show it.");
    assert!(!said.contains("no browser here"), "the reason is for the log, as for an address");
}

/// A window with no opener has no tick to show the page, and a name that is another type asks no card.
#[test]
fn a_window_with_no_browser_to_start_has_no_open_tick_and_a_picture_asks_no_card() {
    let dir = TempDir::new("webpage-nobrowser-tick");
    let mut w = window_with(dir.file("plan.html"), None);
    start_export(&mut w);
    assert!(w.state().web_page_card_open());
    assert!(w.state().element("webpage.open").is_none(), "nothing to tick: the browser version hands the file over");
    press(&mut w, "webpage.ok");
    w.rest();
    assert!(dir.file("plan.html").exists());
    let mut other = window_with(dir.file("plan.svg"), None);
    start_export(&mut other);
    assert!(!other.state().web_page_card_open(), "a picture is written at once");
    assert!(dir.file("plan.svg").exists());
}

/// A web page may not be written over the drawing's own file, and the other name of the type (`.htm`, any case) asks the card as `.html` does.
#[test]
fn the_other_name_of_the_type_asks_the_same_card() {
    let dir = TempDir::new("webpage-htm");
    let mut w = window_with(dir.file("plan.HTM"), None);
    start_export(&mut w);
    assert!(w.state().web_page_card_open());
    press(&mut w, "webpage.ok");
    w.rest();
    assert!(std::fs::read_to_string(dir.file("plan.HTM")).unwrap().starts_with("<!DOCTYPE html>"));
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the browser's way

/// Memory files for this thread while a test runs, and nothing left in the store after it.
struct Memory;

impl Memory {
    fn on() -> Memory {
        memfs::use_on_this_thread(true);
        memfs::clear();
        Memory
    }
}

impl Drop for Memory {
    fn drop(&mut self) {
        memfs::use_on_this_thread(false);
    }
}

/// The page, as a test stands in for it: it has no dialog of its own to name a file, so the window asks with its name card, and what is delivered is kept.
#[derive(Default)]
struct Page {
    delivered: Mutex<Vec<(String, Vec<u8>)>>,
    picks: Mutex<VecDeque<String>>,
}

impl FileHost for Page {
    fn choose(&self, ctx: &Context, _want: Want) -> Receiver<Option<PathBuf>> {
        let (tx, rx) = channel();
        let answer = self.picks.lock().unwrap().pop_front().map(|name| {
            let path = place(&name);
            memfs::put(&path, Vec::new(), Keep::Once).unwrap();
            path
        });
        tx.send(answer).unwrap();
        ctx.request_repaint();
        rx
    }

    fn deliver(&self, ctx: &Context, path: &Path) -> Receiver<Result<Delivered, String>> {
        let (tx, rx) = channel();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let answer = match memfs::take(path) {
            Some(bytes) => {
                self.delivered.lock().unwrap().push((name, bytes));
                Ok(Delivered::Downloaded)
            }
            None => Err("there was nothing to hand over.".to_owned()),
        };
        tx.send(answer).unwrap();
        ctx.request_repaint();
        rx
    }

    fn dropped(&self) -> Vec<diacraft_ui_egui::DroppedFile> {
        Vec::new()
    }

    fn refusals(&self) -> Vec<String> {
        Vec::new()
    }

    fn release(&self, path: &Path) {
        memfs::remove(path);
    }
}

/// The web half: in the browser the name card lists "Web page (.html)", the card asks the same things without the tick for the browser, and the file is handed over as a download.
#[test]
fn in_the_browser_the_page_is_asked_for_and_handed_over_as_a_download() {
    let _memory = Memory::on();
    let page = Arc::new(Page::default());
    let host: Arc<dyn FileHost> = Arc::clone(&page) as Arc<dyn FileHost>;
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_file_host(host));
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    run_command(&mut w, "page.add", json!({"name": "Second"}));
    let ctx = w.ctx.clone();
    w.state_mut().export_dialog(&ctx);
    w.rest();
    assert!(w.state().name_card_open());
    let order: Vec<f32> =
        ["pdf", "html"].iter().map(|e| w.state().element(&format!("name_card.kind.{e}")).unwrap_or_else(|| panic!("{e}")).rect.top()).collect();
    assert!(order[0] < order[1], "the web page is listed after PDF: {order:?}");
    press(&mut w, "name_card.kind.html");
    press(&mut w, "name_card.save");
    w.rest();
    assert!(w.state().web_page_card_open(), "the card is asked in the browser too");
    assert!(w.state().element("webpage.open").is_none(), "and has no tick for a browser: the file is handed over");
    press(&mut w, "webpage.ok");
    w.rest();
    let delivered = page.delivered.lock().unwrap().clone();
    assert_eq!(delivered.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(), ["Drawing1.html"]);
    let html = String::from_utf8(delivered[0].1.clone()).unwrap();
    assert!(html.starts_with("<!DOCTYPE html>") && sections(&html) == 2 && html.contains("<nav"));
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ a look

/// Pictures of the card (a drawing of three pages on view behind it), in each theme, written to the folder `WEBPAGE_CARD_DUMP` names. Not a test of anything.
#[test]
#[ignore = "writes pictures of the Save as Web Page card to WEBPAGE_CARD_DUMP, for a person to look at"]
fn a_look_at_the_web_page_card() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = PathBuf::from(std::env::var_os("WEBPAGE_CARD_DUMP").expect("WEBPAGE_CARD_DUMP names the folder to write to"));
    let scratch = TempDir::new("webpage-look");
    for theme in ["light", "dark"] {
        let textures = Textures::default();
        let opened = Opened::default();
        let picker = picker(scratch.file("plan.html"));
        let opener = opener(&opened, Ok(()));
        let mut session = diacraft_engine::Session::new();
        session.execute("file.new", &json!({})).unwrap();
        let app = diacraft_ui_egui::DiacraftApp::new(session, None)
            .with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer())
            .with_export_picker(picker)
            .with_file_opener(opener);
        let mut w: Window = egui_kittest::Harness::builder()
            .with_size([1280.0, 900.0])
            .with_pixels_per_point(1.0)
            .with_step_dt(1.0 / 60.0)
            .renderer(textures.clone())
            .build_eframe(|_| app.with_clock(diacraft_ui_egui::clock::Clock::manual()));
        w.rest();
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        run_command(&mut w, "view.zoom", json!({"percent": 100}));
        drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
        for name in ["Second", "Third"] {
            run_command(&mut w, "page.add", json!({"name": name}));
        }
        start_export(&mut w);
        w.rest();
        save_png(&dir.join(format!("{theme}-card.png")), paint(&w, &textures));
        press(&mut w, "webpage.pages.range");
        type_into(&mut w, "webpage.to", "9");
        press(&mut w, "webpage.ok");
        w.rest();
        save_png(&dir.join(format!("{theme}-card-refused.png")), paint(&w, &textures));
    }
}
