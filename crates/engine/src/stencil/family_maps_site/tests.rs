//! The site, landscape and map stencils against their specifications, through the commands a person's program runs: SV1 (each stencil's masters, in order, by id, name
//! and reference name), SV2 (the units), every master's M20 vectors ([`vectors`], read from the vectors' sentences alone), the older files' stencils, the
//! European Union plate left out, the garden tiles as fill patterns only, the roads' widths, the smart roads, the parking strips and the file round trips.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod vectors;

use std::collections::BTreeMap;

use diacraft_doc::{CellAddr, Owner, Resolver, RowKey, SheetRef};
use serde_json::{Value, json};
use vectors::{VECTORS, Vector};

use crate::Session;
use crate::stencil::flowchart::b01_tests::{layers, menu, number, run};
use crate::stencil::{Units, find_master};

/// The fourteen current stencils, their titles (each spec's R8) and their folder under Maps and Floor Plans.
const STENCILS: [(&str, &str, &str); 14] = [
    ("metro-shapes", "Metro Shapes", "Map"),
    ("irrigation", "Irrigation", "Building Plan"),
    ("road-shapes", "Road Shapes", "Map"),
    ("parking-roads", "Parking and Roads", "Building Plan"),
    ("vehicles", "Vehicles", "Building Plan"),
    ("site-accessories", "Site Accessories", "Building Plan"),
    ("planting", "Planting", "Building Plan"),
    ("garden-accessories", "Garden Accessories", "Building Plan"),
    ("sport-fields-recreation", "Sport Fields and Recreation", "Building Plan"),
    ("points-of-interest", "Points of Interest", "Building Plan"),
    ("landmark-shapes", "Landmark Shapes", "Map"),
    ("recreation-shapes", "Recreation Shapes", "Map"),
    ("transportation-shapes", "Transportation Shapes", "Map"),
    ("directional-map-3d", "Directional Map Shapes 3D", "Map"),
];

/// The older files (each spec's older-file row): the current stencil, its count of masters, one namesake and one master of its own.
const CLASSICS: [(&str, usize, &str, &str); 7] = [
    ("parking-roads", 20, "Parking strip 1", "Driveway beveled"),
    ("vehicles", 27, "Compact car", "Box van"),
    ("site-accessories", 26, "Dumpster", "Bollard line"),
    ("planting", 30, "Conifer tree A", "Decid. tree D"),
    ("garden-accessories", 17, "Wood fence", "Brick pathway"),
    ("sport-fields-recreation", 19, "Tennis court", "Diving board"),
    ("points-of-interest", 53, "Toilets", "Legend"),
];

/// The twelve garden tiles: fill patterns only.
const TILES: [&str; 12] = [
    "garden-accessories.brick-pathway-five",
    "garden-accessories.brick-pathway-four",
    "garden-accessories.brick-pathway-one",
    "garden-accessories.brick-pathway-six",
    "garden-accessories.brick-pathway-three",
    "garden-accessories.brick-pathway-two",
    "garden-accessories.cobblestone-pathway-four",
    "garden-accessories.cobblestone-pathway-one",
    "garden-accessories.cobblestone-pathway-three",
    "garden-accessories.cobblestone-pathway-two",
    "garden-accessories.concrete-pathway-pattern",
    "garden-accessories.grass-lawn-pattern",
];

/// What DiaCraft does not do as a vector says, each by name: the master and the thing that differs, with the reason. A gap that closes fails the test until it is taken off.
const GAPS: [(&str, &str); 1] = [
    // The US Telephone was 0.255 by 0.34 in on paper on the 1:50 crime-scene page and 0.5 by 0.79 in on the Floor and Site Plans: no scale explains it.
    ("points-of-interest.telephone", "size on a template page"),
];

/// A new drawing of `units` (`us` or `metric`) with `stencil` open.
fn drawing(units: &str, stencil: &str) -> Session {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({"units": units}));
    run(&mut s, "stencil.open", json!({"id": stencil}));
    s
}

/// Sets page 1's drawing scale to 1 : `denominator`, in the page's own units.
fn scale(s: &mut Session, denominator: f64) {
    run(s, "page.scale", json!({"page": 1, "paper": 1.0, "drawing": denominator}));
}

/// A metric drawing at 1 : `denominator` with `stencil` open.
fn metric_at(stencil: &str, denominator: f64) -> Session {
    let mut s = drawing("metric", stencil);
    run(&mut s, "page.scale", json!({"page": 1, "paper": 1.0, "paper_unit": "mm", "drawing": denominator, "drawing_unit": "mm"}));
    s
}

fn drop_on(s: &mut Session, stencil: &str, master: &str) -> Value {
    run(s, "shape.drop", json!({"master": master, "stencil": stencil, "page": 1, "x": 4.0, "y": 4.0}))
}

fn drop(s: &mut Session, stencil: &str, master: &str) -> u32 {
    let answer = drop_on(s, stencil, master);
    u32::try_from(answer["id"].as_u64().unwrap_or_else(|| panic!("{master}: {answer}"))).unwrap()
}

/// The listing of a stencil: its masters' ids, in order, as `stencil.list` gives them.
fn listing(s: &mut Session, stencil: &str) -> (Value, Vec<String>) {
    let answer = run(s, "stencil.list", json!({}));
    let found =
        answer["stencils"].as_array().unwrap().iter().find(|e| e["id"] == stencil).cloned().unwrap_or_else(|| panic!("{stencil} is not listed"));
    let ids = found["masters"].as_array().unwrap().iter().map(|m| m["id"].as_str().unwrap().to_owned()).collect();
    (found, ids)
}

/// A cell of a shape on page 1 as a number, if it holds one.
fn held(s: &Session, id: u32, cell: &CellAddr) -> Option<f64> {
    let doc = s.document()?;
    let at = doc.find_shape(Owner::Page(1), id)?;
    let found = Resolver::new(doc).resolve(&SheetRef::Shape(at), cell)?;
    found.value.cell.and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number)
}

/// The text a cell of a row of a shape on page 1 holds.
fn text_of(s: &Session, id: u32, section: &str, row: &str) -> String {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let found = Resolver::new(doc).resolve(&SheetRef::Shape(at), &CellAddr::in_row(section, None, RowKey::name(row), "Value")).unwrap();
    found.value.cell.and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned()).unwrap_or_default()
}

/// A cell of a row of a shape on page 1 as a number.
fn in_row(s: &Session, id: u32, section: &str, row: &str, cell: &str) -> f64 {
    held(s, id, &CellAddr::in_row(section, None, RowKey::name(row), cell)).unwrap_or_else(|| panic!("{section}.{row}.{cell} of shape {id}"))
}

fn number_of(doc: &diacraft_doc::Document, id: u32, cell: &str) -> f64 {
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    Resolver::new(doc)
        .resolve(&SheetRef::Shape(at), &CellAddr::direct(cell))
        .and_then(|found| found.value.cell.and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number))
        .unwrap_or(0.0)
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
            (round(lx / w), if h.abs() > 1e-9 { round(ly / h) } else { round(ly) })
        })
        .collect()
}

/// The shown Shape Data labels of a shape, in order.
fn shown_data(s: &mut Session, id: u32) -> Vec<String> {
    let fields = run(s, "shapedata.list", json!({"id": id, "page": 1, "hidden": true}));
    fields["fields"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|f| !f["invisible"].as_bool().unwrap_or(false))
        .map(|f| f["label"].as_str().unwrap().trim().to_owned())
        .collect()
}

/// A menu label as the specs write it: they drop the ampersand of an item's label.
fn plain_label(label: &str) -> String {
    label.replace('&', "").split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The length of a one-dimensional shape, or the width of another.
fn length(s: &mut Session, id: u32, one_d: bool) -> f64 {
    if one_d {
        (number(s, id, "EndX") - number(s, id, "BeginX")).hypot(number(s, id, "EndY") - number(s, id, "BeginY"))
    } else {
        number(s, id, "Width")
    }
}

#[test]
fn the_fourteen_stencils_and_the_seven_older_files_are_closed_in_a_new_drawing_and_stand_in_their_folders() {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({"units": "metric"}));
    let answer = run(&mut s, "stencil.list", json!({}));
    let available = answer["available"].as_array().unwrap();
    let current = STENCILS.iter().map(|(id, title, folder)| ((*id).to_owned(), (*title).to_owned(), *folder));
    let classic = CLASSICS.iter().map(|(id, ..)| {
        let title = STENCILS.iter().find(|(s, ..)| s == id).unwrap().1;
        (format!("{id}-classic"), format!("{title} (Classic)"), "Building Plan")
    });
    for (id, title, folder) in current.chain(classic) {
        assert!(!answer["stencils"].as_array().unwrap().iter().any(|e| e["id"] == id), "{id}: closed in a new drawing");
        let found = available.iter().find(|e| e["id"] == id).unwrap_or_else(|| panic!("{id} is not available"));
        assert_eq!(found["name"], title, "{id}");
        let path = found["category_path"].to_string();
        assert!(path.contains("Maps and Floor Plans") && path.contains(folder), "{id}: {path}");
    }
}

#[test]
fn sv1_each_stencil_lists_its_specs_masters_in_order_and_each_drops_by_its_name() {
    let mut want: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for v in &VECTORS {
        want.entry(v.stencil).or_default().push(v.id);
    }
    assert_eq!(want.len(), 14, "fourteen current stencils");
    let mut wrong = Vec::new();
    for (stencil, ids) in &want {
        let mut s = drawing("metric", stencil);
        let (_, listed) = listing(&mut s, stencil);
        if listed != *ids {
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
fn sv1_a_search_finds_each_master_by_its_name_and_a_reference_name_finds_the_renamed_masters() {
    let mut s = drawing("metric", "road-shapes");
    let mut missed = Vec::new();
    for v in &VECTORS {
        let name = find_master(v.id).unwrap().name;
        let found = run(&mut s, "stencil.search", json!({"text": name}));
        if !found.to_string().contains(&format!("\"{}\"", v.id)) {
            missed.push(format!("{} by {name:?}", v.id));
        }
    }
    assert!(missed.is_empty(), "not found: {missed:?}");
    // The renamed masters: the reference names are import keys and search words.
    for (reference, id) in [
        ("WiFi", "points-of-interest.wireless-internet"),
        ("Backflow preventor", "irrigation.backflow-preventer"),
        ("Conifer tree  A", "planting.conifer-tree-a"),
        ("Smart road  1", "transportation-shapes.smart-road-1"),
        ("Smart road  (distance)", "transportation-shapes.smart-road-distance"),
    ] {
        assert_eq!(find_master(reference).map(|m| m.id), Some(id), "{reference:?} names {id}");
        let found = run(&mut s, "stencil.search", json!({"text": reference}));
        assert!(found.to_string().contains(&format!("\"{id}\"")), "a search for {reference:?} finds {id}: {found}");
    }
}

#[test]
fn sv2_a_us_drawing_drops_the_masters_with_a_us_size_at_it_and_the_others_at_the_metric_size() {
    let mut wrong = Vec::new();
    for v in &VECTORS {
        let spec = find_master(v.id).unwrap();
        let mut s = drawing("us", v.stencil);
        // On a page at the master's own scale a drop keeps its size in drawing units.
        scale(&mut s, spec.master_scale(Units::Us).denominator());
        let id = drop(&mut s, v.stencil, v.id);
        let mut want = spec.size_in(Units::Us);
        // The Junction number is a line of no length under its 10 mm square.
        if v.id == "transportation-shapes.junction-number" {
            want.0 = 0.0;
        }
        let got = (length(&mut s, id, spec.is_fixed_1d()), number(&mut s, id, "Height"));
        // A master laid out from its data holds its exact size, of which the spec's is the reading to a hundredth of a millimetre.
        let near = |a: f64, b: f64| (a - b).abs() <= (1e-6 * b.max(1.0)).max(0.006 / 25.4);
        if !near(got.0, want.0) || (!spec.is_fixed_1d() && !near(got.1, want.1)) {
            wrong.push(format!("{}: {got:?} in, expected {want:?}", v.id));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    // The masters whose US size a source records drop at it: You are here and Telephone 0.5 by 0.79 in, the Tennis court 432 by 936 in.
    for (stencil, id, w, h) in [
        ("points-of-interest", "points-of-interest.you-are-here", 0.5, 20.066 / 25.4),
        ("points-of-interest", "points-of-interest.telephone", 0.5, 20.066 / 25.4),
        ("sport-fields-recreation", "sport-fields-recreation.tennis-court", 10972.8 / 25.4, 23774.4 / 25.4),
    ] {
        let spec = find_master(id).unwrap();
        let mut s = drawing("us", stencil);
        scale(&mut s, spec.master_scale(Units::Us).denominator());
        let dropped = drop(&mut s, stencil, id);
        let got = (number(&mut s, dropped, "Width"), number(&mut s, dropped, "Height"));
        assert!((got.0 - w).abs() < 1e-6 && (got.1 - h).abs() < 1e-6, "{id}: {got:?}");
    }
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
    if let Some(length) = v.line_mm {
        let got = (number(&mut s, id, "EndX") - number(&mut s, id, "BeginX")).hypot(number(&mut s, id, "EndY") - number(&mut s, id, "BeginY")) * 25.4;
        if (got - length).abs() > 0.01 * length {
            say("length mm", json!(got), json!(length));
        }
    }
    if let Some(count) = v.points {
        let got = shares(&mut s, id);
        let first_ok = v.first_point.is_none_or(|(x, y)| got.first().is_some_and(|p| (p.0 - x).abs() <= 0.0015 && (p.1 - y).abs() <= 0.0015));
        if got.len() != count || !first_ok {
            say("connection points", json!(got), json!((count, v.first_point)));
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
        let mut want: Vec<&str> = names.to_vec();
        want.sort_unstable();
        let got = layers(&mut s, id);
        if got != want {
            say("layers", json!(got), json!(want));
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
    for &(units, denominator, w, h, line) in v.pages {
        let mut s = drawing(units, v.stencil);
        if units == "metric" {
            run(&mut s, "page.scale", json!({"page": 1, "paper": 1.0, "paper_unit": "mm", "drawing": denominator, "drawing_unit": "mm"}));
        } else {
            scale(&mut s, denominator);
        }
        let id = drop(&mut s, v.stencil, v.id);
        let spec = find_master(v.id).unwrap();
        // Sizes on paper, in millimetres; the Part 3 drops are rounded to a hundredth of a millimetre ("about").
        let near = |a: f64, b: f64| (a - b).abs() <= 0.011 + 0.002 * b;
        let got_w = length(&mut s, id, spec.is_fixed_1d()) * 25.4 / denominator;
        let got_h = number(&mut s, id, "Height") * 25.4 / denominator;
        if !(near(got_w, w) && (line || near(got_h, h))) {
            say("size on a template page", json!((got_w, got_h)), json!((units, denominator, w, h)));
        }
    }
    wrong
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
    for spec in crate::stencil::all_masters().filter(|m| super::owns(m.id) && !m.is_hidden()) {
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
    assert!(ran > 400, "{ran} menu rows ran");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn every_cell_the_tables_write_lands_on_a_cell_the_master_holds() {
    let mut wrong = Vec::new();
    for extra in &super::tables::EXTRAS {
        let Some(spec) = crate::stencil::all_masters().find(|m| m.identity == extra.identity) else {
            wrong.push(format!("{:?}: no master", extra.identity));
            continue;
        };
        let mut doc = diacraft_doc::Document::new_blank();
        let master = crate::stencil::ensure_master_in(&mut doc, spec, Units::Metric).unwrap();
        let shape = doc.master(master).unwrap().shapes.get(0).unwrap();
        for write in extra.writes {
            let present = if write.section.is_empty() {
                shape.sheet.cell(write.cell).and_then(|c| c.formula.text()) == Some(write.formula)
            } else {
                shape.sheet.sections.iter().filter(|s| s.name.as_str() == write.section).flat_map(|s| s.rows.iter()).any(|r| {
                    r.name.as_deref().is_some_and(|n| n.eq_ignore_ascii_case(write.row))
                        && r.cells.get(&diacraft_doc::CellName::new(write.cell)).and_then(|c| c.formula.text()) == Some(write.formula)
                })
            };
            if !present {
                wrong.push(format!("{}: {}.{}.{} = {}", spec.id, write.section, write.row, write.cell, write.formula));
            }
        }
    }
    assert!(wrong.is_empty(), "{} writes missed\n{}", wrong.len(), wrong.join("\n"));
}

// ---- left out and patterns only ----------------------------------------------------------------------------------------------

#[test]
fn the_european_union_plate_is_in_no_listing_search_drop_or_alias() {
    let mut s = drawing("metric", "transportation-shapes");
    let (_, listed) = listing(&mut s, "transportation-shapes");
    assert_eq!(listed.len(), 28, "Transportation Shapes builds 28 masters");
    assert!(!listed.iter().any(|id| id.contains("european")), "{listed:?}");
    for key in ["European Union", "transportation-shapes.european-union", "european_union"] {
        assert!(find_master(key).is_none(), "{key:?} names no master");
        let refused = s
            .execute("shape.drop", &json!({"master": key, "stencil": "transportation-shapes", "page": 1, "x": 2.0, "y": 2.0}))
            .unwrap_err()
            .to_string();
        assert!(refused.contains("no master") && refused.contains("transportation-shapes"), "{key:?}: {refused}");
    }
    let found = run(&mut s, "stencil.search", json!({"text": "European Union"}));
    assert!(!found["results"].to_string().to_lowercase().contains("european"), "{found}");
}

#[test]
fn a_drawing_that_holds_the_european_union_plate_keeps_its_own_copy() {
    // A drawing made elsewhere holds the plate as a master of its own: it opens, keeps it and its shape, and saves it again (a master the catalogue does not know is the file's own).
    let mut s = drawing("metric", "transportation-shapes");
    let id = drop(&mut s, "transportation-shapes", "transportation-shapes.stop");
    let dir = std::env::temp_dir().join(format!("b11-plate-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    // Name the stop sign's master as the plate, as a reference drawing would hold it, with another identity.
    let mut doc = s.document().unwrap().clone();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let master = doc.shape(&at).and_then(|shape| shape.master).unwrap();
    let at_master = doc.masters.iter().position(|m| m.id == master).unwrap();
    if let Some(held) = doc.masters.get_mut(at_master) {
        let held = std::sync::Arc::make_mut(held);
        held.name = Some("European Union".into());
        held.name_u = Some("European Union".into());
        held.unique_id = Some("{00000000-0000-4000-8000-0000000000EE}".into());
    }
    let mut s = Session::with_test_document(doc).unwrap();
    let path = dir.join("plate.vsdx");
    run(&mut s, "file.save_as", json!({"path": path.to_str().unwrap()}));
    let mut t = Session::new();
    run(&mut t, "file.open", json!({"path": path.to_str().unwrap()}));
    let doc = t.document().unwrap();
    assert_eq!(doc.page(1).unwrap().shapes.len(), 1);
    assert!(doc.masters.iter().any(|m| m.name.as_deref() == Some("European Union")), "the drawing keeps its plate");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_garden_tiles_are_fill_patterns_only_offered_while_garden_accessories_is_open_and_never_dropped() {
    let mut s = drawing("metric", "garden-accessories");
    let (found, listed) = listing(&mut s, "garden-accessories");
    assert_eq!(listed.len(), 30, "thirty droppable masters");
    for tile in TILES {
        assert!(!listed.iter().any(|id| id == tile), "{tile} is not a droppable master");
        let spec = find_master(tile).unwrap_or_else(|| panic!("{tile} is registered"));
        assert!(spec.is_hidden(), "{tile} is hidden");
        assert_eq!(spec.pattern().map(crate::stencil::meta::Pattern::flags), Some(4), "{tile}: a repeated fill pattern");
        let refused = s.execute("shape.drop", &json!({"master": tile, "stencil": "garden-accessories", "page": 1, "x": 2.0, "y": 2.0})).unwrap_err();
        assert!(refused.to_string().contains("fill pattern"), "{tile}: {refused}");
    }
    // The fill pattern list: the open stencil names its patterns.
    let patterns: Vec<&str> = found["patterns"].as_array().map(|a| a.iter().filter_map(|p| p["id"].as_str()).collect()).unwrap_or_default();
    assert_eq!(patterns, TILES, "{found}");
    // A tile fills a shape in one undo step.
    let path = drop(&mut s, "garden-accessories", "garden-accessories.patio");
    let before = undo_steps(&mut s);
    run(&mut s, "shape.format", json!({"ids": [path], "page": 1, "fill_pattern_master": TILES[2]}));
    assert_eq!(undo_steps(&mut s), before + 1);
    assert_eq!(number(&mut s, path, "FillPattern"), 254.0);
}

// ---- roads -----------------------------------------------------------------------

/// The width a road draws at: its line weight, in millimetres.
fn road_width(s: &mut Session, id: u32) -> f64 {
    number(s, id, "LineWeight") * 25.4
}

#[test]
fn roads_take_thin_standard_and_thick_widths_from_the_page_base_width_and_a_change_of_it_changes_every_road() {
    let mut s = drawing("metric", "road-shapes");
    let square = drop(&mut s, "road-shapes", "road-shapes.road-square");
    let curve = drop(&mut s, "road-shapes", "road-shapes.curve-1");
    let four = drop(&mut s, "road-shapes", "road-shapes.4-way");
    // The page gained its Road Width row with the drop, at the default base width.
    let page = run(&mut s, "sheet.cell", json!({"page": 1, "cell": "Prop.RoadThickness"}));
    assert!(page.to_string().contains("1.5875"), "{page}");
    // Standard is twice the base width, and the road's own Road Width row reads the base.
    for id in [square, curve, four] {
        assert!((road_width(&mut s, id) - 3.175).abs() < 1e-6, "standard road {id}: {}", road_width(&mut s, id));
        assert!((in_row(&s, id, "Property", "RoadThickness", "Value") * 25.4 - 1.5875).abs() < 1e-6);
    }
    assert!((number(&mut s, square, "Height") * 25.4 - 3.175).abs() < 1e-6, "a one-dimensional road is as thick as it is wide");
    for (row, want) in [("ThinRoad", 1.5875), ("ThickRoad", 4.7625), ("StandardRoad", 3.175)] {
        run(&mut s, "shape.run_action", json!({"id": square, "page": 1, "row": row}));
        assert!((road_width(&mut s, square) - want).abs() < 1e-6, "{row}: {}", road_width(&mut s, square));
    }
    // A change of the page's base width changes every road on the page.
    run(&mut s, "sheet.set_cell", json!({"page": 1, "cell": "Prop.RoadThickness", "formula": "2 mm"}));
    for id in [square, curve, four] {
        assert!((road_width(&mut s, id) - 4.0).abs() < 1e-6, "road {id} after the base changed: {}", road_width(&mut s, id));
    }
    // A metro line reads the page's Metro Width the same way.
    run(&mut s, "stencil.open", json!({"id": "metro-shapes"}));
    let metro = drop(&mut s, "metro-shapes", "metro-shapes.metro-line");
    assert!((road_width(&mut s, metro) - 3.0).abs() < 1e-6, "metro {}", road_width(&mut s, metro));
    run(&mut s, "sheet.set_cell", json!({"page": 1, "cell": "Prop.MetroThickness", "formula": "1 mm"}));
    assert!((road_width(&mut s, metro) - 2.0).abs() < 1e-6, "metro after its base changed {}", road_width(&mut s, metro));
}

#[test]
fn a_drag_of_a_roads_width_handle_makes_it_custom_and_as_wide_as_twice_the_handles_offset() {
    let mut s = drawing("metric", "road-shapes");
    let road = drop(&mut s, "road-shapes", "road-shapes.flexible-road");
    // Custom shows the width handle, which the other widths keep hidden.
    run(&mut s, "shape.run_action", json!({"id": road, "page": 1, "row": "Custom"}));
    let before = undo_steps(&mut s);
    // The handle sits on the band's lower edge, half the standard width up; dragged 1 mm further up it stands for a width of 2 mm more.
    run(&mut s, "shape.move_control", json!({"id": road, "page": 1, "row": "Row_1", "dx": 0.0, "dy": 1.0 / 25.4}));
    assert_eq!(undo_steps(&mut s), before + 1, "one undo step");
    assert_eq!(in_row(&s, road, "User", "RoadSize", "Value"), 3.0, "custom");
    assert!((road_width(&mut s, road) - 5.175).abs() < 1e-3, "{}", road_width(&mut s, road));
    // Choosing Standard again gives the standard width back.
    run(&mut s, "shape.run_action", json!({"id": road, "page": 1, "row": "StandardRoad"}));
    assert!((road_width(&mut s, road) - 3.175).abs() < 1e-6);
}

#[test]
fn a_smart_roads_class_sets_its_width_and_colour_and_a_junction_follows_its_roads_classes() {
    let mut s = drawing("metric", "transportation-shapes");
    let road = drop(&mut s, "transportation-shapes", "transportation-shapes.smart-road-1");
    let width = |s: &Session| in_row(s, road, "Property", "RoadW", "Value") * 25.4;
    assert!((width(&s) - 7.5).abs() < 1e-6, "a Primary Route on drop: {}", width(&s));
    assert!((number_of(s.document().unwrap(), road, "Height") * 25.4 - 7.5).abs() < 1e-6);
    let look = |s: &mut Session| run(s, "shape.formatting", json!({"ids": [road], "page": 1}))["shapes"][0].clone();
    let primary = look(&mut s);
    assert_eq!(primary["fill_pattern"], json!(1), "a smart road is a filled band: {primary}");
    for (row, want) in [("Motorway", 10.0), ("DualCarriageway", 9.0), ("SecondaryRoute", 6.0), ("NarrowRoadStreet", 5.0), ("PrimaryRoute", 7.5)] {
        run(&mut s, "shape.run_action", json!({"id": road, "page": 1, "row": row}));
        assert!((width(&s) - want).abs() < 1e-6, "{row}: {}", width(&s));
        assert!((number_of(s.document().unwrap(), road, "Height") * 25.4 - want).abs() < 1e-6, "{row}: the band follows");
    }
    run(&mut s, "shape.run_action", json!({"id": road, "page": 1, "row": "Motorway"}));
    let motorway = look(&mut s);
    assert_ne!(motorway["fill"], primary["fill"], "a motorway is coloured otherwise than a primary route: {motorway} {primary}");
    assert_ne!(primary["fill"], json!("#FFFFFF"), "{primary}");
    // A typed width is the road's own until a class is chosen again.
    run(&mut s, "shapedata.set", json!({"id": road, "page": 1, "values": [{"row": "RoadW", "value": "8 mm"}]}));
    assert!((width(&s) - 8.0).abs() < 1e-6, "{}", width(&s));
    run(&mut s, "shape.run_action", json!({"id": road, "page": 1, "row": "SecondaryRoute"}));
    assert!((width(&s) - 6.0).abs() < 1e-6);
    // A junction's arms take the widths of its roads' classes.
    let junction = drop(&mut s, "transportation-shapes", "transportation-shapes.smart-junction-1");
    assert!((in_row(&s, junction, "Property", "Junct1W", "Value") * 25.4 - 7.5).abs() < 1e-6);
    assert!((in_row(&s, junction, "Property", "Junct2W", "Value") * 25.4 - 5.0).abs() < 1e-6);
    run(&mut s, "shapedata.set", json!({"id": junction, "page": 1, "values": [{"row": "FirstRoad", "value": "Motorway"}]}));
    assert!((in_row(&s, junction, "Property", "Junct1W", "Value") * 25.4 - 10.0).abs() < 1e-6);
    assert!((number_of(s.document().unwrap(), junction, "Height") * 25.4 - 10.0).abs() < 1e-6, "the junction is as wide as its first road");
}

// ---- parking ---------------------------------------------------------------------------------------

#[test]
fn a_parking_strip_lays_itself_out_from_its_stalls_and_reports_its_size_and_stall_count() {
    let mut s = metric_at("parking-roads", 200.0);
    let strip = drop(&mut s, "parking-roads", "parking-roads.parking-strip-1");
    // On the Site Plan's 1:200 the strip keeps its drawing size (47.27 by 27.77 mm on paper).
    let (w, h) = (number(&mut s, strip, "Width") * 25.4, number(&mut s, strip, "Height") * 25.4);
    assert!((w - 9453.0).abs() < 0.5 && (h - 5553.51).abs() < 0.01, "{w} x {h}");
    // 9,453 mm hold three whole stalls of 2,660 mm after the 1,710 mm lead of the first.
    let count = in_row(&s, strip, "User", "StallCount", "Value");
    assert_eq!(count, 2.0, "two whole stalls in 9,453 mm");
    let text = text_of(&s, strip, "User", "Text");
    assert!(text.contains("2 stalls"), "{text}");
    // A wider stall angle makes the strip deeper; a longer strip holds more stalls.
    run(&mut s, "shapedata.set", json!({"id": strip, "page": 1, "values": [{"row": "SAng", "value": "90 deg"}]}));
    assert!((number(&mut s, strip, "Height") * 25.4 - 5000.0).abs() < 1e-6, "a square stall is as deep as it is long");
    run(&mut s, "sheet.set_cell", json!({"id": strip, "page": 1, "cell": "Width", "formula": "12600 mm"}));
    assert_eq!(in_row(&s, strip, "User", "StallCount", "Value"), 5.0);
    // Tightly Enclose shrinks the strip to its whole stalls, in one undo step.
    let before = undo_steps(&mut s);
    run(&mut s, "shape.run_action", json!({"id": strip, "page": 1, "row": "TightlyEnclose"}));
    assert_eq!(undo_steps(&mut s), before + 1);
    assert!((number(&mut s, strip, "Width") * 25.4 - 12500.0).abs() < 1e-6, "{}", number(&mut s, strip, "Width") * 25.4);
    // A stall is as large as its data on every page.
    let stall = drop(&mut s, "parking-roads", "parking-roads.parking-stall-1");
    assert!((number(&mut s, stall, "Width") * 25.4 - 4370.55).abs() < 0.01);
}

#[test]
fn maps_scale_v3_a_points_of_interest_sign_is_12_by_20_mm_on_paper_at_1_to_1_and_1_to_100() {
    for denominator in [1.0, 100.0] {
        let mut s = metric_at("points-of-interest", denominator);
        let id = drop(&mut s, "points-of-interest", "points-of-interest.information");
        let paper = (number(&mut s, id, "Width") * 25.4 / denominator, number(&mut s, id, "Height") * 25.4 / denominator);
        assert!((paper.0 - 12.0).abs() < 1e-6 && (paper.1 - 20.0).abs() < 1e-6, "1:{denominator}: {paper:?}");
    }
}

#[test]
fn maps_scale_v4_text_size_and_line_weight_stay_on_paper_at_1_to_1_and_1_to_100() {
    let mut seen = Vec::new();
    for denominator in [1.0, 100.0] {
        let mut s = metric_at("site-accessories", denominator);
        let id = drop(&mut s, "site-accessories", "site-accessories.bench");
        let size = held(&s, id, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Size")).unwrap();
        let weight = held(&s, id, &CellAddr::direct("LineWeight")).unwrap();
        seen.push((size, weight));
    }
    assert_eq!(seen[0], seen[1]);
}

#[test]
fn a_road_and_a_landscape_item_keep_their_sizes_at_two_page_scales() {
    // A road piece is a map piece at 1:1: within eight times it keeps its drawing size, beyond it keeps its paper size.
    for (denominator, paper) in [(1.0, 20.0), (5.0, 4.0), (100.0, 20.0)] {
        let mut s = metric_at("road-shapes", denominator);
        let id = drop(&mut s, "road-shapes", "road-shapes.4-way");
        let got = number(&mut s, id, "Width") * 25.4 / denominator;
        assert!((got - paper).abs() < 1e-6, "road 1:{denominator}: {got} mm on paper");
    }
    // A tree is drawn to scale at 1:100: a 3 m canopy.
    for (denominator, drawing) in [(100.0, 3048.0), (200.0, 3048.0), (1.0, 30.48)] {
        let mut s = metric_at("planting", denominator);
        let id = drop(&mut s, "planting", "planting.decid-tree-a");
        let got = number(&mut s, id, "Width") * 25.4;
        assert!((got - drawing).abs() < 1e-6, "tree 1:{denominator}: {got} mm");
    }
}

// ---- the older files --------------------------------------------------------------------------------------------------------------------

#[test]
fn an_older_file_lists_its_own_masters_under_its_classic_title_and_its_namesakes_are_definitions_of_their_own() {
    for (current, count, namesake, own) in CLASSICS {
        let id = format!("{current}-classic");
        let mut s = drawing("metric", &id);
        let (found, listed) = listing(&mut s, &id);
        assert_eq!(listed.len(), count, "{id}: {listed:?}");
        assert!(found["name"].as_str().unwrap().ends_with(" (Classic)"), "{id}: {}", found["name"]);
        for name in [namesake, own] {
            let dropped = drop(&mut s, &id, name);
            let doc = s.document().unwrap();
            let at = doc.find_shape(Owner::Page(1), dropped).unwrap();
            let master = doc.shape(&at).and_then(|shape| shape.master).and_then(|m| doc.master(m)).unwrap();
            assert_eq!(master.name.as_deref(), Some(name), "{id}");
        }
    }
    // A namesake whose older size the spec records drops at it (the older file: Compact car 42 by 17 mm).
    let mut s = drawing("metric", "vehicles-classic");
    let id = drop(&mut s, "vehicles-classic", "vehicles-classic.compact-car");
    let got = (number(&mut s, id, "Width") * 25.4, number(&mut s, id, "Height") * 25.4);
    assert!((got.0 - 42.0).abs() < 1e-6 && (got.1 - 17.0).abs() < 1e-6, "{got:?}");
    let classic = find_master("vehicles-classic.compact-car").unwrap();
    let now = find_master("vehicles.compact-car").unwrap();
    assert_ne!(classic.guid(), now.guid(), "an older master is a definition of its own");
    let found = run(&mut s, "stencil.search", json!({"text": "Planting - 2013"}));
    assert!(found.to_string().contains("\"planting-classic.conifer-tree-a\""), "{found}");
}

// ---- show and hide items (item 11) --------------------------------------------------------------------------------------------------

#[test]
fn a_sign_is_drawn_with_a_border_without_one_or_with_a_marker() {
    let mut s = drawing("metric", "points-of-interest");
    let id = drop(&mut s, "points-of-interest", "points-of-interest.information");
    assert_eq!(in_row(&s, id, "User", "Type", "Value"), 2.0, "With Marker is checked on drop");
    run(&mut s, "shape.run_action", json!({"id": id, "page": 1, "row": "WithoutBorder"}));
    assert_eq!(in_row(&s, id, "User", "Type", "Value"), 1.0);
    let actions = run(&mut s, "shape.actions", json!({"id": id, "page": 1}));
    let checked: Vec<&str> = actions["items"].as_array().unwrap().iter().filter(|a| a["checked"] == true).filter_map(|a| a["row"].as_str()).collect();
    assert_eq!(checked, ["WithoutBorder"], "{actions}");
}

// ---- files -------------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_master_of_each_kind_saves_to_the_native_format_vsdx_and_odg_and_reopens_with_its_size() {
    let dir = std::env::temp_dir().join(format!("b11-formats-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut wrong = Vec::new();
    for (stencil, master) in [
        ("road-shapes", "road-shapes.curve-1"),
        ("metro-shapes", "metro-shapes.station"),
        ("points-of-interest", "points-of-interest.information"),
        ("planting", "planting.decid-tree-a"),
        ("parking-roads", "parking-roads.parking-stall-1"),
        ("directional-map-3d", "directional-map-3d.block-1"),
        ("landmark-shapes", "landmark-shapes.school"),
        ("garden-accessories-classic", "garden-accessories-classic.brick-pathway"),
    ] {
        for ext in ["diacraft", "vsdx", "odg"] {
            let mut s = drawing("metric", stencil);
            let id = drop(&mut s, stencil, master);
            let (w, h) = (number(&mut s, id, "Width"), number(&mut s, id, "Height"));
            let path = dir.join(format!("{}.{ext}", master.replace('.', "-")));
            if let Err(e) = s.execute("file.save_as", &json!({"path": path.to_str().unwrap()})) {
                wrong.push(format!("{master} .{ext}: save: {e}"));
                continue;
            }
            let mut t = Session::new();
            run(&mut t, "file.open", json!({"path": path.to_str().unwrap()}));
            let page = t.document().unwrap().page(1).unwrap();
            let shapes = page.shapes.len();
            let Some(back) = page.shapes.iter().next().map(|sh| sh.id) else {
                wrong.push(format!("{master} .{ext}: {shapes} shapes, none to measure"));
                continue;
            };
            let (bw, bh) = (number_of(t.document().unwrap(), back, "Width"), number_of(t.document().unwrap(), back, "Height"));
            if shapes != 1 || (bw - w).abs() > 1e-4 || (bh - h).abs() > 1e-4 {
                wrong.push(format!("{master} .{ext}: {shapes} shapes, {bw} x {bh} for {w} x {h}"));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_drop_is_one_undo_step() {
    for (stencil, master) in [
        ("road-shapes", "road-shapes.road-square"),
        ("vehicles", "vehicles.compact-car"),
        ("transportation-shapes", "transportation-shapes.smart-road-1"),
    ] {
        let mut s = drawing("metric", stencil);
        let before = undo_steps(&mut s);
        drop(&mut s, stencil, master);
        assert_eq!(undo_steps(&mut s), before + 1, "{master}");
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(s.document().unwrap().page(1).unwrap().shapes.len(), 0, "{master}: undone");
    }
}

#[test]
fn every_master_drops_with_a_size_and_a_line_weight_that_are_numbers() {
    let mut out = Vec::new();
    for spec in crate::stencil::all_masters().filter(|m| super::owns(m.id) && !m.is_hidden()) {
        let stencil = spec.id.split('.').next().unwrap();
        let mut s = drawing("metric", stencil);
        let id = drop(&mut s, stencil, spec.id);
        for cell in ["Width", "Height", "LineWeight"] {
            if held(&s, id, &CellAddr::direct(cell)).is_none() {
                let shown = run(&mut s, "sheet.cell", json!({"id": id, "page": 1, "cell": cell}));
                out.push(format!("{} {cell}: {shown}", spec.id));
            }
        }
    }
    assert!(out.is_empty(), "{}", out.join("\n"));
}

// ---- templates ---------------------------------------------------------------------------------------------------------------------------

#[test]
fn the_directional_map_templates_are_listed_and_open_the_map_stencils() {
    for (template, stencils) in [
        ("directional_map", &["landmark-shapes", "metro-shapes", "road-shapes", "recreation-shapes", "transportation-shapes"][..]),
        ("directional_map_3d", &["directional-map-3d"][..]),
    ] {
        let mut s = Session::new();
        let templates = run(&mut s, "template.list", json!({}));
        assert!(templates["templates"].as_array().unwrap().iter().any(|t| t["id"] == template), "{template} is listed: {templates}");
        run(&mut s, "file.new", json!({"template": template, "units": "metric"}));
        let list = run(&mut s, "stencil.list", json!({}));
        let open: Vec<&str> = list["stencils"].as_array().unwrap().iter().map(|e| e["id"].as_str().unwrap()).collect();
        for stencil in stencils {
            assert!(open.contains(stencil), "{template} opens {stencil}: {open:?}");
        }
    }
}

// ---- directional maps ---------------------------------------------------------

#[test]
fn a_3d_road_is_duplicated_grouped_into_a_longer_road_turned_and_given_text() {
    let mut s = drawing("metric", "directional-map-3d");
    let road = drop(&mut s, "directional-map-3d", "directional-map-3d.road-1");
    let width = number(&mut s, road, "Width");
    run(&mut s, "shape.duplicate", json!({"ids": [road], "page": 1, "dx": width, "dy": 0.0}));
    let ids: Vec<u32> = s.document().unwrap().page(1).unwrap().shapes.iter().map(|sh| sh.id).collect();
    assert_eq!(ids.len(), 2, "the road and its copy");
    run(&mut s, "shape.group", json!({"ids": ids, "page": 1}));
    let page = s.document().unwrap().page(1).unwrap();
    assert_eq!(page.shapes.len(), 1, "one longer road");
    let group = page.shapes.iter().next().unwrap();
    assert_eq!(group.children.len(), 2);
    let group = group.id;
    run(&mut s, "shape.rotate", json!({"ids": [group], "page": 1, "angle": 30.0}));
    assert!((number(&mut s, group, "Angle").to_degrees() - 30.0).abs() < 1e-6);
    run(&mut s, "shape.set_text", json!({"id": group, "page": 1, "text": "Main Street"}));
}

#[test]
fn the_scale_landmark_takes_its_distance_as_its_text() {
    let mut s = drawing("metric", "landmark-shapes");
    let scale_bar = drop(&mut s, "landmark-shapes", "landmark-shapes.scale");
    let before = undo_steps(&mut s);
    run(&mut s, "shape.set_text", json!({"id": scale_bar, "page": 1, "text": "500 m"}));
    assert_eq!(undo_steps(&mut s), before + 1);
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), scale_bar).unwrap();
    let text = doc.shape(&at).and_then(|shape| shape.text.as_ref()).map(|t| format!("{t:?}")).unwrap_or_default();
    assert!(text.contains("500 m"), "{text}");
}
