//! **LOCKCELL** (owner ruling, 2026-12-06 00:54 UTC, Q-LOCKCELL (b): the reference's cell is read, and both are written): Lock Container is the reference's `User.msvSDContainerLocked`,
//! else DiaCraft's `User.DiaCraftContainerLock`, and Lock Container writes both. A cross-functional flowchart's frame holds TRUE in both, as the reference's master does (census
//! F1242), and its lock holds none of the flowchart's own shapes: the lists, the lanes, the phases and what the lanes hold
//! (observed, census; owner ruling, 2026-12-06, Q-LOCKFRAME (a)).

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Owner, Resolver, RowKey, Shape, SheetRef, Value};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::container::{add_container, boxed, info, members, ties};
use crate::edit::{doc, drop_shape};
use crate::odg_build::Dir;
use crate::protect::{
    BOTH, Chart, a_chart, a_chart_with_no_phases, box_at, drop_in, lock_delete, locked_container_words, on_page, one, put_ties, refused, set,
};
use crate::swimlane_cells::{master, model, of_master, opened, sample, shape_at, tied, typed};
use crate::{blank_session, run};

const THEIRS: &str = "msvSDContainerLocked";
const OURS: &str = "DiaCraftContainerLock";

/// The number the `User` row `row` of the shape `id` holds, its own or inherited; `None` when it has no such row.
fn cell_of(s: &Session, id: u32, row: &str) -> Option<f64> {
    let d = doc(s);
    let at = SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}")));
    let found = Resolver::new(d).resolve(&at, &CellAddr::in_row("User", None, RowKey::name(row), "Value"))?;
    found.value.cell?.value.as_ref()?.number()
}

/// (the reference's cell, DiaCraft's own) of the shape `id`.
fn both(s: &Session, id: u32) -> (Option<f64>, Option<f64>) {
    (cell_of(s, id, THEIRS), cell_of(s, id, OURS))
}

const ON: (Option<f64>, Option<f64>) = (Some(1.0), Some(1.0));
const OFF: (Option<f64>, Option<f64>) = (Some(0.0), Some(0.0));

fn locked(s: &mut Session, id: u32) -> bool {
    info(s, &[id])[0]["locked"].as_bool().unwrap()
}

/// Gives the shape a `User` row holding `value`, a truth value as the reference writes one (`BOOL`) when `truth` is set.
fn with_row(mut shape: Shape, row: &str, value: &str, truth: bool) -> Shape {
    let cell = Cell::constant(Value::from_text(value));
    let cell = if truth { cell.with_unit("BOOL") } else { cell };
    Arc::make_mut(&mut shape.sheet).set_cell(&CellAddr::in_row("User", None, RowKey::name(row), "Value"), cell).unwrap();
    shape
}

/// A container 1 that holds the rectangle 2, in a file: `theirs` and `ours` are what the two lock cells hold, a row left out where `None`. With `inherited`, `theirs` is a cell of
/// the container's master and the instance holds none of its own.
fn a_files_container(inherited: bool, theirs: Option<&str>, ours: Option<&str>) -> Document {
    let mut c = tied(typed(shape_at(1, (1.0, 5.0, 6.0, 9.0)), "Container"), &[(1, &[2])]);
    let mut masters = Vec::new();
    if inherited {
        let mut m = master(1, Some("Stock"), "Container");
        let shape = with_row((**m.shapes.get(0).unwrap()).clone(), THEIRS, theirs.expect("an inherited cell has a value"), true);
        m.shapes = diacraft_doc::SharedVec::from_vec(vec![Arc::new(shape)]);
        masters.push(m);
        c = of_master(c, 1);
    } else if let Some(v) = theirs {
        c = with_row(c, THEIRS, v, true);
    }
    if let Some(v) = ours {
        c = with_row(c, OURS, v, false);
    }
    model(vec![c, tied(shape_at(2, (2.0, 6.0, 3.0, 7.0)), &[(4, &[1])])], masters)
}

fn reopened(path: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    s
}

/// Q-LOCKCELL: a container that the reference locked, by its cell alone, its own or its master's, opens locked: its member cannot be deleted. Opening writes nothing, and Lock
/// Container then writes both cells.
#[test]
fn a_container_the_reference_locked_by_its_cell_alone_opens_locked() {
    for inherited in [false, true] {
        let (mut s, _dir, path) = opened(&a_files_container(inherited, Some("1"), None));
        assert!(locked(&mut s, 1), "inherited {inherited}");
        assert_eq!(both(&s, 1), (Some(1.0), None), "inherited {inherited}: opening writes nothing");
        for cmd in BOTH {
            let words = refused(&mut s, cmd, json!({"ids": [2], "page": 1}));
            assert!(
                words.contains(&locked_container_words(2, 1, if cmd == "shape.delete" { "deleted" } else { "cut" })),
                "{inherited} {cmd}: {words}"
            );
        }
        assert_eq!(
            run(&mut s, "container.lock", json!({"ids": [1]}))["locked"],
            false,
            "inherited {inherited}: it toggles from the reference's cell"
        );
        assert_eq!(both(&s, 1), OFF, "inherited {inherited}");
        run(&mut s, "file.save", json!({}));
        let mut back = reopened(&path);
        assert_eq!(both(&back, 1), OFF, "inherited {inherited}: saved into the file");
        run(&mut back, "shape.delete", json!({"ids": [2], "page": 1}));
        assert!(!on_page(&back, 2));
    }
}

/// Q-LOCKCELL: where the two cells differ (the reference changed its own after DiaCraft wrote both), the reference's cell wins, and opening leaves both as read.
#[test]
fn where_the_two_cells_of_a_file_differ_the_references_wins() {
    for (theirs, ours, on) in [("0", "1", false), ("1", "0", true)] {
        let (mut s, _dir, _path) = opened(&a_files_container(false, Some(theirs), Some(ours)));
        assert_eq!(locked(&mut s, 1), on, "{theirs} {ours}");
        let want = |v: &str| Some(v.parse::<f64>().unwrap());
        assert_eq!(both(&s, 1), (want(theirs), want(ours)), "{theirs} {ours}: as read");
        if on {
            refused(&mut s, "shape.delete", json!({"ids": [2], "page": 1}));
        } else {
            run(&mut s, "shape.delete", json!({"ids": [2], "page": 1}));
        }
    }
    // A container with DiaCraft's cell alone is read by it.
    let (mut s, _dir, _path) = opened(&a_files_container(false, None, Some("1")));
    assert!(locked(&mut s, 1));
}

/// Q-LOCKCELL: a lock DiaCraft sets is written in both cells and comes back from a saved drawing in each format, and so does its removal.
#[test]
fn a_lock_diacraft_sets_is_written_in_both_cells_and_saved() {
    for ext in ["diacraft", "vsdx", "odg"] {
        let mut s = blank_session();
        let a = drop_shape(&mut s, "rectangle", 3.0, 4.0);
        let c = add_container(&mut s, json!({"ids": [a], "heading": "Stage"}));
        assert_eq!(run(&mut s, "container.lock", json!({"ids": [c]}))["locked"], true);
        assert_eq!(both(&s, c), ON, "{ext}");
        let dir = Dir::new();
        let first = dir.path(&format!("locked.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": first }));
        let mut back = reopened(&first);
        assert_eq!((locked(&mut back, c), both(&back, c)), (true, ON), "{ext}: saved and reopened");
        run(&mut back, "container.lock", json!({"ids": [c], "locked": false}));
        assert_eq!(both(&back, c), OFF, "{ext}");
        let second = dir.path(&format!("unlocked.{ext}"));
        run(&mut back, "file.save_as", json!({ "path": second }));
        let mut again = reopened(&second);
        assert_eq!((locked(&mut again, c), both(&again, c)), (false, OFF), "{ext}: and unlocked again");
    }
}

/// Q-LOCKCELL: a classifier is read by the same cells as every container: under the reference's cell its items cannot be deleted.
#[test]
fn a_class_the_references_cell_locks_loses_no_item() {
    let mut s = blank_session();
    let class = u32::try_from(run(&mut s, "shape.drop", json!({"master": "uml-class.class", "page": 1, "x": 4.0, "y": 6.0}))["id"].as_u64().unwrap())
        .unwrap();
    let item = crate::swimlane::codes(doc(&s), class)[&2][0];
    run(&mut s, "sheet.add_row", json!({"id": class, "page": 1, "section": "User", "name": "msvSDContainerLocked"}));
    set(&mut s, class, "User.msvSDContainerLocked", "TRUE");
    let words = refused(&mut s, "shape.delete", json!({"ids": [item], "page": 1}));
    assert!(words.contains(&locked_container_words(item, class, "deleted")), "{words}");
}

/// Q-LOCKCELL: every cross-functional flowchart DiaCraft makes holds TRUE in both cells of its frame, saved too; its lists, lanes and phases and a BPMN pool's frame do not.
#[test]
fn a_flowcharts_frame_holds_true_in_both_cells() {
    let (mut s, c) = a_chart(2);
    assert_eq!((locked(&mut s, c.d), both(&s, c.d)), (true, ON), "swimlane.create");
    assert_eq!(info(&mut s, &[c.d])[0]["lock_fixed"], true);
    for id in [c.l, c.lanes[0], c.s, c.phases[0]] {
        assert_eq!((locked(&mut s, id), cell_of(&s, id, THEIRS)), (false, Some(0.0)), "{id}");
    }
    let dir = Dir::new();
    let path = dir.path("chart.vsdx");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let mut back = reopened(&path);
    assert_eq!((locked(&mut back, c.d), both(&back, c.d)), (true, ON), "saved and reopened");

    let mut s = blank_session();
    run(&mut s, "shape.drop", json!({"master": "xfunc.swimlane", "page": 1, "x": 4.0, "y": 6.0}));
    let frame = one(&crate::swimlane::structure(&mut s), "frame");
    assert_eq!(both(&s, frame), ON, "a Swimlane dropped on a blank page");

    let mut s = blank_session();
    let lone = one(&run(&mut s, "shape.drop", json!({"master": "xfunc.frame", "page": 1, "x": 4.0, "y": 6.0})), "id");
    assert_eq!(both(&s, lone), ON, "the hidden frame a program drops by its id");

    let mut s = blank_session();
    let pool = one(&run(&mut s, "shape.drop", json!({"master": "bpmn.pool", "page": 1, "x": 4.0, "y": 5.0})), "id");
    assert_eq!((locked(&mut s, pool), cell_of(&s, pool, THEIRS)), (false, Some(0.0)), "a BPMN pool");
}

/// How the frame's lock cells are set before a case runs: as DiaCraft made the frame, written on by a ShapeSheet write, or written off.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Frame {
    AsMade,
    On,
    Off,
}

/// A fresh flowchart of two lanes and two phases with a rectangle in each lane, its frame's cells set as `frame` says. → (session, the flowchart, X in A, Y in B)
fn a_chart_with_shapes(frame: Frame) -> (Session, Chart, u32, u32) {
    let (mut s, c) = a_chart(2);
    let x = drop_in(&mut s, c.lanes[0], 0.4);
    let y = drop_in(&mut s, c.lanes[1], 0.6);
    if frame != Frame::AsMade {
        let on = frame == Frame::On;
        set(&mut s, c.d, "User.msvSDContainerLocked", if on { "TRUE" } else { "FALSE" });
        set(&mut s, c.d, "User.DiaCraftContainerLock", if on { "1" } else { "0" });
        assert_eq!(locked(&mut s, c.d), on, "the fixture");
    }
    (s, c, x, y)
}

/// What an edit left of the page: each shape by its `ID`, with its box (to a millionth of an inch) and its ties.
type Left = BTreeMap<u32, ([i64; 4], String)>;

/// What an edit did and what it left.
type Done = (Result<(), String>, Left);

/// An edit of a flowchart: the session, the flowchart, and a rectangle in each of its two lanes.
type EditFn = dyn Fn(&mut Session, &Chart, u32, u32) -> Result<(), String>;

/// The shapes of page 1 by their `ID`s, each with its box and its ties: what an edit left.
fn left(s: &Session) -> Left {
    let page = doc(s).pages.iter().find(|p| !p.background).unwrap();
    page.shapes
        .iter()
        .map(|shape| {
            let b = boxed(doc(s), shape.id);
            let six = |v: f64| (v * 1.0e6).round() as i64;
            (shape.id, ([six(b.0), six(b.1), six(b.2), six(b.3)], ties(doc(s), shape.id)))
        })
        .collect()
}

/// What `edit` does to a fresh flowchart whose frame is set as `frame` says: whether it was done and what it left, the frame's own lock cells aside.
fn outcome(frame: Frame, edit: &EditFn) -> Done {
    let (mut s, c, x, y) = a_chart_with_shapes(frame);
    let done = edit(&mut s, &c, x, y);
    (done, left(&s))
}

fn try_edit(s: &mut Session, id: &str, params: Json) -> Result<(), String> {
    s.execute(id, &params).map(|_| ()).map_err(|e| e.to_string())
}

type Edit = Box<EditFn>;

/// A delete and a cut of each selection of the flowchart's own shapes that the lock rules know, with the locks that make them choose.
fn removals() -> Vec<(String, Edit)> {
    type Pick = fn(&mut Session, &Chart, u32, u32) -> Vec<u32>;
    let picks: [(&str, Pick); 12] = [
        ("a lane", |_, c, _, _| vec![c.lanes[0]]),
        ("a shape in a lane", |_, _, x, _| vec![x]),
        ("the list of lanes", |_, c, _, _| vec![c.l]),
        ("the list of phases", |_, c, _, _| vec![c.s]),
        ("a phase", |_, c, _, _| vec![c.phases[0]]),
        ("the frame", |_, c, _, _| vec![c.d]),
        ("everything", |_, c, x, y| c.all().into_iter().chain([x, y]).collect()),
        ("the list with a locked shape in a free lane", |s, c, x, _| {
            lock_delete(s, &[x]);
            vec![c.l]
        }),
        ("a list with its own lock and a locked lane", |s, c, _, _| {
            lock_delete(s, &[c.l, c.lanes[1]]);
            vec![c.l]
        }),
        ("the frame with its own lock", |s, c, _, _| {
            lock_delete(s, &[c.d]);
            vec![c.d]
        }),
        ("the frame and its list with a locked lane", |s, c, x, y| {
            run(s, "shape.delete", json!({"ids": [x, y], "page": 1}));
            lock_delete(s, &[c.lanes[1]]);
            vec![c.d, c.l]
        }),
        ("the frame with its own lock and a locked lane", |s, c, _, _| {
            lock_delete(s, &[c.d, c.lanes[1]]);
            vec![c.d]
        }),
    ];
    let mut out: Vec<(String, Edit)> = Vec::new();
    for (what, pick) in picks {
        for cmd in BOTH {
            out.push((
                format!("{cmd} {what}"),
                Box::new(move |s: &mut Session, c: &Chart, x: u32, y: u32| {
                    let ids = pick(s, c, x, y);
                    try_edit(s, cmd, json!({"ids": ids, "page": 1}))
                }),
            ));
        }
    }
    out
}

/// Q-LOCKCELL with Q-LOCKFRAME (a): the frame's lock, as made, written on or written off, makes no difference to what a Delete or a Cut of the flowchart's own shapes does.
#[test]
fn the_frames_lock_asks_nothing_of_a_delete_or_a_cut_of_the_flowcharts_own_shapes() {
    for (what, edit) in removals() {
        let off = outcome(Frame::Off, &edit);
        for frame in [Frame::AsMade, Frame::On] {
            assert_eq!(outcome(frame, &edit), off, "{what}, the frame {frame:?}");
        }
    }
    // The list of two free lanes selected takes the whole flowchart (census), the lock on its frame notwithstanding.
    let (mut s, c) = a_chart(2);
    run(&mut s, "shape.delete", json!({"ids": [c.l], "page": 1}));
    assert!(c.all().into_iter().all(|id| !on_page(&s, id)));
}

/// Q-LOCKCELL with Q-LOCKFRAME (a), the other lock rules: a move of a list or of a shape in a lane, a lane inserted, a Separator that splits the phase and a Disband do the same
/// whether the frame's lock is on or off.
#[test]
fn the_frames_lock_holds_none_of_the_flowcharts_own_shapes_in_a_move_a_disband_or_an_insert() {
    let edits: Vec<(&str, Edit)> = vec![
        (
            "the list of lanes moved away",
            Box::new(|s: &mut Session, c: &Chart, _: u32, _: u32| try_edit(s, "shape.move", json!({"ids": [c.l], "dx": 0.0, "dy": -5.0}))),
        ),
        (
            "the list of phases moved away and back",
            Box::new(|s: &mut Session, c: &Chart, _: u32, _: u32| {
                try_edit(s, "shape.move", json!({"ids": [c.s], "dx": 0.0, "dy": -5.0}))?;
                try_edit(s, "shape.move", json!({"ids": [c.s], "dx": 0.0, "dy": 5.0}))
            }),
        ),
        (
            "a shape moved out of its lane",
            Box::new(|s: &mut Session, _: &Chart, x: u32, _: u32| try_edit(s, "shape.move", json!({"ids": [x], "dx": 0.0, "dy": -5.0}))),
        ),
        ("a lane inserted", Box::new(|s: &mut Session, c: &Chart, _: u32, _: u32| try_edit(s, "swimlane.insert", json!({"lane": c.lanes[0]})))),
        ("a disband", Box::new(|s: &mut Session, c: &Chart, _: u32, _: u32| try_edit(s, "container.disband", json!({"ids": [c.d]})))),
        (
            "a container put round the list",
            Box::new(|s: &mut Session, c: &Chart, _: u32, _: u32| try_edit(s, "container.add", json!({"ids": [c.l]}))),
        ),
    ];
    for (what, edit) in edits {
        let off = outcome(Frame::Off, &edit);
        assert!(off.0.is_ok(), "{what}: {:?}", off.0);
        for frame in [Frame::AsMade, Frame::On] {
            assert_eq!(outcome(frame, &edit), off, "{what}, the frame {frame:?}");
        }
    }
    // A flowchart with no phases takes its list of phases when a Separator is dropped.
    let (mut s, frame, _, lanes) = a_chart_with_no_phases(2);
    assert!(locked(&mut s, frame), "the fixture");
    let (x0, y0, x1, y1) = boxed(doc(&s), lanes[0]);
    run(&mut s, "shape.drop", json!({"master": "xfunc.separator", "page": 1, "x": (x0 + x1) / 2.0, "y": (y0 + y1) / 2.0}));
    let phases = one(&crate::swimlane::structure(&mut s), "phase_list");
    assert!(members(&mut s, frame).contains(&phases), "the frame holds its new list of phases");
}

/// The frame's lock holds what is no part of the flowchart, as every container's does: a shape dropped over the title strip joins no locked frame, a rectangle the frame holds of
/// its own cannot be deleted without it, and none can be added. A shape dropped in a lane joins the lane and goes as any shape does.
#[test]
fn the_frames_lock_still_holds_a_shape_that_is_no_part_of_the_flowchart() {
    let (mut s, c) = a_chart(2);
    let inside = drop_in(&mut s, c.lanes[0], 0.4);
    run(&mut s, "shape.delete", json!({"ids": [inside], "page": 1}));
    let (x0, _, x1, y1) = boxed(doc(&s), c.d);
    let over = drop_shape(&mut s, "rectangle", (x0 + x1) / 2.0, y1 - 0.05);
    assert!(!members(&mut s, c.d).contains(&over), "dropped over the title strip of a locked frame");

    let r = box_at(&mut s, 9.0, 2.0);
    let mut of_d = crate::swimlane::codes(doc(&s), c.d);
    of_d.entry(1).or_default().push(r);
    put_ties(&mut s, c.d, &of_d);
    put_ties(&mut s, r, &BTreeMap::from([(4, vec![c.d])]));
    assert!(members(&mut s, c.d).contains(&r), "the fixture");
    for cmd in BOTH {
        let words = refused(&mut s, cmd, json!({"ids": [r], "page": 1}));
        assert!(words.contains(&locked_container_words(r, c.d, if cmd == "shape.delete" { "deleted" } else { "cut" })), "{cmd}: {words}");
    }
    // The frame deleted takes it, as a locked container that goes takes what it holds.
    run(&mut s, "shape.delete", json!({"ids": [c.d], "page": 1}));
    assert!(!on_page(&s, r) && !on_page(&s, c.d));
}

/// A flowchart another program wrote, whose frame holds the reference's cell TRUE and none of DiaCraft's rows: its frame is locked, and its lanes, lists and phases go as with the
/// cell FALSE.
#[test]
fn a_files_flowchart_with_the_references_lock_on_its_frame_deletes_its_own_shapes_as_one_without() {
    let build = |value: &str| {
        let mut d = sample(true);
        let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
        let at = page.shapes.iter().position(|s| s.id == 1).unwrap();
        let frame = with_row((**page.shapes.get(at).unwrap()).clone(), THEIRS, value, true);
        page.shapes.set(at, Arc::new(frame)).unwrap();
        opened(&d)
    };
    let (mut s, _dir, _) = build("1");
    assert!(locked(&mut s, 1), "the file's frame is locked");
    for ids in [vec![2_u32], vec![3], vec![4], vec![7], vec![1]] {
        for cmd in BOTH {
            let (mut on, _on_dir, _) = build("1");
            let (mut off, _off_dir, _) = build("0");
            let done = |s: &mut Session| (try_edit(s, cmd, json!({"ids": ids, "page": 1})), left(s));
            let (a, b) = (done(&mut on), done(&mut off));
            assert_eq!(a, b, "{cmd} {ids:?}");
        }
    }
}
