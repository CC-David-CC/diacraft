//! Templates wait, a draw.io diagram waits, and a drawing's prefetch, in the browser (of the stencils-on-demand design).
//!
//! File > New from a template whose stencils' files have not all come shows a card, "Loading 2 stencils for Block Diagram…", with Cancel, and makes the drawing once every file is ready or
//! failed. A draw.io diagram whose annotation is drawn with the BPMN stencil's Text Annotation waits for that stencil's file the same way (issue #32). A drawing that opens needs no file, and
//! its window then fetches its stencils' files one at a time, behind everything else.
//!
//! The host is the test's own (`stencil_fetch::Fake`), and the engine has the browser's provider. The card has a spinner, which asks for a frame each time it is drawn: while it is up the
//! tests draw frames one by one (`frames`), and let the window rest only once it is gone.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};

use diacraft_engine::memfs::{self, Keep};
use diacraft_engine::stencil::store::{self, LoadState, Why};
use diacraft_engine::{EngineError, Session, template};
use diacraft_testkit::mxfile::{mxfile, plain_page};
use diacraft_ui_egui::{Delivered, DiacraftApp, DroppedFile, FileHost, StencilFetch, Want, place};
use egui::Context;
use egui_kittest::kittest::Queryable;
use serde_json::json;

use crate::stencil_fetch::{Fake, browser_window, file, first_page, has_tile, in_the_browser, shapes_on_page};
use crate::support::{Rest, Window, press, run_command, window};

/// Draws `n` frames, one by one: the card's spinner asks for the next at once, so the window never rests while the card is up.
pub(crate) fn frames(w: &mut Window, n: usize) {
    for _ in 0..n {
        w.step();
    }
}

/// The card's words are shown: on the drawing the status bar says them too, so the card is looked for among every node that has them.
pub(crate) fn card_says(w: &Window, words: &str) {
    assert_eq!(w.state().gathering_words().as_deref(), Some(words));
    assert!(w.query_all_by_label(words).next().is_some(), "nothing shows {words}");
}

/// Opens the detail of the template `id` on the File view's New page and chooses Create, as a person does.
fn create_from_template(w: &mut Window, id: &str) {
    run_command(w, "window.templateDetail", json!({ "template": id }));
    press(w, "backstage.detail.create");
}

/// The built-in stencils open in the window's drawing.
fn open_stencils(w: &Window) -> Vec<&'static str> {
    w.state().session().stencils().open_builtins().to_vec()
}

/// A folder of this test's own under the temporary folder, removed when it is dropped.
pub(crate) struct Folder(PathBuf);

impl Folder {
    pub(crate) fn new(name: &str) -> Folder {
        let dir = std::env::temp_dir().join(format!("diacraft-stencil-wait-{name}-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(&dir).unwrap();
        Folder(dir)
    }

    pub(crate) fn path(&self, name: &str) -> String {
        self.0.join(name).to_str().unwrap().to_owned()
    }

    fn write(&self, name: &str, bytes: &[u8]) -> String {
        let path = self.path(name);
        std::fs::write(&path, bytes).unwrap();
        path
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).ok();
    }
}

// ------------------------------------------------------------------------------------------------------------------------------ templates wait

/// Templates wait: a template with two stencils whose files have not come shows the card, and opens only after both have come. Its stencils' tiles are there at once.
#[test]
fn a_template_with_two_fetched_stencils_opens_only_after_both() {
    in_the_browser(|| {
        let host = Arc::new(Fake::default());
        let mut w = browser_window(&host, [1280.0, 800.0]);
        let before = open_stencils(&w);
        create_from_template(&mut w, "block_diagram");
        frames(&mut w, 3);
        assert!(w.state().is_gathering_stencils(), "the template waits");
        w.get_by_label("Loading 2 stencils for Block Diagram…");
        assert_eq!((host.wanted("blocks-raised"), host.wanted("blocks")), (1, 1), "both files are asked for at once: {:?}", host.asked_for());
        assert_eq!(open_stencils(&w), before, "no drawing yet");
        host.answer("blocks", file("blocks"));
        frames(&mut w, 3);
        w.get_by_label("Loading 1 stencil for Block Diagram…");
        assert_eq!(open_stencils(&w), before, "still no drawing: one file has not come");
        host.answer("blocks-raised", file("blocks-raised"));
        frames(&mut w, 3);
        w.rest();
        assert!(!w.state().is_gathering_stencils());
        assert_eq!(open_stencils(&w), ["blocks-raised", "blocks"], "the drawing from the template");
        assert!(w.state().element("loading.cancel").is_none(), "the card is gone");
        assert!(w.state_mut().show_stencil("blocks"));
        w.rest();
        assert!(has_tile(&w) && w.state().element("shapes.loading").is_none(), "its tiles are there at once");
        assert_eq!(w.state().ui_panics(), 0);
    });
}

/// Templates wait: with one stencil failed, the template opens, and that stencil shows its failure in the Shapes window.
#[test]
fn a_template_with_a_stencil_that_failed_opens_and_that_stencil_shows_the_failure() {
    in_the_browser(|| {
        let host = Arc::new(Fake::default());
        let mut w = browser_window(&host, [1280.0, 800.0]);
        create_from_template(&mut w, "block_diagram");
        frames(&mut w, 2);
        host.answer("blocks", StencilFetch::Failed(Why::Server(404)));
        host.answer("blocks-raised", file("blocks-raised"));
        frames(&mut w, 3);
        w.rest();
        assert_eq!(open_stencils(&w), ["blocks-raised", "blocks"], "the drawing opened all the same");
        assert!(w.state_mut().show_stencil("blocks"));
        w.rest();
        w.get_by_label(&format!("{} could not be loaded: the server answered 404.", store::title_of("blocks")));
        assert!(w.state().element("shapes.tryAgain").is_some());
    });
}

/// Slow network: the files never come. Cancel on the waiting template leaves no drawing: the one on view stays, and a file that comes later makes none.
#[test]
fn cancel_on_a_waiting_template_leaves_no_drawing() {
    in_the_browser(|| {
        let host = Arc::new(Fake::default());
        let mut w = browser_window(&host, [1280.0, 800.0]);
        let page = first_page(&w);
        let before = open_stencils(&w);
        create_from_template(&mut w, "block_diagram");
        frames(&mut w, 3);
        w.advance(std::time::Duration::from_secs(600));
        frames(&mut w, 3);
        assert!(w.state().is_gathering_stencils(), "still waiting");
        press(&mut w, "loading.cancel");
        frames(&mut w, 3);
        w.rest();
        assert!(!w.state().is_gathering_stencils(), "the wait is over");
        assert!(w.state().element("loading.cancel").is_none(), "the card is gone");
        host.answer("blocks", file("blocks"));
        host.answer("blocks-raised", file("blocks-raised"));
        w.rest();
        assert_eq!(open_stencils(&w), before, "no drawing was made");
        assert_eq!(first_page(&w), page, "the drawing on view is the one there was");
        assert_eq!(w.state().ui_panics(), 0);
    });
}

/// Escape is Cancel, as on the card of a file being read.
#[test]
fn escape_cancels_a_waiting_template() {
    in_the_browser(|| {
        let host = Arc::new(Fake::default());
        let mut w = browser_window(&host, [1280.0, 800.0]);
        let before = open_stencils(&w);
        create_from_template(&mut w, "block_diagram");
        frames(&mut w, 3);
        w.key_press(egui::Key::Escape);
        frames(&mut w, 3);
        assert!(!w.state().is_gathering_stencils());
        assert_eq!(open_stencils(&w), before);
    });
}

/// The seed master of a stencil that failed leaves that shape out; the drawing opens, and the status bar says why.
#[test]
fn a_template_whose_seed_stencil_failed_opens_without_that_shape_and_says_so() {
    in_the_browser(|| {
        let host = Arc::new(Fake::default());
        let mut w = browser_window(&host, [1280.0, 800.0]);
        create_from_template(&mut w, "organization_chart");
        frames(&mut w, 2);
        w.get_by_label("Loading 1 stencil for Organization Chart…");
        host.answer("orgchart", StencilFetch::Failed(Why::Network));
        frames(&mut w, 3);
        w.rest();
        assert_eq!(open_stencils(&w), ["orgchart"], "the drawing opened");
        assert_eq!(shapes_on_page(&w), 0, "no Executive");
        let notice = w.state().notice().unwrap_or_default().to_owned();
        assert!(notice.contains("was not placed") && notice.contains("the network is not reachable"), "{notice}");
    });
}

/// The stop-gap of is gone: `file.new {template}` that a program runs and that answers `not_loaded` waits for the template's whole list with the card, and runs once
/// more when it is here.
#[test]
fn a_programs_new_drawing_from_a_template_waits_with_the_card_and_runs_once_more() {
    in_the_browser(|| {
        let host = Arc::new(Fake::default());
        let mut w = browser_window(&host, [1280.0, 800.0]);
        let error = w.state_mut().execute("file.new", &json!({ "template": "organization_chart", "units": "us" })).unwrap_err();
        assert!(matches!(&error, EngineError::NotLoaded { stencil, .. } if stencil == "orgchart"), "{error:?}");
        assert!(w.state().is_gathering_stencils(), "it waits with the card");
        frames(&mut w, 2);
        card_says(&w, "Loading 1 stencil for Organization Chart…");
        host.answer("orgchart", file("orgchart"));
        frames(&mut w, 3);
        w.rest();
        assert_eq!(open_stencils(&w), ["orgchart"]);
        assert_eq!(shapes_on_page(&w), 1, "the Executive");
        assert_eq!(host.wanted("orgchart"), 1);
    });
}

/// A window that reads the files itself (the desktop) never shows the card: the template is made at once.
#[test]
fn a_window_that_reads_the_files_itself_makes_the_template_at_once() {
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let mut w = window(DiacraftApp::new(session, None), [1280.0, 800.0]);
    create_from_template(&mut w, "block_diagram");
    w.rest();
    assert!(!w.state().is_gathering_stencils());
    assert_eq!(open_stencils(&w), ["blocks-raised", "blocks"]);
}

// ------------------------------------------------------------------------------------------------------------------------------ a draw.io diagram waits

/// A draw.io file with one flowchart annotation, which opens as the BPMN stencil's Text Annotation (issue #32).
fn annotation_file() -> Vec<u8> {
    let cell = "<mxCell id=\"a\" value=\"Check the totals\" style=\"shape=mxgraph.flowchart.annotation_1;align=left;html=1;\" vertex=\"1\" parent=\"1\">\
                <mxGeometry x=\"100\" y=\"100\" width=\"50\" height=\"100\" as=\"geometry\"/></mxCell>";
    mxfile(&[plain_page("Page-1", cell)]).into_bytes()
}

/// The master the first shape of the drawing on view is an instance of, by name.
fn first_shapes_master(w: &Window) -> Option<String> {
    let doc = w.state().session().document().unwrap();
    let shape = doc.pages.get(0).unwrap().shapes.iter().next().cloned()?;
    doc.master(shape.master?).and_then(|m| m.name.as_deref().map(str::to_owned))
}

fn annotation_stencil() -> &'static str {
    store::file_of("bpmn.text-annotation").expect("the Text Annotation is read from a stencil file")
}

/// Issue #32 in the browser (left open): opened before the BPMN stencil's file has come, a draw.io annotation was a stand-in. The open waits for the file, with the
/// card, and gives a Text Annotation once it has come.
#[test]
fn a_drawio_annotation_opened_before_its_stencil_has_come_is_a_text_annotation_once_it_comes() {
    let folder = Folder::new("annotation");
    let path = folder.write("notes.drawio", &annotation_file());
    in_the_browser(|| {
        let host = Arc::new(Fake::default());
        let mut w = browser_window(&host, [1280.0, 800.0]);
        let _ = w.state_mut().execute("file.open", &json!({ "path": path }));
        frames(&mut w, 3);
        host.answer(annotation_stencil(), file(annotation_stencil()));
        frames(&mut w, 3);
        w.rest();
        assert_eq!(first_shapes_master(&w).as_deref(), Some("Text Annotation"), "an instance of the Text Annotation, not a stand-in");
        assert!(!w.state().is_gathering_stencils());
    });
}

/// The same open waits with the card, which names the file, and the drawing on view stays as it was meanwhile.
#[test]
fn a_drawio_open_that_waits_shows_the_card_and_keeps_the_drawing_on_view() {
    let folder = Folder::new("card");
    let path = folder.write("notes.drawio", &annotation_file());
    in_the_browser(|| {
        let host = Arc::new(Fake::default());
        let mut w = browser_window(&host, [1280.0, 800.0]);
        let before = shapes_on_page(&w);
        let error = w.state_mut().execute("file.open", &json!({ "path": path })).unwrap_err();
        assert!(matches!(&error, EngineError::NotLoaded { .. }), "{error:?}");
        frames(&mut w, 3);
        card_says(&w, "Loading 1 stencil for notes.drawio…");
        assert_eq!(shapes_on_page(&w), before, "the drawing on view is as it was");
        assert_eq!(host.wanted(annotation_stencil()), 1);
    });
}

/// The page's side of the files, as a test stands in for it: nothing is chosen, dropped or delivered, and a file let go is taken out of the engine's memory, as the page's host does.
#[derive(Default)]
struct Files {
    released: Mutex<Vec<PathBuf>>,
}

impl FileHost for Files {
    fn choose(&self, _ctx: &Context, _want: Want) -> Receiver<Option<PathBuf>> {
        channel().1
    }

    fn deliver(&self, _ctx: &Context, _path: &Path) -> Receiver<Result<Delivered, String>> {
        channel().1
    }

    fn dropped(&self) -> Vec<DroppedFile> {
        Vec::new()
    }

    fn refusals(&self) -> Vec<String> {
        Vec::new()
    }

    fn release(&self, path: &Path) {
        self.released.lock().unwrap().push(path.to_path_buf());
        memfs::remove(path);
    }
}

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

/// The browser's own way: a file the person opened is in the engine's memory, read once, and read on the page's thread. While the open waits for the stencil the file is kept, and it is read
/// again when the stencil's file has come; then it is let go.
#[test]
fn a_drawio_file_the_person_opens_is_kept_while_it_waits_and_read_again() {
    let _memory = Memory::on();
    in_the_browser(|| {
        let host = Arc::new(Fake::default());
        let files = Arc::new(Files::default());
        let mut session = Session::new();
        session.execute("file.new", &json!({})).unwrap();
        let app = DiacraftApp::new(session, None).with_stencil_host(host.clone()).with_file_host(files.clone());
        let mut w = window(app, [1280.0, 800.0]);
        let path = place("notes.drawio");
        memfs::put(&path, annotation_file(), Keep::Once).unwrap();
        let ctx = w.ctx.clone();
        w.state_mut().open_path(&ctx, path.clone());
        frames(&mut w, 12);
        assert!(w.state().is_gathering_stencils(), "the open waits for the stencil");
        card_says(&w, "Loading 1 stencil for notes.drawio…");
        assert!(memfs::contains(&path) && files.released.lock().unwrap().is_empty(), "the file is kept");
        host.answer(annotation_stencil(), file(annotation_stencil()));
        frames(&mut w, 12);
        w.rest();
        assert_eq!(first_shapes_master(&w).as_deref(), Some("Text Annotation"));
        assert_eq!(*files.released.lock().unwrap(), [path], "the file is let go once it is read");
    });
}

// ------------------------------------------------------------------------------------------------------------------------------ the drawing's prefetch

/// A drawing whose masters come from three stencils, each opened before its drop so that the drawing's list names them after Basic Shapes, in `folder`: the path, and the shapes on its
/// first page.
fn drawing_of_three_stencils(folder: &Folder) -> (String, usize) {
    let mut s = Session::new();
    s.execute("file.new", &json!({ "units": "us" })).unwrap();
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    for (n, master) in ["blocks.1d-single", "callouts.annotation", "uml-class.class"].into_iter().enumerate() {
        s.execute("stencil.open", &json!({ "id": master.split('.').next().unwrap() })).unwrap();
        s.execute("shape.drop", &json!({ "page": page, "master": master, "x": 1.0 + 2.0 * n as f64, "y": 4.0 })).unwrap();
    }
    let shapes = s.document().unwrap().page(page).unwrap().shapes.len();
    let path = folder.path("three.diacraft");
    s.execute("file.save_as", &json!({ "path": path })).unwrap();
    (path, shapes)
}

/// The stencils the host was asked for and has not answered, of `ids`.
fn on_their_way<'a>(host: &Fake, ids: &[&'a str]) -> Vec<&'a str> {
    ids.iter().copied().filter(|id| host.wanted(id) > 0 && store::load_state(id) == LoadState::Loading).collect()
}

/// Drawing prefetch: opening a drawing whose masters come from three stencils shows its shapes at once and fetches the three, one at a time and in order. A file a command needs
/// meanwhile is asked for at once, not behind them.
#[test]
fn opening_a_drawing_shows_its_shapes_at_once_and_fetches_its_three_stencils_last() {
    let folder = Folder::new("prefetch");
    let (path, shapes) = drawing_of_three_stencils(&folder);
    in_the_browser(|| {
        let host = Arc::new(Fake::default());
        let mut w = browser_window(&host, [1280.0, 800.0]);
        w.state_mut().execute("file.open", &json!({ "path": path })).unwrap();
        assert_eq!(shapes_on_page(&w), shapes, "the shapes are there at once");
        let order = template::stencils_to_prefetch(w.state().session().document().unwrap());
        assert_eq!(order, ["blocks", "callouts", "uml-class"], "the drawing's list");
        w.rest();
        assert_eq!(on_their_way(&host, &order), [order[0]], "one at a time, the first first: {:?}", host.asked_for());
        // A drop of a master whose stencil is not here is asked for at once, beside the one prefetch on its way.
        let drop = json!({ "page": first_page(&w), "master": "computers.laptop", "x": 6.0, "y": 6.0 });
        assert!(w.state_mut().execute("shape.drop", &drop).is_err());
        w.rest();
        let urgent = store::file_of("computers.laptop").unwrap();
        assert_eq!(host.wanted(urgent), 1, "the command's file is asked for at once: {:?}", host.asked_for());
        assert_eq!(on_their_way(&host, &order), [order[0]], "and the prefetch did not start another");
        for (n, id) in order.iter().enumerate() {
            host.answer(id, file(id));
            w.rest();
            assert_eq!(store::load_state(id), LoadState::Ready, "{id}");
            if let Some(next) = order.get(n + 1) {
                assert_eq!(on_their_way(&host, &order), [*next], "the next, after {id}");
            }
        }
        for id in &order {
            assert_eq!(host.wanted(id), 1, "{id} was asked for once");
        }
        assert_eq!(shapes_on_page(&w), shapes, "the waiting drop has not come");
        host.answer(urgent, file(urgent));
        w.rest();
        assert_eq!(shapes_on_page(&w), shapes + 1, "the drop that waited is made");
    });
}

// ------------------------------------------------------------------------------------------------------------------------- pictures (not tests)

/// Pictures of the card while a template waits, over the File view, and of a draw.io file that waits, over the drawing, in each theme, written to the folder `STENCIL_WAIT_DUMP` names.
#[test]
#[ignore = "writes pictures of the card to STENCIL_WAIT_DUMP, for a person to look at"]
fn a_look_at_the_card_while_stencils_load() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = PathBuf::from(std::env::var_os("STENCIL_WAIT_DUMP").expect("STENCIL_WAIT_DUMP names the folder to write to"));
    let folder = Folder::new("pictures");
    let drawio = folder.write("Quarterly notes.drawio", &annotation_file());
    for theme in ["light", "dark"] {
        // The provider is made again for each theme: a file that came in the first is not on its way in the second.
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
            run_command(&mut w, "window.theme", json!({ "theme": theme }));
            create_from_template(&mut w, "raised_bed_garden");
            frames(&mut w, 4);
            save_png(&dir.join(format!("{theme}-template-card.png")), paint(&w, &textures));
            host.answer("crops-flowers", file("crops-flowers"));
            frames(&mut w, 4);
            save_png(&dir.join(format!("{theme}-template-card-two-left.png")), paint(&w, &textures));
            host.answer("crops-vegetables", StencilFetch::Failed(Why::Server(404)));
            host.answer("garden-planning", file("garden-planning"));
            frames(&mut w, 4);
            w.rest();
            save_png(&dir.join(format!("{theme}-template-opened.png")), paint(&w, &textures));
            let _ = w.state_mut().execute("file.open", &json!({ "path": drawio }));
            frames(&mut w, 4);
            save_png(&dir.join(format!("{theme}-drawio-card.png")), paint(&w, &textures));
            host.answer(annotation_stencil(), file(annotation_stencil()));
            frames(&mut w, 4);
            w.rest();
            save_png(&dir.join(format!("{theme}-drawio-opened.png")), paint(&w, &textures));
        });
    }
}
