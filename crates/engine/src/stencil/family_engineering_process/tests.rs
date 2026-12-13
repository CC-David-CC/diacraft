//! The mechanical and process engineering stencils against their specifications, through the commands a person's program runs: SV1 (each stencil's masters, in order,
//! by id and name), SV2 (the units), every master's M20 vectors ([`vectors`], read from the sentences alone), each declared menu row run through `shape.run_action`, the renames of
//! and the four report masters.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod vectors;

use std::collections::BTreeMap;

use diacraft_doc::{CellAddr, Owner, Resolver, RowKey, SheetRef};
use serde_json::{Value, json};
use vectors::{VECTORS, Vector};

use crate::Session;
use crate::stencil::flowchart::b01_tests::{layers, menu, number, run};

/// The sixteen stencils and their titles, in the family's order.
const STENCILS: [(&str, &str); 16] = [
    ("me-fluid-power-valve-assembly", "Fluid Power - Valve Assembly"),
    ("me-fluid-power-equipment", "Fluid Power - Equipment"),
    ("me-fluid-power-valves", "Fluid Power - Valves"),
    ("me-fasteners-1", "Fasteners 1"),
    ("me-fasteners-2", "Fasteners 2"),
    ("me-springs-bearings", "Springs and Bearings"),
    ("me-welding-symbols", "Welding Symbols"),
    ("me-gdt", "Geometric Dimensioning and Tolerancing"),
    ("pe-equipment-general", "Equipment - General"),
    ("pe-heat-exchangers", "Equipment - Heat Exchangers"),
    ("pe-pumps", "Equipment - Pumps"),
    ("pe-vessels", "Equipment - Vessels"),
    ("pe-instruments", "Instruments"),
    ("pe-pipelines", "Pipelines"),
    ("pe-valves-fittings", "Valves and Fittings"),
    ("pe-annotations", "Process Annotations"),
];

/// What DiaCraft does not do as a vector says, each by name: the master and the thing that differs (`docs/gaps.md`).
fn gap(id: &str, what: &str) -> bool {
    // Right-Angle, Straight and Curved Connector and Reset Connector are the window's connector rows: the routed lines hold no Actions row for them (M11), so `shape.actions`
    // lists only Hide Tag.
    what == "menu" && super::all().any(|e| e.facts.id == id && e.look.frame == super::look::Frame::Routed)
}

/// A new drawing of `units` (`us` or `metric`) with every stencil of the family open.
fn drawing(units: &str) -> Session {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({"units": units}));
    for (id, _) in STENCILS {
        run(&mut s, "stencil.open", json!({"id": id}));
    }
    s
}

/// The cell of a shape on page 1 as a number, if the shape holds it or takes it from its master or styles.
fn held(s: &Session, id: u32, cell: &CellAddr) -> Option<f64> {
    let doc = s.document()?;
    let at = doc.find_shape(Owner::Page(1), id)?;
    let found = Resolver::new(doc).resolve(&SheetRef::Shape(at), cell)?;
    found.value.cell.and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number)
}

/// The listing of a stencil: its masters' ids, in order, as `stencil.list` gives them.
fn listing(s: &mut Session, stencil: &str) -> Vec<String> {
    let answer = run(s, "stencil.list", json!({}));
    let found =
        answer["stencils"].as_array().unwrap().iter().find(|e| e["id"] == stencil).cloned().unwrap_or_else(|| panic!("{stencil} is not listed"));
    found["masters"].as_array().unwrap().iter().map(|m| m["id"].as_str().unwrap().to_owned()).collect()
}

fn dropped(answer: &Value) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

/// The name of the document master a dropped shape is an instance of.
fn master_of(s: &Session, id: u32) -> Option<String> {
    let doc = s.document()?;
    let at = doc.find_shape(Owner::Page(1), id)?;
    doc.shape(&at).and_then(|shape| shape.master).and_then(|m| doc.master(m)).and_then(|m| m.name.as_deref().map(str::to_owned))
}

#[test]
fn the_sixteen_stencils_are_closed_in_a_new_drawing_and_stand_in_their_engineering_folders() {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({"units": "metric"}));
    let answer = run(&mut s, "stencil.list", json!({}));
    for (id, title) in STENCILS {
        assert!(!answer["stencils"].as_array().unwrap().iter().any(|e| e["id"] == id), "{id}: closed in a new drawing");
        let found = answer["available"].as_array().unwrap().iter().find(|e| e["id"] == id).unwrap_or_else(|| panic!("{id} is not available"));
        assert_eq!(found["name"], title, "{id}");
        let masters: std::collections::BTreeSet<&str> = VECTORS.iter().filter(|v| v.stencil == id).map(|v| v.id).collect();
        assert_eq!(found["masters_total"], masters.len(), "{id}: the masters a person sees");
        let path = found["category_path"].to_string();
        let folder = if id.starts_with("me-") { "Mechanical Engineering" } else { "Process Engineering" };
        assert!(path.contains("Engineering") && path.contains(folder), "{id}: {path}");
    }
}

#[test]
fn sv1_each_stencil_lists_its_specs_masters_in_order_and_each_drops_by_its_name() {
    let mut want: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for v in &VECTORS {
        let ids = want.entry(v.stencil).or_default();
        if ids.last() != Some(&v.id) {
            ids.push(v.id);
        }
    }
    assert_eq!(want.values().map(Vec::len).sum::<usize>(), 526, "the spec's masters");
    let mut s = drawing("metric");
    let mut wrong = Vec::new();
    for (stencil, ids) in &want {
        let listed = listing(&mut s, stencil);
        if listed != *ids {
            wrong.push(format!("{stencil}: listed {listed:?}, the spec's order {ids:?}"));
        }
        for id in ids {
            let master = crate::stencil::find_master(id).unwrap_or_else(|| panic!("{id} is a master"));
            if master.report().is_some() {
                continue;
            }
            match s.execute("shape.drop", &json!({"master": master.name, "stencil": stencil, "page": 1, "x": 3.0, "y": 3.0})) {
                Ok(answer) if master_of(&s, dropped(&answer)).as_deref() == Some(master.name) => {}
                Ok(answer) => wrong.push(format!("{stencil}: the name {:?} dropped {:?}", master.name, master_of(&s, dropped(&answer)))),
                Err(why) => wrong.push(format!("{stencil}: {:?} not dropped: {why}", master.name)),
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The masters whose US size a source records (the four of the part and assembly pages, and the census's copies): a US drawing drops them at that size.
const US_SIZES: [(&str, f64, f64); 12] = [
    ("me-fasteners-1.hex-head", 0.75, 0.25),
    ("me-springs-bearings.helical-spring", 1.0, 1.5),
    ("me-welding-symbols.fillet", 1.0, 1.0),
    ("me-gdt.1-datum-frame", 6.0, 1.0),
    ("pe-equipment-general.mixer", 0.5, 0.75),
    ("pe-heat-exchangers.heat-exchanger-1", 0.5, 0.5),
    ("pe-heat-exchangers.kettle-reboiler", 1.25, 0.5),
    ("pe-heat-exchangers.condenser", 1.25, 0.5),
    ("pe-pumps.compressor-turbine", 0.5, 0.5),
    ("pe-vessels.vessel", 0.5, 1.0),
    ("pe-vessels.column", 0.5, 1.0),
    ("pe-vessels.tray-column", 0.5, 1.0),
];

#[test]
fn sv2_a_us_drawing_drops_the_recorded_us_sizes_and_the_metric_size_elsewhere() {
    let mut s = drawing("us");
    let mut wrong = Vec::new();
    for eng in super::all() {
        let id = eng.facts.id;
        if eng.facts.one_d() {
            continue;
        }
        let answer = run(&mut s, "shape.drop", json!({"master": id, "page": 1, "x": 4.0, "y": 4.0}));
        let shape = dropped(&answer);
        let (w, h) = (number(&mut s, shape, "Width"), number(&mut s, shape, "Height"));
        let want = US_SIZES.iter().find(|(m, _, _)| *m == id).map_or_else(|| eng.facts.metric_inches(), |(_, w, h)| (*w, *h));
        if (w - want.0).abs() > 1e-4 || (h - want.1).abs() > 1e-4 {
            wrong.push(format!("{id}: {w} x {h} in, expected {} x {}", want.0, want.1));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Connection points as shares of the width and height from the box's lower left corner (a line's of its own frame), to a thousandth.
fn shares(s: &mut Session, id: u32) -> Vec<(f64, f64)> {
    let (w, h) = (number(s, id, "Width"), number(s, id, "Height"));
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let reader = crate::draw::Reader::new(doc);
    let pose = reader.pose(&SheetRef::Shape(at));
    let round = |v: f64| (v * 1000.0).round() / 1000.0;
    let loc = |cell: &str| held(s, id, &CellAddr::direct(cell)).unwrap_or(0.0);
    let (lx, ly) = (loc("LocPinX"), loc("LocPinY"));
    crate::draw::connection_points(doc, 1, id)
        .iter()
        .map(|p| {
            let (x, y) = pose.down_vector((p.x - pose.pin.0, p.y - pose.pin.1));
            let (x, y) = (x + lx, y + ly);
            (if w.abs() > 1e-9 { round(x / w) } else { round(x) }, if h.abs() > 1e-9 { round(y / h) } else { round(y) })
        })
        .collect()
}

/// What differs between a drop and one vector, in words; empty when they agree.
fn differences(s: &mut Session, v: &Vector) -> Vec<String> {
    let answer = match s.execute("shape.drop", &json!({"master": v.id, "stencil": v.stencil, "page": 1, "x": 4.0, "y": 4.0})) {
        Ok(answer) => answer,
        Err(why) => return vec![format!("{} drop: not dropped: {why}", v.id)],
    };
    let id = dropped(&answer);
    let mut wrong = Vec::new();
    let mut say = |what: &str, got: Value, want: Value| wrong.push(format!("{} {what}: {got} expected {want} ({})", v.id, v.key));
    if let Some((w, h)) = v.size_mm {
        let got = (number(s, id, "Width") * 25.4, number(s, id, "Height") * 25.4);
        if (got.0 - w).abs() > 0.006 || (got.1 - h).abs() > 0.006 {
            say("size", json!(got), json!((w, h)));
        }
    }
    if let Some(length) = v.line_mm {
        let (dx, dy) = (number(s, id, "EndX") - number(s, id, "BeginX"), number(s, id, "EndY") - number(s, id, "BeginY"));
        let got = dx.hypot(dy) * 25.4;
        if (got - length).abs() > 0.006 {
            say("length", json!(got), json!(length));
        }
    }
    if let Some((count, listed)) = v.points {
        let got = shares(s, id);
        let agree = got.len() == count && listed.iter().zip(&got).all(|((x, y), (gx, gy))| (x - gx).abs() <= 0.0015 && (y - gy).abs() <= 0.0015);
        if !agree {
            say("points", json!(got), json!((count, listed)));
        }
    }
    if let Some(labels) = v.data {
        let fields = run(s, "shapedata.list", json!({"id": id, "page": 1, "hidden": true}));
        let got: Vec<String> = fields["fields"].as_array().unwrap().iter().map(|f| f["label"].as_str().unwrap().to_owned()).collect();
        if got != labels {
            say("data", json!(got), json!(labels));
        }
    }
    if let Some(items) = v.menu {
        let got = menu(s, id);
        if got != items {
            say("menu", json!(got), json!(items));
        }
    }
    if let Some(name) = v.layer {
        let got = layers(s, id);
        if got != [name] {
            say("layer", json!(got), json!(name));
        }
    }
    if let Some((pt, across, down)) = v.text {
        let size = held(s, id, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Size")).map(|inches| inches * 72.0);
        if size.is_none_or(|got| (got - pt).abs() > 0.01) {
            say("text", json!(size), json!(pt));
        }
        let horizontal = held(s, id, &CellAddr::in_row("Paragraph", None, RowKey::Ix(0), "HorzAlign")).unwrap_or(1.0);
        let vertical = held(s, id, &CellAddr::direct("VerticalAlign")).unwrap_or(1.0);
        if (horizontal - f64::from(across)).abs() > 0.5 || (vertical - f64::from(down)).abs() > 0.5 {
            say("alignment", json!((horizontal, vertical)), json!((across, down)));
        }
    }
    if v.proportions && held(s, id, &CellAddr::direct("LockAspect")) != Some(1.0) {
        say("proportions", json!(held(s, id, &CellAddr::direct("LockAspect"))), json!(1));
    }
    wrong
}

#[test]
fn each_master_drops_as_its_m20_vectors_say() {
    let mut s = drawing("metric");
    let mut wrong = Vec::new();
    let mut gaps = Vec::new();
    let mut tally: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for v in VECTORS.iter().filter(|v| !v.report) {
        let found = differences(&mut s, v);
        let (known, new): (Vec<String>, Vec<String>) =
            found.into_iter().partition(|line| line.split_whitespace().nth(1).is_some_and(|what| gap(v.id, what.trim_end_matches(':'))));
        let count = tally.entry(v.stencil).or_default();
        count.0 += 1;
        count.1 += usize::from(new.is_empty() && known.is_empty());
        gaps.extend(known);
        wrong.extend(new);
        // A fresh page now and then keeps the drops few on one page.
        if count.0.is_multiple_of(40) {
            s = drawing("metric");
        }
    }
    eprintln!("vectors by stencil (run, agreeing): {tally:?}; named gaps: {}", gaps.len());
    assert!(wrong.is_empty(), "{} of the vectors disagree:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn every_figure_reads_whole() {
    let mut wrong = Vec::new();
    for eng in super::all() {
        match super::kit::strict(super::words_of(eng.facts.id)) {
            Err(why) => wrong.push(format!("{}: {why}", eng.facts.id)),
            // The Shapes window's tile draws eight sections of a master at most.
            Ok(paths) if paths.len() > 8 => wrong.push(format!("{}: {} sections", eng.facts.id, paths.len())),
            Ok(_) => {}
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Every declared menu row of every master runs through `shape.run_action` as one undo step, or changes nothing and records none.
#[test]
fn each_declared_menu_row_runs_as_one_undo_step() {
    let mut s = drawing("metric");
    let mut wrong = Vec::new();
    let mut ran = 0;
    for eng in super::all() {
        let Some(catalog) = crate::stencil::find_master(eng.facts.id).and_then(crate::stencil::MasterSpec::catalog) else { continue };
        let rows: Vec<&str> = catalog
            .actions
            .iter()
            // A row the spec reads as greyed is refused, as the window greys it.
            .filter(|a| {
                a.does.is_some_and(|b| !matches!(b, crate::draw::actions::Behaviour::Open(_)))
                    && matches!(a.disabled, crate::stencil::look::Flag::Off)
            })
            .map(|a| a.row)
            .collect();
        if rows.is_empty() {
            continue;
        }
        let id = dropped(&run(&mut s, "shape.drop", json!({"master": eng.facts.id, "page": 1, "x": 4.0, "y": 4.0})));
        for row in rows {
            let before = s.history().map_or(0, |h| h.undo_len());
            match s.execute("shape.run_action", &json!({"id": id, "page": 1, "row": row})) {
                Ok(answer) => {
                    let after = s.history().map_or(0, |h| h.undo_len());
                    let steps = after - before;
                    let changed = answer["changed"].as_bool().unwrap_or(true);
                    if steps != usize::from(changed) {
                        wrong.push(format!("{} {row}: {steps} undo steps for changed {changed}", eng.facts.id));
                    }
                    ran += 1;
                }
                Err(why) => wrong.push(format!("{} {row}: {why}", eng.facts.id)),
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(ran > 0, "no declared row ran");
}

/// And README V9: no master's name holds the marks; the reference names are import keys of the renamed masters.
#[test]
fn the_renamed_masters_are_found_by_the_reference_names_and_no_name_holds_the_marks() {
    let marks = [concat!("posi", "driv"), concat!("des", "ynn")];
    for (id, name) in super::tables::MASTER_NAMES {
        let lower = name.to_lowercase();
        assert!(!marks.iter().any(|m| lower.contains(m)), "{id}: {name}");
        assert!(!marks.iter().any(|m| super::tables::words(id).to_lowercase().contains(m)), "{id}: its search words");
    }
    let mut s = drawing("metric");
    let pan = concat!("Panhead (posi", "driv)");
    let answer = run(&mut s, "shape.drop", json!({"master": pan, "page": 1, "x": 3.0, "y": 3.0}));
    assert_eq!(master_of(&s, dropped(&answer)).as_deref(), Some("Panhead (type Z cross recess)"));
    assert_eq!(crate::stencil::find_master(pan).map(|m| m.id), Some("me-fasteners-1.panhead-type-z-cross-recess"));
    // The five cross-recess masters, each by its reference name (the top views' names have the reference's own spacing).
    for (reference, name) in [
        (concat!("Raised ck. (posi", "driv)"), "Raised ck. (type Z cross recess)"),
        (concat!("Countersunk (posi", "driv)"), "Countersunk (type Z cross recess)"),
        (concat!(" Posi", "driv   top 1"), "Type Z cross recess top 1"),
        (concat!("Posi", "driv top 2"), "Type Z cross recess top 2"),
    ] {
        assert_eq!(crate::stencil::find_master(reference).map(|m| m.name), Some(name), "{reference:?}");
    }
    // The position transmitter of the same ruling is Composite Assemblies' (ENG7), not this family's: no master here is named for it.
}

/// The four report masters run their report and place no shape of their own.
#[test]
fn the_report_masters_list_the_class_and_an_empty_page_gives_a_message() {
    let mut s = drawing("metric");
    for list in ["pe-annotations.equipment-list", "pe-annotations.pipeline-list", "pe-annotations.valve-list", "pe-annotations.instrument-list"] {
        let before = s.history().map_or(0, |h| h.undo_len());
        let answer = run(&mut s, "shape.drop", json!({"master": list, "page": 1, "x": 3.0, "y": 3.0}));
        assert_eq!(answer["matched"], 0, "{list}: {answer}");
        assert!(answer.get("id").is_none_or(Value::is_null), "{list}: no shape on an empty page: {answer}");
        assert_eq!(s.history().map_or(0, |h| h.undo_len()), before, "{list}: no undo step");
    }
    // One Vessel whose Description is V1 gives one row reading V1.
    let vessel = dropped(&run(&mut s, "shape.drop", json!({"master": "pe-vessels.vessel", "page": 1, "x": 3.0, "y": 3.0})));
    run(&mut s, "shapedata.set", json!({"id": vessel, "page": 1, "row": "Description", "value": "V1"}));
    let answer = run(&mut s, "shape.drop", json!({"master": "pe-annotations.equipment-list", "page": 1, "x": 6.0, "y": 6.0}));
    assert_eq!(answer["matched"], 1, "{answer}");
    assert!(answer["master"].is_null(), "{answer}");
    assert!(answer["id"].is_u64(), "the table is a shape: {answer}");
    let row = answer["rows"][0].to_string();
    assert!(row.contains("V1"), "{row}");
}

/// A gate valve dropped on a pipeline splits it into two pipelines glued to it, in the drop's one undo step; undo leaves the one pipeline.
#[test]
fn a_valve_dropped_on_a_pipeline_splits_it_and_undo_restores_the_one_pipeline() {
    let mut s = drawing("metric");
    let pipe = dropped(&run(&mut s, "shape.drop", json!({"master": "pe-pipelines.major-pipeline", "page": 1, "x": 4.0, "y": 4.0})));
    // A pipeline drops between ends that are not level, and routes as any connector; made straight, it runs at 45 degrees down.
    run(&mut s, "connector.style", json!({"style": "straight", "ids": [pipe]}));
    let end = |s: &Session, cell: &str| held(s, pipe, &CellAddr::direct(cell)).unwrap();
    let direction = (end(&s, "EndY") - end(&s, "BeginY")).atan2(end(&s, "EndX") - end(&s, "BeginX"));
    assert!((direction + std::f64::consts::FRAC_PI_4).abs() < 1e-6, "{direction}");
    let before = s.document().unwrap().clone();
    let steps = s.history().map_or(0, |h| h.undo_len());
    let answer = run(&mut s, "shape.drop", json!({"master": "pe-valves-fittings.gate-valve", "page": 1, "x": 4.0, "y": 4.0}));
    let valve = dropped(&answer);
    assert_eq!(answer["split"]["cut"], pipe, "{answer}");
    let added = u32::try_from(answer["split"]["added"].as_u64().unwrap()).unwrap();
    assert_eq!(s.history().map_or(0, |h| h.undo_len()), steps + 1, "one undo step");
    assert_eq!(master_of(&s, added).as_deref(), Some("Major Pipeline"));
    let doc = s.document().unwrap();
    let cut = crate::draw::connector_info(doc, 1, pipe);
    let new = crate::draw::connector_info(doc, 1, added);
    assert_eq!(cut.end.map(crate::draw::EndGlue::shape), Some(valve), "the cut pipeline ends at the valve");
    assert_eq!(new.begin.map(crate::draw::EndGlue::shape), Some(valve), "the new pipeline begins at the valve");
    // The valve turned to the pipeline's direction.
    let angle = held(&s, valve, &CellAddr::direct("Angle")).unwrap();
    assert!((angle - direction).abs() < 1e-6, "{angle} against {direction}");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(s.document().unwrap().pages, before.pages, "undo leaves the one pipeline as it was");
    // A valve dropped away from every pipeline splits nothing.
    let away = run(&mut s, "shape.drop", json!({"master": "pe-valves-fittings.gate-valve", "page": 1, "x": 1.0, "y": 9.0}));
    assert!(away.get("split").is_none(), "{away}");
}

/// Gives the pipeline `id` a route of two straight legs, up from its begin and then along to its end, written as its `Geometry` rows in its own frame (which may be turned, but not
/// flipped).
fn elbowed(s: &mut Session, id: u32) {
    let cell = |s: &Session, name: &str| held(s, id, &CellAddr::direct(name)).unwrap();
    let or_zero = |s: &Session, name: &str| held(s, id, &CellAddr::direct(name)).unwrap_or(0.0);
    assert_eq!((or_zero(s, "FlipX"), or_zero(s, "FlipY")), (0.0, 0.0), "not flipped");
    let (pin, loc) = ((cell(s, "PinX"), cell(s, "PinY")), (cell(s, "LocPinX"), cell(s, "LocPinY")));
    let (sin, cos) = or_zero(s, "Angle").sin_cos();
    let (begin, end) = ((cell(s, "BeginX"), cell(s, "BeginY")), (cell(s, "EndX"), cell(s, "EndY")));
    let at = |p: (f64, f64)| {
        let (dx, dy) = (p.0 - pin.0, p.1 - pin.1);
        (loc.0 + dx * cos + dy * sin, loc.1 - dx * sin + dy * cos)
    };
    let points = [at(begin), at((begin.0, end.1)), at(end)];
    s.edit("test: an elbow", |doc| {
        let found = doc.find_shape(Owner::Page(1), id).unwrap();
        let page = std::sync::Arc::make_mut(doc.pages.get_mut(0).unwrap());
        let shape = std::sync::Arc::make_mut(page.shapes.get_mut(found.path[0] as usize).unwrap());
        let sheet = std::sync::Arc::make_mut(&mut shape.sheet);
        sheet.sections.retain(|section| section.name.as_str() != "Geometry");
        let mut geometry = diacraft_doc::Section::new("Geometry", Some(0));
        for (k, p) in points.iter().enumerate() {
            let ix = u32::try_from(k + 1).unwrap();
            let mut row = diacraft_doc::Row {
                ix: Some(ix),
                row_type: Some(std::sync::Arc::from(if k == 0 { "MoveTo" } else { "LineTo" })),
                ..diacraft_doc::Row::default()
            };
            for (name, v) in [("X", p.0), ("Y", p.1)] {
                row.cells.insert(name.into(), diacraft_doc::Cell::constant(diacraft_doc::Value::from_text(&v.to_string())).with_unit("IN"));
            }
            geometry.rows.push(std::sync::Arc::new(row));
        }
        sheet.sections.push(std::sync::Arc::new(geometry));
        Ok(())
    })
    .unwrap();
}

/// CodeRabbit s8-28 #1: only a straight pipeline is split. A valve dropped in the corner of an elbowed pipeline, on the line from its begin to its end but away from the
/// pipeline itself, splits nothing.
#[test]
fn a_valve_in_the_corner_of_an_elbowed_pipeline_splits_nothing() {
    let mut s = drawing("metric");
    let pipe = dropped(&run(&mut s, "shape.drop", json!({"master": "pe-pipelines.major-pipeline", "page": 1, "x": 4.0, "y": 4.0})));
    run(&mut s, "connector.reconnect", json!({"id": pipe, "page": 1, "end": "begin", "target": {"x": 1.0, "y": 1.0}}));
    run(&mut s, "connector.reconnect", json!({"id": pipe, "page": 1, "end": "end", "target": {"x": 7.0, "y": 7.0}}));
    elbowed(&mut s, pipe);
    let answer = run(&mut s, "shape.drop", json!({"master": "pe-valves-fittings.gate-valve", "page": 1, "x": 4.0, "y": 4.0}));
    assert!(answer.get("split").is_none(), "an elbow is not a straight pipeline: {answer}");
}

/// Each pipeline master, made straight, is split by a valve dropped on its middle, which turns to it.
#[test]
fn each_pipeline_master_is_split_by_a_valve_dropped_on_it() {
    for variant in ["major-pipeline", "major-pipeline-r", "major-pipeline-l", "minor-pipeline", "minor-pipeline-r", "minor-pipeline-l"] {
        let mut s = drawing("metric");
        let master = format!("pe-pipelines.{variant}");
        let pipe = dropped(&run(&mut s, "shape.drop", json!({"master": master, "page": 1, "x": 4.0, "y": 4.0})));
        run(&mut s, "connector.style", json!({"style": "straight", "ids": [pipe]}));
        let answer = run(&mut s, "shape.drop", json!({"master": "pe-valves-fittings.gate-valve", "page": 1, "x": 4.0, "y": 4.0}));
        assert_eq!(answer["split"]["cut"], pipe, "{variant}: {answer}");
        let angle = held(&s, dropped(&answer), &CellAddr::direct("Angle")).unwrap();
        assert!((angle + std::f64::consts::FRAC_PI_4).abs() < 1e-6, "{variant}: the valve turned to the pipeline: {angle}");
    }
}

/// A line jump stands off the pipeline it is drawn on and does not make it bent: a straight pipeline that jumps another line is split.
#[test]
fn a_straight_pipeline_with_a_square_line_jump_is_still_split() {
    let mut s = drawing("metric");
    run(&mut s, "connector.line_jumps", json!({"code": 1, "style": 3}));
    let pipe = dropped(&run(&mut s, "shape.drop", json!({"master": "pe-pipelines.major-pipeline", "page": 1, "x": 4.0, "y": 4.0})));
    run(&mut s, "connector.reconnect", json!({"id": pipe, "page": 1, "end": "begin", "target": {"x": 1.0, "y": 4.0}}));
    run(&mut s, "connector.reconnect", json!({"id": pipe, "page": 1, "end": "end", "target": {"x": 7.0, "y": 4.0}}));
    run(&mut s, "connector.add", json!({"from": {"x": 3.0, "y": 2.0}, "to": {"x": 3.0, "y": 6.0}}));
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), pipe).unwrap();
    let jumped = doc
        .shape(&at)
        .unwrap()
        .sheet
        .sections
        .iter()
        .filter(|s| s.name.as_str() == "Geometry")
        .any(|section| section.rows.iter().any(|row| row.row_type.as_deref() == Some("PolylineTo")));
    assert!(jumped, "the control: the pipeline draws a jump over the other line");
    let answer = run(&mut s, "shape.drop", json!({"master": "pe-valves-fittings.gate-valve", "page": 1, "x": 5.0, "y": 4.0}));
    assert_eq!(answer["split"]["cut"], pipe, "{answer}");
}

/// Choosing another thread size redraws a fastener in that size's proportions; a programmatic drop asks for nothing.
#[test]
fn a_fastener_follows_the_thread_size_chosen_and_a_programmatic_drop_opens_no_dialog() {
    let mut s = drawing("metric");
    let answer = run(&mut s, "shape.drop", json!({"master": "me-fasteners-1.square-head", "page": 1, "x": 4.0, "y": 4.0}));
    assert!(answer.get("dialog").is_none(), "{answer}");
    let bolt = dropped(&answer);
    let mm = |s: &mut Session, cell: &str| number(s, bolt, cell) * 25.4;
    assert!((mm(&mut s, "Height") - 5.0).abs() < 1e-6 && (mm(&mut s, "Width") - 15.0).abs() < 1e-6);
    run(&mut s, "shapedata.set", json!({"id": bolt, "page": 1, "row": "Thread", "value": "M10"}));
    assert!((mm(&mut s, "Height") - 10.0).abs() < 1e-6, "an M10 head is twice an M5's: {}", mm(&mut s, "Height"));
    let diameter = held(&s, bolt, &CellAddr::in_row("Property", None, RowKey::name("Diameter"), "Value")).unwrap() * 25.4;
    assert!((diameter - 10.0).abs() < 1e-6, "{diameter}");
    assert!((mm(&mut s, "Width") - 15.0).abs() < 1e-6, "the shaft keeps its length");
    run(&mut s, "shapedata.set", json!({"id": bolt, "page": 1, "row": "Length", "value": "30 mm"}));
    assert!((mm(&mut s, "Width") - 30.0).abs() < 1e-6, "the length row draws the shaft: {}", mm(&mut s, "Width"));
}

/// The four sampled masters on the Part and Assembly pages, metric 1:10 and US 1:4: drawing boxes, paper boxes, data and layers them.
#[test]
fn sc_v9_and_v10_the_four_assembly_masters_hold_their_measured_extents() {
    use crate::stencil::meta::Units;
    let template = crate::template::registered().iter().find(|t| t.id == "part_and_assembly_drawing").unwrap();
    // (master, units, drawing box in its units, paper box in its units, scale, layer)
    // A master, its units, its drawing box in those units, the page's scale and the layer it joins.
    type Case = (&'static str, Units, (f64, f64), f64, Option<&'static str>);
    let cases: [Case; 8] = [
        ("me-fasteners-1.hex-head", Units::Metric, (15.0, 5.0), 10.0, None),
        ("me-fasteners-1.hex-head", Units::Us, (0.75, 0.25), 4.0, None),
        ("me-springs-bearings.helical-spring", Units::Metric, (30.0, 40.0), 10.0, None),
        ("me-springs-bearings.helical-spring", Units::Us, (1.0, 1.5), 4.0, None),
        ("me-welding-symbols.fillet", Units::Metric, (50.0, 50.0), 10.0, Some("Annotations")),
        ("me-welding-symbols.fillet", Units::Us, (1.0, 1.0), 4.0, Some("Annotations")),
        ("me-gdt.1-datum-frame", Units::Metric, (350.0, 50.0), 10.0, Some("Dimensions")),
        ("me-gdt.1-datum-frame", Units::Us, (6.0, 1.0), 4.0, Some("Dimensions")),
    ];
    for (master, units, (w, h), scale, layer) in cases {
        let doc = crate::template::document("test", template, template.start(units)).unwrap();
        let mut s = Session::with_test_document(doc).unwrap();
        let page = s.document().unwrap().pages.iter().find(|p| !p.background).unwrap().id;
        let answer = run(&mut s, "shape.drop", json!({"master": master, "page": page, "x": 4.0, "y": 4.0}));
        let id = dropped(&answer);
        let k = if units == Units::Metric { 25.4 } else { 1.0 };
        let doc = s.document().unwrap();
        let at = doc.find_shape(Owner::Page(page), id).unwrap();
        let cell = |name: &str| {
            Resolver::new(doc)
                .resolve(&SheetRef::Shape(at.clone()), &CellAddr::direct(name))
                .and_then(|f| f.value.cell.and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number))
                .unwrap()
        };
        let got = (cell("Width") * k, cell("Height") * k);
        assert!((got.0 - w).abs() < 1e-6 && (got.1 - h).abs() < 1e-6, "{master} {units:?}: drawing {got:?}, expected {:?}", (w, h));
        // The paper box: the answer's size is paper inches.
        let paper = (answer["width"].as_f64().unwrap() * k, answer["height"].as_f64().unwrap() * k);
        assert!((paper.0 - w / scale).abs() < 1e-6 && (paper.1 - h / scale).abs() < 1e-6, "{master} {units:?}: paper {paper:?}");
        if let Some(name) = layer {
            let table = crate::draw::layers::read_layers(doc, page).unwrap();
            let shape = doc.shape(&at).unwrap();
            let names: Vec<String> =
                crate::draw::layers::shape_layers(shape).iter().filter_map(|ix| table.iter().find(|l| l.ix == *ix).map(|l| l.name.clone())).collect();
            assert_eq!(names, [name], "{master} {units:?}");
        }
        let prop = |row: &str| {
            Resolver::new(doc)
                .resolve(&SheetRef::Shape(at.clone()), &CellAddr::in_row("Property", None, RowKey::name(row), "Value"))
                .and_then(|f| f.value.cell.and_then(|c| c.value.clone()))
        };
        match (master, units) {
            ("me-fasteners-1.hex-head", Units::Metric) => assert_eq!(prop("Thread").map(|v| v.text().to_owned()).as_deref(), Some("M5")),
            ("me-fasteners-1.hex-head", Units::Us) => {
                for (row, inches) in [("Diameter", 0.25), ("Length", 0.75), ("ThreadLen", 0.625)] {
                    let got = prop(row).and_then(|v| v.number()).unwrap();
                    assert!((got - inches).abs() < 1e-9, "{row}: {got}");
                }
            }
            ("me-springs-bearings.helical-spring", Units::Metric) => {
                for (row, mm) in [("Diam", 30.0), ("Diam1", 20.0), ("Len", 40.0)] {
                    let got = prop(row).and_then(|v| v.number()).unwrap() * 25.4;
                    assert!((got - mm).abs() < 1e-9, "{row}: {got}");
                }
            }
            ("me-springs-bearings.helical-spring", Units::Us) => {
                for (row, inches) in [("Diam", 1.0), ("Diam1", 0.75), ("Len", 1.5)] {
                    let got = prop(row).and_then(|v| v.number()).unwrap();
                    assert!((got - inches).abs() < 1e-9, "{row}: {got}");
                }
            }
            _ => {}
        }
    }
}

/// No standard's name and no claim of conformance in what the family shows: titles, names, search words, handle tips, menu items and Shape Data.
#[test]
fn no_name_search_word_tip_item_or_row_names_a_standard_or_claims_conformance() {
    const NAMES: [&str; 13] = ["iso", "isa", "ansi", "asme", "din", "iec", "aws", "bs", "jis", "ieee", "nema", "y14", "en"];
    let hits = |text: &str| -> Vec<String> {
        let lower = text.to_lowercase();
        let words: Vec<&str> = lower.split(|c: char| !c.is_ascii_alphanumeric()).collect();
        let mut found: Vec<String> = NAMES.iter().filter(|n| words.contains(n)).map(|n| (*n).to_owned()).collect();
        found.extend(["conform", "complian", "certified"].iter().filter(|w| lower.contains(*w)).map(|w| (*w).to_owned()));
        found
    };
    let mut wrong = Vec::new();
    for (id, title) in super::tables::STENCIL_NAMES {
        wrong.extend(hits(title).into_iter().map(|h| format!("{id} title: {h}")));
    }
    for (id, name) in super::tables::MASTER_NAMES {
        for (what, text) in [("name", name.to_owned()), ("words", super::tables::words(id).to_owned()), ("tips", super::tables::tips(id).join(", "))]
        {
            wrong.extend(hits(&text).into_iter().map(|h| format!("{id} {what}: {h}")));
        }
        let Some(catalog) = crate::stencil::find_master(id).and_then(crate::stencil::MasterSpec::catalog) else { continue };
        for row in catalog.actions {
            wrong.extend(hits(row.menu).into_iter().map(|h| format!("{id} menu: {h}")));
        }
        for field in catalog.data {
            wrong.extend(hits(field.label).into_iter().map(|h| format!("{id} data: {h}")));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A bubble grows to its text while Resize Shape with Text is ticked, and keeps round.
#[test]
fn an_instrument_bubble_grows_to_its_text_while_resize_with_text_is_on() {
    let mut s = drawing("metric");
    let bubble = dropped(&run(&mut s, "shape.drop", json!({"master": "pe-instruments.indicator", "page": 1, "x": 4.0, "y": 4.0})));
    run(&mut s, "shape.set_text", json!({"id": bubble, "page": 1, "text": "A long tag"}));
    assert!((number(&mut s, bubble, "Width") * 25.4 - 6.0).abs() < 1e-6, "off, the bubble keeps its size");
    run(&mut s, "shape.run_action", json!({"id": bubble, "page": 1, "row": "Row_1"}));
    let (w, h) = (number(&mut s, bubble, "Width"), number(&mut s, bubble, "Height"));
    assert!(w * 25.4 > 6.0 + 1e-6, "on, it is as wide as its text: {w}");
    assert!((w - h).abs() < 1e-9, "and round: {w} by {h}");
}
