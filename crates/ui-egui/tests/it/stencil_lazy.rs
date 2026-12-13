//! The Shapes window over a catalogue of thousands of masters: a synthetic one (`diacraft_engine::stencil::synthetic`), the shipped stencils followed by 24 families of 253 masters,
//! with four open in a new drawing and the rest closed. The window is driven as a person drives it: the search box, More Shapes, the tiles, a drag onto the page. What it costs is held to counts
//! (`diacraft_engine::stencil::work`): a listing makes no master and looks none up, a search looks few up, **only the tiles in view are drawn from their outlines** (a master made for each
//! of them whose figure is not drawn in code, and none for a tile out of view), and a drop makes only what it drops.

use diacraft_engine::Session;
use diacraft_engine::stencil::synthetic::{self, NEEDLE_ID, NEEDLE_NAME};
use diacraft_engine::stencil::{all_masters, stencils, work};
use diacraft_ui_egui::stencils::cache::{MAX_FIGURE_BYTES, MAX_FIGURES, MAX_ICON_PIXEL_BYTES, MAX_ICONS};
use diacraft_ui_egui::stencils::drawn_in_code;
use egui::{Key, Modifiers, MouseWheelSource, MouseWheelUnit, TouchPhase, vec2};
use serde_json::json;

use crate::editing::{drag_tile_to, edit_window, key, type_text};
use crate::support::{Rest, TempDir, Window, click, elements_named, move_to, run_command};

const SIZE: [f32; 2] = [1280.0, 900.0];

/// More figures than any one view of the window holds: the tiles of a gallery in view, and no more.
const VIEW: u64 = 60;
/// The most figures and icons the window keeps.
const HELD: usize = MAX_FIGURES + MAX_ICONS;

fn open_descriptors() -> u64 {
    stencils().iter().filter(|s| s.default_open).map(|s| s.masters().len() as u64).sum()
}

fn total() -> u64 {
    all_masters().count() as u64
}

/// How many tiles of the stencil on view were drawn from a master made for them (their own outline, or a box where it could not be read), having held that **each of them is in view** and
/// that every tile in view whose figure is not drawn in code is one of them. A tile is in view when it meets the gallery; a master that two of its tiles show (a Quick Shape, listed again
/// below the divider) is in view when one of them is.
fn tiles_drawn_from_masters(w: &Window) -> u64 {
    let state = w.state();
    let on_view = state.window_state()["stencil"].as_str().expect("a stencil on view").to_owned();
    let gallery = state.element("shapes.gallery").expect("the gallery").rect;
    let stencil = stencils().iter().find(|s| s.id == on_view).unwrap_or_else(|| panic!("{on_view} is built in"));
    let mut drawn = 0;
    for master in stencil.listed().filter(|m| !m.is_hidden()) {
        let (by_name, by_id) = (format!("shapes.tile.{}", master.name), format!("shapes.tileId.{}", master.id));
        let tiles: Vec<egui::Rect> = state.elements().iter().filter(|e| e.name == by_name || e.name == by_id).map(|e| e.rect).collect();
        assert!(!tiles.is_empty(), "{} has a tile", master.id);
        let in_view = tiles.iter().any(|tile| tile.intersects(gallery));
        match state.tile_art(None, master.id) {
            Some("outline" | "box") => {
                assert!(in_view, "{} was drawn from a master out of view", master.id);
                drawn += 1;
            }
            _ => assert!(!in_view || drawn_in_code(master.name).is_some(), "{} is in view and its tile was not drawn", master.id),
        }
    }
    drawn
}

fn at(w: &Window, name: &str) -> egui::Pos2 {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center()
}

fn hit(w: &mut Window, name: &str) {
    let pos = at(w, name);
    click(w, pos);
    w.rest();
}

/// A click in the search box, the words typed, and Enter.
fn search(w: &mut Window, words: &str) {
    hit(w, "shapes.filter");
    type_text(w, words);
    key(w, Key::Enter, Modifiers::NONE);
}

fn dropped_masters(w: &Window) -> Vec<String> {
    let doc = w.state().session().document().unwrap();
    let page = doc.pages.get(0).unwrap();
    page.shapes.iter().filter_map(|s| s.master).filter_map(|id| doc.master(id)).filter_map(|m| m.name.as_deref().map(str::to_owned)).collect()
}

/// Wheels the gallery down by `by` points and lets the window rest.
fn wheel(w: &mut Window, by: f32) {
    let gallery = w.state().element("shapes.gallery").expect("the gallery").rect;
    move_to(w, gallery.center());
    w.input_mut().events.push(egui::Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta: vec2(0.0, -by),
        phase: TouchPhase::Move,
        modifiers: Modifiers::NONE,
        source: MouseWheelSource::Unknown,
    });
    for _ in 0..30 {
        w.step();
    }
    w.rest();
}

#[test]
fn a_new_window_and_a_search_make_only_the_masters_in_view_and_a_drag_drops_the_late_match() {
    let _installed = synthetic::install();
    // The listing the window reads, alone and cold: no master, no geometry, no lookup and no index, whatever the catalogue holds.
    work::reset();
    Session::new().execute("stencil.list", &json!({})).unwrap();
    let c = work::counts();
    assert_eq!((c.geometry, c.masters, c.lookups, c.indexed), (0, 0, 0, 0), "a listing makes no master and looks none up: {c:?}");
    work::reset();
    let mut w = edit_window(SIZE);
    let c = work::counts();
    // Basic Shapes is on view. A figure drawn in code makes nothing; any other tile in view is drawn from its master, made once on a scratch drawing, and a tile out of view makes none.
    let drawn = tiles_drawn_from_masters(&w);
    assert_eq!(c.masters, drawn, "a master for each tile in view drawn from its outline, and no other: {c:?}");
    // A master's outline is made into geometry once, and once more where its family's finisher is asked whether its drop makes a group.
    assert!(c.geometry <= 2 * c.masters, "{c:?}");
    assert!(c.lookups <= c.masters, "the drop of each master a tile is drawn from, and none for the listing: {c:?}");
    assert!(c.examined <= 2 * open_descriptors() + 100, "each listed descriptor a few times at most: {} of {}", c.examined, open_descriptors());

    work::reset();
    search(&mut w, "zephyr");
    assert_eq!(w.state().window_state()["shapeSearch"]["matches"], 1);
    assert!(w.state().element(&format!("shapes.tile.{NEEDLE_NAME}")).is_some(), "the late match of a closed family is on view");
    let c = work::counts();
    assert_eq!((c.geometry, c.masters), (1, 1), "the one tile in view is drawn from its outline: {c:?}");
    assert!(
        c.examined <= total() + 2 * open_descriptors() + 100,
        "one walk of the catalogue for the search and one of the open stencils for the list: {} of {} and {}",
        c.examined,
        total(),
        open_descriptors()
    );

    // Broad words: five hundred results, and only those in view are drawn.
    hit(&mut w, "shapes.search.button");
    work::reset();
    search(&mut w, "synthetic");
    assert_eq!(w.state().window_state()["shapeSearch"]["listed"], 500);
    let c = work::counts();
    assert!((1..=VIEW).contains(&c.masters), "the tiles in view and no other: {c:?}");
    // The window sizes each result for the page it is on by looking it up, and a lookup reads one descriptor: no walk of the catalogue for each result.
    assert!(c.lookups <= 500 + 2 * VIEW, "{c:?}");
    assert!(
        c.examined <= total() + 2 * open_descriptors() + c.lookups + 100,
        "one walk of the catalogue for the search, and a descriptor read for each lookup: {} of {}, {c:?}",
        c.examined,
        total()
    );

    // The late match is dragged onto the page.
    hit(&mut w, "shapes.search.button");
    search(&mut w, "zephyr");
    work::reset();
    drag_tile_to(&mut w, NEEDLE_NAME, 4.0, 4.0);
    assert_eq!(dropped_masters(&w), [NEEDLE_NAME]);
    let c = work::counts();
    assert!(c.masters <= 3, "the ghost's drop and the drop: {c:?}");
    assert!(c.examined <= 8 * (c.lookups + 1) + 2 * open_descriptors() + 100, "{c:?}");
    let dropped = w.state().session().document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().id;
    assert!(dropped > 0, "{NEEDLE_ID}");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_closed_family_opened_from_more_shapes_shows_its_masters_and_draws_those_in_view() {
    let _installed = synthetic::install();
    let mut w = edit_window(SIZE);
    work::reset();
    hit(&mut w, "shapes.more");
    hit(&mut w, "shapes.category.Software and Database");
    hit(&mut w, "shapes.more.Synthetic Family 23");
    assert_eq!(w.state().window_state()["stencil"], synthetic::LAST_FAMILY);
    // More Shapes stays open after the choice, over the gallery the wheel turns below: Escape closes it.
    key(&mut w, Key::Escape, Modifiers::NONE);
    let c = work::counts();
    assert!((1..=VIEW).contains(&c.masters), "the tiles in view and no other: {c:?}");
    assert!(w.state().tiles_read() <= VIEW as usize, "{}", w.state().tiles_read());
    // Scrolled to the end, the late match is a tile, and it was drawn when it came into view and no sooner.
    work::reset();
    wheel(&mut w, 100_000.0);
    assert!(w.state().element(&format!("shapes.tile.{NEEDLE_NAME}")).is_some());
    assert_eq!(w.state().tile_art(None, NEEDLE_ID), Some("outline"));
    let c = work::counts();
    assert!(c.masters <= VIEW, "only the tiles that came into view: {c:?}");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A closed stencil file leaves nothing of itself in the window, and the file opened again is another stencil, drawn again.
#[test]
fn the_tiles_of_a_closed_stencil_file_are_given_up_and_the_file_opened_again_is_drawn_again() {
    let dir = TempDir::new("lazy-file");
    let path = crate::stencil_files::write_stencil(&dir, "Parts.vssx");
    let mut w = edit_window(SIZE);
    run_command(&mut w, "shapes.openStencil", json!({"path": path.to_str().unwrap()}));
    assert_eq!(w.state().window_state()["stencil"], "file-1");
    assert!(w.state().tile_art(Some("file-1"), "1").is_some(), "its first tile is drawn from its icon");
    assert!(w.state().tile_art(Some("file-1"), "2").is_some(), "its second from its outline");
    run_command(&mut w, "stencil.close", json!({"id": "file-1"}));
    assert!(w.state().tile_art(Some("file-1"), "1").is_none() && w.state().tile_art(Some("file-1"), "2").is_none());
    run_command(&mut w, "shapes.openStencil", json!({"path": path.to_str().unwrap()}));
    assert_eq!(w.state().window_state()["stencil"], "file-2");
    assert!(w.state().tile_art(Some("file-2"), "1").is_some());
    assert_eq!(w.state().ui_panics(), 0);
}

/// The masters of `n` families, each on view in turn and wheeled through to its end: more than a tile cache holds.
fn view_whole_families(w: &mut Window, n: usize) {
    for family in 0..n {
        let id = format!("syn-{family:02}");
        run_command(w, "stencil.open", json!({ "id": id }));
        run_command(w, "window.stencil", json!({ "stencil": id }));
        for _ in 0..40 {
            wheel(w, 500.0);
        }
    }
}

#[test]
fn the_window_keeps_a_bounded_number_of_tile_figures_however_many_masters_are_looked_at() {
    let _installed = synthetic::install();
    let mut w = edit_window(SIZE);
    view_whole_families(&mut w, 6);
    assert!(w.state().tiles_read() <= HELD, "{}", w.state().tiles_read());
    assert!(w.state().tile_bytes() <= MAX_FIGURE_BYTES + MAX_ICON_PIXEL_BYTES, "{}", w.state().tile_bytes());
    // A master that was drawn long ago is drawn again when it comes back into view.
    run_command(&mut w, "window.stencil", json!({"stencil": "syn-00"}));
    work::reset();
    wheel(&mut w, -100_000.0);
    assert!(w.state().tile_art(None, "syn-00.m0000").is_some());
    assert_eq!(w.state().ui_panics(), 0);
}

// ------------------------------------------------------------------------------------------------------------------------------- timings (no gate)

/// What the window costs on this machine, printed: run with `cargo nextest run -p diacraft-ui-egui --run-ignored only --no-capture -E 'test(timed_the_window)'`.
#[test]
#[ignore = "timings, not a gate"]
fn timed_the_window_over_thousands() {
    use std::time::Instant;
    let _installed = synthetic::install();
    let report = |what: &str, started: Instant, extra: String| println!("TIMING {what}: {:.3} ms {extra}", started.elapsed().as_secs_f64() * 1e3);
    let frames = |w: &mut Window, what: &str| {
        let mut each: Vec<f64> = (0..40)
            .map(|_| {
                let t = Instant::now();
                w.step();
                t.elapsed().as_secs_f64() * 1e3
            })
            .collect();
        each.sort_by(f64::total_cmp);
        println!("TIMING frame {what}: median {:.3} ms, worst {:.3} ms", each[each.len() / 2], each[each.len() - 1]);
    };
    work::reset();
    let t = Instant::now();
    let mut w = edit_window(SIZE);
    report("cold window with a new drawing", t, format!("{:?}", work::counts()));
    frames(&mut w, "Basic Shapes on view");
    work::reset();
    let t = Instant::now();
    run_command(&mut w, "shapes.search", json!({"text": "zephyr"}));
    report("search late match, list and first preview", t, format!("{:?}", work::counts()));
    work::reset();
    let t = Instant::now();
    run_command(&mut w, "shapes.search", json!({"text": "synthetic"}));
    report("search broad, 500 results and first previews", t, format!("{:?} tiles {}", work::counts(), w.state().tiles_read()));
    frames(&mut w, "500 search results on view");
    run_command(&mut w, "stencil.open", json!({"id": synthetic::LAST_FAMILY}));
    work::reset();
    let t = Instant::now();
    run_command(&mut w, "window.stencil", json!({"stencil": synthetic::LAST_FAMILY}));
    report("show a closed family: list and first previews", t, format!("{:?} tiles {}", work::counts(), w.state().tiles_read()));
    frames(&mut w, "a family of 252 on view");
    work::reset();
    let t = Instant::now();
    wheel(&mut w, 100_000.0);
    report("wheel to its end", t, format!("{:?} tiles {}", work::counts(), w.state().tiles_read()));
    for stencil in stencils() {
        run_command(&mut w, "stencil.open", json!({"id": stencil.id}));
    }
    work::reset();
    let t = Instant::now();
    run_command(&mut w, "window.stencil", json!({"stencil": "syn-10"}));
    report("every family open: list and show one", t, format!("{:?}", work::counts()));
    frames(&mut w, "every family open, one on view");
    let t = Instant::now();
    run_command(&mut w, "stencil.add_quick", json!({"stencil": "syn-10", "master": "syn-10.m0001"}));
    report("a list read again (every family open)", t, format!("{:?}", work::counts()));
    work::reset();
    run_command(&mut w, "window.stencil", json!({"stencil": synthetic::LAST_FAMILY}));
    wheel(&mut w, 100_000.0);
    let t = Instant::now();
    drag_tile_to(&mut w, NEEDLE_NAME, 4.0, 4.0);
    report("drag and drop of the late match", t, format!("{:?}", work::counts()));
    println!("TIMING tile figures held: {} taking {} bytes", w.state().tiles_read(), w.state().tile_bytes());
    let _ = elements_named(&w, "shapes.tile.");
}
