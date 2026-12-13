//! The window with a host for files (the browser's way: no dialog of the desktop's, no thread, files held in the engine's memory), driven as a person drives it, with a host of the test's own that
//! stands in for the page. What these tests hold is the window's part: a file chosen is opened, what is saved, exported or printed is handed over, a drop opens, a refusal is told in words and the drawing that
//! was open stays, and no file touches the disk. The page's own code (a file input, a download, the File System Access API) is run in a browser (`apps/diacraft-web`).

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use diacraft_engine::memfs::{self, Keep};
use diacraft_ui_egui::{Delivered, DroppedFile, FileHost, SaveRequest, Want, place};
use egui::{Context, Event, Key, Modifiers, ViewportId};
use egui_kittest::kittest::Queryable;
use serde_json::json;

use crate::editing::{drag_tile_to, edit_window_with, key, key_without_waiting};
use crate::fixture;
use crate::saving::{ctrl, ctrl_shift};
use crate::support::{Rest, Window, click, press, run_command};

#[cfg(not(target_arch = "wasm32"))]
mod pending_open;

/// Memory files for this thread while a test runs, and nothing left in the store after it.
pub(crate) struct Memory;

impl Memory {
    pub(crate) fn on() -> Memory {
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

/// A file the person picks: its name and its bytes.
type Picked = (String, Vec<u8>);

/// The page, as a test stands in for it.
#[derive(Default)]
pub(crate) struct Page {
    /// What the next choice answers: a file (name and bytes), or `None` for a chooser the person closed.
    picks: Mutex<VecDeque<Option<Picked>>>,
    wants: Mutex<Vec<Want>>,
    /// Whether the page has a dialog of its own to name a file to save (the File System Access API), and the names its next answers give.
    names_saves: bool,
    save_names: Mutex<VecDeque<Option<String>>>,
    asked: Mutex<Vec<SaveRequest>>,
    /// Files handed over: the name and the bytes.
    delivered: Mutex<Vec<(String, Vec<u8>)>>,
    /// Files dropped on the page, waiting for the window to ask.
    drops: Mutex<Vec<(String, Vec<u8>)>>,
    /// Where the next drops are let go, in CSS pixels.
    at: Mutex<Option<(f32, f32)>>,
    refusals: Mutex<Vec<String>>,
    released: Mutex<Vec<PathBuf>>,
    /// The files whose hand-over the window gave up on, in order.
    given_up: Mutex<Vec<PathBuf>>,
    /// A reason the next delivery fails with.
    fail: Mutex<Option<String>>,
    /// A test can separate starting a delivery from the browser's answer.
    delay_delivery: bool,
    delivery_answers: Mutex<VecDeque<Sender<Result<Delivered, String>>>>,
}

impl Page {
    pub(crate) fn new() -> Arc<Page> {
        Arc::new(Page::default())
    }

    fn naming() -> Arc<Page> {
        Arc::new(Page { names_saves: true, ..Page::default() })
    }

    pub(crate) fn will_pick(&self, name: &str, bytes: Vec<u8>) {
        self.picks.lock().unwrap().push_back(Some((name.to_owned(), bytes)));
    }

    fn delivered(&self) -> Vec<(String, Vec<u8>)> {
        self.delivered.lock().unwrap().clone()
    }

    fn delivered_names(&self) -> Vec<String> {
        self.delivered.lock().unwrap().iter().map(|(n, _)| n.clone()).collect()
    }
}

impl FileHost for Page {
    fn choose(&self, ctx: &Context, want: Want) -> Receiver<Option<PathBuf>> {
        self.wants.lock().unwrap().push(want);
        let (tx, rx) = channel();
        let answer = match self.picks.lock().unwrap().pop_front().flatten() {
            Some((name, bytes)) => {
                let path = place(&name);
                let held = matches!(want, Want::Stencil | Want::EmployeeTable) || want.is_data();
                memfs::put(&path, bytes, if held { Keep::Held } else { Keep::Once }).unwrap();
                Some(path)
            }
            None => None,
        };
        tx.send(answer).unwrap();
        ctx.request_repaint();
        rx
    }

    fn names_saves(&self) -> bool {
        self.names_saves
    }

    fn choose_save(&self, ctx: &Context, request: &SaveRequest) -> Receiver<Option<PathBuf>> {
        self.asked.lock().unwrap().push(request.clone());
        let (tx, rx) = channel();
        let name = self.save_names.lock().unwrap().pop_front().flatten();
        tx.send(name.map(|n| place(&n))).unwrap();
        ctx.request_repaint();
        rx
    }

    fn deliver(&self, ctx: &Context, path: &Path) -> Receiver<Result<Delivered, String>> {
        let (tx, rx) = channel();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let answer = match (self.fail.lock().unwrap().take(), memfs::take(path)) {
            (Some(why), Some(bytes)) => {
                self.delivered.lock().unwrap().push((name, bytes));
                Ok(Delivered::Fallback(why))
            }
            (_, Some(bytes)) => {
                self.delivered.lock().unwrap().push((name, bytes));
                Ok(Delivered::Downloaded)
            }
            (_, None) => Err("there was nothing to hand over.".to_owned()),
        };
        if self.delay_delivery {
            self.delivery_answers.lock().unwrap().push_back(tx);
        } else {
            tx.send(answer).unwrap();
        }
        ctx.request_repaint();
        rx
    }

    fn dropped(&self) -> Vec<DroppedFile> {
        let drops = std::mem::take(&mut *self.drops.lock().unwrap());
        let at = *self.at.lock().unwrap();
        drops
            .into_iter()
            .map(|(name, bytes)| {
                let path = place(&name);
                memfs::put(&path, bytes, Keep::Once).unwrap();
                DroppedFile { path, at }
            })
            .collect()
    }

    fn refusals(&self) -> Vec<String> {
        std::mem::take(&mut *self.refusals.lock().unwrap())
    }

    fn release(&self, path: &Path) {
        self.released.lock().unwrap().push(path.to_path_buf());
        memfs::remove(path);
    }

    fn give_up(&self, path: &Path) {
        self.given_up.lock().unwrap().push(path.to_path_buf());
    }
}

/// A window on a new drawing whose files go through `page`.
fn window_with(page: &Arc<Page>) -> Window {
    let host: Arc<dyn FileHost> = Arc::clone(page) as Arc<dyn FileHost>;
    edit_window_with([1280.0, 900.0], |app| app.with_file_host(host))
}

fn open_dialog(w: &mut Window) {
    key_without_waiting(w, Key::O, ctrl());
    w.rest();
}

#[test]
fn wizard_host_a_real_finish_can_be_cancelled_retried_or_superseded() {
    let page = Page::new();
    let mut w = window_with(&page);
    let original = w.state().session().document().unwrap().clone();
    let launch = |w: &mut Window| {
        run_command(w, "window.templateDetail", json!({"template":"organization_chart_wizard"}));
        press(w, "backstage.detail.create");
        w.rest();
        w.get_by_label("Start with an empty chart").click();
        w.rest();
        let at = w.state().element("wizard.finish").unwrap().rect.center();
        click(w, at);
        assert!(w.state().wizard_working());
    };
    launch(&mut w);
    // The page host runs real file.new after the progress frame. Cancel it before the
    // result is installed; the deferred job drops its handle too.
    key_without_waiting(&mut w, Key::Escape, Modifiers::NONE);
    w.rest();
    assert_eq!(w.state().session().document(), Some(&original));
    assert!(!w.state().is_modal_open());

    launch(&mut w);
    // A command may edit the previous drawing during setup. Its edit wins.
    w.state_mut().execute("page.rename", &json!({"id":1,"name":"Concurrent edit"})).unwrap();
    w.rest();
    w.get_by_label("The current drawing changed. Choose Finish to try again.");
    assert!(w.state().is_dirty());
    press(&mut w, "wizard.finish");
    w.rest();
    press(&mut w, "prompt.dont_save");
    w.rest();
    assert_eq!(w.state().session().stencils().open_builtins(), ["orgchart"]);
    assert!(!w.state().is_modal_open());

    launch(&mut w);
    w.state_mut().execute("file.new", &json!({"template":"basic_flowchart"})).unwrap();
    w.rest();
    assert!(!w.state().wizard_working() && !w.state().is_modal_open());
    assert_eq!(w.state().session().stencils().open_builtins(), ["flowchart", "cross-functional"]);
}

fn page_names(w: &Window) -> Vec<String> {
    w.state().session().document().map(|d| d.pages.iter().map(|p| p.name.to_string()).collect()).unwrap_or_default()
}

#[test]
fn org_import_host_holds_the_chosen_table_through_finish_and_releases_it_on_cancel() {
    let _memory = Memory::on();
    let page = Page::new();
    let mut w = window_with(&page);
    for finish in [false, true] {
        page.will_pick("team.csv", b"Identifier,Reports To,Name\nX,,Mina\nY,X,Lou".to_vec());
        run_command(&mut w, "window.templateDetail", json!({"template":"organization_chart_wizard"}));
        press(&mut w, "backstage.detail.create");
        w.rest();
        w.get_by_label("Browse…").click();
        w.rest();
        for _ in 0..3 {
            press(&mut w, "wizard.finish");
            w.rest();
        }
        assert!(memfs::bytes_held() > 0);
        press(&mut w, if finish { "wizard.finish" } else { "wizard.cancel" });
        w.rest();
        assert_eq!(memfs::bytes_held(), 0);
        assert_eq!(w.state().session().document().unwrap().page(1).unwrap().connects.len(), if finish { 2 } else { 0 });
    }
    assert_eq!(*page.wants.lock().unwrap(), [Want::EmployeeTable, Want::EmployeeTable]);
}

/// In the browser the Data Selector reads the file the page's chooser gives, imports it under its name only and lets it go, at Finish and at Cancel alike.
#[test]
fn the_data_selector_reads_the_file_the_page_holds_and_lets_it_go() {
    let _memory = Memory::on();
    let page = Page::new();
    let mut w = window_with(&page);
    for finish in [false, true] {
        page.will_pick("costs.csv", b"ID,Name\n1,Ann\n".to_vec());
        run_command(&mut w, "window.dataSelector", json!({}));
        for button in ["data.selector.source.csv", "data.selector.next", "data.selector.browse", "data.selector.next"] {
            press(&mut w, button);
            w.rest();
        }
        let state = w.state().window_state()["dataSelector"].clone();
        assert_eq!(state["page"], json!("table"), "{state}");
        assert!(memfs::bytes_held() > 0);
        press(&mut w, if finish { "data.selector.finish" } else { "data.selector.cancel" });
        w.rest();
        assert_eq!(memfs::bytes_held(), 0, "finish {finish}");
    }
    let sets = w.state_mut().execute("data.sets", &json!({})).unwrap();
    assert_eq!(sets["sets"].as_array().unwrap().len(), 1, "the cancelled one made none");
    assert_eq!(sets["sets"][0]["source"]["path"], json!("costs.csv"), "the browser's file is known by its name only");
    assert_eq!(*page.wants.lock().unwrap(), [Want::DataText, Want::DataText]);
}

/// The browser keeps no list of the files the Data Selector read. The file goes with the dialog, so no key of the browser's storage holds its name.
#[test]
fn the_browser_keeps_no_list_of_the_files_its_data_selector_read() {
    let _memory = Memory::on();
    let page = Page::new();
    let storage = Arc::new(diacraft_engine::prefs::MemoryHost::default());
    let profile = diacraft_ui_egui::prefs_host::Profile::<diacraft_ui_egui::prefs_host::WindowPrefs>::open_host(
        Arc::clone(&storage) as Arc<dyn diacraft_engine::prefs::PrefsHost>,
        diacraft_engine::prefs::LocaleSource::Fixed(None),
    )
    .0;
    let host: Arc<dyn FileHost> = Arc::clone(&page) as Arc<dyn FileHost>;
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_file_host(host).with_prefs(profile));
    page.will_pick("costs.csv", b"ID,Name\n1,Ann\n".to_vec());
    run_command(&mut w, "window.dataSelector", json!({}));
    for button in ["data.selector.source.csv", "data.selector.next", "data.selector.browse", "data.selector.next", "data.selector.finish"] {
        press(&mut w, button);
        w.rest();
    }
    let sets = w.state_mut().execute("data.sets", &json!({})).unwrap();
    assert_eq!(sets["sets"].as_array().unwrap().len(), 1, "the file was imported");
    w.state_mut().prefs_mut().unwrap().flush().unwrap();
    let kept = format!("{:?} {:?}", storage.config_text(), storage.broken());
    assert!(!kept.contains("costs.csv"), "no storage key holds the file's name: {kept}");
}

/// Quick Import's chooser takes a workbook or a text file, and the file is let go with the box.
#[test]
fn quick_import_reads_the_file_the_page_holds_and_lets_it_go() {
    let _memory = Memory::on();
    let page = Page::new();
    let mut w = window_with(&page);
    page.will_pick("costs.csv", b"ID,Name\n1,Ann\n".to_vec());
    run_command(&mut w, "window.quickImport", json!({}));
    for button in ["data.quick.browse", "data.quick.done"] {
        press(&mut w, button);
        w.rest();
    }
    assert_eq!(w.state().window_state()["quickImport"]["stage"], json!("done"));
    press(&mut w, "data.quick.done");
    w.rest();
    assert_eq!(memfs::bytes_held(), 0);
    assert_eq!(*page.wants.lock().unwrap(), [Want::DataFile]);
}

/// A drawing the engine makes and saves in memory as `name` (the type by its extension), and the bytes it wrote.
fn engine_file(name: &str, pages: &[&str]) -> Vec<u8> {
    let mut session = diacraft_engine::Session::new();
    session.execute("file.new", &json!({})).unwrap();
    for page in pages {
        session.execute("page.add", &json!({ "name": page })).unwrap();
    }
    let path = place(name);
    session.execute("file.save_as", &json!({ "path": path.to_str().unwrap() })).unwrap();
    memfs::take(&path).unwrap()
}

/// A PNG the engine's own export makes of a new drawing.
fn engine_png() -> Vec<u8> {
    let mut session = diacraft_engine::Session::new();
    session.execute("file.new", &json!({})).unwrap();
    session.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 2, "y": 2})).unwrap();
    let path = place("made.png");
    session.execute("file.export", &json!({ "path": path.to_str().unwrap() })).unwrap();
    memfs::take(&path).unwrap()
}

#[test]
fn the_file_controls_work_with_a_host_and_are_quiet_without_one() {
    let _memory = Memory::on();
    let page = Page::new();
    let mut w = window_with(&page);
    run_command(&mut w, "window.backstage", json!({"page": "Home"}));
    for entry in ["Open", "Save", "Save As", "Export", "Print"] {
        let element = w.state().element(&format!("backstage.{entry}")).unwrap_or_else(|| panic!("the File view has {entry}"));
        assert!(element.enabled, "{entry} works where the page has a host");
    }
    assert!(
        w.state().can_pick_file()
            && w.state().can_save_as()
            && w.state().can_export()
            && w.state().can_pick_stencil()
            && w.state().can_pick_picture()
    );
    let mut bare = edit_window_with([1280.0, 900.0], |app| app);
    run_command(&mut bare, "window.backstage", json!({"page": "Home"}));
    assert!(!bare.state().can_pick_file(), "a window with no host and no dialog cannot choose a file");
    assert!(!bare.state().can_save_as());
}

#[test]
fn a_file_the_page_chose_is_opened_on_the_pages_thread_after_the_progress_card_was_drawn() {
    let _memory = Memory::on();
    let page = Page::new();
    page.will_pick("plans.vsdx", fixture::two_pages_vsdx());
    let mut w = window_with(&page);
    key_without_waiting(&mut w, Key::O, ctrl());
    // The chooser answered, and the window took the answer: the file is being read, and the card that says so is on the screen before the read holds the page.
    let mut frames = 0;
    while w.state().opening_now().is_none() && frames < 20 {
        w.step();
        frames += 1;
    }
    assert_eq!(w.state().opening_now().map(|(name, _)| name), Some("plans.vsdx"));
    assert!(page_names(&w) != ["One", "Two"], "the file has not been read yet: {:?}", page_names(&w));
    w.step();
    assert!(w.state().element("opening.cancel").is_some(), "the progress card is drawn, with its Cancel");
    w.rest();
    assert!(w.state().open_error().is_none(), "{:?}", w.state().open_error());
    assert_eq!(w.state().session().path(), page.released.lock().unwrap().last().map(PathBuf::as_path), "it is the drawing's own file now");
    assert_eq!(*page.wants.lock().unwrap(), [Want::Drawing]);
    assert_eq!(memfs::entries(), 0, "the file is in the engine, and the store holds nothing of it");
    assert_eq!(w.state().window_title(), "plans.vsdx - DiaCraft", "the drawing has the file's name");
    assert!(!w.state().is_dirty());
}

/// The owner's ruling of 2026-11-29: the browser version keeps no list. A file opened through the page's chooser (Ctrl+O, which is the chooser and not an
/// Open page there) puts no row on Home, whose Recent says why, with no Favorites tab; the File view has no Open page; and no key of the browser's storage holds the file's name.
#[test]
fn v12_the_browser_version_keeps_no_list_and_says_so_on_home() {
    let _memory = Memory::on();
    let page = Page::new();
    page.will_pick("client-plan.vsdx", fixture::two_pages_vsdx());
    let storage = Arc::new(diacraft_engine::prefs::MemoryHost::default());
    let profile = diacraft_ui_egui::prefs_host::Profile::<diacraft_ui_egui::prefs_host::WindowPrefs>::open_host(
        Arc::clone(&storage) as Arc<dyn diacraft_engine::prefs::PrefsHost>,
        diacraft_engine::prefs::LocaleSource::Fixed(None),
    )
    .0;
    let host: Arc<dyn FileHost> = Arc::clone(&page) as Arc<dyn FileHost>;
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_file_host(host).with_prefs(profile));
    open_dialog(&mut w);
    assert_eq!(w.state().window_title(), "client-plan.vsdx - DiaCraft", "the chooser opened it");
    assert!(w.state().window_state()["backstage"].is_null(), "Ctrl+O was the chooser, and no page");
    run_command(&mut w, "window.backstage", json!({"page": "Home"}));
    w.get_by_label("The browser version keeps no list of recent drawings.");
    assert!(w.query_by_label("Favorites").is_none(), "no Favorites tab");
    assert!(
        w.state().elements().iter().all(|e| !e.name.starts_with("home.recent.row.") && e.name != "home.recent.more"),
        "no row and no More drawings"
    );
    assert!(w.state_mut().execute("window.backstage", &json!({"page": "Open"})).is_err(), "no Open page");
    assert_eq!(w.state().recent().count(), 0);
    w.state_mut().prefs_mut().unwrap().flush().unwrap();
    let kept = format!("{:?} {:?}", storage.config_text(), storage.broken());
    assert!(!kept.contains("client-plan"), "no storage key holds the file's name: {kept}");
}

#[test]
fn a_chooser_the_person_closed_changes_nothing_and_the_open_control_works_again() {
    let _memory = Memory::on();
    let page = Page::new();
    page.picks.lock().unwrap().push_back(None);
    let mut w = window_with(&page);
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    let before = w.state().session().revision();
    open_dialog(&mut w);
    assert!(w.state().open_error().is_none() && w.state().opening_now().is_none() && !w.state().prompt_open());
    assert_eq!(w.state().session().revision(), before);
    assert!(w.state().can_pick_file(), "the control is not stuck");
}

#[test]
fn what_the_page_could_not_take_is_said_in_its_words_and_the_drawing_stays() {
    let _memory = Memory::on();
    let page = Page::new();
    let mut w = window_with(&page);
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    let before = w.state().session().revision();
    page.refusals.lock().unwrap().push("big.vsdx is too big to open safely: it holds more than DiaCraft will read.".to_owned());
    w.step();
    assert_eq!(w.state().open_error(), Some("big.vsdx is too big to open safely: it holds more than DiaCraft will read."));
    assert_eq!(w.state().session().revision(), before);
}

#[test]
fn a_hostile_file_is_refused_in_words_and_the_drawing_that_was_open_is_still_open() {
    let _memory = Memory::on();
    let page = Page::new();
    let mut w = window_with(&page);
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    let shapes = w.state().session().document().map(|d| d.pages.iter().map(|p| p.shapes.len()).sum::<usize>());
    // Not a zip, a package cut short, and a package that claims more than it holds: each is refused, and none is a crash.
    let mut cut = fixture::demo_vsdx();
    cut.truncate(cut.len() / 3);
    for (name, bytes) in
        [("junk.vsdx", b"this is not a package".to_vec()), ("cut.vsdx", cut), ("empty.odg", Vec::new()), ("zeros.diacraft", vec![0; 4096])]
    {
        page.will_pick(name, bytes);
        // The unsaved drawing asks first, and the person says to go on.
        open_dialog(&mut w);
        if w.state().prompt_open() {
            press(&mut w, "prompt.dont_save");
            w.rest();
        }
        let words = w.state().open_error().unwrap_or_else(|| panic!("{name} was not refused")).to_owned();
        assert!(words.starts_with(name) && words.contains("still open"), "{name}: {words}");
        assert!(!words.contains("/web/") && !words.contains("file.open") && !words.contains("::"), "{name}: {words}");
        assert_eq!(memfs::entries(), 0, "{name}: what the page kept of it is let go");
        assert_eq!(w.state().ui_panics(), 0);
        let now = w.state().session().document().map(|d| d.pages.iter().map(|p| p.shapes.len()).sum::<usize>());
        assert_eq!(now, shapes, "{name}: the drawing is as it was");
    }
}

#[test]
fn a_drawing_opened_edited_and_saved_is_handed_over_and_opens_again() {
    let _memory = Memory::on();
    let page = Page::new();
    page.will_pick("plans.vsdx", fixture::two_pages_vsdx());
    let mut w = window_with(&page);
    open_dialog(&mut w);
    run_command(&mut w, "page.rename", json!({"id": 1, "name": "Renamed"}));
    assert!(w.state().is_dirty());
    key(&mut w, Key::S, ctrl());
    assert!(!w.state().is_dirty(), "the engine saved it");
    assert_eq!(page.delivered_names(), ["plans.vsdx"], "the file the drawing came from is the file handed over");
    assert!(page.delivered()[0].1.starts_with(b"PK"));
    let said = w.state().notice().unwrap_or_default().to_owned();
    assert!(said.starts_with("Saved plans.vsdx. Your browser has downloaded the file."), "{said}");
    assert_eq!(memfs::entries(), 0, "nothing is left in the store");

    // A second save hands over the next file: the engine does not find the first one changed on the disk.
    run_command(&mut w, "page.rename", json!({"id": 2, "name": "Again"}));
    key(&mut w, Key::S, ctrl());
    assert_eq!(page.delivered_names(), ["plans.vsdx", "plans.vsdx"]);
    assert!(w.state().open_error().is_none(), "{:?}", w.state().open_error());

    // What was handed over is what a drawing is read as: opened again, it is the edited drawing.
    let (_, bytes) = page.delivered().pop().unwrap();
    page.will_pick("again.vsdx", bytes);
    open_dialog(&mut w);
    assert_eq!(page_names(&w), ["Renamed", "Again"]);
}

#[test]
fn new_waits_until_the_browser_confirms_that_the_saved_drawing_was_delivered() {
    let _memory = Memory::on();
    let page = Arc::new(Page { delay_delivery: true, ..Page::default() });
    page.will_pick("plans.vsdx", fixture::two_pages_vsdx());
    let mut w = window_with(&page);
    open_dialog(&mut w);
    run_command(&mut w, "page.rename", json!({"id": 1, "name": "Keep these edits"}));

    let request_new_and_save = |w: &mut Window| {
        key(w, Key::N, ctrl());
        assert!(w.state().prompt_open());
        press(w, "prompt.save");
        w.rest_holding();
        assert_eq!(page_names(w)[0], "Keep these edits", "the browser has not confirmed the save");
        assert!(w.state().is_dirty());
        page.delivery_answers.lock().unwrap().pop_front().unwrap()
    };

    page.will_pick("replacement.vsdx", fixture::two_pages_vsdx());
    open_dialog(&mut w);
    assert!(w.state().prompt_open());
    press(&mut w, "prompt.save");
    w.rest_holding();
    assert_eq!(page_names(&w)[0], "Keep these edits", "the browser has not confirmed the save");
    assert!(memfs::bytes_held() > 0, "the replacement is staged while it waits on the save");
    let answer = page.delivery_answers.lock().unwrap().pop_front().unwrap();
    answer.send(Err("the browser could not download the file".to_owned())).unwrap();
    w.rest();
    assert_eq!(page_names(&w)[0], "Keep these edits");
    assert!(w.state().is_dirty(), "the failed delivery still needs a save");
    assert!(w.state().open_error().unwrap().contains("The browser could not download the file"));
    assert_eq!(memfs::bytes_held(), 0, "the cancelled open releases the staged drawing");

    let answer = request_new_and_save(&mut w);
    run_command(&mut w, "page.rename", json!({"id": 1, "name": "Edited during the save"}));
    answer.send(Ok(Delivered::Downloaded)).unwrap();
    w.rest();
    assert!(w.state().prompt_open(), "a save must not discard edits made while it was in flight");
    assert_eq!(page_names(&w)[0], "Edited during the save");
    press(&mut w, "prompt.save");
    page.delivery_answers.lock().unwrap().pop_front().unwrap().send(Ok(Delivered::Downloaded)).unwrap();
    w.rest();
    assert!(!w.state().is_dirty());
    assert!(w.state().session().path().is_none(), "New ran after the confirmed delivery");
}

/// How long the window waits for the browser to say that a save was handed over (`SAVE_PATIENCE`).
const SAVE_WAIT: Duration = Duration::from_secs(30);

/// A window with a drawing opened from `plans.vsdx` and a rename that is not saved, on a page that holds each delivery until the test answers it (and so never answers it, if the test does not).
fn window_with_a_save_to_hand_over(page: &Arc<Page>) -> Window {
    page.will_pick("plans.vsdx", fixture::two_pages_vsdx());
    let mut w = window_with(page);
    open_dialog(&mut w);
    run_command(&mut w, "page.rename", json!({"id": 1, "name": "Keep these edits"}));
    w
}

/// Whether the last frame asked to be drawn again later (at most a quarter of a second on), and not at once.
fn looks_again_later(w: &Window) -> bool {
    let delay = w.output().viewport_output.get(&ViewportId::ROOT).map(|v| v.repaint_delay);
    delay.is_some_and(|d| d >= Duration::from_millis(1) && d <= Duration::from_millis(250))
}

#[test]
fn a_browser_save_that_is_never_answered_is_given_up_keeps_the_drawing_and_can_be_tried_again() {
    let _memory = Memory::on();
    let page = Arc::new(Page { delay_delivery: true, ..Page::default() });
    let mut w = window_with_a_save_to_hand_over(&page);
    key(&mut w, Key::S, ctrl());
    assert!(w.state().is_dirty() && !w.state().can_save(), "the browser has not answered: the drawing is not saved, and Save waits");
    assert!(looks_again_later(&w), "the window looks again within a quarter of a second, and not at once");

    // Within the wait nothing is given up; past it the window stops waiting.
    w.advance(SAVE_WAIT - Duration::from_secs(1));
    w.rest_holding();
    assert!(w.state().is_dirty() && !w.state().can_save(), "still within the wait");
    assert!(w.state().open_error().is_none(), "{:?}", w.state().open_error());
    w.advance(Duration::from_secs(2));
    w.rest_holding();
    assert!(w.state().can_save(), "Save can be tried again");
    assert!(w.state().is_dirty(), "the drawing still has unsaved changes");
    assert_eq!(page_names(&w)[0], "Keep these edits", "the drawing is open as it was");
    let said = w.state().open_error().unwrap_or_default().to_owned();
    assert!(said.contains("did not confirm the save within 30 seconds") && said.contains("save it again"), "{said}");

    // Asking again hands the drawing over again; the answer to the first, if it comes now, has nobody to go to.
    key(&mut w, Key::S, ctrl());
    assert!(!w.state().can_save(), "the second save waits for its own answer");
    let (stale, fresh) = {
        let mut answers = page.delivery_answers.lock().unwrap();
        (answers.pop_front().unwrap(), answers.pop_front().unwrap())
    };
    assert!(stale.send(Ok(Delivered::Downloaded)).is_err(), "nobody waits for the answer of the save that was given up");
    fresh.send(Ok(Delivered::Downloaded)).unwrap();
    w.rest();
    assert!(!w.state().is_dirty() && w.state().can_save());
    assert!(w.state().open_error().is_none(), "{:?}", w.state().open_error());
    let said = w.state().notice().unwrap_or_default().to_owned();
    assert!(said.starts_with("Saved plans.vsdx. Your browser has downloaded the file."), "{said}");
}

/// A save the window gave up on is told to the host, once and with the drawing's file, so that the browser's late answer (its question "Save changes to ...?" answered minutes later, from another tab's
/// point of view) writes nothing; a save that was answered, in time or with a failure, is not given up.
#[test]
fn a_browser_save_that_is_given_up_is_told_to_the_host_and_one_that_was_answered_is_not() {
    let _memory = Memory::on();
    let page = Arc::new(Page { delay_delivery: true, ..Page::default() });
    let mut w = window_with_a_save_to_hand_over(&page);
    key(&mut w, Key::S, ctrl());
    w.advance(SAVE_WAIT - Duration::from_secs(1));
    w.rest_holding();
    assert!(page.given_up.lock().unwrap().is_empty(), "within the wait the window still waits");
    w.advance(Duration::from_secs(2));
    w.rest_holding();
    let told: Vec<String> = page.given_up.lock().unwrap().iter().map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect();
    assert_eq!(told, ["plans.vsdx"], "the host is told which file's hand-over to leave alone, once");
    w.advance(SAVE_WAIT * 4);
    w.rest_holding();
    assert_eq!(page.given_up.lock().unwrap().len(), 1, "told once, not on every frame");

    // Saved again, and answered in time: nothing more is given up. Then a save the host fails: nothing is given up either, it ended with an answer.
    key(&mut w, Key::S, ctrl());
    let answers: Vec<_> = page.delivery_answers.lock().unwrap().drain(..).collect();
    answers.last().unwrap().send(Ok(Delivered::Wrote)).unwrap();
    w.rest();
    assert!(!w.state().is_dirty());
    run_command(&mut w, "page.rename", json!({"id": 1, "name": "Edited again"}));
    key(&mut w, Key::S, ctrl());
    let answers: Vec<_> = page.delivery_answers.lock().unwrap().drain(..).collect();
    answers.last().unwrap().send(Err("the disk is full".to_owned())).unwrap();
    w.rest();
    assert!(w.state().is_dirty(), "the failed save leaves the drawing unsaved");
    assert_eq!(page.given_up.lock().unwrap().len(), 1, "an answered save, in success or in failure, is not given up");
}

#[test]
fn a_save_that_the_browser_never_answers_does_not_go_on_to_open_or_new_and_lets_the_staged_file_go() {
    let _memory = Memory::on();
    let page = Arc::new(Page { delay_delivery: true, ..Page::default() });
    let mut w = window_with_a_save_to_hand_over(&page);
    page.will_pick("replacement.vsdx", fixture::two_pages_vsdx());
    open_dialog(&mut w);
    assert!(w.state().prompt_open());
    press(&mut w, "prompt.save");
    w.rest_holding();
    assert!(memfs::bytes_held() > 0, "the replacement is staged while it waits on the save");
    assert!(!w.state().can_save() && page_names(&w)[0] == "Keep these edits");

    w.advance(SAVE_WAIT + Duration::from_secs(1));
    w.rest_holding();
    assert_eq!(page_names(&w)[0], "Keep these edits", "Open did not go on after a save that was not confirmed");
    assert!(w.state().is_dirty() && w.state().can_save());
    assert!(!w.state().prompt_open(), "no question is left waiting");
    assert_eq!(memfs::bytes_held(), 0, "the file that waited to be opened is let go");
    assert!(w.state().open_error().unwrap_or_default().contains("did not confirm the save"), "{:?}", w.state().open_error());

    // The same for New: the drawing is kept, and the question is not asked again by itself.
    key(&mut w, Key::N, ctrl());
    assert!(w.state().prompt_open());
    press(&mut w, "prompt.save");
    w.rest_holding();
    w.advance(SAVE_WAIT + Duration::from_secs(1));
    w.rest_holding();
    assert_eq!(page_names(&w)[0], "Keep these edits", "New did not go on after a save that was not confirmed");
    assert!(w.state().is_dirty() && !w.state().prompt_open());
}

#[test]
fn files_queued_behind_a_save_the_browser_has_not_answered_wait_without_a_frame_at_once() {
    let _memory = Memory::on();
    let page = Arc::new(Page { delay_delivery: true, ..Page::default() });
    let mut w = window_with_a_save_to_hand_over(&page);
    // Two drawings are dropped. The first asks about the unsaved changes; the second waits for its turn.
    page.drops.lock().unwrap().push(("a.vsdx".to_owned(), fixture::two_pages_vsdx()));
    page.drops.lock().unwrap().push(("b.vsdx".to_owned(), fixture::two_pages_vsdx()));
    w.step();
    w.step();
    assert!(w.state().prompt_open(), "the question comes first");
    press(&mut w, "prompt.save");
    // Held by the save, the second file asks for nothing: the window looks again when the save has an answer to give, as it does for a save with no file waiting.
    w.rest_holding();
    assert!(!w.state().can_save(), "the save waits for the browser");
    assert!(looks_again_later(&w), "and the window is not drawn again at once, frame after frame");

    let answer = page.delivery_answers.lock().unwrap().pop_front().unwrap();
    answer.send(Ok(Delivered::Downloaded)).unwrap();
    // As for every file of a drop: each has the frames of its turn (the save's answer, then a file read, then the next), more than `rest` allows in a row.
    for _ in 0..6 {
        w.step();
    }
    w.rest();
    assert_eq!(w.state().window_title(), "b.vsdx - DiaCraft", "both files were opened, in turn, once the save was done");
    assert!(!w.state().is_dirty());
    assert_eq!(memfs::entries(), 0, "the engine holds the bytes");
}

/// The answer the page owes the window for the oldest save it has been handed.
fn next_answer(page: &Page) -> Sender<Result<Delivered, String>> {
    page.delivery_answers.lock().unwrap().pop_front().unwrap()
}

#[test]
fn while_the_browser_saves_new_open_save_as_and_a_drop_are_refused_in_words_and_their_files_let_go() {
    let _memory = Memory::on();
    let page = Arc::new(Page { delay_delivery: true, ..Page::default() });
    let mut w = window_with_a_save_to_hand_over(&page);
    key(&mut w, Key::S, ctrl());
    assert!(!w.state().can_save() && !w.state().can_save_as());

    key(&mut w, Key::N, ctrl());
    assert!(!w.state().prompt_open(), "no question is raised over a save under way");
    assert!(w.state().notice().is_some_and(|n| n.contains("still saving this drawing")), "{:?}", w.state().notice());

    page.will_pick("other.vsdx", fixture::two_pages_vsdx());
    key_without_waiting(&mut w, Key::O, ctrl());
    w.rest_holding();
    assert!(!w.state().prompt_open() && w.state().open_error().is_none());
    assert!(w.state().notice().is_some_and(|n| n.contains("still saving this drawing")), "{:?}", w.state().notice());
    assert_eq!(memfs::bytes_held(), 0, "the file that was chosen is let go");

    key(&mut w, Key::S, ctrl_shift());
    assert!(!w.state().name_card_open(), "Save As waits too");

    page.drops.lock().unwrap().push(("dropped.vsdx".to_owned(), fixture::two_pages_vsdx()));
    w.step();
    assert!(w.state().notice().is_some_and(|n| n.contains("the file being read or saved")), "{:?}", w.state().notice());
    assert_eq!(memfs::bytes_held(), 0, "the file that was dropped is let go");

    next_answer(&page).send(Ok(Delivered::Downloaded)).unwrap();
    w.rest();
    assert_eq!(page_names(&w)[0], "Keep these edits", "nothing that was refused happens afterwards");
    assert!(!w.state().is_dirty() && w.state().can_save() && w.state().can_save_as());
    assert_eq!(page.delivered().len(), 1);
}

#[test]
fn a_drawing_a_program_replaces_while_the_browser_saves_is_not_touched_by_the_answer() {
    let _memory = Memory::on();
    let page = Arc::new(Page { delay_delivery: true, ..Page::default() });
    let mut w = window_with_a_save_to_hand_over(&page);
    key(&mut w, Key::N, ctrl());
    press(&mut w, "prompt.save");
    w.rest_holding();
    run_command(&mut w, "file.new", json!({}));
    run_command(&mut w, "page.rename", json!({"id": 1, "name": "The new drawing"}));
    assert!(w.state().can_save(), "the new drawing waits for nobody");
    assert!(next_answer(&page).send(Ok(Delivered::Downloaded)).is_err(), "nobody waits for the answer about the drawing that is gone");
    w.rest();
    assert_eq!(page_names(&w)[0], "The new drawing", "and the New that waited on that save does not run on this drawing");
    assert!(w.state().is_dirty() && !w.state().prompt_open());
}

#[test]
fn a_failed_browser_save_is_said_in_the_setup_that_waited_for_it_and_finish_can_be_tried_again() {
    let _memory = Memory::on();
    let page = Arc::new(Page { delay_delivery: true, ..Page::default() });
    let mut w = window_with_a_save_to_hand_over(&page);
    run_command(&mut w, "window.templateDetail", json!({"template":"organization_chart_wizard"}));
    press(&mut w, "backstage.detail.create");
    w.rest();
    w.get_by_label("Start with an empty chart").click();
    w.rest();
    press(&mut w, "wizard.finish");
    w.rest();
    press(&mut w, "prompt.save");
    w.rest_holding();
    next_answer(&page).send(Err("the disk is full".to_owned())).unwrap();
    w.rest();
    assert_eq!(page_names(&w)[0], "Keep these edits");
    assert!(w.state().is_dirty());
    w.get_by_label("The file could not be handed over. The disk is full. Your drawing is still open; save it again.");
    assert!(w.state().open_error().is_none(), "said in the setup, which covers the banner: {:?}", w.state().open_error());

    press(&mut w, "wizard.finish");
    w.rest();
    press(&mut w, "prompt.save");
    w.rest_holding();
    next_answer(&page).send(Ok(Delivered::Downloaded)).unwrap();
    for _ in 0..6 {
        w.step();
    }
    w.rest();
    assert_eq!(w.state().session().stencils().open_builtins(), ["orgchart"], "the setup went on after the save");
    assert!(!w.state().is_modal_open() && !w.state().is_dirty());
}

#[test]
fn a_failed_browser_save_takes_away_the_card_about_the_file_it_did_not_hand_over() {
    let _memory = Memory::on();
    let page = Arc::new(Page { names_saves: true, delay_delivery: true, ..Page::default() });
    let mut w = window_with(&page);
    page.will_pick("flow.drawio", crate::drawio_window::flow());
    open_dialog(&mut w);
    page.save_names.lock().unwrap().push_back(Some("flow.drawio".to_owned()));
    key(&mut w, Key::S, ctrl());
    w.rest_holding();
    assert!(w.state().save_note().is_some(), "a diagram's write says what it wrote");
    next_answer(&page).send(Err("the disk is full".to_owned())).unwrap();
    w.rest();
    assert!(w.state().save_note().is_none(), "there is no file for the card to be about: {:?}", w.state().save_note());
    assert!(w.state().open_error().is_some_and(|e| e.contains("The disk is full.")), "{:?}", w.state().open_error());
}

#[test]
fn a_new_drawing_is_named_by_a_card_and_saved_as_the_kind_the_person_chose() {
    let _memory = Memory::on();
    let page = Page::new();
    let mut w = window_with(&page);
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    key(&mut w, Key::S, ctrl());
    // No file yet, and the page has no dialog of its own: the window asks for the name.
    assert!(w.state().name_card_open(), "the card is up");
    assert!(page.delivered().is_empty());
    for kind in ["diacraft", "odg", "vsdx"] {
        assert!(w.state().element(&format!("name_card.kind.{kind}")).is_some(), "the card lists {kind}");
    }
    assert!(w.state().element("name_card.name").is_some() && w.state().element("name_card.cancel").is_some());
    // The first kind is the drawing's own, and the name starts as the dialog's would: the drawing's name with its type.
    press(&mut w, "name_card.kind.vsdx");
    w.rest();
    press(&mut w, "name_card.save");
    w.rest();
    assert!(!w.state().name_card_open());
    assert_eq!(page.delivered_names(), ["Drawing1.vsdx"]);
    assert!(page.delivered()[0].1.starts_with(b"PK"));
    assert_eq!(w.state().window_title(), "Drawing1.vsdx - DiaCraft");
    assert_eq!(w.state().notice(), Some("Saved Drawing1.vsdx. Your browser has downloaded the file."));
}

/// A new drawing's card lists every kind there is, the six types of V11 among them, and in a tall window all of them show without scrolling.
#[test]
fn the_name_card_shows_every_kind_of_a_new_drawing_without_scrolling() {
    let _memory = Memory::on();
    let page = Page::new();
    let mut w = window_with(&page);
    key(&mut w, Key::S, ctrl());
    assert!(w.state().name_card_open());
    w.rest();
    let rows = |w: &Window| -> Vec<egui::Rect> {
        ["diacraft", "diacraft-template", "odg", "otg", "drawio", "drawio.svg", "drawio.png", "vsdx", "vsdm", "vssx", "vssm", "vstx", "vstm"]
            .iter()
            .map(|kind| w.state().element(&format!("name_card.kind.{kind}")).unwrap_or_else(|| panic!("the card lists {kind}")).rect)
            .collect()
    };
    let before = rows(&w);
    // A list taller than its room would move under the wheel.
    w.input_mut().events.push(Event::PointerMoved(before[5].center()));
    w.step();
    w.input_mut().events.push(Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, -200.0),
        phase: egui::TouchPhase::Move,
        modifiers: Modifiers::NONE,
        source: egui::MouseWheelSource::Unknown,
    });
    // The wheel is smoothed over a few frames.
    for _ in 0..30 {
        w.step();
    }
    assert_eq!(rows(&w), before, "every kind is on show, so the list does not scroll");
}

#[test]
fn the_name_card_is_cancelled_with_escape_and_a_name_can_be_typed() {
    let _memory = Memory::on();
    let page = Page::new();
    let mut w = window_with(&page);
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    key(&mut w, Key::S, ctrl());
    assert!(w.state().name_card_open());
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(!w.state().name_card_open() && page.delivered().is_empty());
    assert!(w.state().session().path().is_none(), "nothing was saved");

    key(&mut w, Key::S, ctrl());
    let field = w.state().element("name_card.name").unwrap().rect.center();
    click(&mut w, field);
    w.input_mut().events.push(Event::Key { key: Key::A, physical_key: None, pressed: true, repeat: false, modifiers: ctrl() });
    w.step();
    w.input_mut().events.push(Event::Text("My plan".to_owned()));
    w.step();
    press(&mut w, "name_card.save");
    w.rest();
    // A name with no type has the kind that was chosen: the drawing's own, `.diacraft`.
    assert_eq!(page.delivered_names(), ["My plan.diacraft"]);
}

#[test]
fn a_page_with_a_dialog_of_its_own_is_asked_with_the_kinds_and_its_answer_names_the_file() {
    let _memory = Memory::on();
    let page = Page::naming();
    page.save_names.lock().unwrap().push_back(Some("chosen.odg".to_owned()));
    let mut w = window_with(&page);
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    key(&mut w, Key::S, ctrl());
    assert!(!w.state().name_card_open(), "the page asks, and the window has no card");
    let asked = page.asked.lock().unwrap().clone();
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].name, "Drawing1.diacraft");
    let kinds: Vec<&str> = asked[0].kinds.iter().map(|k| k.extension).collect();
    assert_eq!(kinds[0], "diacraft", "the drawing's own kind first");
    assert!(kinds.contains(&"vsdx") && kinds.contains(&"odg"), "{kinds:?}");
    assert_eq!(page.delivered_names(), ["chosen.odg"]);
    assert!(page.delivered()[0].1.starts_with(b"PK"), "an .odg is a package");

    // A person who closes the page's dialog saves nothing.
    page.save_names.lock().unwrap().push_back(None);
    key(&mut w, Key::S, ctrl_shift());
    assert_eq!(page.delivered_names(), ["chosen.odg"]);
}

#[test]
fn a_delivery_that_could_not_be_written_where_the_person_chose_is_said_and_the_file_is_downloaded() {
    let _memory = Memory::on();
    let page = Page::new();
    page.will_pick("plans.vsdx", fixture::two_pages_vsdx());
    let mut w = window_with(&page);
    open_dialog(&mut w);
    run_command(&mut w, "page.rename", json!({"id": 1, "name": "Renamed"}));
    *page.fail.lock().unwrap() = Some("the file is read-only".to_owned());
    key(&mut w, Key::S, ctrl());
    let said = w.state().notice().unwrap_or_default().to_owned();
    assert!(said.starts_with("Saved plans.vsdx. Your browser has downloaded the file."), "{said}");
    // The reason is too long for the status bar: it is said over the drawing.
    let words = w.state().open_error().unwrap_or_default().to_owned();
    assert_eq!(words, "The file could not be written where you chose (the file is read-only), so your browser downloaded it instead.");
    assert_eq!(page.delivered_names(), ["plans.vsdx"]);
}

#[test]
fn an_export_is_named_by_the_card_and_handed_over_as_the_kind_chosen() {
    let _memory = Memory::on();
    let page = Page::new();
    let mut w = window_with(&page);
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    run_command(&mut w, "window.backstage", json!({"page": "Home"}));
    press(&mut w, "backstage.Export");
    w.rest();
    assert!(w.state().name_card_open());
    for kind in ["png", "svg", "pdf"] {
        assert!(w.state().element(&format!("name_card.kind.{kind}")).is_some(), "{kind}");
    }
    assert!(w.state().element("name_card.kind.vsdx").is_none(), "a picture is no drawing file");
    press(&mut w, "name_card.kind.svg");
    w.rest();
    press(&mut w, "name_card.save");
    w.rest();
    assert_eq!(page.delivered_names(), ["Drawing1.svg"]);
    assert!(page.delivered()[0].1.starts_with(b"<?xml"));
    assert_eq!(w.state().notice(), Some("Exported Drawing1.svg. Your browser has downloaded the file."));
    assert!(!w.state().is_dirty() || w.state().session().path().is_none(), "an export is no save");
    assert!(w.state().session().path().is_none(), "and gives the drawing no file");

    // A PNG and a PDF, by the type of the name typed.
    for (kind, magic) in [("png", &b"\x89PNG"[..]), ("pdf", b"%PDF")] {
        run_command(&mut w, "window.backstage", json!({"page": "Home"}));
        press(&mut w, "backstage.Export");
        w.rest();
        press(&mut w, &format!("name_card.kind.{kind}"));
        w.rest();
        press(&mut w, "name_card.save");
        w.rest();
        let (name, bytes) = page.delivered().pop().unwrap();
        assert_eq!(name, format!("Drawing1.{kind}"));
        assert!(bytes.starts_with(magic), "{kind}");
    }
    assert_eq!(memfs::entries(), 0);
}

#[test]
fn what_would_be_printed_is_saved_as_a_pdf_and_handed_over() {
    let _memory = Memory::on();
    let page = Page::new();
    let mut w = window_with(&page);
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    run_command(&mut w, "window.backstage", json!({"page": "Print"}));
    w.rest();
    assert_eq!(w.state().window_state()["print"]["destination"], "pdf", "a window with no printer service offers the PDF");
    assert!(w.state().element("print.start").is_some_and(|e| e.enabled), "Save as PDF works where the page has a host");
    press(&mut w, "print.start");
    w.rest();
    assert!(w.state().name_card_open(), "the card names the PDF");
    assert!(w.state().element("name_card.name").is_some(), "the name is asked for, and the one kind needs no list");
    assert!(w.state().element("name_card.kind.pdf").is_none());
    press(&mut w, "name_card.save");
    w.rest();
    assert_eq!(page.delivered_names(), ["Drawing1.pdf"]);
    assert!(page.delivered()[0].1.starts_with(b"%PDF"));
    assert!(w.state().open_error().is_none(), "{:?}", w.state().open_error());
}

#[test]
fn a_file_dropped_on_the_page_opens_and_a_drawing_with_changes_is_asked_about_first() {
    let _memory = Memory::on();
    let page = Page::new();
    let mut w = window_with(&page);
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    assert!(w.state().is_dirty());
    page.drops.lock().unwrap().push(("dropped.vsdx".to_owned(), fixture::two_pages_vsdx()));
    w.step();
    w.rest();
    assert!(w.state().prompt_open(), "the drawing has changes: the question comes first");
    assert_eq!(memfs::entries(), 1, "the file waits in the store for the answer");
    press(&mut w, "prompt.dont_save");
    w.rest();
    assert!(w.state().open_error().is_none(), "{:?} / {:?} / {:?}", w.state().open_error(), w.state().notice(), w.state().opening_now());
    assert_eq!(page_names(&w), ["One", "Two"]);
    assert_eq!(w.state().window_title(), "dropped.vsdx - DiaCraft");
    assert_eq!(memfs::entries(), 0);

    // A drop while another is being read or a question is up is told, and let go.
    page.drops.lock().unwrap().push(("second.vsdx".to_owned(), fixture::two_pages_vsdx()));
    run_command(&mut w, "page.rename", json!({"id": 1, "name": "Changed"}));
    page.drops.lock().unwrap().push(("third.vsdx".to_owned(), fixture::two_pages_vsdx()));
    w.step();
    w.rest();
    assert!(w.state().prompt_open());
    let released_before = page.released.lock().unwrap().len();
    page.drops.lock().unwrap().push(("fourth.vsdx".to_owned(), fixture::two_pages_vsdx()));
    w.step();
    assert!(
        w.state().notice().is_some_and(|n| n.contains("was not opened: answer the question or wait for the file being read or saved")),
        "{:?}",
        w.state().notice()
    );
    assert!(page.released.lock().unwrap().len() > released_before, "the page lets go of the file that was not opened");
    press(&mut w, "prompt.cancel");
    w.rest();
    assert_eq!(page_names(&w), ["Changed", "Two"], "cancelling leaves the drawing as it was");
}

#[test]
fn every_file_of_a_drop_has_its_turn_and_the_drawings_open_one_after_another() {
    let _memory = Memory::on();
    let page = Page::new();
    let mut w = window_with(&page);
    page.drops.lock().unwrap().push(("a.vsdx".to_owned(), fixture::two_pages_vsdx()));
    page.drops.lock().unwrap().push(("b.vsdx".to_owned(), fixture::two_pages_vsdx()));
    // A file has each frame's turn: the first is opened by one frame and the second by a later one, and the view of each drawing settles after.
    for _ in 0..4 {
        w.step();
    }
    w.rest();
    assert_eq!(w.state().window_title(), "b.vsdx - DiaCraft", "both were opened, in turn");
    assert_eq!(memfs::entries(), 0, "the engine holds the bytes");
}

#[test]
fn a_stencil_is_kept_in_memory_while_it_is_open_and_opens_again_in_the_next_drawing() {
    let _memory = Memory::on();
    let page = Page::new();
    let stencil = engine_file("shapes.vssx", &[]);
    page.will_pick("shapes.vssx", stencil);
    let mut w = window_with(&page);
    run_command(&mut w, "shapes.openStencil", json!({}));
    w.rest();
    assert_eq!(*page.wants.lock().unwrap(), [Want::Stencil]);
    let ids: Vec<String> = w.state().session().stencils().iter().map(|s| s.id().to_owned()).collect();
    assert!(ids.iter().any(|id| id.starts_with("file-")), "the stencil file is open: {ids:?}");
    assert_eq!(memfs::entries(), 1, "a stencil that is open stays in the store, read by copy");
    // Another drawing is read in a session of its own, and the stencil is opened again in it from the store.
    page.will_pick("other.vsdx", fixture::two_pages_vsdx());
    open_dialog(&mut w);
    assert!(w.state().open_error().is_none(), "{:?}", w.state().open_error());
    assert!(w.state().session().stencils().iter().any(|s| s.id().starts_with("file-")), "the stencil is still open in the new drawing's session");
    assert_eq!(memfs::entries(), 1, "and still held");
    // Closing it lets go of the file.
    let id = w.state().session().stencils().iter().map(|s| s.id().to_owned()).find(|id| id.starts_with("file-")).expect("the stencil file is open");
    run_command(&mut w, "stencil.close", json!({ "id": id }));
    assert_eq!(memfs::entries(), 0, "closed: let go");
}

#[test]
fn a_picture_is_chosen_through_the_page_and_inserted() {
    let _memory = Memory::on();
    let page = Page::new();
    let mut w = window_with(&page);
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    page.will_pick("pic.png", engine_png());
    let before = w.state().session().document().map(|d| d.pages.iter().map(|p| p.shapes.len()).sum::<usize>()).unwrap();
    run_command(&mut w, "window.insertPicture", json!({}));
    w.rest();
    assert_eq!(*page.wants.lock().unwrap(), [Want::Picture]);
    let after = w.state().session().document().map(|d| d.pages.iter().map(|p| p.shapes.len()).sum::<usize>()).unwrap();
    assert_eq!(after, before + 1, "the picture is a shape of the page");
    assert_eq!(memfs::entries(), 0);
}

/// A diagram the person chooses in the browser's chooser, or drops on the page, opens as an import (the browser's Open takes `.drawio` and `.dio`, and a drop takes a file of any
/// name): a new drawing named by the stem and clean, the card of the engine's words over it, nothing left in the store, and Save asking the page for `<stem>.drawio`, the diagram type first,
/// with no folder (a browser has none to start in).
#[test]
fn a_diagram_chosen_or_dropped_on_the_page_opens_as_an_import_and_save_names_the_diagram_first() {
    let _memory = Memory::on();
    let page = Page::naming();
    let mut w = window_with(&page);
    page.will_pick("flow.drawio", crate::drawio_window::flow());
    open_dialog(&mut w);
    assert_eq!(*page.wants.lock().unwrap(), [Want::Drawing]);
    assert!(w.state().open_error().is_none(), "{:?}", w.state().open_error());
    assert_eq!(w.state().window_title(), "flow - DiaCraft");
    assert!(!w.state().is_dirty());
    let card = w.state().import_note().map(<[String]>::to_vec).expect("the card is shown");
    assert!(card[0].starts_with("flow.drawio was opened as a new drawing."), "{card:?}");
    assert!(card.len() > 1, "and says what changed: {card:?}");
    assert_eq!(memfs::entries(), 0, "the page's copy of the file is let go: the engine has the drawing");
    // Save asks the page for a name: the stem, the diagram type first, and no folder. The person picks `.diacraft` here.
    page.save_names.lock().unwrap().push_back(Some("flow.diacraft".to_owned()));
    key(&mut w, Key::S, ctrl());
    let asked = page.asked.lock().unwrap().clone();
    assert_eq!(asked.len(), 1, "Save asked the page: the drawing has no file");
    assert_eq!(asked[0].name, "flow.drawio");
    assert_eq!(asked[0].kinds.first().map(|k| k.extension), Some("drawio"));
    assert_eq!(asked[0].directory, None, "a browser has no folder to start in");
    assert_eq!(page.delivered_names(), ["flow.diacraft"], "the file the person named is handed over, and the diagram is not");
    // A `.dio` dropped on the page opens too, and its card replaces the last: one card at a time.
    page.drops.lock().unwrap().push(("dropped.dio".to_owned(), crate::drawio_window::flow()));
    w.step();
    w.rest();
    if w.state().prompt_open() {
        press(&mut w, "prompt.dont_save");
        w.rest();
    }
    assert!(w.state().open_error().is_none(), "{:?}", w.state().open_error());
    assert_eq!(w.state().window_title(), "dropped - DiaCraft");
    assert!(w.state().import_note().is_some_and(|c| c[0].starts_with("dropped.dio was opened as a new drawing.")));
    assert_eq!(memfs::entries(), 0);
}

#[test]
fn scenejson_file_host_drop_handoff_preserves_state() {
    use diacraft_testkit::scenejson::{encoded, rect};
    let _memory = Memory::on();
    let page = Page::new();
    page.drops.lock().unwrap().push(("scene.json".to_owned(), encoded(&[rect("a", 0., 0., 96., 48.)])));
    let mut w = window_with(&page);
    w.rest();
    assert!(w.state().open_error().is_none(), "{:?}", w.state().open_error());
    assert_eq!(w.state().session().document().unwrap().title.as_ref(), "scene");
    assert!(w.state().session().source().is_none());
    assert!(w.state().import_note().is_some());
    assert!(!w.state().is_dirty());
    assert_eq!(memfs::entries(), 0);
    let before = w.state().session().document().cloned();
    page.drops.lock().unwrap().push(("broken.json".to_owned(), br#"{"type":"excalidraw","version":2,"elements":5}"#.to_vec()));
    w.rest();
    assert!(w.state().open_error().is_some());
    assert_eq!(w.state().session().document(), before.as_ref());
    assert_eq!(memfs::entries(), 0);
}
