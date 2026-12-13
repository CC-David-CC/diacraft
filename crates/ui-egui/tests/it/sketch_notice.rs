//! What `document.sketch` says of the shapes that keep their own sketch setting is in the status bar ((d)).

use serde_json::json;

use crate::editing::edit_window;
use crate::support::{Window, run_command};

/// A rectangle on page 1 that holds `SketchEnabled` of its own.
fn sketched_by_itself(w: &mut Window, x: f64) {
    let dropped = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": x, "y": 3.0})).unwrap();
    let id = dropped["id"].as_u64().unwrap();
    run_command(w, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "SketchEnabled", "formula": "1"}));
}

fn says_sketch(w: &Window) -> Option<String> {
    w.state().notice().filter(|words| words.contains("sketch")).map(str::to_owned)
}

#[test]
fn the_status_bar_says_how_many_shapes_keep_their_own_setting() {
    let mut w = edit_window([1200.0, 800.0]);
    run_command(&mut w, "document.sketch", json!({"on": true}));
    assert_eq!(says_sketch(&w), None, "nothing is kept in a drawing with no shape");

    sketched_by_itself(&mut w, 2.0);
    run_command(&mut w, "document.sketch", json!({"on": false}));
    assert_eq!(says_sketch(&w).as_deref(), Some("1 shape keeps its own sketch setting"));

    sketched_by_itself(&mut w, 6.0);
    run_command(&mut w, "document.sketch", json!({"on": true}));
    run_command(&mut w, "document.sketch", json!({"on": false}));
    assert_eq!(says_sketch(&w).as_deref(), Some("2 shapes keep their own sketch setting"));
}
