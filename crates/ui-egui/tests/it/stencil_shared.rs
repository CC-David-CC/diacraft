//! **The preview of a bundled stencil's master reads the stencil the window holds**: the window draws a master's outline from a session of its own, which takes the model the
//! window's session has read and does not read it a second time, and lets it go with a new drawing. The crops, whose stencil holds Carrot, are the large bundled stencil the second read cost.
//! The stencil keeps its file's bytes and reads a master when it is asked for: what it takes is its document part, its listing and the masters last used.

use std::sync::{Arc, OnceLock, Weak};

use diacraft_engine::Session;
use diacraft_engine::stencil::{OpenedStencil, bundled_rows, models_parsed};
use diacraft_ui_egui::stencils::{MasterInfo, Scratch, parse};
use serde_json::json;

use crate::editing::{at, edit_window, edit_window_with, key, shape_ids};
use crate::saving::ctrl;
use crate::stencil_files::picker;
use crate::support::{Rest, TempDir, Window, button, move_to, press, run_command};

/// Crops that stay in the bundled stencil whatever it is split into.
const NAMED: [&str; 4] = ["Carrot", "Beet", "Bibb Lettuce", "Cherry Bell Radish"];
const WIDE: [f32; 2] = [1280.0, 900.0];

const CHILD: &str = "DIACRAFT_UI_SHARE_CHILD";

/// Whether this is the process of its own the test `name` runs in; where it is not, runs it in one and fails if it fails. The memory the open stencils take is a total of the
/// process (`memory::held`), which the other tests of this binary would move.
fn alone(name: &str) -> bool {
    if std::env::var(CHILD).is_ok_and(|child| child == name) {
        return true;
    }
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", &format!("stencil_shared::{name}"), "--nocapture", "--test-threads=1"])
        .env(CHILD, name)
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success() && stdout.contains("1 passed"), "the child failed:\n{stdout}\n{}", String::from_utf8_lossy(&out.stderr));
    false
}

/// The id of the bundled stencil that holds Carrot, found in the table, so that no test names one stencil of crops.
fn crops_id() -> &'static str {
    static ID: OnceLock<&str> = OnceLock::new();
    ID.get_or_init(|| {
        let holds_carrot = |id: &&str| {
            let mut s = Session::new();
            s.execute("stencil.open", &json!({"id": id})).is_ok()
                && s.stencils().bundled_open(id).is_some_and(|stencil| stencil.find("Carrot").is_some())
        };
        bundled_rows::rows().iter().map(|row| row.id).find(holds_carrot).expect("a bundled stencil holds Carrot")
    })
}

/// Opens the bundled stencil `id` in the window and shows it.
fn open_in_window(w: &mut Window, id: &str) {
    run_command(w, "stencil.open", json!({"id": id}));
    assert!(w.state_mut().show_stencil(id));
    w.rest();
}

/// A window with a drawing and the crops open and shown.
fn crops_window() -> Window {
    let mut w = edit_window(WIDE);
    open_in_window(&mut w, crops_id());
    w
}

/// The masters of the stencil `id` as `session` lists them.
fn masters_of(session: &mut Session, id: &str) -> Vec<MasterInfo> {
    let list = session.execute("stencil.list", &json!({})).unwrap();
    parse(&list).into_iter().find(|s| s.id == id).expect("the stencil is listed").masters
}

/// The name of the first master of the stencil `id`, whose tile the window draws without scrolling.
fn first_master(w: &mut Window, id: &str) -> String {
    let list = w.state_mut().execute("stencil.list", &json!({})).unwrap();
    parse(&list).iter().find(|s| s.id == id).expect("the stencil is listed").masters[0].name.clone()
}

/// The window's own model of the stencil `id`.
fn model<'w>(w: &'w Window, id: &str) -> &'w Arc<OpenedStencil> {
    w.state().session().stencils().get(id).expect("the window has the stencil open")
}

/// Presses the tile of `name` and carries the pointer to the page point (x, y) without letting go: the preview of the drop is drawn. → the screen point.
fn pick_up(w: &mut Window, name: &str, x: f64, y: f64) -> egui::Pos2 {
    let from = w.state().element(&format!("shapes.tile.{name}")).expect("the tile is drawn").rect.center();
    let to = at(w, x, y);
    for _ in 0..3 {
        move_to(w, from);
    }
    button(w, from, true);
    for step in 1..=5 {
        move_to(w, from + (to - from) * (step as f32 / 5.0));
    }
    for _ in 0..3 {
        move_to(w, to);
    }
    assert!(w.state().tile_ghost_rect().is_some(), "the preview is up");
    to
}

/// Lets go at `to`, and closes the card that asks for the new plant's data.
fn let_go(w: &mut Window, to: egui::Pos2) {
    button(w, to, false);
    w.rest();
    if w.state().element("ask.cancel").is_some() {
        press(w, "ask.cancel");
        w.rest();
    }
}

fn drag_first(w: &mut Window, id: &str, x: f64, y: f64) {
    let name = first_master(w, id);
    let before = shape_ids(w).len();
    let to = pick_up(w, &name, x, y);
    let_go(w, to);
    assert_eq!(shape_ids(w).len(), before + 1, "the drag placed a shape");
}

/// **The first drag reads no second copy of the stencil**: the preview, which the first drag draws, takes the window's model: it is held twice and its bytes are read no second time.
#[test]
fn the_first_drag_of_a_crop_makes_no_second_copy_of_the_stencil() {
    if !alone("the_first_drag_of_a_crop_makes_no_second_copy_of_the_stencil") {
        return;
    }
    let mut w = crops_window();
    let name = first_master(&mut w, crops_id());
    assert_eq!(w.state().scratch_opens(), 0, "the tiles show the masters' icons, and read nothing again");
    assert_eq!(Arc::strong_count(model(&w, crops_id())), 1);
    let parsed = models_parsed();

    let to = pick_up(&mut w, &name, 3.0, 5.0);
    assert_eq!(w.state().scratch_opens(), 1, "the preview read the master's outline from a session of its own");
    assert_eq!(Arc::strong_count(model(&w, crops_id())), 2, "which holds the window's model");
    assert_eq!(models_parsed(), parsed, "and the stencil was not read again");

    let_go(&mut w, to);
    assert_eq!(models_parsed(), parsed, "nor by the drop");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The figure of a crop is what it is from a stencil read afresh, and a session that takes the window's model reads nothing.
#[test]
fn the_outline_of_a_crop_from_the_shared_stencil_is_the_one_a_fresh_read_gives() {
    if !alone("the_outline_of_a_crop_from_the_shared_stencil_is_the_one_a_fresh_read_gives") {
        return;
    }
    let crops = crops_id();
    let mut holder = Session::new();
    holder.execute("stencil.open", &json!({"id": crops})).unwrap();
    let listed = masters_of(&mut holder, crops);
    let mut masters: Vec<MasterInfo> = listed.iter().take(3).cloned().collect();
    masters.extend(NAMED.iter().map(|name| listed.iter().find(|m| m.name == *name).unwrap_or_else(|| panic!("{name} is a crop")).clone()));

    let parsed = models_parsed();
    let mut shared = Scratch::open_bundled(crops, &holder).expect("the scratch session opens");
    let holders = holder.stencils().bundled_open(crops).map(Arc::strong_count);
    assert_eq!((holders, models_parsed()), (Some(2), parsed), "the scratch session holds the holder's stencil, and nothing was read again");
    let from_shared: Vec<_> = masters.iter().map(|m| shared.figure(m)).collect();
    drop(shared);

    // A window's session that does not have it open: the bytes are read, as before.
    let mut fresh = Scratch::open_bundled(crops, &Session::new()).expect("the scratch session opens");
    for (master, shared) in masters.iter().zip(&from_shared) {
        let read = fresh.figure(master);
        assert!(read.is_some(), "{}: an outline to compare", master.name);
        assert_eq!(*shared, read, "{}", master.name);
    }
}

/// **File > New releases the stencil's memory**: the new drawing closes the window's copy, and the scratch session must not keep the model alive.
#[test]
fn file_new_releases_the_stencils_memory() {
    if !alone("file_new_releases_the_stencils_memory") {
        return;
    }
    let mut w = crops_window();
    drag_first(&mut w, crops_id(), 3.0, 5.0);
    let cost = w.state().session().stencils().memory_bytes();
    let held: Weak<OpenedStencil> = Arc::downgrade(model(&w, crops_id()));
    let holding = diacraft_engine::memory::held();
    assert!(holding >= cost);

    run_command(&mut w, "file.new", json!({}));
    assert!(w.state().session().stencils().get(crops_id()).is_none(), "the new drawing has it closed");
    assert!(held.upgrade().is_none(), "and nothing holds the model");
    let left = diacraft_engine::memory::held();
    assert!(holding.saturating_sub(left) >= cost, "the memory is given back: {holding} held before, {left} after, the model {cost}");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Closing the stencil lets the model go, opening it again is shared again, and a drawing opened by a program in the same session keeps its model and lets the sessions that draw
/// tiles go.
#[test]
fn closing_the_stencil_and_opening_it_again_keeps_one_copy() {
    if !alone("closing_the_stencil_and_opening_it_again_keeps_one_copy") {
        return;
    }
    let dir = TempDir::new("shared-stencil-again");
    let drawing = dir.file("beds.diacraft");
    let mut w = crops_window();
    drag_first(&mut w, crops_id(), 3.0, 5.0);
    let first: Weak<OpenedStencil> = Arc::downgrade(model(&w, crops_id()));
    run_command(&mut w, "stencil.close", json!({"id": crops_id()}));
    assert!(first.upgrade().is_none(), "closing it lets the model go");

    open_in_window(&mut w, crops_id());
    drag_first(&mut w, crops_id(), 5.0, 5.0);
    assert_eq!(Arc::strong_count(model(&w, crops_id())), 2, "the preview takes the model of the second opening");

    run_command(&mut w, "file.save_as", json!({"path": drawing.to_str().unwrap()}));
    run_command(&mut w, "file.open", json!({"path": drawing.to_str().unwrap()}));
    assert_eq!(Arc::strong_count(model(&w, crops_id())), 1, "the session that drew tiles is let go with the old drawing");
    assert_eq!(w.state().ui_panics(), 0);
}

/// File > Open reads the drawing in a session of its own, with a model of its own: the one of the window before it is gone, and the next preview shares the new one. The lighter of
/// the bundled stencils, which a drawing that names it opens again.
#[test]
fn file_open_leaves_one_copy() {
    if !alone("file_open_leaves_one_copy") {
        return;
    }
    let light = bundled_rows::rows().iter().min_by_key(|row| row.masters).expect("a bundled stencil").id;
    let dir = TempDir::new("shared-stencil-open");
    let drawing = dir.file("beds.diacraft");
    let picked = drawing.clone();
    let mut w = edit_window_with(WIDE, move |app| app.with_file_picker(picker(picked)));
    open_in_window(&mut w, light);
    drag_first(&mut w, light, 3.0, 5.0);
    run_command(&mut w, "file.save_as", json!({"path": drawing.to_str().unwrap()}));
    let before: Weak<OpenedStencil> = Arc::downgrade(model(&w, light));

    key(&mut w, egui::Key::F12, ctrl());
    w.rest();
    assert!(before.upgrade().is_none(), "the drawing was read in a session of its own, and the old model is gone with the one before it");
    assert!(w.state_mut().show_stencil(light), "the drawing names it, and it is open again");
    w.rest();
    drag_first(&mut w, light, 6.0, 3.0);
    assert_eq!(Arc::strong_count(model(&w, light)), 2);
    assert_eq!(w.state().ui_panics(), 0);
}
