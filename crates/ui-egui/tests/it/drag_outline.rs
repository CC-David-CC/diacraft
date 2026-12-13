//! The preview of a tile dragged over the page shows the outline of the shape the drop makes, also for a master that is a group of members whose paths are
//! `PolylineTo` rows: a bundled crop. The same reading of a polyline is the page's, so a shape a file holds as one is met, moved, resized and drawn in
//! Pan and Zoom as its outline. The pointer is given to egui as a person's would be, and what is checked is what the last frame painted and what a click selects.

use diacraft_testkit::package::shape;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::edit::autoconnect::FLYOUT_DELAY;
use diacraft_ui_egui::edit::scene::Scene;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::theme::Tokens;
use egui::{Pos2, Rect, Shape};
use serde_json::json;

use crate::autoconnect::{arrow, glide, rectangle_at, show_arrows};
use crate::editing::{at, click_at, edit_window, frame_of, shape_ids};
use crate::fixture::{page_with, placed};
use crate::stencils::{Textures, paint, save_png};
use crate::support::{Rest, TempDir, Window, button, fast_window, move_to, press, run_command};

const WIDE: [f32; 2] = [1280.0, 900.0];

/// The point of the page, in inches, the tests drag to.
const TO: (f64, f64) = (5.5, 5.0);

/// What the preview of a drag painted: the box it was drawn at, the pieces of its dashed outline and the triangles of its fill, all inside that box.
struct Preview {
    ghost: Rect,
    dashes: Vec<[Pos2; 2]>,
    fill: Vec<[Pos2; 3]>,
}

fn walk(shape: &Shape, tokens: &Tokens, within: Rect, dashes: &mut Vec<[Pos2; 2]>, fill: &mut Vec<[Pos2; 3]>) {
    match shape {
        Shape::LineSegment { points: [a, b], stroke }
            if stroke.color == tokens.edit_line && within.contains(*a) && within.contains(*b) && a.distance(*b) > 0.01 =>
        {
            dashes.push([*a, *b]);
        }
        Shape::Mesh(mesh) => {
            for [a, b, c] in mesh.indices.as_chunks::<3>().0 {
                let vertex =
                    |n: &u32| mesh.vertices.get(*n as usize).filter(|v| v.color == tokens.edit_fill && within.contains(v.pos)).map(|v| v.pos);
                if let (Some(a), Some(b), Some(c)) = (vertex(a), vertex(b), vertex(c)) {
                    fill.push([a, b, c]);
                }
            }
        }
        Shape::Vec(inner) => inner.iter().for_each(|s| walk(s, tokens, within, dashes, fill)),
        _ => {}
    }
}

fn read_preview(w: &Window) -> Preview {
    let ghost = w.state().tile_ghost_rect().expect("a preview is drawn");
    let tokens = Tokens::get(&w.ctx);
    let (mut dashes, mut fill) = (Vec::new(), Vec::new());
    for clipped in &w.output().shapes {
        walk(&clipped.shape, &tokens, ghost.expand(1.0), &mut dashes, &mut fill);
    }
    Preview { ghost, dashes, fill }
}

/// The bundled stencil that holds the master `name`, looked up in the table so that the crops may be one stencil or several. A stencil of the engine's own, which is in no table, is
/// named as it is.
fn stencil_of(name: &str) -> String {
    if name == "Raised Bed" {
        return "garden-planning".to_owned();
    }
    let holds = |row: &&diacraft_engine::stencil::bundled_rows::Bundled| {
        let mut session = diacraft_engine::Session::new();
        session.execute("stencil.open", &json!({"id": row.id})).unwrap();
        let list = diacraft_ui_egui::stencils::parse(&session.execute("stencil.list", &json!({})).unwrap());
        list.iter().any(|s| s.id == row.id && s.masters.iter().any(|m| m.name == name))
    };
    let found = diacraft_engine::stencil::bundled_rows::rows().iter().find(holds);
    found.unwrap_or_else(|| panic!("no bundled stencil holds {name}")).id.to_owned()
}

/// Turns `w` into a new Raised Bed Garden drawing (1 inch to 1 foot, where a plant with no spacing is 1 inch on paper) at 100%, with the stencil that holds `name` shown and its tiles
/// filtered to those of that name.
fn show_tile(w: &mut Window, name: &str) {
    run_command(w, "file.new", json!({"template": "raised_bed_garden", "units": "us"}));
    run_command(w, "view.zoom", json!({"percent": 100}));
    let stencil = stencil_of(name);
    run_command(w, "stencil.open", json!({"id": stencil}));
    assert!(w.state_mut().show_stencil(&stencil));
    run_command(w, "window.shapeFilter", json!({"query": name}));
}

/// A window on a Raised Bed Garden with the tile of the master `name` in view.
fn window_with(name: &str) -> Window {
    let mut w = edit_window(WIDE);
    show_tile(&mut w, name);
    w
}

/// Presses on the tile `name` and moves to the page point `to`, holding the button.
fn drag_over(w: &mut Window, name: &str, to: (f64, f64)) -> Pos2 {
    let from = w.state().element(&format!("shapes.tile.{name}")).unwrap_or_else(|| panic!("no tile {name}")).rect.center();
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

/// Lets the dragged tile go at `pos` and closes the card the drop asks with. → the shape made.
fn release(w: &mut Window, pos: Pos2) -> u32 {
    let before = shape_ids(w);
    button(w, pos, false);
    w.rest();
    if w.state().element("ask.cancel").is_some() {
        press(w, "ask.cancel");
        w.rest();
    }
    let made: Vec<u32> = shape_ids(w).into_iter().filter(|id| !before.contains(id)).collect();
    assert_eq!(made.len(), 1, "one shape for one drop");
    made[0]
}

/// The box of the shape `id` on paper (lower left and size, inches): its frame in the drawing's units over the page's drawing scale.
fn paper_frame(w: &Window, id: u32) -> (f64, f64, f64, f64) {
    let doc = w.state().session().document().unwrap();
    let per_inch = diacraft_engine::draw::units_per_inch(doc, doc.pages.get(0).unwrap().id);
    let (x, y, width, height) = frame_of(w, id);
    (x / per_inch, y / per_inch, width / per_inch, height / per_inch)
}

/// The screen box of the shape `id`.
fn screen_box(w: &Window, id: u32) -> Rect {
    let (x, y, width, height) = paper_frame(w, id);
    Rect::from_two_pos(at(w, x, y + height), at(w, x + width, y))
}

/// How far across and up the box an outline reaches: the least and the most share of the width and of the height (up from the bottom).
type Reach = ((f32, f32), (f32, f32));

/// The preview holds the outline of a shape and not only its box: dashes well inside the box, reaching as far as the outline of the master does (`reach`), and a fill.
fn assert_outline(p: &Preview, what: &str, reach: Reach) {
    let ghost = p.ghost;
    let inside = p
        .dashes
        .iter()
        .filter(|[a, b]| {
            let mid = *a + (*b - *a) * 0.5;
            ghost.shrink(4.0).contains(mid)
        })
        .count();
    assert!(inside >= 12, "{what}: an outline of more than the box, {inside} of {} pieces are inside {ghost:?}", p.dashes.len());
    let drawn = Rect::from_points(&p.dashes.iter().flatten().copied().collect::<Vec<_>>());
    let ((left, right), (low, high)) = reach;
    let expected = Rect::from_min_max(
        egui::pos2(ghost.left() + left * ghost.width(), ghost.bottom() - high * ghost.height()),
        egui::pos2(ghost.left() + right * ghost.width(), ghost.bottom() - low * ghost.height()),
    );
    // A dash's gap may fall on the farthest point of the outline.
    assert!(
        drawn.min.distance(expected.min) < 5.0 && drawn.max.distance(expected.max) < 5.0,
        "{what}: the outline reaches as the master's does, {drawn:?} for {expected:?} in {ghost:?}"
    );
    let area: f32 = p.fill.iter().map(|[a, b, c]| ((b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y)).abs() / 2.0).sum();
    assert!(area >= 0.05 * ghost.area(), "{what}: a fill, {area} of {}", ghost.area());
}

/// The preview of a drag of `tile` has the shape's outline, at the size and the place the drop makes. The reach of a crop's outline is read from the rings of its master.
fn previews_its_outline(tile: &str, reach: Reach) {
    let mut w = window_with(tile);
    let to = drag_over(&mut w, tile, TO);
    let preview = read_preview(&w);
    assert_outline(&preview, tile, reach);
    let id = release(&mut w, to);
    let dropped = screen_box(&w, id);
    assert!(
        preview.ghost.min.distance(dropped.min) < 1.5 && preview.ghost.max.distance(dropped.max) < 1.5,
        "{tile}: the preview stands where the drop is: {:?} and {dropped:?}",
        preview.ghost
    );
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_dragged_crop_shows_its_outline_where_it_will_stand() {
    previews_its_outline("Carrot", ((0.032, 0.972), (0.009, 0.992)));
}

#[test]
fn a_second_dragged_crop_shows_its_outline_where_it_will_stand() {
    previews_its_outline("Beet", ((0.211, 0.788), (0.0, 0.998)));
}

/// The shape that works: the same check passes for a Raised Bed, whose paths are `LineTo` rows.
#[test]
fn a_dragged_raised_bed_shows_its_outline_where_it_will_stand() {
    previews_its_outline("Raised Bed", ((0.0, 1.0), (0.0, 1.0)));
}

/// Pictures of the preview of two crops and the Raised Bed over the page, written to the folder `CROP_GHOST_SHOTS` names, for a person to look at. Not a test of anything.
#[test]
#[ignore = "writes pictures of drag previews to CROP_GHOST_SHOTS, for a person to look at"]
fn a_look_at_the_drag_previews() {
    let dir = shots();
    for (tile, file) in [("Carrot", "carrot"), ("Beet", "beet"), ("Raised Bed", "raised-bed")] {
        for zoom in [100, 300] {
            let textures = Textures::default();
            let mut w = painted(diacraft_testkit::fixtures::landscape_session(), &textures, 100);
            show_tile(&mut w, tile);
            run_command(&mut w, "view.zoom", json!({"percent": zoom}));
            let to = drag_over(&mut w, tile, TO);
            save_png(&dir.join(format!("{file}-{zoom}-drag.png")), paint(&w, &textures));
            let ghost = w.state().tile_ghost_rect().unwrap();
            println!("{tile} at {zoom}%: ghost {ghost:?}");
            let id = release(&mut w, to);
            save_png(&dir.join(format!("{file}-{zoom}-dropped.png")), paint(&w, &textures));
            println!("{tile} at {zoom}%: dropped {:?}", screen_box(&w, id));
        }
    }
}

// ------------------------------------------------------------------------------------------------------- the pointer's reading of a `PolylineTo`

/// Half a second of frames: the next click is not the second of a double click.
fn pause(w: &mut Window) {
    for _ in 0..30 {
        w.step();
    }
}

/// A drawing of one page with one shape: a 2 by 2 inch box whose outline is a triangle, written as the files write a polyline, from its left corner up to the middle of the top, down to
/// the right corner and back, all in the vertices of one `PolylineTo` that ends where it began. The box's lower left is at (4, 3).
fn triangle_vsdx() -> Vec<u8> {
    let row = r#"<Section N="Geometry" IX="0"><Cell N="NoFill" V="0"/><Row T="RelMoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="PolylineTo" IX="2"><Cell N="X" V="0"/><Cell N="Y" V="0"/><Cell N="A" V="POLYLINE(0,0,0.5,1,1,0)" U="POLYLINE"/></Row></Section>"#;
    page_with(&shape(1, &[placed(4.0, 3.0, 2.0, 2.0), row.to_owned()].concat()))
}

/// A window at 100% on the triangle drawing, read from a file.
fn triangle_window() -> (Window, TempDir) {
    let dir = TempDir::new("polyline-shape");
    let path = crate::fixture::write(dir.path(), "triangle.vsdx", &triangle_vsdx());
    let mut session = diacraft_engine::Session::new();
    session.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    let mut w = fast_window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), WIDE);
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    (w, dir)
}

/// The page's reading holds a polyline longer than the points of a shape's rows, and draws one past a shape's vertices as a straight piece (to where it ends).
#[test]
fn the_reading_holds_a_long_polyline_and_leaves_one_past_the_limit_straight() {
    for (vertices, read) in [(3_000_usize, 3_002), (10_000, 2)] {
        let a: String = (0..vertices).map(|i| format!(",{:.6},0.5", i as f64 / vertices as f64)).collect();
        let row = format!(
            r#"<Section N="Geometry" IX="0"><Row T="RelMoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="PolylineTo" IX="2"><Cell N="X" V="0"/><Cell N="Y" V="0"/><Cell N="A" V="POLYLINE(0,0{a})" U="POLYLINE"/></Row></Section>"#
        );
        let dir = TempDir::new("polyline-long");
        let path = crate::fixture::write(dir.path(), "long.vsdx", &page_with(&shape(1, &[placed(1.0, 1.0, 2.0, 2.0), row].concat())));
        let mut session = diacraft_engine::Session::new();
        session.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
        let doc = session.document().unwrap();
        let page = doc.pages.get(0).unwrap().id;
        let scene = Scene::build(doc, page, session.revision()).unwrap();
        assert_eq!(scene.get(1).unwrap().outline.iter().map(Vec::len).collect::<Vec<_>>(), [read], "{vertices} vertices");
    }
}

/// The points of the outlines the last frame painted with the pen of a drag's preview.
fn ghost_points(w: &Window) -> Vec<Pos2> {
    fn walk(shape: &Shape, tokens: &Tokens, out: &mut Vec<Pos2>) {
        match shape {
            Shape::Path(path) if path.stroke.color == egui::epaint::ColorMode::Solid(tokens.edit_line) && (path.stroke.width - 1.5).abs() < 0.01 => {
                out.extend(path.points.iter().copied());
            }
            Shape::Vec(inner) => inner.iter().for_each(|s| walk(s, tokens, out)),
            _ => {}
        }
    }
    let tokens = Tokens::get(&w.ctx);
    let mut out = Vec::new();
    for clipped in &w.output().shapes {
        walk(&clipped.shape, &tokens, &mut out);
    }
    out
}

/// A press at the screen point `from` and a move to `to`, holding the button.
fn drag_held(w: &mut Window, from: Pos2, to: Pos2) {
    for _ in 0..3 {
        move_to(w, from);
    }
    button(w, from, true);
    for step in 1..=5 {
        move_to(w, from + (to - from) * (step as f32 / 5.0));
    }
    move_to(w, to);
}

/// The ghost of a moved shape with a polyline is its outline, not the single point its end is.
#[test]
fn a_moved_file_shape_with_a_polyline_shows_its_outline() {
    let (mut w, _dir) = triangle_window();
    // The left corner of the triangle, which was met before as it is met now.
    let from = at(&w, 4.0, 3.0);
    let to = at(&w, 7.0, 3.0);
    drag_held(&mut w, from, to);
    let points = ghost_points(&w);
    let apex = at(&w, 8.0, 5.0);
    assert!(points.iter().any(|p| p.distance(apex) < 3.0), "the ghost has the apex of the triangle: {points:?}");
    button(&mut w, to, false);
    w.rest();
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_resized_file_shape_with_a_polyline_shows_its_outline() {
    let (mut w, _dir) = triangle_window();
    w.state_mut().select(&[1]);
    w.rest();
    let corner = at(&w, 6.0, 5.0);
    let to = at(&w, 8.0, 7.0);
    drag_held(&mut w, corner, to);
    let points = ghost_points(&w);
    // The box grows from 2 by 2 to 4 by 4 about its lower left: the apex goes to (6, 7).
    let apex = at(&w, 6.0, 7.0);
    assert!(points.iter().any(|p| p.distance(apex) < 4.0), "the ghost has the apex of the resized triangle at {apex:?}: {points:?}");
    button(&mut w, to, false);
    w.rest();
    assert_eq!(w.state().ui_panics(), 0);
}

/// A click inside the outline picks the shape, one in its box and outside it picks nothing.
#[test]
fn a_click_meets_a_file_shape_with_a_polyline_where_its_outline_is() {
    let (mut w, _dir) = triangle_window();
    click_at(&mut w, 5.0, 3.6);
    assert_eq!(w.state().selection(), [1], "inside the triangle");
    pause(&mut w);
    click_at(&mut w, 8.0, 7.0);
    assert!(w.state().selection().is_empty(), "empty page");
    pause(&mut w);
    click_at(&mut w, 4.2, 4.8);
    assert!(w.state().selection().is_empty(), "in the box, outside the triangle");
}

/// Pan and Zoom draws the outline and not a line of no length.
#[test]
fn pan_and_zoom_draws_the_outline_of_a_file_shape_with_a_polyline() {
    let (mut w, _dir) = triangle_window();
    run_command(&mut w, "window.pane", json!({"pane": "pan_zoom", "shown": true}));
    w.rest();
    let thumb = w.state().element("pane.pan_zoom.thumb").expect("the picture").rect;
    let tokens = Tokens::get(&w.ctx);
    fn walk(shape: &Shape, color: egui::Color32, thumb: Rect, out: &mut Vec<Vec<Pos2>>) {
        match shape {
            Shape::Path(path) if path.stroke.color == egui::epaint::ColorMode::Solid(color) && path.points.iter().all(|p| thumb.contains(*p)) => {
                out.push(path.points.clone());
            }
            Shape::Vec(inner) => inner.iter().for_each(|s| walk(s, color, thumb, out)),
            _ => {}
        }
    }
    let mut lines = Vec::new();
    for clipped in &w.output().shapes {
        walk(&clipped.shape, tokens.text_dim, thumb, &mut lines);
    }
    assert!(
        lines.iter().any(|line| {
            let reach = Rect::from_points(line);
            line.len() >= 4 && reach.width() > 5.0 && reach.height() > 5.0
        }),
        "a closed triangle: {lines:?}"
    );
}

// ---------------------------------------------------------------------------------------------------------------- a placed crop

/// The middle of the page of the drawings these tests make, which a zoom keeps in view.
const MIDDLE: (f64, f64) = (5.5, 4.25);

/// Drops a Carrot, 1 inch across on paper, with its middle at [`MIDDLE`], and closes the card. → the window and the crop.
fn window_with_a_crop() -> (Window, u32) {
    let mut w = window_with("Carrot");
    let to = drag_over(&mut w, "Carrot", MIDDLE);
    let id = release(&mut w, to);
    w.state_mut().select(&[]);
    w.rest();
    (w, id)
}

/// The place of the share (`x`, `y`) of the box of the shape `id`, in page inches.
fn share(w: &Window, id: u32, x: f64, y: f64) -> (f64, f64) {
    let (left, bottom, width, height) = paper_frame(w, id);
    (left + x * width, bottom + y * height)
}

/// The members of the group `id`, in the group's order.
fn members(w: &Window, id: u32) -> Vec<u32> {
    let doc = w.state().session().document().unwrap();
    doc.pages.get(0).unwrap().shapes.iter().find(|s| s.id == id).unwrap().children.iter().map(|c| c.id).collect()
}

/// A second click on a selected crop picks the art under the pointer, and one where no art is leaves the crop selected. The places are shares of the box read from the rings of the Carrot
/// master: (0.53, 0.51) is inside its first colour area and (0.82, 0.80) inside its fourth, 0.035 inches or more from every other ring, and (0.79, 0.95) and (0.21, 0.95) are above the
/// art, where no member is (the dates' band is the lower 0.4 of the box). At 300% the pointer reaches 0.017 inches.
#[test]
fn a_second_click_in_a_crop_picks_the_art_under_it_and_one_in_a_gap_keeps_the_crop() {
    let (mut w, id) = window_with_a_crop();
    run_command(&mut w, "view.zoom", json!({"percent": 300}));
    let parts = members(&w, id);
    assert_eq!(parts.len(), 7, "the footprint, five colour areas and the dates");
    for ((x, y), art) in [((0.53, 0.51), parts[1]), ((0.82, 0.80), parts[4])] {
        let (px, py) = share(&w, id, x, y);
        w.state_mut().select(&[]);
        w.rest();
        pause(&mut w);
        click_at(&mut w, px, py);
        assert_eq!(w.state().selection(), [id], "the first click takes the crop at ({x}, {y})");
        pause(&mut w);
        click_at(&mut w, px, py);
        assert_eq!(w.state().selection(), [art], "the second takes the art at ({x}, {y})");
    }
    for (x, y) in [(0.79, 0.95), (0.21, 0.95)] {
        let (px, py) = share(&w, id, x, y);
        w.state_mut().select(&[]);
        w.rest();
        pause(&mut w);
        click_at(&mut w, px, py);
        pause(&mut w);
        click_at(&mut w, px, py);
        assert_eq!(w.state().selection(), [id], "no art at ({x}, {y}): the crop stays");
    }
    assert_eq!(w.state().ui_panics(), 0);
}

/// The ghost of a resized crop holds the outlines of its art.
#[test]
fn a_resized_crop_ghost_holds_its_art() {
    let (mut w, id) = window_with_a_crop();
    w.state_mut().select(&[id]);
    w.rest();
    let (left, bottom, width, height) = paper_frame(&w, id);
    let from = at(&w, left + width, bottom + height);
    let to = at(&w, left + 2.0 * width, bottom + 2.0 * height);
    drag_held(&mut w, from, to);
    let points = ghost_points(&w);
    let boxed = Rect::from_two_pos(at(&w, left, bottom + 2.0 * height), at(&w, left + 2.0 * width, bottom));
    // The upper half of the new box holds art and no band of dates.
    let upper = Rect::from_min_max(boxed.min, egui::pos2(boxed.max.x, boxed.center().y)).shrink(3.0);
    let inside = points.iter().filter(|p| upper.contains(**p)).count();
    assert!(inside >= 40, "{inside} points of the ghost are in the upper half {upper:?}");
    button(&mut w, to, false);
    w.rest();
    assert_eq!(w.state().ui_panics(), 0);
}

// ---------------------------------------------------------------------------------------------------------------------- AutoConnect's preview

/// A window with a rectangle at (4, 4), the stencil of the Carrot shown, and the pointer on the first tile of the flyout of the rectangle's right arrow: the preview of a crop stands on the page.
fn autoconnect_preview_of_a_crop(w: &mut Window) {
    rectangle_at(w, 4.0, 4.0);
    let stencil = stencil_of("Carrot");
    run_command(w, "stencil.open", json!({"id": stencil}));
    assert!(w.state_mut().show_stencil(&stencil));
    w.rest();
    let middle = at(w, 4.0, 4.0);
    show_arrows(w, middle);
    let target = arrow(w, "right");
    glide(w, middle, target);
    w.advance(FLYOUT_DELAY);
    w.step();
    let tile = w
        .state()
        .element("autoconnect.flyout.0")
        .map_or_else(|| w.state().elements().iter().find(|e| e.name.starts_with("autoconnect.flyout.")).expect("a flyout").rect, |e| e.rect);
    glide(w, target, tile.center());
    w.step();
    assert!(w.state().autoconnect_ghost().is_some(), "a preview of a crop");
}

/// AutoConnect's preview of a crop is its outline, read as the drag's preview is.
#[test]
fn an_autoconnect_preview_of_a_crop_shows_its_art() {
    let mut w = edit_window(WIDE);
    autoconnect_preview_of_a_crop(&mut w);
    let (x, y) = w.state().autoconnect_ghost().unwrap();
    let near = Rect::from_center_size(at(&w, x, y), egui::vec2(140.0, 140.0));
    let inside: Vec<Pos2> = ghost_points(&w).into_iter().filter(|p| near.contains(*p)).collect();
    assert!(inside.len() >= 40, "{} points of the preview are near {near:?}", inside.len());
    let reach = Rect::from_points(&inside);
    assert!(reach.width() > 40.0 && reach.height() > 40.0, "spread over the preview: {reach:?}");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A picture of AutoConnect's preview of a crop, written to the folder `CROP_GHOST_SHOTS` names.
#[test]
#[ignore = "writes a picture of AutoConnect's preview to CROP_GHOST_SHOTS, for a person to look at"]
fn a_look_at_the_autoconnect_preview() {
    let dir = shots();
    let textures = Textures::default();
    let mut w = painted(diacraft_testkit::fixtures::landscape_session(), &textures, 100);
    autoconnect_preview_of_a_crop(&mut w);
    save_around(&w, &textures, &dir, "autoconnect", (3.0, 2.8), (7.5, 5.2));
}

// ------------------------------------------------------------------------------------------------------------------------- pictures and costs

/// A painted window of `session` in the light theme at `zoom` percent.
fn painted(session: diacraft_engine::Session, textures: &Textures, zoom: u32) -> Window {
    let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer());
    let mut w = egui_kittest::Harness::builder().with_size(WIDE).with_pixels_per_point(1.0).renderer(textures.clone()).build_eframe(|_| {
        app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline())
    });
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": zoom}));
    w
}

/// The part of the frame `around` the page box `lo` to `hi`, saved as `name`.
fn save_around(w: &Window, textures: &Textures, dir: &std::path::Path, name: &str, lo: (f64, f64), hi: (f64, f64)) {
    let (width, height, frame) = paint(w, textures);
    let area =
        Rect::from_two_pos(at(w, lo.0, hi.1), at(w, hi.0, lo.1)).intersect(Rect::from_min_size(Pos2::ZERO, egui::vec2(width as f32, height as f32)));
    let (x0, y0, x1, y1) = (area.min.x.max(0.0) as usize, area.min.y.max(0.0) as usize, area.max.x.max(0.0) as usize, area.max.y.max(0.0) as usize);
    let pixels: Vec<[f32; 4]> = (y0..y1).flat_map(|y| frame[y * width + x0..y * width + x1].iter().copied()).collect();
    save_png(&dir.join(format!("{name}.png")), (x1 - x0, y1 - y0, pixels));
}

fn shots() -> std::path::PathBuf {
    std::path::PathBuf::from(std::env::var_os("CROP_GHOST_SHOTS").expect("CROP_GHOST_SHOTS names the folder to write to"))
}

/// Pictures of what the pointer's reading draws of a placed crop and of a file shape with a polyline: the move and resize ghosts, the selection after a second click and Pan and Zoom.
#[test]
#[ignore = "writes pictures of the pointer's reading to CROP_GHOST_SHOTS, for a person to look at"]
fn a_look_at_the_page_reading() {
    let dir = shots();
    // A placed crop.
    let textures = Textures::default();
    let mut w = painted(diacraft_testkit::fixtures::landscape_session(), &textures, 100);
    show_tile(&mut w, "Carrot");
    let to = drag_over(&mut w, "Carrot", MIDDLE);
    let id = release(&mut w, to);
    run_command(&mut w, "view.zoom", json!({"percent": 200}));
    w.state_mut().select(&[id]);
    w.rest();
    let (left, bottom, width, height) = paper_frame(&w, id);
    let centre = at(&w, left + width / 2.0, bottom + height * 0.7);
    let aside = at(&w, left + width / 2.0 + 1.2, bottom + height * 0.7);
    drag_held(&mut w, centre, aside);
    save_around(&w, &textures, &dir, "crop-move", (left - 0.3, bottom - 0.3), (left + 2.8, bottom + 1.6));
    button(&mut w, aside, false);
    w.rest();
    run_command(&mut w, "edit.undo", json!({}));
    w.state_mut().select(&[id]);
    w.rest();
    let (from, to) = (at(&w, left + width, bottom + height), at(&w, left + 1.8 * width, bottom + 1.8 * height));
    drag_held(&mut w, from, to);
    save_around(&w, &textures, &dir, "crop-resize", (left - 0.3, bottom - 0.3), (left + 2.4, bottom + 2.4));
    button(&mut w, to, false);
    w.rest();
    // The second click in the art.
    w.state_mut().select(&[]);
    w.rest();
    let (left, bottom, width, height) = paper_frame(&w, id);
    let inside = (left + 0.53 * width, bottom + 0.51 * height);
    click_at(&mut w, inside.0, inside.1);
    pause(&mut w);
    click_at(&mut w, inside.0, inside.1);
    println!("crop {id} members {:?}, selected after two clicks {:?}", members(&w, id), w.state().selection());
    save_around(&w, &textures, &dir, "crop-two-clicks", (left - 0.4, bottom - 0.4), (left + width + 0.4, bottom + height + 0.4));

    // A file shape with a polyline.
    let textures = Textures::default();
    let file = TempDir::new("polyline-look");
    let path = crate::fixture::write(file.path(), "triangle.vsdx", &triangle_vsdx());
    let mut session = diacraft_engine::Session::new();
    session.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    let mut w = painted(session, &textures, 100);
    let around = |w: &Window, textures: &Textures, name: &str| save_around(w, textures, &dir, name, (3.5, 2.5), (8.5, 7.5));
    around(&w, &textures, "triangle-drawn");
    let (from, to) = (at(&w, 4.0, 3.0), at(&w, 6.0, 3.0));
    drag_held(&mut w, from, to);
    around(&w, &textures, "triangle-move");
    button(&mut w, to, false);
    w.rest();
    run_command(&mut w, "edit.undo", json!({}));
    w.state_mut().select(&[1]);
    w.rest();
    let (from, to) = (at(&w, 6.0, 5.0), at(&w, 7.5, 6.5));
    drag_held(&mut w, from, to);
    around(&w, &textures, "triangle-resize");
    button(&mut w, to, false);
    w.rest();
    run_command(&mut w, "edit.undo", json!({}));
    w.state_mut().select(&[]);
    w.rest();
    click_at(&mut w, 5.0, 3.6);
    println!("triangle: a click inside selects {:?}", w.state().selection());
    around(&w, &textures, "triangle-click");
    w.state_mut().select(&[]);
    run_command(&mut w, "window.pane", json!({"pane": "pan_zoom", "shown": true}));
    let thumb = w.state().element("pane.pan_zoom.thumb").expect("the picture").rect;
    let (width, height, frame) = paint(&w, &textures);
    let (x0, y0, x1, y1) = (thumb.min.x as usize, thumb.min.y as usize, (thumb.max.x as usize).min(width), (thumb.max.y as usize).min(height));
    let pixels: Vec<[f32; 4]> = (y0..y1).flat_map(|y| frame[y * width + x0..y * width + x1].iter().copied()).collect();
    save_png(&dir.join("triangle-pan-zoom.png"), (x1 - x0, y1 - y0, pixels));
}

/// The milliseconds one call of `f` takes: the middle of `n` calls.
fn middle_ms(n: usize, mut f: impl FnMut()) -> f64 {
    let mut times: Vec<f64> = (0..n)
        .map(|_| {
            let start = std::time::Instant::now();
            f();
            start.elapsed().as_secs_f64() * 1000.0
        })
        .collect();
    times.sort_by(f64::total_cmp);
    times[times.len() / 2]
}

/// A step of the window and the tessellation of what it drew.
fn frame(w: &mut Window) {
    w.step();
    let shapes = w.output().shapes.clone();
    let _ = w.ctx.tessellate(shapes, 1.0);
}

/// What a page of 400 bundled crops costs the window: the reading of its scene, a hit test, a frame at rest and frames of a resize of one crop and of all of them, and what the
/// outline of each master of the stencil costs for a tile. Prints; asserts nothing.
#[test]
#[ignore = "measures the cost of the pointer's reading of a page of 400 crops, and prints it"]
fn measure_a_page_of_400_crops() {
    let mut session = diacraft_testkit::fixtures::landscape_session();
    // The bundled stencils of crops: every one of the table but the clipart, which has few masters.
    let rows: Vec<_> = diacraft_engine::stencil::bundled_rows::rows().iter().filter(|row| row.masters > 20).collect();
    for row in &rows {
        session.execute("stencil.open", &json!({"id": row.id})).unwrap();
    }
    let stencils = diacraft_ui_egui::stencils::parse(&session.execute("stencil.list", &json!({})).unwrap());
    let crops: Vec<_> = rows.iter().flat_map(|row| stencils.iter().find(|s| s.id == row.id).unwrap().masters.clone()).collect();
    let page = session.document().unwrap().pages.get(0).unwrap().id;
    let steps: Vec<serde_json::Value> = (0..400_usize)
        .map(|i| {
            let (x, y) = (0.5 + (i % 25) as f64 * 0.42, 0.5 + (i / 25) as f64 * 0.49);
            let master = &crops[i % crops.len()];
            json!({"command": "shape.drop", "params": {"master": master.id, "stencil": master.stencil, "page": page, "x": x, "y": y}})
        })
        .collect();
    for half in steps.chunks(200) {
        session.execute("command.batch", &json!({"commands": half, "label": "Plants"})).unwrap();
    }
    let scene = |session: &diacraft_engine::Session| Scene::build(session.document().unwrap(), page, session.revision()).unwrap();
    let built = scene(&session);
    let points: usize = built.items.iter().chain(&built.members).flat_map(|i| i.outline.iter()).map(Vec::len).sum();
    println!("shapes {} members {} outline points {points}", built.items.len(), built.members.len());
    println!("scene build: {:.2} ms", middle_ms(21, || drop(scene(&session))));

    // A thousand places over the page, the same for every run: what a click and the second click on a crop ask.
    let places: Vec<(f64, f64)> = (0..1000_u64)
        .map(|i| {
            let (a, b) = ((i * 7919 + 13) % 1000, (i * 104_729 + 7) % 1000);
            (a as f64 / 1000.0 * 11.0, b as f64 / 1000.0 * 8.5)
        })
        .collect();
    let mut found = 0;
    let hit = middle_ms(11, || {
        found = places.iter().filter(|p| built.hit(**p, 0.03).is_some()).count();
    });
    println!("hit: {:.2} us each ({found} of 1000 met)", hit);
    let mut deeper = 0;
    let child = middle_ms(11, || {
        deeper = places.iter().filter(|p| built.hit(**p, 0.03).and_then(|top| built.hit_child(top.id, **p, 0.03)).is_some()).count();
    });
    println!("hit and member: {:.2} us each ({deeper} members met)", child);

    let mut w = fast_window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), WIDE);
    w.rest();
    run_command(&mut w, "view.fitPage", json!({}));
    let first = shape_ids(&w)[0];
    w.state_mut().select(&[]);
    println!("frame at rest: {:.2} ms", middle_ms(21, || frame(&mut w)));
    for (what, ids) in [("one crop", vec![first]), ("all 400", shape_ids(&w))] {
        w.state_mut().select(&ids);
        w.rest();
        let from =
            crate::selection_look::handles(&w).into_iter().map(|(c, _)| c).max_by(|a, b| (a.x - a.y).total_cmp(&(b.x - b.y))).expect("a handle");
        let to = from + egui::vec2(30.0, -30.0);
        drag_held(&mut w, from, to);
        let mut step = 0.0_f32;
        let ms = middle_ms(21, || {
            step = if step > 0.5 { 0.0 } else { 1.0 };
            w.input_mut().events.push(egui::Event::PointerMoved(to + egui::vec2(step, 0.0)));
            frame(&mut w);
        });
        println!("frame of a resize of {what}: {ms:.2} ms ({} outline points drawn)", ghost_points(&w).len());
        w.input_mut().events.push(egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        });
        w.step();
        button(&mut w, to, false);
        w.rest();
    }

    // The outline of a tile or a drag's preview: each master dropped on the scratch drawing and read.
    let mut scratches: Vec<_> = rows
        .iter()
        .map(|row| (row.id, diacraft_ui_egui::stencils::Scratch::open_bundled(row.id, &diacraft_engine::Session::new()).unwrap()))
        .collect();
    let mut times: Vec<(f64, &str)> = crops
        .iter()
        .map(|m| {
            let scratch = &mut scratches.iter_mut().find(|(id, _)| m.stencil.as_deref() == Some(*id)).unwrap().1;
            let start = std::time::Instant::now();
            let figure = scratch.figure(m);
            assert!(figure.is_some(), "{}", m.name);
            (start.elapsed().as_secs_f64() * 1000.0, m.name.as_str())
        })
        .collect();
    times.sort_by(|a, b| b.0.total_cmp(&a.0));
    let total: f64 = times.iter().map(|t| t.0).sum();
    println!("figures of {} masters: {total:.0} ms in all, middle {:.2} ms, slowest {:?}", times.len(), times[times.len() / 2].0, &times[..3]);
}
