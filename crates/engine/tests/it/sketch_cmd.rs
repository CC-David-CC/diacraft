//! `shape.sketch` through `Session::execute`, as the control channel calls it, and what
//! `shape.formatting` says of a sketch and of the sketch cells a shape holds (which the Format Painter copies). The six cells are those of `Additional Effect Properties`.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellEdit, Document, Lookup, Owner, SheetRef, Value as CellValue, WriteOrigin, splitmix64};
use diacraft_engine::{EngineError, Session};
use diacraft_render::{Renderer, View};
use serde_json::{Value, json};

use crate::edit::{doc, drop_shape};
use crate::protect::{lock, locked};
use crate::{bad_params_msg, blank_session, check_session, run, snapshot};

/// The six cells, in the order the tests list their values.
const SIX: [&str; 6] = ["SketchEnabled", "SketchAmount", "SketchLineChange", "SketchFillChange", "SketchLineWeight", "SketchSeed"];

/// What expects of page 0, shape 1 after turning the sketch on with nothing else given.
const V1: [Option<f64>; 6] = [Some(1.0), Some(5.0), Some(0.2), Some(0.2), Some(0.0), Some(42_171.0)];

/// A drawing whose one page has the ID 0, as the pages of the reference's files start, with a rectangle (shape 1) on it.
fn page_zero() -> (Session, u32) {
    let mut drawing = diacraft_engine::snap::blank_drawing();
    Arc::make_mut(drawing.pages.get_mut(0).unwrap()).id = 0;
    let mut s = Session::with_test_document_on(diacraft_engine::memory::Budget::private(), drawing).unwrap();
    let id = u32::try_from(run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 0, "x": 3.0, "y": 4.0}))["id"].as_u64().unwrap()).unwrap();
    (s, id)
}

/// A rectangle on page 1 of a blank drawing.
fn rectangle() -> (Session, u32) {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    (s, id)
}

fn sheet_of(d: &Document, page: u32, id: u32) -> SheetRef {
    SheetRef::Shape(d.find_shape(Owner::Page(page), id).unwrap())
}

/// The cell the shape holds itself, if it holds it.
fn local(s: &Session, page: u32, id: u32, name: &str) -> Option<Cell> {
    let d = doc(s);
    let shape = d.shape(&d.find_shape(Owner::Page(page), id).unwrap()).unwrap();
    match shape.sheet.lookup(&CellAddr::direct(name)) {
        Lookup::Found(c) => Some(c.clone()),
        _ => None,
    }
}

fn number(cell: &Cell) -> f64 {
    cell.value.as_ref().and_then(|v| v.number()).unwrap_or_else(|| panic!("{cell:?} holds no number"))
}

/// The numbers the shape holds itself in the six cells.
fn six(s: &Session, page: u32, id: u32) -> [Option<f64>; 6] {
    SIX.map(|name| local(s, page, id, name).as_ref().map(number))
}

fn near(a: [Option<f64>; 6], b: [Option<f64>; 6]) -> bool {
    a.iter().zip(b.iter()).all(|(a, b)| match (a, b) {
        (Some(a), Some(b)) => (a - b).abs() < 1.0e-9,
        (a, b) => a.is_none() && b.is_none(),
    })
}

fn put(s: &mut Session, page: u32, id: u32, name: &str, text: &str) {
    let text = text.to_owned();
    s.edit("test: a cell", |d: &mut Document| {
        let sheet = sheet_of(d, page, id);
        d.write_cell(&sheet, &CellAddr::direct(name), CellEdit::Value(CellValue::from_text(&text)), WriteOrigin::Drawing)
            .map(|_| ())
            .map_err(|e| EngineError::Internal { cmd: "test".into(), msg: e.to_string() })
    })
    .unwrap();
}

fn put_on(s: &mut Session, sheet: &SheetRef, name: &str, text: &str) {
    s.edit("test: a cell", |d: &mut Document| {
        d.write_cell(sheet, &CellAddr::direct(name), CellEdit::Value(CellValue::from_text(text)), WriteOrigin::Drawing)
            .map(|_| ())
            .map_err(|e| EngineError::Internal { cmd: "test".into(), msg: e.to_string() })
    })
    .unwrap();
}

fn undo_steps(s: &Session) -> usize {
    snapshot(s).undo_steps
}

fn look(s: &mut Session, id: u32) -> Value {
    run(s, "shape.formatting", json!({"ids": [id]}))["shapes"][0].clone()
}

/// The words a call is refused in, which must change nothing.
fn refused(s: &mut Session, params: Value) -> String {
    let before = snapshot(s);
    let msg = bad_params_msg(&s.execute("shape.sketch", &params).expect_err("must be refused")).to_owned();
    assert_eq!(snapshot(s), before, "a refusal changes nothing");
    msg
}

/// 1 + (`splitmix64`(`x`) mod 65535), the seed makes of `x`.
fn seed_of(x: u64) -> f64 {
    (1 + splitmix64(x) % 65_535) as f64
}

fn page_pixels(s: &Session, page: u32) -> Vec<u8> {
    let d = doc(s);
    let view = View::fit_page(d, page, 96.0).unwrap();
    Renderer::new().render(d, page, &view).rgba_premul
}

#[test]
fn hd_v1_turning_the_sketch_on_writes_the_defaults_and_the_seed_of_the_shape_in_one_step() {
    let (mut s, id) = page_zero();
    assert_eq!(id, 1, "Is of shape 1");
    let steps = undo_steps(&s);
    let answer = run(&mut s, "shape.sketch", json!({"ids": [id], "on": true}));
    assert_eq!(answer, json!({"page": 0, "formatted": 1, "changed": [1]}));
    assert!(near(six(&s, 0, id), V1), "{:?}", six(&s, 0, id));
    for name in SIX {
        assert!(local(&s, 0, id, name).unwrap().formula.text().is_none(), "{name} is a constant");
    }
    assert_eq!(undo_steps(&s), steps + 1);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn hd_v2_off_leaves_the_other_five_and_on_again_draws_the_same_picture() {
    let (mut s, id) = page_zero();
    let plain = page_pixels(&s, 0);
    run(&mut s, "shape.sketch", json!({"ids": [id], "on": true}));
    let sketched = page_pixels(&s, 0);
    assert_ne!(sketched, plain, "the sketch is drawn");
    run(&mut s, "shape.sketch", json!({"ids": [id], "on": false}));
    assert!(near(six(&s, 0, id), [Some(0.0), V1[1], V1[2], V1[3], V1[4], V1[5]]), "{:?}", six(&s, 0, id));
    assert_eq!(page_pixels(&s, 0), plain, "the drawing is plain again");
    run(&mut s, "shape.sketch", json!({"ids": [id], "on": true}));
    assert!(near(six(&s, 0, id), V1), "the same seed: {:?}", six(&s, 0, id));
    assert_eq!(page_pixels(&s, 0), sketched, "the same picture");
    // And once more changes nothing: no step.
    let steps = undo_steps(&s);
    let again = run(&mut s, "shape.sketch", json!({"ids": [id], "on": true}));
    assert_eq!((again["formatted"].as_u64(), again["changed"].clone()), (Some(0), json!([])));
    assert_eq!(undo_steps(&s), steps);
}

#[test]
fn hd_v18_a_duplicate_keeps_the_seed_and_wobbles_differently_from_its_source() {
    // The owner's ruling of 2026-12-09: the copy holds the seed it was copied with, and its ID is new, so its outline differs from its source's.
    let (mut s, id) = page_zero();
    run(&mut s, "shape.sketch", json!({"ids": [id], "on": true, "amount": 10, "line": 50, "fill": 50, "weight": 0}));
    let seed = six(&s, 0, id)[5];
    assert!(seed.is_some(), "the shape holds a seed");
    let made = run(&mut s, "shape.duplicate", json!({"ids": [id], "dx": 3.0, "dy": 0.0}));
    let new_id = u32::try_from(made["ids"][0].as_u64().unwrap()).unwrap();
    assert_ne!(new_id, id);
    assert_eq!(six(&s, 0, new_id)[5], seed, "a copy keeps its seed");
    let d = doc(&s);
    let view = View::fit_page(d, 0, 96.0).unwrap();
    let pic = Renderer::new().render(d, 0, &view);
    assert_eq!(Renderer::new().render(d, 0, &view).rgba_premul, pic.rgba_premul, "one drawing drawn twice is the same picture");
    // The source lies between 2 and 4 inches across and the copy 3 inches (288 pixels) further on: a copy drawn as its source would match it
    // pixel for pixel.
    let width = pic.width as usize;
    let px = |x: usize, y: usize| &pic.rgba_premul[(y * width + x) * 4..][..4];
    let (mut inked, mut apart) = (0_usize, 0_usize);
    for y in 0..pic.height as usize {
        for x in 192..384 {
            let (source, copy) = (px(x, y), px(x + 288, y));
            inked += usize::from(source[3] > 0 && source[0] < 100);
            apart += usize::from(source.iter().zip(copy).any(|(a, b)| a.abs_diff(*b) > 48));
        }
    }
    assert!(inked > 100, "the source is drawn: {inked} dark pixels");
    assert!(apart > 20, "the copy is drawn as another shape: {apart} pixels differ");
}

#[test]
fn hd_v3_a_new_seed_comes_from_the_ids_of_the_page_and_the_shape_and_new_seed_from_the_old_one() {
    assert_eq!(splitmix64(0), 0xE220_A839_7B1D_CDAF, "the check of the function");
    let (mut s, one) = page_zero();
    let two =
        u32::try_from(run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 0, "x": 6.0, "y": 4.0}))["id"].as_u64().unwrap()).unwrap();
    assert_eq!((one, two), (1, 2));
    run(&mut s, "shape.sketch", json!({"ids": [one, two], "on": true}));
    assert_eq!((six(&s, 0, one)[5], six(&s, 0, two)[5]), (Some(42_171.0), Some(16_541.0)));
    let (mut t, other) = rectangle();
    assert_eq!(other, 1, "page 1, shape 1");
    run(&mut t, "shape.sketch", json!({"ids": [other], "on": true}));
    assert_eq!(six(&t, 1, other)[5], Some(17_588.0));
    put(&mut t, 1, other, "SketchSeed", "7");
    run(&mut t, "shape.sketch", json!({"ids": [other], "new_seed": true}));
    assert_eq!(six(&t, 1, other)[5], Some(44_218.0));
    // And the next new seed comes from that one.
    run(&mut t, "shape.sketch", json!({"ids": [other], "new_seed": true}));
    assert_eq!(six(&t, 1, other)[5], Some(seed_of(44_218)));
}

#[test]
fn a_seed_the_shape_holds_is_kept_unless_it_is_zero() {
    let (mut s, id) = rectangle();
    put(&mut s, 1, id, "SketchSeed", "0");
    run(&mut s, "shape.sketch", json!({"ids": [id], "on": true}));
    assert_eq!(six(&s, 1, id)[5], Some(seed_of((1_u64 << 32) | u64::from(id))), "a 0 is not a seed");
    put(&mut s, 1, id, "SketchSeed", "7");
    run(&mut s, "shape.sketch", json!({"ids": [id], "on": true}));
    assert_eq!(six(&s, 1, id)[5], Some(7.0));
    // `seed` is written as it is given, 0 included.
    run(&mut s, "shape.sketch", json!({"ids": [id], "seed": 0}));
    assert_eq!(six(&s, 1, id)[5], Some(0.0));
}

#[test]
fn a_new_seed_of_a_shape_that_holds_none_is_its_first_one() {
    let (mut s, id) = rectangle();
    run(&mut s, "shape.sketch", json!({"ids": [id], "new_seed": true}));
    assert_eq!(six(&s, 1, id)[5], Some(seed_of((1_u64 << 32) | u64::from(id))));
}

// ---- the values ---------------------------------------------------------------------------------------------------------

#[test]
fn the_values_are_clamped_to_their_ranges_and_written_in_the_cells_own_unit() {
    let (mut s, id) = rectangle();
    run(&mut s, "shape.sketch", json!({"ids": [id], "amount": 12, "line": 35, "fill": 45.5, "weight": 3, "seed": 1234}));
    assert!(near(six(&s, 1, id), [Some(1.0), Some(12.0), Some(0.35), Some(0.455), Some(3.0 / 72.0), Some(1234.0)]), "{:?}", six(&s, 1, id));
    run(&mut s, "shape.sketch", json!({"ids": [id], "amount": 100, "line": 150, "fill": -5, "weight": 60, "seed": 70_000}));
    assert!(near(six(&s, 1, id), [Some(1.0), Some(25.0), Some(1.0), Some(0.0), Some(50.0 / 72.0), Some(65_535.0)]), "{:?}", six(&s, 1, id));
    run(&mut s, "shape.sketch", json!({"ids": [id], "amount": -3, "line": -1, "weight": -2, "seed": -9}));
    assert!(near(six(&s, 1, id), [Some(1.0), Some(0.0), Some(0.0), Some(0.0), Some(0.0), Some(0.0)]), "{:?}", six(&s, 1, id));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_setting_given_alone_turns_the_sketch_on_and_fills_in_the_rest() {
    let (mut s, id) = rectangle();
    run(&mut s, "shape.sketch", json!({"ids": [id], "amount": 8}));
    assert!(
        near(six(&s, 1, id), [Some(1.0), Some(8.0), Some(0.2), Some(0.2), Some(0.0), Some(seed_of((1_u64 << 32) | u64::from(id)))]),
        "{:?}",
        six(&s, 1, id)
    );
}

#[test]
fn a_value_not_given_keeps_what_the_shape_holds_and_one_given_replaces_it() {
    let (mut s, id) = rectangle();
    run(&mut s, "shape.sketch", json!({"ids": [id], "amount": 9, "line": 60, "fill": 70, "weight": 2, "seed": 5}));
    run(&mut s, "shape.sketch", json!({"ids": [id], "on": false}));
    run(&mut s, "shape.sketch", json!({"ids": [id], "on": true, "line": 30}));
    assert!(near(six(&s, 1, id), [Some(1.0), Some(9.0), Some(0.3), Some(0.7), Some(2.0 / 72.0), Some(5.0)]), "{:?}", six(&s, 1, id));
}

/// A value the shape's master holds is not the shape's own, so turning the sketch on writes DiaCraft's default over it ("a value the shape holds locally").
#[test]
fn a_value_the_master_holds_is_not_the_shapes_own() {
    let (mut s, id) = rectangle();
    let master = {
        let d = doc(&s);
        let shape = d.shape(&d.find_shape(Owner::Page(1), id).unwrap()).unwrap();
        shape.master.expect("a dropped shape has a master")
    };
    let inside = doc(&s).master(master).unwrap().shapes.iter().next().unwrap().id;
    let sheet = SheetRef::Shape(doc(&s).find_shape(Owner::Master(master), inside).unwrap());
    put_on(&mut s, &sheet, "SketchAmount", "9");
    assert!(local(&s, 1, id, "SketchAmount").is_none());
    run(&mut s, "shape.sketch", json!({"ids": [id], "on": true}));
    assert_eq!(six(&s, 1, id)[1], Some(5.0));
}

// ---- off ----------------------------------------------------------------------------------------------------------------

#[test]
fn off_writes_the_enabled_cell_alone_even_with_values_given_and_then_nothing() {
    let (mut s, id) = rectangle();
    let steps = undo_steps(&s);
    let answer = run(&mut s, "shape.sketch", json!({"ids": [id], "on": false, "amount": 3, "line": 40, "new_seed": true}));
    assert_eq!(answer["formatted"], 1);
    assert_eq!(six(&s, 1, id), [Some(0.0), None, None, None, None, None], "the other cells are not written");
    assert_eq!(undo_steps(&s), steps + 1);
    assert_eq!(run(&mut s, "shape.sketch", json!({"ids": [id], "on": false}))["formatted"], 0);
    assert_eq!(undo_steps(&s), steps + 1);
}

/// `only` writes what the call gives and nothing else, with no default and no seed (unless it turns the switch on, below): how the Format Painter copies the cells a source holds.
#[test]
fn only_writes_the_cells_given_and_no_other() {
    let (mut s, id) = rectangle();
    run(&mut s, "shape.sketch", json!({"ids": [id], "only": true, "amount": 7}));
    assert_eq!(six(&s, 1, id), [None, Some(7.0), None, None, None, None]);
    run(&mut s, "shape.sketch", json!({"ids": [id], "only": true, "on": false, "line": 40, "seed": 9}));
    assert!(near(six(&s, 1, id), [Some(0.0), Some(7.0), Some(0.4), None, None, Some(9.0)]), "{:?}", six(&s, 1, id));
    run(&mut s, "shape.sketch", json!({"ids": [id], "only": true, "on": true}));
    assert_eq!(six(&s, 1, id)[0], Some(1.0));
    assert_eq!(six(&s, 1, id)[3], None, "no default");
}

/// `only` with the switch on, as the Format Painter sends it, leaves the shape the seed it holds (a 0 is none) and gives a shape that holds none its first; with the switch not
/// given or off it writes no seed; a seed given is written.
#[test]
fn only_with_the_switch_on_keeps_the_seed_the_shape_holds_and_gives_its_first_to_a_shape_that_holds_none() {
    let (mut s, id) = rectangle();
    let first = seed_of((1_u64 << 32) | u64::from(id));
    run(&mut s, "shape.sketch", json!({"ids": [id], "only": true, "amount": 7}));
    run(&mut s, "shape.sketch", json!({"ids": [id], "only": true, "on": false}));
    assert_eq!(six(&s, 1, id)[5], None, "no seed while the switch is not turned on");
    run(&mut s, "shape.sketch", json!({"ids": [id], "only": true, "on": true}));
    assert_eq!(six(&s, 1, id)[5], Some(first), "a shape that holds none is given its first");
    assert_eq!(six(&s, 1, id)[3], None, "and no default");

    put(&mut s, 1, id, "SketchSeed", "777");
    run(&mut s, "shape.sketch", json!({"ids": [id], "only": true, "on": false}));
    run(&mut s, "shape.sketch", json!({"ids": [id], "only": true, "on": true, "amount": 9}));
    assert_eq!(six(&s, 1, id)[5], Some(777.0), "the seed it holds is kept");
    put(&mut s, 1, id, "SketchSeed", "0");
    run(&mut s, "shape.sketch", json!({"ids": [id], "only": true, "on": true, "line": 30}));
    assert_eq!(six(&s, 1, id)[5], Some(first), "a 0 is none");
    run(&mut s, "shape.sketch", json!({"ids": [id], "only": true, "on": true, "seed": 9}));
    assert_eq!(six(&s, 1, id)[5], Some(9.0), "a seed given is written");
    assert_eq!(check_session(&s), Ok(()));
}

// ---- refusals -------------------------------------------------------------------------------------------------------------------

#[test]
fn a_call_with_nothing_to_set_or_a_value_of_the_wrong_kind_is_refused_in_words() {
    let (mut s, id) = rectangle();
    for (params, words) in [
        (json!({"ids": [id]}), "nothing to set"),
        (json!({"ids": [id], "new_seed": false}), "nothing to set"),
        (json!({"ids": [id], "only": true}), "nothing to set"),
        (json!({"ids": [id], "on": "yes"}), "`on` must be true or false"),
        (json!({"ids": [id], "only": 1}), "`only` must be true or false"),
        (json!({"ids": [id], "new_seed": "yes"}), "`new_seed` must be true or false"),
        (json!({"ids": [id], "amount": "5"}), "`amount` must be a number"),
        (json!({"ids": [id], "amount": 2.5}), "`amount` must be a whole number from 0 to 25"),
        (json!({"ids": [id], "seed": 0.5}), "`seed` must be a whole number from 0 to 65535"),
        (json!({"ids": [id], "line": "20%"}), "`line` must be a number"),
        (json!({"ids": [id], "fill": []}), "`fill` must be a number"),
        (json!({"ids": [id], "weight": true}), "`weight` must be a number"),
        (json!({"ids": [id], "seed": 3, "new_seed": true}), "`seed` or `new_seed`"),
        (json!({"ids": [id, 99], "on": true}), "99"),
    ] {
        let msg = refused(&mut s, params.clone());
        assert!(msg.contains(words), "{params}: {msg}");
    }
}

// ---- locks --------------------------------------------------------------------------------------------------------------

#[test]
fn hd_v4_a_shape_locked_against_formatting_is_passed_over_and_named_and_a_call_of_only_such_shapes_is_refused() {
    let (mut s, a) = rectangle();
    let b = drop_shape(&mut s, "rectangle", 6.0, 4.0);
    lock(&mut s, a, "LockFormat", "1");
    let words = crate::protect::refused(&mut s, "shape.sketch", json!({"ids": [a], "on": true}));
    assert!(words.contains("is locked against formatting, so it was not formatted"), "{words}");
    let steps = undo_steps(&s);
    let answer = run(&mut s, "shape.sketch", json!({"ids": [a, b], "on": true}));
    assert_eq!((locked(&answer), answer["formatted"].as_u64(), answer["changed"].clone()), (vec![u64::from(a)], Some(1), json!([b])), "{answer}");
    assert_eq!(six(&s, 1, a), [None; 6], "the locked shape is unchanged");
    assert_eq!(six(&s, 1, b)[0], Some(1.0));
    assert_eq!(undo_steps(&s), steps + 1);
}

#[test]
fn a_shape_on_a_locked_layer_refuses_the_whole_call() {
    let (mut s, a) = rectangle();
    let b = drop_shape(&mut s, "rectangle", 6.0, 4.0);
    run(&mut s, "layer.add", json!({"name": "Frozen"}));
    run(&mut s, "layer.assign", json!({"ids": [b], "layers": ["Frozen"]}));
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    let msg = refused(&mut s, json!({"ids": [a, b], "on": true}));
    assert!(msg.contains("\"Frozen\"") && msg.contains("locked") && msg.contains(&format!("shape {b} ")), "{msg}");
}

// ---- groups -------------------------------------------------------------------------------------------------------

#[test]
fn a_group_is_written_through_its_members_and_its_own_sheet_is_not() {
    let (mut s, a) = rectangle();
    let b = drop_shape(&mut s, "rectangle", 6.0, 4.0);
    let g = u32::try_from(run(&mut s, "shape.group", json!({"ids": [a, b]}))["id"].as_u64().unwrap()).unwrap();
    let answer = run(&mut s, "shape.sketch", json!({"ids": [g], "on": true}));
    assert_eq!((answer["formatted"].as_u64(), answer["changed"].clone()), (Some(2), json!([a, b])), "{answer}");
    assert_eq!(six(&s, 1, g), [None; 6], "the group's own sheet");
    for member in [a, b] {
        let seed = Some(seed_of((1_u64 << 32) | u64::from(member)));
        assert_eq!((six(&s, 1, member)[0], six(&s, 1, member)[5]), (Some(1.0), seed), "member {member}, its own seed");
    }
    assert!(look(&mut s, g)["sketch"].is_object(), "the group shows its first member's sketch");
}

// ---- what `shape.formatting` says -------------------------------------------------------------------------------

#[test]
fn formatting_reports_the_six_values_while_the_sketch_is_active() {
    let (mut s, id) = rectangle();
    let plain = look(&mut s, id);
    assert!(plain["sketch"].is_null(), "{plain}");
    assert!(plain.get("sketch_held").is_none(), "a shape that holds none of the cells says nothing of them: {plain}");
    run(&mut s, "shape.sketch", json!({"ids": [id], "amount": 7, "line": 35, "fill": 45, "weight": 3, "seed": 1234}));
    let want = json!({"on": true, "amount": 7.0, "line": 35.0, "fill": 45.0, "weight": 3.0, "seed": 1234.0});
    let on = look(&mut s, id);
    assert_eq!(on["sketch"], want, "{on}");
    assert_eq!(on["sketch_held"], want, "{on}");
    run(&mut s, "shape.sketch", json!({"ids": [id], "on": false}));
    let off = look(&mut s, id);
    assert!(off["sketch"].is_null(), "{off}");
    assert_eq!(off["sketch_held"]["on"], json!(false), "what it holds still says off: {off}");
    assert_eq!(off["sketch_held"]["seed"], json!(1234.0));
}

#[test]
fn a_sketch_from_a_style_is_shown_but_not_held() {
    let (mut s, id) = rectangle();
    put_on(&mut s, &SheetRef::Style(0), "SketchEnabled", "1");
    put_on(&mut s, &SheetRef::Style(0), "SketchAmount", "4");
    let seen = look(&mut s, id);
    assert_eq!((seen["sketch"]["on"].clone(), seen["sketch"]["amount"].clone()), (json!(true), json!(4.0)), "{seen}");
    assert!(seen.get("sketch_held").is_none(), "{seen}");
}

#[test]
fn the_cells_a_master_holds_are_held() {
    let (mut s, id) = rectangle();
    let master = {
        let d = doc(&s);
        d.shape(&d.find_shape(Owner::Page(1), id).unwrap()).unwrap().master.expect("a dropped shape has a master")
    };
    let inside = doc(&s).master(master).unwrap().shapes.iter().next().unwrap().id;
    let sheet = SheetRef::Shape(doc(&s).find_shape(Owner::Master(master), inside).unwrap());
    put_on(&mut s, &sheet, "SketchEnabled", "1");
    put_on(&mut s, &sheet, "SketchAmount", "9");
    assert_eq!(look(&mut s, id)["sketch_held"], json!({"on": true, "amount": 9.0}));
}

/// A shape that paints no fill and no line shows no sketch, as it shows no shadow; what it holds is still said.
#[test]
fn a_shape_that_paints_nothing_shows_no_sketch() {
    let (mut s, id) = rectangle();
    run(&mut s, "shape.format", json!({"ids": [id], "fill": "none", "line": "none"}));
    run(&mut s, "shape.sketch", json!({"ids": [id], "on": true}));
    let seen = look(&mut s, id);
    assert!(seen["sketch"].is_null(), "{seen}");
    assert_eq!(seen["sketch_held"]["on"], json!(true), "{seen}");
}
