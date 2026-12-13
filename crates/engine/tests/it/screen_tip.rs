//! Editing, inheritance and storage of a shape's hover tip.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::native_common::Dir;
use crate::{blank_session, run};

const WORDS: &str = "  “Inlet” & \"return\"\nCheck first.  ";

fn rectangle(s: &mut Session) -> u64 {
    run(s, "shape.drop", json!({"page": 1, "master": "rectangle", "x": 3, "y": 3}))["id"].as_u64().unwrap()
}

fn tip(s: &mut Session, id: u64) -> Value {
    run(s, "shape.screen_tip", json!({"id": id, "page": 1}))
}

fn set(s: &mut Session, id: u64, text: &str) -> Value {
    run(s, "shape.set_screen_tip", json!({"id": id, "page": 1, "text": text}))
}

#[test]
fn a_screen_tip_is_set_changed_cleared_and_undone() {
    let mut s = blank_session();
    let id = rectangle(&mut s);
    assert_eq!(tip(&mut s, id)["text"], "");
    let steps = s.history().unwrap().undo_len();
    assert_eq!(set(&mut s, id, WORDS)["changed"], true);
    assert_eq!(tip(&mut s, id)["text"], WORDS);
    assert_eq!(s.history().unwrap().undo_len(), steps + 1);
    assert_eq!(set(&mut s, id, WORDS)["changed"], false, "same text is no edit");
    assert_eq!(s.history().unwrap().undo_len(), steps + 1);
    assert_eq!(set(&mut s, id, "changed")["changed"], true);
    assert_eq!(set(&mut s, id, "")["changed"], true);
    assert_eq!(tip(&mut s, id)["text"], "");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(tip(&mut s, id)["text"], "changed");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(tip(&mut s, id)["text"], WORDS);
}

#[test]
fn an_invalid_or_guarded_screen_tip_is_refused_without_an_edit() {
    let mut s = blank_session();
    let id = rectangle(&mut s);
    for (text, words) in [("bad\0text".to_owned(), "control"), ("a".repeat(4_097), "at most")] {
        let steps = s.history().unwrap().undo_len();
        let error = s.execute("shape.set_screen_tip", &json!({"page": 1, "id": id, "text": text})).unwrap_err();
        assert!(error.to_string().contains(words), "{error}");
        assert_eq!(s.history().unwrap().undo_len(), steps);
    }
    set(&mut s, id, "before");
    run(&mut s, "sheet.set_cell", json!({"page": 1, "id": id, "cell": "Comment", "formula": "=GUARD(\"read me\")"}));
    let steps = s.history().unwrap().undo_len();
    let error = s.execute("shape.set_screen_tip", &json!({"page": 1, "id": id, "text": "try again"})).unwrap_err();
    assert!(error.to_string().contains("GUARD"), "{error}");
    assert_eq!(s.history().unwrap().undo_len(), steps);
    assert_eq!(tip(&mut s, id)["text"], "read me");
}

#[test]
fn clearing_an_inherited_tip_keeps_an_empty_local_value_and_undo_restores_the_master() {
    use diacraft_doc::{Cell, CellAddr, CellEdit, Owner, ShapeRef, SheetRef, Value, WriteOrigin};

    let mut s = blank_session();
    let made = run(&mut s, "shape.drop", json!({"page": 1, "master": "rectangle", "x": 3, "y": 3}));
    let id = made["id"].as_u64().unwrap();
    let master = u32::try_from(made["master"].as_u64().unwrap()).unwrap();
    let sheet = SheetRef::Shape(ShapeRef::top(Owner::Master(master), 0));
    s.edit("Give the rectangle master a tip", |doc| {
        doc.write_cell(
            &sheet,
            &CellAddr::direct("Comment"),
            CellEdit::Cell(Cell::constant(Value::from_text("master tip")).with_unit("STR")),
            WriteOrigin::Automation,
        )
        .unwrap();
        Ok(())
    })
    .unwrap();

    assert_eq!(tip(&mut s, id)["text"], "master tip");
    assert_eq!(set(&mut s, id, "")["changed"], true);
    assert_eq!(tip(&mut s, id)["text"], "");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(tip(&mut s, id)["text"], "master tip");
}

#[test]
fn a_screen_tip_survives_model_and_splice_saves() {
    let dir = Dir::new();
    for extension in ["diacraft", "vsdx", "odg"] {
        let path = dir.path(&format!("screen-tip.{extension}"));
        let mut s = blank_session();
        let id = rectangle(&mut s);
        set(&mut s, id, WORDS);
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut reopened = Session::isolated();
        run(&mut reopened, "file.open", json!({"path": path}));
        assert_eq!(tip(&mut reopened, id)["text"], WORDS, "{extension}: model save");
        set(&mut reopened, id, "another tip");
        run(&mut reopened, "file.save", json!({}));
        run(&mut reopened, "file.open", json!({"path": path}));
        assert_eq!(tip(&mut reopened, id)["text"], "another tip", "{extension}: save in place");
    }
}

#[test]
fn a_screen_tip_is_not_painted_into_an_export() {
    let dir = Dir::new();
    let mut s = blank_session();
    let id = rectangle(&mut s);
    let tip_text = "THIS SCREEN TIP MUST NOT PRINT";
    set(&mut s, id, tip_text);
    let path = dir.path("drawing.svg");
    run(&mut s, "file.export", json!({"path": path, "page": 1}));
    let svg = std::fs::read_to_string(path).unwrap();
    assert!(!svg.contains(tip_text));
}

#[test]
fn the_direct_read_the_window_uses_gives_what_the_query_answers_and_marks_a_cut() {
    use diacraft_engine::draw::screen_tip::{MAX_BYTES, read};

    let mut s = blank_session();
    let id = rectangle(&mut s);
    let shape = u32::try_from(id).unwrap();
    let held = read(s.document().unwrap(), 1, shape).unwrap();
    assert_eq!((held.text.as_str(), held.truncated), ("", false));
    set(&mut s, id, "Pump 3");
    let held = read(s.document().unwrap(), 1, shape).unwrap();
    assert_eq!(held.text, tip(&mut s, id)["text"].as_str().unwrap());
    assert!(read(s.document().unwrap(), 1, 9_999).is_err(), "a shape that is not there has no tip");
    // A cell a file holds longer than a tip may be: read cut at a character boundary, and said so.
    let long = "é".repeat(MAX_BYTES / 2 + 100);
    run(&mut s, "sheet.set_cell", json!({"page": 1, "id": id, "cell": "Comment", "formula": format!("=\"{long}\"")}));
    let held = read(s.document().unwrap(), 1, shape).unwrap();
    assert!(held.truncated && held.text.len() <= MAX_BYTES && held.text.chars().all(|c| c == 'é'), "{} bytes", held.text.len());
    assert_eq!(tip(&mut s, id)["truncated"], true);
}

/// The cap is in bytes and the refused characters are those no XML document holds, each refused in words with nothing changed: 4,096 bytes of two-byte characters pass and
/// one more byte does not; a tab and a line feed pass; a carriage return, DEL, a control of the C1 range, U+FFFE and U+FFFF are refused.
#[test]
fn the_cap_counts_bytes_and_only_a_tab_and_a_line_feed_of_the_controls_pass() {
    let mut s = blank_session();
    let id = rectangle(&mut s);
    let full = "é".repeat(2_048);
    assert_eq!(full.len(), 4_096);
    assert_eq!(set(&mut s, id, &full)["changed"], true);
    assert_eq!(tip(&mut s, id)["truncated"], false);
    assert_eq!(set(&mut s, id, "Check\tfirst\nthen open")["changed"], true);
    let before = s.history().unwrap().undo_len();
    let over = format!("{full}a");
    let bad = ["line\r\nend", "DEL\u{7f}", "next\u{85}line", "not\u{fffe}a character", "not\u{ffff}either", over.as_str()];
    for text in bad {
        let error = s.execute("shape.set_screen_tip", &json!({"page": 1, "id": id, "text": text})).unwrap_err();
        let words = error.to_string();
        assert!(words.contains("control characters") || words.contains("at most 4096 bytes"), "{text:?}: {words}");
        assert_eq!(s.history().unwrap().undo_len(), before, "{text:?}");
        assert_eq!(tip(&mut s, id)["text"], "Check\tfirst\nthen open", "{text:?}");
    }
}

/// A call that names no shape there, or gives no text, is refused in words and changes nothing; the query of a shape that is not there is refused too.
#[test]
fn a_missing_shape_or_text_is_refused_in_words() {
    let mut s = blank_session();
    let id = rectangle(&mut s);
    let before = s.history().unwrap().undo_len();
    for params in [
        json!({"page": 1, "id": 9_999, "text": "tip"}),
        json!({"page": 1, "id": id}),
        json!({"page": 1, "id": id, "text": 3}),
        json!({"page": 1, "text": "tip"}),
        json!({"page": 99, "id": id, "text": "tip"}),
    ] {
        let error = s.execute("shape.set_screen_tip", &params).unwrap_err();
        assert!(!error.to_string().is_empty(), "{params}");
        assert_eq!(s.history().unwrap().undo_len(), before, "{params}");
    }
    assert!(s.execute("shape.screen_tip", &json!({"page": 1, "id": 9_999})).is_err());
    assert_eq!(tip(&mut s, id)["text"], "");
}

/// A shape on a locked layer keeps its tip, which a program can still read.
#[test]
fn a_shape_on_a_locked_layer_refuses_a_new_tip_and_its_tip_can_be_read() {
    let mut s = blank_session();
    let id = rectangle(&mut s);
    set(&mut s, id, "Pump 3");
    run(&mut s, "layer.add", json!({"name": "Frozen"}));
    run(&mut s, "layer.assign", json!({"ids": [id], "layers": ["Frozen"]}));
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    let before = s.history().unwrap().undo_len();
    let error = s.execute("shape.set_screen_tip", &json!({"page": 1, "id": id, "text": "Pump 4"})).unwrap_err();
    assert!(error.to_string().contains("Frozen"), "{error}");
    assert_eq!(s.history().unwrap().undo_len(), before);
    assert_eq!(tip(&mut s, id)["text"], "Pump 3");
}

/// Redo puts back the tip Undo took away, and a member of a group has a tip of its own, apart from the group's.
#[test]
fn redo_puts_a_tip_back_and_a_member_of_a_group_has_its_own() {
    let mut s = blank_session();
    let first = rectangle(&mut s);
    let second = run(&mut s, "shape.drop", json!({"page": 1, "master": "rectangle", "x": 6, "y": 3}))["id"].as_u64().unwrap();
    set(&mut s, first, "Valve 1");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(tip(&mut s, first)["text"], "");
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(tip(&mut s, first)["text"], "Valve 1");
    let group = run(&mut s, "shape.group", json!({"page": 1, "ids": [first, second]}))["id"].as_u64().unwrap();
    set(&mut s, group, "Skid A");
    set(&mut s, second, "Valve 2");
    assert_eq!(tip(&mut s, group)["text"], "Skid A");
    assert_eq!(tip(&mut s, first)["text"], "Valve 1");
    assert_eq!(tip(&mut s, second)["text"], "Valve 2");
}

/// An `.odg` finds a group's data by the group's name, so a tip given to a group the file holds with no name refuses the save in words that say the ways out, with
/// the file as it was; a tip of a member, and the group's tip in a `.diacraft` file, are kept.
#[test]
fn a_tip_of_an_odg_group_with_no_name_refuses_the_save_in_words_and_a_diacraft_file_keeps_it() {
    use crate::odg_build::{Dir as OdgDir, Drawing, open_bytes_in, rect};

    let [a, b] = [("A", 1.0), ("B", 4.0)].map(|(name, x)| rect(name, (x, 1.0, 2.0, 1.0), ""));
    let bytes = Drawing::new().page(&format!("<draw:g>{a}{b}</draw:g>")).bytes();
    let dir = OdgDir::new();
    let tip_of = |s: &mut Session, page: u32, id: u32| run(s, "shape.screen_tip", json!({"id": id, "page": page}))["text"].clone();

    let mut s = open_bytes_in(&dir, "group.odg", &bytes);
    let page = s.document().unwrap().pages.get(0).unwrap();
    let shape = page.shapes.get(0).unwrap();
    let (page, group, member) = (page.id, shape.id, shape.children.get(0).unwrap().id);
    run(&mut s, "shape.set_screen_tip", json!({"page": page, "id": group, "text": "Skid A"}));
    let said = s.execute("file.save", &json!({})).unwrap_err().to_string();
    assert!(said.contains("the group with no name numbered 1") && said.contains("use Save As for a .diacraft file"), "{said}");
    assert_eq!(dir.read("group.odg"), bytes, "nothing was written");
    let kept = dir.path("group.diacraft");
    run(&mut s, "file.save_as", json!({ "path": kept }));
    let mut reopened = Session::isolated();
    run(&mut reopened, "file.open", json!({ "path": kept }));
    assert_eq!(tip_of(&mut reopened, page, group), "Skid A");

    let mut s = open_bytes_in(&dir, "member.odg", &bytes);
    run(&mut s, "shape.set_screen_tip", json!({"page": page, "id": member, "text": "Pump 3"}));
    run(&mut s, "file.save", json!({}));
    let mut reopened = Session::isolated();
    run(&mut reopened, "file.open", json!({"path": dir.path("member.odg")}));
    assert_eq!(tip_of(&mut reopened, page, member), "Pump 3");
}
