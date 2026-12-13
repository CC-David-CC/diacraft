//! What the window has selected after one Undo of a Delete or a Cut: what was selected before the step, by every route (the
//! Delete key, Ctrl+X, Home > Cut, the system clipboard's cut), in place of any selection made since. Any other step leaves the selection as it was (Q2 is open).

use diacraft_engine::Session;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::{Event, Key, Modifiers};
use serde_json::{Value, json};

use crate::clipboard_shapes::{Shared, select, send, settle, window as system_window};
use crate::editing::{click_at, key};
use crate::protect::lock_delete;
use crate::saving::ctrl;
use crate::support::{Rest, Window, click, fast_window, run_command};

/// An empty point of the landscape page, away from every shape of these tests.
const EMPTY: (f64, f64) = (9.5, 1.0);

fn id_of(answer: &Value) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

fn rectangle(s: &mut Session, page: u32, x: f64, y: f64) -> u32 {
    id_of(&s.execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": x, "y": y})).unwrap())
}

/// A landscape drawing with two rectangles on page 1. → (session, the rectangles)
fn two_rectangles() -> (Session, u32, u32) {
    let mut s = diacraft_testkit::fixtures::landscape_session();
    let (a, b) = (rectangle(&mut s, 1, 3.0, 5.0), rectangle(&mut s, 1, 6.0, 5.0));
    (s, a, b)
}

fn window_of(s: Session) -> Window {
    let mut w = fast_window(DiacraftApp::new(s, None).with_inline_pictures(bundled_drawer()), [1280.0, 900.0]);
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    w.rest();
    w
}

/// The selection, in order of `ID`.
fn selected(w: &Window) -> Vec<u32> {
    let mut ids = w.state().selection().to_vec();
    ids.sort_unstable();
    ids
}

fn on_page(w: &Window, page: u32, id: u32) -> bool {
    w.state().session().document().unwrap().find_shape(diacraft_doc::Owner::Page(page), id).is_some()
}

fn delete_key(w: &mut Window) {
    key(w, Key::Delete, Modifiers::NONE);
}

fn undo_key(w: &mut Window) {
    key(w, Key::Z, ctrl());
}

/// The brief's gesture: one shape selected, the Delete key, a click on the empty page, Ctrl+Z: that shape alone is selected.
#[test]
fn one_undo_after_the_delete_key_and_a_click_selects_the_shape_again() {
    let (s, a, b) = two_rectangles();
    let mut w = window_of(s);
    select(&mut w, &[a]);
    delete_key(&mut w);
    assert!(!on_page(&w, 1, a));
    click_at(&mut w, EMPTY.0, EMPTY.1);
    assert_eq!(selected(&w), Vec::<u32>::new(), "the fixture: nothing is selected after the click");
    undo_key(&mut w);
    assert!(on_page(&w, 1, a) && on_page(&w, 1, b));
    assert_eq!(selected(&w), [a]);
    assert_eq!(w.state().ui_panics(), 0);
}

/// The selection made since the step is replaced, not added to, and several shapes come back selected.
#[test]
fn one_undo_replaces_a_selection_made_since_the_step() {
    let (mut s, a, b) = two_rectangles();
    let c = rectangle(&mut s, 1, 3.0, 2.0);
    let mut w = window_of(s);
    select(&mut w, &[a, b]);
    delete_key(&mut w);
    select(&mut w, &[c]);
    undo_key(&mut w);
    assert_eq!(selected(&w), [a, b]);
    assert_eq!(w.state().ui_panics(), 0);
}

/// Ctrl+X with no system clipboard, Home > Cut, and the Quick Access Toolbar's Undo.
#[test]
fn one_undo_after_a_cut_by_key_or_ribbon_selects_the_shapes_again() {
    for ribbon in [false, true] {
        let (s, a, b) = two_rectangles();
        let mut w = window_of(s);
        select(&mut w, &[a, b]);
        if ribbon {
            run_command(&mut w, "clipboard.cut", json!({}));
        } else {
            send(&mut w, Event::Cut);
            settle(&mut w);
        }
        assert!(!on_page(&w, 1, a) && !on_page(&w, 1, b), "ribbon {ribbon}");
        click_at(&mut w, EMPTY.0, EMPTY.1);
        let undo = w.state().element("qat.Undo").expect("the toolbar's Undo is drawn").rect.center();
        click(&mut w, undo);
        w.rest();
        assert!(on_page(&w, 1, a) && on_page(&w, 1, b), "ribbon {ribbon}");
        assert_eq!(selected(&w), [a, b], "ribbon {ribbon}");
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// The system clipboard's cut: the shapes go once the clipboard has them, and one Undo selects them again.
#[test]
fn one_undo_after_a_cut_through_the_system_clipboard_selects_the_shapes_again() {
    let desk = Shared::default();
    let (s, a, b) = two_rectangles();
    let mut w = system_window(s, 1, &desk, false);
    select(&mut w, &[a]);
    send(&mut w, Event::Cut);
    settle(&mut w);
    assert!(!on_page(&w, 1, a));
    select(&mut w, &[b]);
    undo_key(&mut w);
    assert!(on_page(&w, 1, a));
    assert_eq!(selected(&w), [a]);
    assert_eq!(w.state().ui_panics(), 0);
}

/// First case in the window (F751, F1008): a Classic container round a free rectangle and a locked one, selected alone, the Delete key, one Undo: the container alone.
#[test]
fn one_undo_of_a_delete_of_a_container_with_a_locked_member_selects_the_container_alone() {
    let (mut s, a, b) = two_rectangles();
    let container = id_of(&s.execute("container.add", &json!({"ids": [a, b], "heading": "Stage"})).unwrap());
    lock_delete(&mut s, b);
    let mut w = window_of(s);
    select(&mut w, &[container]);
    delete_key(&mut w);
    assert!(!on_page(&w, 1, container) && on_page(&w, 1, b));
    undo_key(&mut w);
    assert!(on_page(&w, 1, a) && on_page(&w, 1, container));
    assert_eq!(selected(&w), [container]);
    assert_eq!(w.state().ui_panics(), 0);
}

/// A Delete on one page, another page shown, then Ctrl+Z: the window shows the page of the step again and selects the shapes there.
#[test]
fn one_undo_after_a_change_of_page_shows_the_page_of_the_step_and_selects_there() {
    let (mut s, a, _) = two_rectangles();
    let second = id_of(&s.execute("page.add", &json!({"name": "Second"})).unwrap());
    let there = rectangle(&mut s, second, 3.0, 5.0);
    let mut w = window_of(s);
    run_command(&mut w, "page.select", json!({"id": 1}));
    select(&mut w, &[a]);
    delete_key(&mut w);
    run_command(&mut w, "page.select", json!({"id": second}));
    select(&mut w, &[there]);
    undo_key(&mut w);
    assert_eq!(w.state_mut().current_page(), Some(1));
    assert!(on_page(&w, 1, a));
    assert_eq!(selected(&w), [a]);
    assert_eq!(w.state().ui_panics(), 0);
}

/// Q2 is open: an Undo of another step leaves the selection as the person left it, and so does a Redo of a Delete.
#[test]
fn an_undo_of_another_step_and_a_redo_leave_the_selection_as_it_was() {
    let (s, a, b) = two_rectangles();
    let mut w = window_of(s);
    run_command(&mut w, "shape.move", json!({"ids": [a], "dx": 1.0, "dy": 0.0}));
    select(&mut w, &[b]);
    undo_key(&mut w);
    assert_eq!(selected(&w), [b], "the move: as today");

    select(&mut w, &[a]);
    delete_key(&mut w);
    undo_key(&mut w);
    select(&mut w, &[b]);
    run_command(&mut w, "edit.redo", json!({}));
    assert!(!on_page(&w, 1, a));
    assert_eq!(selected(&w), [b], "the redo: as today");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Pictures of the window before the Delete key, after a click on the empty page and after Ctrl+Z, written to the folder `UNDO_SELECTION_DUMP` names, for a person to look at
/// the selection. Not a test of anything.
#[test]
#[ignore = "writes pictures of the window to UNDO_SELECTION_DUMP, for a person to look at"]
fn a_look_at_the_selection_after_an_undo() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("UNDO_SELECTION_DUMP").expect("UNDO_SELECTION_DUMP names the folder to write to"));
    let textures = Textures::default();
    let (mut s, a, b) = two_rectangles();
    s.execute("connector.add", &json!({"from": {"id": a}, "to": {"id": b}})).unwrap();
    let app = DiacraftApp::new(s, None).with_inline_pictures(bundled_drawer());
    let mut w = egui_kittest::Harness::builder()
        .with_size([1280.0, 900.0])
        .with_pixels_per_point(1.0)
        .with_step_dt(1.0 / 60.0)
        .renderer(textures.clone())
        .build_eframe(|_| {
            app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline())
        });
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    select(&mut w, &[a]);
    save_png(&dir.join("1-one-shape-selected.png"), paint(&w, &textures));
    delete_key(&mut w);
    click_at(&mut w, EMPTY.0, EMPTY.1);
    save_png(&dir.join("2-after-delete-and-a-click-on-the-empty-page.png"), paint(&w, &textures));
    undo_key(&mut w);
    assert_eq!(selected(&w), [a]);
    save_png(&dir.join("3-after-ctrl-z.png"), paint(&w, &textures));
}
