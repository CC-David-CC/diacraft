//! Owner ruling, 2026-11-30: "DiaCraft honours every Protection lock as the reference does": each lock
//! on each route a person or a program takes. A route passes a locked shape over and acts on the rest, its answer lists the shapes passed over (`locked`) and says why
//! (`says`); when every shape named is locked the command is refused in words and changes nothing. The ShapeSheet is never barred.
//!
//! The lock cells are made as a file holds them (`sheet.set_cell` cannot make a `Protection` cell a shape lacks: adds that beside this task).

use std::sync::Arc;

use diacraft_doc::{Cell as SheetCell, CellAddr, CellEdit, Owner, RawAttrs, RawElement, RawNode, RowKey, SheetRef, Value as Cell, WriteOrigin};
use diacraft_engine::{EngineError, Session};
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder};
use serde_json::{Value, json};

use crate::container::{add_container, assert_box, boxed, info, members, ties};
use crate::edit::{doc, drop_shape, num};
use crate::native_common::Dir;
use crate::{blank_session, run, snapshot};

const TOL: f64 = 1.0e-6;

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < TOL
}

pub(crate) fn set(s: &mut Session, id: u32, cell: &str, formula: &str) {
    run(s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": cell, "formula": formula}));
}

/// Gives shape `id` of page 1 (at any depth) the lock cell `cell` holding `formula`: the cell is made holding 0, as a file holds it, and `sheet.set_cell` writes the formula as
/// the ShapeSheet window does (as `move_lock.rs` makes them).
pub(crate) fn lock(s: &mut Session, id: u32, cell: &str, formula: &str) {
    s.edit("test: a lock cell", |d| {
        let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap());
        d.write_cell(&sheet, &CellAddr::direct(cell), CellEdit::Value(Cell::from_text("0")), WriteOrigin::Drawing)
            .map(|_| ())
            .map_err(|e| EngineError::Internal { cmd: "test".into(), msg: e.to_string() })
    })
    .unwrap();
    set(s, id, cell, formula);
}

/// A rectangle 2 by 1 inches with its pin at (`x`, `y`).
pub(crate) fn box_at(s: &mut Session, x: f64, y: f64) -> u32 {
    let id = drop_shape(s, "rectangle", x, y);
    set(s, id, "Width", "2 in");
    set(s, id, "Height", "1 in");
    id
}

fn try_run(s: &mut Session, id: &str, params: Value) -> Result<Value, EngineError> {
    s.execute(id, &params)
}

/// Runs a command that must be refused; → its words. Nothing changes and no undo step is made.
pub(crate) fn refused(s: &mut Session, id: &str, params: Value) -> String {
    let was = snapshot(s);
    let e = try_run(s, id, params.clone()).expect_err(&format!("{id} {params} was not refused"));
    let now = snapshot(s);
    assert_eq!((now.undo_steps, now.revision), (was.undo_steps, was.revision), "{id}: a refusal makes no undo step");
    assert_eq!(now.document, was.document, "{id}: a refusal changes nothing");
    e.to_string()
}

/// Runs a delete or a cut that the locks leave nothing to remove, makes no undo step and changes nothing in the drawing (owner ruling, 2026-12-05: "Error only if
/// nothing changed"). **A cut answers** (the owner's ruling on Q37: it still copies); → its answer. **A delete fails** in the words of the cut's `says`, with "deleted" for
/// "removed", and the lock's tail; → an answer made of what the cut of the same shapes says (`locked`, `says`) and `deleted` 0, so that the tests of the lists a lock keeps
/// read one shape of answer. The cut is run with `keep_clipboard`, so that the session's clipboard is as it was.
pub(crate) fn kept(s: &mut Session, id: &str, params: Value) -> Value {
    if id != "shape.delete" {
        let was = snapshot(s);
        let answer = run(s, id, params);
        let now = snapshot(s);
        assert_eq!((now.undo_steps, now.revision), (was.undo_steps, was.revision), "{id}: nothing removed makes no undo step");
        assert_eq!(now.document, was.document, "{id}: nothing removed changes nothing");
        return answer;
    }
    let words = refused(s, id, params.clone());
    let mut as_cut = params;
    as_cut["keep_clipboard"] = json!(true);
    let cut = kept(s, "edit.cut", as_cut);
    let said = says(&cut).replace("not removed", "not deleted");
    assert_eq!(
        words,
        format!("`shape.delete` failed: {said}; a lock is cleared in the Protection dialog or the ShapeSheet"),
        "a delete says what a cut says"
    );
    json!({"deleted": 0, "connectors_deleted": [], "locked": cut["locked"], "says": said})
}

/// The name a shape is shown by in the words: its name, else `Sheet.<ID>`.
pub(crate) fn shown(s: &Session, id: u32) -> String {
    let d = doc(s);
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    d.shape(&at).unwrap().name.as_deref().filter(|n| !n.is_empty()).map_or_else(|| format!("Sheet.{id}"), str::to_owned)
}

/// Whether `words` name the shape called `name`, and not a shape whose name only begins with it: "Rectangle.3" does not name the shape "Rectangle".
pub(crate) fn named(words: &str, name: &str) -> bool {
    words.match_indices(name).any(|(at, _)| {
        let rest = &words[at + name.len()..];
        let numbered = rest.strip_prefix('.').is_some_and(|r| r.starts_with(|c: char| c.is_ascii_digit()));
        !numbered && !rest.starts_with(char::is_alphanumeric) && !words[..at].ends_with(char::is_alphanumeric)
    })
}

pub(crate) fn steps(s: &Session) -> usize {
    snapshot(s).undo_steps
}

pub(crate) fn says(answer: &Value) -> String {
    answer["says"].as_str().unwrap_or_else(|| panic!("the answer says nothing: {answer}")).to_owned()
}

pub(crate) fn locked(answer: &Value) -> Vec<u64> {
    answer["locked"].as_array().map(|l| l.iter().filter_map(Value::as_u64).collect()).unwrap_or_default()
}

pub(crate) fn on_page(s: &Session, id: u32) -> bool {
    doc(s).find_shape(Owner::Page(1), id).is_some()
}

fn fill(s: &mut Session, id: u32) -> String {
    run(s, "shape.formatting", json!({"ids": [id], "page": 1}))["shapes"][0]["fill"].as_str().unwrap_or("").to_owned()
}

pub(crate) fn group(s: &mut Session, ids: &[u32]) -> u32 {
    u32::try_from(run(s, "shape.group", json!({"ids": ids, "page": 1}))["id"].as_u64().unwrap()).unwrap()
}

/// Turns Protect Document's Shapes box on: the drawing's settings hold `ProtectShapes` 1, as a file holds it.
fn protect_shapes(s: &mut Session) {
    s.edit("test: protect shapes", |d| {
        let child =
            RawNode::Element(RawElement { name: Arc::from("ProtectShapes"), attrs: RawAttrs::new(), children: vec![RawNode::Text(Arc::from("1"))] });
        let settings = d
            .passthrough
            .nodes_mut()
            .iter_mut()
            .find_map(|p| if let RawNode::Element(el) = &mut p.node { (&*el.name == "DocumentSettings").then_some(el) } else { None });
        match settings {
            Some(el) => el.children.push(child),
            None => d
                .passthrough
                .push(0, RawNode::Element(RawElement { name: Arc::from("DocumentSettings"), attrs: RawAttrs::new(), children: vec![child] })),
        }
        Ok(())
    })
    .unwrap();
}

// ----: size --------------------------------------------------------------------------------------------------------------------

/// By the handles of one shape (`shape.resize` with `id`): a shape 2 by 1 with `LockWidth` dragged by a corner to 3 by 4 comes to 2 by 4, its pin held
/// left and right, and the answer says why; one undo step.
#[test]
fn a_shape_locked_in_width_dragged_by_a_corner_keeps_its_width_and_says_so() {
    let mut s = blank_session();
    let id = box_at(&mut s, 3.0, 3.0);
    lock(&mut s, id, "LockWidth", "1");
    let before = snapshot(&s).undo_steps;
    let answer = run(&mut s, "shape.resize", json!({"id": id, "page": 1, "x": 2.0, "y": 2.5, "width": 3.0, "height": 4.0}));
    let d = doc(&s);
    assert!(near(num(d, id, "Width"), 2.0) && near(num(d, id, "Height"), 4.0), "{} by {}", num(d, id, "Width"), num(d, id, "Height"));
    assert!(near(num(d, id, "PinX"), 3.0) && near(num(d, id, "PinY"), 4.5), "pin {} {}", num(d, id, "PinX"), num(d, id, "PinY"));
    assert_eq!(locked(&answer), [u64::from(id)], "{answer}");
    assert!(says(&answer).contains("is locked against changes to its width"), "{answer}");
    assert_eq!(snapshot(&s).undo_steps, before + 1);
}

/// With `LockHeight` the same drag comes to 3 by 1.
#[test]
fn a_shape_locked_in_height_dragged_by_a_corner_keeps_its_height() {
    let mut s = blank_session();
    let id = box_at(&mut s, 3.0, 3.0);
    lock(&mut s, id, "LockHeight", "1");
    run(&mut s, "shape.resize", json!({"id": id, "page": 1, "x": 2.0, "y": 2.5, "width": 3.0, "height": 4.0}));
    let d = doc(&s);
    assert!(near(num(d, id, "Width"), 3.0) && near(num(d, id, "Height"), 1.0), "{} by {}", num(d, id, "Width"), num(d, id, "Height"));
    assert!(near(num(d, id, "PinX"), 3.5) && near(num(d, id, "PinY"), 3.0), "pin {} {}", num(d, id, "PinX"), num(d, id, "PinY"));
}

/// A shape 2 by 1 with `LockAspect` dragged by its right side to 3 wide comes to 3 by 1.5: its left side stays and it grows up and down about its middle.
#[test]
fn a_shape_locked_in_proportion_dragged_by_a_side_grows_in_proportion() {
    let mut s = blank_session();
    let id = box_at(&mut s, 3.0, 3.0);
    lock(&mut s, id, "LockAspect", "1");
    let answer = run(&mut s, "shape.resize", json!({"id": id, "page": 1, "x": 2.0, "y": 2.5, "width": 3.0, "height": 1.0}));
    let d = doc(&s);
    assert!(near(num(d, id, "Width"), 3.0) && near(num(d, id, "Height"), 1.5), "{} by {}", num(d, id, "Width"), num(d, id, "Height"));
    assert!(near(num(d, id, "PinX"), 3.5) && near(num(d, id, "PinY"), 3.0), "pin {} {}", num(d, id, "PinX"), num(d, id, "PinY"));
    assert!(says(&answer).contains("is locked against sizing out of proportion"), "{answer}");
}

/// Both size locks keep the size whole: the handles' resize is refused in words and changes nothing; a resize of the free axis of a shape with one lock is no held size.
#[test]
fn a_shape_with_both_size_locks_is_not_sized_and_the_refusal_says_why() {
    let mut s = blank_session();
    let id = box_at(&mut s, 3.0, 3.0);
    lock(&mut s, id, "LockWidth", "1");
    lock(&mut s, id, "LockHeight", "1");
    let words = refused(&mut s, "shape.resize", json!({"id": id, "page": 1, "x": 2.0, "y": 2.5, "width": 3.0, "height": 4.0}));
    assert!(words.contains("is locked against sizing") && words.contains("LockWidth and LockHeight"), "{words}");
    let words = refused(&mut s, "shape.size", json!({"ids": [id], "page": 1, "width": 5.0}));
    assert!(words.contains("locked against"), "{words}");
}

/// A lock is any value but 0, by its formula too: 11 holds.
#[test]
fn a_size_lock_of_eleven_holds() {
    let mut s = blank_session();
    let id = box_at(&mut s, 3.0, 3.0);
    lock(&mut s, id, "LockWidth", "11");
    run(&mut s, "shape.resize", json!({"id": id, "page": 1, "x": 2.0, "y": 2.5, "width": 3.0, "height": 4.0}));
    assert!(near(num(doc(&s), id, "Width"), 2.0));
}

/// Size & Position's Width and Height (`shape.size`): a locked axis is kept, `LockAspect` scales both axes by the one given, and of two shapes the free one is sized and the
/// locked one listed.
#[test]
fn size_and_position_honours_the_size_locks() {
    let mut s = blank_session();
    let a = box_at(&mut s, 3.0, 3.0);
    let b = box_at(&mut s, 6.0, 3.0);
    lock(&mut s, a, "LockWidth", "1");
    let answer = run(&mut s, "shape.size", json!({"ids": [a, b], "page": 1, "width": 4.0}));
    assert!(near(num(doc(&s), a, "Width"), 2.0) && near(num(doc(&s), b, "Width"), 4.0));
    assert_eq!((answer["sized"].as_u64(), locked(&answer)), (Some(1), vec![u64::from(a)]), "{answer}");
    assert!(says(&answer).contains("is locked against changes to its width"), "{answer}");
    let words = refused(&mut s, "shape.size", json!({"ids": [a], "page": 1, "width": 5.0}));
    assert!(words.contains("so it was not sized"), "{words}");
    // A height asked of the shape locked in width is written.
    run(&mut s, "shape.size", json!({"ids": [a], "page": 1, "height": 3.0}));
    assert!(near(num(doc(&s), a, "Height"), 3.0));
    let c = box_at(&mut s, 3.0, 6.0);
    lock(&mut s, c, "LockAspect", "1");
    run(&mut s, "shape.size", json!({"ids": [c], "page": 1, "width": 4.0}));
    assert!(
        near(num(doc(&s), c, "Width"), 4.0) && near(num(doc(&s), c, "Height"), 2.0),
        "{} by {}",
        num(doc(&s), c, "Width"),
        num(doc(&s), c, "Height")
    );
}

// ----: flip ------------------------------------------------------------------------------------------------------------------

/// A shape with `LockRotate` is not flipped (the owner's ruling takes flips in): alone the flip is refused in words; with a free shape the free one is flipped and the locked
/// one listed.
#[test]
fn a_shape_locked_against_turning_is_not_flipped() {
    let mut s = blank_session();
    let a = box_at(&mut s, 3.0, 3.0);
    let b = box_at(&mut s, 6.0, 3.0);
    lock(&mut s, a, "LockRotate", "1");
    let words = refused(&mut s, "shape.flip", json!({"ids": [a], "page": 1, "axis": "horizontal"}));
    assert!(words.contains("is locked against turning and flipping") && words.contains("so it was not flipped"), "{words}");
    let answer = run(&mut s, "shape.flip", json!({"ids": [a, b], "page": 1, "axis": "vertical"}));
    assert_eq!((answer["flipped"].as_u64(), locked(&answer)), (Some(1), vec![u64::from(a)]), "{answer}");
    assert!(near(num(doc(&s), a, "FlipY"), 0.0) && near(num(doc(&s), b, "FlipY"), 1.0));
    assert!(says(&answer).contains("so it was not flipped"), "{answer}");
}

/// The answer says why too.
#[test]
fn a_turn_that_passes_a_locked_shape_over_says_why() {
    let mut s = blank_session();
    let a = box_at(&mut s, 3.0, 3.0);
    let b = box_at(&mut s, 6.0, 3.0);
    lock(&mut s, a, "LockRotate", "1");
    let answer = run(&mut s, "shape.rotate", json!({"ids": [a, b], "page": 1, "by": 90}));
    assert_eq!(locked(&answer), [u64::from(a)], "{answer}");
    assert!(says(&answer).contains("so it was not turned"), "{answer}");
}

// ----: line ends -------------------------------------------------------------------------------------------------------------

pub(crate) fn line(s: &mut Session, from: (f64, f64), to: (f64, f64)) -> u32 {
    let answer = run(s, "connector.add", json!({"from": {"x": from.0, "y": from.1}, "to": {"x": to.0, "y": to.1}, "page": 1}));
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

fn begin(s: &Session, id: u32) -> (f64, f64) {
    (num(doc(s), id, "BeginX"), num(doc(s), id, "BeginY"))
}

fn finish(s: &Session, id: u32) -> (f64, f64) {
    (num(doc(s), id, "EndX"), num(doc(s), id, "EndY"))
}

/// A connector with `LockBegin` from (1, 1) to (4, 2): its begin dragged to (0, 3) stays, its end dragged to (5, 5) moves.
#[test]
fn a_locked_begin_point_stays_and_the_end_point_moves() {
    let mut s = blank_session();
    let id = line(&mut s, (1.0, 1.0), (4.0, 2.0));
    lock(&mut s, id, "LockBegin", "1");
    let words = refused(&mut s, "connector.reconnect", json!({"id": id, "page": 1, "end": "begin", "target": {"x": 0.0, "y": 3.0}}));
    assert!(words.contains("is locked against moving its begin point"), "{words}");
    assert!(near(begin(&s, id).0, 1.0) && near(begin(&s, id).1, 1.0));
    run(&mut s, "connector.reconnect", json!({"id": id, "page": 1, "end": "end", "target": {"x": 5.0, "y": 5.0}}));
    assert!(near(finish(&s, id).0, 5.0) && near(finish(&s, id).1, 5.0), "{:?}", finish(&s, id));
}

/// A line with `LockEnd`: Size & Position's End X (`shape.set_end`) and its Length (`shape.set_length`, which moves the end) are refused; its begin is set.
#[test]
fn a_locked_end_point_is_not_set_by_size_and_position() {
    let mut s = blank_session();
    let id = line(&mut s, (1.0, 1.0), (4.0, 1.0));
    lock(&mut s, id, "LockEnd", "1");
    let words = refused(&mut s, "shape.set_end", json!({"id": id, "page": 1, "end": "end", "x": 6.0}));
    assert!(words.contains("is locked against moving its end point"), "{words}");
    refused(&mut s, "shape.set_length", json!({"id": id, "page": 1, "length": 5.0}));
    run(&mut s, "shape.set_end", json!({"id": id, "page": 1, "end": "begin", "x": 0.5}));
    assert!(near(begin(&s, id).0, 0.5));
}

/// A line with `LockRotate` alone turns when its end is dragged; with `LockWidth` its ends do not move at all.
#[test]
fn a_line_locked_in_width_keeps_its_ends_and_one_locked_against_turning_does_not() {
    let mut s = blank_session();
    let id = line(&mut s, (1.0, 1.0), (3.0, 1.0));
    lock(&mut s, id, "LockRotate", "1");
    run(&mut s, "connector.reconnect", json!({"id": id, "page": 1, "end": "end", "target": {"x": 3.0, "y": 3.0}}));
    assert!(near(finish(&s, id).1, 3.0), "LockRotate does not hold a line's end: {:?}", finish(&s, id));
    lock(&mut s, id, "LockWidth", "1");
    let words = refused(&mut s, "connector.reconnect", json!({"id": id, "page": 1, "end": "end", "target": {"x": 5.0, "y": 1.0}}));
    assert!(words.contains("LockWidth"), "{words}");
    refused(&mut s, "shape.set_length", json!({"id": id, "page": 1, "length": 6.0}));
}

/// The project rule: glue is no drag of the person's, so a glued begin with `LockBegin` follows the shape it is glued to.
#[test]
fn a_locked_begin_glued_to_a_shape_follows_it() {
    let mut s = blank_session();
    let target = box_at(&mut s, 2.0, 2.0);
    let answer = run(&mut s, "connector.add", json!({"from": {"id": target}, "to": {"x": 6.0, "y": 5.0}, "page": 1}));
    let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    lock(&mut s, id, "LockBegin", "1");
    let was = begin(&s, id);
    run(&mut s, "shape.move", json!({"ids": [target], "page": 1, "dx": 1.0, "dy": 0.0}));
    let now = begin(&s, id);
    assert!((now.0 - was.0).abs() > 0.5, "the glued begin followed: {now:?}, was {was:?}");
}

// ----: delete --------------------------------------------------------------------------------------------------------------------

/// Of two shapes deleted, the free one goes and the locked one stays and is listed; the locked one alone is not deleted, with no undo step, and the answer
/// says why.
#[test]
fn a_delete_keeps_the_shape_locked_against_deletion_and_says_so() {
    let mut s = blank_session();
    let a = box_at(&mut s, 3.0, 3.0);
    let b = box_at(&mut s, 6.0, 3.0);
    lock(&mut s, a, "LockDelete", "1");
    let answer = kept(&mut s, "shape.delete", json!({"ids": [a], "page": 1}));
    assert_eq!((answer["deleted"].as_u64(), locked(&answer)), (Some(0), vec![u64::from(a)]), "{answer}");
    assert!(says(&answer).contains("is locked against deletion, so it was not deleted"), "{answer}");
    let answer = run(&mut s, "shape.delete", json!({"ids": [a, b], "page": 1}));
    assert!(on_page(&s, a) && !on_page(&s, b));
    assert_eq!((answer["deleted"].as_u64(), locked(&answer)), (Some(1), vec![u64::from(a)]), "{answer}");
}

/// A lock by formula, `NOT(...)` of another cell, holds by its value.
#[test]
fn a_delete_lock_by_formula_holds_by_its_value() {
    let mut s = blank_session();
    let a = box_at(&mut s, 3.0, 3.0);
    lock(&mut s, a, "LockDelete", "NOT(Width>3 in)");
    kept(&mut s, "shape.delete", json!({"ids": [a], "page": 1}));
    set(&mut s, a, "Width", "4 in");
    run(&mut s, "shape.delete", json!({"ids": [a], "page": 1}));
    assert!(!on_page(&s, a));
}

/// Q37, the owner's ruling of 2026-11-30 on what the census observed: (1) a whole group with a locked member is deleted, and cut, in one undo step; (2) a locked member
/// selected alone inside its group, and a locked shape at the top of the page, are not removed and make no undo step; (3) a mixed selection removes the free shapes, keeps a
/// locked group with its members, in one undo step that undo takes back whole; (4) a cut of only locked shapes copies them and removes nothing, with no undo step, and a cut
/// of a mixed selection copies all of it and removes the free shapes; (5) the answer names the locked shapes that stayed, and no call is refused.
#[test]
fn the_owner_ruling_on_deleting_and_cutting_locked_shapes() {
    let mut s = blank_session();
    let a = box_at(&mut s, 3.0, 3.0);
    let b = box_at(&mut s, 6.0, 3.0);
    let g = group(&mut s, &[a, b]);
    lock(&mut s, b, "LockDelete", "1");
    // (1)
    let before = steps(&s);
    run(&mut s, "shape.delete", json!({"ids": [g], "page": 1}));
    assert!(!on_page(&s, g) && !on_page(&s, b), "the group goes with its locked member");
    assert_eq!(steps(&s), before + 1);
    run(&mut s, "edit.undo", json!({}));
    assert!(on_page(&s, g) && on_page(&s, b));
    let answer = run(&mut s, "edit.cut", json!({"ids": [g], "page": 1}));
    assert!(!on_page(&s, g) && answer.get("locked").is_none(), "{answer}");
    assert_eq!(steps(&s), before + 1);
    run(&mut s, "edit.undo", json!({}));
    // (2)
    let answer = kept(&mut s, "shape.delete", json!({"ids": [b], "page": 1}));
    assert_eq!(locked(&answer), [u64::from(b)], "{answer}");
    let c = box_at(&mut s, 3.0, 6.0);
    lock(&mut s, c, "LockDelete", "1");
    kept(&mut s, "shape.delete", json!({"ids": [c], "page": 1}));
    // (3)
    let d = box_at(&mut s, 8.0, 6.0);
    let e = box_at(&mut s, 9.5, 6.0);
    let h = group(&mut s, &[d, e]);
    lock(&mut s, h, "LockDelete", "1");
    let f = box_at(&mut s, 8.0, 2.0);
    let (was, before) = (snapshot(&s).document, steps(&s));
    let answer = run(&mut s, "shape.delete", json!({"ids": [f, h, c], "page": 1}));
    assert!(!on_page(&s, f) && on_page(&s, h) && on_page(&s, d) && on_page(&s, e) && on_page(&s, c), "the free one goes, the locked ones stay");
    assert_eq!((answer["deleted"].as_u64(), locked(&answer)), (Some(1), vec![u64::from(h), u64::from(c)]), "{answer}");
    assert_eq!(steps(&s), before + 1, "one undo step for what was removed");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, was, "undo brings back what was removed, and nothing else changed");
    // (4)
    let answer = kept(&mut s, "edit.cut", json!({"ids": [c], "page": 1}));
    assert_eq!((answer["cut"].as_u64(), answer["copied"].as_u64()), (Some(0), Some(1)), "{answer}");
    assert_eq!(s.clipboard().map(diacraft_engine::draw::Clipboard::len), Some(1), "the locked shape is copied");
    let before = steps(&s);
    let answer = run(&mut s, "edit.cut", json!({"ids": [f, c], "page": 1}));
    assert!(!on_page(&s, f) && on_page(&s, c));
    assert_eq!((answer["cut"].as_u64(), answer["copied"].as_u64()), (Some(1), Some(2)), "{answer}");
    assert_eq!(s.clipboard().map(diacraft_engine::draw::Clipboard::len), Some(2), "all of it is copied");
    assert_eq!(steps(&s), before + 1);
    // (5)
    let words = says(&answer);
    assert!(words.contains(&shown(&s, c)) && words.contains("is locked against deletion, so it was not removed"), "{words}");
}

/// The switch (owner ruling pending): the commands use (b), the group deleted whole; (a), the setting `GroupDelete::Refuse`, passes the group over and names the
/// locked member. Each setting asked of the one rule the commands ask.
#[test]
fn the_group_delete_switch_gives_each_reading() {
    use diacraft_engine::draw::protect::{GROUP_DELETE, GroupDelete, Why, deletable_with};
    let mut s = blank_session();
    let a = box_at(&mut s, 3.0, 3.0);
    let b = box_at(&mut s, 6.0, 3.0);
    let g = group(&mut s, &[a, b]);
    lock(&mut s, b, "LockDelete", "1");
    assert_eq!(GROUP_DELETE, GroupDelete::Whole, "provisional (b) until the owner rules on Q37");
    let split = deletable_with(doc(&s), 1, &[g], GroupDelete::Whole).unwrap();
    assert_eq!((split.taken(), split.passed.len()), (vec![g], 0), "(b): the group goes whole");
    let split = deletable_with(doc(&s), 1, &[g], GroupDelete::Refuse).unwrap();
    assert!(split.taken().is_empty(), "(a): the group is passed over");
    assert!(matches!(&split.passed[..], [p] if p.id == g && matches!(&p.why, Why::Holds { .. })), "{:?}", split.passed);
    // Either way the member named by itself is passed over.
    for policy in [GroupDelete::Whole, GroupDelete::Refuse] {
        let split = deletable_with(doc(&s), 1, &[b], policy).unwrap();
        assert!(split.taken().is_empty() && split.passed.len() == 1, "{policy:?}");
    }
}

/// A list as a file holds one, built here because DiaCraft's UML Class is still a group of compartments: a
/// rectangle typed `List` by `User.msvStructureType` that holds three rectangles under code 2 of its `Relationships`, each naming it under code 5. The items stand at page level, as
/// a list's items do. → (session, the list, its items)
pub(crate) fn a_list() -> (Session, u32, Vec<u32>) {
    a_list_of(&[6.5, 5.5, 4.75])
}

/// [`a_list`] with an item for each height of `ys` (the pins of the items; the list is 3 inches high, its pin at 6).
pub(crate) fn a_list_of(ys: &[f64]) -> (Session, u32, Vec<u32>) {
    let mut s = blank_session();
    let list = box_at(&mut s, 4.0, 6.0);
    set(&mut s, list, "Height", "3 in");
    let items: Vec<u32> = ys.iter().map(|y| box_at(&mut s, 4.0, *y)).collect();
    let calls: String = items.iter().map(|i| format!(",Sheet.{i}!SheetRef()")).collect();
    s.edit("test: a list", |d| {
        let mut put = |id: u32, addr: CellAddr, formula: &str, value: &str| {
            let at = SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap());
            d.counted_mut(&at).unwrap().set_cell(&addr, SheetCell::with_formula(formula, Some(Cell::from_text(value)))).unwrap();
        };
        put(list, CellAddr::in_row("User", None, RowKey::name("msvStructureType"), "Value"), "\"List\"", "List");
        put(list, CellAddr::direct("Relationships"), &format!("SUM(DEPENDSON(2{calls}))"), "0");
        for item in &items {
            put(*item, CellAddr::direct("Relationships"), &format!("SUM(DEPENDSON(5,Sheet.{list}!SheetRef()))"), "0");
        }
        Ok(())
    })
    .unwrap();
    (s, list, items)
}

/// The last case (census; the owner's ruling on Q37: "the shapes that are not locked are removed, and the locked ones ... stay. That is one
/// undo step for what was removed"): a list whose own `LockDelete` is 1, deleted alone, stays, and its items, which hold no lock, are removed in one undo step that undo takes back
/// whole; the answer names the list that stayed. Unlocked, the list goes with its items (the fixture is a list).
#[test]
fn a_list_locked_against_deletion_stays_and_its_free_items_are_deleted_in_one_undo_step() {
    let (mut s, list, items) = a_list();
    let answer = run(&mut s, "shape.delete", json!({"ids": [list], "page": 1}));
    assert!(!on_page(&s, list) && items.iter().all(|i| !on_page(&s, *i)), "an unlocked list goes with its items: {answer}");
    run(&mut s, "edit.undo", json!({}));
    lock(&mut s, list, "LockDelete", "1");
    let (was, before) = (snapshot(&s).document, steps(&s));
    let answer = run(&mut s, "shape.delete", json!({"ids": [list], "page": 1}));
    assert!(on_page(&s, list), "the list stays: {answer}");
    assert!(items.iter().all(|i| !on_page(&s, *i)), "its free items go: {answer}");
    assert_eq!((answer["deleted"].as_u64(), locked(&answer)), (Some(3), vec![u64::from(list)]), "{answer}");
    assert!(says(&answer).contains(&format!("{} is locked against deletion", shown(&s, list))), "the note names the list that stayed: {answer}");
    assert_eq!(steps(&s), before + 1, "one undo step for what was removed");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, was, "undo brings the items back, and nothing else changed");
}

/// For Cut ("Cut behaves the same way"): a list whose own `LockDelete` is 1, cut alone, stays and its free items are removed in one undo step; the cut copies
/// everything named, the list with what it holds (the ruling: "Cut on a locked shape removes nothing, but still copies to the clipboard").
#[test]
fn a_list_locked_against_deletion_cut_alone_stays_its_free_items_go_and_all_is_copied() {
    let (mut s, list, items) = a_list();
    lock(&mut s, list, "LockDelete", "1");
    let (was, before) = (snapshot(&s).document, steps(&s));
    let answer = run(&mut s, "edit.cut", json!({"ids": [list], "page": 1}));
    assert!(on_page(&s, list) && items.iter().all(|i| !on_page(&s, *i)), "{answer}");
    assert_eq!((answer["cut"].as_u64(), answer["copied"].as_u64(), locked(&answer)), (Some(3), Some(4), vec![u64::from(list)]), "{answer}");
    assert_eq!(s.clipboard().map(diacraft_engine::draw::Clipboard::len), Some(4), "the list and its items are copied");
    assert!(says(&answer).contains(&format!("{} is locked against deletion, so it was not removed", shown(&s, list))), "{answer}");
    assert_eq!(steps(&s), before + 1);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, was);
}

/// The locks of what a locked list gives up: an item with its own `LockDelete` stays too, and is named with the list; the other items go. A container (from the
/// gallery) locked against deletion gives up its members the same way; one that is also a locked container (Lock Container: it loses no member) gives up none, and the delete
/// removes nothing and makes no undo step.
#[test]
fn a_locked_list_or_container_gives_up_only_the_items_that_are_free_to_go() {
    let (mut s, list, items) = a_list();
    lock(&mut s, list, "LockDelete", "1");
    lock(&mut s, items[0], "LockDelete", "1");
    let answer = run(&mut s, "shape.delete", json!({"ids": [list], "page": 1}));
    assert!(on_page(&s, list) && on_page(&s, items[0]) && !on_page(&s, items[1]) && !on_page(&s, items[2]), "{answer}");
    assert_eq!((answer["deleted"].as_u64(), locked(&answer)), (Some(2), vec![u64::from(list), u64::from(items[0])]), "{answer}");
    let words = says(&answer);
    assert!(words.contains(&shown(&s, list)) && words.contains(&shown(&s, items[0])), "{words}");

    let mut s = blank_session();
    let a = box_at(&mut s, 3.0, 4.0);
    let b = box_at(&mut s, 6.0, 4.0);
    let c = u32::try_from(run(&mut s, "container.add", json!({"ids": [a, b], "heading": "Stage"}))["id"].as_u64().unwrap()).unwrap();
    lock(&mut s, c, "LockDelete", "1");
    let before = steps(&s);
    let answer = run(&mut s, "shape.delete", json!({"ids": [c], "page": 1}));
    assert!(on_page(&s, c) && !on_page(&s, a) && !on_page(&s, b), "{answer}");
    assert_eq!((answer["deleted"].as_u64(), locked(&answer), steps(&s)), (Some(2), vec![u64::from(c)], before + 1), "{answer}");
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "container.lock", json!({"ids": [c], "locked": true}));
    let answer = kept(&mut s, "shape.delete", json!({"ids": [c], "page": 1}));
    assert_eq!((answer["deleted"].as_u64(), locked(&answer)), (Some(0), vec![u64::from(c)]), "{answer}");
    let answer = kept(&mut s, "edit.cut", json!({"ids": [c], "page": 1}));
    assert_eq!((answer["cut"].as_u64(), answer["copied"].as_u64()), (Some(0), Some(3)), "{answer}");
}

/// An item a kept list gives up is taken as a container's member is, so one on a locked layer refuses the delete and the cut in the
/// layer's words, and nothing changes; with the layer unlocked the items go.
#[test]
fn an_item_on_a_locked_layer_that_a_kept_list_would_give_up_refuses_the_delete_and_the_cut() {
    let (mut s, list, items) = a_list();
    lock(&mut s, list, "LockDelete", "1");
    run(&mut s, "layer.add", json!({"name": "Frozen"}));
    run(&mut s, "layer.assign", json!({"ids": [items[1]], "layers": ["Frozen"]}));
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    for cmd in ["shape.delete", "edit.cut"] {
        let words = refused(&mut s, cmd, json!({"ids": [list], "page": 1}));
        assert!(words.contains(&format!("shape {} is on layer", items[1])) && words.contains("which is locked"), "{cmd}: {words}");
    }
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": false}));
    let answer = run(&mut s, "shape.delete", json!({"ids": [list], "page": 1}));
    assert!(on_page(&s, list) && items.iter().all(|i| !on_page(&s, *i)), "{answer}");
}

// ----: a container deleted or cut goes with its free members, and the locked ones stay --------------
//
// In the vectors C is a container made by `container.add` with `LockDelete` 0, A, A1 and A2 are free members of it and B, B1 and B2 are members with `LockDelete` 1.

/// A delete, then a cut: what the Delete key, Ctrl+X and Home > Cut run.
pub(crate) const BOTH: [&str; 2] = ["shape.delete", "edit.cut"];

pub(crate) fn done_word(cmd: &str) -> &'static str {
    if cmd == "shape.delete" { "deleted" } else { "removed" }
}

/// How many shapes the answer of a delete or a cut says went.
pub(crate) fn count(cmd: &str, answer: &Value) -> Option<u64> {
    answer[if cmd == "shape.delete" { "deleted" } else { "cut" }].as_u64()
}

pub(crate) fn contain(s: &mut Session, ids: &[u32]) -> u32 {
    add_container(s, json!({"ids": ids, "heading": "Stage"}))
}

pub(crate) fn all_on_page(s: &Session, ids: &[u32]) -> bool {
    ids.iter().all(|i| on_page(s, *i))
}

pub(crate) fn none_on_page(s: &Session, ids: &[u32]) -> bool {
    ids.iter().all(|i| !on_page(s, *i))
}

/// Runs `cmd` on `ids`, looks at the drawing and the answer by `look`, and then gives the drawing back with one Undo: the command made one undo step, named "Delete" or "Cut", and
/// one Undo gives back exactly the drawing before, both sides of each tie included.
pub(crate) fn trial(s: &mut Session, cmd: &str, ids: &[u32], look: impl FnOnce(&mut Session, &Value)) {
    let was = snapshot(s);
    let answer = run(s, cmd, json!({"ids": ids, "page": 1}));
    let now = snapshot(s);
    assert_eq!(now.undo_steps, was.undo_steps + 1, "{cmd}: one undo step: {answer}");
    assert_eq!(now.next_undo.as_deref(), Some(if cmd == "shape.delete" { "Delete" } else { "Cut" }), "{cmd}: {answer}");
    look(s, &answer);
    run(s, "edit.undo", json!({}));
    assert_eq!(snapshot(s).document, was.document, "{cmd}: one Undo gives back exactly the drawing before");
}

/// Observed, census for its second case; owner ruling, 2026-12-03: a container whose only member is locked goes, and the
/// member stays; the member selected alone is not removed; a group with its own lock and two free shapes loses the free ones.
#[test]
fn a_container_whose_only_member_is_locked_goes_and_the_member_stays() {
    let mut s = blank_session();
    let b = box_at(&mut s, 3.0, 4.0);
    let c = contain(&mut s, &[b]);
    lock(&mut s, b, "LockDelete", "1");
    for cmd in BOTH {
        trial(&mut s, cmd, &[c], |s, answer| {
            assert!(!on_page(s, c) && on_page(s, b), "{cmd}: {answer}");
            assert_eq!((count(cmd, answer), locked(answer)), (Some(1), vec![u64::from(b)]), "{cmd}: {answer}");
            if cmd == "edit.cut" {
                assert_eq!(answer["copied"].as_u64(), Some(2), "{answer}");
            }
        });
        let answer = kept(&mut s, cmd, json!({"ids": [b], "page": 1}));
        assert_eq!((count(cmd, &answer), locked(&answer)), (Some(0), vec![u64::from(b)]), "{cmd}: {answer}");
    }
    let (d, e) = (box_at(&mut s, 8.0, 6.0), box_at(&mut s, 9.5, 6.0));
    let g = group(&mut s, &[d, e]);
    lock(&mut s, g, "LockDelete", "1");
    let (f, h) = (box_at(&mut s, 3.0, 8.0), box_at(&mut s, 6.0, 8.0));
    trial(&mut s, "shape.delete", &[g, f, h], |s, answer| {
        assert!(none_on_page(s, &[f, h]) && all_on_page(s, &[g, d, e]), "{answer}");
        assert_eq!((answer["deleted"].as_u64(), locked(answer)), (Some(2), vec![u64::from(g)]), "{answer}");
    });
}

/// Observed, census: C holding A and B, C selected alone: C and A go, B stays, and the note names B alone, never the frame and never "holds". This was
/// `an_unlocked_container_with_a_locked_member_deleted_whole_stays` (census the rule, superseded, owner ruling Q56).
#[test]
fn an_unlocked_container_with_a_locked_member_deleted_whole_goes_and_the_locked_member_stays() {
    let mut s = blank_session();
    let a = box_at(&mut s, 3.0, 4.0);
    let b = box_at(&mut s, 6.0, 4.0);
    let c = contain(&mut s, &[a, b]);
    lock(&mut s, b, "LockDelete", "1");
    let (name_b, name_c) = (shown(&s, b), shown(&s, c));
    for cmd in BOTH {
        trial(&mut s, cmd, &[c], |s, answer| {
            assert!(none_on_page(s, &[c, a]) && on_page(s, b), "{cmd}: {answer}");
            assert_eq!((count(cmd, answer), locked(answer)), (Some(2), vec![u64::from(b)]), "{cmd}: {answer}");
            if cmd == "edit.cut" {
                assert_eq!(answer["copied"].as_u64(), Some(3), "{answer}");
            }
            let words = says(answer);
            assert_eq!(words, format!("{name_b} is locked against deletion, so it was not {}", done_word(cmd)));
            assert!(!named(&words, &name_c) && !words.contains("holds"), "{words}");
        });
    }
}

/// Two free and two locked members.
#[test]
fn a_container_with_two_free_and_two_locked_members_loses_the_free_ones_and_names_the_locked() {
    let mut s = blank_session();
    let (a1, a2) = (box_at(&mut s, 2.0, 4.0), box_at(&mut s, 5.0, 4.0));
    let (b1, b2) = (box_at(&mut s, 2.0, 2.0), box_at(&mut s, 5.0, 2.0));
    let c = contain(&mut s, &[a1, a2, b1, b2]);
    lock(&mut s, b1, "LockDelete", "1");
    lock(&mut s, b2, "LockDelete", "1");
    let names: Vec<String> = [a1, a2, b1, b2, c].iter().map(|i| shown(&s, *i)).collect();
    for cmd in BOTH {
        trial(&mut s, cmd, &[c], |s, answer| {
            assert!(none_on_page(s, &[c, a1, a2]) && all_on_page(s, &[b1, b2]), "{cmd}: {answer}");
            assert_eq!((count(cmd, answer), locked(answer)), (Some(3), vec![u64::from(b1), u64::from(b2)]), "{cmd}: {answer}");
            if cmd == "edit.cut" {
                assert_eq!(answer["copied"].as_u64(), Some(5), "{answer}");
            }
            let words = says(answer);
            assert!(named(&words, &names[2]) && named(&words, &names[3]), "{words}");
            assert!(!named(&words, &names[0]) && !named(&words, &names[1]) && !named(&words, &names[4]), "{words}");
        });
    }
}

/// Observed for the Delete key with one free member, F790: with no locked member the container goes whole, with no note.
#[test]
fn a_container_with_no_locked_member_goes_whole_and_says_nothing() {
    for free in 1..=2 {
        let mut s = blank_session();
        let held: Vec<u32> = [2.0, 5.0].iter().take(free).map(|x| box_at(&mut s, *x, 4.0)).collect();
        let c = contain(&mut s, &held);
        for cmd in BOTH {
            trial(&mut s, cmd, &[c], |s, answer| {
                assert!(!on_page(s, c) && none_on_page(s, &held), "{cmd}: {answer}");
                assert_eq!(count(cmd, answer), Some(1 + free as u64), "{cmd}: {answer}");
                assert!(answer.get("locked").is_none() && answer.get("says").is_none(), "{cmd}: {answer}");
            });
        }
    }
}

/// (a), (b) and (c): nested containers. The locked member of an inner frame outlives it, and joins no container.
#[test]
fn nested_containers_lose_every_free_shape_and_the_locked_member_joins_no_other() {
    // (a): D holds A1 and C, C holds A2 and B; D selected alone.
    let mut s = blank_session();
    let (a1, a2, b) = (box_at(&mut s, 2.0, 7.0), box_at(&mut s, 2.0, 4.0), box_at(&mut s, 5.0, 4.0));
    let c = contain(&mut s, &[a2, b]);
    let d = contain(&mut s, &[a1, c]);
    assert_eq!((members(&mut s, c), members(&mut s, d)), (vec![a2, b], vec![a1, c]), "the fixture");
    lock(&mut s, b, "LockDelete", "1");
    for cmd in BOTH {
        trial(&mut s, cmd, &[d], |s, answer| {
            assert!(none_on_page(s, &[d, a1, c, a2]) && on_page(s, b), "(a) {cmd}: {answer}");
            assert_eq!((count(cmd, answer), locked(answer)), (Some(4), vec![u64::from(b)]), "(a) {cmd}: {answer}");
            assert_eq!(ties(doc(s), b), "", "(a) {cmd}: B is in no container");
        });
        // (c): C selected alone: C and A2 go, D keeps A1 and no longer holds C, and B does not become a member of D.
        trial(&mut s, cmd, &[c], |s, answer| {
            assert!(none_on_page(s, &[c, a2]) && all_on_page(s, &[d, a1, b]), "(c) {cmd}: {answer}");
            assert_eq!((count(cmd, answer), locked(answer)), (Some(2), vec![u64::from(b)]), "(c) {cmd}: {answer}");
            assert_eq!((members(s, d), ties(doc(s), b)), (vec![a1], String::new()), "(c) {cmd}: {answer}");
        });
    }
    // (b): D holds B and C, C holds A; D selected alone.
    let mut s = blank_session();
    let (a, b) = (box_at(&mut s, 2.0, 4.0), box_at(&mut s, 5.0, 4.0));
    let c = contain(&mut s, &[a]);
    let d = contain(&mut s, &[b, c]);
    assert_eq!(members(&mut s, d), [b, c], "the fixture");
    lock(&mut s, b, "LockDelete", "1");
    for cmd in BOTH {
        trial(&mut s, cmd, &[d], |s, answer| {
            assert!(none_on_page(s, &[d, c, a]) && on_page(s, b), "(b) {cmd}: {answer}");
            assert_eq!((count(cmd, answer), locked(answer)), (Some(3), vec![u64::from(b)]), "(b) {cmd}: {answer}");
            assert_eq!(ties(doc(s), b), "", "(b) {cmd}: {answer}");
        });
    }
}

/// D: an inner frame with its own lock stays and gives up its free members, but not when Lock Container is on for it.
#[test]
fn an_inner_frame_with_its_own_lock_stays_and_gives_up_its_free_members_unless_it_is_a_locked_container() {
    let mut s = blank_session();
    let a = box_at(&mut s, 3.0, 4.0);
    let c = contain(&mut s, &[a]);
    let d = contain(&mut s, &[c]);
    lock(&mut s, c, "LockDelete", "1");
    for cmd in BOTH {
        trial(&mut s, cmd, &[d], |s, answer| {
            assert!(none_on_page(s, &[d, a]) && on_page(s, c), "{cmd}: {answer}");
            assert_eq!((count(cmd, answer), locked(answer)), (Some(2), vec![u64::from(c)]), "{cmd}: {answer}");
        });
    }
    run(&mut s, "container.lock", json!({"ids": [c], "locked": true}));
    for cmd in BOTH {
        trial(&mut s, cmd, &[d], |s, answer| {
            assert!(!on_page(s, d) && all_on_page(s, &[c, a]), "Lock Container {cmd}: {answer}");
            assert_eq!((count(cmd, answer), locked(answer)), (Some(1), vec![u64::from(c)]), "Lock Container {cmd}: {answer}");
            assert_eq!(members(s, c), [a], "Lock Container {cmd}: A is still C's");
        });
    }
}

/// A container with its own lock gives up its free member and keeps the locked one; with the locked one alone in it, nothing goes.
#[test]
fn a_container_with_its_own_lock_and_a_locked_member_loses_the_free_member_alone() {
    let mut s = blank_session();
    let (a, b) = (box_at(&mut s, 2.0, 4.0), box_at(&mut s, 5.0, 4.0));
    let c = contain(&mut s, &[a, b]);
    lock(&mut s, c, "LockDelete", "1");
    lock(&mut s, b, "LockDelete", "1");
    for cmd in BOTH {
        trial(&mut s, cmd, &[c], |s, answer| {
            assert!(!on_page(s, a) && all_on_page(s, &[c, b]), "{cmd}: {answer}");
            assert_eq!((count(cmd, answer), locked(answer)), (Some(1), vec![u64::from(c), u64::from(b)]), "{cmd}: {answer}");
        });
    }
    let mut s = blank_session();
    let b = box_at(&mut s, 3.0, 4.0);
    let c = contain(&mut s, &[b]);
    lock(&mut s, c, "LockDelete", "1");
    lock(&mut s, b, "LockDelete", "1");
    for cmd in BOTH {
        let answer = kept(&mut s, cmd, json!({"ids": [c], "page": 1}));
        assert_eq!((count(cmd, &answer), locked(&answer)), (Some(0), vec![u64::from(c), u64::from(b)]), "{cmd}: {answer}");
    }
}

/// A mixed selection: the free shapes go with the frames, and the locked shapes, the one selected and the member, stay and are named.
#[test]
fn a_mixed_selection_with_a_container_loses_the_free_shapes_and_keeps_the_locked() {
    let mut s = blank_session();
    let (a, b) = (box_at(&mut s, 2.0, 4.0), box_at(&mut s, 5.0, 4.0));
    let c = contain(&mut s, &[a, b]);
    let (r, k) = (box_at(&mut s, 2.0, 8.0), box_at(&mut s, 5.0, 8.0));
    lock(&mut s, b, "LockDelete", "1");
    lock(&mut s, k, "LockDelete", "1");
    let (name_b, name_k) = (shown(&s, b), shown(&s, k));
    for cmd in BOTH {
        trial(&mut s, cmd, &[c, r, k], |s, answer| {
            assert!(none_on_page(s, &[c, a, r]) && all_on_page(s, &[b, k]), "{cmd}: {answer}");
            assert_eq!((count(cmd, answer), locked(answer)), (Some(3), vec![u64::from(k), u64::from(b)]), "{cmd}: {answer}");
            let words = says(answer);
            assert!(named(&words, &name_b) && named(&words, &name_k), "{words}");
        });
        trial(&mut s, cmd, &[c, b], |s, answer| {
            assert!(none_on_page(s, &[c, a]) && all_on_page(s, &[b, r, k]), "{cmd}: {answer}");
            assert_eq!((count(cmd, answer), locked(answer)), (Some(2), vec![u64::from(b)]), "{cmd}: {answer}");
        });
    }
}

/// `unknown`, project rule: a cut of C copies C, A and B, and a paste makes a container that holds a copy of each, B's copy locked; B on the page is not
/// changed by the paste. A delete leaves the clipboard as it was.
#[test]
fn a_cut_of_a_container_copies_the_locked_member_too_and_a_delete_leaves_the_clipboard() {
    let mut s = blank_session();
    let (a, b) = (box_at(&mut s, 2.0, 4.0), box_at(&mut s, 5.0, 4.0));
    let c = contain(&mut s, &[a, b]);
    lock(&mut s, b, "LockDelete", "1");
    run(&mut s, "edit.cut", json!({"ids": [c], "page": 1}));
    assert_eq!(s.clipboard().map(diacraft_engine::draw::Clipboard::len), Some(3), "C, A and B");
    let b_after_the_cut = doc(&s).shape(&doc(&s).find_shape(Owner::Page(1), b).unwrap()).unwrap().clone();
    let pasted = run(&mut s, "edit.paste", json!({"page": 1}));
    let ids: Vec<u32> = pasted["ids"].as_array().unwrap().iter().map(|i| u32::try_from(i.as_u64().unwrap()).unwrap()).collect();
    let copy = *ids.iter().find(|i| !members(&mut s, **i).is_empty()).unwrap_or_else(|| panic!("no container among {pasted}"));
    let held = members(&mut s, copy);
    assert_eq!(held.len(), 2, "{pasted}");
    let d = doc(&s);
    let locks = held.iter().filter(|m| d.shape(&d.find_shape(Owner::Page(1), **m).unwrap()).unwrap().sheet.cell("LockDelete").is_some()).count();
    assert_eq!(locks, 1, "one copy holds the lock: {pasted}");
    assert_eq!(*doc(&s).shape(&doc(&s).find_shape(Owner::Page(1), b).unwrap()).unwrap(), b_after_the_cut, "the paste leaves B");
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.copy", json!({"ids": [a], "page": 1}));
    let (serial, len) = (s.copy_serial(), s.clipboard().map(diacraft_engine::draw::Clipboard::len));
    run(&mut s, "shape.delete", json!({"ids": [c], "page": 1}));
    assert!(!on_page(&s, c) && on_page(&s, b));
    assert_eq!((s.copy_serial(), s.clipboard().map(diacraft_engine::draw::Clipboard::len)), (serial, len), "Delete leaves the clipboard");
}

// ----: a Cut under Lock Container is refused as a Delete is --------------------------------------------

/// The words of a Delete or a Cut that Lock Container refuses for the member `member` of the container `container` (`done`: "deleted", "cut").
pub(crate) fn locked_container_words(member: u32, container: u32, done: &str) -> String {
    format!("shape {member} is a member of the locked container {container}, so it cannot be {done}: unlock the container first")
}

/// The session's clipboard as it is now: how many copies it has made and the bytes of the copy it holds.
pub(crate) fn clipboard_now(s: &Session) -> (u64, Vec<u8>) {
    (s.copy_serial(), s.clipboard_fragment().unwrap().expect("a copy on the clipboard").fragment)
}

/// `documented` that a locked container loses no shape; `project rule` that a Cut asks what a Delete asks: a member of a Classic
/// container with Lock Container on, selected alone, is cut by no form of `edit.cut`, and `cut_takes` (what the window asks before its copy) refuses the same. Nothing on the page
/// changes, no undo step is made and the clipboard is as it was. A member and a free shape outside the container are refused whole.
#[test]
fn a_cut_of_a_member_of_a_locked_container_is_refused_as_a_delete_is() {
    let (mut s, a, b, c) = crate::container::two_in_a_container();
    let z = drop_shape(&mut s, "rectangle", 9.0, 1.0);
    run(&mut s, "container.lock", json!({"ids": [c], "locked": true}));
    run(&mut s, "edit.copy", json!({"ids": [z], "page": 1}));
    let held = clipboard_now(&s);
    let words = refused(&mut s, "shape.delete", json!({"ids": [a], "page": 1}));
    assert!(words.contains(&locked_container_words(a, c, "deleted")), "{words}");
    for params in
        [json!({"ids": [a], "page": 1}), json!({"ids": [a], "page": 1, "keep_clipboard": true}), json!({"ids": [a], "page": 1, "copy_only": true})]
    {
        let words = refused(&mut s, "edit.cut", params.clone());
        assert!(words.contains(&locked_container_words(a, c, "cut")), "{params}: {words}");
        assert_eq!(clipboard_now(&s), held, "{params}: the clipboard is as it was");
    }
    let words = s.cut_takes(1, &[a]).expect_err("Session::cut_takes").to_string();
    assert!(words.contains(&locked_container_words(a, c, "cut")), "{words}");
    let problem = diacraft_engine::draw::cut_takes(doc(&s), 1, &[a]).expect_err("draw::cut_takes");
    assert!(problem.message.contains(&locked_container_words(a, c, "cut")), "{}", problem.message);
    // With a free shape outside the container: refused whole, the free shape staying.
    for (cmd, done) in [("shape.delete", "deleted"), ("edit.cut", "cut")] {
        let words = refused(&mut s, cmd, json!({"ids": [a, z], "page": 1}));
        assert!(words.contains(&locked_container_words(a, c, done)), "{cmd}: {words}");
    }
    assert!(all_on_page(&s, &[a, b, c, z]));
    assert_eq!(clipboard_now(&s), held);
}

/// What stays as it was: the container selected alone is cut with all it holds, and a member that its own lock keeps asks nothing of the container, as nothing
/// of it is removed.
#[test]
fn a_cut_of_the_locked_container_itself_or_of_a_member_its_own_lock_keeps_is_as_before() {
    let (mut s, a, b, c) = crate::container::two_in_a_container();
    run(&mut s, "container.lock", json!({"ids": [c], "locked": true}));
    trial(&mut s, "edit.cut", &[c], |s, answer| {
        assert!(none_on_page(s, &[a, b, c]), "{answer}");
        assert_eq!((answer["cut"].as_u64(), copies(s)), (Some(3), Some(3)), "{answer}");
    });

    lock(&mut s, a, "LockDelete", "1");
    let answer = kept(&mut s, "edit.cut", json!({"ids": [a], "page": 1}));
    assert_eq!((answer["cut"].as_u64(), locked(&answer), copies(&s)), (Some(0), vec![u64::from(a)], Some(1)), "{answer}");
}

// ----: a list deleted or cut stays with its locked items and its free items go --------------

/// The `ID` an answer or a command gives under `key`.
pub(crate) fn one(v: &Value, key: &str) -> u32 {
    u32::try_from(v[key].as_u64().unwrap_or_else(|| panic!("no {key} in {v}"))).unwrap()
}

/// A cross-functional flowchart of two empty lanes: → (session, the frame, the list of lanes, the lanes, the first at the top).
fn a_flowchart() -> (Session, u32, u32, Vec<u32>) {
    let (s, made) = crate::swimlane::made("horizontal");
    let lanes = crate::swimlane::ids(&made["lanes"]);
    (s, one(&made, "frame"), one(&made, "lane_list"), lanes)
}

/// Drops a rectangle in the middle of the shape `holder`, which takes it as a member.
pub(crate) fn drop_in(s: &mut Session, holder: u32, across: f64) -> u32 {
    let (x0, y0, x1, y1) = boxed(doc(s), holder);
    let id = drop_shape(s, "rectangle", x0 + (x1 - x0) * across, (y0 + y1) / 2.0);
    assert!(members(s, holder).contains(&id), "the fixture: the rectangle is a member of {holder}");
    id
}

/// Whether the shape `holder`'s own `Relationships` names `id`.
pub(crate) fn names(s: &Session, holder: u32, id: u32) -> bool {
    ties(doc(s), holder).contains(&format!("Sheet.{id}!"))
}

/// Assigns the shape `id` to a new layer and locks it.
pub(crate) fn freeze(s: &mut Session, id: u32) {
    run(s, "layer.add", json!({"name": "Frozen"}));
    run(s, "layer.assign", json!({"ids": [id], "layers": ["Frozen"]}));
    run(s, "layer.set", json!({"layer": "Frozen", "lock": true}));
}

/// The words of the note for a list that stays with a locked item.
fn list_words(list: &str, item: &str, done: &str) -> String {
    format!(
        "2 shapes were not {done}, as their locks say: {list} (holds {item}, which is locked against deletion), {item} (is locked against deletion)"
    )
}

/// Observed, census, F743; owner ruling, 2026-12-03: a list with `LockDelete` 0 and a locked item among free ones, selected alone: the list and the
/// locked item stay, the free items go, in one undo step, and the answer names the list and the item. This was the first half of
/// `a_list_with_a_locked_item_and_a_container_holding_it_stay_whole` (the rule of increment 25, superseded).
#[test]
fn a_list_with_a_locked_item_gives_up_its_free_items_and_stays() {
    let (mut s, list, items) = a_list();
    lock(&mut s, items[1], "LockDelete", "1");
    let (name_l, name_b) = (shown(&s, list), shown(&s, items[1]));
    for cmd in BOTH {
        trial(&mut s, cmd, &[list], |s, answer| {
            assert!(none_on_page(s, &[items[0], items[2]]) && all_on_page(s, &[list, items[1]]), "{cmd}: {answer}");
            assert_eq!((count(cmd, answer), locked(answer)), (Some(2), vec![u64::from(list), u64::from(items[1])]), "{cmd}: {answer}");
            if cmd == "edit.cut" {
                assert_eq!(answer["copied"].as_u64(), Some(4), "{answer}");
            }
            assert_eq!(says(answer), list_words(&name_l, &name_b, done_word(cmd)));
            assert!(names(s, list, items[1]) && !names(s, list, items[0]) && !names(s, list, items[2]), "{cmd}: the ties of the items that went go");
            assert!(names(s, items[1], list), "{cmd}: the item that stayed is the list's still");
        });
    }
    // Two free items and two locked ones: each is decided by its own lock (project rule).
    let (mut s, list, items) = a_list_of(&[6.8, 6.0, 5.2, 4.4]);
    lock(&mut s, items[2], "LockDelete", "1");
    lock(&mut s, items[3], "LockDelete", "1");
    trial(&mut s, "shape.delete", &[list], |s, answer| {
        assert!(none_on_page(s, &items[..2]) && all_on_page(s, &[list, items[2], items[3]]), "{answer}");
        assert_eq!(
            (answer["deleted"].as_u64(), locked(answer)),
            (Some(2), vec![u64::from(list), u64::from(items[2]), u64::from(items[3])]),
            "{answer}"
        );
    });
}

/// On a Cross-Functional Flowchart's list of lanes (observed, census), both lanes empty, the second locked: the first goes, and the frame, the list and the
/// locked lane stay.
#[test]
fn a_list_of_lanes_with_a_locked_lane_loses_the_free_lane() {
    let (mut s, frame, list, lanes) = a_flowchart();
    let (a, b) = (lanes[0], lanes[1]);
    lock(&mut s, b, "LockDelete", "1");
    for cmd in BOTH {
        trial(&mut s, cmd, &[list], |s, answer| {
            assert!(!on_page(s, a) && all_on_page(s, &[frame, list, b]), "{cmd}: {answer}");
            assert_eq!((count(cmd, answer), locked(answer)), (Some(1), vec![u64::from(list), u64::from(b)]), "{cmd}: {answer}");
            if cmd == "edit.cut" {
                assert_eq!(answer["copied"].as_u64(), Some(3), "{answer}");
            }
            assert!(names(s, list, b) && !names(s, list, a) && names(s, b, list), "{cmd}: {answer}");
        });
    }
}

/// Observed, census, F823: the free lane that goes takes the free shapes it holds, the locked lane keeps all it holds, and a shape that is a member of both stays.
#[test]
fn a_free_lane_takes_what_it_holds_and_a_locked_lane_keeps_all_it_holds() {
    let (mut s, _, list, lanes) = a_flowchart();
    let (a, b) = (lanes[0], lanes[1]);
    let (x, y) = (drop_in(&mut s, a, 0.4), drop_in(&mut s, b, 0.4));
    lock(&mut s, b, "LockDelete", "1");
    for cmd in BOTH {
        trial(&mut s, cmd, &[list], |s, answer| {
            assert!(none_on_page(s, &[a, x]) && all_on_page(s, &[list, b, y]), "{cmd}: {answer}");
            assert_eq!((count(cmd, answer), locked(answer)), (Some(2), vec![u64::from(list), u64::from(b)]), "{cmd}: {answer}");
            if cmd == "edit.cut" {
                assert_eq!(answer["copied"].as_u64(), Some(5), "{answer}");
            }
        });
    }
    // A rectangle that is a member of both lanes (as a file may hold one) stays, a member of the locked lane alone.
    let z = drop_in(&mut s, a, 0.75);
    let (mut of_z, mut of_b) = (crate::swimlane::codes(doc(&s), z), crate::swimlane::codes(doc(&s), b));
    of_z.entry(4).or_default().push(b);
    of_b.entry(1).or_default().push(z);
    put_ties(&mut s, z, &of_z);
    put_ties(&mut s, b, &of_b);
    assert!(members(&mut s, a).contains(&z) && members(&mut s, b).contains(&z), "the fixture");
    trial(&mut s, "shape.delete", &[list], |s, answer| {
        assert!(all_on_page(s, &[b, y, z]) && none_on_page(s, &[a, x]), "{answer}");
        assert!(names(s, z, b) && !names(s, z, a), "{answer}");
    });
}

/// Writes the `Relationships` of `id` as the ties `of` say (code to shapes), as a file holds them.
pub(crate) fn put_ties(s: &mut Session, id: u32, of: &std::collections::BTreeMap<u32, Vec<u32>>) {
    let calls: Vec<String> = of
        .iter()
        .map(|(code, shapes)| format!("DEPENDSON({code}{})", shapes.iter().map(|i| format!(",Sheet.{i}!SheetRef()")).collect::<String>()))
        .collect();
    let formula = format!("SUM({})", calls.join(","));
    s.edit("test: ties", |d| {
        let at = SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap());
        d.counted_mut(&at)
            .unwrap()
            .set_cell(&CellAddr::direct("Relationships"), SheetCell::with_formula(&formula, Some(Cell::from_text("0"))))
            .unwrap();
        Ok(())
    })
    .unwrap();
}

/// Project rule, census: Lock Container on the list keeps it whole; a free lane on a locked layer refuses the delete and the cut in the layer's words; a
/// locked lane on a locked layer gives the result when it does not move (it stands before the free one, or the list is not one of lanes, which closes no gap) and refuses the whole
/// step in the words of the layout when it would move.
#[test]
fn lock_container_and_a_locked_layer_beside_a_list_with_a_locked_lane() {
    let (mut s, _, list, lanes) = a_flowchart();
    let (a, b) = (lanes[0], lanes[1]);
    lock(&mut s, b, "LockDelete", "1");
    run(&mut s, "container.lock", json!({"ids": [list], "locked": true}));
    for cmd in BOTH {
        let answer = kept(&mut s, cmd, json!({"ids": [list], "page": 1}));
        assert_eq!((count(cmd, &answer), locked(&answer)), (Some(0), vec![u64::from(list)]), "{cmd}: {answer}");
    }
    run(&mut s, "container.lock", json!({"ids": [list], "locked": false}));
    freeze(&mut s, a);
    for cmd in BOTH {
        let words = refused(&mut s, cmd, json!({"ids": [list], "page": 1}));
        assert!(words.contains(&format!("shape {a} is on layer")) && words.contains("which is locked"), "{cmd}: {words}");
    }
    // The third case, with the locked lane first, where nothing moves it when the other goes: the result.
    let (mut s, _, list, lanes) = a_flowchart();
    let (b, a) = (lanes[0], lanes[1]);
    lock(&mut s, b, "LockDelete", "1");
    freeze(&mut s, b);
    for cmd in BOTH {
        trial(&mut s, cmd, &[list], |s, answer| {
            assert!(!on_page(s, a) && all_on_page(s, &[list, b]), "{cmd}: {answer}");
            assert_eq!((count(cmd, answer), locked(answer)), (Some(1), vec![u64::from(list), u64::from(b)]), "{cmd}: {answer}");
        });
    }
    // With the locked lane after the free one, the list's layout would move it up, and the layout refuses a shape on a locked layer (as a delete of the lane before it does).
    let (mut s, _, list, lanes) = a_flowchart();
    lock(&mut s, lanes[1], "LockDelete", "1");
    freeze(&mut s, lanes[1]);
    for cmd in BOTH {
        let words = refused(&mut s, cmd, json!({"ids": [list], "page": 1}));
        assert!(words.contains("laid out") && words.contains("which is locked"), "{cmd}: {words}");
    }
    // A list that DiaCraft does not lay out closes no gap: the order does not matter.
    let (mut s, list, items) = a_list();
    lock(&mut s, items[1], "LockDelete", "1");
    freeze(&mut s, items[1]);
    for cmd in BOTH {
        trial(&mut s, cmd, &[list], |s, answer| {
            assert!(none_on_page(s, &[items[0], items[2]]) && all_on_page(s, &[list, items[1]]), "{cmd}: {answer}");
        });
    }
}

/// Project rule, as built; census: a list whose only item is locked stays whole.
#[test]
fn a_list_whose_only_item_is_locked_stays_whole() {
    let (mut s, list, items) = a_list_of(&[6.0]);
    lock(&mut s, items[0], "LockDelete", "1");
    let (name_l, name_b) = (shown(&s, list), shown(&s, items[0]));
    for cmd in BOTH {
        let answer = kept(&mut s, cmd, json!({"ids": [list], "page": 1}));
        assert_eq!((count(cmd, &answer), locked(&answer)), (Some(0), vec![u64::from(list)]), "{cmd}: {answer}");
        if cmd == "edit.cut" {
            assert_eq!(answer["copied"].as_u64(), Some(2), "{answer}");
        }
        assert_eq!(says(&answer), format!("{name_l} holds {name_b}, which is locked against deletion, so it was not {}", done_word(cmd)));
    }
}

/// The first part (`observed` for a UML Class, census; project rule for another list): a list that is no flowchart's list of lanes, with no locked item, goes
/// with its items. A flowchart's list of lanes takes the whole flowchart (below).
#[test]
fn a_list_with_no_locked_item_goes_with_all_its_items() {
    let (mut s, list, items) = a_list_of(&[6.5, 5.5]);
    for cmd in BOTH {
        trial(&mut s, cmd, &[list], |s, answer| {
            assert!(!on_page(s, list) && none_on_page(s, &items), "{cmd}: {answer}");
            assert_eq!(count(cmd, answer), Some(3), "{cmd}: {answer}");
            assert!(answer.get("locked").is_none() && answer.get("says").is_none(), "{cmd}: {answer}");
        });
    }
}

/// Project rule for a Swimlane List; census: a list with its own `LockDelete` and one free item loses the item and stays.
/// (census): Home > Cut and Ctrl+X are one command, `edit.cut`, so the cut here is both.
#[test]
fn a_locked_list_with_one_free_item_loses_it_and_stays() {
    let (mut s, list, items) = a_list_of(&[6.0]);
    lock(&mut s, list, "LockDelete", "1");
    for cmd in BOTH {
        trial(&mut s, cmd, &[list], |s, answer| {
            assert!(!on_page(s, items[0]) && on_page(s, list), "{cmd}: {answer}");
            assert_eq!((count(cmd, answer), locked(answer)), (Some(1), vec![u64::from(list)]), "{cmd}: {answer}");
        });
    }
}

/// A lane of a cross-functional flowchart that holds a free rectangle A and a locked one B: the lane selected alone goes with A, and B stays, a member of nothing (observed,
/// census, F864). The frame selected goes with everything but B, A included (observed, census with its frame rider, F890; A beside B is a
/// project rule).
#[test]
fn a_lane_with_a_locked_shape_goes_with_the_free_one_and_so_does_the_flowcharts_frame() {
    let (mut s, made) = crate::swimlane::made("horizontal");
    let frame = u32::try_from(made["frame"].as_u64().unwrap()).unwrap();
    let lane = crate::swimlane::ids(&made["lanes"])[0];
    let (x0, y0, x1, y1) = boxed(doc(&s), lane);
    let (a, b) = (
        drop_shape(&mut s, "rectangle", x0 + (x1 - x0) * 0.35, (y0 + y1) / 2.0),
        drop_shape(&mut s, "rectangle", x0 + (x1 - x0) * 0.75, (y0 + y1) / 2.0),
    );
    let held = members(&mut s, lane);
    assert!(held.contains(&a) && held.contains(&b), "the fixture: {held:?}");
    lock(&mut s, b, "LockDelete", "1");
    for cmd in BOTH {
        trial(&mut s, cmd, &[frame], |s, answer| {
            assert!(none_on_page(s, &[frame, lane, a]) && on_page(s, b), "{cmd}: {answer}");
            assert_eq!((count(cmd, answer), locked(answer)), (Some(8), vec![u64::from(b)]), "{cmd}: {answer}");
            assert_eq!(ties(doc(s), b), "", "{cmd}: B is in no container");
        });
        trial(&mut s, cmd, &[lane], |s, answer| {
            assert!(none_on_page(s, &[lane, a]) && on_page(s, b), "{cmd}: {answer}");
            assert_eq!(locked(answer), [u64::from(b)], "{cmd}: {answer}");
            assert_eq!(ties(doc(s), b), "", "{cmd}: B is in no container");
        });
    }
}

// ----: a container that holds a list goes with the list and its free items, and the locked items stay --
//
// In the vectors D is the frame of a Cross-Functional Flowchart, L its list of lanes, A and B its lanes, S its list of phases and S1 and S2 its phases, and D is selected alone.
// Only V21 is observed. Every other case is a project rule, and the cases that "stay whole" are as built, each waiting for its census question.

/// The shapes of a Cross-Functional Flowchart: the frame, the list of lanes, the lanes from the top, the list of phases and the phases.
pub(crate) struct Chart {
    pub(crate) d: u32,
    pub(crate) l: u32,
    pub(crate) lanes: Vec<u32>,
    pub(crate) s: u32,
    pub(crate) phases: Vec<u32>,
}

impl Chart {
    pub(crate) fn all(&self) -> Vec<u32> {
        [self.d, self.l].into_iter().chain(self.lanes.iter().copied()).chain([self.s]).chain(self.phases.iter().copied()).collect()
    }
}

/// Lock Container on `which`, a part of the flowchart `c`: on its frame by a ShapeSheet write, since `container.lock` offers a cross-functional frame no lock (a state
/// that a file can still hold), and on any other part by the command.
fn lock_part(s: &mut Session, c: &Chart, which: u32) {
    if which == c.d {
        set(s, which, "User.DiaCraftContainerLock", "1");
    } else {
        run(s, "container.lock", json!({"ids": [which], "locked": true}));
    }
    assert_eq!(info(s, &[which])[0]["locked"], true, "the fixture: {which} has Lock Container on");
}

/// A flowchart of `lanes` empty lanes and two phases.
pub(crate) fn a_chart(lanes: u32) -> (Session, Chart) {
    let mut s = blank_session();
    let made = run(&mut s, "swimlane.create", json!({"x": 1.0, "y": 8.0, "length": 6.0, "thickness": 1.5, "lanes": lanes, "phases": 2}));
    let chart = Chart {
        d: one(&made, "frame"),
        l: one(&made, "lane_list"),
        lanes: crate::swimlane::ids(&made["lanes"]),
        s: one(&made, "phase_list"),
        phases: crate::swimlane::ids(&made["phases"]),
    };
    (s, chart)
}

/// A delete and then a cut of `named`: `gone` goes, `stay` stays and `listed` is what the locks kept, in order. Each is one undo step that one Undo takes back whole, and a cut
/// puts `copied` shapes on the clipboard (its answer says `copied` only when the locks kept something).
pub(crate) fn goes(s: &mut Session, named: &[u32], gone: &[u32], stay: &[u32], listed: &[u32], copied: usize) {
    for cmd in BOTH {
        trial(s, cmd, named, |s, answer| {
            assert!(none_on_page(s, gone) && all_on_page(s, stay), "{cmd}: {answer}");
            assert_eq!(count(cmd, answer), Some(gone.len() as u64), "{cmd}: {answer}");
            assert_eq!(locked(answer), listed.iter().map(|i| u64::from(*i)).collect::<Vec<_>>(), "{cmd}: {answer}");
            if cmd == "edit.cut" {
                assert_eq!(copies(s), Some(copied), "{answer}");
                assert_eq!(answer["copied"].as_u64(), (!listed.is_empty()).then_some(copied as u64), "{answer}");
            }
        });
    }
}

/// How many shapes the session's clipboard holds.
pub(crate) fn copies(s: &Session) -> Option<usize> {
    s.clipboard().map(diacraft_engine::draw::Clipboard::len)
}

/// `d` stays whole: nothing goes, there is no undo step, and the one shape listed is `d`, which holds `held`.
pub(crate) fn stays_whole(s: &mut Session, d: u32, held: u32) {
    let (name_d, name_held) = (shown(s, d), shown(s, held));
    for cmd in BOTH {
        let answer = kept(s, cmd, json!({"ids": [d], "page": 1}));
        assert_eq!((count(cmd, &answer), locked(&answer)), (Some(0), vec![u64::from(d)]), "{cmd}: {answer}");
        let words = format!("{name_d} holds {name_held}, which is locked against deletion, so it was not {}", done_word(cmd));
        assert_eq!(says(&answer), words, "{cmd}");
    }
}

pub(crate) fn lock_delete(s: &mut Session, ids: &[u32]) {
    for id in ids {
        lock(s, *id, "LockDelete", "1");
    }
}

/// Observed, census, F820; owner ruling, 2026-12-03: the frame selected alone goes with the list of lanes, the free lane, the list of phases and
/// the phases, and the locked lane stays. The note names the locked lane alone, neither the frame nor the list, and the lane is in no list and no frame any more.
#[test]
fn a_flowcharts_frame_goes_with_its_list_and_free_lane_and_the_locked_lane_stays() {
    let (mut s, c) = a_chart(2);
    let (a, b) = (c.lanes[0], c.lanes[1]);
    lock_delete(&mut s, &[b]);
    let name_b = shown(&s, b);
    let gone: Vec<u32> = c.all().into_iter().filter(|i| *i != b).collect();
    assert_eq!(gone.len(), 6, "the fixture: D, L, A, S, S1 and S2");
    for cmd in BOTH {
        trial(&mut s, cmd, &[c.d], |s, answer| {
            assert!(none_on_page(s, &gone) && on_page(s, b), "{cmd}: {answer}");
            assert_eq!((count(cmd, answer), locked(answer)), (Some(6), vec![u64::from(b)]), "{cmd}: {answer}");
            if cmd == "edit.cut" {
                assert_eq!(answer["copied"].as_u64(), Some(7), "{answer}");
            }
            assert_eq!(says(answer), format!("{name_b} is locked against deletion, so it was not {}", done_word(cmd)));
            assert_eq!(ties(doc(s), b), "", "{cmd}: B is in no list and no frame");
        });
    }
    assert!(all_on_page(&s, &[c.d, c.l, a, b]));
}

/// Project rule: the order of the lanes does not matter, and the locked lane keeps its place. A locked lane on a locked layer refuses nothing, since no list is
/// left to lay out, and a free lane or a phase on one refuses both commands. Lock Container on the list, or the list on a locked layer, keeps the frame whole; on the frame it
/// changes nothing.
#[test]
fn the_order_of_the_lanes_and_the_layers_beside_a_frame_that_holds_a_list() {
    for locked_at in [0, 1] {
        let (mut s, c) = a_chart(2);
        let (b, a) = (c.lanes[locked_at], c.lanes[1 - locked_at]);
        lock_delete(&mut s, &[b]);
        let gone: Vec<u32> = c.all().into_iter().filter(|i| *i != b).collect();
        let place = |s: &Session| ["PinX", "PinY", "Width", "Height"].map(|cell| num(doc(s), b, cell));
        let was = place(&s);
        goes(&mut s, &[c.d], &gone, &[b], &[b], 7);
        trial(&mut s, "shape.delete", &[c.d], |s, _| assert_eq!(place(s), was, "lane {locked_at}: B keeps its place and size"));
        freeze(&mut s, b);
        goes(&mut s, &[c.d], &gone, &[b], &[b], 7);
        assert!(on_page(&s, a));
    }
    for frozen in ["A", "S1"] {
        let (mut s, c) = a_chart(2);
        lock_delete(&mut s, &[c.lanes[1]]);
        let id = if frozen == "A" { c.lanes[0] } else { c.phases[0] };
        freeze(&mut s, id);
        for cmd in BOTH {
            let words = refused(&mut s, cmd, json!({"ids": [c.d], "page": 1}));
            assert!(words.contains(&format!("shape {id} is on layer")) && words.contains("which is locked"), "{cmd}: {words}");
        }
    }
    // Lock Container on the list: the list is not the measured one, so the frame stays whole.
    let (mut s, c) = a_chart(2);
    lock_delete(&mut s, &[c.lanes[1]]);
    run(&mut s, "container.lock", json!({"ids": [c.l], "locked": true}));
    stays_whole(&mut s, c.d, c.lanes[1]);
    // The list on a locked layer: the same.
    let (mut s, c) = a_chart(2);
    lock_delete(&mut s, &[c.lanes[1]]);
    freeze(&mut s, c.l);
    stays_whole(&mut s, c.d, c.lanes[1]);
    // Lock Container on the frame changes nothing.
    let (mut s, c) = a_chart(2);
    lock_delete(&mut s, &[c.lanes[1]]);
    lock_part(&mut s, &c, c.d);
    let gone: Vec<u32> = c.all().into_iter().filter(|i| *i != c.lanes[1]).collect();
    goes(&mut s, &[c.d], &gone, &[c.lanes[1]], &[c.lanes[1]], 7);
}

/// Observed, census: F884 for locked lanes beside a free one, F885 and F886 for every lane locked and the only lane: several locked lanes
/// beside a free one all stay. With every lane locked and empty, or with the locked lane the only one, the frame goes with its list and phases and the lanes stay.
#[test]
fn a_frame_with_several_locked_lanes_or_no_free_one() {
    let (mut s, c) = a_chart(3);
    let (a, b1, b2) = (c.lanes[0], c.lanes[1], c.lanes[2]);
    lock_delete(&mut s, &[b1, b2]);
    let gone: Vec<u32> = c.all().into_iter().filter(|i| *i != b1 && *i != b2).collect();
    assert_eq!(gone.len(), 6, "the fixture: D, L, A, S, S1 and S2 of {a}");
    let (was1, was2) = (boxed(doc(&s), b1), boxed(doc(&s), b2));
    goes(&mut s, &[c.d], &gone, &[b1, b2], &[b1, b2], 8);
    trial(&mut s, "shape.delete", &[c.d], |s, _| assert_eq!((boxed(doc(s), b1), boxed(doc(s), b2)), (was1, was2), "B1 and B2 stay where they were"));
    // Every lane locked, and the only lane.
    for (lanes, copied) in [(2, 7), (1, 6)] {
        let (mut s, c) = a_chart(lanes);
        lock_delete(&mut s, &c.lanes);
        let gone: Vec<u32> = c.all().into_iter().filter(|i| !c.lanes.contains(i)).collect();
        assert_eq!(gone.len(), 5, "the fixture: D, L, S, S1 and S2");
        goes(&mut s, &[c.d], &gone, &c.lanes, &c.lanes, copied);
    }
}

/// Project rule for a shape alone, census, F880 observed for the two together: a free shape alone, or a locked one alone, in the locked
/// lane stays with it while the frame goes. A free shape in the free lane goes with the lane.
#[test]
fn a_shape_in_a_lane_beside_a_frame_that_holds_a_list() {
    for shape_locked in [false, true] {
        let (mut s, c) = a_chart(2);
        let b = c.lanes[1];
        let inside = drop_in(&mut s, b, 0.4);
        lock_delete(&mut s, &[b]);
        if shape_locked {
            lock_delete(&mut s, &[inside]);
        }
        let gone: Vec<u32> = c.all().into_iter().filter(|i| *i != b).collect();
        assert_eq!(gone.len(), 6, "the fixture: D, L, A, S, S1 and S2");
        goes(&mut s, &[c.d], &gone, &[b, inside], &[b], 8);
        trial(&mut s, "shape.delete", &[c.d], |s, _| assert!(names(s, b, inside), "the shape is B's member still"));
    }
    let (mut s, c) = a_chart(2);
    let (a, b) = (c.lanes[0], c.lanes[1]);
    let x = drop_in(&mut s, a, 0.4);
    lock_delete(&mut s, &[b]);
    let gone: Vec<u32> = c.all().into_iter().filter(|i| *i != b).chain([x]).collect();
    assert_eq!(gone.len(), 7, "the fixture");
    goes(&mut s, &[c.d], &gone, &[b], &[b], 8);
}

/// Observed, census, F887: a locked phase beside a free one stays alone and everything goes; both phases locked both stay (the
/// second case, replaced by). A locked lane and a locked phase together, which no row reads (census Q7 (y) 1), keep what was built: both stay while
/// a lane is free, and with both phases locked too the frame stays whole.
#[test]
fn a_frame_with_a_locked_phase() {
    let (mut s, c) = a_chart(2);
    lock_delete(&mut s, &[c.phases[0]]);
    let gone: Vec<u32> = c.all().into_iter().filter(|i| *i != c.phases[0]).collect();
    assert_eq!(gone.len(), 6, "the fixture");
    goes(&mut s, &[c.d], &gone, &[c.phases[0]], &[c.phases[0]], 7);
    lock_delete(&mut s, &[c.phases[1]]);
    let gone: Vec<u32> = c.all().into_iter().filter(|i| !c.phases.contains(i)).collect();
    goes(&mut s, &[c.d], &gone, &c.phases, &c.phases, 7);

    let (mut s, c) = a_chart(2);
    let (b, s1) = (c.lanes[1], c.phases[0]);
    lock_delete(&mut s, &[b, s1]);
    let gone: Vec<u32> = c.all().into_iter().filter(|i| *i != b && *i != s1).collect();
    goes(&mut s, &[c.d], &gone, &[b, s1], &[b, s1], 7);
    lock_delete(&mut s, &[c.phases[1]]);
    stays_whole(&mut s, c.d, b);
}

/// Project rule, census: the container does not have to be a flowchart's frame: a container made by `container.add` round a list that is no list of
/// lanes, and a BPMN pool's frame, do the same.
#[test]
fn a_container_round_a_list_and_a_bpmn_pool_go_and_the_locked_item_stays() {
    let (mut s, list, items) = a_list_of(&[6.5, 5.5]);
    let (a, b) = (items[0], items[1]);
    lock_delete(&mut s, &[b]);
    let c = contain(&mut s, &[list]);
    assert_eq!(members(&mut s, c), [list], "the fixture");
    goes(&mut s, &[c], &[c, list, a], &[b], &[b], 4);

    let mut s = blank_session();
    let pool = one(&run(&mut s, "shape.drop", json!({"master": "bpmn.pool", "page": 1, "x": 4.0, "y": 5.0})), "id");
    let first = one(&crate::swimlane::structure(&mut s)["lanes"][0], "id");
    let second = one(&run(&mut s, "swimlane.insert", json!({"lane": first, "where": "after"})), "id");
    lock_delete(&mut s, &[second]);
    let list = crate::swimlane::codes(doc(&s), second).get(&5).and_then(|l| l.first().copied()).unwrap();
    let every: Vec<u32> = doc(&s).pages.iter().find(|p| !p.background).unwrap().shapes.iter().map(|sh| sh.id).collect();
    let gone: Vec<u32> = every.iter().copied().filter(|i| *i != second).collect();
    assert!(gone.contains(&pool) && gone.contains(&list) && gone.contains(&first), "the fixture: {every:?}");
    goes(&mut s, &[pool], &gone, &[second], &[second], every.len());
}

/// The cases of "A frame that holds a list" that stay as built and that no vector draws on a flowchart: a list that stands in a container inside the selected one (no census
/// question asks it alone), and a flowchart's frame kept by its own lock, whose list still keeps its locked lane (census).
#[test]
fn a_list_deeper_than_the_container_and_a_frame_kept_by_its_own_lock_stay_as_built() {
    let (mut s, list, items) = a_list_of(&[6.5, 5.5]);
    lock_delete(&mut s, &[items[1]]);
    let inner = contain(&mut s, &[list]);
    let outer = contain(&mut s, &[inner]);
    stays_whole(&mut s, outer, items[1]);

    let (mut s, c) = a_chart(2);
    lock_delete(&mut s, &[c.d, c.lanes[1]]);
    let gone: Vec<u32> = std::iter::once(c.s).chain(c.phases.iter().copied()).collect();
    goes(&mut s, &[c.d], &gone, &[c.d, c.l, c.lanes[0], c.lanes[1]], &[c.d, c.l], 7);
}

/// Project rule, as built; census: a list with its own `LockDelete` stays with its locked lane, gives up its free lane, and the rest of the
/// frame goes.
#[test]
fn a_frame_whose_list_is_locked_goes_and_the_list_keeps_its_locked_lane() {
    let (mut s, c) = a_chart(2);
    let (a, b) = (c.lanes[0], c.lanes[1]);
    lock_delete(&mut s, &[c.l, b]);
    let gone = [c.d, c.s, c.phases[0], c.phases[1], a];
    for cmd in BOTH {
        trial(&mut s, cmd, &[c.d], |s, answer| {
            assert!(none_on_page(s, &gone) && all_on_page(s, &[c.l, b]), "{cmd}: {answer}");
            assert_eq!((count(cmd, answer), locked(answer)), (Some(5), vec![u64::from(c.l), u64::from(b)]), "{cmd}: {answer}");
            assert!(names(s, c.l, b) && names(s, b, c.l), "{cmd}: B is still the list's item");
        });
    }
}

/// (observed for Select All of an empty flowchart, census F881, one with a free shape in each lane, F926, and the frame with its list of lanes
/// alone, F882; 17 and 20; the rest is a project rule, as built, census): Select All of a flowchart alone on its page whose lanes hold only free shapes,
/// or its frame and list of lanes selected with empty lanes, takes everything but the locked lane. A frame selected together with a list that it holds otherwise stays, and so
/// does that list.
#[test]
fn a_frame_selected_with_a_list_it_holds_stays() {
    let (mut s, c) = a_chart(2);
    let b = c.lanes[1];
    lock_delete(&mut s, &[b]);
    let all = c.all();
    let gone: Vec<u32> = all.iter().copied().filter(|i| *i != b).collect();
    goes(&mut s, &all, &gone, &[b], &[b], 7);
    // Select All with a free rectangle in each lane: they are selected too, and go.
    let (mut s, c) = a_chart(2);
    let (a, b) = (c.lanes[0], c.lanes[1]);
    let (x, y) = (drop_in(&mut s, a, 0.4), drop_in(&mut s, b, 0.4));
    lock_delete(&mut s, &[b]);
    let all: Vec<u32> = c.all().into_iter().chain([x, y]).collect();
    let gone: Vec<u32> = all.iter().copied().filter(|i| *i != b).collect();
    assert_eq!((a, gone.len()), (c.lanes[0], 8), "the fixture");
    goes(&mut s, &all, &gone, &[b], &[b], 9);
    // D and L, and nothing else (drawn below too).
    let (mut s, c) = a_chart(2);
    let (a, b) = (c.lanes[0], c.lanes[1]);
    lock_delete(&mut s, &[b]);
    let gone: Vec<u32> = c.all().into_iter().filter(|i| *i != b).collect();
    goes(&mut s, &[c.d, c.l], &gone, &[b], &[b], 7);
    // L, A and B without D.
    for cmd in BOTH {
        trial(&mut s, cmd, &[c.l, a, b], |s, answer| {
            assert!(!on_page(s, a) && all_on_page(s, &[c.d, c.l, b, c.s, c.phases[0], c.phases[1]]), "{cmd}: {answer}");
        });
    }
    // D with its list of phases, which holds no locked shape: any list it holds, selected with it, keeps the frame.
    let gone = [c.s, c.phases[0], c.phases[1]];
    goes(&mut s, &[c.d, c.s], &gone, &[c.d, c.l, a, b], &[c.d], 7);
}

// ----: the frame and its list of lanes selected together --------------------------

/// Observed, census F882: what goes, what stays, one undo step and nothing selected after; the words and the ties are ours: the frame and its list of lanes
/// selected, and nothing else, with an empty locked lane: everything goes but that lane, which nobody selected. The note names it and neither the frame nor the list. Nothing of
/// the lane but its `Relationships` is written. A Cut copies all seven.
#[test]
fn the_frame_and_its_list_of_lanes_selected_take_everything_but_the_locked_lane() {
    let (mut s, c) = a_chart(2);
    let b = c.lanes[1];
    lock_delete(&mut s, &[b]);
    let (name_b, name_d, name_l) = (shown(&s, b), shown(&s, c.d), shown(&s, c.l));
    let gone: Vec<u32> = c.all().into_iter().filter(|i| *i != b).collect();
    assert_eq!(gone.len(), 6, "the fixture: D, L, A, S, S1 and S2");
    let (was, was_box) = (crate::container_files::all_but_ties(&s, b), boxed(doc(&s), b));
    goes(&mut s, &[c.d, c.l], &gone, &[b], &[b], 7);
    for cmd in BOTH {
        trial(&mut s, cmd, &[c.d, c.l], |s, answer| {
            let words = says(answer);
            assert_eq!(words, format!("{name_b} is locked against deletion, so it was not {}", done_word(cmd)), "{cmd}");
            assert!(!words.contains(&format!("{name_d} ")) && !words.contains(&format!("{name_l} ")) && !words.contains("holds"), "{cmd}: {words}");
            assert_eq!(ties(doc(s), b), "", "{cmd}: B is in no list and no frame");
            assert_eq!(crate::container_files::all_but_ties(s, b), was, "{cmd}: every cell of B but Relationships");
            assert_eq!(boxed(doc(s), b), was_box, "{cmd}: B keeps its place and size");
        });
    }
}

/// On the flowchart of a file, whose list of lanes names only its lanes while they are empty.
#[test]
fn the_frame_and_the_list_of_a_files_flowchart_selected_take_everything_but_the_locked_lane() {
    let (mut s, _dir, c) = a_flowchart_of_a_file(None);
    let b = c.lanes[1];
    lock_delete(&mut s, &[b]);
    let gone: Vec<u32> = c.all().into_iter().filter(|i| *i != b).collect();
    assert_eq!(gone.len(), 7, "the fixture");
    goes(&mut s, &[c.d, c.l], &gone, &[b], &[b], 8);
}

/// The cases that the rule does not ask (project rule): how many free lanes stand beside the locked one, how many phases there are, and the order of the two IDs.
#[test]
fn the_frame_and_the_list_selected_do_not_ask_how_many_free_lanes_or_phases_there_are() {
    let (mut s, c) = a_chart(3);
    let b = c.lanes[2];
    lock_delete(&mut s, &[b]);
    let gone: Vec<u32> = c.all().into_iter().filter(|i| *i != b).collect();
    goes(&mut s, &[c.l, c.d], &gone, &[b], &[b], 8);
    let (mut s, d, l, lanes) = a_chart_with_no_phases(2);
    lock_delete(&mut s, &[lanes[1]]);
    goes(&mut s, &[d, l], &[d, l, lanes[0]], &[lanes[1]], &[lanes[1]], 4);
}

/// (project rule; census question Q7 (v)): the frame and its list of lanes selected with anything more, with two locked lanes, a locked phase, a shape
/// in a lane or every lane locked, is not the measured case. The list keeps the frame, and its own rule gives up its free lanes. (D and the list of phases: above. A locked
/// shape in the free lane.)
#[test]
fn the_frame_and_the_list_selected_beyond_the_measured_case_keep_what_was_built() {
    // A lane selected as well.
    for locked_too in [false, true] {
        let (mut s, c) = a_chart(2);
        let (a, b) = (c.lanes[0], c.lanes[1]);
        lock_delete(&mut s, &[b]);
        keeps_the_frame_and_the_list(&mut s, &[c.d, c.l, if locked_too { b } else { a }], &[a], &[c.d, c.l, b, c.s, c.phases[0], c.phases[1]]);
    }
    // A phase selected as well: it is free, so it goes as a phase selected does.
    let (mut s, c) = a_chart(2);
    let (a, b) = (c.lanes[0], c.lanes[1]);
    lock_delete(&mut s, &[b]);
    keeps_the_frame_and_the_list(&mut s, &[c.d, c.l, c.phases[0]], &[a, c.phases[0]], &[c.d, c.l, b, c.s, c.phases[1]]);
    // A free rectangle outside the flowchart.
    let (mut s, c) = a_chart(2);
    let (a, b) = (c.lanes[0], c.lanes[1]);
    lock_delete(&mut s, &[b]);
    let z = box_at(&mut s, 9.0, 2.0);
    keeps_the_frame_and_the_list(&mut s, &[c.d, c.l, z], &[a, z], &[c.d, c.l, b, c.s, c.phases[0], c.phases[1]]);
    // A free rectangle in each lane, and in the locked lane alone.
    for in_a in [true, false] {
        let (mut s, c) = a_chart(2);
        let (a, b) = (c.lanes[0], c.lanes[1]);
        let x = in_a.then(|| drop_in(&mut s, a, 0.4));
        let y = drop_in(&mut s, b, 0.4);
        lock_delete(&mut s, &[b]);
        let gone: Vec<u32> = std::iter::once(a).chain(x).collect();
        keeps_the_frame_and_the_list(&mut s, &[c.d, c.l], &gone, &[c.d, c.l, b, y, c.s, c.phases[0], c.phases[1]]);
    }
    // Two locked lanes beside a free one.
    let (mut s, c) = a_chart(3);
    let (a, b1, b2) = (c.lanes[0], c.lanes[1], c.lanes[2]);
    lock_delete(&mut s, &[b1, b2]);
    keeps_the_frame_and_the_list(&mut s, &[c.d, c.l], &[a], &[c.d, c.l, b1, b2, c.s, c.phases[0], c.phases[1]]);
    // A locked phase.
    let (mut s, c) = a_chart(2);
    let (a, b) = (c.lanes[0], c.lanes[1]);
    lock_delete(&mut s, &[b, c.phases[0]]);
    keeps_the_frame_and_the_list(&mut s, &[c.d, c.l], &[a], &[c.d, c.l, b, c.s, c.phases[0], c.phases[1]]);
    // Every lane locked: nothing goes, and there is no undo step.
    let (mut s, c) = a_chart(2);
    lock_delete(&mut s, &c.lanes);
    for cmd in BOTH {
        let answer = kept(&mut s, cmd, json!({"ids": [c.d, c.l], "page": 1}));
        assert_eq!(count(cmd, &answer), Some(0), "{cmd}: {answer}");
    }
}

// ----: a list of lanes with no locked shape takes its flowchart along ----------------------
//
// The flowchart part is observed (census). V35 is a project rule, as built, and each of its cases waits for census answer.

/// A flowchart of `lanes` lanes and no list of phases: → (session, the frame, the list of lanes, the lanes).
pub(crate) fn a_chart_with_no_phases(lanes: u32) -> (Session, u32, u32, Vec<u32>) {
    let mut s = blank_session();
    let made = run(&mut s, "swimlane.create", json!({"x": 1.0, "y": 8.0, "length": 6.0, "thickness": 1.5, "lanes": lanes, "phases": 0}));
    (s, one(&made, "frame"), one(&made, "lane_list"), crate::swimlane::ids(&made["lanes"]))
}

fn top_shapes(s: &Session) -> usize {
    doc(s).pages.iter().find(|p| !p.background).unwrap().shapes.len()
}

/// Observed, census, F818: a Cut of the list of lanes of a flowchart copies the whole flowchart, frame and phases too, and a paste makes it again. A
/// copy of the list alone would lose the frame and the phases for good.
#[test]
fn a_cut_of_a_flowcharts_list_of_lanes_copies_the_whole_flowchart_and_a_paste_makes_it_again() {
    let (mut s, c) = a_chart(2);
    let all = c.all();
    let answer = run(&mut s, "edit.cut", json!({"ids": [c.l], "page": 1}));
    assert!(none_on_page(&s, &all) && top_shapes(&s) == 0, "{answer}");
    assert_eq!((answer["cut"].as_u64(), copies(&s)), (Some(7), Some(7)), "{answer}");
    assert!(answer.get("locked").is_none() && answer.get("says").is_none(), "{answer}");
    let pasted = run(&mut s, "edit.paste", json!({"page": 1}));
    assert_eq!(pasted["ids"].as_array().map(Vec::len), Some(7), "{pasted}");
    let found = crate::swimlane::structure(&mut s);
    assert!(found["frame"].is_u64() && found["lane_list"].is_u64() && found["phase_list"].is_u64(), "{found}");
    assert_eq!((found["lanes"].as_array().map(Vec::len), found["phases"].as_array().map(Vec::len)), (Some(2), Some(2)), "{found}");
}

/// Observed, census, F818: the list of lanes selected alone, with no locked shape, takes the frame, the list of phases and the phases with it, by the
/// Delete key and Cut, in one undo step that one Undo takes back whole, with nothing said. With a free rectangle in a lane it goes too, and with no list of phases the frame goes with
/// the lanes alone (both project rules).
#[test]
fn a_list_of_lanes_with_no_locked_shape_takes_its_flowchart_with_it() {
    let (mut s, c) = a_chart(2);
    goes(&mut s, &[c.l], &c.all(), &[], &[], 7);
    for cmd in BOTH {
        trial(&mut s, cmd, &[c.l], |_, answer| assert!(answer.get("says").is_none(), "{cmd}: {answer}"));
    }

    let (mut s, c) = a_chart(2);
    let r = drop_in(&mut s, c.lanes[0], 0.4);
    let gone: Vec<u32> = c.all().into_iter().chain([r]).collect();
    goes(&mut s, &[c.l], &gone, &[], &[], 8);

    let (mut s, d, l, lanes) = a_chart_with_no_phases(2);
    let gone: Vec<u32> = [d, l].into_iter().chain(lanes).collect();
    goes(&mut s, &[l], &gone, &[], &[], 4);

    // What else is selected with the list is not asked (project rule): a free rectangle goes beside the flowchart, and the frame selected with the list goes once.
    let (mut s, c) = a_chart(2);
    let r = drop_shape(&mut s, "rectangle", 9.0, 2.0);
    let gone: Vec<u32> = c.all().into_iter().chain([r]).collect();
    goes(&mut s, &[c.l, r], &gone, &[], &[], 8);
    let (mut s, c) = a_chart(2);
    goes(&mut s, &[c.l, c.d], &c.all(), &[], &[], 7);
    let (mut s, c) = a_chart(2);
    goes(&mut s, &[c.l, c.s], &c.all(), &[], &[], 7);
}

/// A delete and a cut of the list of lanes of `c`, where the list goes with its lanes and the frame and the phases stay.
fn list_goes_and_frame_stays(s: &mut Session, c: &Chart) {
    let gone: Vec<u32> = std::iter::once(c.l).chain(c.lanes.iter().copied()).collect();
    let stay: Vec<u32> = [c.d, c.s].into_iter().chain(c.phases.iter().copied()).collect();
    goes(s, &[c.l], &gone, &stay, &[], gone.len());
}

/// Project rule, as built, census: a frame with its own `LockDelete`, a locked list of phases or phase, a frame that holds a shape of its own, a
/// locked layer on the frame or a phase, and a frame that stands in a container each keep the frame.
#[test]
fn a_frame_stays_when_its_list_of_lanes_goes_for_a_lock_a_layer_or_a_shape_of_its_own() {
    for locked_shape in ["D", "S", "S1"] {
        let (mut s, c) = a_chart(2);
        let id = match locked_shape {
            "D" => c.d,
            "S" => c.s,
            _ => c.phases[0],
        };
        lock_delete(&mut s, &[id]);
        list_goes_and_frame_stays(&mut s, &c);
    }
    for frozen in ["S1", "D"] {
        let (mut s, c) = a_chart(2);
        freeze(&mut s, if frozen == "D" { c.d } else { c.phases[0] });
        list_goes_and_frame_stays(&mut s, &c);
    }
    // A free rectangle that the frame holds itself, as a file may hold one.
    let (mut s, c) = a_chart(2);
    let r = drop_shape(&mut s, "rectangle", 9.0, 2.0);
    let mut of_d = crate::swimlane::codes(doc(&s), c.d);
    of_d.entry(1).or_default().push(r);
    put_ties(&mut s, c.d, &of_d);
    put_ties(&mut s, r, &std::collections::BTreeMap::from([(4, vec![c.d])]));
    assert!(members(&mut s, c.d).contains(&r), "the fixture");
    list_goes_and_frame_stays(&mut s, &c);
    assert!(on_page(&s, r));
    // A frame that stands in a container.
    let (mut s, c) = a_chart(2);
    let outer = contain(&mut s, &[c.d]);
    assert_eq!(members(&mut s, outer), [c.d], "the fixture");
    list_goes_and_frame_stays(&mut s, &c);
}

/// Lock Container on the frame, which it holds on by itself, asks nothing of its list of lanes: the delete and the cut take
/// the whole flowchart (observed, census). A lane on a locked layer refuses both commands in the words of the layer.
#[test]
fn lock_container_on_the_frame_asks_nothing_of_its_list_of_lanes_and_a_lane_on_a_locked_layer_refuses() {
    let (mut s, c) = a_chart(2);
    lock_part(&mut s, &c, c.d);
    goes(&mut s, &[c.l], &c.all(), &[], &[], 7);

    let (mut s, c) = a_chart(2);
    freeze(&mut s, c.lanes[0]);
    for cmd in BOTH {
        let words = refused(&mut s, cmd, json!({"ids": [c.l], "page": 1}));
        assert!(words.contains(&format!("shape {} is on layer", c.lanes[0])) && words.contains("which is locked"), "{cmd}: {words}");
    }
}

/// `container.lock` of `d`, a cross-functional flowchart's frame, is refused whichever way it asks, alone or beside a Classic container, and nothing changes.
fn the_frame_takes_no_lock(s: &mut Session, d: u32) {
    let inside = box_at(s, 11.0, 2.0);
    let classic = contain(s, &[inside]);
    let words = format!("container {d} is the frame of a cross-functional flowchart, whose Lock Container is fixed");
    for params in [
        json!({"ids": [d], "locked": true}),
        json!({"ids": [d], "locked": false}),
        json!({"ids": [d]}),
        json!({"ids": [d, classic], "locked": true}),
        json!({"ids": [classic, d], "locked": true}),
    ] {
        let said = refused(s, "container.lock", params.clone());
        assert!(said.contains(&words), "{params}: {said}");
    }
    let read = info(s, &[d, classic]);
    assert_eq!((read[0]["lock_fixed"].as_bool(), read[1]["lock_fixed"].as_bool()), (Some(true), Some(false)), "{read:?}");
    assert_eq!(run(s, "container.lock", json!({"ids": [classic]}))["locked"], true, "a Classic container is locked as before");
}

/// Lock Container on a cross-functional flowchart's frame (observed that the reference's frame holds it fixed and offers no command for it, census,
/// F1240 and F1242; the refusal: owner ruling, 2026-12-06, Q-LOCKFRAME (a)): the frame of DiaCraft's flowchart and of a file's takes no `container.lock`.
/// A lane, a list, a phase, a Classic container and a BPMN pool's frame are locked as before (no row reads them).
#[test]
fn lock_container_is_refused_on_a_cross_functional_flowcharts_frame() {
    let (mut s, c) = a_chart(2);
    the_frame_takes_no_lock(&mut s, c.d);
    for id in [c.l, c.lanes[0], c.s, c.phases[0]] {
        assert_eq!(run(&mut s, "container.lock", json!({"ids": [id], "locked": true}))["locked"], true, "{id}");
        assert_eq!(info(&mut s, &[id])[0]["lock_fixed"], false, "{id}");
    }

    let (mut s, _dir, c) = a_flowchart_of_a_file(None);
    the_frame_takes_no_lock(&mut s, c.d);

    let (mut s, _dir, c) = a_flowchart_of_a_file(Some("CFF Container;Pool"));
    assert_eq!(info(&mut s, &[c.d])[0]["lock_fixed"], false, "a file's pool");
    assert_eq!(run(&mut s, "container.lock", json!({"ids": [c.d], "locked": true}))["locked"], true);

    let mut s = blank_session();
    let pool = one(&run(&mut s, "shape.drop", json!({"master": "bpmn.pool", "page": 1, "x": 4.0, "y": 5.0})), "id");
    assert_eq!(info(&mut s, &[pool])[0]["lock_fixed"], false, "a BPMN pool");
    assert_eq!(run(&mut s, "container.lock", json!({"ids": [pool], "locked": true}))["locked"], true);
}

/// Project rule, as built, census: the list of phases or the lanes selected without the list of lanes leave the frame.
#[test]
fn a_selection_without_the_list_of_lanes_leaves_the_flowchart_frame() {
    let (mut s, c) = a_chart(2);
    let phases: Vec<u32> = std::iter::once(c.s).chain(c.phases.iter().copied()).collect();
    let stay: Vec<u32> = [c.d, c.l].into_iter().chain(c.lanes.iter().copied()).collect();
    goes(&mut s, &[c.s], &phases, &stay, &[], 3);

    let (mut s, c) = a_chart(2);
    let stay: Vec<u32> = [c.d, c.l, c.s].into_iter().chain(c.phases.iter().copied()).collect();
    goes(&mut s, &c.lanes.clone(), &c.lanes, &stay, &[], 2);

    let (mut s, c) = a_chart(1);
    let stay: Vec<u32> = [c.d, c.l, c.s].into_iter().chain(c.phases.iter().copied()).collect();
    goes(&mut s, &c.lanes.clone(), &c.lanes, &stay, &[], 1);
}

/// A project rule that no row reads (census): a list of lanes that holds no lane any more, as after both lanes were deleted, takes no frame along, with or without a
/// container selected beside it.
#[test]
fn an_empty_list_of_lanes_takes_no_frame_along() {
    let (mut s, c) = a_chart(2);
    run(&mut s, "shape.delete", json!({"ids": c.lanes, "page": 1}));
    assert!(on_page(&s, c.l) && members(&mut s, c.l).is_empty() && c.lanes.iter().all(|i| !on_page(&s, *i)), "the fixture");
    let stay: Vec<u32> = [c.d, c.s].into_iter().chain(c.phases.iter().copied()).collect();
    goes(&mut s, &[c.l], &[c.l], &stay, &[], 1);
    let other = box_at(&mut s, 9.0, 2.0);
    let holder = contain(&mut s, &[other]);
    goes(&mut s, &[c.l, holder], &[c.l, holder, other], &stay, &[], 3);
}

/// A flowchart that another program writes (`swimlane_cells::sample`, written to a `.vsdx` and opened): its frame 1, its list of lanes 2 of three lanes, and its list of phases 3
/// of two phases, each part typed by its master, with no row of DiaCraft's. The categories `words` are written on the frame when there are some. → (session, the folder that holds
/// the file, the flowchart)
pub(crate) fn a_flowchart_of_a_file(words: Option<&str>) -> (Session, crate::odg_build::Dir, Chart) {
    let (mut s, dir, _) = crate::swimlane_cells::opened(&crate::swimlane_cells::sample(true));
    if let Some(words) = words.map(str::to_owned) {
        s.edit("test: the frame's categories", move |d| {
            let at = SheetRef::Shape(d.find_shape(Owner::Page(1), 1).unwrap());
            let addr = CellAddr::in_row("User", None, RowKey::name("msvShapeCategories"), "Value");
            let cell = SheetCell::with_formula(&format!("\"{words}\""), Some(Cell::from_text(&words)));
            d.counted_mut(&at).unwrap().set_cell(&addr, cell).unwrap();
            Ok(())
        })
        .unwrap();
    }
    (s, dir, Chart { d: 1, l: 2, lanes: vec![4, 5, 6], s: 3, phases: vec![7, 8] })
}

/// Project rule, census: a BPMN pool's frame stays when its list of lanes goes, both for a pool that DiaCraft made and for one as another program
/// writes it, told by the category `Pool`. The same flowchart with no such category is a flowchart of a file, and goes whole. A container round a list that is no list of lanes stays.
#[test]
fn a_pools_frame_and_a_container_round_another_list_stay_when_their_list_goes() {
    let mut s = blank_session();
    let pool = one(&run(&mut s, "shape.drop", json!({"master": "bpmn.pool", "page": 1, "x": 4.0, "y": 5.0})), "id");
    let first = one(&crate::swimlane::structure(&mut s)["lanes"][0], "id");
    let second = one(&run(&mut s, "swimlane.insert", json!({"lane": first, "where": "after"})), "id");
    let list = one(&crate::swimlane::structure(&mut s), "lane_list");
    goes(&mut s, &[list], &[list, first, second], &[pool], &[], 3);

    let (mut s, _dir, c) = a_flowchart_of_a_file(Some("CFF Container;Pool"));
    list_goes_and_frame_stays(&mut s, &c);

    for words in [None, Some("CFF Container")] {
        let (mut s, _dir, c) = a_flowchart_of_a_file(words);
        goes(&mut s, &[c.l], &c.all(), &[], &[], 8);
    }

    let (mut s, list, items) = a_list_of(&[6.5, 5.5]);
    let outer = contain(&mut s, &[list]);
    let gone: Vec<u32> = std::iter::once(list).chain(items.iter().copied()).collect();
    goes(&mut s, &[list], &gone, &[outer], &[], 3);
}

// ----: a locked shape inside a free lane, the list of lanes or the frame selected -------
//
// V20 (observed, census, F859) and V29 (observed, the frame rider, F890) are the two measured cases. In the vectors D is the frame of a Cross-Functional
// Flowchart, L its list of lanes, A1 and A2 free lanes, S its list of phases and R a rectangle with `LockDelete` 1 in A1. Every other case here is a project rule that no row reads:
// what is built is pinned, and each waits for the census question its comment names.

/// A flowchart of `lanes` free lanes and two phases, with a locked rectangle in the lane `at`. → (session, the flowchart, the rectangle)
fn a_chart_with_a_locked_shape_in_a_lane(lanes: u32, at: usize) -> (Session, Chart, u32) {
    let (mut s, c) = a_chart(lanes);
    let r = drop_in(&mut s, c.lanes[at], 0.4);
    lock_delete(&mut s, &[r]);
    (s, c, r)
}

/// The frame, the list of lanes, the list of phases and the phases of `c`, with `more`: what stays when the lanes go.
fn all_but_the_lanes(c: &Chart, more: &[u32]) -> Vec<u32> {
    [c.d, c.l, c.s].into_iter().chain(c.phases.iter().copied()).chain(more.iter().copied()).collect()
}

/// (observed, census, F859: what goes, what stays, one undo step and the list still selected; owner ruling, 2026-12-03; the words and the ties are
/// ours): the list of free lanes selected alone, with a locked rectangle in one lane: both lanes go, and the frame, the list, the phases and the rectangle stay. The list names no
/// lane. The rectangle was tied to the lane alone, so it is tied to nothing, and no other cell of it is written. A Cut copies the list with all it holds.
#[test]
fn a_list_of_free_lanes_with_a_locked_shape_in_one_loses_the_lanes_and_stays() {
    let (mut s, c, r) = a_chart_with_a_locked_shape_in_a_lane(2, 0);
    let (name_l, name_r) = (shown(&s, c.l), shown(&s, r));
    let was = crate::container_files::all_but_ties(&s, r);
    goes(&mut s, &[c.l], &c.lanes, &all_but_the_lanes(&c, &[r]), &[c.l, r], 4);
    for cmd in BOTH {
        trial(&mut s, cmd, &[c.l], |s, answer| {
            assert_eq!(says(answer), list_words(&name_l, &name_r, done_word(cmd)), "{cmd}");
            assert_eq!(crate::container_files::all_but_ties(s, r), was, "{cmd}: every cell of R but Relationships");
            assert_eq!(ties(doc(s), r), "", "{cmd}: R is in no container");
            assert!(!c.lanes.iter().any(|lane| names(s, c.l, *lane)), "{cmd}: the list names no lane");
        });
    }
}

/// The cases that no row reads (project rules): the second lane, a third lane, two locked rectangles, free rectangles beside them, a shape outside the flowchart
/// selected with the list, and D's own `LockDelete` or a locked phase, which the list does not hold.
#[test]
fn a_list_of_free_lanes_loses_them_whatever_they_hold_beside_the_locked_shape() {
    // The locked rectangle in the second lane.
    let (mut s, c, r) = a_chart_with_a_locked_shape_in_a_lane(2, 1);
    goes(&mut s, &[c.l], &c.lanes, &all_but_the_lanes(&c, &[r]), &[c.l, r], 4);
    // A third free lane goes too.
    let (mut s, c, r) = a_chart_with_a_locked_shape_in_a_lane(3, 0);
    goes(&mut s, &[c.l], &c.lanes, &all_but_the_lanes(&c, &[r]), &[c.l, r], 5);
    // Two locked rectangles in one lane both stay.
    let (mut s, c) = a_chart(2);
    let (r1, r2) = (drop_in(&mut s, c.lanes[0], 0.3), drop_in(&mut s, c.lanes[0], 0.7));
    lock_delete(&mut s, &[r1, r2]);
    goes(&mut s, &[c.l], &c.lanes, &all_but_the_lanes(&c, &[r1, r2]), &[c.l, r1, r2], 5);
    // A free rectangle in each lane goes with its lane.
    let (mut s, c, r) = a_chart_with_a_locked_shape_in_a_lane(2, 0);
    let (x, y) = (drop_in(&mut s, c.lanes[0], 0.75), drop_in(&mut s, c.lanes[1], 0.4));
    let gone: Vec<u32> = c.lanes.iter().copied().chain([x, y]).collect();
    goes(&mut s, &[c.l], &gone, &all_but_the_lanes(&c, &[r]), &[c.l, r], 6);
    // A shape outside the flowchart, selected with the list, goes too.
    let (mut s, c, r) = a_chart_with_a_locked_shape_in_a_lane(2, 0);
    let other = box_at(&mut s, 9.0, 2.0);
    let gone: Vec<u32> = c.lanes.iter().copied().chain([other]).collect();
    goes(&mut s, &[c.l, other], &gone, &all_but_the_lanes(&c, &[r]), &[c.l, r], 5);
    // The frame's own lock, and a locked phase: the list does not hold them, and the frame and the phases stay.
    for phase in [false, true] {
        let (mut s, c, r) = a_chart_with_a_locked_shape_in_a_lane(2, 0);
        let other_lock = if phase { c.phases[0] } else { c.d };
        lock_delete(&mut s, &[other_lock]);
        goes(&mut s, &[c.l], &c.lanes, &all_but_the_lanes(&c, &[r]), &[c.l, r], 4);
    }
}

/// The layer cases (project rules, census): a locked rectangle on a locked layer is no follower, and a lane on one refuses both commands.
#[test]
fn a_locked_shape_on_a_locked_layer_changes_nothing_for_the_list_and_a_lane_on_one_refuses() {
    let (mut s, c, r) = a_chart_with_a_locked_shape_in_a_lane(2, 0);
    freeze(&mut s, r);
    goes(&mut s, &[c.l], &c.lanes, &all_but_the_lanes(&c, &[r]), &[c.l, r], 4);

    let (mut s, c, _) = a_chart_with_a_locked_shape_in_a_lane(2, 0);
    freeze(&mut s, c.lanes[0]);
    for cmd in BOTH {
        let words = refused(&mut s, cmd, json!({"ids": [c.l], "page": 1}));
        assert!(words.contains(&format!("shape {} is on layer", c.lanes[0])) && words.contains("which is locked"), "{cmd}: {words}");
    }
}

/// (observed, the frame rider of census, F890: what goes, what stays, one undo step and nothing selected; owner ruling, 2026-12-03; the words are
/// ours): the frame selected alone goes with the list, both lanes, the list of phases and the phases, and the locked rectangle alone stays, tied to nothing, with no other cell
/// written. The note names the rectangle and holds neither the frame nor the list. A Cut copies the frame with all it holds.
#[test]
fn a_frame_with_a_locked_shape_in_a_free_lane_goes_and_the_shape_alone_stays() {
    let (mut s, c, r) = a_chart_with_a_locked_shape_in_a_lane(2, 0);
    let name_r = shown(&s, r);
    let was = crate::container_files::all_but_ties(&s, r);
    let gone = c.all();
    assert_eq!(gone.len(), 7, "the fixture: D, L, A1, A2, S, S1 and S2");
    goes(&mut s, &[c.d], &gone, &[r], &[r], 8);
    for cmd in BOTH {
        trial(&mut s, cmd, &[c.d], |s, answer| {
            assert_eq!(says(answer), format!("{name_r} is locked against deletion, so it was not {}", done_word(cmd)), "{cmd}");
            assert_eq!(ties(doc(s), r), "", "{cmd}: R is in no container");
            assert_eq!(crate::container_files::all_but_ties(s, r), was, "{cmd}: every cell of R but Relationships");
        });
    }
}

/// The cases that no row reads (project rules): two locked rectangles, free rectangles in the lanes, a third lane, and a shape outside the flowchart selected.
#[test]
fn a_frame_goes_whatever_its_free_lanes_hold_beside_the_locked_shape() {
    let (mut s, c) = a_chart(2);
    let (r1, r2) = (drop_in(&mut s, c.lanes[0], 0.3), drop_in(&mut s, c.lanes[0], 0.7));
    lock_delete(&mut s, &[r1, r2]);
    goes(&mut s, &[c.d], &c.all(), &[r1, r2], &[r1, r2], 9);

    let (mut s, c, r) = a_chart_with_a_locked_shape_in_a_lane(2, 0);
    let (x, y) = (drop_in(&mut s, c.lanes[0], 0.75), drop_in(&mut s, c.lanes[1], 0.4));
    let gone: Vec<u32> = c.all().into_iter().chain([x, y]).collect();
    goes(&mut s, &[c.d], &gone, &[r], &[r], 10);

    let (mut s, c, r) = a_chart_with_a_locked_shape_in_a_lane(3, 0);
    goes(&mut s, &[c.d], &c.all(), &[r], &[r], 9);

    let (mut s, c, r) = a_chart_with_a_locked_shape_in_a_lane(2, 0);
    let other = box_at(&mut s, 9.0, 2.0);
    let gone: Vec<u32> = c.all().into_iter().chain([other]).collect();
    goes(&mut s, &[c.d, other], &gone, &[r], &[r], 9);
}

/// A flowchart of two lanes with a group in the first, as a file holds a group in a lane (the rows of the tie on both sides): → (session, the flowchart, a member of the group,
/// the group)
fn a_chart_with_a_group_in_a_lane() -> (Session, Chart, u32, u32) {
    let (mut s, c) = a_chart(2);
    let (x, y) = (drop_in(&mut s, c.lanes[0], 0.3), drop_in(&mut s, c.lanes[0], 0.7));
    let g = group(&mut s, &[x, y]);
    member_by_ties(&mut s, c.lanes[0], g);
    (s, c, x, g)
}

/// A group with its own `LockDelete` directly in a free lane is a shape like R (project rule, census Q7 (r); it takes the results).
#[test]
fn a_locked_group_in_a_free_lane_stays_as_a_shape_does() {
    let (mut s, c, _, g) = a_chart_with_a_group_in_a_lane();
    lock_delete(&mut s, &[g]);
    goes(&mut s, &[c.l], &c.lanes, &all_but_the_lanes(&c, &[g]), &[c.l, g], 4);
    goes(&mut s, &[c.d], &c.all(), &[g], &[g], 8);
}

/// (project rule, as built; census Q7 (r)): a group that is not locked and holds a locked member goes whole (the owner's ruling on Q37), so the list and the
/// frame take the whole flowchart with it, and nothing is listed or said.
#[test]
fn a_locked_member_of_a_free_group_in_a_lane_goes_with_the_flowchart() {
    let (mut s, c, x, g) = a_chart_with_a_group_in_a_lane();
    lock_delete(&mut s, &[x]);
    let gone: Vec<u32> = c.all().into_iter().chain([g]).collect();
    assert_eq!(gone.len(), 8, "the fixture");
    for named in [c.l, c.d] {
        goes(&mut s, &[named], &gone, &[], &[], 8);
        trial(&mut s, "shape.delete", &[named], |_, answer| assert!(answer.get("says").is_none(), "{answer}"));
    }
}

/// The list and the frame stay whole, both: the answer of each names `held`, the first locked shape that it holds.
fn both_stay_whole(s: &mut Session, c: &Chart, held: u32) {
    stays_whole(s, c.l, held);
    stays_whole(s, c.d, held);
}

/// (project rule, as built; census Q7 (r)): a locked lane beside the free one with the locked rectangle keeps the list selected itself whole, and so do a locked
/// rectangle in each lane and a flowchart of one lane, which keeps its frame whole too (census). The note names the locked lane where there is one, as it is the first
/// locked shape a walk finds. The frame of the others is asked as one (`lockrules_b`).
#[test]
fn a_locked_lane_or_a_locked_shape_in_every_lane_keeps_the_list_selected_alone_whole() {
    let (mut s, c, _) = a_chart_with_a_locked_shape_in_a_lane(2, 0);
    lock_delete(&mut s, &[c.lanes[1]]);
    stays_whole(&mut s, c.l, c.lanes[1]);

    let (mut s, c, _) = a_chart_with_a_locked_shape_in_a_lane(3, 0);
    lock_delete(&mut s, &[c.lanes[2]]);
    stays_whole(&mut s, c.l, c.lanes[2]);

    let (mut s, c) = a_chart(2);
    let (r1, r2) = (drop_in(&mut s, c.lanes[0], 0.4), drop_in(&mut s, c.lanes[1], 0.4));
    lock_delete(&mut s, &[r1, r2]);
    stays_whole(&mut s, c.l, r1);

    let (mut s, c, r) = a_chart_with_a_locked_shape_in_a_lane(1, 0);
    both_stay_whole(&mut s, &c, r);
}

/// (project rule, as built; census Q7 (r)): a locked shape deeper than the lane, one that holds shapes, and a connector of the lane (as a file holds one) keep the
/// list and the frame whole.
#[test]
fn a_locked_shape_deeper_than_the_lane_or_one_that_holds_shapes_or_a_line_keeps_the_list_and_the_frame_whole() {
    // A rectangle in a container that stands in the lane.
    let (mut s, c, r) = a_chart_with_a_locked_shape_in_a_lane(2, 0);
    let holder = contain(&mut s, &[r]);
    assert!(members(&mut s, c.lanes[0]).contains(&holder) && members(&mut s, holder).contains(&r), "the fixture");
    both_stay_whole(&mut s, &c, r);

    // A locked container in the lane that holds a free rectangle.
    let (mut s, c) = a_chart(2);
    let x = drop_in(&mut s, c.lanes[0], 0.4);
    let holder = contain(&mut s, &[x]);
    assert!(members(&mut s, c.lanes[0]).contains(&holder), "the fixture");
    lock_delete(&mut s, &[holder]);
    both_stay_whole(&mut s, &c, holder);

    // A connector that is a member of the lane, as a file holds one.
    let (mut s, c) = a_chart(2);
    let (x0, y0, x1, y1) = boxed(doc(&s), c.lanes[0]);
    let k = line(&mut s, (x0 + (x1 - x0) * 0.3, (y0 + y1) / 2.0), (x0 + (x1 - x0) * 0.6, (y0 + y1) / 2.0));
    member_by_ties(&mut s, c.lanes[0], k);
    lock_delete(&mut s, &[k]);
    both_stay_whole(&mut s, &c, k);
}

/// Makes `member` a member of the container `holder` on both sides of the tie, as a file holds it, and checks that it is one.
pub(crate) fn member_by_ties(s: &mut Session, holder: u32, member: u32) {
    let mut of_holder = crate::swimlane::codes(doc(s), holder);
    let list = of_holder.entry(1).or_default();
    if !list.contains(&member) {
        list.push(member);
    }
    let mut of_member = crate::swimlane::codes(doc(s), member);
    let inside = of_member.entry(4).or_default();
    if !inside.contains(&holder) {
        inside.push(holder);
    }
    put_ties(s, holder, &of_holder);
    put_ties(s, member, &of_member);
    assert!(members(s, holder).contains(&member), "the fixture: {member} is a member of {holder}");
}

/// Project rule, as built; census: a locked connector that is no member of anything does not count. The list and the frame go with the whole
/// flowchart, and the connector stays with two free ends, listed by Delete and by Delete alone.
#[test]
fn a_locked_connector_that_is_no_member_does_not_keep_the_flowchart() {
    let (mut s, c) = a_chart(2);
    let (x, y) = (drop_in(&mut s, c.lanes[0], 0.4), drop_in(&mut s, c.lanes[1], 0.6));
    let k = one(&run(&mut s, "connector.add", json!({"from": {"id": x}, "to": {"id": y}})), "id");
    assert_eq!(ties(doc(&s), k), "", "the fixture: the connector is no member");
    lock_delete(&mut s, &[k]);
    let gone: Vec<u32> = c.all().into_iter().chain([x, y]).collect();
    assert_eq!(gone.len(), 9, "the fixture");
    for named in [c.l, c.d] {
        for cmd in BOTH {
            trial(&mut s, cmd, &[named], |s, answer| {
                assert!(none_on_page(s, &gone) && on_page(s, k), "{cmd}: {answer}");
                assert_eq!(count(cmd, answer), Some(9), "{cmd}: {answer}");
                let want = if cmd == "shape.delete" { vec![u64::from(k)] } else { Vec::new() };
                assert_eq!(locked(answer), want, "{cmd}: {answer}");
                assert!(!doc(s).page(1).unwrap().connects.iter().any(|row| row.from_sheet == k), "{cmd}: both ends are free");
            });
        }
    }
}

/// Project rule, as built; census: the list of lanes of a BPMN pool, made here or told by the category `Pool` of a file, and a container
/// round a list that is no list of lanes keep their list whole, and the container keeps itself. A pool's frame goes (`a_pools_lane_that_holds_a_locked_shape_stays_with_all_it_holds_and_the_other_lanes_go`).
#[test]
fn a_pools_list_and_a_container_round_another_list_stay_whole_for_a_locked_shape_in_an_item() {
    let mut s = blank_session();
    run(&mut s, "shape.drop", json!({"master": "bpmn.pool", "page": 1, "x": 4.0, "y": 5.0}));
    let first = one(&crate::swimlane::structure(&mut s)["lanes"][0], "id");
    run(&mut s, "swimlane.insert", json!({"lane": first, "where": "after"}));
    let r = drop_in(&mut s, first, 0.4);
    lock_delete(&mut s, &[r]);
    let list = one(&crate::swimlane::structure(&mut s), "lane_list");
    stays_whole(&mut s, list, r);

    let (mut s, _dir, c) = a_flowchart_of_a_file(Some("CFF Container;Pool"));
    let r = drop_shape(&mut s, "rectangle", 2.5, 7.5);
    member_by_ties(&mut s, c.lanes[0], r);
    lock_delete(&mut s, &[r]);
    stays_whole(&mut s, c.l, r);

    let (mut s, list, items) = a_list_of(&[6.5, 5.5]);
    let r = box_at(&mut s, 9.0, 2.0);
    member_by_ties(&mut s, items[0], r);
    lock_delete(&mut s, &[r]);
    let outer = contain(&mut s, &[list]);
    stays_whole(&mut s, list, r);
    stays_whole(&mut s, outer, r);
}

/// Project rule, as built; census; the lead's decision, 2026-12-03: Lock Container on the list, or the list or the frame on a locked layer,
/// keeps the list and the frame whole for a locked shape in a free lane. **Lock Container on the frame keeps nothing**: the list selected loses its lanes and stays with the shape
/// (census, F859), and the frame selected goes round the shape (observed, census).
#[test]
fn lock_container_on_the_list_or_a_locked_layer_on_it_or_the_frame_keeps_the_list_and_the_frame_whole() {
    let (mut s, c, r) = a_chart_with_a_locked_shape_in_a_lane(2, 0);
    run(&mut s, "container.lock", json!({"ids": [c.l], "locked": true}));
    both_stay_whole(&mut s, &c, r);
    let (mut s, c, r) = a_chart_with_a_locked_shape_in_a_lane(2, 0);
    lock_part(&mut s, &c, c.d);
    goes(&mut s, &[c.l], &c.lanes, &all_but_the_lanes(&c, &[r]), &[c.l, r], 4);
    goes(&mut s, &[c.d], &c.all(), &[r], &[r], 8);
    // On a locked layer, the shape that is on it is refused when it is named, as any shape is.
    for frame in [false, true] {
        let (mut s, c, r) = a_chart_with_a_locked_shape_in_a_lane(2, 0);
        let (frozen, other) = if frame { (c.d, c.l) } else { (c.l, c.d) };
        freeze(&mut s, frozen);
        stays_whole(&mut s, other, r);
        for cmd in BOTH {
            let words = refused(&mut s, cmd, json!({"ids": [frozen], "page": 1}));
            assert!(words.contains("which is locked"), "{cmd}: {words}");
        }
    }
}

/// Project rule, as built; census: a list of lanes with its own `LockDelete` loses its free lanes and stays with the locked rectangle.
#[test]
fn a_locked_list_of_free_lanes_loses_them_and_stays_with_the_locked_shape() {
    let (mut s, c, r) = a_chart_with_a_locked_shape_in_a_lane(2, 0);
    lock_delete(&mut s, &[c.l]);
    goes(&mut s, &[c.l], &c.lanes, &all_but_the_lanes(&c, &[r]), &[c.l, r], 4);
}

/// Project rule, as built; census: some shapes of the flowchart selected, and not all, are not the measured case. The frame and
/// the list, and the frame and the locked rectangle, change nothing. The list and a lane lose that lane alone. (Select All is a flowchart asked as one,
/// `lockrules_b`.)
#[test]
fn more_than_one_shape_of_the_flowchart_selected_keeps_the_list_and_the_frame() {
    let (mut s, c, r) = a_chart_with_a_locked_shape_in_a_lane(2, 0);
    for ids in [[c.d, c.l], [c.d, r]] {
        for cmd in BOTH {
            let answer = kept(&mut s, cmd, json!({"ids": ids, "page": 1}));
            assert_eq!(count(cmd, &answer), Some(0), "{cmd} {ids:?}: {answer}");
        }
    }
    let stay: Vec<u32> = all_but_the_lanes(&c, &[r]).into_iter().chain([c.lanes[1]]).collect();
    for cmd in BOTH {
        trial(&mut s, cmd, &[c.l, c.lanes[0]], |s, answer| {
            assert!(!on_page(s, c.lanes[0]) && all_on_page(s, &stay), "{cmd}: {answer}");
            assert_eq!(count(cmd, answer), Some(1), "{cmd}: {answer}");
        });
    }
}

/// (project rule, as built; census Q7 (r)): another locked shape that the frame holds keeps the frame whole, a phase, the list of phases or a rectangle of the
/// frame's own; the note names the rectangle in the lane, the first that the walk of the frame's lists finds. The list does not hold any of the others, so the list takes the
/// measured case.
#[test]
fn another_locked_shape_of_the_frame_keeps_the_frame_and_not_the_list() {
    for which in ["S1", "S", "X"] {
        let (mut s, c, r) = a_chart_with_a_locked_shape_in_a_lane(2, 0);
        let extra = match which {
            "S1" => c.phases[0],
            "S" => c.s,
            _ => {
                let x = drop_shape(&mut s, "rectangle", 9.0, 2.0);
                member_by_ties(&mut s, c.d, x);
                x
            }
        };
        lock_delete(&mut s, &[extra]);
        stays_whole(&mut s, c.d, r);
        goes(&mut s, &[c.l], &c.lanes, &all_but_the_lanes(&c, &[r]), &[c.l, r], 4);
    }
}

/// Ties the shape `r` of a flowchart of a file to the list of lanes, to the lane `lane` and to the first phase, each of which names it as a member, as another program writes a
/// shape dropped in a lane (observed ties, census F859 and F890). No other part names it.
pub(crate) fn tie_in_a_file(s: &mut Session, c: &Chart, r: u32, lane: u32) {
    let holders = [c.l, lane, c.phases[0]];
    for part in c.all() {
        let mut ties_of = crate::swimlane::codes(doc(s), part);
        let had = ties_of.clone();
        if let Some(members) = ties_of.get_mut(&1) {
            members.retain(|m| *m != r);
        }
        if holders.contains(&part) {
            ties_of.entry(1).or_default().push(r);
        }
        if ties_of != had {
            put_ties(s, part, &ties_of);
        }
    }
    put_ties(s, r, &std::collections::BTreeMap::from([(4, holders.to_vec())]));
    assert_eq!(crate::swimlane::codes(doc(s), r), std::collections::BTreeMap::from([(4, holders.to_vec())]), "the fixture");
    let named: Vec<u32> = c.all().into_iter().filter(|part| crate::swimlane::codes(doc(s), *part).get(&1).is_some_and(|m| m.contains(&r))).collect();
    let want: Vec<u32> = c.all().into_iter().filter(|part| holders.contains(part)).collect();
    assert_eq!(named, want, "the fixture: the three parts name R");
}

/// A flowchart of a file (`a_flowchart_of_a_file`) with a locked rectangle tied to its list of lanes, its first lane and its first phase ([`tie_in_a_file`]).
/// → (session, the folder, the flowchart, the rectangle)
fn a_file_with_a_locked_shape_tied_three_times() -> (Session, crate::odg_build::Dir, Chart, u32) {
    let (mut s, dir, c) = a_flowchart_of_a_file(None);
    let r = drop_shape(&mut s, "rectangle", 2.5, 7.5);
    tie_in_a_file(&mut s, &c, r, c.lanes[0]);
    lock_delete(&mut s, &[r]);
    (s, dir, c, r)
}

/// Observed for the ties, census F859 and F890; the rest is a project rule: the list of a flowchart of a file selected: the lanes go, and the frame, the list,
/// the phases and the rectangle stay. The rectangle keeps its ties to the list and to the phase, and no tie names a lane.
#[test]
fn the_list_of_a_files_flowchart_loses_its_lanes_round_a_locked_shape() {
    let (mut s, _dir, c, r) = a_file_with_a_locked_shape_tied_three_times();
    let stay = all_but_the_lanes(&c, &[r]);
    goes(&mut s, &[c.l], &c.lanes, &stay, &[c.l, r], 5);
    for cmd in BOTH {
        trial(&mut s, cmd, &[c.l], |s, answer| {
            let of = |s: &Session, id: u32| crate::swimlane::codes(doc(s), id);
            assert_eq!(of(s, r), std::collections::BTreeMap::from([(4, vec![c.l, c.phases[0]])]), "{cmd}: {answer}");
            let of_l = of(s, c.l);
            assert_eq!((of_l.get(&4), of_l.get(&1)), (Some(&vec![c.d]), Some(&vec![r])), "{cmd}: {of_l:?}");
            assert!(of_l.get(&2).is_none_or(Vec::is_empty), "{cmd}: {of_l:?}");
            let of_phase = of(s, c.phases[0]);
            assert_eq!((of_phase.get(&5), of_phase.get(&1)), (Some(&vec![c.s]), Some(&vec![r])), "{cmd}: {of_phase:?}");
        });
    }
    // The list keeps its box and so does the frame: a frame of a file keeps the room it had round its lists, and no row reads a size after the lanes go (census,
    // `unknown`). Pinned the frame grown by the 0.25 in that a container with no margin of its own has by default, at the right and at the bottom; takes it
    // out: that margin is not the file's.
    let (list_box, frame_box) = (boxed(doc(&s), c.l), boxed(doc(&s), c.d));
    run(&mut s, "shape.delete", json!({"ids": [c.l], "page": 1}));
    assert_box("the list", boxed(doc(&s), c.l), list_box);
    assert_box("the frame", boxed(doc(&s), c.d), frame_box);
    // A second Delete with the list still selected: it holds R still, so it stays whole.
    stays_whole(&mut s, c.l, r);
}

/// The frame of a flowchart of a file does the same when one free lane is deleted by itself, with no locked shape anywhere (no row reads a size, census): the lanes
/// close the gap and the frame keeps the room it had round the lists, none at the right and below them in this file. Pinned the frame grown by 0.25 in at both, which was
/// the default margin of a container, added by the refit before the structure was laid out.
#[test]
fn a_free_lane_of_a_files_flowchart_deleted_by_itself_leaves_the_frame_the_room_it_had() {
    let (mut s, _dir, c) = a_flowchart_of_a_file(None);
    let frame_box = boxed(doc(&s), c.d);
    run(&mut s, "shape.delete", json!({"ids": [c.lanes[1]], "page": 1}));
    let list_box = boxed(doc(&s), c.l);
    assert_box("the frame", boxed(doc(&s), c.d), (frame_box.0, list_box.1, frame_box.2, frame_box.3));
    assert!(list_box.1 > frame_box.1 + 0.5, "the fixture: the lanes closed the gap, so the frame's bottom came up: {list_box:?} {frame_box:?}");
}

/// Observed for the ties, census F859 and F890; the rest is a project rule: the frame of a flowchart of a file selected: all goes but the rectangle, which is
/// tied to nothing. The first lane selected (observed, census F864) goes, and the rectangle keeps its ties to the list and to the phase.
#[test]
fn the_frame_of_a_files_flowchart_goes_round_a_locked_shape_and_so_does_a_lane() {
    let (mut s, _dir, c, r) = a_file_with_a_locked_shape_tied_three_times();
    let gone = c.all();
    assert_eq!(gone.len(), 8, "the fixture");
    goes(&mut s, &[c.d], &gone, &[r], &[r], 9);
    trial(&mut s, "shape.delete", &[c.d], |s, _| assert_eq!(ties(doc(s), r), "", "R is in no container"));
    let stay: Vec<u32> = [c.d, c.l, c.s, c.lanes[1], c.lanes[2], r].into_iter().chain(c.phases.iter().copied()).collect();
    goes(&mut s, &[c.lanes[0]], &[c.lanes[0]], &stay, &[r], 2);
    trial(&mut s, "shape.delete", &[c.lanes[0]], |s, _| {
        assert_eq!(crate::swimlane::codes(doc(s), r), std::collections::BTreeMap::from([(4, vec![c.l, c.phases[0]])]));
    });
}

/// The last case (project rule, census Q7 (r)): a second locked rectangle that stands in a phase and in no lane keeps the frame whole.
#[test]
fn a_locked_shape_of_a_phase_alone_keeps_a_files_frame_whole() {
    let (mut s, _dir, c, r) = a_file_with_a_locked_shape_tied_three_times();
    let other = drop_shape(&mut s, "rectangle", 5.5, 8.25);
    for part in c.all() {
        let mut ties_of = crate::swimlane::codes(doc(&s), part);
        if let Some(members) = ties_of.get_mut(&1)
            && members.contains(&other)
        {
            members.retain(|m| *m != other);
            put_ties(&mut s, part, &ties_of);
        }
    }
    put_ties(&mut s, other, &std::collections::BTreeMap::new());
    member_by_ties(&mut s, c.phases[0], other);
    lock_delete(&mut s, &[other]);
    stays_whole(&mut s, c.d, r);
}

// ----: a flowchart's list of lanes with its own `LockDelete` keeps what its locked lanes hold --------------------------

/// Observed, census, F824: what goes, what stays, one undo step and the list still selected; the answers are ours: the list of lanes with its own
/// `LockDelete`, with a free lane A and a locked lane B that holds a free rectangle each, selected itself: A and its rectangle go, and the list, B, B's rectangle, the frame and the
/// phases stay, the rectangle keeping its ties. A locked shape beside the free one in B stays too (project rule).
#[test]
fn a_locked_list_of_lanes_keeps_what_its_locked_lane_holds() {
    let (mut s, c) = a_chart(2);
    let (a, b) = (c.lanes[0], c.lanes[1]);
    let (x, y) = (drop_in(&mut s, a, 0.4), drop_in(&mut s, b, 0.4));
    lock_delete(&mut s, &[b, c.l]);
    let was = ties(doc(&s), y);
    let stay = all_but_the_lanes(&c, &[b, y]);
    goes(&mut s, &[c.l], &[a, x], &stay, &[c.l, b], 5);
    for cmd in BOTH {
        trial(&mut s, cmd, &[c.l], |s, answer| assert_eq!(ties(doc(s), y), was, "{cmd}: {answer}"));
    }
    let z = drop_in(&mut s, b, 0.75);
    lock_delete(&mut s, &[z]);
    let stay = all_but_the_lanes(&c, &[b, y, z]);
    goes(&mut s, &[c.l], &[a, x], &stay, &[c.l, b], 6);
}

/// On the flowchart of a file, whose rectangles are tied to the list, their lane and the first phase: the free lanes and the rectangle of the first go, and the
/// rectangle of the locked lane stays with its three ties.
#[test]
fn a_locked_list_of_a_files_flowchart_keeps_what_its_locked_lane_holds() {
    let (mut s, _dir, c) = a_flowchart_of_a_file(None);
    let (x, y) = (drop_shape(&mut s, "rectangle", 2.5, 7.5), drop_shape(&mut s, "rectangle", 2.5, 6.5));
    let (a, b) = (c.lanes[0], c.lanes[1]);
    tie_in_a_file(&mut s, &c, x, a);
    tie_in_a_file(&mut s, &c, y, b);
    lock_delete(&mut s, &[b, c.l]);
    let was = std::collections::BTreeMap::from([(4, vec![c.l, b, c.phases[0]])]);
    assert_eq!(crate::swimlane::codes(doc(&s), y), was, "the fixture");
    let stay = [c.d, c.l, b, c.s, y].into_iter().chain(c.phases.iter().copied()).collect::<Vec<u32>>();
    goes(&mut s, &[c.l], &[a, c.lanes[2], x], &stay, &[c.l, b], 6);
    for cmd in BOTH {
        trial(&mut s, cmd, &[c.l], |s, answer| assert_eq!(crate::swimlane::codes(doc(s), y), was, "{cmd}: {answer}"));
    }
}

/// The project rules, as built and not changed: an ordinary container with its own `LockDelete` that holds a locked container with a free shape in it loses the shape
/// (census), a frame selected whose list has its own lock loses what its locked lane holds (census), and so does the list selected with a lane (census).
#[test]
fn what_a_kept_list_does_not_reach_still_loses_the_free_shape_in_a_locked_holder() {
    let mut s = blank_session();
    let x = box_at(&mut s, 3.0, 4.0);
    let inner = contain(&mut s, &[x]);
    let outer = contain(&mut s, &[inner]);
    lock_delete(&mut s, &[inner, outer]);
    goes(&mut s, &[outer], &[x], &[outer, inner], &[outer, inner], 3);

    let (mut s, c) = a_chart(2);
    let (a, b) = (c.lanes[0], c.lanes[1]);
    let y = drop_in(&mut s, b, 0.4);
    lock_delete(&mut s, &[b, c.l]);
    let gone: Vec<u32> = [c.d, c.s, a, y].into_iter().chain(c.phases.iter().copied()).collect();
    goes(&mut s, &[c.d], &gone, &[c.l, b], &[c.l, b], 8);

    let gone = [a, y];
    goes(&mut s, &[c.l, a], &gone, &all_but_the_lanes(&c, &[b]), &[c.l, b], 4);
}

/// Project rule, the lead's decision, 2026-12-03: census: the frame on a locked layer keeps what a list with its own lock
/// did before, and both commands are refused in its words. Lock Container on the frame keeps nothing: the locked lane of a list with its own lock keeps the free rectangle it holds
/// (census, F824).
#[test]
fn a_locked_layer_on_the_frame_keeps_a_locked_list_as_before_and_its_lock_container_keeps_nothing() {
    let build = || {
        let (mut s, c) = a_chart(2);
        let (a, b) = (c.lanes[0], c.lanes[1]);
        let (x, y) = (drop_in(&mut s, a, 0.4), drop_in(&mut s, b, 0.4));
        lock_delete(&mut s, &[b, c.l]);
        (s, c, [a, x, y])
    };
    let (mut s, c, [a, x, y]) = build();
    lock_part(&mut s, &c, c.d);
    goes(&mut s, &[c.l], &[a, x], &all_but_the_lanes(&c, &[c.lanes[1], y]), &[c.l, c.lanes[1]], 5);

    let (mut s, c, _) = build();
    freeze(&mut s, c.d);
    for cmd in BOTH {
        let words = refused(&mut s, cmd, json!({"ids": [c.l], "page": 1}));
        assert!(words.contains(&format!("shape {} is on layer", c.d)) && words.contains("which is locked"), "{cmd}: {words}");
    }
}

/// Observed, census, F823 and F825: in a flowchart of a file a free rectangle of the locked lane stays with its three ties, and a rectangle that lies over
/// both lanes, tied to the free one, goes with it.
#[test]
fn a_locked_lane_of_a_files_flowchart_keeps_its_rectangle_with_its_three_ties() {
    let (mut s, _dir, c) = a_flowchart_of_a_file(None);
    let (a, b) = (c.lanes[0], c.lanes[1]);
    let y = drop_shape(&mut s, "rectangle", 2.5, 6.5);
    let over = drop_shape(&mut s, "rectangle", 5.5, 7.1);
    tie_in_a_file(&mut s, &c, y, b);
    tie_in_a_file(&mut s, &c, over, a);
    lock_delete(&mut s, &[b]);
    for cmd in BOTH {
        trial(&mut s, cmd, &[c.l], |s, answer| {
            assert!(none_on_page(s, &[a, over, c.lanes[2]]) && all_on_page(s, &[c.l, b, y]), "{cmd}: {answer}");
            let ties_of_y = std::collections::BTreeMap::from([(4, vec![c.l, b, c.phases[0]])]);
            assert_eq!(crate::swimlane::codes(doc(s), y), ties_of_y, "{cmd}");
        });
    }
}

// ----: a frame goes round a locked lane that holds shapes, and the lane keeps all it holds --------

/// A flowchart of two lanes: a free rectangle X in the lane A, a free rectangle Y and a locked one K in the lane B, which is locked. → (session, the flowchart, X, Y, K)
fn a_chart_with_a_locked_lane_of_shapes() -> (Session, Chart, u32, u32, u32) {
    let (mut s, c) = a_chart(2);
    let x = drop_in(&mut s, c.lanes[0], 0.4);
    let (y, k) = (drop_in(&mut s, c.lanes[1], 0.4), drop_in(&mut s, c.lanes[1], 0.75));
    lock_delete(&mut s, &[c.lanes[1], k]);
    (s, c, x, y, k)
}

/// The shape `lane` names `held` as its members, and no list and no frame.
fn holds_only(s: &Session, lane: u32, held: &[u32]) {
    let of_lane = crate::swimlane::codes(doc(s), lane);
    assert_eq!(of_lane.get(&1).map(Vec::as_slice), Some(held), "{of_lane:?}");
    assert!([4, 5].iter().all(|code| of_lane.get(code).is_none_or(Vec::is_empty)), "in no list and no frame: {of_lane:?}");
}

/// (observed, census, F880: what goes, what stays, the ties of the rectangles that stay, one undo step and nothing selected; owner ruling, 2026-12-03; the words are ours):
/// the frame selected alone goes with the list of lanes, the free lane and its rectangle, the list of phases and the phases, and the locked lane stays
/// with both its rectangles. The note names the lane alone. A Cut copies the frame with all it holds.
#[test]
fn a_frame_goes_round_a_locked_lane_which_keeps_the_shapes_it_holds() {
    let (mut s, c, x, y, k) = a_chart_with_a_locked_lane_of_shapes();
    let b = c.lanes[1];
    let name_b = shown(&s, b);
    let was = [b, y, k].map(|id| crate::container_files::all_but_ties(&s, id));
    let gone: Vec<u32> = c.all().into_iter().filter(|i| *i != b).chain([x]).collect();
    assert_eq!(gone.len(), 7, "the fixture: D, L, A, X, S, S1 and S2");
    goes(&mut s, &[c.d], &gone, &[b, y, k], &[b], 10);
    for cmd in BOTH {
        trial(&mut s, cmd, &[c.d], |s, answer| {
            assert_eq!(says(answer), format!("{name_b} is locked against deletion, so it was not {}", done_word(cmd)), "{cmd}");
            assert_eq!([b, y, k].map(|id| crate::container_files::all_but_ties(s, id)), was, "{cmd}: no other cell of what stays is written");
            for shape in [y, k] {
                assert_eq!(crate::swimlane::codes(doc(s), shape), std::collections::BTreeMap::from([(4, vec![b])]), "{cmd}");
            }
            holds_only(s, b, &[y, k]);
        });
    }
}

/// On the flowchart of a file (observed for the ties, census F880; the rest is a project rule): the list of lanes names the shapes beside its lanes, and the list
/// of phases holds them through the first phase. The locked lane decides them, and each then names the lane alone.
#[test]
fn a_files_frame_goes_round_a_locked_lane_which_keeps_the_shapes_it_holds() {
    let (mut s, _dir, c) = a_flowchart_of_a_file(None);
    let (a, b) = (c.lanes[0], c.lanes[1]);
    let x = drop_shape(&mut s, "rectangle", 2.5, 7.5);
    let (y, k) = (drop_shape(&mut s, "rectangle", 2.0, 6.5), drop_shape(&mut s, "rectangle", 5.0, 6.5));
    tie_in_a_file(&mut s, &c, x, a);
    tie_in_a_file(&mut s, &c, y, b);
    tie_in_a_file(&mut s, &c, k, b);
    lock_delete(&mut s, &[b, k]);
    let gone: Vec<u32> = c.all().into_iter().filter(|i| *i != b).chain([x]).collect();
    assert_eq!(gone.len(), 8, "the fixture");
    goes(&mut s, &[c.d], &gone, &[b, y, k], &[b], 11);
    for cmd in BOTH {
        trial(&mut s, cmd, &[c.d], |s, _| {
            for shape in [y, k] {
                assert_eq!(crate::swimlane::codes(doc(s), shape), std::collections::BTreeMap::from([(4, vec![b])]), "{cmd}");
            }
            holds_only(s, b, &[y, k]);
        });
    }
}

/// The cases that no row reads and the conditions do not ask (project rules): two free rectangles, two locked lanes, a locked lane with no shape beside one with a
/// shape, and a locked phase beside them (census).
#[test]
fn a_frame_goes_round_each_locked_lane_and_what_it_holds() {
    let (mut s, c) = a_chart(2);
    let b = c.lanes[1];
    let (y1, y2) = (drop_in(&mut s, b, 0.4), drop_in(&mut s, b, 0.75));
    lock_delete(&mut s, &[b]);
    let gone: Vec<u32> = c.all().into_iter().filter(|i| *i != b).collect();
    goes(&mut s, &[c.d], &gone, &[b, y1, y2], &[b], 9);

    let (mut s, c) = a_chart(3);
    let (b1, b2) = (c.lanes[1], c.lanes[2]);
    let (y1, y2) = (drop_in(&mut s, b1, 0.4), drop_in(&mut s, b2, 0.4));
    lock_delete(&mut s, &[b1, b2]);
    let gone: Vec<u32> = c.all().into_iter().filter(|i| *i != b1 && *i != b2).collect();
    goes(&mut s, &[c.d], &gone, &[b1, y1, b2, y2], &[b1, b2], 10);

    let (mut s, c) = a_chart(3);
    let (b1, b2) = (c.lanes[1], c.lanes[2]);
    let y = drop_in(&mut s, b2, 0.4);
    lock_delete(&mut s, &[b1, b2]);
    let gone: Vec<u32> = c.all().into_iter().filter(|i| *i != b1 && *i != b2).collect();
    goes(&mut s, &[c.d], &gone, &[b1, b2, y], &[b1, b2], 9);

    let (mut s, c, x, y, k) = a_chart_with_a_locked_lane_of_shapes();
    let (b, s1) = (c.lanes[1], c.phases[0]);
    lock_delete(&mut s, &[s1]);
    let gone: Vec<u32> = c.all().into_iter().filter(|i| *i != b && *i != s1).chain([x]).collect();
    goes(&mut s, &[c.d], &gone, &[b, y, k, s1], &[b, s1], 10);
}

/// A locked lane keeps whatever it holds when the frame alone is asked (observed for a free container, census, and Lock Container on the frame, case 12): a locked
/// container round a free rectangle too (project rule), and a locked rectangle in the free lane stays beside it (case 8). The own cases are in `lockrules_b`.
#[test]
fn a_locked_lane_keeps_a_locked_container_and_a_locked_rectangle_of_the_free_lane_stays_beside_it() {
    // A locked container in B that holds a free rectangle.
    let (mut s, c) = a_chart(2);
    let b = c.lanes[1];
    let x = drop_in(&mut s, b, 0.4);
    let holder = contain(&mut s, &[x]);
    lock_delete(&mut s, &[b, holder]);
    let gone: Vec<u32> = c.all().into_iter().filter(|i| *i != b).collect();
    goes(&mut s, &[c.d], &gone, &[b, holder, x], &[b], 9);
    // Lock Container on the frame, with the locked lane's free and locked rectangles.
    let (mut s, c, x, y, k) = a_chart_with_a_locked_lane_of_shapes();
    lock_part(&mut s, &c, c.d);
    let b = c.lanes[1];
    let gone: Vec<u32> = c.all().into_iter().filter(|i| *i != b).chain([x]).collect();
    goes(&mut s, &[c.d], &gone, &[b, y, k], &[b], 10);
    // A locked rectangle in the free lane as well.
    let (mut s, c, x, y, k) = a_chart_with_a_locked_lane_of_shapes();
    lock_delete(&mut s, &[x]);
    let b = c.lanes[1];
    let gone: Vec<u32> = c.all().into_iter().filter(|i| *i != b).collect();
    goes(&mut s, &[c.d], &gone, &[b, x, y, k], &[b, x], 10);
}

/// The frame stays whole in the case of a locked lane that no row reads: a line that is the lane's member (census). A BPMN pool goes
/// (`a_pools_frame_goes_and_its_locked_lane_stays_with_the_rectangle_in_it`).
#[test]
fn a_locked_lane_that_holds_a_line_keeps_the_frame_whole() {
    // A line that is a member of B, as a file holds one.
    let (mut s, c) = a_chart(2);
    let b = c.lanes[1];
    let (x0, y0, x1, y1) = boxed(doc(&s), b);
    let wire = line(&mut s, (x0 + (x1 - x0) * 0.3, (y0 + y1) / 2.0), (x0 + (x1 - x0) * 0.6, (y0 + y1) / 2.0));
    member_by_ties(&mut s, b, wire);
    lock_delete(&mut s, &[b]);
    stays_whole(&mut s, c.d, b);
}

/// Project rule: the frame on a locked layer is refused in the words of the layer, as before (census Q7 (s)).
#[test]
fn a_frame_on_a_locked_layer_round_a_locked_lane_with_shapes_is_refused_as_before() {
    let (mut s, c, ..) = a_chart_with_a_locked_lane_of_shapes();
    freeze(&mut s, c.d);
    for cmd in BOTH {
        let words = refused(&mut s, cmd, json!({"ids": [c.d], "page": 1}));
        assert!(words.contains(&format!("shape {} is on layer", c.d)) && words.contains("which is locked"), "{cmd}: {words}");
    }
}

/// Project rule; census and F823: a list with its own `LockDelete` under the frame loses the free shape of the locked lane, the
/// frame and the list selected keep the list's rule, and the list selected and not the frame keeps the locked lane with all it holds. (Select All: the first case.
#[test]
fn the_frame_with_a_locked_list_or_with_other_shapes_selected_keeps_what_was_built() {
    let (mut s, c, x, y, k) = a_chart_with_a_locked_lane_of_shapes();
    let (a, b) = (c.lanes[0], c.lanes[1]);
    lock_delete(&mut s, &[c.l]);
    let gone: Vec<u32> = [c.d, c.s, a, x, y].into_iter().chain(c.phases.iter().copied()).collect();
    goes(&mut s, &[c.d], &gone, &[c.l, b, k], &[c.l, b, k], 10);

    let (mut s, c, x, y, k) = a_chart_with_a_locked_lane_of_shapes();
    let (a, b) = (c.lanes[0], c.lanes[1]);
    let kept: Vec<u32> = [c.d, c.l, b, y, k, c.s].into_iter().chain(c.phases.iter().copied()).collect();
    goes(&mut s, &[c.d, c.l], &[a, x], &kept, &[c.d, c.l, b], 10);
    goes(&mut s, &[c.l], &[a, x], &kept, &[c.l, b], 6);
}

// ----: Select All of a flowchart with a locked lane takes everything but the lane --------------------

/// Observed, census F881: what goes, what stays, one undo step and the lane selected alone; the words are ours: every shape of a flowchart alone on its page
/// selected, with an empty locked lane: everything goes but that lane. The note names it and neither the frame nor the list. A Cut copies all.
#[test]
fn select_all_of_a_flowchart_takes_everything_but_its_locked_lane() {
    let (mut s, c) = a_chart(2);
    let b = c.lanes[1];
    lock_delete(&mut s, &[b]);
    let (all, name_b) = (c.all(), shown(&s, b));
    let gone: Vec<u32> = all.iter().copied().filter(|i| *i != b).collect();
    assert_eq!(gone.len(), 6, "the fixture: D, L, A, S, S1 and S2");
    goes(&mut s, &all, &gone, &[b], &[b], 7);
    for cmd in BOTH {
        trial(&mut s, cmd, &all, |s, answer| {
            assert_eq!(says(answer), format!("{name_b} is locked against deletion, so it was not {}", done_word(cmd)), "{cmd}");
            assert_eq!(ties(doc(s), b), "", "{cmd}: B is in no list and no frame");
        });
    }
}

/// On the flowchart of a file, whose list of lanes names only its lanes while they are empty.
#[test]
fn select_all_of_a_files_flowchart_takes_everything_but_its_locked_lane() {
    let (mut s, _dir, c) = a_flowchart_of_a_file(None);
    let b = c.lanes[1];
    lock_delete(&mut s, &[b]);
    let all = c.all();
    let gone: Vec<u32> = all.iter().copied().filter(|i| *i != b).collect();
    assert_eq!(gone.len(), 7, "the fixture");
    goes(&mut s, &all, &gone, &[b], &[b], 8);
}

/// A delete and then a cut of `named`: `gone` goes, `stay` stays, each in one undo step.
pub(crate) fn keeps_the_frame_and_the_list(s: &mut Session, named: &[u32], gone: &[u32], stay: &[u32]) {
    for cmd in BOTH {
        trial(s, cmd, named, |s, answer| {
            assert!(none_on_page(s, gone) && all_on_page(s, stay), "{cmd}: {answer}");
            assert_eq!(count(cmd, answer), Some(gone.len() as u64), "{cmd}: {answer}");
        });
    }
}

/// The measured case asks that neither list of the flowchart is locked, that the list of lanes keeps nothing of what it holds, that a lane is free, and that nothing of the flowchart
/// is left out of the selection (census): what was built stays. Lock Container on the frame changes nothing
/// (census, `lockrules_b`).
#[test]
fn select_all_of_a_flowchart_with_a_lock_on_the_list_or_no_free_lane_keeps_what_was_built() {
    // Lock Container on the list refuses neither the Delete nor the Cut, and both keep the frame, the list and the locked lane.
    let (mut s, c) = a_chart(2);
    let (a, b) = (c.lanes[0], c.lanes[1]);
    lock_delete(&mut s, &[b]);
    run(&mut s, "container.lock", json!({"ids": [c.l], "locked": true}));
    let gone: Vec<u32> = [c.s, a].into_iter().chain(c.phases.iter().copied()).collect();
    keeps_the_frame_and_the_list(&mut s, &c.all(), &gone, &[c.d, c.l, b]);
    // The list with its own lock: the frame goes, the list stays with its locked lane.
    let (mut s, c) = a_chart(2);
    let (a, b) = (c.lanes[0], c.lanes[1]);
    lock_delete(&mut s, &[c.l, b]);
    let gone: Vec<u32> = [c.d, c.s, a].into_iter().chain(c.phases.iter().copied()).collect();
    keeps_the_frame_and_the_list(&mut s, &c.all(), &gone, &[c.l, b]);
    // Every lane locked.
    let (mut s, c) = a_chart(2);
    lock_delete(&mut s, &c.lanes);
    let gone: Vec<u32> = [c.s].into_iter().chain(c.phases.iter().copied()).collect();
    keeps_the_frame_and_the_list(&mut s, &c.all(), &gone, &[c.d, c.l, c.lanes[0], c.lanes[1]]);
}

// ----: Select All of a flowchart with a locked lane and free shapes in its lanes takes them all but the lane (point 4 of "Select All of the
// flowchart") ----------------------------------------------------------------------------------------------------------------------------------------------------------------

/// A flowchart of two lanes, the second (B) locked, with a free rectangle in each lane. → (session, the flowchart, X in A, Y in B, every shape of the page)
fn a_chart_with_free_shapes_in_its_lanes() -> (Session, Chart, u32, u32, Vec<u32>) {
    let (mut s, c) = a_chart(2);
    let (x, y) = (drop_in(&mut s, c.lanes[0], 0.4), drop_in(&mut s, c.lanes[1], 0.4));
    lock_delete(&mut s, &[c.lanes[1]]);
    let all = c.all().into_iter().chain([x, y]).collect();
    (s, c, x, y, all)
}

/// Observed, census, F926: what goes, what stays, one undo step and the lane selected alone; the words are ours: everything goes but the locked lane, the
/// free rectangle inside it too, as Select All selected it. The note names the lane alone, and no cell of it is written but its ties. A Cut copies all.
#[test]
fn select_all_takes_the_free_shapes_of_the_lanes_and_leaves_the_locked_lane() {
    let (mut s, c, _, y, all) = a_chart_with_free_shapes_in_its_lanes();
    let b = c.lanes[1];
    let name_b = shown(&s, b);
    let was = crate::container_files::all_but_ties(&s, b);
    let gone: Vec<u32> = all.iter().copied().filter(|i| *i != b).collect();
    assert!(gone.len() == 8 && gone.contains(&y), "the fixture");
    goes(&mut s, &all, &gone, &[b], &[b], 9);
    for cmd in BOTH {
        trial(&mut s, cmd, &all, |s, answer| {
            assert_eq!(says(answer), format!("{name_b} is locked against deletion, so it was not {}", done_word(cmd)), "{cmd}");
            // The empty list of members stays and says that B is a container, as after any delete of what a container holds; it names nothing.
            assert_eq!(ties(doc(s), b), "SUM(DEPENDSON(1))", "{cmd}: B names nothing that went");
            assert_eq!(crate::container_files::all_but_ties(s, b), was, "{cmd}: no other cell of B is written");
        });
    }
}

/// On the flowchart of a file, whose list of lanes and first phase name each rectangle beside its lane (observed ties, census F926).
#[test]
fn select_all_takes_the_free_shapes_of_a_files_lanes_too() {
    let (mut s, _dir, c) = a_flowchart_of_a_file(None);
    let b = c.lanes[1];
    let (x, y) = (drop_shape(&mut s, "rectangle", 2.5, 7.5), drop_shape(&mut s, "rectangle", 2.5, 6.5));
    tie_in_a_file(&mut s, &c, x, c.lanes[0]);
    tie_in_a_file(&mut s, &c, y, b);
    lock_delete(&mut s, &[b]);
    let all: Vec<u32> = c.all().into_iter().chain([x, y]).collect();
    let gone: Vec<u32> = all.iter().copied().filter(|i| *i != b).collect();
    assert_eq!(gone.len(), 9, "the fixture");
    goes(&mut s, &all, &gone, &[b], &[b], 10);
}

/// The cases that no row reads and the rule does not ask (project rules): two free rectangles in the free lane and none in the locked one, and one in the locked lane
/// alone.
#[test]
fn select_all_takes_the_free_shapes_of_whichever_lane_holds_them() {
    let (mut s, c) = a_chart(2);
    let (a, b) = (c.lanes[0], c.lanes[1]);
    let (x1, x2) = (drop_in(&mut s, a, 0.3), drop_in(&mut s, a, 0.7));
    lock_delete(&mut s, &[b]);
    let all: Vec<u32> = c.all().into_iter().chain([x1, x2]).collect();
    let gone: Vec<u32> = all.iter().copied().filter(|i| *i != b).collect();
    goes(&mut s, &all, &gone, &[b], &[b], 9);

    let (mut s, c) = a_chart(2);
    let b = c.lanes[1];
    let y = drop_in(&mut s, b, 0.4);
    lock_delete(&mut s, &[b]);
    let all: Vec<u32> = c.all().into_iter().chain([y]).collect();
    let gone: Vec<u32> = all.iter().copied().filter(|i| *i != b).collect();
    goes(&mut s, &all, &gone, &[b], &[b], 8);
}

/// (project rule, census Q7 (t)): a container in the free lane that holds a rectangle, and a connector that is a member of a lane (as a file holds one),
/// keep the frame, the list and the locked lane.
#[test]
fn select_all_with_a_container_or_a_line_in_a_lane_keeps_the_frame_and_the_list() {
    let (mut s, c) = a_chart(2);
    let (a, b) = (c.lanes[0], c.lanes[1]);
    let w = drop_in(&mut s, a, 0.4);
    let holder = contain(&mut s, &[w]);
    assert!(members(&mut s, a).contains(&holder), "the fixture");
    lock_delete(&mut s, &[b]);
    let all: Vec<u32> = c.all().into_iter().chain([holder, w]).collect();
    let gone: Vec<u32> = [a, holder, w, c.s].into_iter().chain(c.phases.iter().copied()).collect();
    keeps_the_frame_and_the_list(&mut s, &all, &gone, &[c.d, c.l, b]);

    let (mut s, c) = a_chart(2);
    let (a, b) = (c.lanes[0], c.lanes[1]);
    let (x0, y0, x1, y1) = boxed(doc(&s), a);
    let wire = line(&mut s, (x0 + (x1 - x0) * 0.3, (y0 + y1) / 2.0), (x0 + (x1 - x0) * 0.6, (y0 + y1) / 2.0));
    member_by_ties(&mut s, a, wire);
    lock_delete(&mut s, &[b]);
    let all: Vec<u32> = c.all().into_iter().chain([wire]).collect();
    let gone: Vec<u32> = [a, wire, c.s].into_iter().chain(c.phases.iter().copied()).collect();
    keeps_the_frame_and_the_list(&mut s, &all, &gone, &[c.d, c.l, b]);
}

// ----: a flowchart's frame goes when every lane is locked and empty, and the lanes stay ---------------

/// On the flowchart of a file with its three lanes locked (observed for the frame, census F885 and F886; the file's flowchart is a project rule): the frame, the list,
/// the list of phases and the phases go, the lanes stay, tied to nothing, and the note names them.
#[test]
fn a_files_frame_with_every_lane_locked_goes_and_the_lanes_stay() {
    let (mut s, _dir, c) = a_flowchart_of_a_file(None);
    lock_delete(&mut s, &c.lanes);
    let gone: Vec<u32> = c.all().into_iter().filter(|i| !c.lanes.contains(i)).collect();
    assert_eq!(gone.len(), 5, "the fixture");
    goes(&mut s, &[c.d], &gone, &c.lanes, &c.lanes, 8);
    for cmd in BOTH {
        trial(&mut s, cmd, &[c.d], |s, answer| {
            assert!(says(answer).contains("locked against deletion"), "{cmd}: {answer}");
            for lane in &c.lanes {
                assert_eq!(ties(doc(s), *lane), "", "{cmd}: lane {lane} is in no list");
            }
        });
    }
}

/// (project rule, census Q7 (y) 1): every lane locked and a locked phase keeps the frame whole, and so does Lock Container on the list
/// of lanes. On the frame it changes nothing (case 12), the list selected itself keeps its own rule (census): nothing goes. (A rectangle in a lane is read,
/// cases 6 and 7, `lockrules_b`.)
#[test]
fn a_frame_with_every_lane_locked_and_a_locked_phase_or_a_lock_on_the_list_stays_whole() {
    let (mut s, c) = a_chart(2);
    lock_delete(&mut s, &c.lanes);
    lock_delete(&mut s, &[c.phases[0]]);
    stays_whole(&mut s, c.d, c.lanes[0]);
    for frame in [true, false] {
        let (mut s, c) = a_chart(2);
        lock_delete(&mut s, &c.lanes);
        let which = if frame { c.d } else { c.l };
        lock_part(&mut s, &c, which);
        if frame {
            let gone: Vec<u32> = c.all().into_iter().filter(|i| !c.lanes.contains(i)).collect();
            goes(&mut s, &[c.d], &gone, &c.lanes, &c.lanes, 7);
        } else {
            stays_whole(&mut s, c.d, c.lanes[0]);
        }
    }
    let (mut s, c) = a_chart(2);
    lock_delete(&mut s, &c.lanes);
    stays_whole(&mut s, c.l, c.lanes[0]);
}

/// The rule with every lane locked (project rule, as built; census): a list with its own `LockDelete` stays with its lanes while the frame goes.
#[test]
fn a_frame_whose_locked_list_holds_only_locked_lanes_goes_as_before() {
    let (mut s, c) = a_chart(2);
    lock_delete(&mut s, &c.lanes);
    lock_delete(&mut s, &[c.l]);
    let gone: Vec<u32> = [c.d, c.s].into_iter().chain(c.phases.iter().copied()).collect();
    goes(&mut s, &[c.d], &gone, &[c.l, c.lanes[0], c.lanes[1]], &[c.l, c.lanes[0], c.lanes[1]], 7);
}

// ----: Select All of a flowchart with a locked shape in its locked lane keeps the lane and that shape (points 3 and 4 of "Select All of the
// flowchart"; the first case) -------------------------------------------------------------------------------------------------------------------------------------------------

/// The first case (observed for the Delete key, census the second drawing, F927; the Cut and the words are ours): Select All with a free rectangle in each lane
/// and a locked one K in the locked lane: everything goes but the lane and K, both selected, K still the lane's member and naming it alone. A Cut copies all ten shapes.
#[test]
fn select_all_keeps_a_locked_lane_and_the_locked_shape_in_it() {
    let (mut s, c, x, y, k) = a_chart_with_a_locked_lane_of_shapes();
    let (a, b) = (c.lanes[0], c.lanes[1]);
    let all: Vec<u32> = c.all().into_iter().chain([x, y, k]).collect();
    let gone: Vec<u32> = all.iter().copied().filter(|i| *i != b && *i != k).collect();
    assert_eq!((gone.len(), a), (8, c.lanes[0]), "the fixture");
    let (name_b, name_k) = (shown(&s, b), shown(&s, k));
    goes(&mut s, &all, &gone, &[b, k], &[b, k], 10);
    for cmd in BOTH {
        trial(&mut s, cmd, &all, |s, answer| {
            let words = says(answer);
            assert!(named(&words, &name_b) && named(&words, &name_k) && !words.contains("holds"), "{cmd}: {words}");
            assert_eq!(crate::swimlane::codes(doc(s), k), std::collections::BTreeMap::from([(4, vec![b])]), "{cmd}: K names the lane alone");
            holds_only(s, b, &[k]);
        });
    }
}

/// The first case on the flowchart of a file, whose list of lanes and first phase name each rectangle beside its lane.
#[test]
fn select_all_keeps_a_files_locked_lane_and_the_locked_shape_in_it() {
    let (mut s, _dir, c) = a_flowchart_of_a_file(None);
    let b = c.lanes[1];
    let x = drop_shape(&mut s, "rectangle", 2.5, 7.5);
    let (y, k) = (drop_shape(&mut s, "rectangle", 2.0, 6.5), drop_shape(&mut s, "rectangle", 5.0, 6.5));
    tie_in_a_file(&mut s, &c, x, c.lanes[0]);
    tie_in_a_file(&mut s, &c, y, b);
    tie_in_a_file(&mut s, &c, k, b);
    lock_delete(&mut s, &[b, k]);
    let all: Vec<u32> = c.all().into_iter().chain([x, y, k]).collect();
    let gone: Vec<u32> = all.iter().copied().filter(|i| *i != b && *i != k).collect();
    assert_eq!(gone.len(), 9, "the fixture");
    goes(&mut s, &all, &gone, &[b, k], &[b, k], 11);
    for cmd in BOTH {
        trial(&mut s, cmd, &all, |s, answer| {
            assert_eq!(crate::swimlane::codes(doc(s), k), std::collections::BTreeMap::from([(4, vec![b])]), "{cmd}: {answer}");
        });
    }
}

/// "As built" (project rule, census Q7 (t)): a locked shape in the locked lane that holds shapes, stands deeper or is a line keeps the frame, the list and what is locked.
#[test]
fn select_all_with_a_locked_container_or_line_in_the_locked_lane_keeps_the_frame_and_the_list() {
    // A locked container in B that holds a free rectangle.
    let (mut s, c) = a_chart(2);
    let (a, b) = (c.lanes[0], c.lanes[1]);
    let w = drop_in(&mut s, b, 0.4);
    let holder = contain(&mut s, &[w]);
    lock_delete(&mut s, &[b, holder]);
    let all: Vec<u32> = c.all().into_iter().chain([holder, w]).collect();
    let gone: Vec<u32> = [a, w, c.s].into_iter().chain(c.phases.iter().copied()).collect();
    keeps_the_frame_and_the_list(&mut s, &all, &gone, &[c.d, c.l, b, holder]);
    // A locked rectangle in a free container that stands in B.
    let (mut s, c) = a_chart(2);
    let (a, b) = (c.lanes[0], c.lanes[1]);
    let deep = drop_in(&mut s, b, 0.4);
    let holder = contain(&mut s, &[deep]);
    lock_delete(&mut s, &[b, deep]);
    let all: Vec<u32> = c.all().into_iter().chain([holder, deep]).collect();
    let gone: Vec<u32> = [a, holder, c.s].into_iter().chain(c.phases.iter().copied()).collect();
    keeps_the_frame_and_the_list(&mut s, &all, &gone, &[c.d, c.l, b, deep]);
    // A locked connector that is a member of B, as a file holds one.
    let (mut s, c) = a_chart(2);
    let (a, b) = (c.lanes[0], c.lanes[1]);
    let (x0, y0, x1, y1) = boxed(doc(&s), b);
    let wire = line(&mut s, (x0 + (x1 - x0) * 0.3, (y0 + y1) / 2.0), (x0 + (x1 - x0) * 0.6, (y0 + y1) / 2.0));
    member_by_ties(&mut s, b, wire);
    lock_delete(&mut s, &[b, wire]);
    let all: Vec<u32> = c.all().into_iter().chain([wire]).collect();
    let gone: Vec<u32> = [a, c.s].into_iter().chain(c.phases.iter().copied()).collect();
    keeps_the_frame_and_the_list(&mut s, &all, &gone, &[c.d, c.l, b, wire]);
}

/// Beside: a locked member on a locked layer does not refuse the delete or the cut; a free member on a locked layer does; Lock Container on
/// the frame changes nothing.
#[test]
fn a_locked_member_on_a_locked_layer_does_not_refuse_a_container_delete_and_a_free_one_does() {
    let build = || {
        let mut s = blank_session();
        let (a, b) = (box_at(&mut s, 2.0, 4.0), box_at(&mut s, 5.0, 4.0));
        let c = contain(&mut s, &[a, b]);
        lock(&mut s, b, "LockDelete", "1");
        run(&mut s, "layer.add", json!({"name": "Frozen"}));
        (s, a, b, c)
    };
    let freeze = |s: &mut Session, id: u32| {
        run(s, "layer.assign", json!({"ids": [id], "layers": ["Frozen"]}));
        run(s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    };
    let (mut s, a, b, c) = build();
    freeze(&mut s, b);
    for cmd in BOTH {
        trial(&mut s, cmd, &[c], |s, answer| {
            assert!(none_on_page(s, &[c, a]) && on_page(s, b), "{cmd}: {answer}");
            assert_eq!(locked(answer), [u64::from(b)], "{cmd}: {answer}");
        });
    }
    let (mut s, a, _, c) = build();
    freeze(&mut s, a);
    for cmd in BOTH {
        let words = refused(&mut s, cmd, json!({"ids": [c], "page": 1}));
        assert!(words.contains(&format!("shape {a} is on layer")) && words.contains("which is locked"), "{cmd}: {words}");
    }
    let (mut s, a, b, c) = build();
    run(&mut s, "container.lock", json!({"ids": [c], "locked": true}));
    for cmd in BOTH {
        trial(&mut s, cmd, &[c], |s, answer| {
            assert!(none_on_page(s, &[c, a]) && on_page(s, b), "Lock Container {cmd}: {answer}");
            assert_eq!((count(cmd, answer), locked(answer)), (Some(2), vec![u64::from(b)]), "Lock Container {cmd}: {answer}");
        });
    }
}

/// What follows a member follows the one that goes: A's callout and the connector glued to A and B go with A, B keeps its callout and the connector glued to it
/// alone; a locked connector stays, its end at A a plain point. A cut leaves the connectors.
#[test]
fn what_follows_a_member_goes_with_the_free_one_and_stays_with_the_locked_one() {
    let build = |lock_the_connector: bool| {
        let mut s = blank_session();
        let (a, b, r) = (box_at(&mut s, 2.0, 4.0), box_at(&mut s, 5.5, 4.0), box_at(&mut s, 9.5, 4.0));
        let c = contain(&mut s, &[a, b]);
        let callouts = run(&mut s, "callout.insert", json!({"ids": [a, b], "page": 1}));
        let tied = crate::swimlane::ids(&callouts["ids"]);
        let both = u32::try_from(run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}}))["id"].as_u64().unwrap()).unwrap();
        let alone = u32::try_from(run(&mut s, "connector.add", json!({"from": {"id": b}, "to": {"id": r}}))["id"].as_u64().unwrap()).unwrap();
        assert_eq!(members(&mut s, c), [a, b], "the fixture: no callout and no connector is a member");
        lock(&mut s, b, "LockDelete", "1");
        if lock_the_connector {
            lock(&mut s, both, "LockDelete", "1");
        }
        (s, [a, b, c, tied[0], tied[1], both, alone])
    };
    let (mut s, [a, b, c, callout_a, callout_b, both, alone]) = build(false);
    trial(&mut s, "shape.delete", &[c], |s, answer| {
        assert!(none_on_page(s, &[c, a, callout_a, both]) && all_on_page(s, &[b, callout_b, alone]), "{answer}");
        assert_eq!((answer["connectors_deleted"].clone(), locked(answer)), (json!([both]), vec![u64::from(b)]), "{answer}");
    });
    trial(&mut s, "edit.cut", &[c], |s, answer| {
        assert!(none_on_page(s, &[c, a, callout_a]) && all_on_page(s, &[b, callout_b, both, alone]), "{answer}");
        assert_eq!(locked(answer), [u64::from(b)], "{answer}");
    });
    let (mut s, [a, b, c, _, _, both, _]) = build(true);
    trial(&mut s, "shape.delete", &[c], |s, answer| {
        assert!(none_on_page(s, &[c, a]) && all_on_page(s, &[b, both]), "{answer}");
        assert_eq!(locked(answer), [u64::from(b), u64::from(both)], "{answer}");
        let connects = &doc(s).page(1).unwrap().connects;
        assert!(connects.iter().any(|x| x.from_sheet == both && x.to_sheet == b), "the end at B stays glued");
        assert!(!connects.iter().any(|x| x.from_sheet == both && x.to_sheet == a), "the end at A is a plain point");
        assert_eq!(answer["connectors_deleted"], json!([]), "{answer}");
    });
}

/// The undo step a delete makes is named "Delete", as the reference names it.
#[test]
fn the_undo_step_of_a_delete_is_named_delete() {
    let mut s = blank_session();
    let a = box_at(&mut s, 3.0, 4.0);
    run(&mut s, "shape.delete", json!({"ids": [a], "page": 1}));
    assert_eq!(s.history().and_then(|h| h.next_undo_label()), Some("Delete"));
}

// ----: selection -------------------------------------------------------------------------------------------------------------

/// `LockSelect` keeps a shape out of a selection only while Protect Document protects shapes: with it off a region and a type take the shape; with it
/// on they pass it over and count it, and a shape with `LockSelect` 0 is still taken.
#[test]
fn a_shape_locked_against_selection_is_passed_over_only_while_shapes_are_protected() {
    let mut s = blank_session();
    let a = box_at(&mut s, 3.0, 3.0);
    let b = box_at(&mut s, 6.0, 3.0);
    lock(&mut s, a, "LockSelect", "1");
    let ids = |answer: &Value| answer["ids"].as_array().unwrap().iter().filter_map(Value::as_u64).collect::<Vec<u64>>();
    let region = json!({"rect": [0.0, 0.0, 11.0, 8.5], "page": 1});
    assert_eq!(ids(&run(&mut s, "select.by_region", region.clone())), [u64::from(a), u64::from(b)], "Protect Document is off");
    assert!(diacraft_engine::draw::protect::unselectable(doc(&s), 1).unwrap().is_empty());
    protect_shapes(&mut s);
    let answer = run(&mut s, "select.by_region", region);
    assert_eq!((ids(&answer), answer["protected"].as_u64()), (vec![u64::from(b)], Some(1)), "{answer}");
    let answer = run(&mut s, "select.by_type", json!({"types": ["shape"], "page": 1}));
    assert_eq!((ids(&answer), answer["protected"].as_u64()), (vec![u64::from(b)], Some(1)), "{answer}");
    let unselectable = diacraft_engine::draw::protect::unselectable(doc(&s), 1).unwrap();
    assert!(unselectable.contains(&a) && !unselectable.contains(&b), "{unselectable:?}");
}

// ----: format ------------------------------------------------------------------------------------------------------------

/// A fill, a line weight, a font, a shadow and the other five effects, a gradient and a Quick Style are refused for a shape with `LockFormat`, a move is not, and the same
/// colour typed into `FillForegnd` in the ShapeSheet is written. Of two shapes the free one is formatted and the locked one listed.
#[test]
fn a_shape_locked_against_formatting_refuses_every_format_command_but_not_the_shapesheet() {
    let mut s = blank_session();
    let a = box_at(&mut s, 3.0, 3.0);
    let b = box_at(&mut s, 6.0, 3.0);
    lock(&mut s, a, "LockFormat", "1");
    let was = fill(&mut s, a);
    for (command, params) in [
        ("shape.format", json!({"ids": [a], "page": 1, "fill": "#ff0000"})),
        ("shape.format", json!({"ids": [a], "page": 1, "weight": 3.0})),
        ("text.format", json!({"ids": [a], "page": 1, "font": "Serif", "bold": true})),
        ("shape.shadow", json!({"ids": [a], "page": 1, "on": true})),
        ("shape.sketch", json!({"ids": [a], "page": 1, "on": true})),
        ("shape.reflection", json!({"ids": [a], "page": 1, "size": 40})),
        ("shape.glow", json!({"ids": [a], "page": 1, "size": 8})),
        ("shape.soft_edges", json!({"ids": [a], "page": 1, "size": 4})),
        ("shape.bevel", json!({"ids": [a], "page": 1, "top": "round"})),
        ("shape.rotation_3d", json!({"ids": [a], "page": 1, "x": 20})),
        ("shape.gradient", json!({"ids": [a], "page": 1, "on": true})),
        ("shape.quick_style", json!({"ids": [a], "page": 1, "variant": 1})),
    ] {
        let words = refused(&mut s, command, params);
        assert!(words.contains("is locked against formatting, so it was not formatted"), "{command}: {words}");
    }
    // The Format Painter's paint is a batch of these commands, refused whole.
    refused(
        &mut s,
        "command.batch",
        json!({"commands": [{"command": "shape.format", "params": {"ids": [a], "page": 1, "fill": "#00ff00"}}], "label": "Format Painter"}),
    );
    let answer = run(&mut s, "shape.format", json!({"ids": [a, b], "page": 1, "fill": "#ff0000"}));
    assert_eq!(locked(&answer), [u64::from(a)], "{answer}");
    assert_eq!((fill(&mut s, a), fill(&mut s, b)), (was, "#ff0000".to_owned()));
    run(&mut s, "shape.move", json!({"ids": [a], "page": 1, "dx": 1.0, "dy": 0.0}));
    set(&mut s, a, "FillForegnd", "RGB(0,0,255)");
    assert_eq!(fill(&mut s, a), "#0000ff", "the ShapeSheet is never barred");
}

// ----: Shape Data ----------------------------------------------------------------------------------------------------------

/// With `LockCustProp`, Define Shape Data (a new field) is refused, a value typed into a field is written, and a row added in the ShapeSheet is too.
#[test]
fn a_shape_locked_against_shape_data_changes_keeps_its_fields_but_takes_values() {
    let mut s = blank_session();
    let a = box_at(&mut s, 3.0, 3.0);
    run(&mut s, "shapedata.define", json!({"id": a, "page": 1, "fields": [{"name": "Weight", "label": "Weight", "type": "number"}]}));
    lock(&mut s, a, "LockCustProp", "1");
    let words =
        refused(&mut s, "shapedata.define", json!({"id": a, "page": 1, "fields": [{"row": "Weight"}, {"name": "Colour", "label": "Colour"}]}));
    assert!(words.contains("is locked against changes to its Shape Data fields"), "{words}");
    let answer = run(&mut s, "shapedata.set", json!({"id": a, "page": 1, "row": "Weight", "value": "12"}));
    assert_eq!(answer["changed"], true, "{answer}");
    run(&mut s, "sheet.add_row", json!({"id": a, "page": 1, "section": "Property", "name": "Extra"}));
}

// ----: groups ----------------------------------------------------------------------------------------------------------------

/// A group with `LockGroup` is not ungrouped, a member of it is not deleted or cut, and members of it are not grouped apart; the group itself is deleted.
/// With the lock cleared each is done.
#[test]
fn a_group_locked_against_changes_to_its_members_keeps_them() {
    let mut s = blank_session();
    let a = box_at(&mut s, 3.0, 3.0);
    let b = box_at(&mut s, 6.0, 3.0);
    let c = box_at(&mut s, 3.0, 6.0);
    let g = group(&mut s, &[a, b, c]);
    lock(&mut s, g, "LockGroup", "1");
    let words = refused(&mut s, "shape.ungroup", json!({"ids": [g], "page": 1}));
    assert!(words.contains("is locked against changes to its members, so it was not ungrouped"), "{words}");
    let answer = kept(&mut s, "shape.delete", json!({"ids": [a], "page": 1}));
    assert!(says(&answer).contains("which is locked against changes to its members"), "{answer}");
    kept(&mut s, "edit.cut", json!({"ids": [a], "page": 1}));
    refused(&mut s, "shape.group", json!({"ids": [a, b], "page": 1}));
    // The other group is ungrouped and the locked one listed.
    let d = box_at(&mut s, 8.0, 6.0);
    let e = box_at(&mut s, 9.0, 6.0);
    let h = group(&mut s, &[d, e]);
    let answer = run(&mut s, "shape.ungroup", json!({"ids": [g, h], "page": 1}));
    assert_eq!((answer["ungrouped"].as_u64(), locked(&answer)), (Some(1), vec![u64::from(g)]), "{answer}");
    set(&mut s, g, "LockGroup", "0");
    run(&mut s, "shape.delete", json!({"ids": [a], "page": 1}));
    assert!(!on_page(&s, a));
    set(&mut s, g, "LockGroup", "1");
    run(&mut s, "shape.delete", json!({"ids": [g], "page": 1}));
    assert!(!on_page(&s, g), "The group itself is deleted");
}

// ----: format from the group ----------------------------------------------------------------------------------------------

/// A red fill given to a group of two reaches the free member and not the one with `LockFromGroupFormat`; that member filled blue by itself is blue.
#[test]
fn a_group_fill_passes_over_a_member_locked_from_group_formatting() {
    let mut s = blank_session();
    let a = box_at(&mut s, 3.0, 3.0);
    let b = box_at(&mut s, 6.0, 3.0);
    let g = group(&mut s, &[a, b]);
    lock(&mut s, b, "LockFromGroupFormat", "1");
    let was = fill(&mut s, b);
    run(&mut s, "shape.format", json!({"ids": [g], "page": 1, "fill": "#ff0000"}));
    assert_eq!((fill(&mut s, a), fill(&mut s, b)), ("#ff0000".to_owned(), was));
    run(&mut s, "shape.format", json!({"ids": [b], "page": 1, "fill": "#0000ff"}));
    assert_eq!(fill(&mut s, b), "#0000ff");
}

// ---- a file ---------------------------------------------------------------------------------------------------------------------------

/// A master that holds `LockDelete` 1, so its instances do.
const MASTER: &str = concat!(
    r#"<Shape ID="5" Type="Shape"><Cell N="PinX" V="0.5"/><Cell N="PinY" V="0.25"/><Cell N="Width" V="1"/><Cell N="Height" V="0.5"/>"#,
    r#"<Cell N="LocPinX" V="0.5" F="Width*0.5"/><Cell N="LocPinY" V="0.25" F="Height*0.5"/><Cell N="LockDelete" V="1"/></Shape>"#,
);

/// Shape 1 holds `LockWidth` and `LockFormat`, shape 2 inherits `LockDelete` from its master, shape 3 holds `LockSelect` and `LockRotate`, shape 4 is free.
const SHAPES: &str = concat!(
    r#"<Shape ID="1" Type="Shape"><Cell N="PinX" V="1"/><Cell N="PinY" V="1"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/>"#,
    r#"<Cell N="LocPinX" V="0.5" F="Width*0.5"/><Cell N="LocPinY" V="0.5" F="Height*0.5"/><Cell N="LockWidth" V="1"/><Cell N="LockFormat" V="1"/></Shape>"#,
    r#"<Shape ID="2" Master="2" Type="Shape"><Cell N="PinX" V="3"/><Cell N="PinY" V="1"/></Shape>"#,
    r#"<Shape ID="3" Type="Shape"><Cell N="PinX" V="5"/><Cell N="PinY" V="1"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/>"#,
    r#"<Cell N="LocPinX" V="0.5" F="Width*0.5"/><Cell N="LocPinY" V="0.5" F="Height*0.5"/><Cell N="LockSelect" V="1"/><Cell N="LockRotate" V="1"/></Shape>"#,
    r#"<Shape ID="4" Type="Shape"><Cell N="PinX" V="7"/><Cell N="PinY" V="1"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/>"#,
    r#"<Cell N="LocPinX" V="0.5" F="Width*0.5"/><Cell N="LocPinY" V="0.5" F="Height*0.5"/></Shape>"#,
);

/// Each lock of the file honoured, on the drawing as opened and again after a save to `.vsdx` and an open of what was saved: the locks and Protect Document survive the round trip.
fn check_the_locks_of_the_file(s: &mut Session, when: &str) {
    let words = refused(s, "shape.resize", json!({"id": 1, "page": 1, "x": 0.5, "y": 0.5, "width": 2.0, "height": 1.0}));
    assert!(words.contains("locked against sizing") || words.contains("width"), "{when}: {words}");
    refused(s, "shape.format", json!({"ids": [1], "page": 1, "fill": "#ff0000"}));
    kept(s, "shape.delete", json!({"ids": [2], "page": 1}));
    refused(s, "shape.flip", json!({"ids": [3], "page": 1, "axis": "horizontal"}));
    let unselectable = diacraft_engine::draw::protect::unselectable(doc(s), 1).unwrap();
    assert_eq!(unselectable.into_iter().collect::<Vec<u32>>(), [3], "{when}");
    let answer = run(s, "shape.delete", json!({"ids": [2, 4], "page": 1}));
    assert_eq!(locked(&answer), [2], "{when}: {answer}");
    run(s, "edit.undo", json!({}));
}

/// A VSDX file of our own whose shapes hold several locks (local values, one from a master) and whose Protect Document protects shapes: opened, each lock is honoured; saved
/// as `.vsdx` and opened again, each still is.
#[test]
fn a_vsdx_file_with_several_locks_keeps_them_honoured_through_a_save() {
    let bytes = VsdxBuilder::new()
        .document_extra("<DocumentSettings><ProtectShapes>1</ProtectShapes></DocumentSettings>")
        .master(MasterSpec::new(2, "Box").shapes(MASTER))
        .page(PageSpec::new(1, "P").shapes(SHAPES))
        .build();
    let dir = Dir::new();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": dir.write("locks.vsdx", &bytes)}));
    check_the_locks_of_the_file(&mut s, "as opened");
    let saved = dir.path("saved.vsdx");
    run(&mut s, "file.save_as", json!({"path": saved}));
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({"path": saved}));
    check_the_locks_of_the_file(&mut again, "after a save");
}

// ----: the locked list item that stayed is selected after ---------------
//
// V47 is observed (census (a), F1007): a container selected alone, no flowchart's frame and no BPMN pool's, round a list and each of its items, with one locked item.
// In every other case here nothing is selected after: each is observed (F1005, F1006, F1008 to F1010) or a project rule that no row reads.

/// What a delete or a cut says to select after: `None` for an answer with no `selected`.
fn selected(answer: &Value) -> Option<Vec<u64>> {
    answer.get("selected").map(|ids| ids.as_array().expect("`selected` is a list").iter().filter_map(Value::as_u64).collect())
}

/// A Class that DiaCraft made, with its three items. → (session, the Class, its items: Member, Separator, Member)
fn a_dropped_class() -> (Session, u32, Vec<u32>) {
    let mut s = blank_session();
    let class = drop_shape(&mut s, "uml-class.class", 4.0, 6.0);
    let items: Vec<u32> = run(&mut s, "list.info", json!({"id": class}))["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| u32::try_from(v.as_u64().unwrap()).unwrap())
        .collect();
    assert_eq!(items.len(), 3, "the fixture: a Class holds a Member, a Separator and a Member");
    (s, class, items)
}

/// A container made by `container.add` round a Class that DiaCraft made and each of its items. → (session, the container, the Class, its items)
pub(crate) fn a_class_in_a_container() -> (Session, u32, u32, Vec<u32>) {
    let (mut s, class, items) = a_dropped_class();
    let all: Vec<u32> = std::iter::once(class).chain(items.iter().copied()).collect();
    let c = contain(&mut s, &all);
    let held = members(&mut s, c);
    assert!(all.iter().all(|id| held.contains(id)), "the fixture: the container holds the Class and its items: {held:?}");
    (s, c, class, items)
}

/// A delete and then a cut of `named` (each one undo step that one Undo takes back whole): the locks keep `stay` and the answer's `selected` is `then`.
fn goes_and_selects(s: &mut Session, named: &[u32], stay: &[u32], then: Option<&[u32]>) {
    for cmd in BOTH {
        trial(s, cmd, named, |s, answer| {
            assert!(all_on_page(s, stay), "{cmd}: {answer}");
            assert_eq!(locked(answer), stay.iter().map(|i| u64::from(*i)).collect::<Vec<_>>(), "{cmd}: {answer}");
            assert_eq!(selected(answer), then.map(|ids| ids.iter().map(|i| u64::from(*i)).collect()), "{cmd}: {answer}");
        });
    }
}

/// Observed, census (a), F1007: the container goes with the Class and its other items, the locked Member stays, and **it is the one shape to select**,
/// for a Class that DiaCraft made and for one of a file with the ties the reference writes.
#[test]
fn the_one_locked_item_of_a_class_in_a_container_is_selected_after() {
    let (s, c, class, items) = a_class_in_a_container();
    let ours = (s, None, c, class, items);
    let file = crate::classifier_lists::a_class_of_a_file_in_a_container();
    for (mut s, _dir, c, class, items) in [ours, file] {
        let member = items[0];
        lock_delete(&mut s, &[member]);
        goes(&mut s, &[c], &[c, class, items[1], items[2]], &[member], &[member], 5);
        goes_and_selects(&mut s, &[c], &[member], Some(&[member]));
    }
}

/// The cases that select nothing after (as built, not read, but for F1008): two locked Members, a Classic container round a free rectangle and a locked one, a
/// container round the Class and not its items, a container with Lock Container on, another shape that stays beside the item, a second shape selected with the
/// container, and a Class with its own `LockDelete`.
#[test]
fn nothing_is_selected_after_beyond_the_measured_case_of_a_class_in_a_container() {
    // Two locked Members.
    let (mut s, c, _class, items) = a_class_in_a_container();
    lock_delete(&mut s, &[items[0], items[2]]);
    goes_and_selects(&mut s, &[c], &[items[0], items[2]], None);

    // F1008: a Classic container round two rectangles, one locked.
    let mut s = blank_session();
    let (free, kept) = (box_at(&mut s, 3.0, 4.0), box_at(&mut s, 6.0, 4.0));
    let c = contain(&mut s, &[free, kept]);
    lock_delete(&mut s, &[kept]);
    goes_and_selects(&mut s, &[c], &[kept], None);

    // A container round a list and not its items. `container.add` round a Class takes its items too, so the list here is one of another kind.
    let (mut s, list, items) = a_list_of(&[6.5, 5.5]);
    lock_delete(&mut s, &[items[1]]);
    let c = contain(&mut s, &[list]);
    assert_eq!(members(&mut s, c), [list], "the fixture");
    goes_and_selects(&mut s, &[c], &[items[1]], None);

    // Lock Container on the container.
    let (mut s, c, _class, items) = a_class_in_a_container();
    lock_delete(&mut s, &[items[0]]);
    run(&mut s, "container.lock", json!({"ids": [c], "locked": true}));
    goes_and_selects(&mut s, &[c], &[items[0]], None);

    // A locked rectangle that the container holds too: two shapes stay.
    let (mut s, class, items) = a_dropped_class();
    let rectangle = drop_shape(&mut s, "rectangle", 7.0, 6.0);
    let all: Vec<u32> = std::iter::once(class).chain(items.iter().copied()).chain([rectangle]).collect();
    let c = contain(&mut s, &all);
    lock_delete(&mut s, &[items[0], rectangle]);
    for cmd in BOTH {
        trial(&mut s, cmd, &[c], |s, answer| {
            assert!(all_on_page(s, &[items[0], rectangle]), "{cmd}: {answer}");
            assert_eq!(selected(answer), None, "{cmd}: {answer}");
        });
    }

    // A second shape selected with the container.
    let (mut s, c, _class, items) = a_class_in_a_container();
    let other = box_at(&mut s, 9.0, 2.0);
    lock_delete(&mut s, &[items[0]]);
    goes_and_selects(&mut s, &[c, other], &[items[0]], None);

    // The Class with its own `LockDelete`: it stays too.
    let (mut s, c, class, items) = a_class_in_a_container();
    lock_delete(&mut s, &[class, items[0]]);
    for cmd in BOTH {
        trial(&mut s, cmd, &[c], |s, answer| {
            assert!(all_on_page(s, &[class, items[0]]), "{cmd}: {answer}");
            assert_eq!(selected(answer), None, "{cmd}: {answer}");
        });
    }
}

/// A BPMN pool that DiaCraft made with `lanes` lanes. → (session, the frame, the lanes)
fn a_pool(lanes: u32) -> (Session, u32, Vec<u32>) {
    let mut s = blank_session();
    let pool = one(&run(&mut s, "shape.drop", json!({"master": "bpmn.pool", "page": 1, "x": 4.0, "y": 5.0})), "id");
    let mut made = vec![one(&crate::swimlane::structure(&mut s)["lanes"][0], "id")];
    for _ in 1..lanes {
        let after = *made.last().unwrap();
        made.push(one(&run(&mut s, "swimlane.insert", json!({"lane": after, "where": "after"})), "id"));
    }
    (s, pool, made)
}

/// The IDs on the page.
fn every_shape(s: &Session) -> Vec<u32> {
    doc(s).pages.iter().find(|p| !p.background).unwrap().shapes.iter().map(|sh| sh.id).collect()
}

/// Observed, census (a), F1006; what goes is: a BPMN pool's frame with one locked lane selects nothing after, ours and of a file.
#[test]
fn a_pools_frame_with_one_locked_lane_selects_nothing_after() {
    let (mut s, pool, lanes) = a_pool(2);
    lock_delete(&mut s, &[lanes[0]]);
    goes_and_selects(&mut s, &[pool], &[lanes[0]], None);

    let (mut s, _dir, c) = a_flowchart_of_a_file(Some("CFF Container;Pool"));
    lock_delete(&mut s, &[c.lanes[0]]);
    goes_and_selects(&mut s, &[c.d], &[c.lanes[0]], None);
    trial(&mut s, "shape.delete", &[c.d], |s, _| assert_eq!(every_shape(s), [c.lanes[0]], "of a file: the locked lane alone stays"));
}

/// Observed, census (a), F1009: the pool with two locked lanes and a free one keeps both locked lanes and selects nothing after.
#[test]
fn a_pools_frame_with_two_locked_lanes_selects_nothing_after() {
    let (mut s, pool, lanes) = a_pool(3);
    lock_delete(&mut s, &[lanes[0], lanes[1]]);
    goes_and_selects(&mut s, &[pool], &[lanes[0], lanes[1]], None);
    trial(&mut s, "shape.delete", &[pool], |s, _| {
        let mut left = every_shape(s);
        left.sort_unstable();
        assert_eq!(left, [lanes[0], lanes[1]], "two locked lanes: they alone stay");
    });
}

/// Where each shape of `ids` is: its box.
fn places(s: &Session, ids: &[u32]) -> Vec<(f64, f64, f64, f64)> {
    ids.iter().map(|id| boxed(doc(s), *id)).collect()
}

/// A delete and then a cut of a pool's frame `pool` (each one undo step, with its usual name, that one Undo takes back whole): the shapes `stay` stay where they are, every
/// other shape of the page goes, the locks name `listed`, nothing is selected after, and a cut copies the pool with all it holds.
fn the_pool_goes(s: &mut Session, pool: u32, stay: &[u32], listed: &[u32]) {
    let all = every_shape(s);
    let gone = all.iter().filter(|id| !stay.contains(id)).count();
    assert!(all.contains(&pool) && !stay.contains(&pool), "the fixture: {all:?}");
    let was = places(s, stay);
    let mut want = stay.to_vec();
    want.sort_unstable();
    for cmd in BOTH {
        trial(s, cmd, &[pool], |s, answer| {
            let mut left = every_shape(s);
            left.sort_unstable();
            assert_eq!(left, want, "{cmd}: {answer}");
            assert_eq!(places(s, stay), was, "{cmd}: what stays does not move");
            assert_eq!(count(cmd, answer), Some(gone as u64), "{cmd}: {answer}");
            assert_eq!(locked(answer), listed.iter().map(|i| u64::from(*i)).collect::<Vec<_>>(), "{cmd}: {answer}");
            assert_eq!(selected(answer), None, "{cmd}: {answer}");
            if cmd == "edit.cut" {
                assert_eq!(answer["copied"].as_u64(), Some(all.len() as u64), "{answer}");
            }
        });
    }
}

/// A BPMN pool's frame deleted or cut goes also when a shape in the pool is locked against deletion: here a pool of one lane with a locked rectangle in it. The lane and the
/// rectangle stay where they are, the rectangle keeps its lock and is still in the lane, the lane is in no pool any more, and the note names the rectangle. No census row reads a
/// lane with no lock of its own that holds a locked shape, and DiaCraft keeps it as it keeps a locked lane (project rule).
#[test]
fn a_pools_frame_goes_and_its_one_lane_stays_with_the_locked_rectangle_in_it() {
    let (mut s, pool, lanes) = a_pool(1);
    let lane = lanes[0];
    let list = one(&crate::swimlane::structure(&mut s), "lane_list");
    let r = drop_in(&mut s, lane, 0.5);
    lock_delete(&mut s, &[r]);
    assert!(names(&s, lane, pool) || names(&s, lane, list), "the fixture: the lane is tied to the pool");
    let name_r = shown(&s, r);
    the_pool_goes(&mut s, pool, &[lane, r], &[r]);
    for cmd in BOTH {
        trial(&mut s, cmd, &[pool], |s, answer| {
            assert_eq!(says(answer), format!("{name_r} is locked against deletion, so it was not {}", done_word(cmd)));
            assert!(!names(s, lane, pool) && !names(s, lane, list), "{cmd}: the lane is in no list and no frame");
            assert_eq!(members(s, lane), [r], "{cmd}: the lane still holds the rectangle");
            assert_eq!(num(doc(s), r, "LockDelete"), 1.0, "{cmd}: the rectangle keeps its lock");
        });
    }
}

/// Observed, census (a), F1010: a pool whose locked lane holds a free rectangle, the frame selected alone: the pool and the free lane go, the locked lane
/// and the rectangle stay, and nothing is selected after. A pool that DiaCraft made and one of a file (told by the category `Pool`, with three lanes and two phases).
#[test]
fn a_pools_frame_goes_and_its_locked_lane_stays_with_the_rectangle_in_it() {
    let (mut s, pool, lanes) = a_pool(2);
    let r = drop_in(&mut s, lanes[0], 0.5);
    lock_delete(&mut s, &[lanes[0]]);
    the_pool_goes(&mut s, pool, &[lanes[0], r], &[lanes[0]]);

    let (mut s, _dir, c) = a_flowchart_of_a_file(Some("CFF Container;Pool"));
    let r = drop_shape(&mut s, "rectangle", 2.5, 7.5);
    member_by_ties(&mut s, c.lanes[0], r);
    lock_delete(&mut s, &[c.lanes[0]]);
    the_pool_goes(&mut s, c.d, &[c.lanes[0], r], &[c.lanes[0]]);
}

/// A pool's lane that holds a locked shape, at any depth, stays with all it holds, and a lane that holds no lock goes with all it holds (project rule but for the lanes that go:
/// observed, census, F985).
#[test]
fn a_pools_lane_that_holds_a_locked_shape_stays_with_all_it_holds_and_the_other_lanes_go() {
    // A free shape beside the locked one stays with it, and the other lane goes with its shape.
    let (mut s, pool, lanes) = a_pool(2);
    let r = drop_in(&mut s, lanes[0], 0.3);
    let beside = drop_in(&mut s, lanes[0], 0.7);
    drop_in(&mut s, lanes[1], 0.5);
    lock_delete(&mut s, &[r]);
    the_pool_goes(&mut s, pool, &[lanes[0], r, beside], &[r]);

    // A locked shape in a container that stands in a lane.
    let (mut s, pool, lanes) = a_pool(2);
    let r = drop_in(&mut s, lanes[1], 0.5);
    let k = contain(&mut s, &[r]);
    assert!(members(&mut s, lanes[1]).contains(&k), "the fixture: the container is in the lane");
    lock_delete(&mut s, &[r]);
    the_pool_goes(&mut s, pool, &[lanes[1], k, r], &[r]);

    // A locked lane and a lane that holds a locked shape: both stay, and the free third lane goes.
    let (mut s, pool, lanes) = a_pool(3);
    let r = drop_in(&mut s, lanes[1], 0.5);
    lock_delete(&mut s, &[lanes[0], r]);
    the_pool_goes(&mut s, pool, &[lanes[0], lanes[1], r], &[lanes[0], r]);

    // A pool of a file.
    let (mut s, _dir, c) = a_flowchart_of_a_file(Some("CFF Container;Pool"));
    let r = drop_shape(&mut s, "rectangle", 2.5, 7.5);
    member_by_ties(&mut s, c.lanes[0], r);
    lock_delete(&mut s, &[r]);
    the_pool_goes(&mut s, c.d, &[c.lanes[0], r], &[r]);
}

/// What a pool with a locked shape in its lane still refuses, as before: the locked shape selected itself, the list of lanes selected, the frame with Lock Container on, and the
/// frame with its own `LockDelete`.
#[test]
fn a_pool_with_a_locked_shape_in_its_lane_keeps_the_other_refusals() {
    let (mut s, pool, lanes) = a_pool(1);
    let r = drop_in(&mut s, lanes[0], 0.5);
    lock_delete(&mut s, &[r]);
    for cmd in BOTH {
        let answer = kept(&mut s, cmd, json!({"ids": [r], "page": 1}));
        assert_eq!((count(cmd, &answer), locked(&answer)), (Some(0), vec![u64::from(r)]), "{cmd}: {answer}");
    }
    let list = one(&crate::swimlane::structure(&mut s), "lane_list");
    stays_whole(&mut s, list, r);
    run(&mut s, "container.lock", json!({"ids": [pool], "locked": true}));
    stays_whole(&mut s, pool, r);

    let (mut s, pool, lanes) = a_pool(1);
    let r = drop_in(&mut s, lanes[0], 0.5);
    lock_delete(&mut s, &[pool, r]);
    for cmd in BOTH {
        let answer = kept(&mut s, cmd, json!({"ids": [pool], "page": 1}));
        assert_eq!(count(cmd, &answer), Some(0), "{cmd}: {answer}");
        assert!(locked(&answer).contains(&u64::from(pool)), "{cmd}: {answer}");
    }
}

/// F1005 (observed, census (a)): a flowchart's frame with one locked lane selects nothing after, ours and of a file.
#[test]
fn a_flowcharts_frame_selects_nothing_after() {
    let (mut s, c) = a_chart(2);
    lock_delete(&mut s, &[c.lanes[1]]);
    goes_and_selects(&mut s, &[c.d], &[c.lanes[1]], None);

    let (mut s, _dir, c) = a_flowchart_of_a_file(None);
    lock_delete(&mut s, &[c.lanes[0]]);
    goes_and_selects(&mut s, &[c.d], &[c.lanes[0]], None);
}
