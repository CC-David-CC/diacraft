//! Add to Group and Remove from Group ("select a shape and the group together, then Add to Group"; "select the group,
//! then click the shape to remove (a second selection inside the group), then Remove from Group"): `shape.add_to_group` and `shape.remove_from_group`, through
//! `Session::execute` as the control channel calls them. Numbers are paper inches on pages of the default scale.
//!
//! What every test holds to is that **a shape draws where it did**, and that a group's frame is the box of its members again after the change.

use diacraft_doc::{CellAddr, Document, Lookup, Owner, Resolver, ShapeRef, SheetRef};
use diacraft_engine::draw::shape_corners;
use diacraft_engine::{EngineError, Session};
use diacraft_render::{Rendered, Renderer, View};
use serde_json::{Value as Json, json};

use crate::edit::{doc, drop_shape, id_of};
use crate::edit_foreign::Dir;
use crate::protect::{box_at, lock};
use crate::{Snapshot, bad_params_msg, blank_session, check_session, run, snapshot};

type P = (f64, f64);

const TOL: f64 = 1.0e-8;

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < TOL
}

fn near_p(a: P, b: P) -> bool {
    near(a.0, b.0) && near(a.1, b.1)
}

fn at(d: &Document, id: u32) -> ShapeRef {
    d.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id} on page 1"))
}

fn shape_of(d: &Document, id: u32) -> &diacraft_doc::Shape {
    d.shape(&at(d, id)).unwrap()
}

/// The `ID`s of the page's top-level shapes, bottom first.
fn top(d: &Document) -> Vec<u32> {
    d.page(1).unwrap().shapes.iter().map(|s| s.id).collect()
}

/// The `ID`s of a shape's members, bottom first.
fn members(d: &Document, id: u32) -> Vec<u32> {
    shape_of(d, id).children.iter().map(|s| s.id).collect()
}

fn corners(d: &Document, id: u32) -> [P; 4] {
    shape_corners(d, 1, id).unwrap_or_else(|| panic!("no shape {id}"))
}

fn assert_corners(what: &str, d: &Document, id: u32, want: [P; 4]) {
    let got = corners(d, id);
    assert!(got.iter().zip(&want).all(|(g, w)| near_p(*g, *w)), "{what}: shape {id} has corners {got:?}, want {want:?}");
}

/// The box that holds some corners: (left, bottom, right, top).
fn bounds(c: &[[P; 4]]) -> (f64, f64, f64, f64) {
    let all: Vec<P> = c.iter().flat_map(|c| c.iter().copied()).collect();
    (
        all.iter().map(|p| p.0).fold(f64::INFINITY, f64::min),
        all.iter().map(|p| p.1).fold(f64::INFINITY, f64::min),
        all.iter().map(|p| p.0).fold(f64::NEG_INFINITY, f64::max),
        all.iter().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max),
    )
}

/// The formula of a cell the shape holds of its own, and its value.
fn local(d: &Document, id: u32, name: &str) -> Option<(Option<String>, Option<String>)> {
    match shape_of(d, id).sheet.lookup(&CellAddr::direct(name)) {
        Lookup::Found(c) => Some((c.formula.text().map(str::to_owned), c.value.as_ref().map(|v| v.text().to_owned()))),
        _ => None,
    }
}

/// A number a cell directly under the shape holds, by inheritance.
fn cell(d: &Document, id: u32, name: &str) -> f64 {
    let found = Resolver::new(d).resolve(&SheetRef::Shape(at(d, id)), &CellAddr::direct(name));
    found.and_then(|f| f.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number())).unwrap_or(0.0)
}

/// The group's box in its parent's frame, from its pin, local pin and size (an unturned group).
fn frame(d: &Document, id: u32) -> (f64, f64, f64, f64) {
    let (x, y) = (cell(d, id, "PinX") - cell(d, id, "LocPinX"), cell(d, id, "PinY") - cell(d, id, "LocPinY"));
    (x, y, x + cell(d, id, "Width"), y + cell(d, id, "Height"))
}

fn assert_frame(what: &str, d: &Document, id: u32, want: (f64, f64, f64, f64)) {
    let got = frame(d, id);
    assert!(
        near(got.0, want.0) && near(got.1, want.1) && near(got.2, want.2) && near(got.3, want.3),
        "{what}: group {id} has the box {got:?}, want {want:?}"
    );
}

const PX_PER_INCH: f64 = 100.0;

fn render(s: &Session) -> Rendered {
    let d = s.document().unwrap();
    Renderer::new().render(d, 1, &View::fit_page(d, 1, PX_PER_INCH).unwrap())
}

fn assert_same_picture(s: &Session, before: &Rendered, what: &str) {
    let now = render(s);
    assert!(now.skipped.is_empty(), "{what}: {:?}", now.skipped);
    assert_eq!((now.width, now.height), (before.width, before.height), "{what}");
    let off = now.rgba_premul.iter().zip(&before.rgba_premul).filter(|(a, b)| a != b).count();
    assert_eq!(off, 0, "{what}: {off} bytes of the picture differ");
}

fn error_of(s: &mut Session, id: &str, params: &Json) -> EngineError {
    s.execute(id, params).expect_err("the command is refused")
}

/// The words of a refusal that changed nothing.
fn refused(s: &mut Session, id: &str, params: Json) -> String {
    let before = snapshot(s);
    let e = error_of(s, id, &params);
    assert_unchanged(s, &before, &format!("{id} {params}"));
    e.to_string()
}

fn assert_unchanged(s: &Session, before: &Snapshot, what: &str) {
    let now = snapshot(s);
    assert_eq!(now.document, before.document, "{what}: the document");
    assert_eq!((now.undo_steps, now.redo_steps, now.revision), (before.undo_steps, before.redo_steps, before.revision), "{what}: no step");
}

fn group(s: &mut Session, ids: &[u32]) -> u32 {
    id_of(&run(s, "shape.group", json!({"ids": ids})))
}

fn add(s: &mut Session, group: u32, ids: &[u32]) -> Json {
    run(s, "shape.add_to_group", json!({"group": group, "ids": ids}))
}

fn remove(s: &mut Session, ids: &[u32]) -> Json {
    run(s, "shape.remove_from_group", json!({"ids": ids}))
}

/// Three 2 by 1 rectangles: `a` at (2, 2), `b` at (5, 2) and `c` at (9, 6).
fn three() -> (Session, u32, u32, u32) {
    let mut s = blank_session();
    let a = box_at(&mut s, 2.0, 2.0);
    let b = box_at(&mut s, 5.0, 2.0);
    let c = box_at(&mut s, 9.0, 6.0);
    (s, a, b, c)
}

// ---- shape.add_to_group ----------------------------------------------------------------------------------------------------------

#[test]
fn a_shape_added_to_a_group_is_its_front_member_draws_where_it_did_and_the_group_fits_it() {
    let (mut s, a, b, c) = three();
    let g = group(&mut s, &[a, b]);
    let (ca, cb, cc) = (corners(doc(&s), a), corners(doc(&s), b), corners(doc(&s), c));
    let picture = render(&s);
    let before = doc(&s).clone();
    let steps = s.history().unwrap().undo_len();
    let r = add(&mut s, g, &[c]);
    assert_eq!(r, json!({"page": 1, "group": g, "added": 1, "ids": [c]}));
    let d = doc(&s);
    assert_eq!(top(d), [g], "the shape left the page's list");
    assert_eq!(members(d, g), [a, b, c], "it is the front member, after the others");
    for (id, want) in [(a, ca), (b, cb), (c, cc)] {
        assert_corners("added", d, id, want);
    }
    assert_frame("the group fits its members", d, g, bounds(&[ca, cb, cc]));
    assert_same_picture(&s, &picture, "adding a shape draws what was drawn");
    assert_eq!(check_session(&s), Ok(()));
    // One undo step with the menu item's name, and undo gives back the very document.
    assert_eq!(s.history().unwrap().undo_len(), steps + 1);
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Add to Group"));
    let after = doc(&s).clone();
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before);
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(doc(&s), &after);
    // The group moves them all.
    run(&mut s, "shape.move", json!({"ids": [g], "dx": 1.0, "dy": -0.5}));
    assert_corners("moved with the group", doc(&s), c, cc.map(|(x, y)| (x + 1.0, y - 0.5)));
}

#[test]
fn several_shapes_added_keep_their_drawing_order_above_the_members_and_the_group_keeps_its_place() {
    let mut s = blank_session();
    let ids: Vec<u32> = (0..5).map(|i| box_at(&mut s, 1.5 + 2.2 * f64::from(i), 2.0)).collect();
    let g = group(&mut s, &[ids[1], ids[2]]);
    assert_eq!(top(doc(&s)), [ids[0], g, ids[3], ids[4]]);
    // Named front first: they come in the order they are drawn.
    let r = add(&mut s, g, &[ids[4], ids[0], ids[4]]);
    assert_eq!(r["added"], 2, "a shape named twice is one: {r}");
    let d = doc(&s);
    assert_eq!(members(d, g), [ids[1], ids[2], ids[0], ids[4]]);
    assert_eq!(top(d), [g, ids[3]]);
}

#[test]
fn a_shape_added_to_a_turned_and_flipped_group_draws_where_it_did() {
    let (mut s, a, b, c) = three();
    let g = group(&mut s, &[a, b]);
    run(&mut s, "shape.rotate", json!({"ids": [g], "by": 30}));
    run(&mut s, "shape.flip", json!({"ids": [g], "axis": "horizontal"}));
    let (ca, cb, cc) = (corners(doc(&s), a), corners(doc(&s), b), corners(doc(&s), c));
    let picture = render(&s);
    add(&mut s, g, &[c]);
    let d = doc(&s);
    assert_eq!(members(d, g), [a, b, c]);
    for (id, want) in [(a, ca), (b, cb), (c, cc)] {
        assert_corners("into a turned group", d, id, want);
    }
    assert_same_picture(&s, &picture, "adding to a turned group draws what was drawn");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_group_is_added_to_a_group_and_an_instance_added_follows_a_resize_of_the_group() {
    let mut s = blank_session();
    // Two rectangles dropped from the stencil: instances, whose members of a group are tied to its size.
    let a = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    let b = drop_shape(&mut s, "rectangle", 5.0, 2.0);
    let c = drop_shape(&mut s, "rectangle", 3.0, 6.0);
    let d = drop_shape(&mut s, "rectangle", 7.0, 6.0);
    let g = group(&mut s, &[a, b]);
    let inner = group(&mut s, &[c, d]);
    let e = drop_shape(&mut s, "rectangle", 9.0, 2.0);
    add(&mut s, g, &[inner, e]);
    let doc_now = doc(&s);
    assert_eq!(members(doc_now, g), [a, b, inner, e]);
    assert_eq!(members(doc_now, inner), [c, d]);
    let tie = local(doc_now, e, "Width").unwrap().0.unwrap_or_default();
    assert!(tie.starts_with(&format!("Sheet.{g}!Width*")), "the instance added holds its width as the group's: {tie:?}");
    let (w, h) = (cell(doc_now, g, "Width"), cell(doc_now, g, "Height"));
    let (we, he) = (cell(doc_now, e, "Width"), cell(doc_now, e, "Height"));
    run(&mut s, "shape.size", json!({"ids": [g], "width": w * 2.0, "height": h * 2.0}));
    let doc_now = doc(&s);
    assert!(near(cell(doc_now, e, "Width"), we * 2.0) && near(cell(doc_now, e, "Height"), he * 2.0), "the added instance follows the group");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn glued_ends_stay_when_the_shapes_they_join_or_the_connector_itself_are_added() {
    let (mut s, a, b, c) = three();
    let g = group(&mut s, &[a, b]);
    let far = box_at(&mut s, 3.0, 8.0);
    let k = id_of(&run(&mut s, "connector.add", json!({"from": {"id": c}, "to": {"id": far}})));
    let picture = render(&s);
    // The connector and one of its two shapes go in.
    add(&mut s, g, &[c, k]);
    let d = doc(&s);
    assert_eq!(members(d, g), [a, b, c, k]);
    assert_eq!(d.page(1).unwrap().connects.len(), 2, "no glue is lost");
    assert!(local(d, k, "BeginX").unwrap().0.unwrap().starts_with(&format!("PAR(PNT(Sheet.{c}!")));
    assert_same_picture(&s, &picture, "the connector draws where it did");
    assert_eq!(check_session(&s), Ok(()));
    // Moving the group moves the shape in it, and the glue holds: the connector is routed again and still joins the two.
    run(&mut s, "shape.move", json!({"ids": [g], "dx": 1.0, "dy": 0.0}));
    let d = doc(&s);
    assert_eq!(d.page(1).unwrap().connects.len(), 2);
    assert!(local(d, k, "BeginX").unwrap().0.unwrap().starts_with(&format!("PAR(PNT(Sheet.{c}!")));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn an_add_that_cannot_be_made_is_refused_in_words_and_changes_nothing() {
    let (mut s, a, b, c) = three();
    let d = box_at(&mut s, 3.0, 8.0);
    let g = group(&mut s, &[a, b]);
    let h = group(&mut s, &[c, d]);
    for (params, words) in [
        (json!({"group": 99, "ids": [d]}), "no shape 99"),
        (json!({"group": g, "ids": [99]}), "no shape 99"),
        (json!({"group": g, "ids": [g]}), "is not added to itself"),
        (json!({"group": g, "ids": [a]}), "is in the group already"),
        (json!({"group": g, "ids": [c]}), "same list as the group"),
        (json!({"group": a, "ids": [h]}), "is not a group"),
        (json!({"ids": [d]}), "`group`"),
        (json!({"group": g}), "`ids`"),
        (json!({"group": g, "ids": []}), "`ids`"),
        (json!({"group": g, "ids": [h], "page": 7}), "no page 7"),
    ] {
        let got = refused(&mut s, "shape.add_to_group", params.clone());
        assert!(got.contains(words), "{params}: {got}");
    }
}

#[test]
fn a_group_locked_against_changes_to_its_members_takes_no_member_and_gives_none_up() {
    let (mut s, a, b, c) = three();
    let g = group(&mut s, &[a, b]);
    lock(&mut s, g, "LockGroup", "1");
    let words = refused(&mut s, "shape.add_to_group", json!({"group": g, "ids": [c]}));
    assert!(words.contains("is locked against changes to its members"), "{words}");
    let words = refused(&mut s, "shape.remove_from_group", json!({"ids": [a]}));
    assert!(words.contains("which is locked against changes to its members"), "{words}");
    lock(&mut s, g, "LockGroup", "0");
    // A group inside a locked group is as locked.
    let d = box_at(&mut s, 3.0, 8.0);
    let outer = group(&mut s, &[g, d]);
    lock(&mut s, outer, "LockGroup", "1");
    let words = refused(&mut s, "shape.remove_from_group", json!({"ids": [a]}));
    assert!(words.contains("which is locked against changes to its members"), "{words}");
    // A group that holds no lock gives up its member, and the locked one's is listed.
    let e = box_at(&mut s, 7.0, 4.0);
    let f = box_at(&mut s, 9.0, 4.0);
    let free = group(&mut s, &[e, f]);
    let r = remove(&mut s, &[a, e]);
    assert_eq!((r["removed"].as_u64(), &r["ids"]), (Some(1), &json!([e])), "{r}");
    assert_eq!(r["locked"][0].as_u64(), Some(u64::from(a)), "{r}");
    assert!(r["says"].as_str().unwrap().contains("locked against changes to its members"), "{r}");
    assert_eq!(members(doc(&s), free), [f]);
}

#[test]
fn a_shape_on_a_locked_layer_is_not_added_and_a_group_that_holds_one_takes_and_gives_no_member() {
    let (mut s, a, b, c) = three();
    let d = box_at(&mut s, 3.0, 8.0);
    let g = group(&mut s, &[a, b]);
    run(&mut s, "layer.add", json!({"name": "Frozen"}));
    run(&mut s, "layer.assign", json!({"ids": [c], "layers": ["Frozen"]}));
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    let words = refused(&mut s, "shape.add_to_group", json!({"group": g, "ids": [c]}));
    assert!(words.contains("Frozen"), "{words}");
    // The group named is looked at too: it is changed by the add.
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": false}));
    run(&mut s, "layer.assign", json!({"ids": [g], "layers": ["Frozen"]}));
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    let words = refused(&mut s, "shape.add_to_group", json!({"group": g, "ids": [d]}));
    assert!(words.contains("Frozen"), "{words}");
    // And a member of it: its cells would move with the group's frame.
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": false}));
    run(&mut s, "layer.assign", json!({"ids": [g], "layers": [], "mode": "replace"}));
    run(&mut s, "layer.assign", json!({"ids": [a], "layers": ["Frozen"]}));
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    let words = refused(&mut s, "shape.add_to_group", json!({"group": g, "ids": [d]}));
    assert!(words.contains("Frozen"), "{words}");
    let words = refused(&mut s, "shape.remove_from_group", json!({"ids": [b]}));
    assert!(words.contains("Frozen"), "{words}");
}

#[test]
fn a_design_container_neither_takes_nor_gives_a_member_by_these_commands() {
    let mut s = blank_session();
    let c = id_of(&run(&mut s, "container.add", json!({"style": "elm-ledger", "heading": "Title", "x": 4.25, "y": 5.5})));
    let free = box_at(&mut s, 9.0, 9.0);
    let part = members(doc(&s), c)[0];
    let words = refused(&mut s, "shape.add_to_group", json!({"group": c, "ids": [free]}));
    assert!(words.contains("container"), "{words}");
    let words = refused(&mut s, "shape.remove_from_group", json!({"ids": [part]}));
    assert!(words.contains("container"), "{words}");
}

// ---- shape.remove_from_group -----------------------------------------------------------------------------------------------------

#[test]
fn a_member_removed_goes_just_above_its_group_draws_where_it_did_and_the_group_fits_the_rest() {
    let (mut s, a, b, c) = three();
    let d = box_at(&mut s, 3.0, 8.0);
    let g = group(&mut s, &[a, b, c]);
    assert_eq!(top(doc(&s)), [g, d]);
    let (ca, cb, cc) = (corners(doc(&s), a), corners(doc(&s), b), corners(doc(&s), c));
    let picture = render(&s);
    let before = doc(&s).clone();
    let steps = s.history().unwrap().undo_len();
    let r = remove(&mut s, &[b]);
    assert_eq!(r, json!({"page": 1, "removed": 1, "ids": [b]}));
    let doc_now = doc(&s);
    assert_eq!(top(doc_now), [g, b, d], "just above the group it left");
    assert_eq!(members(doc_now, g), [a, c]);
    for (id, want) in [(a, ca), (b, cb), (c, cc)] {
        assert_corners("removed", doc_now, id, want);
    }
    assert_frame("the group fits what is left", doc_now, g, bounds(&[ca, cc]));
    assert_same_picture(&s, &picture, "removing a shape draws what was drawn");
    assert_eq!(check_session(&s), Ok(()));
    assert_eq!(s.history().unwrap().undo_len(), steps + 1);
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Remove from Group"));
    let after = doc(&s).clone();
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before);
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(doc(&s), &after);
    // The group no longer moves it.
    run(&mut s, "shape.move", json!({"ids": [g], "dx": 1.0, "dy": 1.0}));
    assert_corners("left where it was", doc(&s), b, cb);
}

#[test]
fn a_member_removed_from_a_turned_and_flipped_group_draws_where_it_did() {
    let (mut s, a, b, c) = three();
    let g = group(&mut s, &[a, b, c]);
    run(&mut s, "shape.rotate", json!({"ids": [g], "by": 40}));
    run(&mut s, "shape.flip", json!({"ids": [g], "axis": "vertical"}));
    let (ca, cb, cc) = (corners(doc(&s), a), corners(doc(&s), b), corners(doc(&s), c));
    let picture = render(&s);
    remove(&mut s, &[b]);
    let d = doc(&s);
    for (id, want) in [(a, ca), (b, cb), (c, cc)] {
        assert_corners("out of a turned group", d, id, want);
    }
    assert_same_picture(&s, &picture, "removing from a turned group draws what was drawn");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_member_removed_from_a_group_inside_a_group_goes_up_one_level_and_a_group_of_one_stays() {
    let (mut s, a, b, c) = three();
    let inner = group(&mut s, &[a, b]);
    let outer = group(&mut s, &[inner, c]);
    let (ca, cb) = (corners(doc(&s), a), corners(doc(&s), b));
    remove(&mut s, &[a]);
    let d = doc(&s);
    assert_eq!(members(d, outer), [inner, a, c], "in the outer group, just above the inner one");
    assert_eq!(members(d, inner), [b], "a group of one member is a group still");
    assert_corners("up one level", d, a, ca);
    assert_corners("left", d, b, cb);
    assert_eq!(top(d), [outer]);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn several_members_of_several_groups_leave_each_just_above_its_own_in_their_order() {
    let mut s = blank_session();
    let ids: Vec<u32> = (0..6).map(|i| box_at(&mut s, 1.5 + 2.2 * f64::from(i % 3), 2.0 + 3.0 * f64::from(i / 3))).collect();
    let g = group(&mut s, &[ids[0], ids[1], ids[2]]);
    let h = group(&mut s, &[ids[3], ids[4], ids[5]]);
    let corners_before: Vec<[P; 4]> = ids.iter().map(|id| corners(doc(&s), *id)).collect();
    let r = remove(&mut s, &[ids[5], ids[0], ids[2], ids[3]]);
    assert_eq!((r["removed"].as_u64(), &r["ids"]), (Some(4), &json!([ids[0], ids[2], ids[3], ids[5]])), "in drawing order: {r}");
    let d = doc(&s);
    assert_eq!(top(d), [g, ids[0], ids[2], h, ids[3], ids[5]]);
    assert_eq!((members(d, g), members(d, h)), (vec![ids[1]], vec![ids[4]]));
    for (id, want) in ids.iter().zip(corners_before) {
        assert_corners("several", d, *id, want);
    }
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_removal_that_cannot_be_made_is_refused_in_words_and_changes_nothing() {
    let (mut s, a, b, c) = three();
    let g = group(&mut s, &[a, b]);
    for (params, words) in [
        (json!({"ids": [c]}), "is not in a group"),
        (json!({"ids": [g]}), "is not in a group"),
        (json!({"ids": [99]}), "no shape 99"),
        (json!({"ids": []}), "`ids`"),
        (json!({}), "`ids`"),
        (json!({"ids": [a], "page": 7}), "no page 7"),
    ] {
        let got = refused(&mut s, "shape.remove_from_group", params.clone());
        assert!(got.contains(words), "{params}: {got}");
    }
    let e = error_of(&mut s, "shape.remove_from_group", &json!({"ids": [c]}));
    assert!(bad_params_msg(&e).contains("not in a group"), "{e}");
}

/// As ruled by the census: removing the last member of a group deletes the
/// group in the same step, named Remove from Group, and a single Undo brings the group back with the member in it.
#[test]
fn the_last_member_removed_deletes_the_group_in_the_same_undo_step() {
    let (mut s, a, b, c) = three();
    let g = group(&mut s, &[a, b]);
    let (ca, cb) = (corners(doc(&s), a), corners(doc(&s), b));
    let picture = render(&s);
    // The first member goes: the group stays with the other, as before.
    let r = remove(&mut s, &[a]);
    assert_eq!(r.get("deleted"), None, "no group went with the first member: {r}");
    assert_eq!((top(doc(&s)), members(doc(&s), g)), (vec![g, a, c], vec![b]));
    let before = doc(&s).clone();
    let steps = s.history().unwrap().undo_len();
    // The last member goes, and the group with it.
    let r = remove(&mut s, &[b]);
    assert_eq!((r["removed"].as_u64(), &r["ids"], &r["deleted"]), (Some(1), &json!([b]), &json!([g])), "{r}");
    let d = doc(&s);
    assert_eq!(top(d), [b, a, c], "the member stands where the group stood, below the shape that left before it");
    assert!(d.find_shape(Owner::Page(1), g).is_none(), "the group is gone");
    assert_corners("a", d, a, ca);
    assert_corners("b", d, b, cb);
    assert_same_picture(&s, &picture, "the picture is what it was");
    assert_eq!(check_session(&s), Ok(()));
    // One undo step with the item's name.
    assert_eq!(s.history().unwrap().undo_len(), steps + 1);
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Remove from Group"));
    let after = doc(&s).clone();
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before, "one Undo brings the group back with its member in it");
    assert_eq!(members(doc(&s), g), [b]);
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(doc(&s), &after);
}

/// Every member in one call: the members go one level up and the group is deleted, in one step; the members stay in their order where the group stood.
#[test]
fn every_member_removed_in_one_call_deletes_the_group_and_keeps_their_order_where_it_stood() {
    let mut s = blank_session();
    let ids: Vec<u32> = (0..5).map(|i| box_at(&mut s, 1.5 + 2.2 * f64::from(i), 2.0)).collect();
    let g = group(&mut s, &[ids[1], ids[2], ids[3]]);
    assert_eq!(top(doc(&s)), [ids[0], g, ids[4]]);
    let places: Vec<[P; 4]> = ids.iter().map(|id| corners(doc(&s), *id)).collect();
    let picture = render(&s);
    let before = doc(&s).clone();
    let steps = s.history().unwrap().undo_len();
    // Named front first, as a selection would give them.
    let r = remove(&mut s, &[ids[3], ids[1], ids[2]]);
    assert_eq!((r["removed"].as_u64(), &r["ids"], &r["deleted"]), (Some(3), &json!([ids[1], ids[2], ids[3]]), &json!([g])), "{r}");
    let d = doc(&s);
    assert_eq!(top(d), [ids[0], ids[1], ids[2], ids[3], ids[4]], "the members in their order, where the group stood");
    for (id, want) in ids.iter().zip(&places) {
        assert_corners("every member draws where it did", d, *id, *want);
    }
    assert_same_picture(&s, &picture, "the picture is what it was");
    assert_eq!(check_session(&s), Ok(()));
    assert_eq!(s.history().unwrap().undo_len(), steps + 1, "one step");
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Remove from Group"));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before);
}

/// A group left empty by one call and a group that keeps a member, together; and the group inside a group: its members go into the outer one, in its place.
#[test]
fn an_emptied_group_inside_a_group_gives_its_members_to_the_group_around_it_and_other_groups_keep_theirs() {
    let mut s = blank_session();
    let ids: Vec<u32> = (0..7).map(|i| box_at(&mut s, 1.5 + 2.2 * f64::from(i % 4), 2.0 + 3.0 * f64::from(i / 4))).collect();
    let inner = group(&mut s, &[ids[0], ids[1]]);
    let outer = group(&mut s, &[inner, ids[2]]);
    let other = group(&mut s, &[ids[3], ids[4], ids[5]]);
    assert_eq!((top(doc(&s)), members(doc(&s), outer)), (vec![outer, other, ids[6]], vec![inner, ids[2]]));
    let places: Vec<[P; 4]> = ids.iter().map(|id| corners(doc(&s), *id)).collect();
    let picture = render(&s);
    let r = remove(&mut s, &[ids[0], ids[1], ids[3]]);
    assert_eq!(r["deleted"], json!([inner]), "{r}");
    let d = doc(&s);
    assert_eq!(members(d, outer), [ids[0], ids[1], ids[2]], "the inner group's members stand in its place in the outer group");
    assert_eq!(
        (top(d), members(d, other)),
        (vec![outer, other, ids[3], ids[6]], vec![ids[4], ids[5]]),
        "a member that leaves a group that stays goes just above it"
    );
    for (id, want) in ids.iter().zip(&places) {
        assert_corners("each draws where it did", d, *id, *want);
    }
    assert_same_picture(&s, &picture, "the picture is what it was");
    assert_eq!(check_session(&s), Ok(()));
}

/// What Ungroup does with the group itself: a connector glued to it keeps a plain point where its end was, no `Connect` row names it, and a member's own glue stays.
#[test]
fn the_group_deleted_with_its_last_member_leaves_glue_as_an_ungroup_does() {
    let (mut s, a, b, c) = three();
    let g = group(&mut s, &[a, b]);
    let far = box_at(&mut s, 3.0, 8.0);
    let to_group = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"id": g}, "to": {"id": far}})));
    let from_member = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"id": a}, "to": {"id": c}})));
    let rows = |d: &Document| -> Vec<(u32, u32)> { d.page(1).unwrap().connects.iter().map(|r| (r.from_sheet, r.to_sheet)).collect() };
    assert!(rows(doc(&s)).contains(&(to_group, g)), "glued to the group itself");
    let picture = render(&s);
    let r = remove(&mut s, &[a, b]);
    assert_eq!(r["deleted"], json!([g]), "{r}");
    let d = doc(&s);
    assert!(rows(d).iter().all(|(from, to)| *from != g && *to != g), "no row names the group that is gone: {:?}", rows(d));
    assert!(rows(d).contains(&(from_member, a)) && rows(d).contains(&(from_member, c)), "the member's own glue stays: {:?}", rows(d));
    assert!(rows(d).contains(&(to_group, far)), "the other end of the connector stays glued: {:?}", rows(d));
    assert_eq!(local(d, to_group, "BeginX").and_then(|(f, _)| f), None, "the end that was glued to the group is a plain point");
    assert_same_picture(&s, &picture, "the connectors draw where they did");
    assert_eq!(check_session(&s), Ok(()));
}

/// The formulas that tie a member's size and pin to its group become values: the group is gone, so there is nothing to follow.
#[test]
fn members_of_the_group_deleted_hold_no_formula_of_it_and_the_refusals_that_stay_still_hold() {
    let mut s = blank_session();
    let ids: Vec<u32> = (0..3).map(|i| drop_shape(&mut s, "rectangle", 2.0 + 3.0 * f64::from(i), 2.0 + f64::from(i))).collect();
    let g = group(&mut s, &ids);
    assert!(local(doc(&s), ids[1], "Width").unwrap().0.unwrap().starts_with(&format!("Sheet.{g}!Width*")), "tied before");
    let sizes: Vec<(f64, f64)> = ids.iter().map(|id| (cell(doc(&s), *id, "Width"), cell(doc(&s), *id, "Height"))).collect();
    remove(&mut s, &ids);
    let d = doc(&s);
    assert_eq!(top(d), ids);
    for (id, (w, h)) in ids.iter().zip(sizes) {
        for name in ["Width", "Height", "PinX", "PinY"] {
            assert_eq!(local(d, *id, name).and_then(|(f, _)| f), None, "{id} {name} holds no formula of the group");
        }
        assert!(near(cell(d, *id, "Width"), w) && near(cell(d, *id, "Height"), h), "{id} keeps its size");
    }
    assert_eq!(check_session(&s), Ok(()));
    // A group a lock keeps is not emptied, and a design container still refuses.
    let (mut s, a, b, _) = three();
    let g = group(&mut s, &[a, b]);
    lock(&mut s, g, "LockGroup", "1");
    let words = refused(&mut s, "shape.remove_from_group", json!({"ids": [a, b]}));
    assert!(words.contains("which is locked against changes to its members"), "{words}");
}

#[test]
fn a_member_removed_no_longer_follows_the_size_of_the_group_it_was_tied_to() {
    let mut s = blank_session();
    let ids: Vec<u32> = (0..3).map(|i| drop_shape(&mut s, "rectangle", 2.0 + 3.0 * f64::from(i), 2.0 + f64::from(i))).collect();
    let g = group(&mut s, &ids);
    assert!(local(doc(&s), ids[1], "Width").unwrap().0.unwrap().starts_with(&format!("Sheet.{g}!Width*")), "tied before");
    let (w, h) = (cell(doc(&s), ids[1], "Width"), cell(doc(&s), ids[1], "Height"));
    remove(&mut s, &[ids[1]]);
    let d = doc(&s);
    for name in ["Width", "Height", "PinX", "PinY"] {
        assert_eq!(local(d, ids[1], name).and_then(|(f, _)| f), None, "{name} holds no formula of the group");
    }
    assert!(near(cell(d, ids[1], "Width"), w) && near(cell(d, ids[1], "Height"), h));
    let gw = cell(d, g, "Width");
    run(&mut s, "shape.size", json!({"ids": [g], "width": gw * 2.0}));
    assert!(near(cell(doc(&s), ids[1], "Width"), w), "the group's size is no longer its own");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_member_a_master_gives_its_group_stays_and_a_shape_of_ones_own_can_be_added_and_taken_out_again() {
    let mut s = blank_session();
    let g = id_of(&run(&mut s, "shape.drop", json!({"master": "embellishments.salt-stitch", "page": 1, "x": 4.0, "y": 6.0})));
    let parts = members(doc(&s), g);
    assert_eq!(parts.len(), 2, "the master is a group of two");
    let words = refused(&mut s, "shape.remove_from_group", json!({"ids": [parts[0]]}));
    assert!(words.contains("master"), "{words}");
    let own = box_at(&mut s, 4.0, 2.0);
    let corners_own = corners(doc(&s), own);
    add(&mut s, g, &[own]);
    assert_eq!(members(doc(&s), g), [parts[0], parts[1], own]);
    assert_corners("into the instance", doc(&s), own, corners_own);
    assert_eq!(check_session(&s), Ok(()));
    // The file holds the shape among the instance's members.
    let dir = Dir::new();
    let path = dir.path("instance.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({"path": path}));
    assert_eq!(members(doc(&again), g), [parts[0], parts[1], own]);
    assert_corners("read again", doc(&again), own, corners_own);
    assert_eq!(check_session(&again), Ok(()));
    remove(&mut s, &[own]);
    assert_eq!(members(doc(&s), g), parts);
    assert_corners("out of the instance", doc(&s), own, corners_own);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn the_new_membership_is_what_a_saved_file_holds() {
    let (mut s, a, b, c) = three();
    let d = box_at(&mut s, 3.0, 8.0);
    let g = group(&mut s, &[a, b, d]);
    add(&mut s, g, &[c]);
    remove(&mut s, &[d]);
    let want = (top(doc(&s)), members(doc(&s), g));
    let places: Vec<[P; 4]> = [a, b, c, d].iter().map(|id| corners(doc(&s), *id)).collect();
    let dir = Dir::new();
    for name in ["members.vsdx", "members.diacraft"] {
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({"path": path}));
        assert_eq!((top(doc(&again)), members(doc(&again), g)), want, "{name}");
        for (id, want) in [a, b, c, d].iter().zip(&places) {
            let got = corners(doc(&again), *id);
            assert!(got.iter().zip(want).all(|(g, w)| (g.0 - w.0).abs() < 1e-6 && (g.1 - w.1).abs() < 1e-6), "{name}: {id} {got:?} {want:?}");
        }
        assert_eq!(check_session(&again), Ok(()), "{name}");
    }
}

/// A save of a drawing read from an `.odg` writes a membership that Add to Group or Remove from Group changed, and the file read again holds it.
#[test]
fn a_membership_changed_in_a_drawing_read_from_an_odg_is_saved_as_odg() {
    // Three rectangles of the first fixture: two go into a group with a fourth, and the third stays loose.
    let (mut s, a, b, _) = three();
    let d = box_at(&mut s, 3.0, 8.0);
    group(&mut s, &[a, b, d]);
    let dir = Dir::new();
    let first = dir.path("first.odg");
    run(&mut s, "file.save_as", json!({"path": first}));
    // Added: the group of four is the page's only shape. Removed: the group of two, the shape that left it and the loose one.
    for (add, members, tops) in [(true, 4, 1), (false, 2, 3)] {
        let mut s = Session::isolated();
        run(&mut s, "file.open", json!({"path": first}));
        // The reader numbers the pages and the shapes itself: the group is the shape with members.
        let page = doc(&s).pages.iter().next().unwrap().clone();
        let g = page.shapes.iter().find(|shape| !shape.children.is_empty()).unwrap();
        let loose = page.shapes.iter().find(|shape| shape.children.is_empty()).unwrap().id;
        let (g, last) = (g.id, g.children.iter().next_back().unwrap().id);
        if add {
            run(&mut s, "shape.add_to_group", json!({"group": g, "ids": [loose], "page": page.id}));
        } else {
            run(&mut s, "shape.remove_from_group", json!({"ids": [last], "page": page.id}));
        }
        let saved = dir.path(if add { "added.odg" } else { "removed.odg" });
        run(&mut s, "file.save_as", json!({"path": saved}));
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({"path": saved}));
        let page = doc(&again).pages.iter().next().unwrap().clone();
        let held: Vec<usize> = page.shapes.iter().map(|shape| shape.children.len()).collect();
        assert_eq!((held.len(), held.iter().copied().max()), (tops, Some(members)), "add {add}: {held:?}");
        assert_eq!(check_session(&again), Ok(()));
    }
}

/// Removing the members of a group of a drawing read from an `.odg`, one at a time or both at once, is saved as the `.odg` writer saves a Remove from Group and an Ungroup
/// The file read again holds the rectangles as plain shapes and no group.
#[test]
fn a_group_deleted_by_removing_its_last_member_is_saved_as_odg_and_read_again_with_no_group() {
    let (mut s, a, b, _) = three();
    group(&mut s, &[a, b]);
    let dir = Dir::new();
    let first = dir.path("first.odg");
    run(&mut s, "file.save_as", json!({"path": first}));
    for (one_by_one, name) in [(true, "one-by-one.odg"), (false, "both.odg")] {
        let mut s = Session::isolated();
        run(&mut s, "file.open", json!({"path": first}));
        // The reader numbers the pages and the shapes itself: the group is the shape with members.
        let page = doc(&s).pages.iter().next().unwrap().clone();
        let g = page.shapes.iter().find(|shape| !shape.children.is_empty()).unwrap();
        let (g, ids): (u32, Vec<u32>) = (g.id, g.children.iter().map(|m| m.id).collect());
        assert_eq!(ids.len(), 2, "the file holds a group of two");
        let loose = page.shapes.iter().filter(|shape| shape.children.is_empty()).count();
        if one_by_one {
            let r = run(&mut s, "shape.remove_from_group", json!({"ids": [ids[0]], "page": page.id}));
            assert_eq!(r.get("deleted"), None, "{r}");
            let r = run(&mut s, "shape.remove_from_group", json!({"ids": [ids[1]], "page": page.id}));
            assert_eq!(r["deleted"], json!([g]), "{r}");
        } else {
            let r = run(&mut s, "shape.remove_from_group", json!({"ids": ids, "page": page.id}));
            assert_eq!(r["deleted"], json!([g]), "{r}");
        }
        let saved = dir.path(name);
        run(&mut s, "file.save_as", json!({"path": saved}));
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({"path": saved}));
        let page = doc(&again).pages.iter().next().unwrap().clone();
        let held: Vec<usize> = page.shapes.iter().map(|shape| shape.children.len()).collect();
        assert_eq!(held, vec![0; loose + 2], "{name}: two more plain rectangles and no group: {held:?}");
        assert_eq!(check_session(&again), Ok(()), "{name}");
    }
}
