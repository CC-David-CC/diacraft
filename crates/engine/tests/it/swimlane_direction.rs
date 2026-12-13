//! Arrange > Direction (`swimlane.direction`; census F43 and census answer): a cross-functional flowchart runs from left to right, or,
//! seen in a mirror, from right to left (`docs/editing-commands.md`). The first test is the census's own flowchart, in paper inches. The later ones are census answers
//! Standing lanes keep the page's routing, a side title and a pool's name strip go to the other side with the frame moved by their width, and a pool turns too.

use diacraft_doc::Document;
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::container::{assert_box, boxed, members};
use crate::edit::{doc, drop_shape, id_of, num};
use crate::odg_build::Dir;
use crate::swimlane::{ids, made, structure, user_text};
use crate::{bad_params_msg, blank_session, check_session, run, snapshot};

fn one_id(v: &Json, key: &str) -> u32 {
    u32::try_from(v[key].as_u64().unwrap_or_else(|| panic!("no {key} in {v}"))).unwrap()
}

fn right_to_left(s: &mut Session) -> Json {
    run(s, "swimlane.direction", json!({"direction": "right_to_left"}))
}

fn left_to_right(s: &mut Session) -> Json {
    run(s, "swimlane.direction", json!({"direction": "left_to_right"}))
}

fn headings(st: &Json, part: &str) -> Vec<String> {
    st[part].as_array().unwrap().iter().map(|p| p["heading"].as_str().unwrap().to_owned()).collect()
}

fn order(st: &Json, part: &str) -> Vec<u32> {
    st[part].as_array().unwrap().iter().map(|p| one_id(p, "id")).collect()
}

/// A rectangle 1 in wide and 0.5 high, centred at (`x`, `y`).
fn rectangle(s: &mut Session, x: f64, y: f64) -> u32 {
    let id = drop_shape(s, "rectangle", x, y);
    run(s, "shape.resize", json!({"id": id, "x": x - 0.5, "y": y - 0.25, "width": 1.0, "height": 0.5}));
    id
}

fn near(what: &str, got: f64, want: f64) {
    assert!((got - want).abs() < 1.0e-6, "{what}: got {got}, want {want}");
}

/// The shapes the connector `line` is glued to, in the order of its ends, each with the part it is glued to (3 is the whole shape).
fn glued(d: &Document, line: u32) -> Vec<(u32, u32)> {
    let page = d.page(1).unwrap();
    let mut found: Vec<(String, u32, u32)> = page
        .connects
        .iter()
        .filter(|c| c.from_sheet == line)
        .map(|c| (c.from_cell.as_deref().unwrap_or("").to_owned(), c.to_sheet, c.to_part.unwrap_or(0)))
        .collect();
    found.sort();
    found.into_iter().map(|(_, to, part)| (to, part)).collect()
}

#[test]
fn right_to_left_mirrors_the_flowchart_as_the_census_read_it_and_one_undo_gives_it_back() {
    // Two lanes and two phases, lane titles at the left; the lanes 10.5 in long about x = 5.5; the first phase 4.75 in wide; the page's routing Left to Right.
    let mut s = blank_session();
    run(&mut s, "page.set_routing", json!({"style": "flowchart", "direction": "left_to_right"}));
    let r = run(&mut s, "swimlane.create", json!({"x": 0.25, "y": 8.0, "length": 10.5, "thickness": 1.5, "lanes": 2, "phases": 2}));
    let (frame, lane_list, phase_list) = (one_id(&r, "frame"), one_id(&r, "lane_list"), one_id(&r, "phase_list"));
    let (lanes, phases) = (ids(&r["lanes"]), ids(&r["phases"]));
    run(&mut s, "swimlane.resize", json!({"id": phases[0], "size": 4.75}));
    let top = rectangle(&mut s, 6.625, 7.0);
    let bottom = rectangle(&mut s, 6.625, 5.75);
    // The census glued the connector to the whole shapes: a shape with no connection point is glued to that way.
    for shape in [top, bottom] {
        run(&mut s, "sheet.delete_section", json!({"id": shape, "section": "Connection"}));
    }
    let line = id_of(&run(&mut s, "connector.add", json!({"from": {"id": top}, "to": {"id": bottom}})));
    assert_eq!(glued(doc(&s), line), [(top, 3), (bottom, 3)], "the fixture: glued whole at both ends");
    near("the line starts", num(doc(&s), line, "BeginX"), 6.625);
    near("the line starts", num(doc(&s), line, "BeginY"), 6.75);
    near("the line ends", num(doc(&s), line, "EndX"), 6.625);
    near("the line ends", num(doc(&s), line, "EndY"), 6.0);
    assert_box("the first phase", boxed(doc(&s), phases[0]), (0.25, 5.0, 5.0, 8.35));
    assert_box("the second phase", boxed(doc(&s), phases[1]), (5.0, 5.0, 10.75, 8.35));
    let frame_was = boxed(doc(&s), frame);
    assert_eq!(structure(&mut s)["direction"], "left_to_right");
    assert_eq!(user_text(doc(&s), phase_list, "msvSDListDirection"), "0");
    let before = doc(&s).clone();
    let steps = snapshot(&s).undo_steps;

    let answer = run(&mut s, "swimlane.direction", json!({"id": frame, "direction": "right_to_left"}));
    assert_eq!(answer["changed"], true);
    assert_eq!(snapshot(&s).undo_steps, steps + 1, "one undo step");
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Change Direction"));
    let d = doc(&s);
    // The frame and the lanes do not move or change size; the phases swap and keep their widths, mirrored about the middle (5.5).
    assert_box("the frame", boxed(d, frame), frame_was);
    assert_box("the lane list", boxed(d, lane_list), (0.25, 5.0, 10.75, 8.0));
    assert_box("the first lane", boxed(d, lanes[0]), (0.25, 6.5, 10.75, 8.0));
    assert_box("the second lane", boxed(d, lanes[1]), (0.25, 5.0, 10.75, 6.5));
    assert_box("the second phase is on the left, as wide", boxed(d, phases[1]), (0.25, 5.0, 6.0, 8.35));
    assert_box("the first phase is on the right, as wide", boxed(d, phases[0]), (6.0, 5.0, 10.75, 8.35));
    // The phase list's direction value goes from 0 to 1; the frame's and the lane list's own values are unchanged.
    assert_eq!(user_text(d, phase_list, "msvSDListDirection"), "1");
    assert_eq!(user_text(d, lane_list, "msvSDListDirection"), "2");
    assert_eq!(user_text(d, frame, "RTL"), "0");
    // What is inside mirrors with the phases, and the connector, glued whole at both ends, follows its shapes.
    near("the upper shape", num(d, top, "PinX"), 4.375);
    near("the upper shape", num(d, top, "PinY"), 7.0);
    near("the lower shape", num(d, bottom, "PinX"), 4.375);
    near("the line starts", num(d, line, "BeginX"), 4.375);
    near("the line starts", num(d, line, "BeginY"), 6.75);
    near("the line ends", num(d, line, "EndX"), 4.375);
    near("the line ends", num(d, line, "EndY"), 6.0);
    assert_eq!(glued(d, line), [(top, 3), (bottom, 3)], "both ends stay glued to the whole shapes");
    assert_eq!(members(&mut s, lanes[0]), [top]);
    assert_eq!(members(&mut s, lanes[1]), [bottom]);
    let st = structure(&mut s);
    assert_eq!(st["direction"], "right_to_left");
    assert_eq!(headings(&st, "lanes"), ["right", "right"], "the lane titles are at the right edge");
    assert_eq!(headings(&st, "phases"), ["top", "top"]);
    assert_eq!(order(&st, "phases"), phases, "the first phase is still the first");
    // Page Setup's Direction reads Right to Left too.
    assert_eq!(run(&mut s, "page.routing", json!({}))["direction"], "right_to_left");
    check_session(&s).unwrap();
    // One Undo puts everything back.
    run(&mut s, "edit.undo", json!({}));
    assert!(*doc(&s) == before, "one undo gives the drawing back");
    assert_eq!(structure(&mut s)["direction"], "left_to_right");
    assert_eq!(run(&mut s, "page.routing", json!({}))["direction"], "left_to_right");
}

#[test]
fn left_to_right_again_is_the_mirror_back_and_the_direction_it_has_is_no_step() {
    let (mut s, r) = made("horizontal");
    let parts: Vec<u32> = [one_id(&r, "frame"), one_id(&r, "lane_list"), one_id(&r, "phase_list")]
        .into_iter()
        .chain(ids(&r["lanes"]))
        .chain(ids(&r["phases"]))
        .collect();
    let held = drop_shape(&mut s, "rectangle", 2.0, 7.25);
    let boxes: Vec<_> = parts.iter().chain([&held]).map(|id| boxed(doc(&s), *id)).collect();
    let steps = snapshot(&s).undo_steps;
    assert_eq!(left_to_right(&mut s)["changed"], false, "it runs left to right already");
    assert_eq!(snapshot(&s).undo_steps, steps);
    assert_eq!(right_to_left(&mut s)["changed"], true);
    assert_eq!(right_to_left(&mut s)["changed"], false, "and right to left already");
    assert_eq!(snapshot(&s).undo_steps, steps + 1);
    assert_eq!(left_to_right(&mut s)["changed"], true);
    for (id, was) in parts.iter().chain([&held]).zip(boxes) {
        assert_box(&format!("shape {id} is where it was"), boxed(doc(&s), *id), was);
    }
    let st = structure(&mut s);
    assert_eq!(st["direction"], "left_to_right");
    assert_eq!(headings(&st, "lanes"), ["left", "left"]);
    check_session(&s).unwrap();
}

#[test]
fn a_direction_that_is_neither_and_a_page_with_no_swimlanes_are_refused_in_words() {
    let (mut s, _) = made("horizontal");
    let before = snapshot(&s);
    let e = s.execute("swimlane.direction", &json!({"direction": "sideways"})).unwrap_err();
    assert!(bad_params_msg(&e).contains("left_to_right or right_to_left"), "{e}");
    let e = s.execute("swimlane.direction", &json!({})).unwrap_err();
    assert!(bad_params_msg(&e).contains("missing `direction`"), "{e}");
    assert_eq!(snapshot(&s), before);
    let mut blank = blank_session();
    let e = blank.execute("swimlane.direction", &json!({"direction": "right_to_left"})).unwrap_err();
    assert!(e.to_string().contains("the page has no swimlanes"), "{e}");
}

#[test]
fn a_flowchart_with_a_lane_on_a_locked_layer_is_refused_and_nothing_changes() {
    let (mut s, r) = made("horizontal");
    let lane = ids(&r["lanes"])[1];
    run(&mut s, "layer.add", json!({"name": "Frozen"}));
    run(&mut s, "layer.assign", json!({"ids": [lane], "layers": ["Frozen"]}));
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    let before = snapshot(&s);
    let e = s.execute("swimlane.direction", &json!({"direction": "right_to_left"})).unwrap_err();
    assert!(e.to_string().contains("which is locked"), "{e}");
    assert_eq!(snapshot(&s), before);
}

#[test]
fn a_routing_style_that_takes_no_direction_is_left_as_it_is() {
    let (mut s, _) = made("horizontal");
    run(&mut s, "page.set_routing", json!({"style": "right_angle"}));
    right_to_left(&mut s);
    assert_eq!(run(&mut s, "page.routing", json!({}))["style"], "right_angle");
    assert_eq!(structure(&mut s)["direction"], "right_to_left");
}

#[test]
fn standing_lanes_run_from_the_right_with_their_phase_labels_at_the_right() {
    // Not read for standing lanes: the owner's ruling of 2026-12-11, the same mirror until a census reading says otherwise.
    let (mut s, r) = made("vertical");
    let (frame, lane_list, phase_list) = (one_id(&r, "frame"), one_id(&r, "lane_list"), one_id(&r, "phase_list"));
    let (lanes, phases) = (ids(&r["lanes"]), ids(&r["phases"]));
    let held = drop_shape(&mut s, "rectangle", 3.0, 5.0);
    assert_eq!(members(&mut s, lanes[1]), [held]);
    // The lanes stand from x = 1 to 4, the band of phases at their left from 0.65.
    assert_box("the first lane", boxed(doc(&s), lanes[0]), (1.0, 2.0, 2.5, 8.0));
    let frame_was = boxed(doc(&s), frame);
    right_to_left(&mut s);
    let d = doc(&s);
    assert_box("the frame", boxed(d, frame), frame_was);
    assert_box("the first lane is at the right", boxed(d, lanes[0]), (2.15, 2.0, 3.65, 8.0));
    assert_box("the second at the left", boxed(d, lanes[1]), (0.65, 2.0, 2.15, 8.0));
    assert_box("the lane list", boxed(d, lane_list), (0.65, 2.0, 3.65, 8.0));
    assert_box("the first phase still reaches across", boxed(d, phases[0]), (0.65, 5.0, 4.0, 8.0));
    assert_eq!(user_text(d, lane_list, "msvSDListDirection"), "1");
    assert_eq!(user_text(d, phase_list, "msvSDListDirection"), "2");
    near("the shape went to the mirrored place", num(d, held, "PinX"), 1.65);
    assert_eq!(members(&mut s, lanes[1]), [held]);
    let st = structure(&mut s);
    assert_eq!(headings(&st, "lanes"), ["top", "top"], "a standing lane keeps its label at the top");
    assert_eq!(headings(&st, "phases"), ["right", "right"]);
    // A new lane is the last, at the left; a lane made wider keeps its right edge and the others make room to its left.
    let new = id_of(&run(&mut s, "swimlane.insert", json!({})));
    assert_eq!(order(&structure(&mut s), "lanes"), [lanes[0], lanes[1], new]);
    assert_box("the new lane", boxed(doc(&s), new), (-0.85, 2.0, 0.65, 8.0));
    run(&mut s, "swimlane.resize", json!({"id": lanes[0], "size": 2.0}));
    assert_box("the first lane keeps its right edge", boxed(doc(&s), lanes[0]), (1.65, 2.0, 3.65, 8.0));
    assert_box("the second made room", boxed(doc(&s), lanes[1]), (0.15, 2.0, 1.65, 8.0));
    // A Swimlane dropped on the right half of a lane goes before it, since the lanes run from the right.
    let before_it = id_of(&run(&mut s, "shape.drop", json!({"master": "xfunc.swimlane-vertical", "page": 1, "x": 1.4, "y": 4.0})));
    assert_eq!(order(&structure(&mut s), "lanes"), [lanes[0], before_it, lanes[1], new]);
    check_session(&s).unwrap();
}

#[test]
fn a_later_edit_keeps_the_way_the_flowchart_runs() {
    let (mut s, r) = made("horizontal");
    let (lane_list, lanes, phases) = (one_id(&r, "lane_list"), ids(&r["lanes"]), ids(&r["phases"]));
    right_to_left(&mut s);
    assert_box("phase 1 on the right", boxed(doc(&s), phases[0]), (4.0, 5.0, 7.0, 8.35));
    // A phase made narrower keeps its right edge; the next one, to its left, takes the room.
    run(&mut s, "swimlane.resize", json!({"id": phases[0], "size": 2.0}));
    assert_box("narrower", boxed(doc(&s), phases[0]), (5.0, 5.0, 7.0, 8.35));
    assert_box("the next took the room", boxed(doc(&s), phases[1]), (1.0, 5.0, 5.0, 8.35));
    // A separator splits a phase: the first part is at the right.
    let new = id_of(&run(&mut s, "swimlane.insert_phase", json!({"phase": phases[0]})));
    assert_box("the first part", boxed(doc(&s), phases[0]), (6.0, 5.0, 7.0, 8.35));
    assert_box("the new one", boxed(doc(&s), new), (5.0, 5.0, 6.0, 8.35));
    // At a place of the page.
    let at = id_of(&run(&mut s, "swimlane.insert_phase", json!({"phase": phases[1], "at": 3.0})));
    assert_box("right of the place", boxed(doc(&s), phases[1]), (3.0, 5.0, 5.0, 8.35));
    assert_box("left of it", boxed(doc(&s), at), (1.0, 5.0, 3.0, 8.35));
    assert_eq!(order(&structure(&mut s), "phases"), [phases[0], new, phases[1], at]);
    // A phase dragged to the left of the others is the last.
    run(&mut s, "shape.move", json!({"ids": [phases[0]], "dx": -5.5, "dy": 0.0}));
    assert_eq!(order(&structure(&mut s), "phases"), [new, phases[1], at, phases[0]]);
    assert_box("the one that was second is at the right", boxed(doc(&s), new), (6.0, 5.0, 7.0, 8.35));
    // A new lane has its title at the right too, and Rotate Lane Label goes between the right and the top.
    let lane = id_of(&run(&mut s, "swimlane.insert", json!({})));
    assert_eq!(headings(&structure(&mut s), "lanes"), ["right", "right", "right"]);
    run(&mut s, "swimlane.rotate_label", json!({"ids": [lane]}));
    assert_eq!(headings(&structure(&mut s), "lanes"), ["right", "right", "top"]);
    run(&mut s, "swimlane.rotate_label", json!({"ids": [lane]}));
    assert_eq!(headings(&structure(&mut s), "lanes"), ["right", "right", "right"]);
    // The lanes made longer grow to the left.
    run(&mut s, "swimlane.resize", json!({"id": lane_list, "length": 7.0}));
    assert_box("the first lane", boxed(doc(&s), lanes[0]), (0.0, 6.5, 7.0, 8.0));
    assert_eq!(structure(&mut s)["direction"], "right_to_left");
    check_session(&s).unwrap();
}

#[test]
fn lanes_with_no_phases_keep_the_direction_on_their_frame_and_a_first_separator_takes_it() {
    let mut s = blank_session();
    let r = run(&mut s, "swimlane.create", json!({"x": 1.0, "y": 8.0, "length": 6.0, "thickness": 1.5, "lanes": 2}));
    let frame = one_id(&r, "frame");
    right_to_left(&mut s);
    assert_eq!(structure(&mut s)["direction"], "right_to_left");
    assert_eq!(user_text(doc(&s), frame, "DiaCraftSwimlaneRightToLeft"), "1");
    assert_eq!(headings(&structure(&mut s), "lanes"), ["right", "right"]);
    let made = run(&mut s, "swimlane.insert_phase", json!({}));
    let (list, phases) = (one_id(&made, "phase_list"), ids(&made["phases"]));
    assert_box("the first phase is at the right", boxed(doc(&s), phases[0]), (4.0, 5.0, 7.0, 8.35));
    assert_box("the second at the left", boxed(doc(&s), phases[1]), (1.0, 5.0, 4.0, 8.35));
    assert_eq!(user_text(doc(&s), list, "msvSDListDirection"), "1");
    left_to_right(&mut s);
    assert_box("the mirror back", boxed(doc(&s), phases[0]), (1.0, 5.0, 4.0, 8.35));
    assert_eq!(user_text(doc(&s), list, "msvSDListDirection"), "0");
    assert_eq!(user_text(doc(&s), frame, "DiaCraftSwimlaneRightToLeft"), "0");
    assert_eq!(structure(&mut s)["direction"], "left_to_right");
    check_session(&s).unwrap();
}

#[test]
fn a_change_of_orientation_keeps_a_flowchart_running_from_the_right() {
    let (mut s, r) = made("horizontal");
    let (frame, lanes, phases) = (one_id(&r, "frame"), ids(&r["lanes"]), ids(&r["phases"]));
    let held = drop_shape(&mut s, "rectangle", 4.0, 5.75);
    right_to_left(&mut s);
    let parts: Vec<u32> = [frame].into_iter().chain(lanes.iter().copied()).chain(phases.iter().copied()).chain([held]).collect();
    let across: Vec<_> = parts.iter().map(|id| boxed(doc(&s), *id)).collect();
    run(&mut s, "swimlane.orientation", json!({"id": frame, "orientation": "vertical"}));
    let st = structure(&mut s);
    assert_eq!((st["orientation"].as_str(), st["direction"].as_str()), (Some("vertical"), Some("right_to_left")));
    assert!(boxed(doc(&s), lanes[0]).0 > boxed(doc(&s), lanes[1]).0, "the first lane is at the right");
    assert_eq!(headings(&st, "phases"), ["right", "right"]);
    assert_eq!(members(&mut s, lanes[1]), [held], "the shape is still in the second lane");
    run(&mut s, "swimlane.orientation", json!({"id": frame, "orientation": "horizontal"}));
    let st = structure(&mut s);
    assert_eq!((st["orientation"].as_str(), st["direction"].as_str()), (Some("horizontal"), Some("right_to_left")));
    assert_eq!(headings(&st, "lanes"), ["right", "right"]);
    for (id, was) in parts.iter().zip(across) {
        assert_box(&format!("shape {id} is where it was"), boxed(doc(&s), *id), was);
    }
    check_session(&s).unwrap();
}

// ---- the variants File > New draws: Direction works on them as on any flowchart ------------------------------------------------------------

/// A drawing File > New made from the kind `variant` of the Cross-Functional Flowchart in `units` (`us` or `metric`).
fn variant(variant: &str, units: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"template": "cross_functional_flowchart", "units": units, "variant": variant}));
    s
}

/// Every end of a connector that is glued on page 1: the connector, its end's cell, the shape and the part it is glued to, in a fixed order.
fn all_glue(d: &Document) -> Vec<(u32, String, u32, u32)> {
    let mut found: Vec<_> = d
        .page(1)
        .unwrap()
        .connects
        .iter()
        .map(|c| (c.from_sheet, c.from_cell.as_deref().unwrap_or("").to_owned(), c.to_sheet, c.to_part.unwrap_or(0)))
        .collect();
    found.sort();
    found
}

/// A part's box as `swimlane.info` tells it: `[left, bottom, right, top]`.
fn rect_of(part: &Json) -> [f64; 4] {
    let r: Vec<f64> = part["rect"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
    [r[0], r[1], r[2], r[3]]
}

fn same_box(what: &str, got: [f64; 4], want: [f64; 4]) {
    for (g, w) in got.iter().zip(want) {
        near(what, *g, w);
    }
}

#[test]
fn right_to_left_on_the_vertical_variant_mirrors_its_lanes_band_shapes_and_connectors() {
    // Vertical, US units (census): four lanes 1.5 in wide and 7.5 tall side by side from x = 0.5, a band of 0.25 in for the separator's title at their left from 0.25.
    let mut s = variant("vertical", "us");
    let st = structure(&mut s);
    let (frame, lane_list) = (one_id(&st, "frame"), one_id(&st, "lane_list"));
    let lanes = order(&st, "lanes");
    let phases = order(&st, "phases");
    assert_eq!((lanes.len(), phases.len()), (4, 1));
    let boxes: Vec<[f64; 4]> = st["lanes"].as_array().unwrap().iter().map(rect_of).collect();
    near("the first lane stands at the left", boxes[0][0], 0.5);
    near("the last lane ends at 6.5", boxes[3][2], 6.5);
    let phase_was = rect_of(&st["phases"][0]);
    let frame_was = rect_of(&st);
    let held: Vec<Vec<u32>> = lanes.iter().map(|l| members(&mut s, *l)).collect();
    assert_eq!(held.iter().map(Vec::len).sum::<usize>(), 11, "the sample's shapes are in the lanes");
    let pins: Vec<(u32, f64, f64)> = held.iter().flatten().map(|id| (*id, num(doc(&s), *id, "PinX"), num(doc(&s), *id, "PinY"))).collect();
    let glue = all_glue(doc(&s));
    assert_eq!(glue.len(), 24, "twelve connectors, glued at both ends");
    let before = doc(&s).clone();

    assert_eq!(right_to_left(&mut s)["changed"], true);
    let st = structure(&mut s);
    let d = doc(&s);
    assert_eq!(st["direction"], "right_to_left");
    // The lists stand from x = 0.25 to 6.5, so the mirror is about 3.375: the first lane is at the right, the band of phases at the right of the lanes.
    assert_eq!(order(&st, "lanes"), lanes, "the first lane is still the first");
    for (lane, was) in st["lanes"].as_array().unwrap().iter().zip(&boxes) {
        same_box("a lane is mirrored", rect_of(lane), [6.75 - was[2], was[1], 6.75 - was[0], was[3]]);
    }
    same_box("the frame does not move", rect_of(&st), frame_was);
    assert_box("the lane list", boxed(d, lane_list), (0.25, boxes[0][1], 6.25, boxes[0][3]));
    same_box("the phase still reaches across the lists", rect_of(&st["phases"][0]), phase_was);
    assert_eq!(headings(&st, "phases"), ["right"], "the separator's title is at the right edge, in the band of the lanes' other side");
    assert_eq!(headings(&st, "lanes"), ["top", "top", "top", "top"]);
    assert_eq!(user_text(d, lane_list, "msvSDListDirection"), "1");
    assert_box("the frame shape", boxed(d, frame), (frame_was[0], frame_was[1], frame_was[2], frame_was[3]));
    // What the lanes hold goes with them, to the mirrored place, and each is still held by the lane it was in.
    for (lane, was) in lanes.iter().zip(&held) {
        assert_eq!(&members(&mut s, *lane), was, "lane {lane} holds what it held");
    }
    for (id, x, y) in &pins {
        near("a shape is mirrored", num(doc(&s), *id, "PinX"), 6.75 - x);
        near("and keeps its height", num(doc(&s), *id, "PinY"), *y);
    }
    // The connectors are glued where they were, at both ends.
    assert_eq!(all_glue(doc(&s)), glue);
    check_session(&s).unwrap();

    // One Undo puts everything back.
    run(&mut s, "edit.undo", json!({}));
    assert!(*doc(&s) == before, "one undo gives the drawing back");
}

#[test]
fn right_to_left_and_back_on_every_variant_keeps_what_the_lanes_hold_and_what_is_glued() {
    for (kind, units) in [
        ("horizontal", "us"),
        ("horizontal", "metric"),
        ("shared_process", "us"),
        ("shared_process", "metric"),
        ("vertical", "us"),
        ("vertical", "metric"),
    ] {
        let what = format!("{kind}, {units}");
        let mut s = variant(kind, units);
        let st = structure(&mut s);
        let lanes = order(&st, "lanes");
        let standing = st["orientation"] == "vertical";
        let (lane_list, phase_list) = (one_id(&st, "lane_list"), st["phase_list"].as_u64().map(|p| u32::try_from(p).unwrap()));
        // The lists' middle across the page, in drawing units: the mirror stands on it.
        let (mut least, mut most) = (f64::MAX, f64::MIN);
        for list in std::iter::once(lane_list).chain(phase_list) {
            let (l, _, r, _) = boxed(doc(&s), list);
            least = least.min(l);
            most = most.max(r);
        }
        let middle = f64::midpoint(least, most);
        let boxes: Vec<[f64; 4]> = st["lanes"].as_array().unwrap().iter().map(rect_of).collect();
        let held: Vec<Vec<u32>> = lanes.iter().map(|l| members(&mut s, *l)).collect();
        let pins: Vec<(u32, f64, f64)> = held.iter().flatten().map(|id| (*id, num(doc(&s), *id, "PinX"), num(doc(&s), *id, "PinY"))).collect();
        let glue = all_glue(doc(&s));
        assert!(!pins.is_empty() && !glue.is_empty(), "{what}: the sample has shapes and connectors");
        let before = doc(&s).clone();

        assert_eq!(right_to_left(&mut s)["changed"], true, "{what}");
        let st = structure(&mut s);
        assert_eq!(order(&st, "lanes"), lanes, "{what}: the first lane is still the first");
        if standing {
            for (lane, was) in st["lanes"].as_array().unwrap().iter().zip(&boxes) {
                same_box(&what, rect_of(lane), [2.0 * middle - was[2], was[1], 2.0 * middle - was[0], was[3]]);
            }
            assert_eq!(headings(&st, "phases"), vec!["right"; st["phases"].as_array().unwrap().len()], "{what}");
        } else {
            for (lane, was) in st["lanes"].as_array().unwrap().iter().zip(&boxes) {
                same_box(&what, rect_of(lane), *was);
            }
            assert_eq!(headings(&st, "lanes"), vec!["right"; lanes.len()], "{what}: the lanes' titles are at the right edge");
        }
        for (lane, was) in lanes.iter().zip(&held) {
            assert_eq!(&members(&mut s, *lane), was, "{what}: lane {lane} holds what it held");
        }
        for (id, x, y) in &pins {
            near(&what, num(doc(&s), *id, "PinX"), 2.0 * middle - x);
            near(&what, num(doc(&s), *id, "PinY"), *y);
        }
        assert_eq!(all_glue(doc(&s)), glue, "{what}: glued as it was");
        check_session(&s).unwrap_or_else(|e| panic!("{what}: {e:?}"));

        // Back: the lanes and the shapes are where they were, and a change is one step.
        assert_eq!(left_to_right(&mut s)["changed"], true, "{what}");
        let st = structure(&mut s);
        for (lane, was) in st["lanes"].as_array().unwrap().iter().zip(&boxes) {
            same_box(&what, rect_of(lane), *was);
        }
        for (id, x, y) in &pins {
            near(&what, num(doc(&s), *id, "PinX"), *x);
            near(&what, num(doc(&s), *id, "PinY"), *y);
        }
        assert_eq!(all_glue(doc(&s)), glue, "{what}");
        run(&mut s, "edit.undo", json!({}));
        run(&mut s, "edit.undo", json!({}));
        assert!(*doc(&s) == before, "{what}: two undos give the drawing back");
    }
}

// ---- census answers ------------------------------------------------------------------------------------------------------

/// The page's routing as Page Setup says it: the style and the direction.
fn routing(s: &mut Session) -> (String, String) {
    let r = run(s, "page.routing", json!({}));
    (r["style"].as_str().unwrap().to_owned(), r["direction"].as_str().unwrap().to_owned())
}

/// The side a container's title is on, as its own row holds it: 0 top, 1 right, 2 bottom, 3 left.
fn heading_of(s: &Session, id: u32) -> String {
    user_text(doc(s), id, "DiaCraftContainerHeading")
}

#[test]
fn standing_lanes_keep_the_pages_routing_and_the_lists_hold_the_values_the_census_read() {
    // The Swimlane List held 0 and then 1, the Phase List 2 before and after, and Page Setup's Direction read Top to Bottom before and after.
    let (mut s, r) = made("vertical");
    run(&mut s, "page.set_routing", json!({"style": "flowchart", "direction": "top_to_bottom"}));
    let (lane_list, phase_list) = (one_id(&r, "lane_list"), one_id(&r, "phase_list"));
    assert_eq!(user_text(doc(&s), lane_list, "msvSDListDirection"), "0");
    assert_eq!(user_text(doc(&s), phase_list, "msvSDListDirection"), "2");
    assert_eq!(routing(&mut s), ("flowchart".to_owned(), "top_to_bottom".to_owned()));
    let before = doc(&s).clone();
    let steps = snapshot(&s).undo_steps;
    assert_eq!(right_to_left(&mut s)["changed"], true);
    assert_eq!(snapshot(&s).undo_steps, steps + 1, "one undo step");
    assert_eq!(structure(&mut s)["direction"], "right_to_left");
    assert_eq!(user_text(doc(&s), lane_list, "msvSDListDirection"), "1");
    assert_eq!(user_text(doc(&s), phase_list, "msvSDListDirection"), "2");
    assert_eq!(routing(&mut s), ("flowchart".to_owned(), "top_to_bottom".to_owned()), "the page's routing stays Top to Bottom");
    // The way back keeps it too, and one Undo gives the drawing back, the routing included.
    assert_eq!(left_to_right(&mut s)["changed"], true);
    assert_eq!(routing(&mut s), ("flowchart".to_owned(), "top_to_bottom".to_owned()));
    assert_eq!(user_text(doc(&s), lane_list, "msvSDListDirection"), "0");
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert!(*doc(&s) == before);
}

#[test]
fn the_routing_turns_with_lanes_that_lie_across_the_page_and_with_no_others() {
    // Lanes that lie across the page turn the routing as built; a change of orientation moves nothing of the routing (it is no direction change of the flowchart).
    let (mut s, _) = made("horizontal");
    run(&mut s, "page.set_routing", json!({"style": "flowchart", "direction": "left_to_right"}));
    right_to_left(&mut s);
    assert_eq!(routing(&mut s).1, "right_to_left");
    run(&mut s, "swimlane.orientation", json!({"orientation": "vertical"}));
    assert_eq!(routing(&mut s).1, "right_to_left", "an orientation change leaves the routing as it is");
    left_to_right(&mut s);
    assert_eq!(routing(&mut s).1, "right_to_left", "standing lanes turn no routing");
}

/// A horizontal drawing File > New made in `units`, wearing Style Side Title with Fill 2: the frame's title runs down its left edge.
fn side_titled(units: &str) -> Session {
    let mut s = variant("horizontal", units);
    run(&mut s, "swimlane.style", json!({"style": "side-fill-2"}));
    s
}

#[test]
fn a_side_title_goes_to_the_right_edge_the_frame_moves_by_its_width_and_the_lanes_stay() {
    for units in ["us", "metric"] {
        let what = units;
        let mut s = side_titled(units);
        let st = structure(&mut s);
        let (frame, lane_list) = (one_id(&st, "frame"), one_id(&st, "lane_list"));
        let lanes = order(&st, "lanes");
        let frame_was = boxed(doc(&s), frame);
        let list_was = boxed(doc(&s), lane_list);
        let lanes_was: Vec<_> = lanes.iter().map(|id| boxed(doc(&s), *id)).collect();
        // The title runs down the frame's left edge: the frame reaches beyond the lanes by it, and by no more at the right.
        let title = list_was.0 - frame_was.0;
        assert!(title > 0.3, "{what}: the title is a strip of {title} at the left");
        near(what, frame_was.2, list_was.2);
        assert_eq!(heading_of(&s, frame), "3", "{what}: the title is at the left");
        let before = doc(&s).clone();
        let steps = snapshot(&s).undo_steps;

        assert_eq!(right_to_left(&mut s)["changed"], true, "{what}");
        assert_eq!(snapshot(&s).undo_steps, steps + 1, "{what}: one undo step");
        assert_eq!(s.history().unwrap().next_undo_label(), Some("Change Direction"));
        let d = doc(&s);
        // The frame's box moved by the title's width, and its size did not change; the lanes stayed where they were.
        assert_box(what, boxed(d, frame), (frame_was.0 + title, frame_was.1, frame_was.2 + title, frame_was.3));
        assert_box(what, boxed(d, lane_list), list_was);
        for (id, was) in lanes.iter().zip(&lanes_was) {
            assert_box(what, boxed(d, *id), *was);
        }
        assert_eq!(heading_of(&s, frame), "1", "{what}: the title is at the right");
        check_session(&s).unwrap_or_else(|e| panic!("{what}: {e:?}"));

        // A later edit keeps the title at the right: a lane made thicker, a lane added.
        let thick = one_id(&st["lanes"][0], "id");
        run(&mut s, "swimlane.resize", json!({"id": thick, "size": 2.0}));
        let list_now = boxed(doc(&s), lane_list);
        near(what, boxed(doc(&s), frame).0, list_now.0);
        near(what, boxed(doc(&s), frame).2, list_now.2 + title);
        run(&mut s, "swimlane.insert", json!({}));
        let list_now = boxed(doc(&s), lane_list);
        near(what, boxed(doc(&s), frame).0, list_now.0);
        near(what, boxed(doc(&s), frame).2, list_now.2 + title);
        run(&mut s, "edit.undo", json!({}));
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(heading_of(&s, frame), "1", "{what}");

        // Left to Right moves it back, the same width.
        assert_eq!(left_to_right(&mut s)["changed"], true, "{what}");
        assert_box(what, boxed(doc(&s), frame), frame_was);
        assert_eq!(heading_of(&s, frame), "3", "{what}");
        // One Undo each: the drawing is as it was.
        run(&mut s, "edit.undo", json!({}));
        run(&mut s, "edit.undo", json!({}));
        assert!(*doc(&s) == before, "{what}: undone, the drawing is as it was");
    }
}

#[test]
fn a_side_title_keeps_its_side_in_each_format_and_after_a_later_edit() {
    for ext in ["diacraft", "vsdx", "odg"] {
        let mut s = side_titled("us");
        let st = structure(&mut s);
        let (frame, lane_list) = (one_id(&st, "frame"), one_id(&st, "lane_list"));
        let first = one_id(&st["lanes"][0], "id");
        let title = boxed(doc(&s), lane_list).0 - boxed(doc(&s), frame).0;
        right_to_left(&mut s);
        let dir = Dir::new();
        let path = dir.path(&format!("side.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({ "path": path }));
        assert_eq!(structure(&mut back)["direction"], "right_to_left", "{ext}");
        assert_eq!(heading_of(&back, frame), "1", "{ext}: the title is at the right");
        let list = boxed(doc(&back), lane_list);
        assert_box(ext, boxed(doc(&back), frame), (list.0, boxed(doc(&back), frame).1, list.2 + title, boxed(doc(&back), frame).3));
        // An edit made after the file was opened keeps the title at the right.
        run(&mut back, "swimlane.resize", json!({"id": first, "size": 2.0}));
        let list = boxed(doc(&back), lane_list);
        near(ext, boxed(doc(&back), frame).0, list.0);
        near(ext, boxed(doc(&back), frame).2, list.2 + title);
        // Left to Right on the reopened drawing puts it back.
        left_to_right(&mut back);
        let list = boxed(doc(&back), lane_list);
        near(ext, boxed(doc(&back), frame).0, list.0 - title);
        near(ext, boxed(doc(&back), frame).2, list.2);
        assert_eq!(heading_of(&back, frame), "3", "{ext}");
    }
}

#[test]
fn an_ordinary_styles_title_stays_across_the_top_and_its_frame_does_not_move() {
    // Read the ordinary styles' frame unmoved: the title bar is across the top and the edge band stays on its side.
    let mut s = variant("horizontal", "us");
    let st = structure(&mut s);
    let frame = one_id(&st, "frame");
    assert_eq!(heading_of(&s, frame), "0", "the title is across the top");
    let was = boxed(doc(&s), frame);
    right_to_left(&mut s);
    assert_box("the frame", boxed(doc(&s), frame), was);
    assert_eq!(heading_of(&s, frame), "0");
}

#[test]
fn a_side_title_style_put_on_a_flowchart_that_runs_from_the_right_has_its_title_at_the_right() {
    let (mut s, r) = made("horizontal");
    let (frame, lane_list) = (one_id(&r, "frame"), one_id(&r, "lane_list"));
    right_to_left(&mut s);
    run(&mut s, "swimlane.style", json!({"style": "side-no-fill-1"}));
    assert_eq!(heading_of(&s, frame), "1", "the title is down the right edge");
    let (f, l) = (boxed(doc(&s), frame), boxed(doc(&s), lane_list));
    near("the frame begins at the lanes' left", f.0, l.0);
    assert!(f.2 > l.2 + 0.3, "the title is at the right of the lanes: {f:?} {l:?}");
    // A style whose title is across the top puts it there, and Left to Right with a side title puts it at the left.
    run(&mut s, "swimlane.style", json!({"style": "no-fill-1"}));
    assert_eq!(heading_of(&s, frame), "0");
    run(&mut s, "swimlane.style", json!({"style": "side-no-fill-1"}));
    left_to_right(&mut s);
    assert_eq!(heading_of(&s, frame), "3");
    let (f, l) = (boxed(doc(&s), frame), boxed(doc(&s), lane_list));
    near("the frame ends at the lanes' right", f.2, l.2);
    assert!(f.0 < l.0 - 0.3, "the title is at the left of the lanes: {f:?} {l:?}");
}

#[test]
fn a_change_of_orientation_keeps_a_side_title_on_the_side_the_flowchart_runs_from() {
    let (mut s, r) = made("horizontal");
    let (frame, lanes) = (one_id(&r, "frame"), ids(&r["lanes"]));
    run(&mut s, "swimlane.style", json!({"style": "side-fill-2"}));
    right_to_left(&mut s);
    assert_eq!(heading_of(&s, frame), "1");
    run(&mut s, "swimlane.orientation", json!({"id": frame, "orientation": "vertical"}));
    let st = structure(&mut s);
    assert_eq!((st["orientation"].as_str(), st["direction"].as_str()), (Some("vertical"), Some("right_to_left")));
    assert_eq!(heading_of(&s, frame), "1", "the title is still at the right");
    assert!(boxed(doc(&s), lanes[0]).0 > boxed(doc(&s), lanes[1]).0, "the first lane is at the right");
    run(&mut s, "swimlane.orientation", json!({"id": frame, "orientation": "horizontal"}));
    assert_eq!(heading_of(&s, frame), "1");
    left_to_right(&mut s);
    assert_eq!(heading_of(&s, frame), "3");
    check_session(&s).unwrap();
}

/// A pool dropped on a blank page with a second lane at its end. → the session and the pool's frame.
fn a_pool() -> (Session, u32) {
    let mut s = blank_session();
    run(&mut s, "shape.drop", json!({"master": "bpmn.pool", "page": 1, "x": 4.0, "y": 5.0}));
    run(&mut s, "swimlane.insert", json!({}));
    let frame = one_id(&structure(&mut s), "frame");
    (s, frame)
}

#[test]
fn a_pool_turns_its_name_strip_goes_to_the_right_edge_the_frame_moves_by_its_width_and_the_lanes_stay() {
    let (mut s, frame) = a_pool();
    run(&mut s, "page.set_routing", json!({"style": "flowchart", "direction": "left_to_right"}));
    let st = structure(&mut s);
    let (lane_list, lanes) = (one_id(&st, "lane_list"), order(&st, "lanes"));
    assert_eq!(lanes.len(), 2);
    let first = boxed(doc(&s), lanes[0]);
    let held = drop_shape(&mut s, "rectangle", first.0 + 0.75 * (first.2 - first.0), f64::midpoint(first.1, first.3));
    let holder = lanes.iter().copied().find(|l| members(&mut s, *l) == [held]).expect("the shape is in a lane");
    let (frame_was, list_was) = (boxed(doc(&s), frame), boxed(doc(&s), lane_list));
    let lanes_was: Vec<_> = lanes.iter().map(|id| boxed(doc(&s), *id)).collect();
    let pin_was = (num(doc(&s), held, "PinX"), num(doc(&s), held, "PinY"));
    let strip = list_was.0 - frame_was.0;
    assert!(strip > 0.29, "the name strip is at the left: {strip}");
    near("the frame ends where the lanes do", frame_was.2, list_was.2);
    assert_eq!(heading_of(&s, frame), "3");
    assert_eq!(role_of(&s, frame), "pool");
    let before = doc(&s).clone();
    let steps = snapshot(&s).undo_steps;

    let answer = run(&mut s, "swimlane.direction", json!({"id": frame, "direction": "right_to_left"}));
    assert_eq!(answer["changed"], true);
    assert_eq!(snapshot(&s).undo_steps, steps + 1, "one undo step");
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Change Direction"));
    let after = structure(&mut s);
    let d = doc(&s);
    // The frame moved by the strip's width and kept its size and its height; the lanes kept their order, places and sizes; it is still a pool.
    assert_box("the pool's frame", boxed(d, frame), (frame_was.0 + strip, frame_was.1, frame_was.2 + strip, frame_was.3));
    assert_box("the lane list", boxed(d, lane_list), list_was);
    for (id, was) in lanes.iter().zip(&lanes_was) {
        assert_box("a lane", boxed(d, *id), *was);
    }
    assert_eq!(order(&after, "lanes"), lanes);
    assert_eq!(role_of(&s, frame), "pool", "it stays a pool");
    assert_eq!(heading_of(&s, frame), "1", "the name strip is at the right");
    assert_eq!(after["direction"], "right_to_left");
    assert_eq!(headings(&after, "lanes"), ["right", "right"], "the lanes' labels go with the strip");
    // What the lane holds is at the mirrored place, in the same lane (the lanes are as wide as the lists, so it goes about their middle).
    near("the shape is mirrored", num(d, held, "PinX"), list_was.0 + list_was.2 - pin_was.0);
    near("and keeps its height", num(d, held, "PinY"), pin_was.1);
    assert_eq!(members(&mut s, holder), [held]);
    // The page's routing flows the way the lanes lie across the page, as for any structure.
    assert_eq!(routing(&mut s).1, "right_to_left");
    check_session(&s).unwrap();

    // A later edit keeps the strip at the right.
    run(&mut s, "swimlane.resize", json!({"id": lanes[0], "size": 2.0}));
    let (f, l) = (boxed(doc(&s), frame), boxed(doc(&s), lane_list));
    near("the frame begins at the lanes", f.0, l.0);
    near("and ends a strip beyond them", f.2, l.2 + strip);
    run(&mut s, "edit.undo", json!({}));

    // One Undo of the mirror puts the strip, the frame, the lanes and the routing back.
    run(&mut s, "edit.undo", json!({}));
    assert!(*doc(&s) == before, "one undo gives the pool back");
    assert_eq!(routing(&mut s).1, "left_to_right");
    // Left to Right moves it back.
    right_to_left(&mut s);
    assert_eq!(left_to_right(&mut s)["changed"], true);
    assert_box("the frame is back", boxed(doc(&s), frame), frame_was);
    assert_eq!(heading_of(&s, frame), "3");
    assert_eq!(left_to_right(&mut s)["changed"], false, "and the way it runs already is no step");
}

/// The role a swimlane shape holds in its own row.
fn role_of(s: &Session, id: u32) -> String {
    user_text(doc(s), id, "DiaCraftSwimlane")
}

#[test]
fn a_pool_keeps_its_strip_at_the_right_in_each_format() {
    for ext in ["diacraft", "vsdx", "odg"] {
        let (mut s, frame) = a_pool();
        let lane_list = one_id(&structure(&mut s), "lane_list");
        let strip = boxed(doc(&s), lane_list).0 - boxed(doc(&s), frame).0;
        right_to_left(&mut s);
        let dir = Dir::new();
        let path = dir.path(&format!("pool.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({ "path": path }));
        assert_eq!(structure(&mut back)["direction"], "right_to_left", "{ext}");
        assert_eq!(heading_of(&back, frame), "1", "{ext}");
        assert_eq!(role_of(&back, frame), "pool", "{ext}");
        let lanes = order(&structure(&mut back), "lanes");
        run(&mut back, "swimlane.resize", json!({"id": lanes[0], "size": 2.0}));
        let (f, l) = (boxed(doc(&back), frame), boxed(doc(&back), lane_list));
        near(ext, f.0, l.0);
        near(ext, f.2, l.2 + strip);
    }
}

#[test]
fn a_pool_with_standing_lanes_mirrors_its_lanes_and_leaves_its_strip_and_the_routing() {
    let (mut s, frame) = a_pool();
    run(&mut s, "swimlane.orientation", json!({"id": frame, "orientation": "vertical"}));
    run(&mut s, "page.set_routing", json!({"style": "flowchart", "direction": "top_to_bottom"}));
    let st = structure(&mut s);
    let lanes = order(&st, "lanes");
    assert_eq!(heading_of(&s, frame), "0", "the strip is across the top of standing lanes");
    let (frame_was, first_was, second_was) = (boxed(doc(&s), frame), boxed(doc(&s), lanes[0]), boxed(doc(&s), lanes[1]));
    assert!(first_was.0 < second_was.0, "the first lane is at the left");
    assert_eq!(right_to_left(&mut s)["changed"], true);
    assert_box("the frame does not move", boxed(doc(&s), frame), frame_was);
    assert_eq!(heading_of(&s, frame), "0");
    let (first, second) = (boxed(doc(&s), lanes[0]), boxed(doc(&s), lanes[1]));
    assert!(first.0 > second.0, "the first lane is at the right now: {first:?} {second:?}");
    near("the lanes keep their width", first.2 - first.0, first_was.2 - first_was.0);
    assert_eq!(routing(&mut s), ("flowchart".to_owned(), "top_to_bottom".to_owned()), "standing lanes turn no routing");
    check_session(&s).unwrap();
}

#[test]
fn a_side_title_that_puts_the_frame_past_the_page_grows_the_page_when_auto_size_is_on_and_one_undo_gives_it_back() {
    // The template's page has Auto Size on and its frame stands against the page's right edge: the title that goes to the right edge takes the frame past it.
    let mut s = side_titled("us");
    assert_eq!(run(&mut s, "page.setup", json!({}))["auto_size"], true);
    let right = |s: &mut Session| structure(s)["rect"][2].as_f64().unwrap();
    let width = |s: &mut Session| run(s, "page.setup", json!({}))["width"].as_f64().unwrap();
    let before = doc(&s).clone();
    let steps = snapshot(&s).undo_steps;
    let page_was = width(&mut s);
    right_to_left(&mut s);
    assert_eq!(snapshot(&s).undo_steps, steps + 1, "the page's growth is in the command's one step");
    assert!(right(&mut s) <= width(&mut s) + 1.0e-6, "the frame is on the page: right edge {} of a page {} wide", right(&mut s), width(&mut s));
    assert!(width(&mut s) > page_was, "the page grew");
    check_session(&s).unwrap();
    run(&mut s, "edit.undo", json!({}));
    assert!(*doc(&s) == before, "one undo gives the drawing and the page back");
    // With Auto Size off the page is the person's: it stays, and the frame goes past its edge.
    run(&mut s, "page.auto_size", json!({"on": false}));
    right_to_left(&mut s);
    assert!((width(&mut s) - page_was).abs() < 1.0e-6, "the page keeps its size");
}
