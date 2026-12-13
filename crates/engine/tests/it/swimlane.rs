//! Swimlanes: the Cross-Functional Flowchart's structure, a frame that holds a **list of lanes** (and a list of phases), through `Session::execute` as the control
//! channel, the CLI and MCP call it. Numbers are paper inches on a page of the default scale, where they are the cells' own. Each test names the row of
//! (Diagram kinds), (B1) or (LISTORDER, LISTMEMBERCOUNT) it holds to.

use std::collections::BTreeMap;

use diacraft_doc::{Cell, CellAddr, Document, Owner, Resolver, RowKey, SheetRef, Value};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::container::{assert_box, boxed, info, members, ties};
use crate::edit::{doc, drop_shape, id_of, num};
use crate::{bad_params_msg, blank_session, check_session, run, snapshot};

/// The role a swimlane shape holds in its own `User` row (`DiaCraftSwimlane`).
pub(crate) fn role(d: &Document, id: u32) -> String {
    user_text(d, id, "DiaCraftSwimlane")
}

pub(crate) fn user_text(d: &Document, id: u32, row: &str) -> String {
    let at = d.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"));
    let found = Resolver::new(d).resolve(&SheetRef::Shape(at), &CellAddr::in_row("User", None, RowKey::name(row), "Value"));
    found.and_then(|f| f.value.cell.and_then(|c| c.value.as_ref().map(|v| v.text().to_owned()))).unwrap_or_default()
}

/// The ties of a shape by code: `{code: [shape, ...]}`, in the order the formula names them.
pub(crate) fn codes(d: &Document, id: u32) -> BTreeMap<u32, Vec<u32>> {
    let text = ties(d, id);
    let mut out: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    for call in text.split("DEPENDSON(").skip(1) {
        let code: u32 = call.split(',').next().unwrap().trim_end_matches(')').parse().unwrap();
        let entry = out.entry(code).or_default();
        let mut rest = call;
        while let Some(at) = rest.find("Sheet.") {
            rest = &rest[at + 6..];
            let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
            entry.push(digits.parse().unwrap());
        }
    }
    out
}

/// A cross-functional structure: two lanes and two phases, the top left corner at (1, 8), 6 inches long, the lanes 1.5 inches thick.
/// → (session, the answer of `swimlane.create`).
pub(crate) fn made(orientation: &str) -> (Session, Json) {
    let mut s = blank_session();
    let r = run(
        &mut s,
        "swimlane.create",
        json!({"x": 1.0, "y": 8.0, "length": 6.0, "thickness": 1.5, "lanes": 2, "phases": 2, "orientation": orientation}),
    );
    (s, r)
}

/// A blank drawing pinned to `units` (`us` or `metric`), so that a test does not follow the system's measurement region.
fn units_session(units: &str) -> Session {
    let mut s = Session::isolated();
    s.execute("file.new", &json!({"units": units})).unwrap_or_else(|e| panic!("file.new units {units}: {e}"));
    s
}

pub(crate) fn ids(v: &Json) -> Vec<u32> {
    v.as_array().unwrap().iter().map(|x| u32::try_from(x.as_u64().unwrap()).unwrap()).collect()
}

/// What `swimlane.info` says of the first structure of the page.
pub(crate) fn structure(s: &mut Session) -> Json {
    run(s, "swimlane.info", json!({}))["structures"][0].clone()
}

fn lane_ids(s: &mut Session) -> Vec<u32> {
    structure(s)["lanes"].as_array().unwrap().iter().map(|l| u32::try_from(l["id"].as_u64().unwrap()).unwrap()).collect()
}

fn phase_ids(s: &mut Session) -> Vec<u32> {
    structure(s)["phases"].as_array().unwrap().iter().map(|l| u32::try_from(l["id"].as_u64().unwrap()).unwrap()).collect()
}

// ---- the structure -------------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_new_structure_is_a_frame_that_holds_a_lane_list_and_a_phase_list_and_the_lists_hold_lanes_and_phases_with_the_ties_on_both_sides() {
    // "the lanes to be members of one lane list, and the lane list and a phase list to be members of one outer container"; both sides are stored.
    let (s, made) = made("horizontal");
    let (frame, lanes, phases) = (id_of(&json!({"id": made["frame"]})), ids(&made["lanes"]), ids(&made["phases"]));
    let (lane_list, phase_list) =
        (u32::try_from(made["lane_list"].as_u64().unwrap()).unwrap(), u32::try_from(made["phase_list"].as_u64().unwrap()).unwrap());
    assert_eq!((lanes.len(), phases.len()), (2, 2));
    let d = doc(&s);
    assert_eq!(role(d, frame), "frame");
    assert_eq!(role(d, lane_list), "lanes");
    assert_eq!(role(d, phase_list), "phases");
    assert!(lanes.iter().all(|l| role(d, *l) == "lane") && phases.iter().all(|p| role(d, *p) == "phase"));
    // The kinds the files say: the frame and the lanes and the phases are containers, the two lists are lists.
    assert_eq!(user_text(d, frame, "msvStructureType"), "Container");
    assert_eq!(user_text(d, lane_list, "msvStructureType"), "List");
    assert_eq!(user_text(d, phase_list, "msvStructureType"), "List");
    assert!(lanes.iter().chain(&phases).all(|l| user_text(d, *l, "msvStructureType") == "Container"));
    // The frame holds the two lists under 1, and each list names it under 4.
    assert_eq!(codes(d, frame).get(&1).cloned().unwrap(), [lane_list, phase_list]);
    assert_eq!(codes(d, lane_list).get(&4).cloned().unwrap(), [frame]);
    assert_eq!(codes(d, phase_list).get(&4).cloned().unwrap(), [frame]);
    // A list holds its members under 2 in their order, and each member names the list under 5.
    assert_eq!(codes(d, lane_list).get(&2).cloned().unwrap(), lanes);
    assert_eq!(codes(d, phase_list).get(&2).cloned().unwrap(), phases);
    for l in &lanes {
        assert_eq!(codes(d, *l).get(&5).cloned().unwrap(), [lane_list], "lane {l} names its list");
    }
    for p in &phases {
        assert_eq!(codes(d, *p).get(&5).cloned().unwrap(), [phase_list]);
    }
    check_session(&s).unwrap();
}

#[test]
fn horizontal_lanes_lie_one_under_the_next_with_the_same_length_and_the_lists_and_the_frame_are_the_box_of_what_they_hold() {
    // Diagram kinds: Cross-Functional Flowchart template ("the drawing opens with swimlanes already placed"), Swimlane orientation.
    let (mut s, r) = made("horizontal");
    let lanes = ids(&r["lanes"]);
    let phases = ids(&r["phases"]);
    let d = doc(&s);
    assert_box("lane 1", boxed(d, lanes[0]), (1.0, 6.5, 7.0, 8.0));
    assert_box("lane 2", boxed(d, lanes[1]), (1.0, 5.0, 7.0, 6.5));
    // The phase band is above the lanes (0.35 inch) and each phase is the band and the lanes' height, the length shared between them.
    assert_box("phase 1", boxed(d, phases[0]), (1.0, 5.0, 4.0, 8.35));
    assert_box("phase 2", boxed(d, phases[1]), (4.0, 5.0, 7.0, 8.35));
    assert_box("the lane list", boxed(d, u32::try_from(r["lane_list"].as_u64().unwrap()).unwrap()), (1.0, 5.0, 7.0, 8.0));
    assert_box("the phase list", boxed(d, u32::try_from(r["phase_list"].as_u64().unwrap()).unwrap()), (1.0, 5.0, 7.0, 8.35));
    // New structures start on Style No Fill 1 (owner ruling 2026-11-30): the frame keeps its title bar, as thick as its heading height (0.5 in, `TITLE_BAR`), above its lists and its edge band, a third of it, to their left.
    assert_box("the frame", boxed(d, u32::try_from(r["frame"].as_u64().unwrap()).unwrap()), (1.0 - EDGE_BAND, 5.0, 7.0, 8.35 + TITLE_BAR));
    let st = structure(&mut s);
    assert_eq!(st["orientation"], "horizontal");
    assert_eq!(st["lanes"][0]["heading"], "left", "a horizontal lane's label runs up its left side");
    assert_eq!(st["lanes"][0]["text"], "Function", "the placeholder label");
    assert_eq!(st["phases"][0]["text"], "Phase");
    assert!((st["length"].as_f64().unwrap() - 6.0).abs() < 1e-9);
}

#[test]
fn vertical_lanes_lie_side_by_side_with_the_phase_band_to_their_left() {
    // Swimlane orientation: "a prompt on creation may ask for horizontal or vertical lanes".
    let (mut s, r) = made("vertical");
    let lanes = ids(&r["lanes"]);
    let phases = ids(&r["phases"]);
    let d = doc(&s);
    assert_box("lane 1", boxed(d, lanes[0]), (1.0, 2.0, 2.5, 8.0));
    assert_box("lane 2", boxed(d, lanes[1]), (2.5, 2.0, 4.0, 8.0));
    assert_box("phase 1", boxed(d, phases[0]), (0.65, 5.0, 4.0, 8.0));
    assert_box("phase 2", boxed(d, phases[1]), (0.65, 2.0, 4.0, 5.0));
    // New structures start on Style No Fill 1 (owner ruling 2026-11-30): the frame keeps its title bar, as thick as its heading height (0.5 in, `TITLE_BAR`), above its lists and its edge band, a third of it, to their left.
    assert_box("the frame", boxed(d, u32::try_from(r["frame"].as_u64().unwrap()).unwrap()), (0.65 - EDGE_BAND, 2.0, 4.0, 8.0 + TITLE_BAR));
    let st = structure(&mut s);
    assert_eq!(st["orientation"], "vertical");
    assert_eq!(st["lanes"][0]["heading"], "top", "a vertical lane's label runs along its top");
    assert_eq!(st["phases"][0]["heading"], "left");
}

#[test]
fn a_structure_with_no_phases_is_a_frame_and_a_lane_list_and_asks_for_no_phase_list() {
    let mut s = blank_session();
    let r = run(&mut s, "swimlane.create", json!({"x": 1.0, "y": 8.0, "length": 6.0, "thickness": 1.0, "lanes": 3}));
    assert!(r["phase_list"].is_null() && ids(&r["phases"]).is_empty());
    let (frame, lane_list) = (u32::try_from(r["frame"].as_u64().unwrap()).unwrap(), u32::try_from(r["lane_list"].as_u64().unwrap()).unwrap());
    // New structures start on Style No Fill 1 (owner ruling 2026-11-30): the frame keeps its title bar, as thick as its heading height (0.5 in, `TITLE_BAR`), above its lists and its edge band, a third of it, to their left.
    assert_box("the frame", boxed(doc(&s), frame), (1.0 - EDGE_BAND, 5.0, 7.0, 8.0 + TITLE_BAR));
    assert_eq!(codes(doc(&s), frame).get(&1).cloned().unwrap(), [lane_list]);
    assert_eq!(ids(&r["lanes"]).len(), 3);
}

#[test]
fn a_new_structures_frame_has_the_reference_margin_of_its_drawings_units() {
    // Kilo seed (owner ruling 2026-11-30, Q1 (a)): the frame's margin is 0.25 in in a US-units drawing and 7.5 mm in a metric one; a BPMN pool
    // is not changed, and the frame does not size itself, so every part's box is as before.
    for (units, want) in [("us", 0.25), ("metric", 7.5 / 25.4)] {
        let mut s = units_session(units);
        assert_eq!(diacraft_engine::stencil::Units::of_page(doc(&s), 1).word(), units, "the drawing's units are pinned");
        let r = run(&mut s, "swimlane.create", json!({"x": 1.0, "y": 8.0, "length": 6.0, "thickness": 1.5, "lanes": 2, "phases": 2}));
        let (frame, lane_list, phase_list) = (
            u32::try_from(r["frame"].as_u64().unwrap()).unwrap(),
            u32::try_from(r["lane_list"].as_u64().unwrap()).unwrap(),
            u32::try_from(r["phase_list"].as_u64().unwrap()).unwrap(),
        );
        let margin = info(&mut s, &[frame])[0]["margin"].as_f64().unwrap();
        assert!((margin - want).abs() < 1e-6, "{units}: the frame margin is {margin} in, want {want} in");
        // Every part's box is as it was: the boxes in paper inches, which do not move with the margin.
        let k = diacraft_engine::draw::units_per_inch(doc(&s), 1);
        let paper = |id: u32| {
            let (l, b, r, t) = boxed(doc(&s), id);
            (l / k, b / k, r / k, t / k)
        };
        let lanes = ids(&r["lanes"]);
        let phases = ids(&r["phases"]);
        assert_box("lane 1", paper(lanes[0]), (1.0, 6.5, 7.0, 8.0));
        assert_box("lane 2", paper(lanes[1]), (1.0, 5.0, 7.0, 6.5));
        assert_box("phase 1", paper(phases[0]), (1.0, 5.0, 4.0, 8.35));
        assert_box("phase 2", paper(phases[1]), (4.0, 5.0, 7.0, 8.35));
        assert_box("the lane list", paper(lane_list), (1.0, 5.0, 7.0, 8.0));
        assert_box("the phase list", paper(phase_list), (1.0, 5.0, 7.0, 8.35));
        // New structures start on Style No Fill 1 (owner ruling 2026-11-30): the frame keeps its title bar, as thick as its heading height (0.5 in, `TITLE_BAR`), above its lists and its edge band, a third of it, to their left.
        assert_box("the frame", paper(frame), frame_round_lists(heading_height(units), false, true));
    }
}

#[test]
fn a_new_lane_and_an_inserted_lane_take_the_reference_margin_of_their_drawings_units() {
    // Kilo seed (owner ruling, 2026-11-30, CFF Q2 (a); the metric value is our reading): a lane of a new structure, and a lane `swimlane.insert`
    // adds, takes 0.25 in in a US-units drawing and 7.5 mm in a metric one; a BPMN pool's lanes and existing lanes are not changed.
    for (units, want) in [("us", 0.25), ("metric", 7.5 / 25.4)] {
        let mut s = units_session(units);
        assert_eq!(diacraft_engine::stencil::Units::of_page(doc(&s), 1).word(), units, "the drawing's units are pinned");
        let r = run(&mut s, "swimlane.create", json!({"x": 1.0, "y": 8.0, "length": 6.0, "thickness": 1.5, "lanes": 2, "phases": 2}));
        let lanes = ids(&r["lanes"]);
        for lane in &lanes {
            let margin = info(&mut s, &[*lane])[0]["margin"].as_f64().unwrap();
            assert!((margin - want).abs() < 1e-6, "{units}: lane {lane}'s margin is {margin} in, want {want} in");
        }
        // The lane `swimlane.insert` adds takes it too.
        let new = id_of(&run(&mut s, "swimlane.insert", json!({"lane": lanes[0], "where": "after"})));
        let margin = info(&mut s, &[new])[0]["margin"].as_f64().unwrap();
        assert!((margin - want).abs() < 1e-6, "{units}: the inserted lane's margin is {margin} in, want {want} in");
        // A BPMN pool's lane keeps its own margin.
        let mut p = units_session(units);
        run(&mut p, "stencil.open", json!({"id": "bpmn"}));
        run(&mut p, "shape.drop", json!({"master": "bpmn.pool", "stencil": "bpmn", "page": 1, "x": 5.0, "y": 6.0}));
        let lane = u32::try_from(structure(&mut p)["lanes"][0]["id"].as_u64().unwrap()).unwrap();
        let margin = info(&mut p, &[lane])[0]["margin"].as_f64().unwrap();
        assert!((margin - 0.1).abs() < 1e-6, "{units}: a BPMN pool's lane margin is {margin} in, want 0.1 in");
    }
}

// ---- insert a swimlane ---------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_swimlane_is_inserted_before_or_after_a_lane_and_the_lanes_below_it_and_what_they_hold_move_down() {
    // Diagram kinds: Insert a swimlane ("a new lane can be added before or after an existing one"); the list reflows.
    let (mut s, r) = made("horizontal");
    let lanes = ids(&r["lanes"]);
    let held = drop_shape(&mut s, "rectangle", 4.0, 5.75);
    assert_eq!(members(&mut s, lanes[1]), [held], "dropped in lane 2, the shape is its member");
    let added = run(&mut s, "swimlane.insert", json!({"lane": lanes[0], "where": "after"}));
    let new = id_of(&added);
    assert_eq!(added["index"], 1);
    let d = doc(&s);
    assert_box("lane 1 stays", boxed(d, lanes[0]), (1.0, 6.5, 7.0, 8.0));
    assert_box("the new lane takes the place after it", boxed(d, new), (1.0, 5.0, 7.0, 6.5));
    assert_box("lane 2 is one lane lower", boxed(d, lanes[1]), (1.0, 3.5, 7.0, 5.0));
    assert!((num(d, held, "PinY") - 4.25).abs() < 1e-9, "the shape in lane 2 went down with it: {}", num(d, held, "PinY"));
    assert_eq!(members(&mut s, lanes[1]), [held], "and is still its member");
    // The list says the order; the frame and the phases grew by the new lane.
    assert_eq!(
        structure(&mut s)["lanes"].as_array().unwrap().iter().map(|l| l["id"].as_u64().unwrap()).collect::<Vec<_>>(),
        [lanes[0] as u64, new as u64, lanes[1] as u64]
    );
    assert_eq!(codes(doc(&s), u32::try_from(r["lane_list"].as_u64().unwrap()).unwrap()).get(&2).cloned().unwrap(), [lanes[0], new, lanes[1]]);
    // New structures start on Style No Fill 1 (owner ruling 2026-11-30): the frame keeps its title bar, as thick as its heading height (0.5 in, `TITLE_BAR`), above its lists and its edge band, a third of it, to their left.
    assert_box("the frame", boxed(doc(&s), u32::try_from(r["frame"].as_u64().unwrap()).unwrap()), (1.0 - EDGE_BAND, 3.5, 7.0, 8.35 + TITLE_BAR));
    assert_box("the phase is as tall as the lanes", boxed(doc(&s), ids(&r["phases"])[0]), (1.0, 3.5, 4.0, 8.35));
    assert_eq!(role(doc(&s), new), "lane");
    assert_eq!(structure(&mut s)["lanes"][1]["text"], "Function", "a new lane has the placeholder label");
    // Before the first lane.
    let first = id_of(&run(&mut s, "swimlane.insert", json!({"lane": lanes[0], "where": "before"})));
    assert_box("the new first lane", boxed(doc(&s), first), (1.0, 6.5, 7.0, 8.0));
    assert_box("the old first lane moved down", boxed(doc(&s), lanes[0]), (1.0, 5.0, 7.0, 6.5));
    check_session(&s).unwrap();
}

#[test]
fn a_swimlane_inserted_with_no_lane_named_goes_at_the_end_and_a_page_with_no_lanes_refuses_in_words() {
    // Diagram kinds: "Without a selected lane the button adds one at the end."
    let (mut s, r) = made("horizontal");
    let lanes = ids(&r["lanes"]);
    let new = id_of(&run(&mut s, "swimlane.insert", json!({})));
    assert_eq!(lane_ids(&mut s), [lanes[0], lanes[1], new]);
    assert_box("at the end", boxed(doc(&s), new), (1.0, 3.5, 7.0, 5.0));
    let mut plain = blank_session();
    let before = snapshot(&plain);
    let e = plain.execute("swimlane.insert", &json!({})).unwrap_err();
    assert!(bad_params_msg(&e).contains("no swimlanes") && bad_params_msg(&e).contains("swimlane.create"), "{e}");
    assert_eq!(snapshot(&plain), before);
}

#[test]
fn inserting_a_swimlane_into_vertical_lanes_makes_a_column() {
    let (mut s, r) = made("vertical");
    let lanes = ids(&r["lanes"]);
    let new = id_of(&run(&mut s, "swimlane.insert", json!({"lane": lanes[0], "where": "before"})));
    assert_box("the new first column", boxed(doc(&s), new), (1.0, 2.0, 2.5, 8.0));
    assert_box("the old first column", boxed(doc(&s), lanes[0]), (2.5, 2.0, 4.0, 8.0));
    assert_box("the old second column", boxed(doc(&s), lanes[1]), (4.0, 2.0, 5.5, 8.0));
    assert_box("the phase is as wide as the lanes", boxed(doc(&s), ids(&r["phases"])[0]), (0.65, 5.0, 5.5, 8.0));
}

#[test]
fn a_swimlane_insert_is_one_undo_step_and_undo_and_redo_give_the_lanes_back() {
    let (mut s, r) = made("horizontal");
    let lanes = ids(&r["lanes"]);
    let before = snapshot(&s);
    run(&mut s, "swimlane.insert", json!({"lane": lanes[0]}));
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), before.document.as_ref().unwrap(), "undo puts the document back");
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(lane_ids(&mut s).len(), 3);
}

// ---- a swimlane holds its shapes -----------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_shape_dropped_in_a_lane_is_its_member_and_moves_with_the_lane_and_deleting_the_lane_deletes_it() {
    // Diagram kinds: Swimlane holds its shapes ("a shape dropped into a lane becomes a member ... and moves with it ... Deleting a lane deletes its members"); V7.
    let (mut s, r) = made("horizontal");
    let (frame, lanes) = (u32::try_from(r["frame"].as_u64().unwrap()).unwrap(), ids(&r["lanes"]));
    let held = drop_shape(&mut s, "rectangle", 4.0, 7.25);
    let other = drop_shape(&mut s, "rectangle", 4.0, 5.75);
    assert_eq!(members(&mut s, lanes[0]), [held]);
    assert_eq!(members(&mut s, lanes[1]), [other]);
    assert_eq!(codes(doc(&s), held).get(&4).cloned().unwrap(), [lanes[0]]);
    // The frame moves, and the lanes, the lists, the phases and what the lanes hold go with it.
    run(&mut s, "shape.move", json!({"ids": [frame], "dx": 1.0, "dy": -1.0}));
    // New structures start on Style No Fill 1 (owner ruling 2026-11-30): the frame keeps its title bar, as thick as its heading height (0.5 in, `TITLE_BAR`), above its lists and its edge band, a third of it, to their left.
    assert_box("the frame moved", boxed(doc(&s), frame), (2.0 - EDGE_BAND, 4.0, 8.0, 7.35 + TITLE_BAR));
    assert_box("lane 1 moved", boxed(doc(&s), lanes[0]), (2.0, 5.5, 8.0, 7.0));
    assert!((num(doc(&s), held, "PinX") - 5.0).abs() < 1e-9 && (num(doc(&s), held, "PinY") - 6.25).abs() < 1e-9, "the shape moved with its lane");
    assert!((num(doc(&s), other, "PinY") - 4.75).abs() < 1e-9);
    // A lane moved on its own takes its members and leaves the others (a lane moved sideways is put back in its place in the list).
    // Deleting a lane deletes what it holds, and the lane below moves up into the room.
    let gone = run(&mut s, "shape.delete", json!({"ids": [lanes[0]]}));
    assert_eq!(gone["deleted"], 2, "the lane and the shape it held");
    assert!(doc(&s).find_shape(Owner::Page(1), held).is_none());
    assert!(doc(&s).find_shape(Owner::Page(1), other).is_some());
    assert_eq!(lane_ids(&mut s), [lanes[1]]);
    assert_box("the lane that is left moved up into the room", boxed(doc(&s), lanes[1]), (2.0, 5.5, 8.0, 7.0));
    // New structures start on Style No Fill 1 (owner ruling 2026-11-30): the frame keeps its title bar, as thick as its heading height (0.5 in, `TITLE_BAR`), above its lists and its edge band, a third of it, to their left.
    assert_box("the frame is the box of what is left", boxed(doc(&s), frame), (2.0 - EDGE_BAND, 5.5, 8.0, 7.35 + TITLE_BAR));
    check_session(&s).unwrap();
}

#[test]
fn a_lane_made_over_a_free_shape_does_not_capture_it_until_the_shape_is_moved() {
    // Diagram kinds: "A lane dropped over an existing shape does not capture it until the shape is moved".
    let mut s = blank_session();
    let free = drop_shape(&mut s, "rectangle", 4.0, 7.25);
    let r = run(&mut s, "swimlane.create", json!({"x": 1.0, "y": 8.0, "length": 6.0, "thickness": 1.5, "lanes": 2}));
    let (frame, lanes) = (u32::try_from(r["frame"].as_u64().unwrap()).unwrap(), ids(&r["lanes"]));
    assert_eq!(members(&mut s, lanes[0]), Vec::<u32>::new(), "the lane holds nothing the shape lying under it");
    run(&mut s, "shape.move", json!({"ids": [frame], "dx": 0.0, "dy": -1.0}));
    assert!((num(doc(&s), free, "PinY") - 7.25).abs() < 1e-9, "the free shape stayed where it was");
    // Moved a little, it is inside the lane and joins it.
    run(&mut s, "shape.move", json!({"ids": [free], "dx": 0.1, "dy": -1.0}));
    let lane = lanes.iter().copied().find(|l| members_of(&mut s, *l).contains(&free));
    assert!(lane.is_some(), "the shape moved inside a lane is its member now");
}

fn members_of(s: &mut Session, id: u32) -> Vec<u32> {
    members(s, id)
}

// ---- move and resize swimlanes -------------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_lane_resized_changes_its_thickness_and_the_lanes_after_it_and_what_they_hold_move_to_make_the_room() {
    // Diagram kinds: Move and resize swimlanes ("a lane's width changes, and the list reflows").
    let (mut s, r) = made("horizontal");
    let (frame, lanes, phases) = (u32::try_from(r["frame"].as_u64().unwrap()).unwrap(), ids(&r["lanes"]), ids(&r["phases"]));
    let held = drop_shape(&mut s, "rectangle", 4.0, 5.75);
    run(&mut s, "swimlane.resize", json!({"id": lanes[0], "size": 2.5}));
    assert_box("lane 1 is thicker", boxed(doc(&s), lanes[0]), (1.0, 5.5, 7.0, 8.0));
    assert_box("lane 2 is below it", boxed(doc(&s), lanes[1]), (1.0, 4.0, 7.0, 5.5));
    assert!((num(doc(&s), held, "PinY") - 4.75).abs() < 1e-9, "what lane 2 holds went with it");
    // New structures start on Style No Fill 1 (owner ruling 2026-11-30): the frame keeps its title bar, as thick as its heading height (0.5 in, `TITLE_BAR`), above its lists and its edge band, a third of it, to their left.
    assert_box("the frame", boxed(doc(&s), frame), (1.0 - EDGE_BAND, 4.0, 7.0, 8.35 + TITLE_BAR));
    assert_box("the phases are as tall", boxed(doc(&s), phases[0]), (1.0, 4.0, 4.0, 8.35));
    // The same by hand: the box of lane 1 is dragged down by an inch (the Size & Position window, or a drag of its edge).
    run(&mut s, "shape.resize", json!({"id": lanes[0], "x": 1.0, "y": 4.5, "width": 6.0, "height": 3.5}));
    assert_box("lane 1 by hand", boxed(doc(&s), lanes[0]), (1.0, 4.5, 7.0, 8.0));
    assert_box("lane 2 moved again", boxed(doc(&s), lanes[1]), (1.0, 3.0, 7.0, 4.5));
    // A lane cannot be made thinner than the least a lane is, and the refusal says so.
    let before = snapshot(&s);
    let e = s.execute("swimlane.resize", &json!({"id": lanes[0], "size": 0.01})).unwrap_err();
    assert!(bad_params_msg(&e).contains("at least"), "{e}");
    assert_eq!(snapshot(&s), before);
    check_session(&s).unwrap();
}

#[test]
fn the_length_of_the_lanes_is_one_for_all_of_them_and_the_last_phase_takes_the_difference() {
    // Diagram kinds: "dragging a separator or end line changes its width or length".
    let (mut s, r) = made("horizontal");
    let (frame, lanes, phases) = (u32::try_from(r["frame"].as_u64().unwrap()).unwrap(), ids(&r["lanes"]), ids(&r["phases"]));
    run(&mut s, "swimlane.resize", json!({"id": lanes[1], "length": 8.0}));
    assert_box("lane 1 is as long", boxed(doc(&s), lanes[0]), (1.0, 6.5, 9.0, 8.0));
    assert_box("lane 2", boxed(doc(&s), lanes[1]), (1.0, 5.0, 9.0, 6.5));
    assert_box("the first phase is as it was", boxed(doc(&s), phases[0]), (1.0, 5.0, 4.0, 8.35));
    assert_box("the last phase took the difference", boxed(doc(&s), phases[1]), (4.0, 5.0, 9.0, 8.35));
    // New structures start on Style No Fill 1 (owner ruling 2026-11-30): the frame keeps its title bar, as thick as its heading height (0.5 in, `TITLE_BAR`), above its lists and its edge band, a third of it, to their left.
    assert_box("the frame", boxed(doc(&s), frame), (1.0 - EDGE_BAND, 5.0, 9.0, 8.35 + TITLE_BAR));
    // By hand: lane 2 dragged out at its end line.
    run(&mut s, "shape.resize", json!({"id": lanes[1], "x": 1.0, "y": 5.0, "width": 9.0, "height": 1.5}));
    assert_box("every lane followed", boxed(doc(&s), lanes[0]), (1.0, 6.5, 10.0, 8.0));
    assert_box("the last phase again", boxed(doc(&s), phases[1]), (4.0, 5.0, 10.0, 8.35));
}

#[test]
fn a_lane_dragged_past_the_middle_of_its_neighbour_changes_places_with_it_and_a_lane_dragged_sideways_is_put_back() {
    // Diagram kinds: "dragging a lane by its header reorders it at an indicator between lanes".
    let (mut s, r) = made("horizontal");
    let lanes = ids(&r["lanes"]);
    let held = drop_shape(&mut s, "rectangle", 4.0, 5.75);
    // Sideways: nothing changes in the end.
    run(&mut s, "shape.move", json!({"ids": [lanes[1]], "dx": 2.0, "dy": 0.0}));
    assert_box("lane 2 put back", boxed(doc(&s), lanes[1]), (1.0, 5.0, 7.0, 6.5));
    assert!((num(doc(&s), held, "PinX") - 4.0).abs() < 1e-9, "and what it holds with it");
    // Up past the middle of lane 1: the lanes change places.
    run(&mut s, "shape.move", json!({"ids": [lanes[1]], "dx": 0.0, "dy": 1.6}));
    assert_eq!(lane_ids(&mut s), [lanes[1], lanes[0]]);
    assert_box("lane 2 is first", boxed(doc(&s), lanes[1]), (1.0, 6.5, 7.0, 8.0));
    assert_box("lane 1 is second", boxed(doc(&s), lanes[0]), (1.0, 5.0, 7.0, 6.5));
    assert!((num(doc(&s), held, "PinY") - 7.25).abs() < 1e-9, "the shape in the lane went with it: {}", num(doc(&s), held, "PinY"));
    assert_eq!(members(&mut s, lanes[1]), [held]);
    // The command does the same.
    run(&mut s, "swimlane.move", json!({"lane": lanes[1], "to": 1}));
    assert_eq!(lane_ids(&mut s), [lanes[0], lanes[1]]);
    assert_box("lane 2 last again", boxed(doc(&s), lanes[1]), (1.0, 5.0, 7.0, 6.5));
    check_session(&s).unwrap();
}

#[test]
fn a_lane_that_is_moved_is_not_made_a_member_of_the_frame_that_holds_it() {
    let (mut s, r) = made("horizontal");
    let (frame, lanes) = (u32::try_from(r["frame"].as_u64().unwrap()).unwrap(), ids(&r["lanes"]));
    run(&mut s, "shape.move", json!({"ids": [lanes[0]], "dx": 0.0, "dy": -0.5}));
    assert_eq!(codes(doc(&s), lanes[0]).get(&4), None, "a lane names its list and no container");
    assert_eq!(codes(doc(&s), frame).get(&1).unwrap().len(), 2, "the frame holds its two lists and no lane");
}

// ---- orientation, the label and the phases -------------------------------------------------------------------------------------------------------------------

#[test]
fn the_orientation_turns_the_whole_structure_a_quarter_over_and_what_the_lanes_hold_stays_in_its_lane() {
    // Diagram kinds: Swimlane orientation ("the desktop page says the template's own tab can change it afterwards"); what happens to existing lanes is ours, the lane k stays the k-th.
    let (mut s, r) = made("horizontal");
    let (frame, lanes, phases) = (u32::try_from(r["frame"].as_u64().unwrap()).unwrap(), ids(&r["lanes"]), ids(&r["phases"]));
    let held = drop_shape(&mut s, "rectangle", 4.0, 5.75);
    assert_eq!(members(&mut s, lanes[1]), [held]);
    run(&mut s, "swimlane.orientation", json!({"id": frame, "orientation": "vertical"}));
    let d = doc(&s);
    // New structures start on Style No Fill 1 (owner ruling 2026-11-30): the frame keeps its title bar, as thick as its heading height (0.5 in, `TITLE_BAR`), above its lists and its edge band, a third of it, to their left.
    assert_box("the frame", boxed(d, frame), (1.0 - EDGE_BAND, 2.35, 4.35, 8.35 + TITLE_BAR));
    assert_box("lane 1 is the first column", boxed(d, lanes[0]), (1.35, 2.35, 2.85, 8.35));
    assert_box("lane 2 is the second", boxed(d, lanes[1]), (2.85, 2.35, 4.35, 8.35));
    assert_box("phase 1 is the first row", boxed(d, phases[0]), (1.0, 5.35, 4.35, 8.35));
    assert_eq!(structure(&mut s)["orientation"], "vertical");
    assert_eq!(structure(&mut s)["lanes"][0]["heading"], "top", "a column's label runs along its top");
    assert_eq!(members(&mut s, lanes[1]), [held], "the shape is still in the second lane");
    let b = boxed(doc(&s), lanes[1]);
    let (px, py) = (num(doc(&s), held, "PinX"), num(doc(&s), held, "PinY"));
    assert!(px > b.0 && px < b.2 && py > b.1 && py < b.3, "and lies inside it: ({px}, {py}) in {b:?}");
    // And back.
    run(&mut s, "swimlane.orientation", json!({"id": frame, "orientation": "horizontal"}));
    // New structures start on Style No Fill 1 (owner ruling 2026-11-30): the frame keeps its title bar, as thick as its heading height (0.5 in, `TITLE_BAR`), above its lists and its edge band, a third of it, to their left.
    assert_box("the frame is as it was", boxed(doc(&s), frame), (1.0 - EDGE_BAND, 5.0, 7.0, 8.35 + TITLE_BAR));
    assert_box("lane 2 is as it was", boxed(doc(&s), lanes[1]), (1.0, 5.0, 7.0, 6.5));
    assert!((num(doc(&s), held, "PinX") - 4.0).abs() < 1e-9 && (num(doc(&s), held, "PinY") - 5.75).abs() < 1e-9, "the shape is where it was");
    // The orientation it already has changes nothing and is no undo step.
    let before = snapshot(&s);
    run(&mut s, "swimlane.orientation", json!({"id": frame, "orientation": "horizontal"}));
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps);
    check_session(&s).unwrap();
}

#[test]
fn rotate_lane_label_turns_the_label_of_the_lanes_named_and_the_text_stays() {
    // Diagram kinds: Swimlane label text and direction ("Rotate Lane Label on the tab turns its direction").
    let (mut s, r) = made("horizontal");
    let lanes = ids(&r["lanes"]);
    run(&mut s, "shape.set_text", json!({"id": lanes[0], "text": "Sales"}));
    run(&mut s, "swimlane.rotate_label", json!({"ids": [lanes[0]]}));
    assert_eq!(info(&mut s, &[lanes[0]])[0]["heading"], "top");
    assert_eq!(info(&mut s, &[lanes[1]])[0]["heading"], "left", "the other lane is as it was");
    assert_eq!(structure(&mut s)["lanes"][0]["text"], "Sales", "the text a person typed is kept");
    run(&mut s, "swimlane.rotate_label", json!({"ids": [lanes[0]]}));
    assert_eq!(info(&mut s, &[lanes[0]])[0]["heading"], "left");
    // Named by the frame, every lane of the structure turns.
    run(&mut s, "swimlane.rotate_label", json!({"ids": [u32::try_from(r["frame"].as_u64().unwrap()).unwrap()]}));
    assert!(lanes.iter().all(|l| info(&mut s, &[*l])[0]["heading"] == "top"));
}

#[test]
fn a_separator_splits_a_phase_in_two_and_a_phase_resized_takes_from_the_next_one_and_never_changes_the_length() {
    // Diagram kinds: Phase separators ("a separator dropped across the lanes marks a change of phase, with its own label").
    let (mut s, r) = made("horizontal");
    let (frame, phases) = (u32::try_from(r["frame"].as_u64().unwrap()).unwrap(), ids(&r["phases"]));
    let added = run(&mut s, "swimlane.insert_phase", json!({"phase": phases[0], "where": "after", "label": "Review"}));
    let new = id_of(&added);
    assert_eq!(phase_ids(&mut s), [phases[0], new, phases[1]]);
    assert_box("the first phase is half as wide", boxed(doc(&s), phases[0]), (1.0, 5.0, 2.5, 8.35));
    assert_box("the new phase takes the other half", boxed(doc(&s), new), (2.5, 5.0, 4.0, 8.35));
    assert_box("the last is as it was", boxed(doc(&s), phases[1]), (4.0, 5.0, 7.0, 8.35));
    assert_eq!(structure(&mut s)["phases"][1]["text"], "Review", "the new phase has its own label");
    // New structures start on Style No Fill 1 (owner ruling 2026-11-30): the frame keeps its title bar, as thick as its heading height (0.5 in, `TITLE_BAR`), above its lists and its edge band, a third of it, to their left.
    assert_box("the frame is the same", boxed(doc(&s), frame), (1.0 - EDGE_BAND, 5.0, 7.0, 8.35 + TITLE_BAR));
    // A separator dropped across at a place splits there.
    let at = id_of(&run(&mut s, "swimlane.insert_phase", json!({"phase": phases[1], "where": "after", "at": 5.0})));
    assert_box("split at 5", boxed(doc(&s), phases[1]), (4.0, 5.0, 5.0, 8.35));
    assert_box("the rest", boxed(doc(&s), at), (5.0, 5.0, 7.0, 8.35));
    // A phase made wider takes the room from the next one; the length of the lanes is as it was.
    run(&mut s, "swimlane.resize", json!({"id": phases[0], "size": 2.0}));
    assert_box("wider", boxed(doc(&s), phases[0]), (1.0, 5.0, 3.0, 8.35));
    assert_box("the next is narrower", boxed(doc(&s), new), (3.0, 5.0, 4.0, 8.35));
    assert_box("the lanes are as long", boxed(doc(&s), ids(&r["lanes"])[0]), (1.0, 6.5, 7.0, 8.0));
    // By hand, the same.
    run(&mut s, "shape.resize", json!({"id": phases[0], "x": 1.0, "y": 5.0, "width": 2.5, "height": 3.35}));
    assert_box("by hand", boxed(doc(&s), new), (3.5, 5.0, 4.0, 8.35));
    // A phase cannot be made so wide that the next is thinner than the least.
    let before = snapshot(&s);
    let e = s.execute("swimlane.resize", &json!({"id": phases[0], "size": 2.95})).unwrap_err();
    assert!(bad_params_msg(&e).contains("at least"), "{e}");
    assert_eq!(snapshot(&s), before);
    check_session(&s).unwrap();
}

#[test]
fn a_separator_on_a_structure_with_no_phases_makes_the_phase_list_with_two_phases() {
    let mut s = blank_session();
    let r = run(&mut s, "swimlane.create", json!({"x": 1.0, "y": 8.0, "length": 6.0, "thickness": 1.5, "lanes": 2}));
    let frame = u32::try_from(r["frame"].as_u64().unwrap()).unwrap();
    let made = run(&mut s, "swimlane.insert_phase", json!({}));
    let phases = ids(&made["phases"]);
    assert_eq!(phases.len(), 2);
    assert_box("the first", boxed(doc(&s), phases[0]), (1.0, 5.0, 4.0, 8.35));
    assert_box("the second", boxed(doc(&s), phases[1]), (4.0, 5.0, 7.0, 8.35));
    // New structures start on Style No Fill 1 (owner ruling 2026-11-30): the frame keeps its title bar, as thick as its heading height (0.5 in, `TITLE_BAR`), above its lists and its edge band, a third of it, to their left.
    assert_box("the frame grew by the band", boxed(doc(&s), frame), (1.0 - EDGE_BAND, 5.0, 7.0, 8.35 + TITLE_BAR));
    assert_eq!(codes(doc(&s), frame).get(&1).unwrap().len(), 2, "the frame holds the lane list and the new phase list");
}

#[test]
fn a_phase_takes_no_shape_by_a_drop_so_a_shape_over_it_goes_to_the_lane() {
    let (mut s, r) = made("horizontal");
    let lanes = ids(&r["lanes"]);
    let phases = ids(&r["phases"]);
    let held = drop_shape(&mut s, "rectangle", 2.0, 7.25);
    assert_eq!(members(&mut s, lanes[0]), [held]);
    assert_eq!(info(&mut s, &[phases[0]])[0]["members"], json!([]));
}

/// What the formula `formula` gives on shape `id`, put in a cell of a copy of the document.
fn evaluate(d: &Document, id: u32, formula: &str) -> f64 {
    use diacraft_calc::{Budget, CellAddress, EvalCtx, Value as Calc};
    let mut d = d.clone();
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    let addr = CellAddr::in_row("User", None, RowKey::name("Probe"), "Value");
    let page = std::sync::Arc::make_mut(d.pages.get_mut(0).unwrap());
    let shape = std::sync::Arc::make_mut(page.shapes.get_mut(usize::try_from(at.path[0]).unwrap()).unwrap());
    std::sync::Arc::make_mut(&mut shape.sheet).set_cell(&addr, diacraft_doc::Cell::with_formula(formula, None)).unwrap();
    let mut ctx = EvalCtx::new(diacraft_calc::EvalOptions::default(), Budget::default());
    match diacraft_calc::evaluate(&d, &CellAddress::new(SheetRef::Shape(at), addr), &mut ctx) {
        Calc::Number(q) => q.stored,
        other => panic!("{formula} gave {other:?}"),
    }
}

#[test]
fn the_lanes_are_the_members_a_list_counts_to_the_formula_engine() {
    // Reads code 2, the place among the list's code 2 targets, code 1 (the frame holds its two lists).
    let (mut s, r) = made("horizontal");
    let (frame, lanes, list) =
        (u32::try_from(r["frame"].as_u64().unwrap()).unwrap(), ids(&r["lanes"]), u32::try_from(r["lane_list"].as_u64().unwrap()).unwrap());
    let held = drop_shape(&mut s, "rectangle", 4.0, 5.75);
    let d = doc(&s);
    assert_eq!(evaluate(d, list, "LISTMEMBERCOUNT()"), 2.0);
    assert_eq!(evaluate(d, lanes[0], "LISTORDER()"), 1.0);
    assert_eq!(evaluate(d, lanes[1], "LISTORDER()"), 2.0);
    assert_eq!(evaluate(d, frame, "CONTAINERMEMBERCOUNT()"), 2.0);
    assert_eq!(evaluate(d, lanes[1], "CONTAINERMEMBERCOUNT()"), 1.0, "the lane holds the shape in it");
    assert_eq!(evaluate(d, held, "CONTAINERCOUNT()"), 1.0);
    // A lane inserted ahead of lane 1 makes it the second.
    run(&mut s, "swimlane.insert", json!({"lane": lanes[0], "where": "before"}));
    assert_eq!(evaluate(doc(&s), lanes[0], "LISTORDER()"), 2.0);
    assert_eq!(evaluate(doc(&s), list, "LISTMEMBERCOUNT()"), 3.0);
}

#[test]
fn a_lane_on_a_locked_layer_is_not_moved_resized_or_given_a_neighbour_by_a_command_that_names_it() {
    // A command that changes the drawing refuses a shape it names on a locked layer; the `lane` and `phase` of a `swimlane.*` command are changed too.
    let (mut s, r) = made("horizontal");
    let (lanes, phases) = (ids(&r["lanes"]), ids(&r["phases"]));
    run(&mut s, "layer.add", json!({"name": "Frozen"}));
    run(&mut s, "layer.assign", json!({"ids": [lanes[0], phases[0]], "layers": ["Frozen"]}));
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    let before = snapshot(&s);
    for (id, params, named) in [
        ("swimlane.insert", json!({"lane": lanes[0]}), lanes[0]),
        ("swimlane.insert_phase", json!({"phase": phases[0]}), phases[0]),
        ("swimlane.move", json!({"lane": lanes[0], "to": 1}), lanes[0]),
        ("swimlane.resize", json!({"id": lanes[0], "size": 2.0}), lanes[0]),
    ] {
        let e = s.execute(id, &params).unwrap_err();
        let words = e.to_string();
        assert!(words.contains(&format!("shape {named} ")) && words.contains("\"Frozen\"") && words.contains("locked"), "{id}: {words}");
        assert_eq!(snapshot(&s), before, "{id}: a refusal changes nothing");
    }
    // A layout that would change a shape on the layer is refused too: the lane after it grows, and the phase on the layer would have to grow with it.
    let e = s.execute("swimlane.resize", &json!({"id": lanes[1], "size": 2.0})).unwrap_err();
    assert!(e.to_string().contains(&format!("shape {} ", phases[0])) && e.to_string().contains("\"Frozen\""), "{e}");
    assert_eq!(snapshot(&s), before, "a refusal changes nothing");
}

#[test]
fn a_structure_copied_and_pasted_is_a_structure_of_its_own_and_one_deleted_takes_all_it_holds() {
    // A copy and a delete of the frame take everything below it, through the lists (`Page::parts_of`), and the copies' ties name only copies.
    let (mut s, r) = made("horizontal");
    let (frame, lanes) = (u32::try_from(r["frame"].as_u64().unwrap()).unwrap(), ids(&r["lanes"]));
    let held = drop_shape(&mut s, "rectangle", 4.0, 5.75);
    assert_eq!(members(&mut s, lanes[1]), [held]);
    run(&mut s, "edit.copy", json!({"ids": [frame]}));
    let pasted = run(&mut s, "edit.paste", json!({"x": 5.0, "y": 3.0}));
    let copy = ids(&pasted["ids"]);
    // The frame, the two lists, two lanes, two phases and the shape in a lane: eight shapes, all of the page's own list.
    assert_eq!(copy.len(), 8, "the structure was pasted whole: {pasted}");
    assert_eq!(pasted["created"], 8);
    let all = run(&mut s, "swimlane.info", json!({}));
    let structures = all["structures"].as_array().unwrap();
    assert_eq!(structures.len(), 2, "{all}");
    let (first, second) = (&structures[0], &structures[1]);
    let original: Vec<u64> = first["lanes"].as_array().unwrap().iter().map(|l| l["id"].as_u64().unwrap()).collect();
    let copied: Vec<u64> = second["lanes"].as_array().unwrap().iter().map(|l| l["id"].as_u64().unwrap()).collect();
    assert!(original.iter().all(|l| !copied.contains(l)), "the copy has lanes of its own: {original:?} {copied:?}");
    assert_eq!(second["phases"].as_array().unwrap().len(), 2);
    // The copy's lane holds a copy of the shape, and the original keeps its own.
    let copied_lane = u32::try_from(copied[1]).unwrap();
    let held_copy = members(&mut s, copied_lane);
    assert_eq!(held_copy.len(), 1);
    assert_ne!(held_copy[0], held);
    assert_eq!(members(&mut s, lanes[1]), [held]);
    // Every tie of the copy names a shape of the copy.
    let d = doc(&s);
    let copy_ids: std::collections::BTreeSet<u32> = copy.iter().copied().collect();
    for id in &copy_ids {
        for named in codes(d, *id).values().flatten() {
            assert!(copy_ids.contains(named), "shape {id} of the copy names {named}, which is not of the copy");
        }
    }
    // Deleting the copy's frame deletes the structure it holds (eight shapes), and the original is as it was.
    let copy_frame = u32::try_from(second["frame"].as_u64().unwrap()).unwrap();
    let gone = run(&mut s, "shape.delete", json!({"ids": [copy_frame]}));
    assert_eq!(gone["deleted"], 8);
    assert_eq!(run(&mut s, "swimlane.info", json!({}))["structures"].as_array().unwrap().len(), 1);
    assert_eq!(members(&mut s, lanes[1]), [held]);
    check_session(&s).unwrap();
}

#[test]
fn a_cut_and_pasted_lane_is_a_lane_of_no_list_and_the_lanes_that_were_below_it_close_the_gap() {
    let (mut s, r) = made("horizontal");
    let lanes = ids(&r["lanes"]);
    run(&mut s, "edit.cut", json!({"ids": [lanes[0]]}));
    assert_eq!(lane_ids(&mut s), [lanes[1]]);
    assert_box("the lane that is left closed the gap", boxed(doc(&s), lanes[1]), (1.0, 6.5, 7.0, 8.0));
    let pasted = run(&mut s, "edit.paste", json!({"x": 4.0, "y": 3.0}));
    let lane = ids(&pasted["ids"])[0];
    assert_eq!(codes(doc(&s), lane).get(&5), None, "the pasted lane is in no list: its list was not copied");
    assert_eq!(lane_ids(&mut s), [lanes[1]], "and the structure has the one lane");
    check_session(&s).unwrap();
}

// ---- the styles (owner ruling 2026-11-30, CFF Q3 (a)) ---------------------------------------------------------------------

/// The text of the cell `cell` of shape `id` on page 1, as its value reads, in capitals (a colour reads `#RRGGBB`).
fn cell_text(d: &Document, id: u32, cell: &str) -> String {
    let at = d.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"));
    let found = Resolver::new(d).resolve(&SheetRef::Shape(at), &CellAddr::direct(cell));
    found.and_then(|f| f.value.cell.and_then(|c| c.value.as_ref().map(|v| v.text().to_ascii_uppercase()))).unwrap_or_default()
}

/// The text of the cell `cell` of the `Geometry` section `ix` of shape `id`, or nothing.
fn geometry_flag(d: &Document, id: u32, ix: u32, cell: &str) -> String {
    let at = d.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"));
    let addr = CellAddr { section: Some(diacraft_doc::SectionKey::new("Geometry", Some(ix))), row: None, cell: diacraft_doc::CellName::new(cell) };
    let found = Resolver::new(d).resolve(&SheetRef::Shape(at), &addr);
    found.and_then(|f| f.value.cell.and_then(|c| c.value.as_ref().map(|v| v.text().to_owned()))).unwrap_or_default()
}

/// The text of the cell `cell` of the first `Character` row of shape `id`.
fn character(d: &Document, id: u32, cell: &str) -> String {
    let at = d.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"));
    let found = Resolver::new(d).resolve(&SheetRef::Shape(at), &CellAddr::in_row("Character", None, RowKey::Ix(0), cell));
    found.and_then(|f| f.value.cell.and_then(|c| c.value.as_ref().map(|v| v.text().to_ascii_uppercase()))).unwrap_or_default()
}

fn id_at(v: &Json, key: &str) -> u32 {
    u32::try_from(v[key].as_u64().unwrap_or_else(|| panic!("no `{key}` in {v}"))).unwrap()
}

/// The style `swimlane.info` reports for the page's first structure.
fn style_word(s: &mut Session) -> Json {
    structure(s)["style"].clone()
}

/// The styles as the engine's one table lists them (`swimlane_style::FLOWCHART_STYLES`): the id, whether the title bar is down the left (Side Title), whether the inside is filled, and
/// whether the frame has its edge band. The count and the list are not pinned here (lead, 2026-11-30: a spec amendment may add or change rows); what each row draws is.
fn styles() -> Vec<(&'static str, bool, bool, bool)> {
    diacraft_engine::draw::container::swimlane_style::FLOWCHART_STYLES.iter().map(|st| (st.id, st.side_title, st.fill, st.edge)).collect()
}

/// Whether the style draws the dark line on every edge of the frame and the lanes (the Side Title "2"s, census answer).
fn edge_line(id: &str) -> bool {
    diacraft_engine::draw::container::swimlane_style::find_flowchart_style(id).is_some_and(|st| st.edge_line)
}

/// The bars' ink and the inside's, as the table reads them.
const BAR: &str = "#115472";
const FILL: &str = "#7098AA";
/// The edge line of the Side Title "2"s, and DiaCraft's own outline ink.
const EDGE: &str = "#0C445E";
const INK: &str = "#595959";

/// The title bar of a new frame in the US drawing `made` makes: its `User.visHeadingHeight`, 0.5 in (census), and the edge band, a third of it (ours).
const TITLE_BAR: f64 = 0.5;
const EDGE_BAND: f64 = TITLE_BAR / 3.0;

/// The frame of a structure of `made`'s whose lists' box is (1, 5, 7, 8.35): its box with the title bar ([`TITLE_BAR`], the frame's heading height) on the top or the left, and the edge band (a
/// third of it, ours) on the other of the two.
fn frame_box(side_title: bool, edge: bool) -> (f64, f64, f64, f64) {
    frame_round_lists(TITLE_BAR, side_title, edge)
}

#[test]
fn a_new_structure_is_style_no_fill_1_with_its_title_bar_across_the_top_and_the_lane_list_behind_the_phases() {
    // "A new flowchart is Style No Fill 1". New structures start on Style No Fill 1 (owner ruling 2026-11-30): the frame grows for its bars, and the lanes stay where they were asked.
    let (mut s, r) = made("horizontal");
    assert_eq!(style_word(&mut s), "no-fill-1");
    let (frame, lane_list, phase_list) = (id_at(&r, "frame"), id_at(&r, "lane_list"), id_at(&r, "phase_list"));
    let (lanes, phases) = (ids(&r["lanes"]), ids(&r["phases"]));
    let d = doc(&s);
    assert_box("the frame and its bars", boxed(d, frame), frame_box(false, true));
    assert_box("lane 1 is where it was asked", boxed(d, lanes[0]), (1.0, 6.5, 7.0, 8.0));
    assert_eq!(user_text(d, frame, "DiaCraftSwimlaneStyle"), "no-fill-1");
    // The lane list lies behind the phase list and the phases, so that a fill of the inside leaves the separators seen; the lanes are in front of all.
    let order = crate::container::order(d);
    let at = |id: u32| order.iter().position(|x| *x == id).unwrap();
    assert!(at(frame) < at(lane_list) && at(lane_list) < at(phase_list), "{order:?}");
    assert!(phases.iter().all(|p| at(*p) > at(phase_list)) && lanes.iter().all(|l| phases.iter().all(|p| at(*l) > at(*p))), "{order:?}");
    check_session(&s).unwrap();
}

#[test]
fn each_style_writes_the_fills_of_the_frame_and_the_lanes_and_puts_the_title_bar_on_its_side() {
    // The table: the bars and the lanes' labels #115472; the inside white (no fill) or #7098AA; the title bar across the top or down the left.
    for orientation in ["horizontal", "vertical"] {
        for (id, side_title, filled, edge) in styles() {
            let (mut s, r) = made(orientation);
            let (frame, lane_list, phase_list) = (id_at(&r, "frame"), id_at(&r, "lane_list"), id_at(&r, "phase_list"));
            let lanes = ids(&r["lanes"]);
            let answer = run(&mut s, "swimlane.style", json!({"id": lanes[0], "style": id}));
            assert_eq!(answer["style"], id, "{orientation} {id}: {answer}");
            assert_eq!(style_word(&mut s), id, "{orientation} {id}");
            let d = doc(&s);
            // The frame: its bars in the dark ink, its title bar on the style's side.
            assert_eq!(cell_text(d, frame, "FillForegnd"), BAR, "{orientation} {id}: the frame's bars");
            assert_eq!(num(d, frame, "FillPattern"), 1.0, "{orientation} {id}");
            let heading = crate::container::info(&mut s, &[frame])[0]["heading"].clone();
            assert_eq!(heading, if side_title { "left" } else { "top" }, "{orientation} {id}: the title bar's side");
            let d = doc(&s);
            if orientation == "horizontal" {
                assert_box(&format!("{id}: the frame"), boxed(d, frame), frame_box(side_title, edge));
            }
            // The bars come first and fill; the outline after them takes none, so the inside is the lists'.
            let sections = if edge { 3 } else { 2 };
            assert_eq!(geometry_flag(d, frame, 0, "NoFill"), "0", "{orientation} {id}: the title bar is filled");
            assert_eq!(geometry_flag(d, frame, sections - 1, "NoFill"), "1", "{orientation} {id}: the frame's outline takes no fill");
            // The inside: the lists' fill, nothing for No Fill (the page shows white) and #7098AA for with Fill.
            for list in [lane_list, phase_list] {
                assert_eq!(num(d, list, "FillPattern"), if filled { 1.0 } else { 0.0 }, "{orientation} {id}: list {list}");
                if filled {
                    assert_eq!(cell_text(d, list, "FillForegnd"), FILL, "{orientation} {id}: list {list}");
                }
            }
            // The edges: a Side Title "2" draws #0C445E on every edge of the frame and of each lane; every other tile keeps DiaCraft's own outline ink.
            let line = if edge_line(id) { EDGE } else { INK };
            assert_eq!(cell_text(d, frame, "LineColor"), line, "{orientation} {id}: the frame's edges");
            for lane in &lanes {
                assert_eq!(cell_text(d, *lane, "LineColor"), line, "{orientation} {id}: lane {lane}'s edges");
            }
            // Each lane: its label strip filled with the dark ink and its outline with none, its label in white.
            for lane in &lanes {
                assert_eq!(cell_text(d, *lane, "FillForegnd"), BAR, "{orientation} {id}: lane {lane}");
                assert_eq!(num(d, *lane, "FillPattern"), 1.0);
                assert_eq!(geometry_flag(d, *lane, 0, "NoFill"), "0", "{orientation} {id}: lane {lane}'s label strip is filled");
                assert_eq!(geometry_flag(d, *lane, 1, "NoFill"), "1", "{orientation} {id}: lane {lane}'s outline");
                assert_eq!(character(d, *lane, "Color"), "#FFFFFF", "{orientation} {id}: lane {lane}'s label");
            }
            check_session(&s).unwrap();
        }
    }
}

#[test]
fn a_style_is_one_undo_step_named_apply_style_and_the_style_a_structure_has_makes_none() {
    // "Each other entry is one undo step, 'Undo Apply Style', and one Undo gave the look before back"; "applying it changed nothing and made no undo step".
    let (mut s, r) = made("horizontal");
    let frame = id_at(&r, "frame");
    let drawing = doc(&s).clone();
    let steps = s.history().unwrap().undo_len();
    let same = run(&mut s, "swimlane.style", json!({"style": "no-fill-1"}));
    assert_eq!(same["changed"], false, "{same}");
    assert_eq!(s.history().unwrap().undo_len(), steps, "the style it has makes no step");
    assert!(*doc(&s) == drawing, "and changes nothing");
    let done = run(&mut s, "swimlane.style", json!({"id": frame, "style": "side-fill-1"}));
    assert_eq!(done["changed"], true);
    assert_eq!(s.history().unwrap().undo_len(), steps + 1, "one step");
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Apply Style"));
    run(&mut s, "edit.undo", json!({}));
    assert!(*doc(&s) == drawing, "one undo gives the look before back");
    assert_eq!(style_word(&mut s), "no-fill-1");
    check_session(&s).unwrap();
}

#[test]
fn a_style_is_refused_in_words_for_a_word_that_is_none_for_a_pool_and_with_no_structure() {
    let (mut s, _) = made("horizontal");
    let before = snapshot(&s);
    let e = s.execute("swimlane.style", &json!({"style": "plaid"})).unwrap_err();
    let msg = bad_params_msg(&e);
    assert!(styles().iter().all(|(id, ..)| msg.contains(id)), "the words list every style: {msg}");
    let e = s.execute("swimlane.style", &json!({})).unwrap_err();
    assert!(bad_params_msg(&e).contains("style"), "{e}");
    assert_eq!(snapshot(&s), before);
    // A pool keeps BPMN's look.
    let mut p = blank_session();
    let pool = run(&mut p, "shape.drop", json!({"master": "bpmn.pool", "page": 1, "x": 4.0, "y": 5.0}));
    let e = p.execute("swimlane.style", &json!({"id": pool["id"], "style": "fill-1"})).unwrap_err();
    assert!(e.to_string().contains("pool"), "{e}");
    let mut empty = blank_session();
    let e = empty.execute("swimlane.style", &json!({"style": "fill-1"})).unwrap_err();
    assert!(e.to_string().contains("no swimlanes"), "{e}");
}

#[test]
fn a_lane_and_the_first_separator_added_to_a_styled_structure_take_its_look() {
    let (mut s, r) = made("horizontal");
    let frame = id_at(&r, "frame");
    run(&mut s, "swimlane.style", json!({"style": "fill-2"}));
    let lane = id_at(&run(&mut s, "swimlane.insert", json!({"lane": frame})), "id");
    let d = doc(&s);
    assert_eq!(cell_text(d, lane, "FillForegnd"), BAR, "the new lane's label strip");
    assert_eq!(geometry_flag(d, lane, 1, "NoFill"), "1", "its outline");
    assert_eq!(character(d, lane, "Color"), "#FFFFFF");
    assert_eq!(style_word(&mut s), "fill-2");
    // A structure with no phases is given its list of phases filled like the lanes', and behind the lanes' list nothing hides a separator.
    let mut s2 = blank_session();
    let r2 = run(&mut s2, "swimlane.create", json!({"x": 1.0, "y": 8.0, "length": 6.0, "thickness": 1.5, "lanes": 2, "style": "fill-1"}));
    assert_eq!(style_word(&mut s2), "fill-1", "`swimlane.create` takes a style");
    let lane_list = id_at(&r2, "lane_list");
    let made = run(&mut s2, "swimlane.insert_phase", json!({}));
    let phase_list = id_at(&made, "phase_list");
    let d = doc(&s2);
    assert_eq!(num(d, phase_list, "FillPattern"), 1.0);
    assert_eq!(cell_text(d, phase_list, "FillForegnd"), FILL);
    let order = crate::container::order(d);
    let at = |id: u32| order.iter().position(|x| *x == id).unwrap();
    assert!(at(lane_list) < at(phase_list), "the lanes' list behind the phases': {order:?}");
    check_session(&s2).unwrap();
}

/// Makes the structure of `made` what a drawing saved before a change holds: the frame of the `frame` look with no style row, the lanes of the `strip-centre` look, and the lane list in
/// front of the phases, then lets a command lay it out again.
fn as_saved_before(s: &mut Session, r: &Json) {
    let (frame, lane_list) = (id_at(r, "frame"), id_at(r, "lane_list"));
    let lanes = ids(&r["lanes"]);
    run(s, "container.style", json!({"ids": [frame], "style": "frame"}));
    run(s, "container.style", json!({"ids": lanes, "style": "strip-centre"}));
    s.edit("Test edit", |doc| {
        let at_page = doc.pages.iter().position(|p| p.id == 1).unwrap();
        let page = std::sync::Arc::make_mut(doc.pages.get_mut(at_page).unwrap());
        let at = page.shapes.iter().position(|x| x.id == frame).unwrap();
        let shape = std::sync::Arc::make_mut(page.shapes.get_mut(at).unwrap());
        let sheet = std::sync::Arc::make_mut(&mut shape.sheet);
        for section in sheet.sections.iter_mut().filter(|sec| sec.name.as_str() == "User") {
            std::sync::Arc::make_mut(section).retain_rows(|row| row.name.as_deref() != Some("DiaCraftSwimlaneStyle"));
        }
        // The lane list goes in front of the phases, as `swimlane.create` put it before.
        page.edit_shapes(|list| {
            let from = list.iter().position(|x| x.id == lane_list).unwrap();
            let shape = list.remove(from).unwrap();
            let first_lane = list.iter().position(|x| lanes.contains(&x.id)).unwrap();
            list.insert(first_lane, shape).unwrap();
        });
        Ok(())
    })
    .unwrap();
    // A lane resized lays the structure out again.
    run(s, "swimlane.resize", json!({"id": lanes[0], "size": 1.5}));
}

#[test]
fn a_structure_of_a_drawing_saved_before_keeps_its_look_and_has_no_style_until_one_is_applied() {
    // Lead, 2026-11-30: existing structures in old drawings must not change until a person applies a style.
    let (mut s, r) = made("horizontal");
    as_saved_before(&mut s, &r);
    let frame = id_at(&r, "frame");
    run(&mut s, "swimlane.insert", json!({"lane": frame}));
    assert_eq!(style_word(&mut s), Json::Null, "no style row, no style");
    assert_box("the frame is the box of its lists", boxed(doc(&s), frame), (1.0, 3.5, 7.0, 8.35));
    let dir = crate::odg_build::Dir::new();
    let path = dir.path("before.diacraft");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let want = snapshot(&s);
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({ "path": path }));
    assert_eq!(style_word(&mut back), Json::Null);
    assert_box("unchanged on open", boxed(doc(&back), frame), (1.0, 3.5, 7.0, 8.35));
    // Applying a style puts the lanes' list behind the phases and the bars round the lists.
    run(&mut s, "swimlane.style", json!({"style": "no-fill-2"}));
    assert_ne!(snapshot(&s), want);
    assert_box("the title bar across the top", boxed(doc(&s), frame), (1.0, 3.5, 7.0, 8.35 + TITLE_BAR));
    let order = crate::container::order(doc(&s));
    let at = |id: u32| order.iter().position(|x| *x == id).unwrap();
    assert!(at(id_at(&r, "lane_list")) < at(id_at(&r, "phase_list")), "{order:?}");
    check_session(&s).unwrap();
}

// ---- the titles and sizes of each lane -------------------------------------------------------

#[test]
fn a_structure_is_made_with_a_title_and_a_thickness_for_each_lane() {
    // The tab's Page copies each lane's title and thickness, so `swimlane.create` takes them lane by lane.
    let mut s = blank_session();
    let r = run(
        &mut s,
        "swimlane.create",
        json!({"x": 1.0, "y": 8.0, "length": 6.0, "labels": ["Sales", "Finance"], "thicknesses": [1.5, 2.0], "style": "side-fill-2"}),
    );
    let lanes = ids(&r["lanes"]);
    assert_eq!(lanes.len(), 2, "as many lanes as titles when `lanes` is not given: {r}");
    let st = structure(&mut s);
    assert_eq!(st["lanes"][0]["text"], "Sales");
    assert_eq!(st["lanes"][1]["text"], "Finance");
    assert!((st["lanes"][0]["thickness"].as_f64().unwrap() - 1.5).abs() < 1e-9, "{st}");
    assert!((st["lanes"][1]["thickness"].as_f64().unwrap() - 2.0).abs() < 1e-9, "{st}");
    assert!((st["length"].as_f64().unwrap() - 6.0).abs() < 1e-9);
    assert_eq!(st["style"], "side-fill-2");
    assert_box("lane 1", boxed(doc(&s), lanes[0]), (1.0, 6.5, 7.0, 8.0));
    assert_box("lane 2", boxed(doc(&s), lanes[1]), (1.0, 4.5, 7.0, 6.5));
    // Fewer titles or thicknesses than lanes: the rest take the placeholder and the one thickness.
    let r = run(&mut s, "swimlane.create", json!({"x": 1.0, "y": 3.0, "lanes": 3, "thickness": 0.5, "labels": ["One"], "thicknesses": [0.8]}));
    let all = run(&mut s, "swimlane.info", json!({}));
    let second = all["structures"].as_array().unwrap().iter().find(|st| st["lane_list"] == r["lane_list"]).unwrap().clone();
    let texts: Vec<&str> = second["lanes"].as_array().unwrap().iter().map(|l| l["text"].as_str().unwrap()).collect();
    assert_eq!(texts, ["One", "Function", "Function"]);
    let thick: Vec<f64> = second["lanes"].as_array().unwrap().iter().map(|l| l["thickness"].as_f64().unwrap()).collect();
    assert!((thick[0] - 0.8).abs() < 1e-9 && (thick[1] - 0.5).abs() < 1e-9 && (thick[2] - 0.5).abs() < 1e-9, "{thick:?}");
    check_session(&s).unwrap();
}

#[test]
fn titles_and_thicknesses_that_do_not_fit_are_refused_in_words_and_change_nothing() {
    let mut s = blank_session();
    let before = doc(&s).clone();
    for (params, words) in [
        (json!({"lanes": 1, "labels": ["a", "b"]}), "labels"),
        (json!({"lanes": 2, "thicknesses": [1.0, 1.0, 1.0]}), "thicknesses"),
        (json!({"labels": ["a", 7]}), "labels"),
        (json!({"thicknesses": [1.0, "thick"]}), "thicknesses"),
        (json!({"thicknesses": [0.1]}), "0.4"),
        (json!({"labels": "Sales"}), "labels"),
    ] {
        let e = s.execute("swimlane.create", &params).unwrap_err();
        assert!(e.to_string().contains(words), "{params}: {e}");
        assert!(*doc(&s) == before, "{params}: a refusal changes nothing");
    }
    // A list longer than a structure may hold is refused before it is read.
    let many: Vec<String> = (0..300).map(|i| format!("L{i}")).collect();
    let e = s.execute("swimlane.create", &json!({"labels": many})).unwrap_err();
    assert!(e.to_string().contains("256"), "{e}");
}

// ---- the twelve styles as measured (census answer) --------------------------------------------------------------------------------

#[test]
fn every_style_and_a_new_structure_draw_the_dark_edge_line_on_the_frame_and_every_lane() {
    // A solid #0C445E line on every edge of the frame and of each lane, in all twelve tiles, the start style too.
    assert!(diacraft_engine::draw::container::swimlane_style::FLOWCHART_STYLES.iter().all(|st| st.edge_line), "every row of the table");
    let (s, r) = made("horizontal");
    let d = doc(&s);
    assert_eq!(cell_text(d, id_at(&r, "frame"), "LineColor"), EDGE, "a new structure's frame");
    for lane in ids(&r["lanes"]) {
        assert_eq!(cell_text(d, lane, "LineColor"), EDGE, "a new structure's lane {lane}");
    }
}

/// A lane's title band as it holds it (its `DiaCraftContainerBand` row) and as its text block draws it (`TxtHeight`), in paper inches on a page of the default scale.
fn lane_band(d: &Document, lane: u32) -> (f64, f64) {
    (user_text(d, lane, "DiaCraftContainerBand").parse::<f64>().unwrap(), num(d, lane, "TxtHeight"))
}

#[test]
fn a_three_style_widens_every_lanes_title_band_by_a_fifth_and_the_band_stays_through_a_resize_and_a_turned_label() {
    // A "3" is its "1" with lane title bands a fifth wider, 12 mm against 10 (ours by 48 px against 40).
    for (id, ..) in styles() {
        let (mut s, r) = made("horizontal");
        run(&mut s, "swimlane.style", json!({"style": id}));
        // A "3" by its place in the gallery, the third column.
        let want = if id.ends_with("-3") { 12.0 / 25.4 } else { 10.0 / 25.4 };
        for lane in ids(&r["lanes"]) {
            let (held, drawn) = lane_band(doc(&s), lane);
            assert!((held - want).abs() < 1e-6 && (drawn - want).abs() < 1e-6, "{id}: lane {lane} holds {held} and draws {drawn}, want {want}");
        }
    }
    // The band stays through a lane resized and a label turned, and goes back to 10 mm with a "1".
    let (mut s, r) = made("horizontal");
    let lanes = ids(&r["lanes"]);
    run(&mut s, "swimlane.style", json!({"style": "fill-3"}));
    run(&mut s, "swimlane.resize", json!({"id": lanes[0], "size": 2.0}));
    run(&mut s, "swimlane.rotate_label", json!({"ids": [lanes[1]]}));
    for lane in &lanes {
        let (held, drawn) = lane_band(doc(&s), *lane);
        assert!((held - 12.0 / 25.4).abs() < 1e-6 && (drawn - 12.0 / 25.4).abs() < 1e-6, "lane {lane}: {held} {drawn}");
    }
    run(&mut s, "swimlane.style", json!({"style": "fill-1"}));
    for lane in &lanes {
        let (held, drawn) = lane_band(doc(&s), *lane);
        assert!((held - 10.0 / 25.4).abs() < 1e-6 && (drawn - 10.0 / 25.4).abs() < 1e-6, "lane {lane} back: {held} {drawn}");
    }
    check_session(&s).unwrap();
}

// ---- Margins, the cells it writes (census) -----------------------------------------------

/// The number a shape's `User` row holds, in drawing units (paper inches on a page of the default scale).
fn user_number(d: &Document, id: u32, row: &str) -> f64 {
    let text = user_text(d, id, row);
    text.parse::<f64>().unwrap_or_else(|_| panic!("shape {id}'s User.{row} holds `{text}`, no number"))
}

/// A structure of three lanes and two phases in a drawing of `units`. → (session, frame, lanes).
fn margin_structure(units: &str) -> (Session, u32, Vec<u32>) {
    let mut s = units_session(units);
    let r = run(&mut s, "swimlane.create", json!({"x": 1.0, "y": 8.0, "length": 6.0, "thickness": 1.5, "lanes": 3, "phases": 2}));
    let frame = id_at(&r, "frame");
    (s, frame, ids(&r["lanes"]))
}

/// The margin cells of a structure: the frame's `visMargins` and `msvSDContainerMargin`, and each lane's `msvSDContainerMargin`.
fn margin_cells(d: &Document, frame: u32, lanes: &[u32]) -> (f64, f64, Vec<f64>) {
    (
        user_number(d, frame, "visMargins"),
        user_number(d, frame, "msvSDContainerMargin"),
        lanes.iter().map(|l| user_number(d, *l, "msvSDContainerMargin")).collect(),
    )
}

fn assert_margin_cells(s: &mut Session, (frame, lanes): (u32, &[u32]), want: f64, what: &str) {
    let (vis, own, each) = margin_cells(doc(s), frame, lanes);
    assert!((vis - want).abs() < 1e-6, "{what}: the frame's User.visMargins is {vis}, want {want}");
    assert!(own.abs() < 1e-12, "{what}: the frame's own User.msvSDContainerMargin stays 0, not {own}");
    for (lane, m) in lanes.iter().zip(&each) {
        assert!((m - want).abs() < 1e-6, "{what}: lane {lane}'s User.msvSDContainerMargin is {m}, want {want}");
    }
    // The menu's mark is the frame's `visMargins`.
    let mark = info(s, &[frame])[0]["margin"].as_f64().unwrap();
    assert!((mark - want).abs() < 1e-6, "{what}: the frame's mark reads {mark}, want {want}");
}

#[test]
fn margins_on_a_frame_write_its_vis_margins_and_every_lanes_container_margin_at_each_of_the_nine_lengths() {
    // With the frame selected, each of the menu's nine lengths goes to the frame's User.visMargins and to each lane's User.msvSDContainerMargin; the frame's own
    // User.msvSDContainerMargin stays 0; each change is one undo step, "Change Margin".
    let (mut s, frame, lanes) = margin_structure("us");
    assert_margin_cells(&mut s, (frame, &lanes), 0.25, "a new US frame");
    for inches in [0.0, 0.0625, 0.125, 0.1875, 0.25, 0.375, 0.5, 0.75, 1.0] {
        let steps = s.history().unwrap().undo_len();
        run(&mut s, "container.margin", json!({"ids": [frame], "margin": inches}));
        assert_margin_cells(&mut s, (frame, &lanes), inches, &format!("{inches} in"));
        assert_eq!(s.history().unwrap().undo_len(), steps + 1, "{inches} in: one step");
        assert_eq!(s.history().unwrap().next_undo_label(), Some("Change Margin"), "{inches} in");
    }
    // The boxes do not move with the margin: the lists lay the structure out.
    let before = boxed(doc(&s), frame);
    run(&mut s, "container.margin", json!({"ids": [frame], "margin": 0.5}));
    assert_box("the frame", boxed(doc(&s), frame), before);
    // One undo gives the length before back, in every cell.
    run(&mut s, "edit.undo", json!({}));
    assert_margin_cells(&mut s, (frame, &lanes), 1.0, "undone");
    check_session(&s).unwrap();
}

#[test]
fn margins_in_a_metric_drawing_write_the_millimetre_lengths_to_the_same_cells() {
    // The metric menu's lengths go to the same cells (ours: the census read a US drawing).
    let (mut s, frame, lanes) = margin_structure("metric");
    assert_margin_cells(&mut s, (frame, &lanes), 7.5 / 25.4, "a new metric frame");
    for inches in [0.0, 0.098425, 0.19685, 0.393701, 0.590551, 0.787402, 1.181102, 1.574803] {
        run(&mut s, "container.margin", json!({"ids": [frame], "margin": inches}));
        assert_margin_cells(&mut s, (frame, &lanes), inches, &format!("{inches} in"));
    }
    check_session(&s).unwrap();
}

#[test]
fn the_length_already_marked_makes_no_undo_step_and_changes_nothing() {
    // "Choosing the length already marked (0.25 in on a new frame) made no undo item".
    for (units, marked) in [("us", 0.25), ("metric", 0.295276)] {
        let (mut s, frame, lanes) = margin_structure(units);
        let drawing = doc(&s).clone();
        let steps = s.history().unwrap().undo_len();
        run(&mut s, "container.margin", json!({"ids": [frame], "margin": marked}));
        assert_eq!(s.history().unwrap().undo_len(), steps, "{units}: the length marked makes no step");
        assert!(*doc(&s) == drawing, "{units}: and changes nothing");
        run(&mut s, "container.margin", json!({"ids": [frame], "margin": 0.5}));
        assert_eq!(s.history().unwrap().undo_len(), steps + 1, "{units}: another length is one step");
        let drawing = doc(&s).clone();
        run(&mut s, "container.margin", json!({"ids": [frame], "margin": 0.5}));
        assert_eq!(s.history().unwrap().undo_len(), steps + 1, "{units}: and the same again none");
        assert!(*doc(&s) == drawing, "{units}: and changes nothing");
        assert_margin_cells(&mut s, (frame, &lanes), 0.5, units);
    }
}

#[test]
fn a_new_structure_and_an_inserted_lane_write_the_starting_margin_in_the_reference_cells() {
    // A new frame starts at 0.25 in in a US drawing (the census read 0.2500 in) and 7.5 mm in a metric one (ours), in its
    // User.visMargins and each lane's User.msvSDContainerMargin; the frame's own User.msvSDContainerMargin is 0.
    for (units, want) in [("us", 0.25), ("metric", 7.5 / 25.4)] {
        let (mut s, frame, lanes) = margin_structure(units);
        assert_margin_cells(&mut s, (frame, &lanes), want, units);
        let new = id_of(&run(&mut s, "swimlane.insert", json!({"lane": lanes[0], "where": "after"})));
        let m = user_number(doc(&s), new, "msvSDContainerMargin");
        assert!((m - want).abs() < 1e-6, "{units}: the inserted lane's User.msvSDContainerMargin is {m}, want {want}");
        // A lane's own mark reads its User.msvSDContainerMargin.
        let mark = info(&mut s, &[new])[0]["margin"].as_f64().unwrap();
        assert!((mark - want).abs() < 1e-6, "{units}: the inserted lane's mark is {mark}");
    }
}

#[test]
fn a_lane_inserted_later_takes_the_frames_current_margin() {
    // Observed, census: a fresh US flowchart of two lanes with the frame's Margins at
    // 0.5 in, and Insert > Swimlane makes a third lane whose User.msvSDContainerMargin is 0.5 in, the structure's current margin. A new structure still starts at its own.
    let (mut s, frame, lanes) = margin_structure("us");
    assert_margin_cells(&mut s, (frame, &lanes), 0.25, "a new US frame");
    run(&mut s, "container.margin", json!({"ids": [frame], "margin": 0.5}));
    let new = id_of(&run(&mut s, "swimlane.insert", json!({"lane": lanes[0], "where": "after"})));
    let m = user_number(doc(&s), new, "msvSDContainerMargin");
    assert!((m - 0.5).abs() < 1e-6, "the lane added later takes the frame's 0.5 in, not {m} in");
    assert_margin_cells(&mut s, (frame, &lanes), 0.5, "the frame and the lanes it had");
    check_session(&s).unwrap();
}

#[test]
fn an_inserted_lane_takes_a_new_lanes_margin_when_the_frame_holds_none() {
    // R260 (census): a lane added later takes the frame's User.visMargins; 0.25 in or 7.5 mm stays for a structure whose frame holds none, as for a new one.
    for (units, want) in [("us", 0.25), ("metric", 7.5 / 25.4)] {
        let (mut s, frame, lanes) = margin_structure(units);
        without_user_row(&mut s, frame, "visMargins");
        let new = id_of(&run(&mut s, "swimlane.insert", json!({"lane": lanes[0], "where": "after"})));
        let m = user_number(doc(&s), new, "msvSDContainerMargin");
        assert!((m - want).abs() < 1e-6, "{units}: the lane added to a frame that holds no margin takes {m} in, want {want} in");
        check_session(&s).unwrap();
    }
}

#[test]
fn a_lane_inserted_into_a_pool_keeps_a_pools_lane_margin() {
    // R260 (census): a BPMN pool's lanes are unchanged by the frame's margin; its lane keeps BPMN's cells and DiaCraft's 0.1 in row.
    let mut p = units_session("us");
    run(&mut p, "stencil.open", json!({"id": "bpmn"}));
    run(&mut p, "shape.drop", json!({"master": "bpmn.pool", "stencil": "bpmn", "page": 1, "x": 5.0, "y": 6.0}));
    let lane = u32::try_from(structure(&mut p)["lanes"][0]["id"].as_u64().unwrap()).unwrap();
    let new = id_of(&run(&mut p, "swimlane.insert", json!({"lane": lane, "where": "after"})));
    let m = info(&mut p, &[new])[0]["margin"].as_f64().unwrap();
    assert!((m - 0.1).abs() < 1e-6, "a lane added to a pool keeps its own margin, not the frame's: {m} in");
    check_session(&p).unwrap();
}

#[test]
fn a_structure_made_with_a_margin_gives_it_to_the_frame_and_every_lane() {
    // R260 "A new lane's margin, and the margin Insert > Page gives" (observed, census): Insert > Page makes a frame and its lanes at the page on view's margin, which
    // `swimlane.create` takes as `margin` in inches; its answer's structure tells the margin too.
    let mut s = blank_session();
    let r = run(&mut s, "swimlane.create", json!({"x": 1.0, "y": 8.0, "length": 6.0, "thickness": 1.5, "lanes": 3, "margin": 0.5}));
    let frame = id_at(&r, "frame");
    let lanes = ids(&r["lanes"]);
    assert_margin_cells(&mut s, (frame, &lanes), 0.5, "made at 0.5 in");
    let st = structure(&mut s);
    assert!((st["margin"].as_f64().unwrap() - 0.5).abs() < 1e-9, "`swimlane.info` tells the structure's margin: {st}");
    // Without a margin a new structure still starts at its own.
    let plain = run(&mut s, "swimlane.create", json!({"x": 1.0, "y": 8.0, "length": 6.0, "thickness": 1.5, "lanes": 2}));
    let plain_frame = id_at(&plain, "frame");
    let plain_lanes = ids(&plain["lanes"]);
    assert_margin_cells(&mut s, (plain_frame, &plain_lanes), 0.25, "a new structure's starting margin");
    check_session(&s).unwrap();
}

#[test]
fn the_mark_reads_the_reference_cells_and_a_lane_selected_writes_its_own_cell() {
    // The mark is the frame's User.visMargins, as another program leaves it.
    let (mut s, frame, lanes) = margin_structure("us");
    run(&mut s, "sheet.set_cell", json!({"id": frame, "cell": "User.visMargins.Value", "formula": "0.75"}));
    let mark = info(&mut s, &[frame])[0]["margin"].as_f64().unwrap();
    assert!((mark - 0.75).abs() < 1e-9, "the frame marks its visMargins: {mark}");
    run(&mut s, "sheet.set_cell", json!({"id": lanes[1], "cell": "User.msvSDContainerMargin.Value", "formula": "0.125"}));
    let mark = info(&mut s, &[lanes[1]])[0]["margin"].as_f64().unwrap();
    assert!((mark - 0.125).abs() < 1e-9, "a lane marks its msvSDContainerMargin: {mark}");
    // A lane selected alone takes the length in its own cell (ours: the census applied no length with a lane selected); the frame and the other lanes keep theirs.
    run(&mut s, "container.margin", json!({"ids": [lanes[0]], "margin": 0.5}));
    let (vis, _, each) = margin_cells(doc(&s), frame, &lanes);
    assert!(
        (vis - 0.75).abs() < 1e-9 && (each[0] - 0.5).abs() < 1e-9 && (each[1] - 0.125).abs() < 1e-9 && (each[2] - 0.25).abs() < 1e-9,
        "{vis} {each:?}"
    );
    // The frame chosen brings every lane to its length.
    run(&mut s, "container.margin", json!({"ids": [frame], "margin": 0.1875}));
    assert_margin_cells(&mut s, (frame, &lanes), 0.1875, "the frame chosen");
    check_session(&s).unwrap();
}

/// Removes the `User` row `name` from the shape `id` of page 1, as a drawing that never held it.
fn without_user_row(s: &mut Session, id: u32, name: &str) {
    s.edit("Test edit", |doc| {
        let at_page = doc.pages.iter().position(|p| p.id == 1).unwrap();
        let page = std::sync::Arc::make_mut(doc.pages.get_mut(at_page).unwrap());
        let at = page.shapes.iter().position(|x| x.id == id).unwrap();
        let shape = std::sync::Arc::make_mut(page.shapes.get_mut(at).unwrap());
        let sheet = std::sync::Arc::make_mut(&mut shape.sheet);
        for section in sheet.sections.iter_mut().filter(|sec| sec.name.as_str() == "User") {
            std::sync::Arc::make_mut(section).retain_rows(|row| row.name.as_deref() != Some(name));
        }
        Ok(())
    })
    .unwrap();
}

/// Gives the shape `id` of page 1 the `User` row of DiaCraft's own margin, `inches`.
fn with_own_margin_row(s: &mut Session, id: u32, inches: f64) {
    s.edit("Test edit", |doc| {
        let at = SheetRef::Shape(doc.find_shape(Owner::Page(1), id).unwrap());
        let addr = CellAddr::in_row("User", None, RowKey::name("DiaCraftContainerMargin"), "Value");
        let cell = Cell::constant(Value::from_number(inches).unwrap()).with_unit("IN");
        doc.counted_mut(&at).unwrap().set_cell(&addr, cell).unwrap();
        Ok(())
    })
    .unwrap();
}

#[test]
fn a_cross_functional_frame_and_its_lanes_read_and_write_the_reference_cell_alone() {
    // `User.DiaCraftContainerMargin` is no margin of a frame or a lane: only a build before 0.2.7 wrote it there, and no compatibility is owed to one before 1.0.0.
    let (mut s, frame, lanes) = margin_structure("us");
    for id in [frame, lanes[0]] {
        assert_eq!(user_text(doc(&s), id, "DiaCraftContainerMargin"), "", "shape {id}: a new part holds no row of DiaCraft's own");
    }
    without_user_row(&mut s, frame, "visMargins");
    without_user_row(&mut s, lanes[0], "msvSDContainerMargin");
    for id in [frame, lanes[0]] {
        with_own_margin_row(&mut s, id, 0.375);
        let margin = info(&mut s, &[id])[0]["margin"].as_f64().unwrap();
        assert!((margin - 0.25).abs() < 1e-9, "shape {id}: the default, not the row's {margin}");
    }
    run(&mut s, "container.margin", json!({"ids": [frame], "margin": 0.5}));
    assert_margin_cells(&mut s, (frame, &lanes), 0.5, "written");
    for id in [frame, lanes[0]] {
        assert!((user_number(doc(&s), id, "DiaCraftContainerMargin") - 0.375).abs() < 1e-9, "shape {id}: the row is left alone");
    }
    assert_eq!(user_text(doc(&s), lanes[1], "DiaCraftContainerMargin"), "", "and none is made");
    check_session(&s).unwrap();
}

#[test]
fn a_container_of_the_gallery_and_a_pool_keep_their_own_margin_row_and_take_the_new_step_name() {
    // Only a cross-functional frame and its lanes write the reference cells; any other container keeps `User.DiaCraftContainerMargin`.
    let mut s = units_session("us");
    let c = id_of(&run(&mut s, "container.add", json!({"x": 4.0, "y": 4.0})));
    let steps = s.history().unwrap().undo_len();
    run(&mut s, "container.margin", json!({"ids": [c], "margin": 0.5}));
    assert!((user_number(doc(&s), c, "DiaCraftContainerMargin") - 0.5).abs() < 1e-9);
    assert_eq!(user_text(doc(&s), c, "visMargins"), "", "no reference cell is added");
    assert_eq!(user_text(doc(&s), c, "msvSDContainerMargin"), "");
    assert_eq!(s.history().unwrap().undo_len(), steps + 1);
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Change Margin"));
    run(&mut s, "container.margin", json!({"ids": [c], "margin": 0.5}));
    assert_eq!(s.history().unwrap().undo_len(), steps + 1, "the margin it has makes no step");
    // A BPMN pool's lane keeps its own row, and BPMN's 6.35 mm cell.
    let mut p = units_session("us");
    run(&mut p, "stencil.open", json!({"id": "bpmn"}));
    run(&mut p, "shape.drop", json!({"master": "bpmn.pool", "stencil": "bpmn", "page": 1, "x": 5.0, "y": 6.0}));
    let lane = u32::try_from(structure(&mut p)["lanes"][0]["id"].as_u64().unwrap()).unwrap();
    run(&mut p, "container.margin", json!({"ids": [lane], "margin": 0.5}));
    assert!((user_number(doc(&p), lane, "DiaCraftContainerMargin") - 0.5).abs() < 1e-9);
    assert!((user_number(doc(&p), lane, "msvSDContainerMargin") - 0.25).abs() < 1e-6, "BPMN's cell stays");
}

// ---- the frame's heading height (census) ------------------------------

/// The frame's `User.visHeadingHeight` a new structure has: 0.5 in in a US-units drawing (observed, census) and 10 mm in a metric one (the metric stencil's own value, the reading).
fn heading_height(units: &str) -> f64 {
    if units == "us" { 0.5 } else { 10.0 / 25.4 }
}

#[test]
fn a_new_frames_heading_height_is_half_an_inch_in_a_us_drawing_and_ten_millimetres_in_a_metric_one() {
    // Seed: a new cross-functional frame's User.visHeadingHeight is 0.5 in in a US-units drawing and 10 mm in a metric one; a pool keeps 12.7 mm.
    for units in ["us", "metric"] {
        let (s, frame, _) = margin_structure(units);
        let k = diacraft_engine::draw::units_per_inch(doc(&s), 1);
        let h = user_number(doc(&s), frame, "visHeadingHeight") / k;
        assert!((h - heading_height(units)).abs() < 1e-6, "{units}: the frame's User.visHeadingHeight is {h} in, want {}", heading_height(units));
    }
    let mut p = units_session("metric");
    run(&mut p, "stencil.open", json!({"id": "bpmn"}));
    run(&mut p, "shape.drop", json!({"master": "bpmn.pool", "stencil": "bpmn", "page": 1, "x": 5.0, "y": 6.0}));
    let frame = u32::try_from(structure(&mut p)["frame"].as_u64().unwrap()).unwrap();
    assert!((user_number(doc(&p), frame, "visHeadingHeight") - 12.7 / 25.4).abs() < 1e-6, "a pool keeps BPMN's 12.7 mm");
}

/// A structure of two lanes and two phases at (1, 8), 6 inches long, the lanes 1.5 inches thick, in a drawing of `units`: its lists' box is (1, 5, 7, 8.35) in paper inches.
fn bar_structure(units: &str) -> (Session, Json) {
    let mut s = units_session(units);
    let r = run(&mut s, "swimlane.create", json!({"x": 1.0, "y": 8.0, "length": 6.0, "thickness": 1.5, "lanes": 2, "phases": 2}));
    (s, r)
}

/// A shape's box in paper inches.
fn paper_box(s: &Session, id: u32) -> (f64, f64, f64, f64) {
    let k = diacraft_engine::draw::units_per_inch(doc(s), 1);
    let (l, b, r, t) = boxed(doc(s), id);
    (l / k, b / k, r / k, t / k)
}

/// The frame's box round lists at (1, 5, 7, 8.35) with a title bar `bar` thick on the top (or the left, `side_title`) and, for a style with one, an edge band a third of it on the other side.
fn frame_round_lists(bar: f64, side_title: bool, edge: bool) -> (f64, f64, f64, f64) {
    let e = if edge { bar / 3.0 } else { 0.0 };
    if side_title { (1.0 - bar, 5.0, 7.0, 8.35 + e) } else { (1.0 - e, 5.0, 7.0, 8.35 + bar) }
}

#[test]
fn the_frames_title_bar_is_as_thick_as_its_heading_height_and_the_lists_lie_beside_it() {
    // Seed: the frame's title bar is drawn as thick as its User.visHeadingHeight (DiaCraft's reading): 0.5 in on a new US frame, 10 mm on a metric one; the lists
    // lie clear of it (the frame grows outside its lists, so the lanes stay where they were asked).
    for units in ["us", "metric"] {
        let bar = heading_height(units);
        let (mut s, r) = bar_structure(units);
        let frame = id_at(&r, "frame");
        assert_box(&format!("{units}: the frame"), paper_box(&s, frame), frame_round_lists(bar, false, true));
        let k = diacraft_engine::draw::units_per_inch(doc(&s), 1);
        assert!((num(doc(&s), frame, "TxtHeight") / k - bar).abs() < 1e-6, "{units}: the title's text block is the bar");
        assert_box(&format!("{units}: the lane list"), paper_box(&s, id_at(&r, "lane_list")), (1.0, 5.0, 7.0, 8.0));
        assert_box(&format!("{units}: the phase list"), paper_box(&s, id_at(&r, "phase_list")), (1.0, 5.0, 7.0, 8.35));
        // Every style keeps it, on its own side.
        for (id, side_title, _, edge) in styles() {
            run(&mut s, "swimlane.style", json!({"style": id}));
            assert_box(&format!("{units} {id}: the frame"), paper_box(&s, frame), frame_round_lists(bar, side_title, edge));
        }
        check_session(&s).unwrap();
    }
}

#[test]
fn a_frame_draws_the_heading_height_it_holds_and_a_drawing_saved_before_takes_its_cell_when_a_style_is_put_on() {
    // A frame's bar is its own User.visHeadingHeight, whatever wrote it (a file's value).
    let (mut s, r) = bar_structure("us");
    let frame = id_at(&r, "frame");
    run(&mut s, "sheet.set_cell", json!({"id": frame, "cell": "User.visHeadingHeight.Value", "formula": "0.75"}));
    run(&mut s, "swimlane.style", json!({"style": "fill-1"}));
    assert_box("the frame takes the cell's 0.75 in", paper_box(&s, frame), frame_round_lists(0.75, false, true));
    // A drawing saved before a change: no style row, the frame the box of its lists, and the 10 mm every frame was given. It is as it was until a style is put on, which draws the cell's bar.
    let (mut s, r) = bar_structure("us");
    let frame = id_at(&r, "frame");
    as_saved_before(&mut s, &r);
    run(&mut s, "sheet.set_cell", json!({"id": frame, "cell": "User.visHeadingHeight.Value", "formula": format!("{}", 10.0 / 25.4)}));
    run(&mut s, "swimlane.resize", json!({"id": ids(&r["lanes"])[0], "size": 1.5}));
    assert_box("no style, no bar", paper_box(&s, frame), (1.0, 5.0, 7.0, 8.35));
    run(&mut s, "swimlane.style", json!({"style": "no-fill-1"}));
    assert_box("the cell's 10 mm bar", paper_box(&s, frame), frame_round_lists(10.0 / 25.4, false, true));
    check_session(&s).unwrap();
}

// ---- the words on a bar (DiaCraft's reading: R260 leaves the title's colour open) -------------------------------------------------------------

#[test]
fn a_title_typed_on_a_new_frame_is_white_on_its_bar_in_one_step_and_a_colour_of_the_persons_own_stays() {
    // A new structure wears Style No Fill 1 from the start, when its frame has no words: a title typed after takes the style's white, as a title a style is put on does.
    for units in ["us", "metric"] {
        let (mut s, r) = bar_structure(units);
        let frame = id_at(&r, "frame");
        let steps = s.history().unwrap().undo_len();
        run(&mut s, "shape.set_text", json!({"id": frame, "text": "Hiring process"}));
        assert_eq!(character(doc(&s), frame, "Color"), "#FFFFFF", "{units}: the title typed on the bar is white");
        assert_eq!(s.history().unwrap().undo_len(), steps + 1, "{units}: one step for the words and their colour");
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(user_text(doc(&s), frame, "DiaCraftSwimlaneStyle"), "no-fill-1");
        assert_eq!(character(doc(&s), frame, "Color"), "0", "{units}: one undo takes both back (0, the colour the frame inherits)");
        check_session(&s).unwrap();
    }
    // A colour the person gave the title stays when the words change.
    let (mut s, r) = bar_structure("us");
    let frame = id_at(&r, "frame");
    run(&mut s, "shape.set_text", json!({"id": frame, "text": "Hiring"}));
    run(&mut s, "text.format", json!({"ids": [frame], "color": "#FF0000"}));
    run(&mut s, "shape.set_text", json!({"id": frame, "text": "Hiring process"}));
    assert_eq!(character(doc(&s), frame, "Color"), "#FF0000", "the person's red stays");
    // A frame with no bar (a drawing saved before a change) takes no colour of the style's.
    let (mut s, r) = made("horizontal");
    as_saved_before(&mut s, &r);
    let frame = id_at(&r, "frame");
    run(&mut s, "shape.set_text", json!({"id": frame, "text": "Old"}));
    assert_eq!(character(doc(&s), frame, "Color"), "0", "an old frame's words keep the colour they inherit");
}

#[test]
fn a_label_typed_on_an_empty_lane_and_words_put_in_by_a_range_are_white_on_the_lanes_band() {
    // A structure made with empty lane labels (the gallery's samples are), each lane's band filled: a label typed later is white, as a label a style is put on is.
    let mut s = blank_session();
    let r = run(&mut s, "swimlane.create", json!({"x": 1.0, "y": 8.0, "length": 6.0, "thickness": 1.5, "lanes": 2, "phases": 1, "label": ""}));
    let lanes = ids(&r["lanes"]);
    assert_eq!(character(doc(&s), lanes[0], "Color"), "0", "an empty label holds no colour of its own (0, inherited)");
    run(&mut s, "shape.set_text", json!({"id": lanes[0], "text": "Sales"}));
    run(&mut s, "shape.set_text", json!({"id": lanes[1], "text": "Ops", "start": 0, "end": 0}));
    for lane in &lanes {
        assert_eq!(character(doc(&s), *lane, "Color"), "#FFFFFF", "lane {lane}");
    }
    // A phase has no bar: its words keep the drawing's colour.
    let phase = ids(&r["phases"])[0];
    run(&mut s, "shape.set_text", json!({"id": phase, "text": "Plan"}));
    assert_eq!(character(doc(&s), phase, "Color"), "0", "a phase's label keeps the colour it inherits");
    check_session(&s).unwrap();
}
