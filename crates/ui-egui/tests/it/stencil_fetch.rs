//! The window's stencil files in the browser (of the stencils-on-demand design): a stencil outside the basic set is a file the page
//! fetches. The engine's store answers `not_loaded` to a command that needs one that has not come; the window keeps the command, says "Loading ..." in the status bar and runs it again when the stencil
//! is ready, and the Shapes window shows a stencil on its way as its title with "Loading…" where its shapes will be, and one that failed as a sentence with Try Again and Close.
//!
//! The tests give the window a host of their own (`Fake`), which answers when the test says, and the engine the provider of a browser (`Provider::fetched()`), so nothing here needs a display or a
//! network. Driven frame by frame with kittest.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use diacraft_engine::stencil::store::{self, LoadState, Provider, Want, Why, with_provider};
use diacraft_engine::{EngineError, Session};
use diacraft_ui_egui::{DiacraftApp, StencilFetch, StencilHost};
use egui::Context;
use egui_kittest::kittest::Queryable;
use serde_json::json;

use crate::support::{Rest, Window, window};

/// A host that answers what the test put in it, and records what the window asked for and what it let go of. As the page's host does, it forgets an answer the window has taken.
#[derive(Default)]
pub(crate) struct Fake {
    answers: Mutex<HashMap<String, StencilFetch>>,
    wanted: Mutex<Vec<String>>,
    released: Mutex<Vec<String>>,
}

impl Fake {
    pub(crate) fn answer(&self, id: &str, fetch: StencilFetch) {
        self.answers.lock().unwrap().insert(id.to_owned(), fetch);
    }

    pub(crate) fn wanted(&self, id: &str) -> usize {
        self.wanted.lock().unwrap().iter().filter(|w| *w == id).count()
    }

    fn released(&self, id: &str) -> usize {
        self.released.lock().unwrap().iter().filter(|w| *w == id).count()
    }

    pub(crate) fn asked_for(&self) -> Vec<String> {
        self.wanted.lock().unwrap().clone()
    }
}

impl StencilHost for Fake {
    fn want(&self, _ctx: &Context, file: &Want) {
        self.wanted.lock().unwrap().push(file.id.to_owned());
    }

    fn state(&self, id: &str) -> StencilFetch {
        self.answers.lock().unwrap().get(id).cloned().unwrap_or(StencilFetch::Waiting)
    }

    fn release(&self, id: &str) {
        self.released.lock().unwrap().push(id.to_owned());
        self.answers.lock().unwrap().remove(id);
    }
}

/// The file of the stencil `id`, as the page would hand it over.
pub(crate) fn file(id: &str) -> StencilFetch {
    StencilFetch::Ready(Arc::from(diacraft_engine::stencil::files::build(id).expect("the generator makes the file").bytes))
}

/// Runs `body` as the browser's page runs: the engine reads no file itself, and the page's files come through the host.
pub(crate) fn in_the_browser<R>(body: impl FnOnce() -> R) -> R {
    with_provider(&Provider::fetched(), body)
}

/// A blank drawing in a window of `size` that has the page's stencil host: Basic Shapes open, nothing else.
pub(crate) fn browser_window(host: &Arc<Fake>, size: [f32; 2]) -> Window {
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    window(DiacraftApp::new(session, None).with_stencil_host(host.clone()), size)
}

pub(crate) fn first_page(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().id
}

pub(crate) fn shapes_on_page(w: &Window) -> usize {
    let page = first_page(w);
    w.state().session().document().unwrap().page(page).unwrap().shapes.len()
}

/// Opens the built-in stencil `id` as More Shapes does, and shows it.
fn open_and_show(w: &mut Window, id: &str) {
    w.state_mut().execute("stencil.open", &json!({ "id": id })).unwrap();
    assert!(w.state_mut().show_stencil(id));
    w.rest();
}

fn drop_params(w: &Window, master: &str) -> serde_json::Value {
    json!({ "page": first_page(w), "master": master, "x": 4.0, "y": 4.0 })
}

/// The titles of the stencils the Shapes window lists.
fn titles(w: &mut Window) -> Vec<String> {
    w.state_mut().stencil_list().iter().map(|s| s.name.clone()).collect()
}

pub(crate) fn has_tile(w: &Window) -> bool {
    w.state().elements().iter().any(|e| e.name.starts_with("shapes.tile"))
}

const ARROWS_404: &str = "Arrow Shapes could not be loaded: the server answered 404.";

// ----------------------------------------------------------------------------------------------------------------------------- the Shapes window

/// A: the stencil's title is in the window at once, with "Loading…" where its shapes will be, and no tile to drag; the file is asked for once; when it is here the tiles are.
#[test]
fn a_stencil_that_is_on_its_way_shows_its_title_and_loading_and_then_its_tiles() {
    in_the_browser(|| {
        let host = Arc::new(Fake::default());
        let mut w = browser_window(&host, [1280.0, 800.0]);
        open_and_show(&mut w, "arrows");
        assert!(w.state().element("shapes.loading").is_some(), "the gallery says it is loading");
        w.get_by_label("Loading…");
        assert!(!has_tile(&w), "there is no tile to drag");
        assert!(titles(&mut w).iter().any(|t| t == "Arrow Shapes"), "the title is there at once: {:?}", titles(&mut w));
        for _ in 0..5 {
            w.step();
        }
        assert_eq!(host.wanted("arrows"), 1, "the file is asked for once, however many frames the window draws");
        assert_eq!(store::load_state("arrows"), LoadState::Loading);
        // The page hands it over.
        host.answer("arrows", file("arrows"));
        w.rest();
        assert_eq!(store::load_state("arrows"), LoadState::Ready);
        assert!(w.state().element("shapes.loading").is_none(), "the wait is over");
        assert!(has_tile(&w), "the tiles are there");
        assert_eq!(host.released("arrows"), 1, "the host was told it may let the bytes go");
        assert_eq!(w.state().ui_panics(), 0);
    });
}

/// (a): a file that could not be had keeps the title, with one sentence and Try Again; Try Again asks for it once more, and when it comes the tiles are there.
#[test]
fn a_stencil_that_failed_says_why_in_one_sentence_and_try_again_gets_it() {
    in_the_browser(|| {
        let host = Arc::new(Fake::default());
        let mut w = browser_window(&host, [1280.0, 800.0]);
        open_and_show(&mut w, "arrows");
        host.answer("arrows", StencilFetch::Failed(Why::Server(404)));
        w.rest();
        w.get_by_label(ARROWS_404);
        assert!(
            w.state().element("shapes.failed").is_some()
                && w.state().element("shapes.tryAgain").is_some()
                && w.state().element("shapes.failedClose").is_some()
        );
        assert!(w.state().element("shapes.loading").is_none() && !has_tile(&w));
        assert!(titles(&mut w).iter().any(|t| t == "Arrow Shapes"), "the title stays");
        assert_eq!(host.wanted("arrows"), 1, "a stencil that failed is not asked for again by itself");
        for _ in 0..5 {
            w.step();
        }
        assert_eq!(host.wanted("arrows"), 1);
        // Try Again.
        w.get_by_label("Try Again").click();
        w.rest();
        assert_eq!(host.wanted("arrows"), 2, "it was asked for once more");
        assert!(w.state().element("shapes.loading").is_some(), "and the gallery is loading again");
        host.answer("arrows", file("arrows"));
        w.rest();
        assert!(has_tile(&w) && w.state().element("shapes.failed").is_none());
    });
}

/// Close removes a stencil that failed.
#[test]
fn close_takes_away_a_stencil_that_failed() {
    in_the_browser(|| {
        let host = Arc::new(Fake::default());
        let mut w = browser_window(&host, [1280.0, 800.0]);
        open_and_show(&mut w, "arrows");
        host.answer("arrows", StencilFetch::Failed(Why::Server(404)));
        w.rest();
        w.get_by_label("Close Arrow Shapes").click();
        w.rest();
        assert!(!titles(&mut w).iter().any(|t| t == "Arrow Shapes"), "the stencil is closed: {:?}", titles(&mut w));
        assert!(w.state().element("shapes.failed").is_none());
    });
}

/// Slow network: the page never answers. The window stays usable, the other stencils work, and the wait shows for as long as it lasts.
#[test]
fn a_network_that_never_answers_leaves_the_window_usable() {
    in_the_browser(|| {
        let host = Arc::new(Fake::default());
        let mut w = browser_window(&host, [1280.0, 800.0]);
        open_and_show(&mut w, "arrows");
        w.advance(std::time::Duration::from_secs(600));
        w.rest();
        assert!(w.state().element("shapes.loading").is_some(), "still waiting");
        // The basic set works: a drop, and the other stencil's tiles.
        let before = shapes_on_page(&w);
        let params = drop_params(&w, "rectangle");
        w.state_mut().execute("shape.drop", &params).unwrap();
        assert_eq!(shapes_on_page(&w), before + 1);
        assert!(w.state_mut().show_stencil("basic"));
        w.rest();
        assert!(has_tile(&w), "Basic Shapes has its tiles");
        assert_eq!(w.state().ui_panics(), 0);
    });
}

/// Offline: the page says the network is not reachable. The words are shown, and the basic set and the drawing still work.
#[test]
fn offline_the_words_are_shown_and_the_basic_set_and_the_drawing_still_work() {
    in_the_browser(|| {
        let host = Arc::new(Fake::default());
        let mut w = browser_window(&host, [1280.0, 800.0]);
        open_and_show(&mut w, "arrows");
        host.answer("arrows", StencilFetch::Failed(Why::Network));
        w.rest();
        w.get_by_label("Arrow Shapes could not be loaded: the network is not reachable. Check the connection and try again.");
        let params = drop_params(&w, "process");
        w.state_mut().execute("shape.drop", &params).unwrap();
        assert!(w.state_mut().show_stencil("basic"));
        w.rest();
        assert!(has_tile(&w));
    });
}

/// A file that is not the one this build was made with (the host hands over other bytes) is the same failure, in words, and the bytes are dropped.
#[test]
fn a_file_of_another_version_is_a_failure_in_words() {
    in_the_browser(|| {
        let host = Arc::new(Fake::default());
        let mut w = browser_window(&host, [1280.0, 800.0]);
        open_and_show(&mut w, "arrows");
        host.answer("arrows", StencilFetch::Ready(Arc::from(&b"not a stencil file"[..])));
        w.rest();
        w.get_by_label(
            "Arrow Shapes could not be opened: its file is from another version of DiaCraft, or damaged. Reload the page to update DiaCraft.",
        );
        assert!(!has_tile(&w));
        assert_eq!(host.released("arrows"), 1);
    });
}

/// The search results show their masters' names at once, and their pictures when the stencils' files arrive.
#[test]
fn search_results_show_names_at_once_and_pictures_when_they_arrive() {
    in_the_browser(|| {
        let host = Arc::new(Fake::default());
        let mut w = browser_window(&host, [1280.0, 800.0]);
        w.state_mut().execute("shapes.search", &json!({ "text": "four way arrow" })).unwrap();
        w.rest();
        assert!(has_tile(&w), "the results have their tiles, with the names");
        assert_eq!(w.state().tile_art(None, "arrows.four-way"), None, "no picture yet");
        assert!(host.wanted("arrows") >= 1, "the stencil of a result in view is asked for: {:?}", host.asked_for());
        host.answer("arrows", file("arrows"));
        w.rest();
        assert_eq!(w.state().tile_art(None, "arrows.four-way"), Some("outline"), "the picture came with the file");
    });
}

/// A shape of a stencil that is not loaded is found by its own search words through the stencil index, which asks for no file to search (public issue #40:
/// Plumbing's Pump is a `circulator`). It shows its name at once, and the file is asked for as its tile comes into view.
#[test]
fn a_shape_of_a_stencil_that_is_not_loaded_is_found_by_its_own_words() {
    in_the_browser(|| {
        let host = Arc::new(Fake::default());
        let mut w = browser_window(&host, [1280.0, 800.0]);
        w.state_mut().execute("shapes.search", &json!({ "text": "circulator" })).unwrap();
        w.rest();
        assert!(w.state().element("shapes.tile.Pump").is_some(), "the shape is listed, with its name");
        assert_eq!(w.state().tile_art(None, "plumbing.pump"), None, "no picture yet");
        assert!(host.wanted("plumbing") >= 1, "the stencil of the shape in view is asked for: {:?}", host.asked_for());
        host.answer("plumbing", file("plumbing"));
        w.rest();
        assert!(w.state().tile_art(None, "plumbing.pump").is_some(), "the picture came with the file");
    });
}

/// A shape of a bundled stencil that is closed is found without its file, shows its name at once and asks for the file as its tile comes into view; a drop before the file comes
/// waits, and is made when it does. The stencil is not opened.
#[test]
fn a_shape_of_a_closed_bundled_stencil_is_found_before_its_file_and_drops_when_it_comes() {
    in_the_browser(|| {
        let host = Arc::new(Fake::default());
        let mut w = browser_window(&host, [1280.0, 800.0]);
        w.state_mut().execute("shapes.search", &json!({ "text": "borage" })).unwrap();
        w.rest();
        assert!(w.state().element("shapes.tile.Borage").is_some(), "the shape is listed, with its name");
        assert!(host.wanted("crops-flowers") >= 1, "the file of the shape in view is asked for: {:?}", host.asked_for());
        let master = {
            let found = w.state_mut().execute("stencil.search", &json!({ "text": "borage" })).unwrap();
            found["results"][0]["masters"][0]["id"].as_str().unwrap().to_owned()
        };
        assert_eq!(w.state().tile_art(Some("crops-flowers"), &master), None, "no picture yet");
        let before = shapes_on_page(&w);
        let params = json!({ "page": first_page(&w), "stencil": "crops-flowers", "master": master, "x": 4.0, "y": 4.0 });
        let error = w.state_mut().execute("shape.drop", &params).unwrap_err();
        assert!(matches!(&error, EngineError::NotLoaded { stencil, .. } if stencil == "crops-flowers"), "{error:?}");
        assert_eq!(shapes_on_page(&w), before, "nothing was changed");
        assert_eq!(w.state().notice(), Some("Loading Flowers…"));
        host.answer("crops-flowers", file("crops-flowers"));
        w.rest();
        assert_eq!(shapes_on_page(&w), before + 1, "the drop was made when the file came");
        assert_eq!(w.state().tile_art(Some("crops-flowers"), &master), Some("icon"), "the picture came with the file");
        assert!(w.state().session().stencils().bundled_open("crops-flowers").is_none(), "no stencil was opened");
        assert_eq!(w.state().ui_panics(), 0);
    });
}

// ------------------------------------------------------------------------------------------------------------------------------ a command that waits

/// A drop from a tile of a stencil that is not loaded (a search result, the Quick Shapes) answers `not_loaded`, changes nothing and says "Loading Arrow Shapes…" in the status
/// bar; when the file is here the window runs it again and the shape is on the page.
#[test]
fn a_drop_that_needs_a_file_waits_and_is_made_when_it_comes() {
    in_the_browser(|| {
        let host = Arc::new(Fake::default());
        let mut w = browser_window(&host, [1280.0, 800.0]);
        let before = shapes_on_page(&w);
        let params = drop_params(&w, "arrows.simple");
        let error = w.state_mut().execute("shape.drop", &params).unwrap_err();
        assert!(matches!(&error, EngineError::NotLoaded { stencil, .. } if stencil == "arrows"), "{error:?}");
        assert_eq!(shapes_on_page(&w), before, "nothing was changed");
        assert_eq!(w.state().notice(), Some("Loading Arrow Shapes…"));
        assert!(w.state().is_waiting_for_a_stencil());
        w.rest();
        assert_eq!(host.wanted("arrows"), 1);
        assert_eq!(shapes_on_page(&w), before, "still waiting");
        assert_eq!(w.state().notice(), Some("Loading Arrow Shapes…"), "the status bar says so for as long as it lasts");
        host.answer("arrows", file("arrows"));
        w.rest();
        assert_eq!(shapes_on_page(&w), before + 1, "the drop was made when the file came");
        assert!(!w.state().is_waiting_for_a_stencil());
        assert_ne!(w.state().notice(), Some("Loading Arrow Shapes…"), "the words are gone");
    });
}

/// Change Shape waits the same way, and runs again as the window ran it: the shape on the page changes.
#[test]
fn change_shape_waits_for_its_file_and_then_changes_the_shape() {
    in_the_browser(|| {
        let host = Arc::new(Fake::default());
        let mut w = browser_window(&host, [1280.0, 800.0]);
        let params = drop_params(&w, "rectangle");
        let made = w.state_mut().execute("shape.drop", &params).unwrap()["id"].as_u64().unwrap();
        w.state_mut().execute("edit.select", &json!({ "ids": [made] })).unwrap();
        let error = w.state_mut().execute("arrange.changeShape", &json!({ "master": "arrows.four-way" })).unwrap_err();
        assert!(matches!(error, EngineError::NotLoaded { .. }), "{error:?}");
        assert_eq!(w.state().notice(), Some("Loading Arrow Shapes…"));
        host.answer("arrows", file("arrows"));
        w.rest();
        let doc = w.state().session().document().unwrap();
        let masters: Vec<_> = doc.masters.iter().filter_map(|m| m.name_u.clone()).collect();
        assert!(masters.iter().any(|name| name.contains("Four")), "the shape changed to the new master: {masters:?}");
        assert_eq!(shapes_on_page(&w), 1, "one shape, changed and not added");
    });
}

/// If the stencil fails, the status bar gives the failure and nothing changes.
#[test]
fn a_command_whose_stencil_failed_says_why_and_changes_nothing() {
    in_the_browser(|| {
        let host = Arc::new(Fake::default());
        let mut w = browser_window(&host, [1280.0, 800.0]);
        let before = shapes_on_page(&w);
        let params = drop_params(&w, "arrows.simple");
        assert!(w.state_mut().execute("shape.drop", &params).is_err());
        host.answer("arrows", StencilFetch::Failed(Why::Server(404)));
        w.rest();
        assert_eq!(w.state().notice(), Some(ARROWS_404));
        assert_eq!(shapes_on_page(&w), before);
        assert!(!w.state().is_waiting_for_a_stencil());
        // The next command that needs it asks once more, and this time it comes.
        assert!(w.state_mut().execute("shape.drop", &params).is_err());
        assert_eq!(w.state().notice(), Some("Loading Arrow Shapes…"));
        host.answer("arrows", file("arrows"));
        w.rest();
        assert_eq!(shapes_on_page(&w), before + 1);
        assert_eq!(host.wanted("arrows"), 2);
    });
}

/// A command that waited is not run on a drawing that changed meanwhile: the person did something else, and the late drop would be a surprise.
#[test]
fn a_waiting_command_is_dropped_when_the_drawing_changed_meanwhile() {
    in_the_browser(|| {
        let host = Arc::new(Fake::default());
        let mut w = browser_window(&host, [1280.0, 800.0]);
        let params = drop_params(&w, "arrows.simple");
        assert!(w.state_mut().execute("shape.drop", &params).is_err());
        let other = drop_params(&w, "rectangle");
        w.state_mut().execute("shape.drop", &other).unwrap();
        let before = shapes_on_page(&w);
        host.answer("arrows", file("arrows"));
        w.rest();
        assert_eq!(shapes_on_page(&w), before, "the waiting drop was not made");
        assert!(!w.state().is_waiting_for_a_stencil());
        assert_ne!(w.state().notice(), Some("Loading Arrow Shapes…"));
        assert_eq!(store::load_state("arrows"), LoadState::Ready, "the file is kept for the next command");
    });
}

/// A window with no host (the desktop, which reads the files itself) never waits: the command that needs a file has it, and the Shapes window has its tiles at once.
#[test]
fn a_window_that_reads_the_files_itself_never_waits() {
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let mut w = window(DiacraftApp::new(session, None), [1280.0, 800.0]);
    w.state_mut().execute("stencil.open", &json!({ "id": "arrows" })).unwrap();
    assert!(w.state_mut().show_stencil("arrows"));
    w.rest();
    assert!(has_tile(&w) && w.state().element("shapes.loading").is_none());
    let params = drop_params(&w, "arrows.simple");
    w.state_mut().execute("shape.drop", &params).unwrap();
    assert!(!w.state().has_stencil_host() && !w.state().is_waiting_for_a_stencil());
}

// ------------------------------------------------------------------------------------------------------------------------- pictures (not tests)

/// Pictures of the Shapes window while a stencil is on its way, after it failed, and when it came, in each theme, written to the folder `STENCIL_FETCH_DUMP` names. Not a test of anything.
#[test]
#[ignore = "writes pictures of the loading and failed looks to STENCIL_FETCH_DUMP, for a person to look at"]
fn a_look_at_the_loading_and_failed_stencil() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("STENCIL_FETCH_DUMP").expect("STENCIL_FETCH_DUMP names the folder to write to"));
    // The engine's provider is made again for each theme: a stencil that came in the first is not on its way in the second.
    for theme in ["light", "dark"] {
        in_the_browser(|| {
            let host = Arc::new(Fake::default());
            let textures = Textures::default();
            let mut session = Session::new();
            session.execute("file.new", &json!({})).unwrap();
            let app = DiacraftApp::new(session, None)
                .with_stencil_host(host.clone())
                .with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
            let mut w: Window = egui_kittest::Harness::builder()
                .with_size([1280.0, 800.0])
                .with_pixels_per_point(1.0)
                .with_step_dt(1.0 / 60.0)
                .renderer(textures.clone())
                .build_eframe(|_| app.with_clock(diacraft_ui_egui::clock::Clock::manual()));
            w.rest();
            crate::support::run_command(&mut w, "window.theme", json!({ "theme": theme }));
            open_and_show(&mut w, "arrows");
            save_png(&dir.join(format!("{theme}-loading.png")), paint(&w, &textures));
            host.answer("arrows", StencilFetch::Failed(Why::Server(404)));
            w.rest();
            save_png(&dir.join(format!("{theme}-failed.png")), paint(&w, &textures));
            // A command that waits says so in the status bar.
            let params = drop_params(&w, "arrows.simple");
            assert!(w.state_mut().execute("shape.drop", &params).is_err());
            w.rest_holding();
            save_png(&dir.join(format!("{theme}-waiting-command.png")), paint(&w, &textures));
            host.answer("arrows", file("arrows"));
            w.rest();
            save_png(&dir.join(format!("{theme}-ready.png")), paint(&w, &textures));
        });
    }
}
