//! What the browser's window does with the stencil files in the cases that came after a change and .9 (of the
//! stencils-on-demand design):
//!
//! * a drawing that lists a bundled stencil (the crops, the electrical clip art) opens with it in the Shapes window once its file comes, and the open's "not loaded yet" note goes;
//! * a bundled stencil shows its title at once with "Loading…", and its failure there with Try Again and Close;
//! * Finish in the template setup waits for the files its drawing needs, with the card and Cancel;
//! * a drop that waited opens its dialog and keeps its outline, as one that did not wait;
//! * the preview of a tile dragged before its file came is worked out again when it comes.
//!
//! The tests give the window a host of their own, as `stencil_fetch.rs` does, and the engine the provider of a browser.

use std::sync::Arc;

use diacraft_engine::stencil::store::{self, Why};
use diacraft_engine::{Session, template};
use diacraft_ui_egui::{DiacraftApp, FileHost, StencilFetch};
use egui_kittest::kittest::Queryable;
use serde_json::json;

use crate::editing::at;
use crate::file_host::{Memory, Page};
use crate::stencil_fetch::{Fake, browser_window, file, first_page, has_tile, in_the_browser, shapes_on_page};
use crate::stencil_wait::{Folder, card_says, frames};
use crate::support::{Rest, Window, button, click, move_to, press, run_command, window};

/// A bundled stencil of the program: its file is read whole when it is opened, and the index has no master of it.
const FLOWERS: &str = "crops-flowers";
const VEGETABLES: &str = "crops-vegetables";
/// A stencil whose breaker asks for its circuit when a person drops it.
const PANEL: &str = "residential-equipment";
const BREAKER: &str = "residential-equipment.breaker";
const SETUP: &str = "organization_chart_wizard";

/// The titles of the stencils the Shapes window lists.
fn titles(w: &mut Window) -> Vec<String> {
    w.state_mut().stencil_list().iter().map(|s| s.name.clone()).collect()
}

/// Whether something on the screen says `words` (a failure is said in the Shapes window, and in the status bar for a command that waited).
fn says(w: &Window, words: &str) -> bool {
    w.query_all_by_label(words).next().is_some()
}

/// The open's notes that say a stencil is not loaded yet.
fn not_loaded_notes(w: &Window) -> Vec<String> {
    w.state().open_notes().into_iter().filter(|note| note.contains("not loaded yet")).collect()
}

// ----------------------------------------------------------------------------------------------------------------------------- a bundled stencil

/// A drawing a desktop program saved with the bundled stencils `ids` open, in `folder`.
fn drawing_with(folder: &Folder, ids: &[&str]) -> String {
    let mut s = Session::new();
    s.execute("file.new", &json!({ "units": "us" })).unwrap();
    for id in ids {
        s.execute("stencil.open", &json!({ "id": id })).unwrap();
    }
    let path = folder.path("bundled.diacraft");
    s.execute("file.save_as", &json!({ "path": path })).unwrap();
    path
}

#[test]
fn a_drawing_that_lists_a_bundled_stencil_opens_it_once_its_file_comes_and_takes_back_its_note() {
    let folder = Folder::new("polish-open");
    let path = drawing_with(&folder, &[FLOWERS]);
    in_the_browser(|| {
        let host = Arc::new(Fake::default());
        let mut w = browser_window(&host, [1280.0, 800.0]);
        w.state_mut().execute("file.open", &json!({ "path": path })).unwrap();
        w.rest();
        assert_eq!(not_loaded_notes(&w).len(), 1, "{:?}", w.state().open_notes());
        assert!(titles(&mut w).iter().any(|t| t == "Flowers"), "its title is there at once: {:?}", titles(&mut w));
        assert!(w.state_mut().show_stencil(FLOWERS));
        w.rest();
        w.get_by_label("Loading…");
        assert!(!has_tile(&w), "there is no tile to drag yet");
        assert_eq!(host.wanted(FLOWERS), 1, "{:?}", host.asked_for());
        host.answer(FLOWERS, file(FLOWERS));
        w.rest();
        assert!(w.state().session().stencils().bundled_open(FLOWERS).is_some(), "the stencil is open");
        assert_eq!(w.state_mut().current_stencil().as_deref(), Some(FLOWERS), "and still the one shown");
        assert!(has_tile(&w) && w.state().element("shapes.loading").is_none(), "its tiles are there");
        assert!(not_loaded_notes(&w).is_empty(), "the note is gone: {:?}", w.state().open_notes());
        assert_eq!(w.state().ui_panics(), 0);
    });
}

#[test]
fn a_bundled_stencil_a_person_opens_shows_its_title_and_loading_and_then_its_failure_with_try_again() {
    in_the_browser(|| {
        let host = Arc::new(Fake::default());
        let mut w = browser_window(&host, [1280.0, 800.0]);
        // As More Shapes opens it.
        assert!(w.state_mut().execute("stencil.open", &json!({ "id": FLOWERS })).is_err(), "its file has not come");
        w.rest();
        assert_eq!(w.state_mut().current_stencil().as_deref(), Some(FLOWERS), "it is shown at once: {:?}", titles(&mut w));
        w.get_by_label("Loading…");
        assert!(!has_tile(&w));
        host.answer(FLOWERS, StencilFetch::Failed(Why::Server(404)));
        w.rest();
        assert!(says(&w, "Flowers could not be loaded: the server answered 404."));
        assert!(w.state().element("shapes.failedClose").is_some(), "with Close");
        press(&mut w, "shapes.tryAgain");
        w.rest();
        assert_eq!(host.wanted(FLOWERS), 2, "Try Again asks once more");
        w.get_by_label("Loading…");
        host.answer(FLOWERS, file(FLOWERS));
        w.rest();
        assert!(has_tile(&w), "its tiles are there");
        assert_eq!(w.state_mut().current_stencil().as_deref(), Some(FLOWERS));
        assert_eq!(w.state().ui_panics(), 0);
    });
}

#[test]
fn closing_a_bundled_stencil_that_is_on_its_way_takes_it_away_for_good() {
    in_the_browser(|| {
        let host = Arc::new(Fake::default());
        let mut w = browser_window(&host, [1280.0, 800.0]);
        assert!(w.state_mut().execute("stencil.open", &json!({ "id": FLOWERS })).is_err());
        w.rest();
        run_command(&mut w, "shapes.closeStencil", json!({ "id": FLOWERS }));
        assert!(!titles(&mut w).iter().any(|t| t == "Flowers"), "{:?}", titles(&mut w));
        assert!(!w.state().is_waiting_for_a_stencil(), "nothing waits to open it again");
        host.answer(FLOWERS, file(FLOWERS));
        w.rest();
        assert!(w.state().session().stencils().bundled_open(FLOWERS).is_none(), "the file that comes opens nothing");
        assert!(!titles(&mut w).iter().any(|t| t == "Flowers"));
    });
}

#[test]
fn a_bundled_stencil_of_a_template_that_failed_shows_its_failure_in_the_shapes_window() {
    in_the_browser(|| {
        let host = Arc::new(Fake::default());
        let mut w = browser_window(&host, [1280.0, 800.0]);
        run_command(&mut w, "window.templateDetail", json!({ "template": "raised_bed_garden" }));
        press(&mut w, "backstage.detail.create");
        frames(&mut w, 2);
        host.answer("garden-planning", file("garden-planning"));
        host.answer(FLOWERS, file(FLOWERS));
        host.answer(VEGETABLES, StencilFetch::Failed(Why::Server(404)));
        frames(&mut w, 3);
        w.rest();
        assert!(w.state_mut().show_stencil(VEGETABLES), "its title is listed: {:?}", titles(&mut w));
        w.rest();
        assert!(says(&w, "Vegetables could not be loaded: the server answered 404."));
        press(&mut w, "shapes.tryAgain");
        w.rest();
        host.answer(VEGETABLES, file(VEGETABLES));
        w.rest();
        assert!(w.state().session().stencils().bundled_open(VEGETABLES).is_some() && has_tile(&w));
    });
}

// ----------------------------------------------------------------------------------------------------------------------------- the template setup

/// A window as the page's, with its file host (the setup's drawing is made on the page's thread) and its stencil host.
fn setup_window(host: &Arc<Fake>, page: &Arc<Page>) -> Window {
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let files: Arc<dyn FileHost> = Arc::clone(page) as Arc<dyn FileHost>;
    window(DiacraftApp::new(session, None).with_stencil_host(host.clone()).with_file_host(files), [1280.0, 900.0])
}

/// The organization chart setup with a table of two people chosen, on its last screen.
fn setup_with_a_table(w: &mut Window, page: &Page) {
    page.will_pick("team.csv", b"Identifier,Reports To,Name\nX,,Mina\nY,X,Lou".to_vec());
    run_command(w, "window.templateDetail", json!({ "template": SETUP }));
    press(w, "backstage.detail.create");
    w.rest();
    w.get_by_label("Browse…").click();
    w.rest();
    for _ in 0..3 {
        press(w, "wizard.finish");
        w.rest();
    }
}

/// Presses Finish and draws a few frames: a window that waits with the card never rests.
fn finish(w: &mut Window) {
    let at = w.state().element("wizard.finish").expect("the setup's Finish").rect.center();
    click(w, at);
    frames(w, 6);
}

fn setup_stencils(w: &Window) -> Vec<&'static str> {
    let units = diacraft_engine::stencil::Units::of_drawing(w.state().session().document());
    template::needs(SETUP, units)
}

fn connectors(w: &Window) -> usize {
    w.state().session().document().unwrap().page(first_page(w)).unwrap().connects.len()
}

#[test]
fn finish_in_the_template_setup_waits_for_its_stencils_with_the_card_and_then_makes_the_chart() {
    let _memory = Memory::on();
    in_the_browser(|| {
        let (host, page) = (Arc::new(Fake::default()), Page::new());
        let mut w = setup_window(&host, &page);
        setup_with_a_table(&mut w, &page);
        finish(&mut w);
        assert!(w.state().is_gathering_stencils(), "Finish waits");
        let name = template::find(SETUP).unwrap().name;
        let needed = setup_stencils(&w);
        assert!(needed.contains(&"orgchart"), "{needed:?}");
        let plural = if needed.len() == 1 { "" } else { "s" };
        card_says(&w, &format!("Loading {} stencil{plural} for {name}…", needed.len()));
        assert!(w.state().element("wizard.finish").is_none(), "the setup stands aside while it waits");
        assert!(w.state().element("loading.cancel").is_some());
        for id in &needed {
            host.answer(id, file(id));
        }
        frames(&mut w, 6);
        w.rest();
        assert!(!w.state().is_modal_open(), "no error and no second press");
        assert_eq!(connectors(&w), 2, "the chart of two people, one under the other");
        assert_eq!(w.state().ui_panics(), 0);
    });
}

#[test]
fn cancel_while_the_setup_waits_goes_back_to_the_setup_and_makes_nothing() {
    let _memory = Memory::on();
    in_the_browser(|| {
        let (host, page) = (Arc::new(Fake::default()), Page::new());
        let mut w = setup_window(&host, &page);
        let before = w.state().session().document().cloned();
        setup_with_a_table(&mut w, &page);
        finish(&mut w);
        press(&mut w, "loading.cancel");
        frames(&mut w, 3);
        w.rest();
        assert!(!w.state().is_gathering_stencils());
        assert!(w.state().element("wizard.finish").is_some(), "the setup is there again, with what was entered");
        for id in setup_stencils(&w) {
            host.answer(id, file(id));
        }
        w.rest();
        assert_eq!(w.state().session().document().cloned(), before, "a file that comes later makes nothing");
        finish(&mut w);
        w.rest();
        assert_eq!(connectors(&w), 2, "Finish again makes it, with the files here");
    });
}

#[test]
fn a_setup_whose_stencil_cannot_be_loaded_says_why_in_the_setup() {
    let _memory = Memory::on();
    in_the_browser(|| {
        let (host, page) = (Arc::new(Fake::default()), Page::new());
        let mut w = setup_window(&host, &page);
        let before = w.state().session().document().cloned();
        setup_with_a_table(&mut w, &page);
        finish(&mut w);
        for id in setup_stencils(&w) {
            host.answer(id, StencilFetch::Failed(Why::Server(404)));
        }
        frames(&mut w, 6);
        w.rest();
        assert!(!w.state().is_gathering_stencils(), "it does not wait for ever");
        let words = format!("{} could not be loaded: the server answered 404.", store::title_of("orgchart"));
        assert!(says(&w, &words), "the setup says why");
        assert!(w.state().element("wizard.finish").is_some());
        assert_eq!(w.state().session().document().cloned(), before);
    });
}

// ----------------------------------------------------------------------------------------------------------------------------- a drop that waited

/// Searches for `text` and drags the tile `name` of the results onto the page at (x, y), without letting go. → where the pointer is.
fn drag_result_over(w: &mut Window, text: &str, name: &str, to: (f64, f64)) -> egui::Pos2 {
    run_command(w, "shapes.search", json!({ "text": text }));
    let tile = format!("shapes.tile.{name}");
    let from = w.state().element(&tile).unwrap_or_else(|| panic!("no tile {name}")).rect.center();
    let to = at(w, to.0, to.1);
    for _ in 0..3 {
        move_to(w, from);
    }
    button(w, from, true);
    for step in 1..=5 {
        move_to(w, from + (to - from) * (step as f32 / 5.0));
    }
    move_to(w, to);
    to
}

#[test]
fn a_drop_that_waited_for_its_file_keeps_its_outline_and_opens_its_dialog() {
    in_the_browser(|| {
        let host = Arc::new(Fake::default());
        let mut w = browser_window(&host, [1280.0, 900.0]);
        let to = drag_result_over(&mut w, "single-pole breaker", "Single-Pole Breaker", (4.0, 5.0));
        button(&mut w, to, false);
        w.rest();
        assert_eq!(shapes_on_page(&w), 0, "the drop waits for its file");
        assert!(w.state().is_waiting_for_a_stencil());
        host.answer(PANEL, file(PANEL));
        w.step();
        assert_eq!(shapes_on_page(&w), 1, "made when the file came");
        assert!(w.state().shows_edit_outline(), "its outline is kept until the picture shows it, as a drop that did not wait");
        w.rest();
        assert!(w.state().element("ask.cancel").is_some(), "and its dialog asks for the circuit");
        assert_eq!(w.state().selection().len(), 1, "selected");
        assert_eq!(w.state().ui_panics(), 0);
    });
}

/// A command a program runs opens nothing, whether it waited or not.
#[test]
fn a_programs_drop_that_waited_opens_no_dialog() {
    in_the_browser(|| {
        let host = Arc::new(Fake::default());
        let mut w = browser_window(&host, [1280.0, 900.0]);
        let params = json!({ "page": first_page(&w), "master": BREAKER, "x": 4.0, "y": 5.0 });
        assert!(w.state_mut().execute("shape.drop", &params).is_err());
        w.rest();
        host.answer(PANEL, file(PANEL));
        w.rest();
        assert_eq!(shapes_on_page(&w), 1);
        assert!(!w.state().is_modal_open(), "no dialog");
    });
}

// ----------------------------------------------------------------------------------------------------------------------------- the ghost

#[test]
fn the_ghost_of_a_tile_dragged_before_its_file_came_is_the_drops_once_it_comes() {
    in_the_browser(|| {
        let host = Arc::new(Fake::default());
        let mut w = browser_window(&host, [1280.0, 900.0]);
        // A title block's frame is as large as the page, so its ghost is a square of 4 inches, which only the engine's drop on a copy of the drawing says.
        let to = drag_result_over(&mut w, "zones", "Zones - 4", (4.0, 5.0));
        let inch = at(&w, 1.0, 0.0).x - at(&w, 0.0, 0.0).x;
        let before = w.state().tile_ghost_rect().expect("a ghost follows the pointer");
        assert!((before.width() - 4.0 * inch).abs() > 1.0, "the file is not here, so the ghost cannot be the drop's yet: {before:?}");
        host.answer("title-blocks", file("title-blocks"));
        for _ in 0..3 {
            move_to(&mut w, to);
        }
        let after = w.state().tile_ghost_rect().expect("still dragged");
        assert!((after.width() - 4.0 * inch).abs() < 1.0 && (after.height() - 4.0 * inch).abs() < 1.0, "the drop's own ghost: {after:?}, {inch}");
        button(&mut w, to, false);
        w.rest();
        assert_eq!(w.state().ui_panics(), 0);
    });
}

// ------------------------------------------------------------------------------------------------------------------------- pictures (not tests)

/// Pictures of a bundled stencil on its way and failed in the Shapes window, and of the card over the template setup, in each theme, written to the folder `STENCIL_POLISH_DUMP` names.
#[test]
#[ignore = "writes pictures of the looks to STENCIL_POLISH_DUMP, for a person to look at"]
fn a_look_at_a_bundled_stencil_and_the_setup_that_waits() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("STENCIL_POLISH_DUMP").expect("STENCIL_POLISH_DUMP names the folder to write to"));
    let folder = Folder::new("polish-pictures");
    let path = drawing_with(&folder, &[FLOWERS, VEGETABLES]);
    for theme in ["light", "dark"] {
        let _memory = Memory::on();
        in_the_browser(|| {
            let (host, page) = (Arc::new(Fake::default()), Page::new());
            let textures = Textures::default();
            let mut session = Session::new();
            session.execute("file.new", &json!({})).unwrap();
            let files: Arc<dyn FileHost> = Arc::clone(&page) as Arc<dyn FileHost>;
            let app = DiacraftApp::new(session, None)
                .with_stencil_host(host.clone())
                .with_file_host(files)
                .with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
            let mut w: Window = egui_kittest::Harness::builder()
                .with_size([1280.0, 800.0])
                .with_pixels_per_point(1.0)
                .with_step_dt(1.0 / 60.0)
                .renderer(textures.clone())
                .build_eframe(|_| app.with_clock(diacraft_ui_egui::clock::Clock::manual()));
            w.rest();
            run_command(&mut w, "window.theme", json!({ "theme": theme }));
            diacraft_engine::memfs::use_on_this_thread(false);
            w.state_mut().execute("file.open", &json!({ "path": path })).unwrap();
            diacraft_engine::memfs::use_on_this_thread(true);
            assert!(w.state_mut().show_stencil(FLOWERS));
            w.rest();
            save_png(&dir.join(format!("{theme}-bundled-loading.png")), paint(&w, &textures));
            host.answer(FLOWERS, StencilFetch::Failed(Why::Server(404)));
            w.rest();
            save_png(&dir.join(format!("{theme}-bundled-failed.png")), paint(&w, &textures));
            press(&mut w, "shapes.tryAgain");
            w.rest();
            host.answer(FLOWERS, file(FLOWERS));
            w.rest();
            save_png(&dir.join(format!("{theme}-bundled-open.png")), paint(&w, &textures));
            setup_with_a_table(&mut w, &page);
            finish(&mut w);
            save_png(&dir.join(format!("{theme}-setup-card.png")), paint(&w, &textures));
        });
    }
}
