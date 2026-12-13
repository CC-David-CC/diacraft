//! Apply after Linking Data to Shapes, the drawing's own setting (`data_graphic.after_link`), through `Session::execute` as
//! the control channel, the CLI and MCP call it. What the setting does to a link is held by `data_linking.rs`.

use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::native_common::Dir;
use crate::{blank_session, check_session, run, snapshot};

/// Whether the drawing gives a shape a data graphic when it is linked, as the window's check mark reads it.
fn is_on(s: &Session) -> bool {
    // The document sheet's cell, on when the drawing has none.
    s.document()
        .is_some_and(|d| d.sheet.cell("DataGraphicAfterLink").and_then(|c| c.value.as_ref()).and_then(|v| v.number()).is_none_or(|n| n != 0.0))
}

fn undo_steps(s: &Session) -> usize {
    s.history().map_or(0, |h| h.undo_len())
}

fn definitions(s: &mut Session) -> Vec<Json> {
    run(s, "data_graphic.list", json!({}))["definitions"].as_array().expect("`definitions` is a list").clone()
}

fn refused(s: &mut Session, params: Json) -> String {
    let before = snapshot(s);
    let error = s.execute("data_graphic.after_link", &params).expect_err("the call is refused");
    assert_eq!(snapshot(s), before, "a refused call changes nothing");
    error.to_string()
}

#[test]
fn a_new_drawing_has_the_setting_on_and_the_command_turns_it_off_and_on_one_step_each() {
    let mut s = blank_session();
    assert!(is_on(&s), "a drawing with no cell has it on");
    let steps = undo_steps(&s);

    let off = run(&mut s, "data_graphic.after_link", json!({"on": false}));
    assert_eq!((off["on"].clone(), off["changed"].clone()), (json!(false), json!(true)));
    assert!(!is_on(&s));
    assert_eq!(undo_steps(&s), steps + 1, "one undo step");

    let on = run(&mut s, "data_graphic.after_link", json!({"on": true}));
    assert_eq!((on["on"].clone(), on["changed"].clone()), (json!(true), json!(true)));
    assert!(is_on(&s));
    assert_eq!(undo_steps(&s), steps + 2);

    run(&mut s, "edit.undo", json!({}));
    assert!(!is_on(&s), "undo gives the setting back as it was");
    run(&mut s, "edit.redo", json!({}));
    assert!(is_on(&s));
}

#[test]
fn a_call_that_changes_nothing_is_no_undo_step_and_without_on_the_setting_is_switched() {
    let mut s = blank_session();
    let steps = undo_steps(&s);
    let same = run(&mut s, "data_graphic.after_link", json!({"on": true}));
    assert_eq!((same["on"].clone(), same["changed"].clone()), (json!(true), json!(false)));
    assert_eq!(undo_steps(&s), steps, "no step for what is so already");

    let switched = run(&mut s, "data_graphic.after_link", json!({}));
    assert_eq!((switched["on"].clone(), switched["changed"].clone()), (json!(false), json!(true)));
    assert!(!is_on(&s));
    let back = run(&mut s, "data_graphic.after_link", json!({}));
    assert_eq!(back["on"], json!(true));
    assert!(is_on(&s));
    assert_eq!(undo_steps(&s), steps + 2);
}

#[test]
fn a_value_that_is_no_truth_is_refused_in_words() {
    let mut s = blank_session();
    for params in [json!({"on": "yes"}), json!({"on": 1})] {
        let why = refused(&mut s, params);
        assert!(why.contains("on"), "the refusal names the parameter: {why}");
    }
}

#[test]
fn the_setting_goes_through_a_save_and_the_definitions_stay() {
    let dir = Dir::new();
    let mut s = blank_session();
    run(&mut s, "data_graphic.define", json!({"name": "Status", "items": [{"type": "text", "field": "{Name}"}]}));
    run(&mut s, "data_graphic.after_link", json!({"on": false}));
    let before = definitions(&mut s);
    for name in ["drawing.diacraft", "drawing.vsdx"] {
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut opened = blank_session();
        run(&mut opened, "file.open", json!({"path": path}));
        assert!(!is_on(&opened), "{name}: the setting stays off");
        assert_eq!(definitions(&mut opened), before, "{name}");
        check_session(&opened).unwrap();
    }
}
