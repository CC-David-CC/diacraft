//! The Embellishments stencil in the Shapes window, driven as a person drives it in a headless pane: More Shapes, the General category, the tiles, the search box and a drag
//! onto the page. The stencil is closed in a new drawing; listing and searching make no master.

use diacraft_engine::stencil::{builtin_stencil, work};
use egui::{Key, Modifiers};
use serde_json::json;

use crate::editing::{at as page_point, drag_tile_to, edit_window, frame_of, key, type_text};
use crate::support::{Rest, Window, click, drag, elements_named, run_command};

const SIZE: [f32; 2] = [1280.0, 900.0];

fn at(w: &Window, name: &str) -> egui::Pos2 {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center()
}

fn hit(w: &mut Window, name: &str) {
    let pos = at(w, name);
    click(w, pos);
    w.rest();
}

fn tile_names(w: &Window) -> Vec<String> {
    let mut tiles = elements_named(w, "shapes.tile.");
    tiles.sort_by(|a, b| a.1.min.y.total_cmp(&b.1.min.y).then(a.1.min.x.total_cmp(&b.1.min.x)));
    tiles.into_iter().map(|(n, ..)| n.trim_start_matches("shapes.tile.").to_owned()).collect()
}

fn names() -> Vec<&'static str> {
    builtin_stencil("embellishments").map_or_else(Vec::new, |s| s.masters().iter().map(|m| m.name).collect())
}

/// The names of the masters dropped on the first page, in order, with the number of members of each (0 for a shape of one piece).
fn dropped(w: &Window) -> Vec<(String, usize)> {
    let doc = w.state().session().document().unwrap();
    let page = doc.pages.get(0).unwrap();
    page.shapes.iter().filter_map(|s| Some((s.master.and_then(|m| doc.master(m))?.name.as_deref()?.to_owned(), s.children.len()))).collect()
}

#[test]
fn more_shapes_files_it_under_general_closed_and_a_choice_shows_all_forty_one_tiles_as_outlines() {
    let mut w = edit_window(SIZE);
    assert!(!w.state().window_state().to_string().contains("\"embellishments\""), "closed in a new drawing");
    hit(&mut w, "shapes.more");
    hit(&mut w, "shapes.category.General");
    assert!(w.state().element("shapes.more.Embellishments").is_some(), "under General: {:?}", elements_named(&w, "shapes.more."));
    // It is a stencil in General and no folder of its own, listed once, with no check mark as it is closed; Decorative Shapes stays open beside it.
    assert!(w.state().element("shapes.category.Embellishments").is_none(), "no folder");
    assert!(w.state().element("shapes.open.Embellishments").is_none(), "closed: no check mark");
    assert!(w.state().element("shapes.open.Decorative Shapes").is_some(), "Decorative Shapes is open");
    work::reset();
    hit(&mut w, "shapes.more.Embellishments");
    assert_eq!(w.state().window_state()["stencil"], "embellishments");
    // The menu stays open after the choice: it checks the stencil at once and still lists it once.
    assert!(w.state().element("shapes.open.Embellishments").is_some(), "open now: checked");
    assert_eq!(elements_named(&w, "shapes.more.Embellishments").len(), 1);
    for _ in 0..3 {
        key(&mut w, Key::Escape, Modifiers::NONE);
    }
    w.rest();
    let native = names();
    let mut wanted = vec!["Copper Wake", "Tide Spandrel"];
    wanted.extend(native.into_iter().filter(|name| !matches!(*name, "Copper Wake" | "Tide Spandrel")));

    assert_eq!(wanted.len(), 41);
    let shown = tile_names(&w);
    assert!(
        !shown.is_empty() && wanted.starts_with(&shown.iter().map(String::as_str).collect::<Vec<_>>()),
        "the tiles in view, in the boards' order: {shown:?}"
    );
    // A taller window shows them all, each an outline of its own master.
    let mut tall = edit_window([1280.0, 3600.0]);
    run_command(&mut tall, "stencil.open", json!({ "id": "embellishments" }));
    run_command(&mut tall, "window.stencil", json!({ "stencil": "embellishments" }));
    tall.rest();
    assert_eq!(tile_names(&tall), wanted, "all forty-one tiles");
    for master in builtin_stencil("embellishments").unwrap().masters() {
        assert_eq!(tall.state().tile_art(None, master.id), Some("outline"), "{}: its tile is its own outline", master.id);
        assert!(tall.state().element(&format!("shapes.tile.{}", master.name)).is_some_and(|e| e.enabled), "{}", master.name);
    }
    assert_eq!(w.state().ui_panics() + tall.state().ui_panics(), 0);
}

#[test]
fn a_search_finds_one_in_the_closed_stencil_and_a_drag_drops_it_and_a_group_one() {
    let mut w = edit_window(SIZE);
    work::reset();
    hit(&mut w, "shapes.filter");
    type_text(&mut w, "drift knot");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(w.state().window_state()["shapeSearch"]["matches"], 1);
    assert_eq!(tile_names(&w), ["Drift Knot"]);
    assert!(work::counts().masters <= 1, "only the tile in view is drawn: {:?}", work::counts());
    drag_tile_to(&mut w, "Drift Knot", 4.0, 5.0);
    assert_eq!(dropped(&w), [("Drift Knot".to_owned(), 0)]);
    // A group ornament drags the same way, with its members.
    hit(&mut w, "shapes.search.button");
    hit(&mut w, "shapes.filter");
    type_text(&mut w, "folio seal");
    key(&mut w, Key::Enter, Modifiers::NONE);
    drag_tile_to(&mut w, "Folio Seal", 6.0, 5.0);
    assert_eq!(dropped(&w), [("Drift Knot".to_owned(), 0), ("Folio Seal".to_owned(), 2)]);
    hit(&mut w, "shapes.search.button");
    hit(&mut w, "shapes.filter");
    type_text(&mut w, "quill comma");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(tile_names(&w), ["Quill Comma"]);
    drag_tile_to(&mut w, "Quill Comma", 5.0, 3.0);
    assert_eq!(dropped(&w).last(), Some(&("Quill Comma".to_owned(), 2)));
    let id = *w.state().selection().first().expect("the dropped ornament is selected");
    let (x, y, width, height) = frame_of(&w, id);
    let corner = page_point(&w, x + width, y + height);
    drag(&mut w, corner, egui::vec2(60.0, -36.0));
    w.rest();
    let (_, _, wide, tall) = frame_of(&w, id);
    assert!(wide > width && tall > height, "dragging the corner resizes the ornament");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn searching_the_closed_stencil_by_its_frame_alias_drops_the_native_page_frame() {
    let mut w = edit_window(SIZE);
    hit(&mut w, "shapes.filter");
    type_text(&mut w, "chiseled frame");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(tile_names(&w).contains(&"Dune Keystone".to_owned()));
    drag_tile_to(&mut w, "Dune Keystone", 5.0, 4.0);
    assert_eq!(dropped(&w), [("Dune Keystone".to_owned(), 3)]);
    let id = *w.state().selection().first().unwrap();
    let (_, _, width, height) = frame_of(&w, id);
    assert!((width * 25.4 - 185.0).abs() < 1e-6 && (height * 25.4 - 272.0).abs() < 1e-6);
}
