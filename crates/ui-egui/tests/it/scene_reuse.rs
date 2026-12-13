//! What the pointer's scene costs after one change of a page of 400 bundled crops, counted: a scene built from the last one reads the shapes that changed and a
//! bounded part, and what it gives is what a scene built from nothing gives, down to every number.
//!
//! The counts are those of `diacraft_doc::work` (the rows and sections the resolver walked and the shapes taken out of lists) and the scene's own count of the shapes it read from
//! cells ([`Scene::reads`]): a count does not move with the load on the machine, as a time does. No test here asserts a time.

use diacraft_doc::work;
use diacraft_engine::Session;
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::edit::scene::Scene;
use serde_json::json;

use diacraft_testkit::package::shape;

use crate::editing::{click_at, frame_of, shape_ids};
use crate::fixture::{page_with, placed};
use crate::support::{Rest, TempDir, fast_window, run_command};

/// What the resolver and the lists did, since the counts were last reset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Cost {
    rows: u64,
    sections: u64,
    lists: u64,
}

fn cost() -> Cost {
    Cost { rows: work::rows_merged(), sections: work::sections_merged(), lists: work::list_reads() }
}

/// A session whose page holds `n` bundled crops, dropped in rows on a grid, the crops of every bundled stencil that has many masters in turn.
fn session_of_crops(n: usize) -> (Session, u32, Vec<serde_json::Value>) {
    let mut session = diacraft_testkit::fixtures::landscape_session();
    let rows: Vec<_> = diacraft_engine::stencil::bundled_rows::rows().iter().filter(|row| row.masters > 20).collect();
    for row in &rows {
        session.execute("stencil.open", &json!({"id": row.id})).unwrap();
    }
    let stencils = diacraft_ui_egui::stencils::parse(&session.execute("stencil.list", &json!({})).unwrap());
    let crops: Vec<_> = rows.iter().flat_map(|row| stencils.iter().find(|s| s.id == row.id).unwrap().masters.clone()).collect();
    let page = session.document().unwrap().pages.get(0).unwrap().id;
    let steps: Vec<serde_json::Value> = (0..n)
        .map(|i| {
            let (x, y) = (0.5 + (i % 25) as f64 * 0.42, 0.5 + (i / 25) as f64 * 0.49);
            let master = &crops[i % crops.len()];
            json!({"command": "shape.drop", "params": {"master": master.id, "stencil": master.stencil, "page": page, "x": x, "y": y}})
        })
        .collect();
    for part in steps.chunks(200) {
        session.execute("command.batch", &json!({"commands": part, "label": "Plants"})).unwrap();
    }
    let kinds = crops.iter().map(|m| json!({"master": m.id, "stencil": m.stencil, "page": page})).collect();
    (session, page, kinds)
}

/// The scene the window makes after a change: from the one it held.
fn next_scene(session: &Session, page: u32, held: &Scene) -> Scene {
    Scene::build_after(Some(held), session.document().unwrap(), page, session.revision()).unwrap()
}

/// The scene made from nothing.
fn fresh_scene(session: &Session, page: u32) -> Scene {
    Scene::build(session.document().unwrap(), page, session.revision()).unwrap()
}

/// Every number of two scenes is the same: the items and the members, what is left unread, and what every lookup by `ID` answers.
fn assert_same(next: &Scene, fresh: &Scene, what: &str) {
    assert!(next.items == fresh.items, "{what}: the items differ");
    assert!(next.members == fresh.members, "{what}: the members differ");
    assert_eq!((next.page, next.unread, next.per_inch.to_bits()), (fresh.page, fresh.unread, fresh.per_inch.to_bits()), "{what}");
    for item in fresh.items.iter().chain(&fresh.members) {
        assert!(next.get(item.id) == fresh.get(item.id), "{what}: shape {} is not the same by its ID", item.id);
        assert_eq!(next.root_of(item.id), fresh.root_of(item.id), "{what}: shape {}", item.id);
        assert_eq!(next.selectable(item.id), fresh.selectable(item.id), "{what}: shape {}", item.id);
    }
}

/// The shapes a top-level shape holds at any depth, from the scene that read them.
fn members_of(scene: &Scene, top: u32) -> usize {
    scene.members.iter().filter(|member| scene.root_of(member.id) == Some(top)).count()
}

/// A repeated small change of a page of 400 crops: the same crop is moved a quarter of an inch, and the scene is made again each time. What the build after a move walks is a part of
/// what the first build walked, the same each time, and the shapes it reads from cells are the crop and the art it holds.
#[test]
fn a_scene_made_after_a_move_of_one_crop_reads_that_crop_alone() {
    let (mut session, page, _) = session_of_crops(400);
    work::reset();
    let started = std::time::Instant::now();
    let mut held = fresh_scene(&session, page);
    let took = started.elapsed();
    let first = cost();
    eprintln!("first build: {first:?}, {} shapes, {} members, {:?}, {took:?}", held.items.len(), held.members.len(), held.reads);
    assert!(first.rows > 0 && held.items.len() == 400, "{first:?}");
    assert_eq!((held.reads.read, held.reads.kept), (held.items.len() + held.members.len(), 0), "a scene made from nothing reads every shape");
    let id = held.items[7].id;
    let crop = 1 + members_of(&held, id);
    let total = held.items.len() + held.members.len();
    let mut costs = Vec::new();
    for turn in 0..5 {
        session.execute("shape.move", &json!({"ids": [id], "dx": 0.25, "dy": 0})).unwrap();
        work::reset();
        let started = std::time::Instant::now();
        let next = next_scene(&session, page, &held);
        let took = started.elapsed();
        costs.push(cost());
        // The time is context for a person reading the log: nothing asserts it.
        eprintln!("build {turn} after a move: {:?}, {:?}, {took:?}", costs[turn], next.reads);
        assert_eq!((next.reads.read, next.reads.kept), (crop, total - crop), "move {turn}: the crop and its art are read, and nothing else");
        assert!(costs[turn].rows * 20 <= first.rows, "move {turn}: {:?} against the first build's {first:?}", costs[turn]);
        assert!(costs[turn].sections * 20 <= first.sections, "move {turn}: {:?} against the first build's {first:?}", costs[turn]);
        assert_same(&next, &fresh_scene(&session, page), &format!("move {turn}"));
        held = next;
    }
    assert!(costs.iter().all(|c| *c == costs[0]), "a repeated change costs the same each time: {costs:?}");
}

/// Changes of every kind to a page of 400 crops, which crosses the limit of members the scene reads (5,000): after each, the scene made from the last one is the scene made from nothing.
#[test]
fn a_scene_made_after_each_change_is_the_scene_made_from_nothing() {
    let (mut session, page, _) = session_of_crops(400);
    let mut held = fresh_scene(&session, page);
    let ids: Vec<u32> = held.items.iter().map(|item| item.id).collect();
    let member = held.members[3].id;
    let changes: Vec<(&str, &str, serde_json::Value)> = vec![
        ("move the first crop", "shape.move", json!({"ids": [ids[0]], "dx": 0.5, "dy": 0.25})),
        ("move a crop in the middle", "shape.move", json!({"ids": [ids[200]], "dx": -0.25, "dy": 0})),
        ("move the last crop", "shape.move", json!({"ids": [ids[399]], "dx": 0.25, "dy": 0.25})),
        ("move two together", "shape.move", json!({"ids": [ids[30], ids[31]], "dx": 0.1, "dy": 0.1})),
        (
            "a group that offers no members",
            "sheet.set_cell",
            json!({"id": ids[5], "page": page, "cell": "SelectMode", "formula": "0", "force": true}),
        ),
        ("set a cell of a member", "sheet.set_cell", json!({"id": member, "page": page, "cell": "Width", "formula": "0.2 in", "force": true})),
        ("delete an early crop", "shape.delete", json!({"ids": [ids[10]]})),
        ("delete a late crop", "shape.delete", json!({"ids": [ids[390]]})),
        ("undo", "edit.undo", json!({})),
        ("undo again", "edit.undo", json!({})),
        ("redo", "edit.redo", json!({})),
    ];
    for (what, command, params) in changes {
        session.execute(command, &params).unwrap_or_else(|e| panic!("{what}: {e:?}"));
        let next = next_scene(&session, page, &held);
        eprintln!("{what}: {:?}", next.reads);
        assert_same(&next, &fresh_scene(&session, page), what);
        assert!(next.reads.kept > 0, "{what}: the crops that were not written are copied, {:?}", next.reads);
        held = next;
    }
}

/// A crop of a kind the page does not hold brings its master into the drawing, and the cells of every shape are inherited through the masters: no shape is copied from the scene before, and
/// every one is read. The crop after it, of a kind the page holds now, is copied for all the others.
#[test]
fn a_scene_after_a_new_master_reads_every_shape_once() {
    let (mut session, page, kinds) = session_of_crops(40);
    let mut held = fresh_scene(&session, page);
    let total = held.items.len() + held.members.len();
    let mut drop = kinds.last().unwrap().as_object().unwrap().clone();
    drop.extend([("x".to_owned(), json!(9.0)), ("y".to_owned(), json!(7.0))]);
    session.execute("shape.drop", &serde_json::Value::Object(drop.clone())).unwrap();
    let next = next_scene(&session, page, &held);
    assert_eq!(next.reads.kept, 0, "a new master: nothing is copied, {:?}", next.reads);
    assert!(next.reads.read > total, "{:?}", next.reads);
    assert_same(&next, &fresh_scene(&session, page), "a crop of a new kind");
    held = next;
    drop.extend([("x".to_owned(), json!(9.5)), ("y".to_owned(), json!(7.0))]);
    session.execute("shape.drop", &serde_json::Value::Object(drop)).unwrap();
    let next = next_scene(&session, page, &held);
    assert_eq!(next.reads.kept, held.items.len() + held.members.len(), "a crop of a kind the page holds: the others are copied, {:?}", next.reads);
    assert_same(&next, &fresh_scene(&session, page), "a second crop of that kind");
}

/// A page that is built in code, so that its cells can be written the way a file leaves them: `F` and no `V`.
fn session_with(built: diacraft_engine::doc::Document) -> Session {
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    s.edit("build", |d| {
        *d = built;
        Ok(())
    })
    .unwrap();
    s
}

/// A shape whose pin is a formula that reads another shape, and no saved value, is read again after the other moves: what it gives depends on cells that are not its own.
#[test]
fn a_shape_whose_pin_reads_another_shape_is_read_again_when_the_other_moves() {
    use diacraft_engine::doc::{Cell, CellAddr};
    let page = PageBuilder::new()
        .cell("PageWidth", "10")
        .cell("PageHeight", "10")
        .shape(
            ShapeBuilder::new(1)
                .cell("PinX", "2")
                .cell("PinY", "2")
                .cell("Width", "1")
                .cell("Height", "1")
                .cell("LocPinX", "0.5")
                .cell("LocPinY", "0.5"),
        )
        .shape(
            ShapeBuilder::new(2)
                .set(CellAddr::direct("PinX"), Cell::with_formula("Sheet.1!PinX+1", None))
                .cell("PinY", "2")
                .cell("Width", "1")
                .cell("Height", "1")
                .cell("LocPinX", "0.5")
                .cell("LocPinY", "0.5"),
        )
        .shape(
            ShapeBuilder::new(3)
                .cell("PinX", "6")
                .cell("PinY", "6")
                .cell("Width", "1")
                .cell("Height", "1")
                .cell("LocPinX", "0.5")
                .cell("LocPinY", "0.5"),
        );
    let mut session = session_with(DocBuilder::new().page(1, page).build());
    let page = session.document().unwrap().pages.get(0).unwrap().id;
    let held = fresh_scene(&session, page);
    assert!((held.get(2).unwrap().pin.0 - 3.0).abs() < 1e-9, "the formula is worked out: {:?}", held.get(2).map(|i| i.pin));
    session.execute("shape.move", &json!({"ids": [1], "dx": 2.0, "dy": 0})).unwrap();
    let next = next_scene(&session, page, &held);
    assert!((next.get(2).unwrap().pin.0 - 5.0).abs() < 1e-9, "the shape that reads shape 1 moved with it: {:?}", next.get(2).map(|i| i.pin));
    assert_eq!(next.reads.read, 2, "the shape that moved and the one that reads it; shape 3 is copied: {:?}", next.reads);
    assert_same(&next, &fresh_scene(&session, page), "a pin that reads another shape");
}

/// The window makes its scene after a change from the one it held (`ensure_scene`): a click after a move of one crop of a page of 400 walks a small part of the rows that the first click,
/// which made the scene, walked. The work counted is everything the test's thread did from before the move to the end of the click: the engine's move, the frames, the scene.
#[test]
fn the_window_makes_the_scene_after_a_move_from_the_one_it_held() {
    let (session, _, _) = session_of_crops(400);
    let mut w = fast_window(DiacraftApp::new(session, None), [1280.0, 900.0]);
    w.rest();
    run_command(&mut w, "view.fitPage", json!({}));
    let id = shape_ids(&w)[7];
    let (x, y, width, height) = frame_of(&w, id);
    let middle = (x + width / 2.0, y + height / 2.0);
    work::reset();
    click_at(&mut w, middle.0, middle.1);
    let first = cost();
    work::reset();
    run_command(&mut w, "shape.move", json!({"ids": [id], "dx": 0.0, "dy": 0.0625}));
    let moved = cost();
    w.rest();
    let rested = cost();
    click_at(&mut w, middle.0, middle.1 + 0.0625);
    let after = cost();
    eprintln!("the first click: {first:?}; the move: {moved:?}, then the frames: {rested:?}, then the click: {after:?}");
    assert!(first.rows > 10_000, "the first click made the scene of 400 crops: {first:?}");
    assert!(after.rows * 20 <= first.rows, "after a move: {after:?}, against the first click's {first:?}");
    assert!(after.sections * 20 <= first.sections, "after a move: {after:?}, against the first click's {first:?}");
}

/// A page whose shapes are polylines of 7,000 vertices: the page's room for vertices (1,000,000) runs out at the 143rd, and the shapes after it are straight pieces.
fn polyline_page(shapes: u32) -> (Session, u32, TempDir) {
    let vertices = 7_000_usize;
    let a: String = (0..vertices).map(|i| format!(",{:.6},0.5", i as f64 / vertices as f64)).collect();
    let row = format!(
        r#"<Section N="Geometry" IX="0"><Row T="RelMoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="PolylineTo" IX="2"><Cell N="X" V="0"/><Cell N="Y" V="0"/><Cell N="A" V="POLYLINE(0,0{a})" U="POLYLINE"/></Row></Section>"#
    );
    let all: String = (1..=shapes)
        .map(|id| shape(id, &[placed(0.5 + f64::from(id % 20) * 0.5, 0.5 + f64::from(id / 20) * 0.5, 0.4, 0.4), row.clone()].concat()))
        .collect();
    let dir = TempDir::new("polyline-room");
    let path = crate::fixture::write(dir.path(), "room.vsdx", &page_with(&all));
    let mut session = Session::new();
    session.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    let page = session.document().unwrap().pages.get(0).unwrap().id;
    (session, page, dir)
}

/// The vertices of constructors that a page shares run out part of the way down the page: a shape whose read the room bound is copied only where the room is what it was, and the
/// shapes after one that a change took out of the room are read again, as they would be from nothing.
#[test]
fn a_scene_after_a_change_on_a_page_that_ran_out_of_room_for_vertices_is_the_scene_made_from_nothing() {
    let (mut session, page, _dir) = polyline_page(150);
    let mut held = fresh_scene(&session, page);
    let long = |scene: &Scene, id: u32| scene.get(id).unwrap().outline.iter().map(Vec::len).max().unwrap();
    assert!(long(&held, 1) > 7_000 && long(&held, 150) <= 3, "the room ran out: {} and {}", long(&held, 1), long(&held, 150));
    let changes = [
        ("move the first", "shape.move", json!({"ids": [1], "dx": 0.25, "dy": 0.0})),
        ("move one near the end of the room", "shape.move", json!({"ids": [140], "dx": 0.25, "dy": 0.0})),
        ("move one after the room ran out", "shape.move", json!({"ids": [149], "dx": 0.25, "dy": 0.0})),
        ("delete the first, which gives its vertices back", "shape.delete", json!({"ids": [1]})),
        ("delete another", "shape.delete", json!({"ids": [60]})),
        ("undo", "edit.undo", json!({})),
        ("undo again", "edit.undo", json!({})),
    ];
    for (what, command, params) in changes {
        session.execute(command, &params).unwrap_or_else(|e| panic!("{what}: {e:?}"));
        let next = next_scene(&session, page, &held);
        eprintln!("{what}: {:?}", next.reads);
        assert_same(&next, &fresh_scene(&session, page), what);
        held = next;
    }
    assert!(held.reads.kept > 0, "{:?}", held.reads);
}

/// A connector's glue is the page's `Connect` rows, read at every build and not copied: a connector that is copied has the glue of the page now.
#[test]
fn the_glue_of_a_connector_that_is_copied_is_the_glue_of_the_page_now() {
    let mut session = diacraft_testkit::fixtures::landscape_session();
    let page = session.document().unwrap().pages.get(0).unwrap().id;
    let mut put = |x: f64, y: f64| -> u32 {
        let made = session.execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": x, "y": y})).unwrap();
        u32::try_from(made["id"].as_u64().unwrap()).unwrap()
    };
    let (a, b, c) = (put(2.0, 2.0), put(5.0, 2.0), put(5.0, 5.0));
    let first = session.execute("connector.add", &json!({"from": {"id": a}, "to": {"id": b}})).unwrap();
    let second = session.execute("connector.add", &json!({"from": {"id": b}, "to": {"id": c}})).unwrap();
    let (first, second) = (first["id"].as_u64().unwrap(), second["id"].as_u64().unwrap());
    let mut held = fresh_scene(&session, page);
    assert!(held.items.iter().any(|item| item.glue.iter().all(Option::is_some)), "a connector is glued at both ends");
    let changes = [
        ("move a glued shape", "shape.move", json!({"ids": [c], "dx": 1.0, "dy": 0.0})),
        ("delete a connector", "shape.delete", json!({"ids": [first]})),
        ("undo", "edit.undo", json!({})),
        ("delete the other", "shape.delete", json!({"ids": [second]})),
        ("delete a glued shape", "shape.delete", json!({"ids": [b]})),
        ("undo", "edit.undo", json!({})),
    ];
    for (what, command, params) in changes {
        session.execute(command, &params).unwrap_or_else(|e| panic!("{what}: {e:?}"));
        let next = next_scene(&session, page, &held);
        assert_same(&next, &fresh_scene(&session, page), what);
        held = next;
    }
}
