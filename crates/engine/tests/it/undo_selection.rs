//! What one Undo of a Delete or a Cut selects again (the Undo):
//! `edit.undo` of such a step answers `selected`, the `ID`s the step was given that exist again, in that order, and `page`. Every other step, and Redo, answer as before (Q2 is open).

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::container::members;
use crate::edit::{drop_shape, id_of};
use crate::protect::{BOTH, a_class_in_a_container, box_at, contain, lock_delete, on_page};
use crate::{blank_session, run, snapshot};

/// The name of the step a command makes.
fn label(cmd: &str) -> &'static str {
    if cmd == "shape.delete" { "Delete" } else { "Cut" }
}

/// What `edit.undo` answers for a step of a Delete or a Cut.
fn restores(cmd: &str, ids: &[u32], page: u32) -> Value {
    json!({"label": label(cmd), "selected": ids, "page": page})
}

fn undo(s: &mut Session) -> Value {
    run(s, "edit.undo", json!({}))
}

fn redo(s: &mut Session) -> Value {
    run(s, "edit.redo", json!({}))
}

/// Runs `cmd` on `ids` of page 1 and takes it back. → what `edit.undo` answers.
fn undone(s: &mut Session, cmd: &str, ids: &[u32]) -> Value {
    let was = snapshot(s);
    run(s, cmd, json!({"ids": ids, "page": 1}));
    assert_eq!(snapshot(s).undo_steps, was.undo_steps + 1, "{cmd}: one undo step");
    let answer = undo(s);
    assert_eq!(snapshot(s).document, was.document, "{cmd}: one Undo gives back exactly the drawing before");
    answer
}

/// First case (F751, F1008): a Classic container round a free rectangle and a locked one, deleted or cut with the container selected alone: one Undo answers the container.
#[test]
fn an_undo_of_a_delete_of_a_container_with_a_locked_member_answers_the_container() {
    for cmd in BOTH {
        let mut s = blank_session();
        let (free, kept) = (box_at(&mut s, 3.0, 4.0), box_at(&mut s, 6.0, 4.0));
        let c = contain(&mut s, &[free, kept]);
        lock_delete(&mut s, &[kept]);
        assert_eq!(undone(&mut s, cmd, &[c]), restores(cmd, &[c], 1), "{cmd}");
        assert!([free, kept, c].iter().all(|id| on_page(&s, *id)), "{cmd}");
        assert_eq!(members(&mut s, c), [free, kept], "{cmd}");
    }
}

/// Second case (F1207): a cross-functional flowchart with one locked lane and a drawn rectangle, seven shapes selected: one Undo answers the same seven,
/// in the order they were given.
#[test]
fn an_undo_of_a_cut_of_seven_shapes_of_a_flowchart_answers_the_same_seven_in_order() {
    let mut s = blank_session();
    let made = run(&mut s, "swimlane.create", json!({"x": 1.0, "y": 8.0, "length": 6.0, "thickness": 1.5, "lanes": 2, "phases": 1}));
    let one = |name: &str| u32::try_from(made[name].as_u64().unwrap()).unwrap();
    let (frame, lane_list, phase_list) = (one("frame"), one("lane_list"), one("phase_list"));
    let lanes = crate::swimlane::ids(&made["lanes"]);
    let phases = crate::swimlane::ids(&made["phases"]);
    let drawn = box_at(&mut s, 9.0, 2.0);
    let seven = [drawn, frame, lane_list, lanes[0], lanes[1], phase_list, phases[0]];
    lock_delete(&mut s, &[lanes[1]]);
    for cmd in BOTH {
        assert_eq!(undone(&mut s, cmd, &seven), restores(cmd, &seven, 1), "{cmd}");
        assert!(seven.iter().all(|id| on_page(&s, *id)), "{cmd}");
    }
}

/// Third case (F1212): one shape of a flowchart selected alone: one Undo answers that shape alone, not the connectors that went with it and came back.
#[test]
fn an_undo_of_a_delete_of_one_shape_of_a_flowchart_answers_that_shape_alone() {
    let mut s = blank_session();
    let first = drop_shape(&mut s, "process", 2.0, 6.0);
    let middle = drop_shape(&mut s, "process", 5.0, 6.0);
    let last = drop_shape(&mut s, "process", 8.0, 6.0);
    let joins: Vec<u32> = [(first, middle), (middle, last)]
        .iter()
        .map(|(from, to)| id_of(&run(&mut s, "connector.add", json!({"from": {"id": from}, "to": {"id": to}}))))
        .collect();
    for cmd in BOTH {
        assert_eq!(undone(&mut s, cmd, &[middle]), restores(cmd, &[middle], 1), "{cmd}");
        assert!(joins.iter().chain(&[first, middle, last]).all(|id| on_page(&s, *id)), "{cmd}");
    }
}

/// The Undo (F1007): a container round a classifier list with one locked item. The step selects the locked item after it, and one Undo gives back every shape
/// with the container alone selected, for a Class that DiaCraft made and for one of a file with the ties the reference writes.
#[test]
fn an_undo_after_the_one_locked_item_of_a_class_in_a_container_stayed_answers_the_container() {
    let (s, c, class, items) = a_class_in_a_container();
    let ours = (s, None, c, class, items);
    let file = crate::classifier_lists::a_class_of_a_file_in_a_container();
    for (mut s, _dir, c, class, items) in [ours, file] {
        let member = items[0];
        lock_delete(&mut s, &[member]);
        for cmd in BOTH {
            let was = snapshot(&s);
            let answer = run(&mut s, cmd, json!({"ids": [c], "page": 1}));
            assert_eq!(answer["selected"], json!([member]), "{cmd}: the answer of the step stays as built: {answer}");
            assert_eq!(undo(&mut s), restores(cmd, &[c], 1), "{cmd}");
            assert_eq!(snapshot(&s).document, was.document, "{cmd}");
            assert!([c, class, member, items[1], items[2]].iter().all(|id| on_page(&s, *id)), "{cmd}");
        }
    }
}

/// The `ID`s given are answered in the order given, each once; the shapes a step did not name are not.
#[test]
fn the_ids_are_answered_in_the_order_the_step_was_given_each_once() {
    let mut s = blank_session();
    let (a, b, other) = (box_at(&mut s, 3.0, 4.0), box_at(&mut s, 6.0, 4.0), box_at(&mut s, 9.0, 4.0));
    for cmd in BOTH {
        assert_eq!(undone(&mut s, cmd, &[b, a, b]), restores(cmd, &[b, a], 1), "{cmd}");
        assert!(on_page(&s, other), "{cmd}");
    }
}

/// A member of a group is a shape the step was given as any other, and it is answered when it exists again.
#[test]
fn a_member_of_a_group_deleted_is_answered_after_the_undo() {
    let mut s = blank_session();
    let (a, b, c) = (box_at(&mut s, 3.0, 4.0), box_at(&mut s, 6.0, 4.0), box_at(&mut s, 3.0, 7.0));
    let group = id_of(&run(&mut s, "shape.group", json!({"ids": [a, b, c], "page": 1})));
    for cmd in BOTH {
        assert_eq!(undone(&mut s, cmd, &[a]), restores(cmd, &[a], 1), "{cmd}");
        assert!(s.document().unwrap().find_shape(diacraft_doc::Owner::Page(1), a).is_some(), "{cmd}");
        assert!(on_page(&s, group), "{cmd}");
    }
}

/// The page answered is the one the step was made on.
#[test]
fn the_page_answered_is_the_one_the_step_was_made_on() {
    let mut s = blank_session();
    let page = id_of(&run(&mut s, "page.add", json!({"name": "Second"})));
    let made = run(&mut s, "shape.drop", json!({"master": "rectangle", "page": page, "x": 3.0, "y": 4.0}));
    let id = id_of(&made);
    for cmd in BOTH {
        run(&mut s, cmd, json!({"ids": [id], "page": page}));
        assert_eq!(undo(&mut s), restores(cmd, &[id], page), "{cmd}");
    }
    // And a step that names no page finds the one that holds the shapes.
    run(&mut s, "shape.delete", json!({"ids": [id]}));
    assert_eq!(undo(&mut s), restores("shape.delete", &[id], page));
}

/// Two steps, two Undos: each answers what its own step was given.
#[test]
fn each_step_keeps_its_own_ids() {
    let mut s = blank_session();
    let (a, b) = (box_at(&mut s, 3.0, 4.0), box_at(&mut s, 6.0, 4.0));
    run(&mut s, "shape.delete", json!({"ids": [a], "page": 1}));
    run(&mut s, "edit.cut", json!({"ids": [b], "page": 1}));
    assert_eq!(undo(&mut s), restores("edit.cut", &[b], 1));
    assert_eq!(undo(&mut s), restores("shape.delete", &[a], 1));
}

/// Redo answers its label alone, and an Undo after it answers the selection again.
#[test]
fn a_redo_answers_no_selection_and_the_undo_after_it_answers_it_again() {
    for cmd in BOTH {
        let mut s = blank_session();
        let a = box_at(&mut s, 3.0, 4.0);
        assert_eq!(undone(&mut s, cmd, &[a]), restores(cmd, &[a], 1), "{cmd}");
        assert_eq!(redo(&mut s), json!({"label": label(cmd)}), "{cmd}");
        assert_eq!(undo(&mut s), restores(cmd, &[a], 1), "{cmd}");
        assert_eq!(redo(&mut s), json!({"label": label(cmd)}), "{cmd}");
    }
}

/// Every other step answers its label alone.
#[test]
fn a_step_that_is_no_delete_or_cut_answers_its_label_alone() {
    let mut s = blank_session();
    let a = box_at(&mut s, 3.0, 4.0);
    run(&mut s, "shape.move", json!({"ids": [a], "dx": 1.0, "dy": 0.0}));
    assert_eq!(undo(&mut s), json!({"label": "Move Object"}));
    let drop = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 6.0, "y": 4.0})));
    assert!(on_page(&s, drop));
    assert_eq!(undo(&mut s), json!({"label": "Drop On Page"}));
    // A delete inside a batch is a step of the batch, which has its own name.
    run(&mut s, "command.batch", json!({"label": "Tidy", "commands": [{"command": "shape.delete", "params": {"ids": [a], "page": 1}}]}));
    assert_eq!(undo(&mut s), json!({"label": "Tidy"}));
}

/// A Delete or a Cut that makes no step leaves the step before it with what it had: a cut of nothing but locked shapes (which still copies) and a copy by `edit.cut`.
#[test]
fn a_cut_that_makes_no_step_leaves_the_step_before_it_as_it_was() {
    let mut s = blank_session();
    let (a, locked) = (box_at(&mut s, 3.0, 4.0), box_at(&mut s, 6.0, 4.0));
    lock_delete(&mut s, &[locked]);
    run(&mut s, "shape.move", json!({"ids": [a], "dx": 1.0, "dy": 0.0}));
    run(&mut s, "edit.cut", json!({"ids": [locked], "page": 1}));
    run(&mut s, "edit.cut", json!({"ids": [a], "page": 1, "copy_only": true}));
    assert_eq!(undo(&mut s), json!({"label": "Move Object"}));
}
