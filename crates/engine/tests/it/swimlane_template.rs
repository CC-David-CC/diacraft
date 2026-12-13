//! The Cross-Functional Flowchart template and its stencil: a drawing started from the template has its lanes and phases in place and the stencil open, and a Swimlane or a
//! Separator dropped from the stencil is **inserted** in the lanes and the phases. Rows: (Cross-Functional Flowchart template, Insert a swimlane, Phase
//! separators), C2.

use std::collections::{BTreeMap, BTreeSet};

use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::container::{assert_box, boxed, members};
use crate::edit::{doc, drop_shape, route};
use crate::odg_build::Dir;
use crate::swimlane::{structure, user_text};
use crate::{blank_session, check_session, run, snapshot};

fn ids_of(list: &Json, key: &str) -> Vec<String> {
    list[key].as_array().unwrap().iter().map(|s| s["id"].as_str().unwrap().to_owned()).collect()
}

fn started() -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "template": "cross_functional_flowchart", "units":"us" }));
    s
}

fn lane_ids(s: &mut Session) -> Vec<u32> {
    structure(s)["lanes"].as_array().unwrap().iter().map(|l| u32::try_from(l["id"].as_u64().unwrap()).unwrap()).collect()
}

fn phase_ids(s: &mut Session) -> Vec<u32> {
    structure(s)["phases"].as_array().unwrap().iter().map(|l| u32::try_from(l["id"].as_u64().unwrap()).unwrap()).collect()
}

#[test]
fn the_template_is_listed_with_its_page_and_its_stencils_and_a_drawing_started_from_it_has_three_lanes_and_three_phases() {
    // Diagram kinds: Cross-Functional Flowchart template ("the drawing opens with swimlanes already placed and the Basic Flowchart stencil beside the swimlane stencil").
    let mut s = Session::isolated();
    let r = run(&mut s, "template.list", json!({}));
    let t = r["templates"].as_array().unwrap().iter().find(|t| t["id"] == "cross_functional_flowchart").expect("the template is listed").clone();
    assert_eq!((t["name"].as_str(), t["category"].as_str()), (Some("Cross-Functional Flowchart"), Some("Flowchart")));
    assert_eq!(t["page"]["orientation"], "landscape");
    assert_eq!(ids_of(&t, "stencils"), ["flowchart", "cross-functional"]);
    assert!(t["description"].as_str().is_some_and(|d| d.contains("swimlane")));
    let mut s = started();
    assert_eq!(
        ids_of(&run(&mut s, "stencil.list", json!({})), "stencils"),
        ["flowchart", "cross-functional"],
        "the swimlane stencil is the one it shows"
    );
    let st = structure(&mut s);
    assert_eq!(st["orientation"], "horizontal");
    assert_eq!(st["lanes"].as_array().unwrap().len(), 3);
    assert_eq!(st["phases"].as_array().unwrap().len(), 3);
    let (frame, lanes) = (u32::try_from(st["frame"].as_u64().unwrap()).unwrap(), lane_ids(&mut s));
    // As wide as the page less an inch, from half an inch in, 2 inches thick under the phase band.
    // New structures start on Style No Fill 1 (owner ruling 2026-11-30): the frame keeps its title bar, as thick as its heading height (0.5 in), above its lists and its edge band, a third of it, to their left.
    assert_box("the frame", boxed(doc(&s), frame), (0.5 - 0.5 / 3.0, 1.65, 10.5, 8.0 + 0.5));
    assert_box("lane 1", boxed(doc(&s), lanes[0]), (0.5, 5.65, 10.5, 7.65));
    assert_eq!(st["lanes"][0]["text"], "Function");
    assert_eq!(st["phases"][0]["text"], "Phase");
    check_session(&s).unwrap();
}

#[test]
fn a_shape_dropped_in_a_lane_of_the_template_is_its_member_and_the_flowchart_stencil_is_beside_it() {
    let mut s = started();
    let lanes = lane_ids(&mut s);
    let held = drop_shape(&mut s, "process", 3.0, 4.0);
    assert_eq!(members(&mut s, lanes[1]), [held]);
}

#[test]
fn the_stencil_lists_the_swimlanes_and_separators_each_way() {
    let mut s = started();
    let listed = run(&mut s, "stencil.list", json!({}));
    let st = listed["stencils"].as_array().unwrap().iter().find(|x| x["id"] == "cross-functional").expect("a built-in stencil").clone();
    assert_eq!(st["name"], "Cross-Functional Flowchart Shapes");
    // The three hidden parts of a structure are not listed.
    assert_eq!(ids_of(&st, "masters"), ["xfunc.swimlane", "xfunc.swimlane-vertical", "xfunc.separator", "xfunc.separator-vertical"]);
    assert_eq!(st["masters"][0]["name"], "Swimlane");
    assert_eq!(st["masters"][2]["name"], "Separator");
}

#[test]
fn a_swimlane_dropped_from_the_stencil_is_inserted_before_or_after_the_lane_it_is_dropped_on() {
    // Diagram kinds: Insert a swimlane ("or by dragging from the stencil").
    let mut s = started();
    let lanes = lane_ids(&mut s);
    // In the lower half of lane 2 (y from 3.65 to 5.65, its middle 4.65): after it.
    let r = run(&mut s, "shape.drop", json!({"master": "Swimlane", "stencil": "cross-functional", "page": 1, "x": 5.0, "y": 4.0}));
    let new = u32::try_from(r["id"].as_u64().unwrap()).unwrap();
    assert_eq!(lane_ids(&mut s), [lanes[0], lanes[1], new, lanes[2]]);
    assert_eq!(r["name"], "Swimlane");
    // The fourth lane does not fit under the page: the template's page has Auto Size on, so it grew by a sheet and the structure moved up with the origin.
    let lift = run(&mut s, "page.setup", json!({}))["height"].as_f64().unwrap() - 8.5;
    assert!(lift > 0.0);
    // In the upper half of lane 1: before it.
    let r = run(&mut s, "shape.drop", json!({"master": "xfunc.swimlane", "page": 1, "x": 5.0, "y": 7.5 + lift}));
    let first = u32::try_from(r["id"].as_u64().unwrap()).unwrap();
    assert_eq!(lane_ids(&mut s)[0], first);
    assert_eq!(lane_ids(&mut s).len(), 5);
    // No master was added to the drawing: the part is the lanes' own.
    assert!(doc(&s).masters.iter().next().is_none(), "no master of the stencil is kept");
    check_session(&s).unwrap();
}

#[test]
fn a_separator_dropped_across_the_phases_splits_the_phase_at_the_place_it_is_dropped() {
    // Diagram kinds: Phase separators ("a separator dropped across the lanes marks a change of phase").
    let mut s = started();
    let phases = phase_ids(&mut s);
    // The phases are 10/3 inches wide from 0.5: the first ends at 3.8333...; dropped at x 2.0 it splits there.
    let r = run(&mut s, "shape.drop", json!({"master": "xfunc.separator", "page": 1, "x": 2.0, "y": 5.0}));
    let new = u32::try_from(r["id"].as_u64().unwrap()).unwrap();
    assert_eq!(phase_ids(&mut s), [phases[0], new, phases[1], phases[2]]);
    assert_box("the first part", boxed(doc(&s), phases[0]), (0.5, 1.65, 2.0, 8.0));
    assert!((boxed(doc(&s), new).0 - 2.0).abs() < 1e-9, "the new phase begins at the separator");
}

#[test]
fn on_a_page_with_no_lanes_a_swimlane_makes_a_structure_and_a_separator_is_refused() {
    // `stencil_xfunc.rs` holds the structure the drop makes.
    let mut s = blank_session();
    let why = s.execute("shape.drop", &json!({"master": "xfunc.separator", "page": 1, "x": 4.0, "y": 4.0})).unwrap_err().to_string();
    assert!(why.contains("a separator needs a cross-functional flowchart"), "{why}");
    let lane = run(&mut s, "shape.drop", json!({"master": "xfunc.swimlane", "page": 1, "x": 6.0, "y": 4.0}));
    assert!(lane["master"].is_null(), "a part of a structure, not a shape of the master: {lane}");
    assert_eq!(run(&mut s, "swimlane.info", json!({}))["structures"].as_array().unwrap().len(), 1);
    check_session(&s).unwrap();
}

// ---- lanes and the page (issue 4 of the demo video) ---------------------------------------------------------------------------------------

/// The page's size in inches: `page.setup`'s `width` and `height`.
fn page_size(s: &mut Session) -> (f64, f64) {
    let setup = run(s, "page.setup", json!({}));
    (setup["width"].as_f64().unwrap(), setup["height"].as_f64().unwrap())
}

/// The boxes of the lanes of the first structure as `swimlane.info` tells them: `[left, bottom, right, top]` in inches.
fn lane_boxes(s: &mut Session) -> Vec<[f64; 4]> {
    structure(s)["lanes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| {
            let r = l["rect"].as_array().unwrap();
            [r[0].as_f64().unwrap(), r[1].as_f64().unwrap(), r[2].as_f64().unwrap(), r[3].as_f64().unwrap()]
        })
        .collect()
}

/// Every lane of the first structure lies on the page.
fn assert_lanes_on_the_page(s: &mut Session, what: &str) {
    let (w, h) = page_size(s);
    let eps = 1e-6;
    for (k, b) in lane_boxes(s).iter().enumerate() {
        assert!(b[0] >= -eps && b[1] >= -eps && b[2] <= w + eps && b[3] <= h + eps, "{what}: lane {k} is {b:?} on a page of {w} by {h}");
    }
}

#[test]
fn the_template_and_blank_drawing_have_the_observed_resize_type() {
    // Our rule: the template's page grows by whole sheets, since a lane is added past its edge; a new drawing's page keeps the off.
    let mut s = started();
    assert_eq!(run(&mut s, "page.setup", json!({}))["auto_size"], true);
    let mut blank = Session::isolated();
    run(&mut blank, "file.new", json!({}));
    assert_eq!(run(&mut blank, "page.setup", json!({}))["auto_size"], true);
}

#[test]
fn a_fourth_lane_inserted_in_the_template_is_on_the_page_because_the_page_grew_by_a_sheet() {
    // The demo's steps: `file.new {template: "cross_functional_flowchart"}`, then `swimlane.insert {}`: the lane was at [0.5, -0.35, 10.5, 1.65] on a page 8.5 inches high.
    let mut s = started();
    assert_eq!(page_size(&mut s), (11.0, 8.5));
    let r = run(&mut s, "swimlane.insert", json!({}));
    assert_eq!(r["index"], 3);
    assert_eq!(lane_boxes(&mut s).len(), 4);
    assert_lanes_on_the_page(&mut s, "a fourth lane");
    // Whole sheets of the printer paper (Letter, landscape: 11 by 8.5), as Auto Size grows any page.
    assert_eq!(page_size(&mut s), (11.0, 17.0));
    // The structure was carried with the page's origin: the lanes keep their order and thickness, and the first lane is still 0.5 inch below the top of the page.
    let boxes = lane_boxes(&mut s);
    assert!((boxes[0][3] - (17.0 - 0.5 - 0.35)).abs() < 1e-6, "the first lane's top: {boxes:?}");
    for lane in &boxes {
        assert!((lane[3] - lane[1] - 2.0).abs() < 1e-6, "every lane is 2 inches thick: {boxes:?}");
    }
    check_session(&s).unwrap();
}

#[test]
fn a_lane_inserted_before_the_first_pushes_the_others_down_and_the_page_grows_for_them_too() {
    // The new lane is on the page at the top; the lane that was the last is the one pushed past the bottom.
    let mut s = started();
    let lanes = lane_ids(&mut s);
    run(&mut s, "swimlane.insert", json!({"lane": lanes[0], "where": "before"}));
    assert_eq!(lane_boxes(&mut s).len(), 4);
    assert_lanes_on_the_page(&mut s, "a lane before the first");
    assert_eq!(page_size(&mut s), (11.0, 17.0));
    check_session(&s).unwrap();
}

#[test]
fn a_swimlane_dropped_from_the_stencil_grows_the_page_as_an_inserted_one_does() {
    let mut s = started();
    run(&mut s, "shape.drop", json!({"master": "xfunc.swimlane", "page": 1, "x": 5.0, "y": 4.0}));
    assert_eq!(lane_boxes(&mut s).len(), 4);
    assert_lanes_on_the_page(&mut s, "a dropped swimlane");
}

#[test]
fn a_lane_made_thicker_and_lanes_turned_over_their_diagonal_take_the_page_with_them() {
    // The two other commands that put lanes where there were none: a lane resized pushes the ones after it, and turning the structure makes a column of the lanes.
    let mut s = started();
    let lanes = lane_ids(&mut s);
    run(&mut s, "swimlane.resize", json!({"id": lanes[0], "size": 5.0}));
    assert_lanes_on_the_page(&mut s, "a thicker lane");
    assert!(page_size(&mut s).1 > 8.5);
    let mut t = started();
    run(&mut t, "swimlane.orientation", json!({"orientation": "vertical"}));
    assert_lanes_on_the_page(&mut t, "vertical lanes");
    assert_eq!(page_size(&mut t), (11.0, 17.0), "ten inches of lanes under the top margin: one more sheet");
}

#[test]
fn lanes_inserted_up_to_the_most_a_list_takes_all_stay_on_the_page_and_the_page_stays_in_whole_sheets() {
    let mut s = started();
    let mut made = 3;
    loop {
        match s.execute("swimlane.insert", &json!({})) {
            Ok(_) => made += 1,
            Err(e) => {
                assert!(e.to_string().contains("at most 256 lanes"), "{e}");
                break;
            }
        }
        assert!(made <= 256, "the cap holds");
    }
    assert_eq!(made, 256);
    assert_eq!(lane_boxes(&mut s).len(), 256);
    assert_lanes_on_the_page(&mut s, "256 lanes");
    let (w, h) = page_size(&mut s);
    assert_eq!(w, 11.0);
    assert!((h / 8.5 - (h / 8.5).round()).abs() < 1e-9, "a whole number of sheets of 8.5 inches: {h}");
    check_session(&s).unwrap();
}

#[test]
fn a_page_with_auto_size_off_does_not_grow_for_a_lane_as_the_rule_says() {
    // Auto Size is the page's own choice (`page.auto_size`): off, a lane put past the edge stays there and the page is as it was (is about Auto Size on).
    let mut s = started();
    run(&mut s, "page.auto_size", json!({"on": false}));
    run(&mut s, "swimlane.insert", json!({}));
    assert_eq!(page_size(&mut s), (11.0, 8.5));
    let boxes = lane_boxes(&mut s);
    assert!(boxes[3][1] < 0.0, "the fourth lane is past the bottom edge: {boxes:?}");
}

// ---- the kinds of the template --------------------------------------------------------------------

const MM: f64 = 1.0 / 25.4;

fn kind(variant: &str, units: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"template": "cross_functional_flowchart", "units": units, "variant": variant}));
    s
}

fn near(what: &str, got: f64, want: f64) {
    assert!((got - want).abs() < 1e-6, "{what}: got {got}, want {want}");
}

/// The width, the height and the middle of a box as `swimlane.info` tells it (`[left, bottom, right, top]`).
fn measures(rect: &Json) -> [f64; 4] {
    let r: Vec<f64> = rect.as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
    [r[2] - r[0], r[3] - r[1], f64::midpoint(r[0], r[2]), f64::midpoint(r[1], r[3])]
}

/// How many shapes of page 1 are instances of each master, by the master's name.
fn masters(s: &Session) -> BTreeMap<String, usize> {
    let d = doc(s);
    let mut found = BTreeMap::new();
    for shape in d.page(1).unwrap().shapes.iter() {
        if let Some(name) = shape.master.and_then(|m| d.master(m)).and_then(|m| m.name.as_deref()) {
            *found.entry(name.to_owned()).or_insert(0) += 1;
        }
    }
    found
}

fn counted(want: &[(&str, usize)]) -> BTreeMap<String, usize> {
    want.iter().map(|(name, n)| ((*name).to_owned(), *n)).collect()
}

/// Every connector of page 1 is glued at both its ends, and every other shape of a sample is held by a lane. A connector has no master (`connector.add` draws DiaCraft's own),
/// so the page's glue names them.
fn assert_wired(s: &mut Session, connectors: usize, held: usize, what: &str) {
    let d = doc(s);
    let page = d.page(1).unwrap();
    let ids: BTreeSet<u32> = page.connects.iter().map(|c| c.from_sheet).collect();
    assert_eq!(ids.len(), connectors, "{what}: the connectors");
    for id in &ids {
        assert_eq!(page.connects.iter().filter(|c| c.from_sheet == *id).count(), 2, "{what}: connector {id} is glued at both ends");
    }
    let in_lanes: usize = lane_ids(s).into_iter().map(|lane| members(s, lane).len()).sum();
    assert_eq!(in_lanes, held, "{what}: the shapes the lanes hold");
}

/// The lanes of the first structure, each as (width, height), in their order.
fn lane_sizes(s: &mut Session) -> Vec<(f64, f64)> {
    structure(s)["lanes"].as_array().unwrap().iter().map(|l| measures(&l["rect"])).map(|m| (m[0], m[1])).collect()
}

/// The structure's frame has this width and height with its middle here.
fn assert_frame(s: &mut Session, [width, height, x, y]: [f64; 4], what: &str) {
    let got = measures(&structure(s)["rect"]);
    near(&format!("{what}: the frame's width"), got[0], width);
    near(&format!("{what}: the frame's height"), got[1], height);
    near(&format!("{what}: the middle's x"), got[2], x);
    near(&format!("{what}: the middle's y"), got[3], y);
}

#[test]
fn the_template_list_names_the_four_kinds_of_the_cross_functional_flowchart_in_order_and_no_other_template_has_any() {
    let mut s = Session::isolated();
    let r = run(&mut s, "template.list", json!({}));
    for t in r["templates"].as_array().unwrap() {
        if t["id"] != "cross_functional_flowchart" {
            assert!(t.get("variant_choices").is_none(), "{}", t["id"]);
            continue;
        }
        let kinds: Vec<(&str, &str)> =
            t["variant_choices"].as_array().unwrap().iter().map(|v| (v["id"].as_str().unwrap(), v["name"].as_str().unwrap())).collect();
        assert_eq!(
            kinds,
            [
                ("cross_functional", "Cross-Functional Flowchart"),
                ("horizontal", "Horizontal Cross-Functional Flowchart"),
                ("shared_process", "Shared Process Cross-Functional Flowchart"),
                ("vertical", "Vertical Cross-Functional Flowchart"),
            ]
        );
    }
}

#[test]
fn horizontal_in_metric_units_is_three_lanes_of_277_by_30_mm_with_a_sample_of_six_shapes_and_six_connectors() {
    let mut s = kind("horizontal", "metric");
    let (w, h) = page_size(&mut s);
    near("the page's width", w, 297.0 * MM);
    near("the page's height", h, 210.0 * MM);
    let st = structure(&mut s);
    assert_eq!(st["orientation"], "horizontal");
    assert_eq!(st["phases"].as_array().unwrap().len(), 1, "one separator");
    let lanes = lane_sizes(&mut s);
    assert_eq!(lanes.len(), 3);
    for (width, height) in lanes {
        near("a lane's length", width, 277.0 * MM);
        near("a lane's thickness", height, 30.0 * MM);
    }
    assert_frame(&mut s, [277.0 * MM, 105.0 * MM, 148.5 * MM, 147.5 * MM], "horizontal");
    near("the frame's margin", st["margin"].as_f64().unwrap(), 7.5 * MM);
    let frame = u32::try_from(st["frame"].as_u64().unwrap()).unwrap();
    near("the frame's heading", user_text(doc(&s), frame, "visHeadingHeight").parse().unwrap(), 10.0 * MM);
    assert_eq!(masters(&s), counted(&[("Start/End", 2), ("Process", 3), ("Decision", 1)]));
    assert_wired(&mut s, 6, 6, "horizontal");
    check_session(&s).unwrap();
}

#[test]
fn shared_process_in_us_units_is_three_lanes_of_10_5_by_1_25_inches_with_a_sample_of_eight_shapes_and_eight_connectors() {
    let mut s = kind("shared_process", "us");
    assert_eq!(page_size(&mut s), (11.0, 8.5));
    let st = structure(&mut s);
    assert_eq!(st["orientation"], "horizontal");
    assert_eq!(st["phases"].as_array().unwrap().len(), 1, "one separator");
    let lanes = lane_sizes(&mut s);
    assert_eq!(lanes.len(), 3);
    for (width, height) in lanes {
        near("a lane's length", width, 10.5);
        near("a lane's thickness", height, 1.25);
    }
    assert_frame(&mut s, [10.5, 4.5, 5.5, 6.0], "shared process");
    assert_eq!(masters(&s), counted(&[("Start/End", 2), ("Process", 4), ("Decision", 1), ("Document", 1)]));
    assert_wired(&mut s, 8, 8, "shared process");
    check_session(&s).unwrap();
}

#[test]
fn vertical_in_us_units_is_four_lanes_side_by_side_with_a_sample_of_eleven_shapes_and_twelve_connectors() {
    let mut s = kind("vertical", "us");
    assert_eq!(page_size(&mut s), (11.0, 8.5), "landscape, and no sheet was added");
    let st = structure(&mut s);
    assert_eq!(st["orientation"], "vertical");
    assert_eq!(st["phases"].as_array().unwrap().len(), 1, "one separator");
    let boxes = lane_boxes(&mut s);
    assert_eq!(boxes.len(), 4);
    for (i, b) in boxes.iter().enumerate() {
        near("a lane's width", b[2] - b[0], 1.5);
        near("a lane's height", b[3] - b[1], 7.5);
        near("a lane stands beside the one before it", b[0], 0.5 + 1.5 * i as f64);
    }
    assert_frame(&mut s, [6.25, 8.0, 3.375, 4.245], "vertical");
    assert_eq!(masters(&s), counted(&[("Start/End", 2), ("Process", 7), ("Decision", 2)]));
    assert_wired(&mut s, 12, 11, "vertical");
    check_session(&s).unwrap();
}

#[test]
fn the_units_the_census_did_not_read_take_our_sizes_and_the_sample_stays_whole() {
    let mut s = kind("horizontal", "us");
    assert_frame(&mut s, [10.5, 4.5, 5.5, 6.0], "horizontal, US");
    assert_wired(&mut s, 6, 6, "horizontal, US");
    let mut s = kind("shared_process", "metric");
    assert_frame(&mut s, [277.0 * MM, 105.0 * MM, 148.5 * MM, 147.5 * MM], "shared process, metric");
    assert_wired(&mut s, 8, 8, "shared process, metric");
    let mut s = kind("vertical", "metric");
    assert_frame(&mut s, [165.0 * MM, 190.0 * MM, 92.5 * MM, 105.0 * MM], "vertical, metric");
    assert_wired(&mut s, 12, 11, "vertical, metric");
    let (w, h) = page_size(&mut s);
    near("no sheet was added across", w, 297.0 * MM);
    near("or down", h, 210.0 * MM);
}

#[test]
fn a_variant_drawing_is_new_with_nothing_to_undo_and_says_its_kind() {
    let mut s = Session::isolated();
    let r = run(&mut s, "file.new", json!({"template": "cross_functional_flowchart", "units": "us", "variant": "vertical"}));
    assert_eq!(r["template"]["variant"], "vertical");
    assert_eq!(r["template"]["id"], "cross_functional_flowchart");
    assert!(s.path().is_none() && !s.is_dirty(), "unsaved, with no file");
    assert_eq!(run(&mut s, "file.status", json!({}))["dirty"], false);
    assert!(s.execute("edit.undo", &json!({})).is_err(), "no step to undo");
    assert_eq!(ids_of(&run(&mut s, "stencil.list", json!({})), "stencils"), ["flowchart", "cross-functional"]);
}

#[test]
fn the_first_kind_is_the_templates_own_drawing() {
    let mut plain = started();
    let mut named = Session::isolated();
    let r = run(&mut named, "file.new", json!({"template": "cross_functional_flowchart", "units": "us", "variant": "cross_functional"}));
    assert_eq!(r["template"]["variant"], "cross_functional");
    assert_eq!(structure(&mut named), structure(&mut plain));
    assert_eq!(doc(&named).page(1).unwrap().shapes.len(), doc(&plain).page(1).unwrap().shapes.len());
}

#[test]
fn a_variant_of_no_template_is_refused_and_the_drawing_stays() {
    let mut s = blank_session();
    run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 2.0}));
    let before = snapshot(&s);
    for params in [
        json!({"template": "basic_flowchart", "variant": "vertical"}),
        json!({"variant": "vertical"}),
        json!({"template": "cross_functional_flowchart", "variant": "sideways"}),
        json!({"template": "cross_functional_flowchart", "variant": 3}),
        json!({"template": "cross_functional_flowchart", "variant": "vertical", "wizard": {"empty": true}}),
        json!({"sample": "order_process", "variant": "vertical"}),
    ] {
        let why = s.execute("file.new", &params).unwrap_err().to_string();
        assert!(why.contains("variant"), "{params}: {why}");
        assert_eq!(snapshot(&s), before, "{params}");
    }
}

#[test]
fn the_separators_band_of_a_variant_stays_when_the_lanes_are_laid_out_again_even_after_a_save() {
    for ext in ["diacraft", "vsdx", "odg"] {
        let mut s = kind("shared_process", "us");
        let dir = Dir::new();
        let path = dir.path(&format!("variant.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({ "path": path }));
        let lanes = lane_ids(&mut back);
        run(&mut back, "swimlane.resize", json!({"id": lanes[0], "size": 2.0}));
        // The heading 0.5, the separator's band 0.25, one lane 2 inches and two of 1.25.
        near(&format!("{ext}: the frame's height"), measures(&structure(&mut back)["rect"])[1], 0.5 + 0.25 + 2.0 + 2.5);
    }
}

#[test]
fn swimlane_create_takes_a_band_of_its_own_and_refuses_one_out_of_range() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "us"}));
    let made = json!({"x": 1.0, "y": 7.0, "length": 6.0, "thickness": 1.0, "lanes": 2, "phases": 1, "style": "no-fill-2"});
    let mut with = made.clone();
    with["phase_band"] = json!(0.5);
    run(&mut s, "swimlane.create", with);
    near("the heading, the band and two lanes", measures(&structure(&mut s)["rect"])[1], 0.5 + 0.5 + 2.0);
    for bad in [0.05, 4.5, -1.0, 0.0] {
        let mut with = made.clone();
        with["phase_band"] = json!(bad);
        let why = s.execute("swimlane.create", &with).unwrap_err().to_string();
        assert!(why.contains("`phase_band` must be from 0.1 to 4 inches"), "{bad}: {why}");
    }
}

#[test]
fn no_connector_of_a_sample_runs_through_a_shape() {
    for variant in ["horizontal", "shared_process", "vertical"] {
        for units in ["us", "metric"] {
            let s = kind(variant, units);
            let d = doc(&s);
            let page = d.page(1).unwrap();
            // The shapes of the sample are the ones with a master: the parts of the structure and the connectors have none.
            let shapes: Vec<_> = page.shapes.iter().filter(|sh| sh.master.is_some()).map(|sh| (sh.id, boxed(d, sh.id))).collect();
            let connectors: BTreeSet<u32> = page.connects.iter().map(|c| c.from_sheet).collect();
            for connector in connectors {
                let path = route(d, connector);
                for pair in path.windows(2) {
                    let (a, b) = (pair[0], pair[1]);
                    for (shape, (left, bottom, right, top)) in &shapes {
                        // A run is level or upright, so its box is the run itself. Touching an edge is how a connector reaches a shape.
                        let through =
                            a.0.min(b.0) < right - 0.01 && a.0.max(b.0) > left + 0.01 && a.1.min(b.1) < top - 0.01 && a.1.max(b.1) > bottom + 0.01;
                        assert!(!through, "{variant}, {units}: connector {connector} runs through shape {shape}: {path:?}");
                    }
                }
            }
        }
    }
}

/// Every separator of the first structure has a title strip this deep: the height of its title's text block.
fn assert_strips(s: &mut Session, deep: f64, what: &str) {
    for id in phase_ids(s) {
        let held = run(s, "sheet.cell", json!({"id": id, "page": 1, "cell": "TxtHeight"}))["value"].as_f64().unwrap();
        near(&format!("{what}: the title strip of separator {id}"), held, deep);
    }
}

#[test]
fn a_separators_title_strip_is_as_deep_as_a_band_of_the_structures_own_and_one_inserted_later_takes_the_same() {
    for (variant, units, band) in [("horizontal", "metric", 5.0 * MM), ("vertical", "metric", 5.0 * MM), ("shared_process", "us", 0.25)] {
        let what = format!("{variant}, {units}");
        let mut s = kind(variant, units);
        assert_strips(&mut s, band, &what);
        run(&mut s, "swimlane.insert_phase", json!({}));
        assert_eq!(phase_ids(&mut s).len(), 2, "{what}");
        assert_strips(&mut s, band, &format!("{what}, after another separator"));
        check_session(&s).unwrap();
    }
}
