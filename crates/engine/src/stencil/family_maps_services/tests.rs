//! The building services, plant and security stencils against their specifications, through the commands a person's program runs: each spec's V1 (the masters, in
//! order, by id and name) and V2 (the scale), the units, every master's M20 vectors ([`vectors`], read from the vectors' sentences alone), the menu rows, the ports
//! The ducts (to 3) and the corner letters.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod vectors;

use std::collections::BTreeMap;

use diacraft_doc::{CellAddr, Owner, Resolver, SheetRef};
use serde_json::{Value, json};
use vectors::{US_SIZES, VECTORS, Vector};

use crate::Session;
use crate::stencil::flowchart::b01_tests::{layers, menu, number, run};
use crate::stencil::{Units, find_master};

/// The sixteen stencils and their titles (each spec's R8).
const STENCILS: [(&str, &str); 16] = [
    ("hvac-ductwork", "HVAC Ductwork"),
    ("hvac-equipment", "HVAC Equipment"),
    ("registers-grills-diffusers", "Registers Grills and Diffusers"),
    ("hvac-controls", "HVAC Controls"),
    ("hvac-controls-equipment", "HVAC Controls Equipment"),
    ("plumbing", "Plumbing"),
    ("pipes-1", "Pipes and Valves - Pipes 1"),
    ("pipes-2", "Pipes and Valves - Pipes 2"),
    ("valves-1", "Pipes and Valves - Valves 1"),
    ("valves-2", "Pipes and Valves - Valves 2"),
    ("shop-floor-machines", "Shop Floor - Machines and Equipment"),
    ("warehouse-shipping", "Warehouse - Shipping and Receiving"),
    ("shop-floor-storage", "Shop Floor - Storage and Distribution"),
    ("alarm-access-control", "Alarm and Access Control"),
    ("initiation-annunciation", "Initiation and Annunciation"),
    ("video-surveillance", "Video Surveillance"),
];

/// What DiaCraft does not do as a vector says, each by name: the master and the thing that differs, with the reason. A gap that closes fails the test until it is taken off.
const GAPS: [(&str, &str); 3] = [
    // Right-Angle, Straight and Curved Connector and Reset Connector are the window's connector rows: the spec's line holds no Actions row for them, so `shape.actions` lists none.
    ("hvac-ductwork.flexible-duct", "menu"),
    ("video-surveillance.wire-connecter", "menu"),
    // The Power connection is 7.07 mm end to end on the blank page and 108.55 mm on the control-logic page, both at 1:1: no scale explains it; the blank page's is built.
    ("hvac-controls.power-connection", "metric template page"),
];

/// The one-dimensional masters whose size follows a rule of their own and drop with a line or a `Height` that is not the declared size, each as
/// a share of it: the Fan blades is a line of no length, and the Power connection is 7.07 mm falling at 45 degrees, so its `Height` is the fall.
const OWN_RULE: [(&str, (f64, f64)); 2] =
    [("hvac-equipment.fan-blades", (0.0, 1.0)), ("hvac-controls.power-connection", (1.0, -7.07 * std::f64::consts::FRAC_1_SQRT_2 / 5.0))];

/// `declared`, the length and `Height` of `id`, as a drop of it makes them.
fn as_dropped(id: &str, declared: (f64, f64)) -> (f64, f64) {
    let share = OWN_RULE.iter().find(|(known, _)| *known == id).map_or((1.0, 1.0), |(_, share)| *share);
    (declared.0 * share.0, declared.1 * share.1)
}

/// A new drawing of `units` (`us` or `metric`) with `stencil` open.
fn drawing(units: &str, stencil: &str) -> Session {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({"units": units}));
    run(&mut s, "stencil.open", json!({"id": stencil}));
    s
}

/// A metric drawing at 1 : `denominator` with `stencil` open.
fn metric_at(stencil: &str, denominator: f64) -> Session {
    let mut s = drawing("metric", stencil);
    run(&mut s, "page.scale", json!({"page": 1, "paper": 1.0, "paper_unit": "mm", "drawing": denominator, "drawing_unit": "mm"}));
    s
}

/// A drawing of `units` whose page is at 1 : `denominator`, in the page's own units.
fn scaled(units: &str, stencil: &str, denominator: f64) -> Session {
    let mut s = drawing(units, stencil);
    let unit = if units == "us" { "in" } else { "mm" };
    run(&mut s, "page.scale", json!({"page": 1, "paper": 1.0, "paper_unit": unit, "drawing": denominator, "drawing_unit": unit}));
    s
}

fn drop_at(s: &mut Session, stencil: &str, master: &str, x: f64, y: f64) -> u32 {
    let answer = run(s, "shape.drop", json!({"master": master, "stencil": stencil, "page": 1, "x": x, "y": y}));
    u32::try_from(answer["id"].as_u64().unwrap_or_else(|| panic!("{master}: {answer}"))).unwrap()
}

fn drop(s: &mut Session, stencil: &str, master: &str) -> u32 {
    drop_at(s, stencil, master, 4.0, 4.0)
}

/// The listing of a stencil: its masters' ids, in order, as `stencil.list` gives them.
fn listing(s: &mut Session, stencil: &str) -> Vec<String> {
    let answer = run(s, "stencil.list", json!({}));
    let found =
        answer["stencils"].as_array().unwrap().iter().find(|e| e["id"] == stencil).cloned().unwrap_or_else(|| panic!("{stencil} is not listed"));
    found["masters"].as_array().unwrap().iter().map(|m| m["id"].as_str().unwrap().to_owned()).collect()
}

/// A cell of a shape on page 1 as a number, if it holds one.
fn held(s: &Session, id: u32, cell: &CellAddr) -> Option<f64> {
    let doc = s.document()?;
    let at = doc.find_shape(Owner::Page(1), id)?;
    let found = Resolver::new(doc).resolve(&SheetRef::Shape(at), cell)?;
    found.value.cell.and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number)
}

fn number_of(doc: &diacraft_doc::Document, id: u32, cell: &str) -> f64 {
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    Resolver::new(doc)
        .resolve(&SheetRef::Shape(at), &CellAddr::direct(cell))
        .and_then(|found| found.value.cell.and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number))
        .unwrap_or(0.0)
}

/// The length of a one-dimensional shape, in inches of drawing units.
fn length(s: &mut Session, id: u32) -> f64 {
    (number(s, id, "EndX") - number(s, id, "BeginX")).hypot(number(s, id, "EndY") - number(s, id, "BeginY"))
}

/// Connection points as shares of the width and height from the box's lower left corner (a line's from its begin), to a thousandth.
fn shares(s: &mut Session, id: u32) -> Vec<(f64, f64)> {
    let (w, h) = (number(s, id, "Width"), number(s, id, "Height"));
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let reader = crate::draw::Reader::new(doc);
    let pose = reader.pose(&SheetRef::Shape(at));
    let round = |v: f64| (v * 1000.0).round() / 1000.0;
    crate::draw::connection_points(doc, 1, id)
        .iter()
        .map(|p| {
            let (x, y) = pose.down_vector((p.x - pose.pin.0, p.y - pose.pin.1));
            let (lx, ly) = (x + number_of(doc, id, "LocPinX"), y + number_of(doc, id, "LocPinY"));
            (if w.abs() > 1e-9 { round(lx / w) } else { round(lx) }, if h.abs() > 1e-9 { round(ly / h) } else { round(ly) })
        })
        .collect()
}

/// The Shape Data of a shape: (row, label, hidden, value text).
fn data(s: &mut Session, id: u32) -> Vec<(String, String, bool, Value)> {
    let fields = run(s, "shapedata.list", json!({"id": id, "page": 1, "hidden": true}));
    fields["fields"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| {
            (
                f["name"].as_str().or_else(|| f["row"].as_str()).unwrap_or_default().to_owned(),
                f["label"].as_str().unwrap_or_default().trim().to_owned(),
                f["invisible"].as_bool().unwrap_or(false),
                f["value"].clone(),
            )
        })
        .collect()
}

/// The shown Shape Data labels of a shape, in order.
fn shown_data(s: &mut Session, id: u32) -> Vec<String> {
    data(s, id).into_iter().filter(|(_, _, hidden, _)| !hidden).map(|(_, label, ..)| label).collect()
}

/// A menu label as the specs write it: they drop the ampersand of an item's label.
fn plain_label(label: &str) -> String {
    label.replace('&', "").split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Names as a sentence lists them: "A", "A and B", "A, B and C".
fn sentence(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

#[test]
fn the_sixteen_stencils_are_closed_in_a_new_drawing_and_stand_in_building_plan() {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({"units": "metric"}));
    let answer = run(&mut s, "stencil.list", json!({}));
    let available = answer["available"].as_array().unwrap();
    for (id, title) in STENCILS {
        assert!(!answer["stencils"].as_array().unwrap().iter().any(|e| e["id"] == id), "{id}: closed in a new drawing");
        let found = available.iter().find(|e| e["id"] == id).unwrap_or_else(|| panic!("{id} is not available"));
        assert_eq!(found["name"], title, "{id}");
        let path = found["category_path"].to_string();
        assert!(path.contains("Maps and Floor Plans") && path.contains("Building Plan"), "{id}: {path}");
    }
}

#[test]
fn v1_each_stencil_lists_its_specs_masters_in_order_and_each_drops_by_its_name() {
    let mut want: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for v in &VECTORS {
        want.entry(v.stencil).or_default().push(v.id);
    }
    // The counts of each spec's R1 (masters in the reference's file, none hidden).
    let counts: BTreeMap<&str, usize> = [
        ("hvac-ductwork", 20),
        ("hvac-equipment", 19),
        ("registers-grills-diffusers", 6),
        ("hvac-controls", 24),
        ("hvac-controls-equipment", 32),
        ("plumbing", 22),
        ("pipes-1", 42),
        ("pipes-2", 28),
        ("valves-1", 21),
        ("valves-2", 17),
        ("shop-floor-machines", 25),
        ("warehouse-shipping", 19),
        ("shop-floor-storage", 27),
        ("alarm-access-control", 15),
        ("initiation-annunciation", 9),
        ("video-surveillance", 20),
    ]
    .into_iter()
    .collect();
    assert_eq!(counts.values().sum::<usize>(), 346);
    let mut wrong = Vec::new();
    for (stencil, ids) in &want {
        let mut s = drawing("metric", stencil);
        let listed = listing(&mut s, stencil);
        if listed != *ids || listed.len() != counts[stencil] {
            wrong.push(format!("{stencil}: listed {listed:?}, the spec's order {ids:?}"));
        }
        for id in ids {
            let name = find_master(id).map(|m| m.name).unwrap_or_else(|| panic!("{id} is a master"));
            match s.execute("shape.drop", &json!({"master": name, "stencil": stencil, "page": 1, "x": 3.0, "y": 3.0})) {
                Ok(answer) => {
                    let dropped = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
                    let doc = s.document().unwrap();
                    let at = doc.find_shape(Owner::Page(1), dropped).unwrap();
                    let master =
                        doc.shape(&at).and_then(|shape| shape.master).and_then(|m| doc.master(m)).and_then(|m| m.name.as_deref().map(str::to_owned));
                    if master.as_deref() != Some(name) {
                        wrong.push(format!("{stencil}: the name {name:?} dropped {master:?}"));
                    }
                }
                Err(why) => wrong.push(format!("{stencil}: {name:?} not dropped: {why}")),
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn v1_a_search_finds_each_master_by_its_name_and_a_renamed_one_by_its_reference_name() {
    let mut s = drawing("metric", "hvac-ductwork");
    let mut missed = Vec::new();
    for v in &VECTORS {
        let name = find_master(v.id).unwrap().name;
        let found = run(&mut s, "stencil.search", json!({"text": name}));
        if !found.to_string().contains(&format!("\"{}\"", v.id)) {
            missed.push(format!("{} by {name:?}", v.id));
        }
    }
    assert!(missed.is_empty(), "not found: {missed:?}");
    // The reference name with its copy number is an import key and a search word.
    let found = run(&mut s, "stencil.search", json!({"text": "Flexible duct pattern.14"}));
    assert!(found.to_string().contains("\"hvac-ductwork.flexible-duct-pattern-2\""), "{found}");
    let dropped = s.execute("shape.drop", &json!({"master": "Flexible duct pattern.14", "stencil": "hvac-ductwork", "page": 1, "x": 3.0, "y": 3.0}));
    assert!(dropped.is_ok(), "the reference name drops the master: {dropped:?}");
}

/// The size a drop of `id` holds where its master's size is `size`: the doors and bays that are a gap in a wall band hold no height.
fn held_size(id: &str, size: (f64, f64)) -> (f64, f64) {
    if super::finish::NO_HEIGHT.contains(&id) { (size.0, 0.0) } else { size }
}

#[test]
fn v2_a_master_on_a_page_at_its_own_scale_keeps_its_drawing_size_and_on_the_blank_page_its_paper_size() {
    let mut wrong = Vec::new();
    for v in &VECTORS {
        let spec = find_master(v.id).unwrap();
        let denominator = spec.master_scale(Units::Metric).denominator();
        let drawing_size = held_size(v.id, as_dropped(v.id, spec.size_in(Units::Metric)));
        let mut s = metric_at(v.stencil, denominator);
        let id = drop(&mut s, v.stencil, v.id);
        let got = if spec.is_fixed_1d() {
            (length(&mut s, id), number(&mut s, id, "Height"))
        } else {
            (number(&mut s, id, "Width"), number(&mut s, id, "Height"))
        };
        let factor = held(&s, id, &CellAddr::direct("DropOnPageScale"));
        if (got.0 - drawing_size.0).abs() > 1e-6 * drawing_size.0.max(1.0) || (got.1 - drawing_size.1).abs() > 1e-6 * drawing_size.1.max(1.0) {
            wrong.push(format!("{} at 1:{denominator}: {got:?}, its drawing size {drawing_size:?}", v.id));
        }
        if factor.is_some_and(|f| f != 0.0 && (f - 1.0).abs() > 1e-12) {
            wrong.push(format!("{} at 1:{denominator}: DropOnPageScale {factor:?}", v.id));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn the_units_a_us_drawing_drops_the_masters_with_a_us_size_at_it_and_the_others_at_the_metric_size() {
    let mut wrong = Vec::new();
    for v in &VECTORS {
        let spec = find_master(v.id).unwrap();
        let mut s = drawing("us", v.stencil);
        // On a page at the master's own scale a drop keeps its size in drawing units.
        run(&mut s, "page.scale", json!({"page": 1, "paper": 1.0, "drawing": spec.master_scale(Units::Us).denominator()}));
        let id = drop(&mut s, v.stencil, v.id);
        let got = (number(&mut s, id, "Width"), number(&mut s, id, "Height"));
        let want = held_size(
            v.id,
            as_dropped(v.id, US_SIZES.iter().find(|(m, _)| *m == v.id).map_or_else(|| spec.size_in(Units::Metric), |(_, size)| *size)),
        );
        let first = if spec.is_fixed_1d() { length(&mut s, id) } else { got.0 };
        if (first - want.0).abs() > 1e-6 * want.0.max(1.0) || (!spec.is_fixed_1d() && (got.1 - want.1).abs() > 1e-6 * want.1.max(1.0)) {
            wrong.push(format!("{}: {got:?} in, expected {want:?}", v.id));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// What differs between a drop and its vectors, in words.
fn differences(v: &Vector) -> Vec<String> {
    let mut wrong = Vec::new();
    let mut say = |what: &str, got: Value, want: Value| wrong.push(format!("{} {what}: {got} expected {want} ({})", v.id, v.key));
    let mut s = drawing("metric", v.stencil);
    let answer = match s.execute("shape.drop", &json!({"master": v.id, "stencil": v.stencil, "page": 1, "x": 4.0, "y": 4.0})) {
        Ok(answer) => answer,
        Err(why) => return vec![format!("{} drop: {why}", v.id)],
    };
    let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    if let Some((w, h)) = v.size_mm {
        let got = (number(&mut s, id, "Width") * 25.4, number(&mut s, id, "Height") * 25.4);
        if (got.0 - w).abs() > 0.01 * w.max(1.0) || (got.1 - h).abs() > 0.01 * h.max(1.0) {
            say("size mm", json!(got), json!((w, h)));
        }
    }
    if let Some(line) = v.line_mm {
        let got = length(&mut s, id) * 25.4;
        if (got - line).abs() > 0.01 * line.max(1.0) {
            say("length mm", json!(got), json!(line));
        }
    }
    let _ = v.first_point;
    if let Some(count) = v.points {
        let got = shares(&mut s, id);
        let all_ok = v.all_points.is_empty()
            || (got.len() == v.all_points.len()
                && got.iter().zip(v.all_points).all(|(g, w)| (g.0 - w.0).abs() <= 0.0015 && (g.1 - w.1).abs() <= 0.0015));
        if got.len() != count || !all_ok {
            say("connection points", json!(got), json!((count, v.all_points)));
        }
    }
    if let Some((labels, more)) = v.data {
        let got = shown_data(&mut s, id);
        let fits = if more {
            got.len() >= labels.len() && got.iter().zip(labels).all(|(g, w)| g.eq_ignore_ascii_case(w))
        } else {
            got.len() == labels.len() && got.iter().zip(labels).all(|(g, w)| g.eq_ignore_ascii_case(w))
        };
        if !fits {
            say("shape data", json!(got), json!(labels));
        }
    }
    if let Some(items) = v.menu {
        let got: Vec<String> = menu(&mut s, id).iter().map(|l| plain_label(l)).collect();
        let want: Vec<String> = items.iter().map(|l| plain_label(l)).collect();
        if got != want {
            say("menu", json!(got), json!(want));
        }
    }
    if let Some(names) = v.layers {
        let got: Vec<String> = layers(&mut s, id);
        // The sentence names the layers in the order of M14; the page lists them by name.
        // The specs join three names with "and" twice ("A and B and C") or with a comma.
        if !permutations(&got).iter().any(|o| sentence(o) == names || o.join(" and ") == names) {
            say("layers", json!(got), json!(names));
        }
    }
    if let Some((denominator, drawing_mm, paper_mm)) = v.scaled {
        let mut s = metric_at(v.stencil, denominator);
        let id = drop(&mut s, v.stencil, v.id);
        let got = (number(&mut s, id, "Width") * 25.4, number(&mut s, id, "Height") * 25.4);
        // The specs round the paper sizes to a hundredth of a millimetre and the drawing sizes to four figures: each is held to its own rounding.
        let paper = |a: f64, b: f64| (a / denominator - b).abs() <= 0.006;
        let drawing = |a: f64, b: f64| (a - b).abs() <= (0.006 * denominator).max(0.001 * b.abs());
        if !(paper(got.0, paper_mm.0) && paper(got.1, paper_mm.1) && drawing(got.0, drawing_mm.0) && drawing(got.1, drawing_mm.1)) {
            say("size at the scale", json!(got), json!((denominator, drawing_mm, paper_mm)));
        }
    }
    for &(us, denominator, first, second) in v.pages {
        let mut s = scaled(if us { "us" } else { "metric" }, v.stencil, denominator);
        let id = drop(&mut s, v.stencil, v.id);
        let spec = find_master(v.id).unwrap();
        // On paper, in millimetres: a drawing length over the page's denominator.
        let got = if spec.is_fixed_1d() {
            (length(&mut s, id) * 25.4 / denominator, None)
        } else {
            (number(&mut s, id, "Width") * 25.4 / denominator, Some(number(&mut s, id, "Height") * 25.4 / denominator))
        };
        let near = |a: f64, b: f64| (a - b).abs() <= 0.02 * b.abs().max(1.0);
        if !(near(got.0, first) && second.is_none_or(|b| got.1.is_some_and(|g| near(g, b)))) {
            say(if us { "US template page" } else { "metric template page" }, json!(got), json!((denominator, first, second)));
        }
    }
    wrong
}

/// Every order of up to four names.
fn permutations(names: &[String]) -> Vec<Vec<String>> {
    if names.len() <= 1 || names.len() > 4 {
        return vec![names.to_vec()];
    }
    let mut out = Vec::new();
    for (i, first) in names.iter().enumerate() {
        let rest: Vec<String> = names.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, n)| n.clone()).collect();
        for mut tail in permutations(&rest) {
            tail.insert(0, first.clone());
            out.push(tail);
        }
    }
    out
}

#[test]
fn each_master_drops_as_its_m20_vectors_say() {
    let mut wrong = Vec::new();
    let mut tested: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    let mut named = Vec::new();
    for v in &VECTORS {
        let (gaps, found): (Vec<String>, Vec<String>) =
            differences(v).into_iter().partition(|line| GAPS.iter().any(|(id, what)| line.starts_with(&format!("{id} {what}:"))));
        let count = tested.entry(v.stencil).or_default();
        count.0 += 1;
        count.1 += usize::from(found.is_empty() && gaps.is_empty());
        named.extend(gaps);
        wrong.extend(found);
    }
    println!("vectors per stencil (masters, masters that agree): {tested:?}");
    for (id, what) in GAPS {
        assert!(named.iter().any(|line| line.starts_with(&format!("{id} {what}:"))), "{id}: its {what} now agree; take the gap off the list");
    }
    assert!(wrong.is_empty(), "{} differences\n{}", wrong.len(), wrong.join("\n"));
}

/// The number of undo steps a session holds.
fn undo_steps(s: &mut Session) -> usize {
    s.history().map_or(0, crate::history::History::undo_len)
}

#[test]
fn each_menu_row_with_an_effect_runs_through_shape_run_action_in_one_undo_step() {
    let mut wrong = Vec::new();
    let mut ran = 0usize;
    for spec in crate::stencil::all_masters().filter(|m| super::owns(m.id)) {
        let Some(catalog) = spec.catalog() else { continue };
        let stencil = spec.id.split('.').next().unwrap();
        for row in catalog.actions.iter().filter(|a| a.does.is_some()) {
            let mut s = drawing("metric", stencil);
            let id = drop(&mut s, stencil, spec.id);
            let before = undo_steps(&mut s);
            match s.execute("shape.run_action", &json!({"id": id, "page": 1, "row": row.row})) {
                Ok(answer) => {
                    ran += 1;
                    let still = answer.get("opens").is_some() || answer["changed"] == false;
                    let after = undo_steps(&mut s);
                    if after != before + usize::from(!still) {
                        wrong.push(format!("{} {}: {} undo steps ({answer})", spec.id, row.row, after - before));
                    }
                }
                Err(why) => wrong.push(format!("{} {}: {why}", spec.id, row.row)),
            }
        }
    }
    assert!(ran > 0, "no menu row ran");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

// ---- and the plant masters --------------------------------------------------------------------------------------------------

#[test]
fn maps_scale_v5_a_straight_duct_resized_to_2_m_by_400_mm_reads_2_m_and_400_mm_in_its_rows() {
    let mut s = metric_at("hvac-ductwork", 100.0);
    let id = drop(&mut s, "hvac-ductwork", "hvac-ductwork.straight-duct");
    run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "Width", "formula": "2000 mm"}));
    run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "Height", "formula": "400 mm"}));
    let row = |s: &Session, name: &str| held(s, id, &CellAddr::in_row("Property", None, diacraft_doc::RowKey::name(name), "Value")).unwrap() * 25.4;
    assert!((row(&s, "DuctLength") - 2000.0).abs() < 1e-6, "duct length {}", row(&s, "DuctLength"));
    assert!((row(&s, "DuctWidth") - 400.0).abs() < 1e-6, "duct width {}", row(&s, "DuctWidth"));
}

#[test]
fn a_plant_master_stands_for_its_real_size_on_two_page_scales() {
    // (CNC lathe, 23.7 by 14.5 mm on the blank page) at its 1:100 reading: 2.37 by 1.45 m, the same in drawing units on a 1:100
    // and a 1:50 page (within the range of eight), and twice the size on the 1:50 page's paper.
    let mut sizes = Vec::new();
    for denominator in [100.0, 50.0] {
        let mut s = metric_at("shop-floor-machines", denominator);
        let id = drop(&mut s, "shop-floor-machines", "shop-floor-machines.cnc-lathe");
        let drawing = (number(&mut s, id, "Width") * 25.4, number(&mut s, id, "Height") * 25.4);
        assert!((drawing.0 - 2370.0).abs() < 1e-6 && (drawing.1 - 1450.0).abs() < 1e-6, "1:{denominator}: {drawing:?}");
        sizes.push(drawing.0 / denominator);
    }
    assert!((sizes[0] - 23.7).abs() < 1e-9 && (sizes[1] - 47.4).abs() < 1e-9, "on paper {sizes:?}");
}

// ---- ports -----------------------------------------------------------------------------------------------------------------

/// The connection points of a shape on page 1, with the way each faces on the page (unit length), in drawing inches.
fn ports(s: &Session, id: u32) -> Vec<((f64, f64), (f64, f64))> {
    crate::draw::connection_points(s.document().unwrap(), 1, id)
        .iter()
        .map(|p| {
            let l = p.dir_x.hypot(p.dir_y);
            ((p.x, p.y), if l > 0.0 { (p.dir_x / l, p.dir_y / l) } else { (0.0, 0.0) })
        })
        .collect()
}

#[test]
fn a_valves_ports_and_a_ducts_ports_turn_with_the_shape() {
    // valves-1.md: the In-line valves' ends at (0, 0.5) and (1, 0.5) of 500 by 250 mm (on the 1:50 plan). Turned a quarter, they stand above and below the pin.
    let mut s = metric_at("valves-1", 50.0);
    let id = drop(&mut s, "valves-1", "valves-1.in-line-valves");
    let (px, py) = (number(&mut s, id, "PinX"), number(&mut s, id, "PinY"));
    run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "Angle", "formula": "90 deg"}));
    let got = ports(&s, id);
    let half = 250.0 / 25.4;
    assert!((got[0].0.0 - px).abs() < 1e-6 && (got[0].0.1 - (py - half)).abs() < 1e-6, "the left end goes below: {got:?}");
    assert!((got[1].0.0 - px).abs() < 1e-6 && (got[1].0.1 - (py + half)).abs() < 1e-6, "the right end goes above: {got:?}");
    // The Straight duct's points face (1, 0) and (-1, 0), inward and outward (Type 2). Turned a quarter they face up and down.
    let mut s = metric_at("hvac-ductwork", 100.0);
    let id = drop(&mut s, "hvac-ductwork", "hvac-ductwork.straight-duct");
    let kinds: Vec<f64> =
        (1..=2).map(|n| held(&s, id, &CellAddr::in_row("Connection", None, diacraft_doc::RowKey::Ix(n - 1), "Type")).unwrap_or(0.0)).collect();
    assert_eq!(kinds, [2.0, 2.0], "both ends inward and outward");
    run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "Angle", "formula": "90 deg"}));
    let got = ports(&s, id);
    assert!((got[0].1.0).abs() < 1e-9 && (got[0].1.1 - 1.0).abs() < 1e-9, "the first faces up: {got:?}");
    assert!((got[1].1.0).abs() < 1e-9 && (got[1].1.1 + 1.0).abs() < 1e-9, "the second faces down: {got:?}");
}

#[test]
fn a_pipe_glued_to_a_pump_follows_it_when_it_moves() {
    // A pipe's end glued to a connection point of the equipment.
    let mut s = metric_at("plumbing", 50.0);
    run(&mut s, "stencil.open", json!({"id": "pipes-1"}));
    let pump = drop_at(&mut s, "plumbing", "plumbing.pump", 100.0, 100.0);
    let pipe = drop_at(&mut s, "pipes-1", "pipes-1.cross", 200.0, 100.0);
    let points = ports(&s, pump);
    assert!(!points.is_empty(), "the pump has connection points");
    run(&mut s, "connector.reconnect", json!({"id": pipe, "end": "begin", "target": {"id": pump, "point": 0}}));
    let at = (number(&mut s, pipe, "BeginX"), number(&mut s, pipe, "BeginY"));
    assert!((at.0 - points[0].0.0).abs() < 1e-6 && (at.1 - points[0].0.1).abs() < 1e-6, "glued at the point: {at:?} {points:?}");
    run(&mut s, "shape.move", json!({"ids": [pump], "page": 1, "dx": 10.0, "dy": 5.0}));
    let moved = ports(&s, pump);
    let now = (number(&mut s, pipe, "BeginX"), number(&mut s, pipe, "BeginY"));
    assert!((now.0 - moved[0].0.0).abs() < 1e-6 && (now.1 - moved[0].0.1).abs() < 1e-6, "the end follows the pump: {now:?} {moved:?}");
}

// ---- ducts (to 3) ----------------------------------------------------------------------------------------------------------------

#[test]
fn a_duct_dropped_with_its_point_on_another_ducts_turns_into_place_takes_its_size_and_glues_in_one_undo_step() {
    let mut s = metric_at("hvac-ductwork", 100.0);
    let first = drop_at(&mut s, "hvac-ductwork", "hvac-ductwork.straight-duct", 100.0, 100.0);
    run(&mut s, "sheet.set_cell", json!({"id": first, "page": 1, "cell": "Height", "formula": "400 mm"}));
    run(&mut s, "sheet.set_cell", json!({"id": first, "page": 1, "cell": "Angle", "formula": "30 deg"}));
    let end = ports(&s, first)[1];
    // The second duct's first point (its left end) lands on the first duct's right end: its pin is half its length to the right of it.
    let steps = undo_steps(&mut s);
    let half = number(&mut s, first, "Width") / 2.0;
    let second = drop_at(&mut s, "hvac-ductwork", "hvac-ductwork.straight-duct", (end.0.0 + half) / 100.0 * 1.0, end.0.1 / 100.0);
    assert_eq!(undo_steps(&mut s), steps + 1, "the drop and the join are one undo step");
    let (a, b) = (ports(&s, first), ports(&s, second));
    assert!((b[0].0.0 - a[1].0.0).abs() < 1e-6 && (b[0].0.1 - a[1].0.1).abs() < 1e-6, "glued point to point: {a:?} {b:?}");
    assert!((b[0].1.0 + a[1].1.0).abs() < 1e-9 && (b[0].1.1 + a[1].1.1).abs() < 1e-9, "the points face each other: {a:?} {b:?}");
    assert!((number(&mut s, second, "Angle").to_degrees() - 30.0).abs() < 1e-6, "turned into line");
    assert!((number(&mut s, second, "Height") * 25.4 - 400.0).abs() < 1e-6, "the first duct's width");
    let width = held(&s, second, &CellAddr::in_row("Property", None, diacraft_doc::RowKey::name("DuctWidth"), "Value")).unwrap() * 25.4;
    assert!((width - 400.0).abs() < 1e-6, "its duct width row reads 400 mm: {width}");
    // It follows the first duct when that moves.
    run(&mut s, "shape.move", json!({"ids": [first], "page": 1, "dx": 5.0, "dy": -3.0}));
    let (a, b) = (ports(&s, first), ports(&s, second));
    assert!((b[0].0.0 - a[1].0.0).abs() < 1e-6 && (b[0].0.1 - a[1].0.1).abs() < 1e-6, "still glued: {a:?} {b:?}");
}

/// One call reads each duct's points once, however many ducts arrive and however many points the arriving one has.
#[test]
fn the_ducts_that_arrive_read_the_points_of_each_duct_of_the_page_once() {
    let mut s = metric_at("hvac-ductwork", 100.0);
    let ids: Vec<u32> = (0..6).map(|k| drop_at(&mut s, "hvac-ductwork", "hvac-ductwork.straight-duct", 100.0 + 60.0 * f64::from(k), 100.0)).collect();
    let mut doc = s.document().unwrap().clone();
    let before = doc.clone();
    crate::draw::POINT_READS.with(|c| c.set(0));
    crate::stencil::hooks::ducts_arrive(&mut doc, 1, &ids[..2]).unwrap();
    assert_eq!(doc, before, "the ducts are far apart and none joins");
    let reads = crate::draw::POINT_READS.with(std::cell::Cell::get);
    assert!(reads <= ids.len(), "{reads} reads of the points of {} ducts", ids.len());
}

#[test]
fn a_register_dropped_on_a_ducts_point_neither_turns_nor_glues() {
    let mut s = metric_at("hvac-ductwork", 100.0);
    run(&mut s, "stencil.open", json!({"id": "registers-grills-diffusers"}));
    let duct = drop_at(&mut s, "hvac-ductwork", "hvac-ductwork.straight-duct", 100.0, 100.0);
    let end = ports(&s, duct)[1];
    let register = drop_at(&mut s, "registers-grills-diffusers", "registers-grills-diffusers.supply-diffuser", end.0.0 / 100.0, end.0.1 / 100.0);
    assert!(number(&mut s, register, "Angle").abs() < 1e-12);
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), register).unwrap();
    let pin = doc.shape(&at).unwrap().sheet.cell("PinX").and_then(|c| c.formula.text().map(str::to_owned));
    assert!(pin.as_deref().is_none_or(|f| !f.contains("Sheet.")), "its pin names no duct: {pin:?}");
}

/// The words a shape shows: its characters with its fields' text.
fn shown_words(s: &Session, id: u32) -> String {
    let view = crate::draw::shown_text_view(s.document().unwrap(), 1, id).unwrap();
    let mut out = view.chars.clone();
    for field in view.fields.iter().rev() {
        let at = view.chars.char_indices().nth(field.at).map_or(view.chars.len(), |(i, _)| i);
        out.insert_str(at, &field.text);
    }
    out
}

#[test]
fn show_duct_size_shows_the_size_as_the_ducts_text_and_hide_duct_size_hides_it() {
    let mut s = metric_at("hvac-ductwork", 100.0);
    let id = drop(&mut s, "hvac-ductwork", "hvac-ductwork.straight-duct");
    let text = shown_words(&s, id);
    assert!(text.contains("600"), "the size label: {text}");
    assert_eq!(held(&s, id, &CellAddr::direct("HideText")), Some(0.0), "shown on drop: the straight duct holds HideTB2Text FALSE");
    run(&mut s, "shape.run_action", json!({"id": id, "page": 1, "row": "HideDuctSize"}));
    assert_eq!(held(&s, id, &CellAddr::direct("HideText")), Some(1.0), "hidden");
    // A round duct shows a diameter sign.
    run(&mut s, "shape.run_action", json!({"id": id, "page": 1, "row": "HideDuctSize"}));
    run(&mut s, "shape.run_action", json!({"id": id, "page": 1, "row": "CircularDuct"}));
    let text = shown_words(&s, id);
    assert!(text.contains('\u{d8}'), "a diameter sign: {text}");
}

// ---- security symbols ------------------------------------------------------------------------------------------------------

/// The `Geometry` sections of a shape's master: their `IX` and their `NoShow` formula (an instance holds none of its own until it is changed).
fn master_geometry(s: &Session, id: u32) -> Vec<(u32, Option<String>)> {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let master = doc.shape(&at).and_then(|shape| shape.master).and_then(|m| doc.master(m)).unwrap();
    let top = master.shapes.iter().next().unwrap();
    top.sheet
        .sections
        .iter()
        .filter(|sec| sec.name.as_str() == "Geometry")
        .filter_map(|sec| Some((sec.ix?, sec.cells.get(&diacraft_doc::CellName::new("NoShow")).and_then(|c| c.formula.text().map(str::to_owned)))))
        .collect()
}

/// The `Geometry` sections a shape shows: those whose `NoShow` works out to 0.
fn shown_sections(s: &Session, id: u32) -> usize {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let sheet = SheetRef::Shape(at.clone());
    let res = Resolver::new(doc);
    let ixs: Vec<u32> = master_geometry(s, id).into_iter().map(|(ix, _)| ix).collect();
    ixs.into_iter()
        .filter(|ix| {
            res.resolve(&sheet, &CellAddr::in_section("Geometry", Some(*ix), "NoShow"))
                .is_none_or(|found| found.value.cell.and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number).is_none_or(|n| n == 0.0))
        })
        .count()
}

#[test]
fn a_security_symbol_shows_the_letter_of_its_mount_type_and_a_change_of_the_row_changes_it() {
    // Card access, Mount type "C - Ceiling", Technology type "B - Barcode".
    let mut s = metric_at("alarm-access-control", 50.0);
    let id = drop(&mut s, "alarm-access-control", "alarm-access-control.card-access");
    let before = shown_sections(&s, id);
    let letter = |s: &Session, row: &str, code: &str| {
        let wanted = format!("NOT(STRSAME(LEFT(Prop.{row},{}),\"{code}\"))", code.len());
        let ix = master_geometry(s, id)
            .into_iter()
            .find(|(_, formula)| formula.as_deref() == Some(wanted.as_str()))
            .map(|(ix, _)| ix)
            .unwrap_or_else(|| panic!("a letter {code} for {row}"));
        let doc = s.document().unwrap();
        let at = doc.find_shape(Owner::Page(1), id).unwrap();
        let res = Resolver::new(doc);
        let sheet = SheetRef::Shape(at);
        res.resolve(&sheet, &CellAddr::in_section("Geometry", Some(ix), "NoShow"))
            .and_then(|found| found.value.cell.and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number))
    };
    assert_eq!(letter(&s, "Mount", "C"), Some(0.0), "C shown");
    assert_eq!(letter(&s, "Mount", "W"), Some(1.0), "W hidden");
    assert_eq!(letter(&s, "Technology", "B"), Some(0.0), "B shown");
    run(&mut s, "shapedata.set", json!({"id": id, "page": 1, "row": "Mount", "value": "W - Wall"}));
    assert_eq!(letter(&s, "Mount", "C"), Some(1.0), "C hidden after the change");
    assert_eq!(letter(&s, "Mount", "W"), Some(0.0), "W shown after the change");
    assert!(before <= 8, "a tile draws at most eight sections: {before}");
}

#[test]
fn a_width_typed_into_a_ducts_shape_data_sizes_the_duct_and_the_row_keeps_following_it() {
    // Ducts are resized by their selection handles or by entering dimensions in their shape data (the value goes to the cell the row names).
    let mut s = metric_at("hvac-ductwork", 100.0);
    let id = drop(&mut s, "hvac-ductwork", "hvac-ductwork.straight-duct");
    run(&mut s, "shapedata.set", json!({"id": id, "page": 1, "row": "DuctWidth", "value": "800 mm"}));
    assert!((number(&mut s, id, "Height") * 25.4 - 800.0).abs() < 1e-6, "the duct is 800 mm wide: {}", number(&mut s, id, "Height") * 25.4);
    run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "Height", "formula": "500 mm"}));
    let width = held(&s, id, &CellAddr::in_row("Property", None, diacraft_doc::RowKey::name("DuctWidth"), "Value")).unwrap() * 25.4;
    assert!((width - 500.0).abs() < 1e-6, "the row still follows the duct: {width}");
}

// ---- round trips -------------------------------------------------------------------------------------------------------------------------------

/// Representative masters of each stencil: two of its first masters and its first one-dimensional master, if it has one.
fn representatives() -> Vec<(&'static str, &'static str)> {
    let mut out: Vec<(&'static str, &'static str)> = Vec::new();
    for (stencil, _) in STENCILS {
        let ids: Vec<&'static str> = VECTORS.iter().filter(|v| v.stencil == stencil).map(|v| v.id).collect();
        out.extend(ids.iter().take(2).map(|id| (stencil, *id)));
        if let Some(line) = ids.iter().skip(2).find(|id| find_master(id).is_some_and(|m| m.is_fixed_1d())) {
            out.push((stencil, line));
        }
    }
    out
}

/// Each shape of page 1: its master's identity, its width and its height (a line's length), in drawing inches.
fn kept(s: &mut Session) -> Vec<(Option<String>, f64, f64)> {
    let ids: Vec<u32> = s.document().unwrap().page(1).unwrap().shapes.iter().map(|shape| shape.id).collect();
    ids.into_iter()
        .map(|id| {
            let doc = s.document().unwrap();
            let at = doc.find_shape(Owner::Page(1), id).unwrap();
            let guid = doc
                .shape(&at)
                .and_then(|shape| shape.master)
                .and_then(|m| doc.master(m))
                .and_then(|m| m.unique_id.as_deref().map(str::to_ascii_uppercase));
            (guid, number(s, id, "Width"), number(s, id, "Height"))
        })
        .collect()
}

#[test]
fn representative_masters_save_to_the_three_formats_and_read_back_with_their_masters_and_sizes_and_each_drop_is_one_undo_step() {
    let dir = std::env::temp_dir().join(format!("diacraft-b12-formats-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let masters = representatives();
    let mut wrong: Vec<String> = Vec::new();
    for ext in ["diacraft", "vsdx", "odg"] {
        let mut s = metric_at("hvac-ductwork", 50.0);
        for (n, (stencil, id)) in (0u32..).zip(&masters) {
            run(&mut s, "stencil.open", json!({"id": stencil}));
            let before = undo_steps(&mut s);
            drop_at(&mut s, stencil, id, 1.0 + 1.5 * f64::from(n % 7), 1.0 + 1.5 * f64::from(n / 7));
            if undo_steps(&mut s) != before + 1 {
                wrong.push(format!("{id}: a drop is one undo step"));
            }
        }
        let path = dir.join(format!("services.{ext}"));
        let saved = match s.execute("file.save_as", &json!({"path": path})) {
            Ok(answer) => answer,
            Err(e) => {
                wrong.push(format!("{ext}: {e}"));
                continue;
            }
        };
        // What an `.odg` says it writes for other programs alone (a field's characters as plain text, an outline as a rectangle beside DiaCraft's own data) is no loss for
        // DiaCraft, which reads its own data back; any other note is.
        let others = |note: &&Value| {
            let words = note.as_str().unwrap_or_default();
            !(words.contains("for programs other than DiaCraft") || words.contains("the field itself is in DiaCraft's data"))
        };
        if saved["warnings"].as_array().is_some_and(|w| w.iter().any(|n| others(&n))) {
            wrong.push(format!("{ext}: {}", saved["warnings"]));
        }
        let mut again = Session::new();
        run(&mut again, "file.open", json!({"path": path}));
        let (made, read) = (kept(&mut s), kept(&mut again));
        if made.len() != read.len() {
            wrong.push(format!("{ext}: {} shapes read for {}", read.len(), made.len()));
            continue;
        }
        for ((_, id), (a, b)) in masters.iter().zip(made.iter().zip(&read)) {
            // An `.odg` keeps lengths in hundredths of a millimetre, drawing lengths at the page's scale.
            let near = (a.1 - b.1).abs() < 1e-2 && (a.2.abs() - b.2.abs()).abs() < 1e-2;
            if a.0 != b.0 || !near {
                wrong.push(format!("{ext}: {id}: {a:?} read as {b:?}"));
            }
        }
    }
    std::fs::remove_dir_all(&dir).ok();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
