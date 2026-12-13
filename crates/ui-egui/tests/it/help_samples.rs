//! File > New > Sample Diagrams (project rule): a tile for each sample, an information pane at the
//! right with its description and Open (and no Open Sample Data), and a new unsaved drawing made by Open.
//!
//! The window is driven by the pointer and by `window.sampleDetail` as a person and a program would.

use egui::{Key, Rect, Vec2};
use egui_kittest::kittest::Queryable;
use serde_json::json;

use crate::editing::edit_window;
use crate::support::{Rest, Window, click, press, run_command};

const WIDE: [f32; 2] = [1280.0, 900.0];

/// The ids of the samples, in the gallery's order.
const IDS: [&str; 5] = ["order_process", "organization_chart", "system_overview", "office_network", "office_floor_plan"];

fn samples_page(size: [f32; 2]) -> Window {
    let mut w = edit_window(size);
    run_command(&mut w, "window.backstage", json!({"page": "New"}));
    let at = rect_of(&w, "backstage.heading.Sample Diagrams").center();
    click(&mut w, at);
    w.rest();
    w
}

fn rect_of(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

fn tile(id: &str) -> String {
    format!("backstage.tile.sample.{id}")
}

fn shapes(w: &Window) -> usize {
    w.state().session().document().and_then(|d| d.first_foreground_page()).map_or(0, |p| p.shapes.iter().count())
}

fn dirty(w: &mut Window) {
    w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "stencil": "basic", "page": 1, "x": 1, "y": 1})).unwrap();
    assert!(w.state().session().is_dirty());
}

#[test]
fn sample_diagrams_shows_a_tile_for_each_sample_with_a_picture_of_its_drawing() {
    let mut w = samples_page(WIDE);
    for id in IDS {
        assert!(rect_of(&w, &tile(id)).is_positive(), "{id}");
        assert!(w.state().element(&tile(id)).unwrap().enabled, "{id}");
    }
    // One picture is drawn in a frame, so after the window has rested all five are.
    w.run_steps(12);
    assert_eq!(w.state().sample_pictures_kept(), IDS.len());
    // The tiles say their names (the picture is of the drawing, so the name is what a screen reader hears).
    for name in ["Order process", "Organization chart", "System overview", "Office network", "Office floor plan"] {
        w.get_by_label(name);
    }
    assert!(w.query_by_label("No sample diagrams are built yet.").is_none());
    assert!(w.state().element("backstage.tile.blank").is_none(), "the Templates tiles are not on this heading");
    assert!(w.state().element("backstage.sample.detail").is_none(), "no pane before a tile is chosen");
}

#[test]
fn a_tile_opens_an_information_pane_at_the_right_with_the_description_and_open_only() {
    let mut w = samples_page(WIDE);
    press(&mut w, &tile("office_network"));
    w.rest();
    let pane = rect_of(&w, "backstage.sample.detail");
    assert!(pane.left() > rect_of(&w, &tile("office_network")).right(), "the pane is at the right of the tiles");
    for id in IDS {
        assert!(!rect_of(&w, &tile(id)).intersects(pane), "{id}: the tiles do not lie under the pane");
    }
    assert!(pane.contains_rect(rect_of(&w, "backstage.sample.open")) && pane.contains_rect(rect_of(&w, "backstage.sample.close")));
    // The name is said twice now: by the tile and by the pane's heading.
    assert_eq!(w.query_all_by_label("Office network").count(), 2);
    w.get_by_label_contains("A small office network from the internet to the desks");
    assert!(w.query_by_label_contains("Sample Data").is_none(), "no Open Sample Data");
    // Another tile changes the pane, and Close shows the tiles alone again.
    press(&mut w, &tile("office_floor_plan"));
    w.rest();
    w.get_by_label_contains("drawn to scale at 1:50");
    press(&mut w, "backstage.sample.close");
    w.rest();
    assert!(w.state().element("backstage.sample.detail").is_none());
    assert!(w.state().element(&tile("order_process")).is_some());
}

#[test]
fn open_makes_a_new_unsaved_drawing_with_no_file_from_the_sample() {
    let mut w = samples_page(WIDE);
    press(&mut w, &tile("order_process"));
    w.rest();
    press(&mut w, "backstage.sample.open");
    w.rest();
    assert!(w.state().element("backstage.sample.detail").is_none(), "the File view closes");
    let session = w.state().session();
    assert_eq!(session.path(), None);
    assert!(!session.is_dirty());
    assert_eq!(shapes(&w), 25);
    assert_eq!(session.stencils().open_builtins(), ["flowchart", "cross-functional"]);
}

#[test]
fn open_asks_about_unsaved_changes_and_cancel_keeps_the_drawing_and_the_pane() {
    let mut w = samples_page(WIDE);
    dirty(&mut w);
    let before = w.state().session().document().cloned().unwrap();
    press(&mut w, &tile("office_network"));
    w.rest();
    press(&mut w, "backstage.sample.open");
    w.rest();
    assert!(w.state().element("prompt.cancel").is_some(), "the question about unsaved changes");
    press(&mut w, "prompt.cancel");
    w.rest();
    assert_eq!(w.state().session().document(), Some(&before));
    assert!(w.state().element("backstage.sample.detail").is_some(), "the pane stays");
    press(&mut w, "backstage.sample.open");
    w.rest();
    press(&mut w, "prompt.dont_save");
    w.rest();
    assert_eq!(shapes(&w), 22);
    assert_eq!(w.state().session().path(), None);
}

#[test]
fn escape_closes_the_pane_before_it_leaves_the_file_view() {
    let mut w = samples_page(WIDE);
    press(&mut w, &tile("system_overview"));
    w.rest();
    w.key_press(Key::Escape);
    w.rest();
    assert!(w.state().element("backstage.sample.detail").is_none());
    assert!(w.state().element(&tile("system_overview")).is_some(), "still on Sample Diagrams");
    w.key_press(Key::Escape);
    w.rest();
    assert!(w.state().element(&tile("system_overview")).is_none(), "the File view closes");
    // Back to New: the pane is not left open.
    run_command(&mut w, "window.backstage", json!({"page": "New"}));
    assert!(w.state().element("backstage.sample.detail").is_none());
}

#[test]
fn window_sample_detail_opens_the_pane_a_program_names_and_close_closes_it() {
    let mut w = edit_window(WIDE);
    run_command(&mut w, "window.sampleDetail", json!({"sample": "OFFICE_NETWORK"}));
    assert_eq!(w.query_all_by_label("Office network").count(), 2);
    assert!(w.state().element("backstage.sample.detail").is_some());
    run_command(&mut w, "window.sampleDetail", json!({"close": true}));
    assert!(w.state().element("backstage.sample.detail").is_none());
    assert!(w.state().element(&tile("office_network")).is_some(), "the gallery stays");
    let said = w.state_mut().execute("window.sampleDetail", &json!({"sample": "nope"})).unwrap_err().to_string();
    assert!(said.contains("no sample `nope`") && said.contains("office_floor_plan"), "{said}");
    assert!(w.state_mut().execute("window.sampleDetail", &json!({})).unwrap_err().to_string().contains("give `sample`"));
    assert!(w.state_mut().execute("window.sampleDetail", &json!({"sampel": "x"})).is_err());
}

/// The tiles and the pane lie inside the window whatever its size, and where the window is narrow the pane takes the tiles' place.
#[test]
fn the_tiles_and_the_pane_fit_narrow_and_wide_windows() {
    for size in [[1280.0, 800.0], [900.0, 700.0], [700.0, 600.0], [480.0, 480.0], [320.0, 480.0]] {
        let window = Rect::from_min_size(egui::Pos2::ZERO, Vec2::from(size));
        let mut w = samples_page(size);
        let first = rect_of(&w, &tile(IDS[0]));
        assert!(window.contains_rect(first), "{size:?}: {first:?}");
        run_command(&mut w, "window.sampleDetail", json!({"sample": "office_floor_plan"}));
        w.rest();
        let pane = rect_of(&w, "backstage.sample.detail");
        assert!(window.expand(0.5).contains_rect(pane), "{size:?}: the pane {pane:?}");
        for name in ["backstage.sample.open", "backstage.sample.close"] {
            let button = rect_of(&w, name);
            assert!(window.contains_rect(button) && pane.expand(0.5).contains_rect(button), "{size:?}: {name} {button:?} in {pane:?}");
        }
        for id in IDS {
            if let Some(t) = w.state().element(&tile(id)) {
                assert!(!t.rect.intersects(pane), "{size:?}: {id} lies under the pane");
            }
        }
    }
}
