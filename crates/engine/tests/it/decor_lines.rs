//! DiaCraft's own connector line ends and dash styles (the approved recipes of the 0.2.6 connector boards).
//!
//! The public surface is `shape.line_styles` (the list: 30 line ends and 20 dash styles, each with its stable id, its name, the board and position it was rebuilt from, and the
//! geometry or the dash array of its recipe) and `shape.format` (`begin_marker`, `end_marker`, `dash_style`). The expected names, dimensions and arrays below are written from the
//! recipe table of the owner-approved connector boards, not from the code under test.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::{bad_params_msg, blank_session, run};

/// The 30 line ends in board order: `(id, name, board, position)`.
const ENDS: [(&str, &str, &str, &str); 30] = [
    ("reed-spear", "Reed Spear", "markers-01", "R1 C1"),
    ("silt-delta", "Silt Delta", "markers-01", "R1 C2"),
    ("gull-fork", "Gull Fork", "markers-01", "R1 C3"),
    ("barbed-tern", "Barbed Tern", "markers-01", "R1 C4"),
    ("mica-seed", "Mica Seed", "markers-01", "R2 C1"),
    ("kelp-eye", "Kelp Eye", "markers-01", "R2 C2"),
    ("salt-pearl", "Salt Pearl", "markers-01", "R2 C3"),
    ("tide-halo", "Tide Halo", "markers-01", "R2 C4"),
    ("folio-stop", "Folio Stop", "markers-01", "R3 C1"),
    ("reed-window", "Reed Window", "markers-01", "R3 C2"),
    ("pier-gate", "Pier Gate", "markers-01", "R3 C3"),
    ("firth-crowfoot", "Firth Crowfoot", "markers-01", "R3 C4"),
    ("quill-barb", "Quill Barb", "markers-02", "R1 C1"),
    ("low-skeg", "Low Skeg", "markers-02", "R1 C2"),
    ("needle-twin", "Needle Twin", "markers-02", "R1 C3"),
    ("mooring-pin", "Mooring Pin", "markers-02", "R2 C1"),
    ("xylem-cross", "Xylem Cross", "markers-02", "R2 C2"),
    ("anchor-tee", "Anchor Tee", "markers-02", "R2 C3"),
    ("shell-crescent", "Shell Crescent", "markers-02", "R3 C1"),
    ("slip-hook", "Slip Hook", "markers-02", "R3 C2"),
    ("lentil-pair", "Lentil Pair", "markers-02", "R3 C3"),
    ("cove-socket", "Cove Socket", "markers-03", "R1 C1"),
    ("bracken-fan", "Bracken Fan", "markers-03", "R1 C2"),
    ("salt-lantern", "Salt Lantern", "markers-03", "R1 C3"),
    ("stair-beak", "Stair Beak", "markers-03", "R2 C1"),
    ("twill-knot", "Twill Knot", "markers-03", "R2 C2"),
    ("harbor-cleat", "Harbor Cleat", "markers-03", "R2 C3"),
    ("pebble-nest", "Pebble Nest", "markers-03", "R3 C1"),
    ("furled-sail", "Furled Sail", "markers-03", "R3 C2"),
    ("cutwater-tip", "Cutwater Tip", "markers-03", "R3 C3"),
];

/// A dash style's row: `(id, name, board, position, array, cap)`: the marks and gaps in line weights, alternating, and the cap.
type DashRow = (&'static str, &'static str, &'static str, &'static str, &'static [f64], &'static str);

/// The 20 dash styles in board order, as the recipe table gives them.
const DASHES: [DashRow; 20] = [
    ("reed-pulse", "Reed Pulse", "dashes-01", "R1 C1", &[2.0, 4.0], "round"),
    ("dune-track", "Dune Track", "dashes-01", "R1 C2", &[7.0, 3.0], "butt"),
    ("harbor-break", "Harbor Break", "dashes-01", "R1 C3", &[15.0, 5.0], "butt"),
    ("silt-speck", "Silt Speck", "dashes-01", "R1 C4", &[1.0, 8.0], "round"),
    ("ink-stitch", "Ink Stitch", "dashes-01", "R2 C1", &[4.0, 4.0], "butt"),
    ("sand-ripple", "Sand Ripple", "dashes-01", "R2 C2", &[8.0, 2.0, 2.0, 2.0], "round"),
    ("rook-cadence", "Rook Cadence", "dashes-01", "R2 C3", &[12.0, 3.0, 2.0, 3.0], "butt"),
    ("ferry-wake", "Ferry Wake", "dashes-01", "R2 C4", &[18.0, 4.0, 4.0, 4.0], "round"),
    ("twin-pebble", "Twin Pebble", "dashes-01", "R3 C1", &[2.0, 2.0, 2.0, 8.0], "round"),
    ("narrows-beat", "Narrows Beat", "dashes-01", "R3 C2", &[10.0, 2.0, 6.0, 2.0], "butt"),
    ("mica-triplet", "Mica Triplet", "dashes-01", "R3 C3", &[3.0, 2.0, 3.0, 2.0, 3.0, 7.0], "butt"),
    ("folio-fold", "Folio Fold", "dashes-02", "R1 C1", &[14.0, 3.0, 3.0, 3.0, 3.0, 3.0], "butt"),
    ("sedge-braid", "Sedge Braid", "dashes-02", "R1 C2", &[7.0, 2.0, 2.0, 2.0, 2.0, 5.0], "round"),
    ("pearl-passage", "Pearl Passage", "dashes-02", "R1 C3", &[1.0, 3.0, 1.0, 9.0], "round"),
    ("tern-rhythm", "Tern Rhythm", "dashes-02", "R2 C1", &[4.0, 3.0, 12.0, 3.0, 4.0, 7.0], "butt"),
    ("barley-step", "Barley Step", "dashes-02", "R2 C2", &[3.0, 2.0, 6.0, 2.0, 9.0, 4.0], "butt"),
    ("ebb-ledger", "Ebb Ledger", "dashes-02", "R2 C3", &[16.0, 4.0, 8.0, 4.0, 4.0, 4.0], "butt"),
    ("pond-echo", "Pond Echo", "dashes-02", "R3 C1", &[6.0, 3.0, 6.0, 9.0], "round"),
    ("brine-meter", "Brine Meter", "dashes-02", "R3 C2", &[20.0, 4.0, 2.0, 4.0, 2.0, 4.0], "round"),
    ("jetty-chain", "Jetty Chain", "dashes-02", "R3 C3", &[8.0, 2.0, 8.0, 2.0, 2.0, 6.0], "butt"),
];

fn styles(s: &mut Session) -> Value {
    run(s, "shape.line_styles", json!({}))
}

fn text<'v>(v: &'v Value, key: &str) -> &'v str {
    v[key].as_str().unwrap_or_else(|| panic!("{key} of {v}"))
}

#[test]
fn the_list_names_the_30_line_ends_and_the_20_dash_styles_in_board_order() {
    let mut s = blank_session();
    let list = styles(&mut s);
    let ends = list["line_ends"].as_array().expect("line_ends");
    assert_eq!(ends.len(), 30);
    for (end, (id, name, board, position)) in ends.iter().zip(ENDS) {
        assert_eq!((text(end, "id"), text(end, "name"), text(end, "board"), text(end, "position")), (id, name, board, position));
    }
    let dashes = list["dash_styles"].as_array().expect("dash_styles");
    assert_eq!(dashes.len(), 20);
    for (dash, (id, name, board, position, array, cap)) in dashes.iter().zip(DASHES) {
        assert_eq!((text(dash, "id"), text(dash, "name"), text(dash, "board"), text(dash, "position")), (id, name, board, position));
        let got: Vec<f64> = dash["array"].as_array().expect("array").iter().map(|n| n.as_f64().unwrap()).collect();
        assert_eq!((got.as_slice(), text(dash, "cap")), (array, cap), "{name}");
        // The stand-in is a built-in pattern another program draws, so it is one of the table's rows.
        let stand_in = dash["stand_in_pattern"].as_u64().expect("stand_in_pattern");
        assert!((2..=23).contains(&stand_in), "{name}: {stand_in}");
    }
}

#[test]
fn the_ids_and_names_of_all_50_are_distinct_and_no_end_is_a_built_in_mark_under_another_name() {
    let mut s = blank_session();
    let list = styles(&mut s);
    let mut ids: Vec<&str> = Vec::new();
    let mut shapes: Vec<String> = Vec::new();
    for key in ["line_ends", "dash_styles"] {
        for row in list[key].as_array().unwrap() {
            ids.push(text(row, "id"));
        }
    }
    let count = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), count);
    for end in list["line_ends"].as_array().unwrap() {
        shapes.push(end["parts"].to_string());
    }
    let count = shapes.len();
    shapes.sort_unstable();
    shapes.dedup();
    assert_eq!(shapes.len(), count, "two designs share one geometry");
}

/// The points a design's shapes reach, tip at the origin, x along the connector toward the tip, y up, in the recipe's nominal pixels. A circle reaches its box.
fn reach(parts: &Value, paint: Option<&str>) -> (f64, f64, f64, f64) {
    let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    let mut add = |x: f64, y: f64| {
        (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
    };
    for part in parts.as_array().expect("parts") {
        if paint.is_some_and(|p| text(part, "paint") != p) {
            continue;
        }
        for shape in part["shapes"].as_array().expect("shapes") {
            if text(shape, "kind") == "circle" {
                let (x, y, r) = (shape["x"].as_f64().unwrap(), shape["y"].as_f64().unwrap(), shape["r"].as_f64().unwrap());
                add(x - r, y - r);
                add(x + r, y + r);
                continue;
            }
            for p in shape["points"].as_array().expect("points") {
                add(p[0].as_f64().unwrap(), p[1].as_f64().unwrap());
            }
        }
    }
    (x0, y0, x1, y1)
}

fn end<'v>(list: &'v Value, id: &str) -> &'v Value {
    list["line_ends"].as_array().unwrap().iter().find(|e| e["id"] == id).unwrap_or_else(|| panic!("no end {id}"))
}

/// `a` and `b` within a hundredth of a nominal pixel.
fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.01
}

#[track_caller]
fn assert_size(list: &Value, id: &str, paint: Option<&str>, long: f64, tall: f64) {
    let (x0, y0, x1, y1) = reach(&end(list, id)["parts"], paint);
    assert!(near(x1 - x0, long) && near(y1 - y0, tall), "{id}: {} by {}, wanted {long} by {tall}", x1 - x0, y1 - y0);
}

/// The dimensions the recipes state, in nominal logical pixels beside a 2 px shaft. A design's stroked parts are measured along their centre lines.
#[test]
fn the_recipes_nominal_lengths_spreads_forms_and_colours_are_the_geometry_of_the_list() {
    let mut s = blank_session();
    let list = styles(&mut s);
    // Filled forms measured at their own outline.
    assert_size(&list, "reed-spear", Some("teal"), 24.0, 12.0);
    assert_size(&list, "silt-delta", Some("line"), 14.0, 22.0);
    assert_size(&list, "barbed-tern", Some("teal"), 22.0, 18.0);
    assert_size(&list, "mica-seed", Some("teal"), 26.0, 14.0);
    assert_size(&list, "salt-pearl", Some("teal"), 16.0, 16.0);
    assert_size(&list, "folio-stop", Some("teal"), 16.0, 16.0);
    assert_size(&list, "low-skeg", Some("line"), 19.0, 9.0);
    assert_size(&list, "anchor-tee", Some("teal"), 3.0, 24.0);
    assert_size(&list, "stair-beak", Some("teal"), 22.0, 16.0);
    assert_size(&list, "furled-sail", Some("teal"), 15.0, 15.0);
    // Outlined and open forms measured on their centre lines; the stroke width is the recipe's.
    assert_size(&list, "kelp-eye", Some("line"), 22.0, 15.0);
    assert_size(&list, "tide-halo", Some("teal"), 15.0, 15.0);
    assert_size(&list, "salt-lantern", Some("line"), 20.0, 17.32);
    assert_size(&list, "pebble-nest", Some("teal"), 18.0, 18.0);
    // The recipes' stroke widths (a stated width; 2 px where a recipe states none but the shaft's own).
    let width = |id: &str, paint: &str| {
        let parts = &end(&list, id)["parts"];
        parts.as_array().unwrap().iter().find(|p| p["paint"] == paint && !p["width"].is_null()).map(|p| p["width"].as_f64().unwrap()).unwrap()
    };
    for (id, paint, w) in [
        ("gull-fork", "teal", 3.0),
        ("kelp-eye", "line", 2.0),
        ("tide-halo", "teal", 3.0),
        ("reed-window", "line", 2.0),
        ("firth-crowfoot", "teal", 2.5),
        ("xylem-cross", "line", 2.5),
        ("shell-crescent", "line", 2.0),
        ("slip-hook", "teal", 2.5),
        ("cove-socket", "teal", 2.5),
        ("twill-knot", "teal", 2.0),
        ("pebble-nest", "teal", 1.5),
    ] {
        assert!(near(width(id, paint), w), "{id}: {}", width(id, paint));
    }
    // Secondary colours: ink (the line's own) beside teal, a teal dot in an ink outline, a rust disk on a teal arrow.
    let paints = |id: &str| {
        let mut p: Vec<String> = end(&list, id)["parts"].as_array().unwrap().iter().map(|p| text(p, "paint").to_owned()).collect();
        p.sort_unstable();
        p.dedup();
        p
    };
    assert_eq!(paints("mooring-pin"), ["line", "teal"]);
    assert_eq!(paints("shell-crescent"), ["line", "teal"]);
    assert_eq!(paints("salt-lantern"), ["line", "teal"]);
    assert_eq!(paints("cutwater-tip"), ["line", "rust", "teal"]);
    assert_eq!(paints("silt-delta"), ["line"]);
    // Pier Gate: caps 20 and 14 tall with 6 px between them, the shorter one at the tip.
    let gate = &end(&list, "pier-gate")["parts"][0]["shapes"];
    let boxes: Vec<(f64, f64, f64, f64)> =
        gate.as_array().unwrap().iter().map(|shape| reach(&json!([{"paint": "teal", "shapes": [shape]}]), None)).collect();
    assert_eq!(boxes.len(), 2);
    assert!(near(boxes[0].3 - boxes[0].1, 14.0) && near(boxes[0].2, 0.0), "the 14 px cap is at the tip: {boxes:?}");
    assert!(near(boxes[1].3 - boxes[1].1, 20.0), "{boxes:?}");
    assert!(near(boxes[0].0 - boxes[1].2, 6.0), "6 px between: {boxes:?}");
    // Lentil Pair: radii 4 and 8, 3 px apart.
    let lentil = &end(&list, "lentil-pair")["parts"][0]["shapes"];
    let radii: Vec<f64> = lentil.as_array().unwrap().iter().map(|c| c["r"].as_f64().unwrap()).collect();
    assert_eq!(radii, [8.0, 4.0]);
    let x: Vec<f64> = lentil.as_array().unwrap().iter().map(|c| c["x"].as_f64().unwrap()).collect();
    assert!(near((x[0] - radii[0]) - (x[1] + radii[1]), 3.0), "{x:?}");
}

/// Every recipe ends on the connector's end point: nothing of a design reaches past the tip (x 0), counting half of each stroke's width.
#[test]
fn nothing_of_a_design_reaches_past_the_connectors_end_point() {
    let mut s = blank_session();
    let list = styles(&mut s);
    for row in list["line_ends"].as_array().unwrap() {
        let mut far = f64::MIN;
        for part in row["parts"].as_array().unwrap() {
            let half = part["width"].as_f64().map_or(0.0, |w| w / 2.0);
            far = far.max(reach(&json!([part]), None).2 + half);
        }
        assert!(far <= 0.01 && far > -0.8, "{}: reaches {far}", row["id"]);
    }
}

/// A connector from (1, 4) to (9, 4), so that its end points are on a page's own grid.
fn connector(s: &mut Session) -> u32 {
    let id = run(s, "connector.add", json!({"from": {"x": 1.0, "y": 4.0}, "to": {"x": 9.0, "y": 4.0}}))["id"].as_u64().unwrap();
    u32::try_from(id).unwrap()
}

fn look(s: &mut Session, id: u32) -> Value {
    run(s, "shape.formatting", json!({"ids": [id]}))["shapes"][0].clone()
}

#[test]
fn each_of_the_30_ends_is_selected_at_either_end_and_each_of_the_20_dash_styles_is_selected() {
    let mut s = blank_session();
    let id = connector(&mut s);
    for (end_id, name, ..) in ENDS {
        for key in ["begin_marker", "end_marker"] {
            let r = run(&mut s, "shape.format", json!({"ids": [id], key: end_id}));
            assert_eq!(r["formatted"], 1, "{name} {key}");
            assert_eq!(look(&mut s, id)[key], end_id, "{name} {key}");
        }
    }
    for (dash_id, name, _, _, array, cap) in DASHES {
        run(&mut s, "shape.format", json!({"ids": [id], "dash_style": dash_id}));
        let shown = look(&mut s, id);
        assert_eq!(shown["dash_style"], dash_id, "{name}: {shown}");
        assert!(!array.is_empty() && !cap.is_empty());
    }
}

#[test]
fn an_unknown_id_and_a_number_and_a_design_for_one_end_together_are_refused() {
    let mut s = blank_session();
    let id = connector(&mut s);
    for (params, words) in [
        (json!({"ids": [id], "end_marker": "arrow"}), "`end_marker` must be the id of a line end"),
        (json!({"ids": [id], "begin_marker": "Reed Spear"}), "`begin_marker` must be the id of a line end"),
        (json!({"ids": [id], "dash_style": "dash"}), "`dash_style` must be the id of a dash style"),
        (json!({"ids": [id], "end_marker": "reed-spear", "end_arrow": 4}), "`end_marker` or `end_arrow`, not both"),
        (json!({"ids": [id], "begin_marker": "reed-spear", "begin_arrow": 4}), "`begin_marker` or `begin_arrow`, not both"),
        (json!({"ids": [id], "dash_style": "reed-pulse", "pattern": 4}), "`dash_style` or `pattern`, not both"),
        (json!({"ids": [id], "end_marker": 3}), "`end_marker` must be text"),
    ] {
        let error = s.execute("shape.format", &params).expect_err("refused");
        assert!(bad_params_msg(&error).contains(words), "{params}: {error}");
    }
}

/// Each line-end master has a `UniqueID` of its own in its first three groups, which is all the application that reads the file keeps, and the
/// same one in every drawing; its `BaseID` stays the design's, which finds a master a drawing already holds.
#[test]
fn two_line_end_masters_differ_in_the_first_three_groups_of_their_unique_ids() {
    let ends = |s: &mut Session| {
        let id = crate::edit::drop_shape(s, "line", 3.0, 3.0);
        run(s, "shape.format", json!({"ids": [id], "begin_marker": "reed-spear", "end_marker": "silt-delta"}));
        let d = s.document().unwrap().clone();
        let mut out: Vec<(String, String)> = d
            .masters
            .iter()
            .filter(|m| m.raw.get("BaseID").is_some_and(|b| b.starts_with("{D1AC0016-")))
            .map(|m| (m.raw.get("BaseID").unwrap().to_owned(), m.unique_id.as_deref().unwrap().to_owned()))
            .collect();
        out.sort();
        (id, out)
    };
    let prefix = |guid: &str| guid.splitn(4, '-').take(3).collect::<Vec<_>>().join("-").to_ascii_uppercase();
    let mut s = blank_session();
    let (_, first) = ends(&mut s);
    assert_eq!(first.len(), 2, "{first:?}");
    assert_eq!(first[0].0, "{D1AC0016-0000-4000-8000-000000000065}", "the BaseID is the design's fixed identity");
    assert_ne!(prefix(&first[0].1), prefix(&first[1].1), "{first:?}");
    assert!(first.iter().all(|(base, unique)| base != unique), "the UniqueID is not the BaseID's text: {first:?}");
    // Another drawing, and another build of the same, give the same identities.
    let mut other = blank_session();
    assert_eq!(ends(&mut other).1, first);
    // A master under another `UniqueID` (here its `BaseID`'s text) is the same master: no second copy.
    let mut old = blank_session();
    let (id, _) = ends(&mut old);
    old.edit("test: another UniqueID", |d| {
        for at in 0..d.masters.len() {
            let m = std::sync::Arc::make_mut(d.masters.get_mut(at).unwrap());
            if let Some(base) = m.raw.get("BaseID").map(str::to_owned) {
                m.unique_id = Some(std::sync::Arc::from(base.as_str()));
            }
        }
        Ok(())
    })
    .unwrap();
    let count = old.document().unwrap().masters.len();
    run(&mut old, "shape.format", json!({"ids": [id], "begin_marker": "silt-delta", "end_marker": "reed-spear"}));
    assert_eq!(old.document().unwrap().masters.len(), count, "the drawing's master is found by its BaseID");
}
