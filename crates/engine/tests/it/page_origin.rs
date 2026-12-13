//! A page size with a new origin (`page.size` with `origin_x` and `origin_y`): the page's contents are carried the opposite way, so they keep their place
//! on paper, and a refusal changes nothing. A new drawing's page is Letter landscape, 11 by 8.5 inches.

use diacraft_engine::draw::{MAX_PAGE_INCHES, shape_frame};
use diacraft_engine::{EngineError, Session};
use serde_json::{Value as Json, json};

use crate::{blank_session, check_session, run, snapshot};

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

fn pin(s: &Session, id: u32) -> (f64, f64) {
    let f = shape_frame(s.document().unwrap(), 1, id).unwrap();
    (f.pin_x, f.pin_y)
}

fn drop_at(s: &mut Session, x: f64, y: f64) -> u32 {
    let r = run(s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": y}));
    u32::try_from(r["id"].as_u64().unwrap()).unwrap()
}

/// Where the page's line guides are, each with its orientation, in inches from the page's left edge (vertical) or bottom edge (horizontal).
fn guides(s: &mut Session) -> Vec<(String, f64)> {
    let listed = run(s, "guide.list", json!({"page": 1}));
    listed["guides"].as_array().unwrap().iter().map(|g| (g["orientation"].as_str().unwrap().to_owned(), g["at"].as_f64().unwrap())).collect()
}

#[test]
fn an_origin_is_for_a_custom_size_within_reach_and_a_refusal_changes_nothing() {
    let mut s = blank_session();
    drop_at(&mut s, 3.0, 4.0);
    let before = snapshot(&s);
    for params in [
        json!({"preset": "a4", "origin_x": 1}),
        json!({"preset": "letter", "origin_y": 0}),
        json!({"origin_x": 1, "origin_y": 1}),
        json!({"width": 8, "height": 6, "origin_x": "left"}),
        json!({"width": 8, "height": 6, "origin_y": [1]}),
        json!({"width": 8, "height": 6, "origin_x": MAX_PAGE_INCHES + 1.0}),
        json!({"width": 8, "height": 6, "origin_y": -1e300}),
    ] {
        let err = s.execute("page.size", &params).unwrap_err();
        assert!(matches!(err, EngineError::BadParams { .. }), "{params}: {err:?}");
        assert_eq!(snapshot(&s), before, "{params}");
    }
}

#[test]
fn an_origin_whose_carry_passes_the_drawings_reach_at_the_pages_scale_is_refused() {
    let mut s = blank_session();
    // 50,000 drawing units to a paper inch: an origin 100 inches away carries the drawing five million units, past the million a coordinate may be.
    run(&mut s, "page.scale", json!({"paper": 1, "drawing": 50_000}));
    let before = snapshot(&s);
    let err = s.execute("page.size", &json!({"width": 8, "height": 6, "origin_x": 100})).unwrap_err();
    assert!(matches!(err, EngineError::BadParams { .. }), "{err:?}");
    assert!(err.to_string().contains("drawing units"), "{err}");
    assert_eq!(snapshot(&s), before);
}

#[test]
fn an_origin_alone_carries_the_shapes_and_the_guides_in_one_undo_step() {
    let mut s = blank_session();
    let a = drop_at(&mut s, 3.0, 4.0);
    run(&mut s, "guide.add", json!({"page": 1, "orientation": "vertical", "at": 2.0}));
    run(&mut s, "guide.add", json!({"page": 1, "orientation": "horizontal", "at": 3.0}));
    let before = snapshot(&s);
    let (start, lines) = (pin(&s, a), guides(&mut s));
    // The size the page has, with its origin 1.5 inches to the right and half an inch down: the contents go 1.5 inches left and half an inch up.
    let answer = run(&mut s, "page.size", json!({"width": 11, "height": 8.5, "origin_x": 1.5, "origin_y": -0.5}));
    assert!(near(answer["width"].as_f64().unwrap(), 11.0) && near(answer["height"].as_f64().unwrap(), 8.5), "{answer}");
    let now = pin(&s, a);
    assert!(near(now.0, start.0 - 1.5) && near(now.1, start.1 + 0.5), "{now:?} from {start:?}");
    let moved = guides(&mut s);
    assert_eq!(lines.len(), 2, "{lines:?}");
    let carried: Vec<(String, f64)> = lines.iter().map(|(way, at)| (way.clone(), if way == "vertical" { at - 1.5 } else { at + 0.5 })).collect();
    assert_eq!(moved.len(), carried.len());
    assert!(carried.iter().zip(&moved).all(|(want, got)| want.0 == got.0 && near(want.1, got.1)), "{lines:?} -> {moved:?}, not {carried:?}");
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1);
    assert_eq!(check_session(&s), Ok(()));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document);
}

#[test]
fn an_origin_of_nothing_is_the_new_size_alone() {
    // The same drawing given the same size twice, once with an origin of nothing: the same answer, the same document and one undo step each.
    let resized = |params: Json| {
        let mut s = blank_session();
        drop_at(&mut s, 3.0, 4.0);
        let before = snapshot(&s);
        let answer = run(&mut s, "page.size", params);
        let after = snapshot(&s);
        assert_eq!(after.undo_steps, before.undo_steps + 1);
        (answer, after.document)
    };
    let alone = resized(json!({"width": 8, "height": 6}));
    let with_origin = resized(json!({"width": 8, "height": 6, "origin_x": 0, "origin_y": 0}));
    assert!(near(alone.0["width"].as_f64().unwrap(), 8.0), "{}", alone.0);
    assert_eq!(with_origin, alone);
}

#[test]
fn a_carry_a_guard_holds_refuses_the_new_size_too_and_changes_nothing() {
    let mut s = blank_session();
    let a = drop_at(&mut s, 3.0, 4.0);
    run(&mut s, "sheet.set_cell", json!({"id": a, "page": 1, "cell": "PinX", "formula": "GUARD(3)"}));
    let before = snapshot(&s);
    // The left edge dragged one inch outwards: the page grows and its contents go one inch right, which the GUARD on the pin forbids.
    let err = s.execute("page.size", &json!({"width": 12, "height": 8.5, "origin_x": -1})).unwrap_err();
    assert!(matches!(err, EngineError::Failed { .. }), "{err:?}");
    assert!(err.to_string().contains("GUARD"), "{err}");
    assert_eq!(snapshot(&s), before, "the size written before the carry is taken back with it");
    // The right edge dragged the same inch carries nothing, and is made.
    run(&mut s, "page.size", json!({"width": 12, "height": 8.5}));
    assert!(near(pin(&s, a).0, 3.0));
}
