//! The clipboard commands: `edit.copy`, `edit.cut`, `edit.paste` and `shape.duplicate`, through `Session::execute` as the control channel
//! calls it. Numbers are paper inches on pages of the default scale.
//!
//! A paste makes shapes with new `ID`s that are the shapes copied moved together: the corners of each are the original's plus the offset, a
//! connector copied with the shapes it joins is glued to the copies, and the originals are not touched.

use diacraft_doc::{CellAddr, Document, Lookup, Owner, Resolver, Shape, ShapeRef, SheetRef};
use diacraft_engine::draw::shape_corners;
use diacraft_engine::{EngineError, Session};
use diacraft_render::{Rendered, Renderer, View};
use serde_json::{Value as Json, json};

use crate::edit::{doc, drop_shape, id_of, num, paste_step};
use crate::edit_foreign::{Dir, opened};
use crate::{Snapshot, bad_params_msg, blank_session, check_session, run, snapshot};

type P = (f64, f64);

const TOL: f64 = 1.0e-8;

fn near_p(a: P, b: P) -> bool {
    (a.0 - b.0).abs() < TOL && (a.1 - b.1).abs() < TOL
}

fn corners(d: &Document, id: u32) -> [P; 4] {
    shape_corners(d, 1, id).unwrap_or_else(|| panic!("no shape {id}"))
}

fn shifted(c: [P; 4], by: P) -> [P; 4] {
    c.map(|p| (p.0 + by.0, p.1 + by.1))
}

fn assert_corners(what: &str, d: &Document, id: u32, want: [P; 4]) {
    let got = corners(d, id);
    assert!(got.iter().zip(&want).all(|(g, w)| near_p(*g, *w)), "{what}: shape {id} has corners {got:?}, want {want:?}");
}

fn top(d: &Document) -> Vec<u32> {
    d.page(1).unwrap().shapes.iter().map(|s| s.id).collect()
}

fn at(d: &Document, id: u32) -> ShapeRef {
    d.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id} on page 1"))
}

fn shape_of(d: &Document, id: u32) -> &Shape {
    d.shape(&at(d, id)).unwrap()
}

fn local(d: &Document, id: u32, name: &str) -> Option<(Option<String>, Option<String>)> {
    match shape_of(d, id).sheet.lookup(&CellAddr::direct(name)) {
        Lookup::Found(c) => Some((c.formula.text().map(str::to_owned), c.value.as_ref().map(|v| v.text().to_owned()))),
        _ => None,
    }
}

/// Where an end of a connector is on the page (its cells are in the frame of the page: the connector is not in a group).
fn end(d: &Document, id: u32, which: &str) -> P {
    (num(d, id, &format!("{which}X")), num(d, id, &format!("{which}Y")))
}

/// The `Connect` rows of page 1 as (from shape, from cell, to shape, to part).
fn connects(d: &Document) -> Vec<(u32, String, u32, u32)> {
    d.page(1)
        .unwrap()
        .connects
        .iter()
        .map(|c| (c.from_sheet, c.from_cell.as_deref().unwrap_or("").to_owned(), c.to_sheet, c.to_part.unwrap_or(0)))
        .collect()
}

fn ids_of(result: &Json) -> Vec<u32> {
    result["ids"].as_array().unwrap().iter().map(|v| u32::try_from(v.as_u64().unwrap()).unwrap()).collect()
}

fn error_of(s: &mut Session, id: &str, params: &Json) -> EngineError {
    s.execute(id, params).expect_err("the command is refused")
}

fn assert_unchanged(s: &Session, before: &Snapshot, what: &str) {
    let now = snapshot(s);
    assert_eq!(now.document, before.document, "{what}: the document");
    assert_eq!((now.undo_steps, now.redo_steps, now.revision), (before.undo_steps, before.redo_steps, before.revision), "{what}: no step");
}

const PX_PER_INCH: f64 = 100.0;

fn render(s: &Session) -> Rendered {
    let d = s.document().unwrap();
    Renderer::new().render(d, 1, &View::fit_page(d, 1, PX_PER_INCH).unwrap())
}

/// Rectangle 1 at (2, 2), ellipse 2 at (6, 4), rectangle 3 at (9, 6) and a connector (4) from 1 to 2.
fn joined() -> Session {
    let mut s = blank_session();
    assert_eq!(drop_shape(&mut s, "rectangle", 2.0, 2.0), 1);
    assert_eq!(drop_shape(&mut s, "ellipse", 6.0, 4.0), 2);
    assert_eq!(drop_shape(&mut s, "rectangle", 9.0, 6.0), 3);
    assert_eq!(id_of(&run(&mut s, "connector.add", json!({"from": {"id": 1}, "to": {"id": 2}}))), 4);
    s
}

#[test]
fn page_transfer_keeps_the_position_and_internal_glue_without_using_the_clipboard() {
    let mut s = joined();
    let page = run(&mut s, "page.add", json!({"name":"Destination"}))["id"].as_u64().unwrap() as u32;
    let second = run(&mut s, "connector.add", json!({"from": {"id": 2}, "to": {"id": 3}}));
    let leaving = id_of(&second);
    run(&mut s, "edit.copy", json!({"ids":[3]}));
    let before = snapshot(&s);
    let original = corners(doc(&s), 1);
    let transfer = run(&mut s, "shape.transfer_page", json!({"page":1,"to":page,"ids":[1,2,4,leaving]}));
    let ids = ids_of(&transfer);
    let d = doc(&s);
    assert_eq!(top(d), [3]);
    let moved = shape_corners(d, page, ids[0]).unwrap();
    assert!(moved.iter().zip(original).all(|(a, b)| near_p(*a, b)));
    let rows = &d.page(page).unwrap().connects;
    assert_eq!(rows.iter().filter(|row| row.from_sheet == ids[2]).count(), 2);
    assert_eq!(rows.iter().filter(|row| row.from_sheet == ids[3]).count(), 1);
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document);
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(top(doc(&s)), [3]);
    let pasted = run(&mut s, "edit.paste", json!({ "page": 1 }));
    assert_eq!(pasted["created"], 1);
}

#[test]
fn copying_to_a_page_with_a_different_scale_keeps_the_selection_s_middle_on_paper_and_its_distances_in_drawing_units() {
    let mut s = joined();
    let target = run(&mut s, "page.add", json!({"name":"Scaled"}))["id"].as_u64().unwrap() as u32;
    run(&mut s, "page.scale", json!({"page":target,"preset":"metric_1_10"}));
    let transfer = run(&mut s, "shape.transfer_page", json!({"page":1,"to":target,"ids":[1,2],"copy":true}));
    let d = doc(&s);
    let scale = diacraft_engine::draw::units_per_inch(d, target);
    assert_eq!(top(d), [1, 2, 3, 4]);
    // The owner's ruling of 2026-12-13: a selection goes to a page of another drawing scale as one. Its middle keeps its place on paper, and the sizes and the distances stay in drawing
    // units, where each shape was put at its own place on paper before. The shapes were at (2, 2) and (6, 4), so their middle was at (4, 3) on paper.
    let middles: Vec<P> = ids_of(&transfer)
        .into_iter()
        .map(|id| {
            let corners = shape_corners(d, target, id).unwrap();
            ((corners[0].0 + corners[2].0) / 2.0, (corners[0].1 + corners[2].1) / 2.0)
        })
        .collect();
    let middle = ((middles[0].0 + middles[1].0) / (2.0 * scale), (middles[0].1 + middles[1].1) / (2.0 * scale));
    assert!(near_p(middle, (4.0, 3.0)), "{middle:?}");
    assert!(near_p((middles[1].0 - middles[0].0, middles[1].1 - middles[0].1), (4.0, 2.0)), "{middles:?}");
}

#[test]
fn transferring_to_a_missing_or_same_page_refuses_without_mutating_the_drawing() {
    let mut s = joined();
    let before = snapshot(&s);
    for (to, reason) in [(1, "the destination must be a different page"), (99, "there is no page")] {
        let error = error_of(&mut s, "shape.transfer_page", &json!({"page":1,"to":to,"ids":[1]}));
        assert!(error.to_string().contains(reason), "{error}");
        assert_unchanged(&s, &before, "failed transfer");
    }
}

/// The id of the page `page.add` made.
fn added_page(s: &mut Session, name: &str) -> u32 {
    u32::try_from(run(s, "page.add", json!({ "name": name }))["id"].as_u64().unwrap()).unwrap()
}

#[test]
fn a_move_that_a_lock_keeps_is_refused_in_words_with_nothing_changed_and_a_copy_of_it_is_made() {
    let mut s = joined();
    let page = added_page(&mut s, "Destination");
    run(&mut s, "shape.protect", json!({"ids": [3], "locks": {"delete": true}}));
    let before = snapshot(&s);
    let error = error_of(&mut s, "shape.transfer_page", &json!({"page": 1, "to": page, "ids": [3]}));
    assert!(error.to_string().contains("locked against removal"), "{error}");
    assert_unchanged(&s, &before, "a move of a shape that is locked against deletion");
    let copied = run(&mut s, "shape.transfer_page", json!({"page": 1, "to": page, "ids": [3], "copy": true}));
    assert_eq!(ids_of(&copied).len(), 1);
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1);
    assert_eq!(top(doc(&s)), [1, 2, 3, 4], "the original stays where it was");
}

#[test]
fn a_transfer_of_a_shape_that_is_not_there_is_refused_with_nothing_changed() {
    let mut s = joined();
    let page = added_page(&mut s, "Destination");
    let before = snapshot(&s);
    for copy in [false, true] {
        let error = error_of(&mut s, "shape.transfer_page", &json!({"page": 1, "to": page, "ids": [99], "copy": copy}));
        assert!(!error.to_string().is_empty());
        assert_unchanged(&s, &before, "a transfer of a shape that is not there");
    }
}

#[test]
fn a_transfer_to_a_page_of_another_scale_keeps_each_shapes_size_in_drawing_units() {
    // Only the pins follow the ratio of the drawing scales; a shape is as big in drawing units on the new page as on the old.
    let mut s = joined();
    let target = added_page(&mut s, "Scaled");
    run(&mut s, "page.scale", json!({"page": target, "preset": "metric_1_10"}));
    let before = shape_corners(doc(&s), 1, 1).unwrap();
    let transfer = run(&mut s, "shape.transfer_page", json!({"page": 1, "to": target, "ids": [1], "copy": true}));
    let after = shape_corners(doc(&s), target, ids_of(&transfer)[0]).unwrap();
    let size = |c: [P; 4]| ((c[2].0 - c[0].0).abs(), (c[2].1 - c[0].1).abs());
    assert!(near_p(size(after), size(before)), "{:?} instead of {:?}", size(after), size(before));
}

#[test]
fn a_connector_left_behind_stays_on_its_page_and_its_end_at_a_shape_that_went_is_free_where_it_was() {
    let mut s = joined();
    let page = added_page(&mut s, "Destination");
    let begin = end(doc(&s), 4, "Begin");
    run(&mut s, "shape.transfer_page", json!({"page": 1, "to": page, "ids": [1]}));
    let d = doc(&s);
    assert_eq!(top(d), [2, 3, 4]);
    assert!(connects(d).iter().all(|(from, _, to, _)| !(*from == 4 && *to == 1)), "no glue to the shape that went: {:?}", connects(d));
    assert!(near_p(end(d, 4, "Begin"), begin), "the end is where it was");
    assert!(d.page(page).unwrap().connects.is_empty(), "the glue stayed on the page it was on");
}

#[test]
fn a_move_takes_the_comments_of_the_shapes_to_the_copies_and_a_copy_takes_none() {
    let mut s = joined();
    let page = added_page(&mut s, "Destination");
    run(&mut s, "comment.add", json!({"text": "Check this", "id": 1, "page": 1}));
    let on = |s: &mut Session, page: u32| run(s, "comment.list", json!({ "page": page }));
    run(&mut s, "shape.transfer_page", json!({"page": 1, "to": page, "ids": [1], "copy": true}));
    assert_eq!(on(&mut s, 1)["total"], 1);
    assert_eq!(on(&mut s, page)["total"], 0, "a copy takes no comment");
    run(&mut s, "edit.undo", json!({}));
    let moved = run(&mut s, "shape.transfer_page", json!({"page": 1, "to": page, "ids": [1]}));
    assert_eq!(on(&mut s, 1)["total"], 0);
    let there = on(&mut s, page);
    assert_eq!(there["total"], 1);
    assert_eq!(there["comments"][0]["shape"], ids_of(&moved)[0]);
    assert_eq!(there["comments"][0]["page"], page);
    check_session(&s).unwrap();
}

#[test]
fn a_transfer_puts_a_shape_on_the_layers_of_the_page_that_have_the_names_of_its_own_and_makes_the_ones_it_lacks() {
    let mut s = joined();
    let page = added_page(&mut s, "Destination");
    run(&mut s, "layer.add", json!({"name": "Notes", "page": 1}));
    run(&mut s, "layer.assign", json!({"ids": [1], "layers": ["Notes"], "page": 1}));
    run(&mut s, "shape.transfer_page", json!({"page": 1, "to": page, "ids": [1], "copy": true}));
    let layers = run(&mut s, "layer.list", json!({ "page": page }));
    let notes: Vec<&Json> = layers["layers"].as_array().unwrap().iter().filter(|l| l["name"] == "Notes").collect();
    assert_eq!(notes.len(), 1, "{layers}");
    assert_eq!(notes[0]["shapes"], 1);
    // A layer of the page with that name that is locked takes no new member: the transfer is refused in words.
    let locked = added_page(&mut s, "Locked");
    run(&mut s, "layer.add", json!({"name": "Notes", "page": locked, "lock": true}));
    let before = snapshot(&s);
    let error = error_of(&mut s, "shape.transfer_page", &json!({"page": 1, "to": locked, "ids": [1], "copy": true}));
    assert!(error.to_string().contains("locked"), "{error}");
    assert_unchanged(&s, &before, "a transfer onto a locked layer");
}

/// What cell `cell` of shape `id` of page `page` holds now, as a number.
fn number_on(d: &Document, page: u32, id: u32, cell: &str) -> f64 {
    let at = d.find_shape(Owner::Page(page), id).unwrap_or_else(|| panic!("no shape {id} on page {page}"));
    let res = Resolver::new(d);
    let found = res.resolve(&SheetRef::Shape(at), &CellAddr::direct(cell)).unwrap_or_else(|| panic!("shape {id} has no {cell}"));
    found.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap_or_else(|| panic!("shape {id}: {cell} holds no number"))
}

fn near_k(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1.0e-6 * (1.0 + a.abs().max(b.abs()))
}

/// A page added and given the scale `preset`, and how many times as many drawing units to the paper inch it has as page 1.
fn scaled_page(s: &mut Session, preset: &str) -> (u32, f64) {
    let page = added_page(s, "Scaled");
    run(s, "page.scale", json!({"page": page, "preset": preset}));
    let d = doc(s);
    (page, diacraft_engine::draw::units_per_inch(d, page) / diacraft_engine::draw::units_per_inch(d, 1))
}

#[test]
fn a_line_transferred_to_a_page_of_another_scale_keeps_its_length_and_its_middle_keeps_its_place_on_paper() {
    // A line is a shape like any other: only its pin follows the ratio of the drawing scales, and both its ends go with it.
    let mut s = blank_session();
    let line = id_of(&run(&mut s, "connector.add", json!({"from": {"x": 1.0, "y": 6.0}, "to": {"x": 5.0, "y": 6.0}})));
    let (target, k) = scaled_page(&mut s, "metric_1_10");
    assert!(k > 2.0, "the scale differs: {k}");
    let was: Vec<f64> = ["BeginX", "BeginY", "EndX", "EndY", "PinX", "PinY"].iter().map(|cell| number_on(doc(&s), 1, line, cell)).collect();
    let copy = ids_of(&run(&mut s, "shape.transfer_page", json!({"page": 1, "to": target, "ids": [line], "copy": true})))[0];
    let now: Vec<f64> = ["BeginX", "BeginY", "EndX", "EndY", "PinX", "PinY"].iter().map(|cell| number_on(doc(&s), target, copy, cell)).collect();
    let (dx, dy) = (was[4] * k - was[4], was[5] * k - was[5]);
    assert!(near_k(now[4], was[4] * k) && near_k(now[5], was[5] * k), "the middle is where it was on paper: {now:?} from {was:?}");
    for (end, (x, y)) in [("begin", (0, 1)), ("end", (2, 3))] {
        assert!(near_k(now[x], was[x] + dx) && near_k(now[y], was[y] + dy), "the {end} goes with the middle, unscaled: {now:?} from {was:?}");
    }
    check_session(&s).unwrap();
}

#[test]
fn a_member_copied_alone_to_a_page_of_another_scale_keeps_its_size_turn_and_place_on_paper() {
    for turn in [None, Some((35.0, None)), Some((90.0, Some("horizontal")))] {
        let mut s = joined();
        let g = id_of(&run(&mut s, "shape.group", json!({"ids": [1, 2, 3]})));
        if let Some((by, flip)) = turn {
            run(&mut s, "shape.rotate", json!({"ids": [g], "by": by}));
            if let Some(axis) = flip {
                run(&mut s, "shape.flip", json!({"ids": [g], "axis": axis}));
            }
        }
        let (target, k) = scaled_page(&mut s, "metric_1_10");
        let c2 = corners(doc(&s), 2);
        let middle = ((c2[0].0 + c2[2].0) / 2.0, (c2[0].1 + c2[2].1) / 2.0);
        let copy = ids_of(&run(&mut s, "shape.transfer_page", json!({"page": 1, "to": target, "ids": [2], "copy": true})))[0];
        let got = shape_corners(doc(&s), target, copy).unwrap();
        let want = shifted(c2, (middle.0 * (k - 1.0), middle.1 * (k - 1.0)));
        assert!(got.iter().zip(&want).all(|(g, w)| near_k(g.0, w.0) && near_k(g.1, w.1)), "{turn:?}: {got:?}, want {want:?}");
        check_session(&s).unwrap();
    }
}

#[test]
fn shapes_moved_to_a_page_of_another_scale_and_back_are_where_they_were() {
    let mut s = joined();
    let (target, _) = scaled_page(&mut s, "arch_1_4");
    let free = id_of(&run(&mut s, "connector.add", json!({"from": {"x": 1.0, "y": 7.0}, "to": {"x": 4.0, "y": 8.0}})));
    let before: Vec<[P; 4]> = [1, 3, free].iter().map(|id| corners(doc(&s), *id)).collect();
    let there = ids_of(&run(&mut s, "shape.transfer_page", json!({"page": 1, "to": target, "ids": [1, 3, free]})));
    let back = ids_of(&run(&mut s, "shape.transfer_page", json!({"page": target, "to": 1, "ids": there})));
    for (id, want) in back.iter().zip(&before) {
        let got = corners(doc(&s), *id);
        assert!(got.iter().zip(want).all(|(g, w)| near_k(g.0, w.0) && near_k(g.1, w.1)), "shape {id}: {got:?}, want {want:?}");
    }
    check_session(&s).unwrap();
}

#[test]
fn a_transfer_that_would_put_a_shape_past_the_coordinate_limit_is_refused_in_words_with_nothing_changed() {
    let mut s = joined();
    let far = drop_shape(&mut s, "rectangle", 80.0, 2.0);
    let page = added_page(&mut s, "Wide");
    // One inch of paper stands for half a mile (31,680 drawing inches): the page fits, shapes whose middle is 41 inches of paper from its corner would be 1.3 million drawing inches from it.
    run(&mut s, "page.scale", json!({"page": page, "paper": 1, "paper_unit": "in", "drawing": 0.5, "drawing_unit": "mi"}));
    let before = snapshot(&s);
    for copy in [false, true] {
        let error = error_of(&mut s, "shape.transfer_page", &json!({"page": 1, "to": page, "ids": [1, far], "copy": copy}));
        assert!(error.to_string().contains("drawing units from the corner of the other page"), "{error}");
        assert_unchanged(&s, &before, "a transfer past the limit");
    }
}

/// A shape moved or copied to a page with Auto Size on, past its edge, grows that page as a paste there does, in the one undo step;
/// a page with Auto Size off stays as it is.
#[test]
fn a_transfer_past_the_edge_of_a_page_with_auto_size_grows_it_as_a_paste_does_in_the_one_undo_step() {
    let size = |s: &mut Session, page: u32| {
        let setup = run(s, "page.setup", json!({ "page": page }));
        (setup["width"].as_f64().unwrap(), setup["height"].as_f64().unwrap())
    };
    let start = |auto_size: bool| {
        let mut s = blank_session();
        let id = drop_shape(&mut s, "rectangle", 9.0, 2.0);
        let page = added_page(&mut s, "Small");
        run(&mut s, "page.size", json!({"page": page, "width": 4, "height": 4}));
        run(&mut s, "page.auto_size", json!({"page": page, "on": auto_size}));
        (s, id, page)
    };
    let (mut s, id, page) = start(true);
    run(&mut s, "edit.copy", json!({"page": 1, "ids": [id]}));
    run(&mut s, "edit.paste", json!({ "page": page }));
    let pasted = size(&mut s, page);
    assert!(pasted.0 > 9.0, "a paste grows the page: {pasted:?}");
    for copy in [false, true] {
        let (mut s, id, page) = start(true);
        let before = snapshot(&s);
        run(&mut s, "shape.transfer_page", json!({"page": 1, "to": page, "ids": [id], "copy": copy}));
        assert_eq!(size(&mut s, page), pasted, "copy {copy}: the page takes the shape in");
        assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1, "copy {copy}: one undo step");
        check_session(&s).unwrap();
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(snapshot(&s).document, before.document, "copy {copy}: one Undo takes the shape and the growth back");
        let (mut s, id, page) = start(false);
        run(&mut s, "shape.transfer_page", json!({"page": 1, "to": page, "ids": [id], "copy": copy}));
        assert_eq!(size(&mut s, page), (4.0, 4.0), "copy {copy}: Auto Size is off");
    }
}

#[test]
fn a_transfer_names_its_destination_page_as_a_whole_number() {
    let mut s = joined();
    let before = snapshot(&s);
    for (params, words) in [
        (json!({"page": 1, "ids": [1]}), "`to`"),
        (json!({"page": 1, "ids": [1], "to": -2}), "`to` must be a whole number"),
        (json!({"page": 1, "ids": [1], "to": "Page-2"}), "`to` must be a whole number"),
        (json!({"page": 1, "ids": [1], "to": 2, "copy": "yes"}), "`copy` must be true or false"),
        (json!({"page": 1, "ids": [], "to": 2}), "ids"),
    ] {
        let error = error_of(&mut s, "shape.transfer_page", &params);
        assert!(matches!(error, EngineError::BadParams { .. }), "{params}: {error}");
        assert!(error.to_string().contains(words), "{params}: {error}");
        assert_unchanged(&s, &before, "a refused transfer");
    }
}

#[test]
fn a_moved_shapes_comment_and_layer_come_back_with_one_undo_and_are_on_the_new_page_after_a_save_and_reopen() {
    let dir = Dir::new();
    let path = dir.path("moved.vsdx");
    let mut s = joined();
    let page = added_page(&mut s, "Destination");
    run(&mut s, "comment.add", json!({"text": "Check this", "id": 1, "page": 1}));
    run(&mut s, "layer.add", json!({"name": "Notes", "page": 1}));
    run(&mut s, "layer.assign", json!({"ids": [1], "layers": ["Notes"], "page": 1}));
    let before = snapshot(&s);
    let moved = ids_of(&run(&mut s, "shape.transfer_page", json!({"page": 1, "to": page, "ids": [1]})))[0];
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Move Shapes to Page"));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document, "the shape, its comment and the page's layers are back");
    run(&mut s, "edit.redo", json!({}));
    run(&mut s, "file.save_as", json!({"path": path}));
    run(&mut s, "file.open", json!({"path": path}));
    assert_eq!(run(&mut s, "comment.list", json!({"page": 1}))["total"], 0);
    let there = run(&mut s, "comment.list", json!({"page": page}));
    assert_eq!(there["total"], 1, "{there}");
    assert_eq!(there["comments"][0]["shape"], moved);
    let layers = run(&mut s, "layer.list", json!({"page": page}));
    let notes: Vec<&Json> = layers["layers"].as_array().unwrap().iter().filter(|l| l["name"] == "Notes").collect();
    assert_eq!(notes.len(), 1, "{layers}");
    assert_eq!(notes[0]["shapes"], 1, "{layers}");
    check_session(&s).unwrap();
}

#[test]
fn a_copy_to_another_page_is_called_copy_shapes_to_page_in_the_undo_list() {
    let mut s = joined();
    let page = added_page(&mut s, "Destination");
    run(&mut s, "shape.transfer_page", json!({"page": 1, "to": page, "ids": [1], "copy": true}));
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Copy Shapes to Page"));
}

// ---- copy ------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_copy_puts_the_shapes_on_the_clipboard_and_changes_nothing_else() {
    let mut s = joined();
    assert!(s.clipboard().is_none());
    let before = snapshot(&s);
    let r = run(&mut s, "edit.copy", json!({"ids": [1, 3]}));
    assert_eq!(r, json!({"page": 1, "copied": 2}));
    let clip = s.clipboard().unwrap();
    assert_eq!((clip.len(), clip.shape_count(), clip.source_page(), clip.pastes()), (2, 2, 1, 0));
    let now = snapshot(&s);
    assert_eq!(now.document, before.document, "the document is as it was");
    assert_eq!(
        (now.undo_steps, now.redo_steps, now.revision),
        (before.undo_steps, before.redo_steps, before.revision),
        "no undo step, nothing to redraw"
    );
    assert_eq!(now.journal.len(), before.journal.len() + 1, "the call is in the journal: replayed, it puts the same shapes aside");
    // The box of the shapes copied, on the page.
    let (x0, y0, x1, y1) = clip.bounds();
    assert!((x0 - 1.25).abs() < TOL && (y0 - 1.5).abs() < TOL && (x1 - 9.75).abs() < TOL && (y1 - 6.5).abs() < TOL, "{:?}", clip.bounds());
    // A second copy replaces the first.
    run(&mut s, "edit.copy", json!({"ids": [2]}));
    assert_eq!(s.clipboard().unwrap().len(), 1);
}

#[test]
fn a_copy_of_shapes_that_are_not_there_is_refused_and_leaves_the_clipboard() {
    let mut s = joined();
    run(&mut s, "edit.copy", json!({"ids": [1]}));
    let before = snapshot(&s);
    let e = error_of(&mut s, "edit.copy", &json!({"ids": [1, 99]}));
    assert!(bad_params_msg(&e).contains("no shape 99"), "{e}");
    // An empty list is nothing selected, which copies the page (`clip_picture.rs`); what is no list is refused.
    let e = error_of(&mut s, "edit.copy", &json!({"ids": "1"}));
    assert!(bad_params_msg(&e).contains("`ids` must be an array of shape ids"), "{e}");
    let e = error_of(&mut s, "edit.copy", &json!({"ids": [1], "page": 5}));
    assert!(bad_params_msg(&e).contains("there is no page 5"), "{e}");
    assert_unchanged(&s, &before, "refused copies");
    assert_eq!(s.clipboard().unwrap().len(), 1, "the clipboard holds the first copy still");
}

// ---- paste -----------------------------------------------------------------------------------------------------------------------

#[test]
fn a_paste_puts_copies_a_step_right_and_down_with_new_ids_on_top_and_leaves_the_originals() {
    let mut s = joined();
    let (c1, c3) = (corners(doc(&s), 1), corners(doc(&s), 3));
    let masters = doc(&s).masters.len();
    let step = paste_step(doc(&s), 1);
    run(&mut s, "edit.copy", json!({"ids": [1, 3]}));
    let steps = s.history().unwrap().undo_len();
    let r = run(&mut s, "edit.paste", json!({}));
    assert_eq!(r["page"], 1);
    assert_eq!(r["created"], 2);
    let ids = ids_of(&r);
    assert_eq!(ids, [5, 6], "new ids above the highest of the page, in the order of the drawing");
    let d = doc(&s);
    assert_eq!(top(d), [1, 2, 3, 4, 5, 6], "on top, in order");
    assert_corners("copy of 1", d, 5, shifted(c1, (step, -step)));
    assert_corners("copy of 3", d, 6, shifted(c3, (step, -step)));
    assert_corners("original 1", d, 1, c1);
    assert_corners("original 3", d, 3, c3);
    assert_eq!(d.masters.len(), masters, "the masters the copies use are the document's, not a second copy of them");
    assert_eq!(shape_of(d, 5).master, shape_of(d, 1).master);
    assert_eq!(shape_of(d, 5).name.as_deref(), Some("Rectangle.5"), "a name that ends in the id ends in the copy's");
    assert_eq!(s.history().unwrap().undo_len(), steps + 1, "one undo step");
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Paste"));
    assert_eq!(s.clipboard().unwrap().pastes(), 1);
    // A second paste of the same copy is another step on.
    let again = ids_of(&run(&mut s, "edit.paste", json!({})));
    assert_eq!(again, [7, 8]);
    assert_corners("second paste", doc(&s), 7, shifted(c1, (2.0 * step, -2.0 * step)));
    // One undo takes the second paste back, and the very document returns.
    let before_second = doc(&s).clone();
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(top(doc(&s)), [1, 2, 3, 4, 5, 6]);
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(doc(&s), &before_second);
    assert_eq!(check_session(&s), Ok(()));
}

/// A blank drawing whose page is the paper `size` in landscape, at the drawing scale `scale` when one is given, with one rectangle at (100, 100) mm on paper.
fn one_rectangle_on(size: &str, scale: Option<&str>) -> (Session, u32) {
    let mut s = blank_session();
    run(&mut s, "page.size", json!({"preset": size}));
    run(&mut s, "page.orientation", json!({"orientation": "landscape"}));
    if let Some(preset) = scale {
        run(&mut s, "page.scale", json!({"preset": preset}));
    }
    let id = drop_shape(&mut s, "rectangle", 100.0 / 25.4, 100.0 / 25.4);
    (s, id)
}

/// The corners of `id` are `was` moved `mm` right and `mm` down, in millimetres of drawing.
fn assert_stepped(what: &str, s: &Session, id: u32, was: [P; 4], mm: f64) {
    let got = corners(doc(s), id);
    let by = mm / 25.4;
    let want = shifted(was, (by, -by));
    assert!(
        got.iter().zip(&want).all(|(g, w)| (g.0 - w.0).abs() < 1.0e-6 && (g.1 - w.1).abs() < 1.0e-6),
        "{what}: shape {id} has corners {got:?}, want {want:?}, {mm} mm right and down"
    );
}

#[test]
fn v12_a_paste_and_a_duplicate_with_no_place_step_by_three_percent_of_the_pages_width() {
    // Census: 8.91 mm on A4 landscape, 12.6 mm on A3 landscape, and 89.1 mm of drawing on A4 landscape at 1 mm : 10 mm.
    for (size, scale, mm) in [("a4", None, 8.91), ("a3", None, 12.6), ("a4", Some("metric_1_10"), 89.1)] {
        let (mut s, r) = one_rectangle_on(size, scale);
        let was = corners(doc(&s), r);
        run(&mut s, "edit.copy", json!({"ids": [r]}));
        let first = ids_of(&run(&mut s, "edit.paste", json!({})))[0];
        assert_stepped(&format!("{size} {scale:?}: Ctrl+V"), &s, first, was, mm);
        let second = ids_of(&run(&mut s, "edit.paste", json!({})))[0];
        assert_stepped(&format!("{size} {scale:?}: the second Ctrl+V"), &s, second, was, 2.0 * mm);
        let duplicate = ids_of(&run(&mut s, "shape.duplicate", json!({"ids": [r]})))[0];
        assert_stepped(&format!("{size} {scale:?}: Ctrl+D"), &s, duplicate, was, mm);
        assert_eq!(check_session(&s), Ok(()));
    }
}

#[test]
fn the_step_is_read_from_the_pages_width_when_the_command_runs() {
    // A page that Auto Size or Page Setup widened between the copy and the paste steps wider.
    let (mut s, r) = one_rectangle_on("a4", None);
    let was = corners(doc(&s), r);
    run(&mut s, "edit.copy", json!({"ids": [r]}));
    run(&mut s, "page.size", json!({"width": 20.0, "height": 8.0}));
    let pasted = ids_of(&run(&mut s, "edit.paste", json!({})))[0];
    assert_stepped("after the page widened", &s, pasted, was, 0.6 * 25.4);
    // A tall page steps by its width, not its height, down as well as right.
    run(&mut s, "page.size", json!({"width": 4.0, "height": 30.0}));
    let duplicate = ids_of(&run(&mut s, "shape.duplicate", json!({"ids": [r]})))[0];
    assert_stepped("a tall page", &s, duplicate, was, 0.12 * 25.4);
}

/// The pin of `id`, in millimetres.
fn pin_mm(s: &Session, id: u32) -> P {
    (num(doc(s), id, "PinX") * 25.4, num(doc(s), id, "PinY") * 25.4)
}

fn assert_pins_mm(s: &Session, ids: &[u32], want: &[P], what: &str) {
    for (id, want) in ids.iter().zip(want) {
        let got = pin_mm(s, *id);
        assert!((got.0 - want.0).abs() < 0.001 && (got.1 - want.1).abs() < 0.001, "{what}: shape {id} at {got:?} mm, want {want:?}");
    }
}

#[test]
fn v13_each_later_paste_with_no_place_steps_from_the_copy_before_it() {
    // Census: a rectangle with its pin at (90, 140) mm on A4 landscape, copied, pasted at (240, 60) mm (what a click on empty paper there sends), then twice
    // with no place: the copies stand at the click and a step of 8.91 mm right and down of the one before.
    let mut s = blank_session();
    run(&mut s, "page.size", json!({"preset": "a4"}));
    run(&mut s, "page.orientation", json!({"orientation": "landscape"}));
    let r = drop_shape(&mut s, "rectangle", 90.0 / 25.4, 140.0 / 25.4);
    run(&mut s, "edit.copy", json!({"ids": [r]}));
    let steps = s.history().unwrap().undo_len();
    let first = ids_of(&run(&mut s, "edit.paste", json!({"x": 240.0 / 25.4, "y": 60.0 / 25.4})))[0];
    let second = ids_of(&run(&mut s, "edit.paste", json!({})))[0];
    let third = ids_of(&run(&mut s, "edit.paste", json!({})))[0];
    assert_pins_mm(&s, &[first, second, third], &[(240.0, 60.0), (248.91, 51.09), (257.82, 42.18)], "after a paste at a place");
    assert_eq!(s.history().unwrap().undo_len(), steps + 3, "three undo steps");
    for left in [[r, first, second].as_slice(), &[r, first], &[r]] {
        assert_eq!(s.history().unwrap().next_undo_label(), Some("Paste"));
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(top(doc(&s)), left, "the copies go in order");
    }
    // A paste at a place later moves what follows: the next steps from it.
    let at = ids_of(&run(&mut s, "edit.paste", json!({"x": 100.0 / 25.4, "y": 100.0 / 25.4})))[0];
    let after = ids_of(&run(&mut s, "edit.paste", json!({})))[0];
    assert_pins_mm(&s, &[at, after], &[(100.0, 100.0), (108.91, 91.09)], "after another place");
    // A new copy starts from the originals again, and with no place at all the nth paste is n steps from them.
    run(&mut s, "edit.copy", json!({"ids": [r]}));
    let made: Vec<u32> = (0..3).map(|_| ids_of(&run(&mut s, "edit.paste", json!({})))[0]).collect();
    assert_pins_mm(&s, &made, &[(98.91, 131.09), (107.82, 122.18), (116.73, 113.27)], "with no place");
    assert_eq!(check_session(&s), Ok(()));
}

/// A4 landscape with one rectangle at (90, 140) mm, copied.
fn copied_rectangle() -> (Session, u32) {
    let mut s = blank_session();
    run(&mut s, "page.size", json!({"preset": "a4"}));
    run(&mut s, "page.orientation", json!({"orientation": "landscape"}));
    let r = drop_shape(&mut s, "rectangle", 90.0 / 25.4, 140.0 / 25.4);
    run(&mut s, "edit.copy", json!({"ids": [r]}));
    (s, r)
}

#[test]
fn v14_a_paste_with_the_original_selected_steps_one_from_the_original_not_two() {
    // Census (c): copy, paste; select the original again and paste: the second copy is one step from the original too.
    let (mut s, r) = copied_rectangle();
    let steps = s.history().unwrap().undo_len();
    let first = ids_of(&run(&mut s, "edit.paste", json!({"selected": [r]})))[0];
    let second = ids_of(&run(&mut s, "edit.paste", json!({"selected": [r]})))[0];
    assert_pins_mm(&s, &[first, second], &[(98.91, 131.09), (98.91, 131.09)], "the original selected");
    assert_eq!(s.history().unwrap().undo_len(), steps + 2, "two undo steps");
    for _ in 0..2 {
        assert_eq!(s.history().unwrap().next_undo_label(), Some("Paste"));
        run(&mut s, "edit.undo", json!({}));
    }
    assert_eq!(top(doc(&s)), [r]);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn v14_a_paste_with_the_copy_before_it_selected_goes_one_step_on_from_that_copy() {
    // Each paste selects its copy, so the next with that selection steps from it, as V13 does.
    let (mut s, r) = copied_rectangle();
    let first = ids_of(&run(&mut s, "edit.paste", json!({"selected": [r]})))[0];
    let second = ids_of(&run(&mut s, "edit.paste", json!({"selected": [first]})))[0];
    let third = ids_of(&run(&mut s, "edit.paste", json!({"selected": [second]})))[0];
    assert_pins_mm(&s, &[first, second, third], &[(98.91, 131.09), (107.82, 122.18), (116.73, 113.27)], "the copy before it selected");
}

#[test]
fn v14_any_other_selection_or_none_keeps_the_step_from_the_copy_before() {
    // Not the originals exactly: an unrelated shape, the original with another, an empty list, null, nothing given.
    let (mut s, r) = copied_rectangle();
    let other = drop_shape(&mut s, "rectangle", 200.0 / 25.4, 50.0 / 25.4);
    let first = ids_of(&run(&mut s, "edit.paste", json!({})))[0];
    let unrelated = ids_of(&run(&mut s, "edit.paste", json!({"selected": [other]})))[0];
    let more = ids_of(&run(&mut s, "edit.paste", json!({"selected": [r, other]})))[0];
    let empty = ids_of(&run(&mut s, "edit.paste", json!({"selected": []})))[0];
    let null = ids_of(&run(&mut s, "edit.paste", json!({"selected": null})))[0];
    assert_pins_mm(
        &s,
        &[first, unrelated, more, empty, null],
        &[(98.91, 131.09), (107.82, 122.18), (116.73, 113.27), (125.64, 104.36), (134.55, 95.45)],
        "each a step from the copy before",
    );
    // The original again, with nothing else: one step from the original, and the next goes on from it.
    let back = ids_of(&run(&mut s, "edit.paste", json!({"selected": [r]})))[0];
    let after = ids_of(&run(&mut s, "edit.paste", json!({})))[0];
    assert_pins_mm(&s, &[back, after], &[(98.91, 131.09), (107.82, 122.18)], "the original selected, then none");
}

#[test]
fn v14_the_originals_in_any_order_or_named_twice_are_the_originals_and_a_place_given_wins() {
    let (mut s, r) = copied_rectangle();
    let two = drop_shape(&mut s, "rectangle", 150.0 / 25.4, 60.0 / 25.4);
    run(&mut s, "edit.copy", json!({"ids": [two, r]}));
    let first = ids_of(&run(&mut s, "edit.paste", json!({"selected": [r, two, r]})))[0];
    let second = ids_of(&run(&mut s, "edit.paste", json!({"selected": [two, r]})))[0];
    assert_pins_mm(&s, &[first, second], &[(98.91, 131.09), (98.91, 131.09)], "both originals, in either order");
    // A paste at a place is unchanged by what is selected.
    let at = ids_of(&run(&mut s, "edit.paste", json!({"selected": [r, two], "x": 100.0 / 25.4, "y": 100.0 / 25.4})))[0];
    assert!(at > second);
    let (cx, cy) = ((90.0 + 150.0) / 2.0, (140.0 + 60.0) / 2.0);
    let (gx, gy) = pin_mm(&s, at);
    assert!((gx - (90.0 + 100.0 - cx)).abs() < 0.001 && (gy - (140.0 + 100.0 - cy)).abs() < 0.001, "the middle of the pair at (100, 100): {gx} {gy}");
}

#[test]
fn v14_a_selection_of_the_originals_counts_after_a_paste_at_a_place_and_only_on_their_page() {
    let (mut s, r) = copied_rectangle();
    let click = ids_of(&run(&mut s, "edit.paste", json!({"x": 240.0 / 25.4, "y": 60.0 / 25.4})))[0];
    // With the original selected: one step from the original, not from the click's copy.
    let from_original = ids_of(&run(&mut s, "edit.paste", json!({"selected": [r]})))[0];
    // With nothing selected: a step from the copy the paste before put.
    let after = ids_of(&run(&mut s, "edit.paste", json!({})))[0];
    assert_pins_mm(&s, &[click, from_original, after], &[(240.0, 60.0), (98.91, 131.09), (107.82, 122.18)], "after a click paste");
    // Another page: the originals are not on it, so the first paste of a fresh copy is where they were whatever is selected.
    let second_page = u32::try_from(run(&mut s, "page.add", json!({"name": "Second"}))["id"].as_u64().unwrap()).unwrap();
    run(&mut s, "edit.copy", json!({"ids": [r]}));
    let elsewhere = ids_of(&run(&mut s, "edit.paste", json!({"page": second_page, "selected": [r]})))[0];
    assert_eq!(pin_on_mm(&s, second_page, elsewhere), (90.0, 140.0), "on another page the first paste is at the originals' place");
}

/// The pin of `id` on `page`, in millimetres, to the hundredth.
fn pin_on_mm(s: &Session, page: u32, id: u32) -> P {
    let round = |v: f64| (v * 25.4 * 100.0).round() / 100.0;
    (round(crate::stencil_open::num(doc(s), page, id, "PinX")), round(crate::stencil_open::num(doc(s), page, id, "PinY")))
}

#[test]
fn v14_selected_that_is_not_a_list_of_whole_numbers_is_refused() {
    let (mut s, r) = copied_rectangle();
    for bad in [json!("1"), json!({"id": r}), json!([r, "x"]), json!([-1]), json!([1.5])] {
        let e = error_of(&mut s, "edit.paste", &json!({"selected": bad}));
        assert!(matches!(e, EngineError::BadParams { .. }), "{bad}: {e}");
    }
    let huge: Vec<u32> = (0..5_000).collect();
    let first = ids_of(&run(&mut s, "edit.paste", json!({"selected": huge})))[0];
    assert_pins_mm(&s, &[first], &[(98.91, 131.09)], "more ids than a copy can hold are no selection of the originals, and no error");
}

#[test]
fn a_paste_at_a_place_puts_the_middle_of_the_copies_there() {
    let mut s = joined();
    let c1 = corners(doc(&s), 1);
    run(&mut s, "edit.copy", json!({"ids": [1]}));
    // The copy's middle is (2, 2) on the page: to (7, 7) is a move of (5, 5).
    let ids = ids_of(&run(&mut s, "edit.paste", json!({"x": 7.0, "y": 7.0})));
    assert_corners("pasted at a place", doc(&s), ids[0], shifted(c1, (5.0, 5.0)));
    // x and y go together.
    let e = error_of(&mut s, "edit.paste", &json!({"x": 1.0}));
    assert!(bad_params_msg(&e).contains("go together"), "{e}");
    assert!(matches!(error_of(&mut s, "edit.paste", &json!({"x": 1.0e9, "y": 0.0})), EngineError::BadParams { .. }));
}

#[test]
fn a_paste_with_nothing_on_the_clipboard_is_not_enabled() {
    let mut s = joined();
    let info = s.commands().into_iter().find(|i| i.id == "edit.paste").unwrap();
    assert!(!info.enabled && info.disabled_reason.as_deref() == Some("the clipboard is empty"), "{info:?}");
    let before = snapshot(&s);
    assert!(matches!(error_of(&mut s, "edit.paste", &json!({})), EngineError::Disabled { .. }));
    assert_unchanged(&s, &before, "a paste with nothing to paste");
    run(&mut s, "edit.copy", json!({"ids": [1]}));
    assert!(s.commands().into_iter().find(|i| i.id == "edit.paste").unwrap().enabled);
}

#[test]
fn a_paste_into_another_page_works_and_the_first_one_is_where_the_shapes_were() {
    let mut s = joined();
    run(&mut s, "page.add", json!({"name": "Second"}));
    let second = doc(&s).pages.iter().nth(1).unwrap().id;
    let c1 = corners(doc(&s), 1);
    run(&mut s, "edit.copy", json!({"ids": [1, 2, 4]}));
    let r = run(&mut s, "edit.paste", json!({"page": second}));
    assert_eq!(r["page"], second);
    let d = doc(&s);
    let ids = ids_of(&r);
    assert_eq!(ids, [1, 2, 3], "the ids of a page are its own: the second page has none yet");
    let page = d.page(second).unwrap();
    assert_eq!(page.shapes.iter().map(|s| s.id).collect::<Vec<_>>(), [1, 2, 3]);
    let moved = shape_corners(d, second, 1).unwrap();
    assert!(moved.iter().zip(&c1).all(|(a, b)| near_p(*a, *b)), "the first paste on another page is where the shapes were");
    // The connector between them is glued to its copies on that page, and the first page is as it was.
    let rows: Vec<(u32, String, u32, u32)> =
        page.connects.iter().map(|c| (c.from_sheet, c.from_cell.as_deref().unwrap_or("").to_owned(), c.to_sheet, c.to_part.unwrap_or(0))).collect();
    assert_eq!(rows.len(), 2);
    assert!(rows.iter().all(|(from, _, to, _)| *from == 3 && (*to == 1 || *to == 2)), "{rows:?}");
    assert_eq!(top(d), [1, 2, 3, 4]);
    // The next paste on that page is a step on.
    let again = ids_of(&run(&mut s, "edit.paste", json!({"page": second})));
    assert_eq!(again, [4, 5, 6]);
    let on = paste_step(doc(&s), second);
    let stepped = shape_corners(doc(&s), second, 4).unwrap();
    assert!(stepped.iter().zip(&c1).all(|(a, b)| near_p(*a, (b.0 + on, b.1 - on))));
    let e = error_of(&mut s, "edit.paste", &json!({"page": 77}));
    assert!(bad_params_msg(&e).contains("no page 77"), "{e}");
}

#[test]
fn a_connector_pasted_on_another_page_without_its_shape_has_a_plain_end_though_nothing_moved() {
    let mut s = joined();
    run(&mut s, "page.add", json!({"name": "Second"}));
    let second = doc(&s).pages.iter().nth(1).unwrap().id;
    let (b0, e0) = (end(doc(&s), 4, "Begin"), end(doc(&s), 4, "End"));
    // The connector and the shape at its begin: the first paste on another page is where they were, so no cell is written to move them.
    run(&mut s, "edit.copy", json!({"ids": [1, 4]}));
    let ids = ids_of(&run(&mut s, "edit.paste", json!({"page": second})));
    assert_eq!(ids, [1, 2]);
    let d = doc(&s);
    let copy = d.find_shape(Owner::Page(second), 2).unwrap();
    let sheet = &d.shape(&copy).unwrap().sheet;
    let formula = |name: &str| match sheet.lookup(&CellAddr::direct(name)) {
        Lookup::Found(c) => c.formula.text().map(str::to_owned),
        _ => None,
    };
    assert!(formula("BeginX").unwrap().starts_with("PAR(PNT(Sheet.1!"), "glued to the copy of 1");
    assert_eq!(formula("EndX"), None, "a plain point at the end");
    assert_eq!(formula("EndY"), None);
    let num_of = |name: &str| match sheet.lookup(&CellAddr::direct(name)) {
        Lookup::Found(c) => c.value.as_ref().and_then(|v| v.number()).unwrap(),
        _ => panic!("{name}"),
    };
    assert!(near_p((num_of("BeginX"), num_of("BeginY")), b0) && near_p((num_of("EndX"), num_of("EndY")), e0), "where they were");
    assert_eq!(d.page(second).unwrap().connects.len(), 1);
}

#[test]
fn a_connector_copied_with_both_its_shapes_is_glued_to_the_copies_and_follows_them() {
    let mut s = joined();
    let (b0, e0) = (end(doc(&s), 4, "Begin"), end(doc(&s), 4, "End"));
    let f0 = connects(doc(&s));
    let step = paste_step(doc(&s), 1);
    run(&mut s, "edit.copy", json!({"ids": [4, 1, 2]}));
    let ids = ids_of(&run(&mut s, "edit.paste", json!({})));
    assert_eq!(ids, [5, 6, 7], "in the order of the drawing: the shapes, then the connector");
    let d = doc(&s);
    // Glued to 5 and 6, the copies of 1 and 2, by formulas that name them and by Connect rows.
    let begin = local(d, 7, "BeginX").unwrap().0.unwrap();
    let finish = local(d, 7, "EndX").unwrap().0.unwrap();
    assert!(begin.starts_with("PAR(PNT(Sheet.5!") && finish.starts_with("PAR(PNT(Sheet.6!"), "{begin} / {finish}");
    let rows = connects(d);
    assert_eq!(&rows[..f0.len()], &f0[..], "the originals' rows are as they were");
    let new: Vec<_> = rows[f0.len()..].to_vec();
    assert_eq!(new.len(), 2);
    assert!(new.iter().any(|(from, cell, to, _)| (*from, cell.as_str(), *to) == (7, "BeginX", 5)));
    assert!(new.iter().any(|(from, cell, to, _)| (*from, cell.as_str(), *to) == (7, "EndX", 6)));
    // The ends are the originals' moved by the offset, and the originals did not move.
    assert!(near_p(end(d, 7, "Begin"), (b0.0 + step, b0.1 - step)) && near_p(end(d, 7, "End"), (e0.0 + step, e0.1 - step)));
    assert!(near_p(end(d, 4, "Begin"), b0) && near_p(end(d, 4, "End"), e0));
    // The copy follows its shape; the original does not.
    run(&mut s, "shape.move", json!({"ids": [6], "dx": 1.0, "dy": 0.0}));
    let d = doc(&s);
    assert!(end(d, 7, "End").0 > e0.0 + step + 0.5, "the copy's end moved with its shape");
    assert!(near_p(end(d, 4, "End"), e0), "the original connector stayed with the original shape");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_connector_copied_without_a_shape_it_is_glued_to_has_a_plain_end_there() {
    let mut s = joined();
    let (b0, e0) = (end(doc(&s), 4, "Begin"), end(doc(&s), 4, "End"));
    let step = paste_step(doc(&s), 1);
    run(&mut s, "edit.copy", json!({"ids": [4, 1]}));
    let ids = ids_of(&run(&mut s, "edit.paste", json!({})));
    assert_eq!(ids, [5, 6]);
    let d = doc(&s);
    // Glued to the copy of 1 at the begin; at the end a point, where the end was, moved with the rest.
    assert_eq!(local(d, 6, "EndX").unwrap().0, None);
    assert_eq!(local(d, 6, "EndY").unwrap().0, None);
    assert!(local(d, 6, "BeginX").unwrap().0.unwrap().starts_with("PAR(PNT(Sheet.5!"));
    let rows = connects(d);
    assert_eq!(rows.iter().filter(|(from, ..)| *from == 6).count(), 1);
    assert!(rows.contains(&(6, "BeginX".to_owned(), 5, 100 + (rows.iter().find(|r| r.0 == 6).unwrap().3 - 100))));
    assert!(near_p(end(d, 6, "Begin"), (b0.0 + step, b0.1 - step)) && near_p(end(d, 6, "End"), (e0.0 + step, e0.1 - step)));
    // The originals are as they were: the connector is still glued to 1 and 2.
    assert!(near_p(end(d, 4, "Begin"), b0) && near_p(end(d, 4, "End"), e0));
    assert_eq!(rows.iter().filter(|(from, ..)| *from == 4).count(), 2);
    // The free end is a free end: moving the copy of 1 leaves it where it is.
    let free = end(d, 6, "End");
    run(&mut s, "shape.move", json!({"ids": [5], "dx": 0.0, "dy": 1.0}));
    assert!(near_p(end(doc(&s), 6, "End"), free));
    // A connector alone: both ends plain points.
    run(&mut s, "edit.copy", json!({"ids": [4]}));
    let alone = ids_of(&run(&mut s, "edit.paste", json!({})))[0];
    assert_eq!(connects(doc(&s)).iter().filter(|(from, ..)| *from == alone).count(), 0);
    let step = paste_step(doc(&s), 1);
    assert!(near_p(end(doc(&s), alone, "Begin"), (b0.0 + step, b0.1 - step)));
}

#[test]
fn the_copy_of_a_shape_is_a_picture_of_the_original_moved() {
    let mut s = joined();
    run(&mut s, "shape.set_text", json!({"id": 1, "text": "Hello"}));
    let before = render(&s);
    run(&mut s, "edit.copy", json!({"ids": [1, 2, 3, 4]}));
    run(&mut s, "edit.paste", json!({"x": 5.5, "y": 4.25}));
    let after = render(&s);
    assert!(after.skipped.is_empty(), "{:?}", after.skipped);
    // The originals are drawn as they were: the page's pixels where nothing was pasted are the same.
    let (w, h) = (before.width as usize, before.height as usize);
    let mut same = 0usize;
    let mut total = 0usize;
    for row in 0..h {
        for col in 0..w {
            let i = (row * w + col) * 4;
            total += 1;
            same += usize::from(before.rgba_premul[i..i + 4] == after.rgba_premul[i..i + 4]);
        }
    }
    assert!(same * 10 > total * 6, "{same} of {total} pixels are as they were");
    // The copy alone, once the originals are deleted, is as much ink as the originals were: the same picture, moved. (It lands a quarter
    // inch above them, so on the page with them its white fills cover some of their outlines, and the two cannot be counted together.)
    let ink =
        |r: &Rendered| (0..r.width as usize * r.height as usize).filter(|i| r.rgba_premul[i * 4 + 3] > 128 && r.rgba_premul[i * 4] < 100).count();
    run(&mut s, "shape.delete", json!({"ids": [1, 2, 3, 4]}));
    let (copy, original) = (ink(&render(&s)), ink(&before));
    assert!(copy * 20 >= original * 19 && copy * 20 <= original * 21, "the copy holds {copy} dark pixels, the originals {original}");
}

#[test]
fn text_fields_and_formatting_copy_with_the_shape() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    run(&mut s, "shape.set_text", json!({"id": a, "text": "Hello, world"}));
    run(&mut s, "shape.set_text", json!({"id": a, "text": "big ", "start": 7, "end": 7}));
    let (text, cells): (Option<std::sync::Arc<diacraft_doc::Text>>, Vec<_>) = {
        let shape = shape_of(doc(&s), a);
        (shape.text.clone(), shape.sheet.cells.iter().map(|(n, c)| (n.as_str().to_owned(), c.clone())).collect())
    };
    run(&mut s, "edit.copy", json!({"ids": [a]}));
    let b = ids_of(&run(&mut s, "edit.paste", json!({})))[0];
    let copy = shape_of(doc(&s), b);
    assert_eq!(copy.text, text, "the text, its parts and its runs");
    for (name, original) in cells.iter().filter(|(n, _)| n != "PinX" && n != "PinY") {
        assert_eq!(copy.sheet.cells.get(&diacraft_doc::CellName::new(name)), Some(original), "{name}");
    }
    // The copy is edited alone.
    run(&mut s, "shape.set_text", json!({"id": b, "text": "other"}));
    assert_eq!(shape_of(doc(&s), a).text, text);
}

// ---- cut and duplicate -----------------------------------------------------------------------------------------------------------

#[test]
fn a_cut_copies_and_deletes_in_one_step_and_a_paste_after_it_brings_the_shapes_back_with_new_ids() {
    let mut s = joined();
    let (c1, c2) = (corners(doc(&s), 1), corners(doc(&s), 2));
    let step = paste_step(doc(&s), 1);
    let steps = s.history().unwrap().undo_len();
    let r = run(&mut s, "edit.cut", json!({"ids": [1, 2]}));
    assert_eq!(r, json!({"page": 1, "cut": 2}));
    let d = doc(&s);
    assert_eq!(top(d), [3, 4], "the connector stays, with its ends plain points");
    assert!(d.page(1).unwrap().connects.is_empty());
    assert_eq!(s.history().unwrap().undo_len(), steps + 1);
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Cut"));
    assert_eq!(s.clipboard().unwrap().len(), 2);
    // The shapes come back at the same place on the page they were cut from?: a step on, since they were on this page.
    let ids = ids_of(&run(&mut s, "edit.paste", json!({})));
    assert_eq!(ids, [5, 6], "4 is the highest on the page, and 1 and 2 were given");
    assert_corners("pasted after a cut", doc(&s), 5, shifted(c1, (step, -step)));
    assert_corners("pasted after a cut", doc(&s), 6, shifted(c2, (step, -step)));
    // One undo takes the paste back and one more the cut: the very document.
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(top(doc(&s)), [1, 2, 3, 4]);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_cut_of_a_shape_with_a_connector_to_it_leaves_the_connector_with_a_plain_end_as_a_delete_that_leaves_connectors_does() {
    // A cut sends the shapes selected and no more, so it is the delete, which is `shape.delete` with `connectors: false` (takes the connectors).
    let mut a = joined();
    let mut b = joined();
    run(&mut a, "edit.cut", json!({"ids": [2]}));
    run(&mut b, "shape.delete", json!({"ids": [2], "connectors": false}));
    assert_eq!(doc(&a), doc(&b), "a cut is a delete after the copy");
}

#[test]
fn a_duplicate_copies_and_pastes_on_the_page_at_once_and_leaves_the_clipboard_alone() {
    let mut s = joined();
    let c1 = corners(doc(&s), 1);
    run(&mut s, "edit.copy", json!({"ids": [3]}));
    let held = s.clipboard().unwrap().clone();
    let steps = s.history().unwrap().undo_len();
    let r = run(&mut s, "shape.duplicate", json!({"ids": [1, 2, 4]}));
    assert_eq!(ids_of(&r), [5, 6, 7]);
    assert_eq!(r["created"], 3);
    assert_eq!(s.history().unwrap().undo_len(), steps + 1);
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Duplicate"));
    let step = paste_step(doc(&s), 1);
    assert_corners("duplicate", doc(&s), 5, shifted(c1, (step, -step)));
    assert_eq!(s.clipboard().unwrap().len(), held.len());
    assert_eq!(s.clipboard().unwrap().source_page(), 1);
    assert_eq!(s.clipboard().unwrap().pastes(), 0, "the clipboard is as it was");
    // The glue is to the duplicates.
    assert!(local(doc(&s), 7, "BeginX").unwrap().0.unwrap().starts_with("PAR(PNT(Sheet.5!"));
    // An offset of its own.
    let again = ids_of(&run(&mut s, "shape.duplicate", json!({"ids": [1], "dx": 2.0, "dy": 1.0})))[0];
    assert_corners("duplicate by an offset", doc(&s), again, shifted(c1, (2.0, 1.0)));
    // A distance given on one axis wins on that axis; the other axis takes the page's step.
    let right = ids_of(&run(&mut s, "shape.duplicate", json!({"ids": [1], "dx": 2.0})))[0];
    assert_corners("duplicate by dx alone", doc(&s), right, shifted(c1, (2.0, -step)));
    let up = ids_of(&run(&mut s, "shape.duplicate", json!({"ids": [1], "dy": 1.0})))[0];
    assert_corners("duplicate by dy alone", doc(&s), up, shifted(c1, (step, 1.0)));
    let e = error_of(&mut s, "shape.duplicate", &json!({"ids": [99]}));
    assert!(bad_params_msg(&e).contains("no shape 99"), "{e}");
}

// ---- ids and masters -------------------------------------------------------------------------------------------------------------

#[test]
fn pasted_shapes_never_get_an_id_a_shape_has_had_in_the_session() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    let b = drop_shape(&mut s, "rectangle", 5.0, 2.0);
    run(&mut s, "edit.copy", json!({"ids": [a]}));
    let first = ids_of(&run(&mut s, "edit.paste", json!({})))[0];
    assert_eq!(first, b + 1);
    run(&mut s, "shape.delete", json!({"ids": [first]}));
    let second = ids_of(&run(&mut s, "edit.paste", json!({})))[0];
    assert_eq!(second, first + 1, "the id of the deleted copy is not given again");
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    let third = ids_of(&run(&mut s, "edit.paste", json!({})))[0];
    assert!(third > second, "{third}");
    let d = doc(&s);
    let mut seen = std::collections::HashSet::new();
    assert!(d.page(1).unwrap().shapes.iter().all(|shape| seen.insert(shape.id)));
}

#[test]
fn a_master_a_paste_needs_is_put_back_when_an_undo_took_it_away_and_is_never_copied_twice() {
    let mut s = blank_session();
    assert_eq!(doc(&s).masters.len(), 0);
    let a = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    let master = shape_of(doc(&s), a).master.unwrap();
    run(&mut s, "edit.copy", json!({"ids": [a]}));
    // Undoing the drop takes the master and the shape; the clipboard still holds the shape and the master.
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s).masters.len(), 0);
    let ids = ids_of(&run(&mut s, "edit.paste", json!({})));
    let d = doc(&s);
    assert_eq!(d.masters.len(), 1, "the master is back");
    assert_eq!(shape_of(d, ids[0]).master, Some(master));
    // Pasting again, and dropping the same master again, make no second one.
    run(&mut s, "edit.paste", json!({}));
    drop_shape(&mut s, "rectangle", 8.0, 2.0);
    assert_eq!(doc(&s).masters.len(), 1);
    // A master of another id, dropped after the undo, is not mistaken for the one the clipboard holds.
    let mut t = blank_session();
    let a = drop_shape(&mut t, "rectangle", 2.0, 2.0);
    run(&mut t, "edit.copy", json!({"ids": [a]}));
    run(&mut t, "edit.undo", json!({}));
    let other = drop_shape(&mut t, "ellipse", 6.0, 2.0);
    let ellipse = shape_of(doc(&t), other).master.unwrap();
    assert_eq!(ellipse, master, "the ellipse took the id the rectangle's master had");
    let pasted = ids_of(&run(&mut t, "edit.paste", json!({})))[0];
    let d = doc(&t);
    assert_eq!(d.masters.len(), 2, "the rectangle's master is put back under an id of its own");
    assert_ne!(shape_of(d, pasted).master, Some(ellipse));
    assert_eq!(d.master(shape_of(d, pasted).master.unwrap()).unwrap().name.as_deref(), Some("Rectangle"));
}

#[test]
fn the_clipboard_goes_with_the_document_and_stays_through_undo() {
    let mut s = joined();
    run(&mut s, "edit.copy", json!({"ids": [1]}));
    run(&mut s, "edit.undo", json!({}));
    assert!(s.clipboard().is_some(), "an undo does not empty it");
    run(&mut s, "file.new", json!({}));
    assert!(s.clipboard().is_none(), "a new drawing starts with none: a paste is within one document");
    assert!(!s.commands().into_iter().find(|i| i.id == "edit.paste").unwrap().enabled);
}

// ---- groups ----------------------------------------------------------------------------------------------------------------------

#[test]
fn a_group_is_copied_with_its_members_and_each_gets_an_id() {
    let mut s = joined();
    let g = id_of(&run(&mut s, "shape.group", json!({"ids": [1, 2, 4]})));
    let members: Vec<u32> = shape_of(doc(&s), g).children.iter().map(|m| m.id).collect();
    assert_eq!(members, [1, 2, 4]);
    let (c1, c2) = (corners(doc(&s), 1), corners(doc(&s), 2));
    let step = paste_step(doc(&s), 1);
    run(&mut s, "edit.copy", json!({"ids": [g, 1]}));
    assert_eq!(s.clipboard().unwrap().len(), 1, "a member named with its group goes with the group");
    assert_eq!(s.clipboard().unwrap().shape_count(), 4);
    let r = run(&mut s, "edit.paste", json!({}));
    assert_eq!(r["created"], 4);
    let ids = ids_of(&r);
    assert_eq!(ids, [g + 1]);
    let d = doc(&s);
    let copy: Vec<u32> = shape_of(d, g + 1).children.iter().map(|m| m.id).collect();
    assert_eq!(copy, [g + 2, g + 3, g + 4], "the members have ids of their own");
    // The copies draw where the originals did, a step on; the glue inside the copy is to the copy's members.
    assert_corners("a copy of a member", d, g + 2, shifted(c1, (step, -step)));
    assert_corners("a copy of a member", d, g + 3, shifted(c2, (step, -step)));
    assert!(local(d, g + 4, "BeginX").unwrap().0.unwrap().starts_with(&format!("PAR(PNT(Sheet.{}!", g + 2)));
    assert_corners("the original", d, 1, c1);
    assert_eq!(d.page(1).unwrap().connects.len(), 4);
    // Moved, the copy's connector follows the copy's shapes.
    run(&mut s, "shape.move", json!({"ids": [g + 1], "dx": 2.0, "dy": 0.0}));
    assert_corners("the original stays", doc(&s), 1, c1);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_member_of_a_group_is_copied_alone_as_a_shape_of_the_page_that_draws_as_it_did() {
    for turn in [None, Some((90.0, None)), Some((35.0, Some("horizontal"))), Some((0.0, Some("vertical")))] {
        let mut s = joined();
        let g = id_of(&run(&mut s, "shape.group", json!({"ids": [1, 2, 3]})));
        if let Some((by, flip)) = turn {
            if by != 0.0 {
                run(&mut s, "shape.rotate", json!({"ids": [g], "by": by}));
            }
            if let Some(axis) = flip {
                run(&mut s, "shape.flip", json!({"ids": [g], "axis": axis}));
            }
        }
        let c2 = corners(doc(&s), 2);
        let step = paste_step(doc(&s), 1);
        run(&mut s, "edit.copy", json!({"ids": [2]}));
        let r = run(&mut s, "edit.paste", json!({"page": 1}));
        let copy = ids_of(&r)[0];
        let d = doc(&s);
        assert!(top(d).contains(&copy), "{turn:?}: the copy is on the page and not in the group");
        assert_corners(&format!("{turn:?}"), d, copy, shifted(c2, (step, -step)));
        // It is a shape of the page: it turns like one.
        run(&mut s, "shape.rotate", json!({"ids": [copy], "by": 10}));
        assert_eq!(check_session(&s), Ok(()), "{turn:?}");
    }
}

// ---- a drawing from a file -------------------------------------------------------------------------------------------------------

/// The cells of a shape as text, for comparing a copy with its original: every cell of the sheet with its formula, value, unit and error.
fn cells_of(shape: &Shape) -> Vec<(String, String)> {
    shape
        .sheet
        .cells
        .iter()
        .map(|(name, c)| {
            (
                name.as_str().to_owned(),
                format!("{:?} {:?} {:?} {:?}", c.formula.text(), c.value.as_ref().map(|v| v.text().to_owned()), c.unit, c.error),
            )
        })
        .collect()
}

/// The `Geometry` sections of a shape, whole.
fn geometry_of(shape: &Shape) -> Vec<diacraft_doc::Section> {
    shape.sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry").map(|section| (**section).clone()).collect()
}

#[test]
fn every_shape_and_connector_of_a_file_is_copied_glued_to_the_copies_by_both_kinds_of_glue() {
    let dir = Dir::new();
    let mut s = opened(&dir);
    let originals: Vec<Shape> = [10, 11, 12, 13, 20, 21, 22, 23].iter().map(|id| shape_of(doc(&s), *id).clone()).collect();
    let before_rows = connects(doc(&s));
    let ends: Vec<(P, P)> = [20, 21, 22, 23].iter().map(|id| (end(doc(&s), *id, "Begin"), end(doc(&s), *id, "End"))).collect();
    let step = paste_step(doc(&s), 1);
    run(&mut s, "edit.copy", json!({"ids": [10, 11, 12, 13, 20, 21, 22, 23]}));
    let r = run(&mut s, "edit.paste", json!({}));
    assert_eq!(ids_of(&r), [24, 25, 26, 27, 28, 29, 30, 31], "above the highest id of the file, in order");
    let d = doc(&s);
    // The originals are exactly as they were.
    for original in &originals {
        assert_eq!(shape_of(d, original.id), original, "shape {} is untouched", original.id);
    }
    assert_eq!(&connects(d)[..before_rows.len()], &before_rows[..]);
    // 28 is 20's copy: glued by points to 24 and 25.
    assert_eq!(local(d, 28, "BeginX").unwrap().0.as_deref(), Some("PAR(PNT(Sheet.24!Connections.X1,Sheet.24!Connections.Y1))"));
    assert_eq!(local(d, 28, "EndX").unwrap().0.as_deref(), Some("PAR(PNT(Sheet.25!Connections.X2,Sheet.25!Connections.Y2))"));
    // 29 is 21's copy: glued to the whole of 26 and 27, with the triggers that name them.
    assert_eq!(local(d, 29, "BeginX").unwrap().0.as_deref(), Some("_WALKGLUE(BegTrigger,EndTrigger,WalkPreference)"));
    assert_eq!(local(d, 29, "BegTrigger").unwrap().0.as_deref(), Some("_XFTRIGGER(Sheet.26!EventXFMod)"));
    assert_eq!(local(d, 29, "EndTrigger").unwrap().0.as_deref(), Some("_XFTRIGGER(Sheet.27!EventXFMod)"));
    let rows = connects(d);
    let new: Vec<(u32, String, u32, u32)> = rows[before_rows.len()..].to_vec();
    let want = [
        (28, "BeginX", 24, 100),
        (28, "EndX", 25, 101),
        (29, "BeginX", 26, 3),
        (29, "EndX", 27, 3),
        (30, "BeginX", 24, 102),
        (30, "EndX", 26, 103),
        (31, "BeginX", 25, 100),
        (31, "EndX", 27, 3),
    ];
    for (from, cell, to, part) in want {
        assert!(new.contains(&(from, cell.to_owned(), to, part)), "{from} {cell} {to} {part} in {new:?}");
    }
    assert_eq!(new.len(), want.len());
    // The copies are the originals a step on: the ends, the walked ones too, and the rows of the routes.
    for (k, (b, e)) in ends.iter().enumerate() {
        let id = 28 + u32::try_from(k).unwrap();
        assert!(near_p(end(d, id, "Begin"), (b.0 + step, b.1 - step)) && near_p(end(d, id, "End"), (e.0 + step, e.1 - step)), "connector {id}");
    }
    for (original, copy) in [(20, 28), (21, 29), (22, 30), (23, 31)] {
        let (a, b) = (shape_of(d, original), shape_of(d, copy));
        assert_eq!(geometry_of(a), geometry_of(b), "the route of {copy} is the route of {original}");
        assert_eq!(a.text, b.text, "the label of {copy}");
    }
    // The copies follow their own shapes: moving 24 moves the ends glued to it, in the copies only.
    run(&mut s, "shape.move", json!({"ids": [24, 26], "dx": 0.5, "dy": 0.5}));
    let d = doc(&s);
    assert!(near_p(end(d, 28, "Begin"), (ends[0].0.0 + step + 0.5, ends[0].0.1 - step + 0.5)), "{:?}", end(d, 28, "Begin"));
    assert!(near_p(end(d, 20, "Begin"), ends[0].0), "the original connector did not move");
    assert_eq!(check_session(&s), Ok(()));
    // And the drawing is saved and read back.
    let saved = dir.path("out.vsdx");
    run(&mut s, "file.save_as", json!({"path": saved}));
    let mut t = Session::isolated();
    run(&mut t, "file.open", json!({"path": saved}));
    assert_eq!(top(doc(&t)).len(), 16);
    assert_eq!(connects(doc(&t)).len(), 16);
}

/// A page with a picture (shape 7) beside a box (shape 6).
fn drawing_with_a_picture() -> Vec<u8> {
    use diacraft_testkit::package::{OD, PageSpec, Pkg, VsdxBuilder, shape};
    let png = [0x89, b'P', b'N', b'G', 1, 2, 3];
    let plain = shape(6, r#"<Cell N="PinX" V="2"/><Cell N="PinY" V="2"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/>"#);
    let picture = r#"<Shape ID="7" Type="Foreign"><Cell N="PinX" V="6"/><Cell N="PinY" V="3"/><Cell N="Width" V="2"/><Cell N="Height" V="1"/><ForeignData ForeignType="Bitmap" CompressionType="PNG"><Rel r:id="rId1"/></ForeignData></Shape>"#;
    VsdxBuilder::new()
        .page(PageSpec::new(1, "P").shapes(&format!("{plain}{picture}")).rel("rId1", &format!("{OD}image"), "../media/image1.png"))
        .with(Pkg::new().part("/visio/media/image1.png", "image/png", png))
        .build()
}

#[test]
fn a_picture_is_copied_on_its_page_and_saves_and_is_not_pasted_on_another_page() {
    let dir = Dir::new();
    let path = dir.path("pic.vsdx");
    std::fs::write(&path, drawing_with_a_picture()).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    run(&mut s, "page.add", json!({"name": "Second"}));
    let second = doc(&s).pages.iter().nth(1).unwrap().id;
    run(&mut s, "edit.copy", json!({"ids": [6, 7]}));
    // On another page it is refused, whole: the picture's relationship belongs to the page it is on.
    let before = snapshot(&s);
    let e = error_of(&mut s, "edit.paste", &json!({"page": second}));
    assert!(e.to_string().contains("picture"), "{e}");
    assert_unchanged(&s, &before, "refused");
    assert_eq!(s.clipboard().unwrap().pastes(), 0);
    // On its own page it is a second shape with the same picture, and the file saves and reads back with both.
    let ids = ids_of(&run(&mut s, "edit.paste", json!({})));
    assert_eq!(ids, [8, 9]);
    let d = doc(&s);
    let (a, b) = (shape_of(d, 7), shape_of(d, 9));
    assert_eq!(a.foreign, b.foreign, "the same picture");
    assert!(b.foreign.as_ref().unwrap().picture.is_some());
    let saved = dir.path("out.vsdx");
    run(&mut s, "file.save_as", json!({"path": saved}));
    let mut t = Session::isolated();
    run(&mut t, "file.open", json!({"path": saved}));
    let d = doc(&t);
    assert_eq!(top(d), [6, 7, 8, 9]);
    assert!(shape_of(d, 9).foreign.as_ref().unwrap().picture.is_some() && shape_of(d, 7).foreign.as_ref().unwrap().picture.is_some());
    // A picture can be duplicated, cut and pasted back, and grouped.
    run(&mut t, "shape.duplicate", json!({"ids": [7]}));
    let cut = run(&mut t, "edit.cut", json!({"ids": [9]}));
    assert_eq!(cut["cut"], 1);
    run(&mut t, "edit.paste", json!({}));
    let again = dir.path("again.vsdx");
    run(&mut t, "file.save_as", json!({"path": again}));
    assert!(std::fs::metadata(&again).unwrap().len() > 0);
}

#[test]
fn a_page_transfer_rebinds_the_picture_relationship_before_saving() {
    let dir = Dir::new();
    let path = dir.path("pic.vsdx");
    std::fs::write(&path, drawing_with_a_picture()).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    let second = run(&mut s, "page.add", json!({"name":"Second"}))["id"].as_u64().unwrap() as u32;
    let bytes = shape_of(doc(&s), 7).foreign.as_ref().unwrap().picture.as_ref().unwrap().bytes.clone();
    let id = ids_of(&run(&mut s, "shape.transfer_page", json!({"page":1,"to":second,"ids":[7]})))[0];
    run(&mut s, "file.save", json!({}));
    run(&mut s, "file.open", json!({"path": path}));
    let d = doc(&s);
    assert!(d.find_shape(Owner::Page(1), 7).is_none());
    let shape = d.shape(&d.find_shape(Owner::Page(second), id).unwrap()).unwrap();
    let foreign = shape.foreign.as_ref().unwrap();
    assert!(foreign.rel_id.is_some(), "the destination owns a relationship");
    assert_eq!(foreign.picture.as_ref().unwrap().bytes, bytes);
}

/// A group master (4, holding the box 5) and an instance of it (10, holding 11, which stands for 5), as a file holds them.
fn drawing_with_a_group_master() -> Vec<u8> {
    use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape, shape_with};
    let inner = shape(
        5,
        r#"<Cell N="PinX" V="1"/><Cell N="PinY" V="1"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="0.5" F="Width*0.5"/><Cell N="LocPinY" V="0.5" F="Height*0.5"/>
<Section N="Geometry" IX="0"><Cell N="NoFill" V="0"/><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="2"><Cell N="X" V="1" F="Width"/><Cell N="Y" V="0"/></Row>
<Row T="LineTo" IX="3"><Cell N="X" V="1" F="Width"/><Cell N="Y" V="1" F="Height"/></Row><Row T="LineTo" IX="4"><Cell N="X" V="0"/><Cell N="Y" V="1" F="Height"/></Row></Section>"#,
    );
    let master = shape_with(
        4,
        r#" Type="Group""#,
        &format!(
            r#"<Cell N="PinX" V="2" F="Width*0.5"/><Cell N="PinY" V="1" F="Height*0.5"/><Cell N="Width" V="4"/><Cell N="Height" V="2"/><Cell N="LocPinX" V="2" F="Width*0.5"/><Cell N="LocPinY" V="1" F="Height*0.5"/><Shapes>{inner}</Shapes>"#
        ),
    );
    let instance = shape_with(
        10,
        r#" Master="7" Type="Group""#,
        r#"<Cell N="PinX" V="5"/><Cell N="PinY" V="5"/><Shapes><Shape ID="11" MasterShape="5" Type="Shape"/></Shapes>"#,
    );
    VsdxBuilder::new().master(MasterSpec::new(7, "Pair").shapes(&master)).page(PageSpec::new(1, "Page-1").shapes(&instance)).build()
}

#[test]
fn a_connector_in_a_turned_group_is_copied_alone_with_its_ends_on_the_page_and_one_in_a_flipped_group_is_not() {
    let mut s = joined();
    let g = id_of(&run(&mut s, "shape.group", json!({"ids": [1, 2, 4]})));
    run(&mut s, "shape.rotate", json!({"ids": [g], "by": 35}));
    // The ends of the connector on the page: through the group's pose.
    let on_page = |d: &Document, id: u32, which: &str| {
        let pose = diacraft_engine::draw::Pose {
            pin: (num(d, g, "PinX"), num(d, g, "PinY")),
            loc: (num(d, g, "LocPinX"), num(d, g, "LocPinY")),
            angle: num(d, g, "Angle"),
            flip_x: false,
            flip_y: false,
        };
        pose.up(end(d, id, which))
    };
    let (b, e) = (on_page(doc(&s), 4, "Begin"), on_page(doc(&s), 4, "End"));
    let step = paste_step(doc(&s), 1);
    run(&mut s, "edit.copy", json!({"ids": [4]}));
    let copy = ids_of(&run(&mut s, "edit.paste", json!({})))[0];
    let d = doc(&s);
    assert!(
        near_p(end(d, copy, "Begin"), (b.0 + step, b.1 - step)) && near_p(end(d, copy, "End"), (e.0 + step, e.1 - step)),
        "on the page, a step on"
    );
    assert_eq!(top(d).last(), Some(&copy), "a shape of the page");
    assert_eq!(connects(d).iter().filter(|c| c.0 == copy).count(), 0, "its glue was to shapes not copied");
    // In a flipped group it is refused, whole, and the clipboard keeps the copy before.
    run(&mut s, "shape.flip", json!({"ids": [g], "axis": "vertical"}));
    let before = snapshot(&s);
    let e = error_of(&mut s, "edit.copy", &json!({"ids": [4]}));
    assert!(matches!(e, EngineError::Failed { .. }) && e.to_string().contains("flipped group"), "{e}");
    assert_unchanged(&s, &before, "a refused copy");
    assert_eq!(s.clipboard().unwrap().len(), 1);
    // A shape of it that is not a connector is copied.
    run(&mut s, "edit.copy", json!({"ids": [1]}));
}

#[test]
fn a_member_of_a_group_made_from_a_master_is_copied_with_its_group_and_not_alone() {
    let dir = Dir::new();
    let path = dir.path("pair.vsdx");
    std::fs::write(&path, drawing_with_a_group_master()).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    let c11 = corners(doc(&s), 11);
    let step = paste_step(doc(&s), 1);
    assert!((c11[0].0 - 3.5).abs() < TOL && (c11[2].0 - 4.5).abs() < TOL, "the member is drawn from the master: {c11:?}");
    let before = snapshot(&s);
    let e = error_of(&mut s, "edit.copy", &json!({"ids": [11]}));
    assert!(matches!(e, EngineError::Failed { .. }) && e.to_string().contains("copied with its group"), "{e}");
    assert_unchanged(&s, &before, "refused");
    // The group is copied whole: the copy's member still stands for the master's box and is drawn where the member was, a step on.
    run(&mut s, "edit.copy", json!({"ids": [10]}));
    let ids = ids_of(&run(&mut s, "edit.paste", json!({})));
    assert_eq!(ids, [12]);
    let d = doc(&s);
    assert_eq!(shape_of(d, 12).master, shape_of(d, 10).master);
    let member = shape_of(d, 12).children.iter().next().unwrap();
    assert_eq!((member.id, member.master_shape), (13, Some(5)));
    assert_corners("the member of the copy", d, 13, shifted(c11, (step, -step)));
    // Ungrouping an instance would cut its members off from the master they take their cells from: refused.
    let before = snapshot(&s);
    let e = error_of(&mut s, "shape.ungroup", &json!({"ids": [10]}));
    assert!(matches!(e, EngineError::Failed { .. }) && e.to_string().contains("instance of a master"), "{e}");
    assert_unchanged(&s, &before, "refused");
    // A group of instances is grouped and ungrouped as any.
    let g = id_of(&run(&mut s, "shape.group", json!({"ids": [10, 12]})));
    assert_corners("grouped", doc(&s), 11, c11);
    run(&mut s, "shape.ungroup", json!({"ids": [g]}));
    assert_corners("ungrouped", doc(&s), 11, c11);
}

/// A drawing with what a real file holds on a shape: a master, style links, a name, two ids as attributes, text of two runs with a field, `Data1`
/// to `Data3`, and two shapes whose cells name each other.
fn drawing_with_what_a_file_holds() -> Vec<u8> {
    use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape, shape_with};
    let master = shape(
        4,
        r#"<Cell N="PinX" V="1" F="Width*0.5"/><Cell N="PinY" V="0.5" F="Height*0.5"/><Cell N="Width" V="2"/><Cell N="Height" V="1"/>
<Cell N="LocPinX" V="1" F="Width*0.5"/><Cell N="LocPinY" V="0.5" F="Height*0.5"/>
<Section N="Geometry" IX="0"><Cell N="NoFill" V="0"/>
<Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row>
<Row T="LineTo" IX="2"><Cell N="X" V="2" F="Width"/><Cell N="Y" V="0"/></Row>
<Row T="LineTo" IX="3"><Cell N="X" V="2" F="Width"/><Cell N="Y" V="1" F="Height"/></Row>
<Row T="LineTo" IX="4"><Cell N="X" V="0"/><Cell N="Y" V="1" F="Height"/></Row>
<Row T="LineTo" IX="5"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row></Section>"#,
    );
    let rich = shape_with(
        5,
        r#" Master="7" Name="Box.5" NameU="Box.5" UniqueID="{AAAAAAAA-0000-4000-8000-000000000005}" OriginalID="9" LineStyle="3" FillStyle="3" TextStyle="3""#,
        r##"<Cell N="PinX" V="2"/><Cell N="PinY" V="2"/><Cell N="LinePattern" V="1"/><Cell N="LineColor" V="#000000"/><Cell N="LineWeight" V="0.01"/>
<Section N="Character"><Row IX="0"><Cell N="Size" V="0.1667" U="PT"/></Row><Row IX="1"><Cell N="Style" V="1"/><Cell N="Color" V="#FF0000"/></Row></Section>
<Section N="Field"><Row IX="0"><Cell N="Value" V="3" F="PAGENUMBER()"/></Row></Section>
<Text><cp IX="0"/>ab<cp IX="1"/>cd<fld IX="0">3</fld></Text>
<Data1>one</Data1><Data2>two</Data2><Data3>three</Data3>"##,
    );
    let other = shape_with(
        6,
        r#" Master="7" Name="Box.6" NameU="Box.6""#,
        r#"<Cell N="PinX" V="5" F="Sheet.5!PinX+3"/><Cell N="PinY" V="2"/><Cell N="Width" V="2" F="Sheet.5!Width"/>
<Cell N="Height" V="1" F="Sheet.5!Height*1"/>"#,
    );
    VsdxBuilder::new()
        .more_styles(
            r##"<StyleSheet ID="3" NameU="Fancy" Name="Fancy"><Cell N="LineWeight" V="0.05"/><Cell N="LineColor" V="#FF0000"/></StyleSheet>"##,
        )
        .master(MasterSpec::new(7, "Box").shapes(&master).attrs(r#" UniqueID="{BBBBBBBB-0000-4000-8000-000000000007}""#))
        .page(PageSpec::new(1, "Page-1").shapes(&format!("{rich}{other}")))
        .build()
}

#[test]
fn what_a_real_file_holds_on_a_shape_is_copied_with_it_and_the_copy_saves() {
    let dir = Dir::new();
    let path = dir.path("rich.vsdx");
    std::fs::write(&path, drawing_with_what_a_file_holds()).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    let masters = doc(&s).masters.len();
    run(&mut s, "edit.copy", json!({"ids": [5, 6]}));
    let ids = ids_of(&run(&mut s, "edit.paste", json!({})));
    assert_eq!(ids, [7, 8]);
    let d = doc(&s);
    let (a, b) = (shape_of(d, 5), shape_of(d, 7));
    assert_eq!(a.text, b.text, "two runs and a field");
    assert_eq!((&a.data1, &a.data2, &a.data3), (&b.data1, &b.data2, &b.data3));
    assert_eq!(b.data1.as_deref(), Some("one"));
    assert_eq!((a.sheet.links, a.master, &a.master_shape), (b.sheet.links, b.master, &b.master_shape));
    assert_eq!(b.sheet.links.line, Some(3));
    assert_eq!(d.masters.len(), masters, "the master is used, not copied");
    assert_eq!(b.raw.get("UniqueID"), None, "a UniqueID names one shape");
    assert_eq!(b.raw.get("OriginalID"), Some("9"));
    assert_eq!((b.name.as_deref(), b.name_u.as_deref()), (Some("Box.7"), Some("Box.7")));
    // Every cell of the copy is the original's but the pin, which was written to move it.
    let (ca, cb) = (cells_of(a), cells_of(b));
    assert_eq!(
        ca.iter().filter(|(n, _)| !n.starts_with("Pin")).collect::<Vec<_>>(),
        cb.iter().filter(|(n, _)| !n.starts_with("Pin")).collect::<Vec<_>>()
    );
    // The cells that name the other shape name its copy; the pin that was a formula is a number now, as after a drag.
    assert_eq!(local(d, 8, "Width").unwrap().0.as_deref(), Some("Sheet.7!Width"));
    assert_eq!(local(d, 8, "Height").unwrap().0.as_deref(), Some("Sheet.7!Height*1"));
    assert_eq!(local(d, 8, "PinX").unwrap().0, None);
    let step = paste_step(d, 1);
    assert!((num(d, 8, "PinX") - (5.0 + step)).abs() < TOL && (num(d, 8, "PinY") - (2.0 - step)).abs() < TOL);
    // The original still names the original.
    assert_eq!(local(d, 6, "Width").unwrap().0.as_deref(), Some("Sheet.5!Width"));
    // The drawing saves, and is read back with the copy's text, data and links.
    let saved = dir.path("out.vsdx");
    run(&mut s, "file.save_as", json!({"path": saved}));
    let mut t = Session::isolated();
    run(&mut t, "file.open", json!({"path": saved}));
    let (a, b) = (shape_of(doc(&t), 5), shape_of(doc(&t), 7));
    assert_eq!(a.text, b.text);
    assert_eq!((&a.data1, &a.data2, &a.data3), (&b.data1, &b.data2, &b.data3));
    assert_eq!(b.sheet.links.line, Some(3));
    assert_eq!(local(doc(&t), 8, "Width").unwrap().0.as_deref(), Some("Sheet.7!Width"));
}

/// Page 1 holds a box (5, 4 wide), a shape (6) whose cells name it (`Width` is `Sheet.5!Width*0.5`, `PinX` is `Sheet.5!PinX+3`), a connector (7) glued
/// to it by a `PAR` formula and a trigger, and a twin (8) whose `Width` names 6. Page 2 holds a box of the same `ID`, 5, nine wide, which a formula
/// copied there that still said `Sheet.5!` would read.
fn drawing_whose_cells_name_each_other() -> Vec<u8> {
    use diacraft_testkit::package::{PageSpec, VsdxBuilder, shape};
    let boxed = |id: u32, x: f64, width: f64| {
        shape(id, &format!(r#"<Cell N="PinX" V="{x}"/><Cell N="PinY" V="2"/><Cell N="Width" V="{width}"/><Cell N="Height" V="1"/>"#))
    };
    let five = boxed(5, 2.0, 4.0);
    let six = shape(
        6,
        r#"<Cell N="PinX" V="5" F="Sheet.5!PinX+3"/><Cell N="PinY" V="2"/><Cell N="Width" V="2" F="Sheet.5!Width*0.5"/><Cell N="Height" V="1"/>"#,
    );
    let connector = shape(
        7,
        r#"<Cell N="BeginX" V="4" F="PAR(PNT(Sheet.5!PinX,Sheet.5!PinY))"/><Cell N="BeginY" V="2" F="PAR(PNT(Sheet.5!PinX,Sheet.5!PinY))"/><Cell N="EndX" V="8"/><Cell N="EndY" V="2"/>
<Cell N="PinX" V="6" F="(BeginX+EndX)/2"/><Cell N="PinY" V="2" F="(BeginY+EndY)/2"/><Cell N="Width" V="4" F="SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)"/><Cell N="Height" V="0"/>
<Cell N="LocPinX" V="2" F="Width*0.5"/><Cell N="LocPinY" V="0" F="Height*0.5"/><Cell N="Angle" V="0" F="ATAN2(EndY-BeginY,EndX-BeginX)"/>
<Cell N="BegTrigger" V="2" F="_XFTRIGGER(Sheet.5!EventXFMod)"/>"#,
    );
    let twin = shape(8, r#"<Cell N="PinX" V="9"/><Cell N="PinY" V="2"/><Cell N="Width" V="1" F="Sheet.6!Width*0.5"/><Cell N="Height" V="1"/>"#);
    let connects = r#"<Connect FromSheet="7" FromCell="BeginX" FromPart="9" ToSheet="5" ToCell="PinX" ToPart="3"/>"#;
    VsdxBuilder::new()
        .page(PageSpec::new(1, "Page-1").shapes(&format!("{five}{six}{connector}{twin}")).connects(connects))
        .page(PageSpec::new(2, "Page-2").shapes(&boxed(5, 3.0, 9.0)))
        .build()
}

fn formula_on(d: &Document, page: u32, id: u32, name: &str) -> Option<String> {
    let at = d.find_shape(Owner::Page(page), id)?;
    match d.shape(&at)?.sheet.lookup(&CellAddr::direct(name)) {
        Lookup::Found(c) => c.formula.text().map(str::to_owned),
        _ => None,
    }
}

fn value_on(d: &Document, page: u32, id: u32, name: &str) -> Option<String> {
    let at = d.find_shape(Owner::Page(page), id)?;
    match d.shape(&at)?.sheet.lookup(&CellAddr::direct(name)) {
        Lookup::Found(c) => c.value.as_ref().map(|v| v.text().to_owned()),
        _ => None,
    }
}

#[test]
fn a_cell_that_names_a_shape_not_copied_is_its_cached_value_on_another_page_and_keeps_its_formula_on_the_same_one() {
    let dir = Dir::new();
    let path = dir.path("names.vsdx");
    std::fs::write(&path, drawing_whose_cells_name_each_other()).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    // 6, 7 and 8 without 5: on page 2 `Sheet.5!` would be the box there, nine wide.
    run(&mut s, "edit.copy", json!({"ids": [6, 7, 8]}));
    let ids = ids_of(&run(&mut s, "edit.paste", json!({"page": 2})));
    assert_eq!(ids, [6, 7, 8], "page 2 holds only a box with the ID 5, so the copies take the ids above it");
    let d = doc(&s);
    // 6' named 5: it is its value (2), not half the other box's width (4.5).
    assert_eq!((formula_on(d, 2, 6, "Width"), value_on(d, 2, 6, "Width").as_deref()), (None, Some("2")));
    assert_eq!((formula_on(d, 2, 6, "PinX"), value_on(d, 2, 6, "PinX").as_deref()), (None, Some("5")));
    // 7' was glued to 5 by a formula and a trigger and has no Connect row: a plain point, and a trigger that is a value.
    for cell in ["BeginX", "BeginY", "BegTrigger"] {
        assert_eq!(formula_on(d, 2, 7, cell), None, "{cell}");
    }
    assert_eq!(value_on(d, 2, 7, "BeginX").as_deref(), Some("4"));
    assert!(d.page(2).unwrap().connects.is_empty());
    // 8' named 6, which was copied: its copy. The cells that name nothing outside are as they were.
    assert_eq!(formula_on(d, 2, 8, "Width").as_deref(), Some("Sheet.6!Width*0.5"));
    assert_eq!(formula_on(d, 2, 7, "Width").as_deref(), Some("SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)"));
    // The box with the ID 5 on page 2 is untouched, and no cell of the copies reads it: their values are as they were copied.
    assert_eq!(value_on(d, 2, 5, "Width").as_deref(), Some("9"));
    assert_eq!(value_on(d, 2, 6, "Width").as_deref(), Some("2"));
    assert_eq!(check_session(&s), Ok(()));
    // The same copy on its own page keeps the reference to the original, which is there.
    let ids = ids_of(&run(&mut s, "edit.paste", json!({"page": 1})));
    assert_eq!(ids, [9, 10, 11]);
    let d = doc(&s);
    assert_eq!(formula_on(d, 1, 9, "Width").as_deref(), Some("Sheet.5!Width*0.5"));
    assert_eq!(formula_on(d, 1, 11, "Width").as_deref(), Some("Sheet.9!Width*0.5"));
    // Saved and read again, nothing on page 2 names a shape that is not the copy's.
    let saved = dir.path("out.vsdx");
    run(&mut s, "file.save_as", json!({"path": saved}));
    let mut t = Session::isolated();
    run(&mut t, "file.open", json!({"path": saved}));
    assert_eq!(formula_on(doc(&t), 2, 6, "Width"), None);
    assert_eq!(value_on(doc(&t), 2, 6, "Width").as_deref(), Some("2"));
    // Copies of the box with the shapes that name it keep the formulas on page 2 too, naming the copies.
    run(&mut s, "edit.copy", json!({"ids": [5, 6, 7]}));
    let again = ids_of(&run(&mut s, "edit.paste", json!({"page": 2})));
    let d = doc(&s);
    assert_eq!(formula_on(d, 2, again[1], "Width"), Some(format!("Sheet.{}!Width*0.5", again[0])));
    assert_eq!(formula_on(d, 2, again[2], "BeginX"), Some(format!("PAR(PNT(Sheet.{0}!PinX,Sheet.{0}!PinY))", again[0])));
}

/// What a cell of shape `id` on `page` holds: its formula, cached value and error, and whether it is guarded.
fn cell_on(d: &Document, page: u32, id: u32, name: &str) -> (Option<String>, Option<String>, Option<String>, bool) {
    let at = d.find_shape(Owner::Page(page), id).unwrap();
    match d.shape(&at).unwrap().sheet.lookup(&CellAddr::direct(name)) {
        Lookup::Found(c) => (
            c.formula.text().map(str::to_owned),
            c.value.as_ref().map(|v| v.text().to_owned()),
            c.error.as_deref().map(str::to_owned),
            c.is_guarded(),
        ),
        _ => (None, None, None, false),
    }
}

/// Page 1 holds a box (5) and a shape (6) with three cells that name it and are not plain: `Width` with a cached error, `Height` with no cached value,
/// `LocPinX` guarded; and a connector (7) whose begin cells hold an error. Page 2 holds a box with the `ID` 5.
fn drawing_whose_cells_freeze_badly() -> Vec<u8> {
    use diacraft_testkit::package::{PageSpec, VsdxBuilder, shape};
    let boxed = |id: u32, x: f64, width: f64| {
        shape(id, &format!(r#"<Cell N="PinX" V="{x}"/><Cell N="PinY" V="2"/><Cell N="Width" V="{width}"/><Cell N="Height" V="1"/>"#))
    };
    let six = shape(
        6,
        r##"<Cell N="PinX" V="5"/><Cell N="PinY" V="2"/><Cell N="Width" V="2" F="Sheet.5!Width*0.5" E="#REF!"/><Cell N="Height" F="Sheet.5!Height"/>
<Cell N="LocPinX" V="1" F="GUARD(Sheet.5!Width*0.25)"/>"##,
    );
    let connector = shape(
        7,
        r##"<Cell N="BeginX" V="4" F="PAR(PNT(Sheet.5!PinX,Sheet.5!PinY))" E="#REF!"/><Cell N="BeginY" V="2" F="PAR(PNT(Sheet.5!PinX,Sheet.5!PinY))" E="#REF!"/>
<Cell N="EndX" V="8"/><Cell N="EndY" V="2"/><Cell N="PinX" V="6" F="(BeginX+EndX)/2"/><Cell N="PinY" V="2" F="(BeginY+EndY)/2"/>
<Cell N="Width" V="4" F="SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)"/><Cell N="Height" V="0"/><Cell N="LocPinX" V="2" F="Width*0.5"/><Cell N="LocPinY" V="0" F="Height*0.5"/>
<Cell N="Angle" V="0" F="ATAN2(EndY-BeginY,EndX-BeginX)"/>"##,
    );
    VsdxBuilder::new()
        .page(PageSpec::new(1, "Page-1").shapes(&format!("{}{six}{connector}", boxed(5, 2.0, 4.0))))
        .page(PageSpec::new(2, "Page-2").shapes(&boxed(5, 3.0, 9.0)))
        .build()
}

#[test]
fn a_cell_made_its_value_on_another_page_has_no_error_keeps_its_formula_with_no_value_and_loses_a_guard() {
    let dir = Dir::new();
    let path = dir.path("freeze.vsdx");
    std::fs::write(&path, drawing_whose_cells_freeze_badly()).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    // As the file has them.
    assert_eq!(cell_on(doc(&s), 1, 6, "Width"), (Some("Sheet.5!Width*0.5".into()), Some("2".into()), Some("#REF!".into()), false));
    assert_eq!(cell_on(doc(&s), 1, 6, "Height"), (Some("Sheet.5!Height".into()), None, None, false));
    assert!(cell_on(doc(&s), 1, 6, "LocPinX").3, "the guard is read");
    run(&mut s, "edit.copy", json!({"ids": [6, 7]}));
    let ids = ids_of(&run(&mut s, "edit.paste", json!({"page": 2})));
    assert_eq!(ids, [6, 7]);
    let d = doc(&s);
    // The cached error goes with the formula: a constant reports none.
    assert_eq!(cell_on(d, 2, 6, "Width"), (None, Some("2".into()), None, false));
    // No cached value: nothing to be a constant of, so the formula stays and no empty cell, which would read as 0, is made.
    assert_eq!(cell_on(d, 2, 6, "Height"), (Some("Sheet.5!Height".into()), None, None, false));
    // The guard goes with the formula.
    assert_eq!(cell_on(d, 2, 6, "LocPinX"), (None, Some("1".into()), None, false));
    // The end of a connector with an error: a plain point with no error, so a later reroute is not skipped for it.
    for cell in ["BeginX", "BeginY"] {
        let (formula, value, error, _) = cell_on(d, 2, 7, cell);
        assert_eq!((formula, error), (None, None), "{cell}");
        assert!(value.is_some(), "{cell}");
    }
    assert_eq!(check_session(&s), Ok(()));
}
