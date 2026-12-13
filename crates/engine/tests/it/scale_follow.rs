//! Three bugs that found around the drawing scale.
//!
//! 1. **A one-dimensional shape read from an `.odg` on a scaled page held its text block in the master's numbers** (`TxtWidth` 1.5 where the drawing units are 150 at 1:100). The save left the
//!    cells of a label out of a connector with no text, so the shape read again inherited the cached values of its master's own cells, which are the master's size.
//! 2. **BPMN's Pool was refused on a page drawn at 1:6, 1:7 or 1:8** ("`height` must be at least 0.4 inch"): within the range of eight the pool is the master's size in drawing units (2 tall, a
//!    quarter inch on paper at 1:8), and the least of 0.4 inch was held to it in the page's units (0.4 times the drawing units to a paper inch, 3.2 at 1:8).
//! 3. **A group instance read from an `.odg` named other shapes in the formulas it copied from its master.** The copy of a member holds the cells its master gives it as its own, and a formula
//!    that names the master's group (`Sheet.5!DropOnPageScale`, `Sheet.5!Prop.BpmnLoopType`, `Sheet.5!Prop.Abstract`) names a shape of the master's part, not of the page: read again it named the
//!    page's shape 5, so after a resize the factor read 1 and the markers followed another shape.

use std::collections::{BTreeMap, BTreeSet};

use diacraft_doc::{CellAddr, Document, Member, Owner, Resolved, Resolver, RowKey, ShapeRef, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::stencil::{all_masters, find_stencil, stencils};
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder};
use serde_json::{Value, json};

use crate::edit::{doc, id_of};
use crate::figure_scale::{drop_on, first_page, lengths_of, near, page_at};
use crate::stencil_open::Dir;
use crate::{check_session, run};

/// A cell's value: a number, or the text of one that is no number.
#[derive(Clone, Debug, PartialEq)]
enum Val {
    N(f64),
    T(String),
}

fn val_of(found: &Resolved<'_>) -> Option<Val> {
    let v = found.value.cell?.value.as_ref()?;
    Some(v.number().filter(|n| n.is_finite()).map_or_else(|| Val::T(v.text().to_owned()), Val::N))
}

fn differ(a: &Val, b: &Val) -> bool {
    match (a, b) {
        (Val::N(x), Val::N(y)) => !near(*x, *y),
        _ => a != b,
    }
}

/// The cells of a shape that a drawing shows, by a name that says where each is.
const DIRECT: [&str; 15] = [
    "Width",
    "Height",
    "PinX",
    "PinY",
    "LocPinX",
    "LocPinY",
    "Angle",
    "TxtWidth",
    "TxtHeight",
    "TxtPinX",
    "TxtPinY",
    "TxtLocPinX",
    "TxtLocPinY",
    "DropOnPageScale",
    "LinePattern",
];

/// Every value the shape `at` and its members resolve to: the frame and the text block, the flags and the rows of each `Geometry` section (a marker is a section whose `NoShow` says whether it is
/// drawn), the connection points and the shape data. Through the master: what the shape reads is what a drawing shows.
fn snapshot(d: &Document, at: &ShapeRef, path: &str, out: &mut BTreeMap<String, Val>) {
    let res = Resolver::new(d);
    let sheet = SheetRef::Shape(at.clone());
    for name in DIRECT {
        if let Some(v) = res.resolve(&sheet, &CellAddr::direct(name)).as_ref().and_then(val_of) {
            out.insert(format!("{path}{name}"), v);
        }
    }
    for section in ["Geometry", "Connection", "User", "Property"] {
        for key in res.effective_sections(&sheet, section).unwrap_or_default() {
            for flag in ["NoFill", "NoLine", "NoShow", "NoSnap"] {
                if let Some(v) = res.resolve(&sheet, &CellAddr::in_section(section, key.ix, flag)).as_ref().and_then(val_of) {
                    out.insert(format!("{path}{section}{:?}.{flag}", key.ix), v);
                }
            }
            for (r, row) in res.effective_rows(&sheet, &key).unwrap_or_default().iter().enumerate() {
                for (cell, found) in &row.cells {
                    if let Some(v) = val_of(found) {
                        out.insert(format!("{path}{section}{:?}#{r}.{}", key.ix, cell.as_str()), v);
                    }
                }
            }
        }
    }
    for (i, member) in res.effective_members(at).unwrap_or_default().into_iter().enumerate() {
        if let Member::Local(child) = member {
            snapshot(d, &child, &format!("{path}m{i}."), out);
        }
    }
}

fn snap_of(d: &Document, id: u32) -> BTreeMap<String, Val> {
    let at = d.find_shape(Owner::Page(first_page(d)), id).unwrap_or_else(|| panic!("no shape {id}"));
    let mut out = BTreeMap::new();
    snapshot(d, &at, "", &mut out);
    out
}

/// What differs between two snapshots, as words: a name of the first that the second has no value for, or another value.
fn differences(a: &BTreeMap<String, Val>, b: &BTreeMap<String, Val>) -> Vec<String> {
    let mut bad = Vec::new();
    for (k, v) in a {
        match b.get(k) {
            None => bad.push(format!("{k}: {v:?} against none")),
            Some(w) if differ(v, w) => bad.push(format!("{k}: {v:?} against {w:?}")),
            _ => {}
        }
    }
    bad
}

/// The first shape of the first page of a session that read a file.
fn first_shape(s: &Session) -> u32 {
    doc(s).pages.get(0).unwrap().shapes.get(0).unwrap().id
}

/// A session that read the drawing `s` saved as `file`.
fn reopened(s: &mut Session, dir: &Dir, file: &str) -> Session {
    let path = dir.path(file);
    run(s, "file.save_as", json!({"path": path}));
    let mut t = Session::isolated();
    run(&mut t, "file.open", json!({"path": path}));
    t
}

/// The shape made wider by half of its width: a resize works its formulas out again, which is when a formula that names the wrong shape shows. `false` when the command refuses.
fn resize_wider(s: &mut Session, id: u32, k: f64) -> bool {
    let page = first_page(doc(s));
    let Some(f) = diacraft_engine::draw::shape_frame(doc(s), page, id) else { return false };
    let params = json!({"id": id, "page": page, "x": f.x / k, "y": f.y / k, "width": f.width * 1.5 / k, "height": f.height / k});
    s.execute("shape.resize", &params).is_ok()
}

// ---- 1. a one-dimensional shape's text block in an `.odg` -------------------------------------------------------------------------------------

/// Every one-dimensional master of the shipped stencil `stencil` (a line, or a figure drawn along a line, that does not follow another), dropped at the scale `k`: its lengths, by
/// the master's id, all of them.
fn one_d_lengths(stencil: &str, k: f64) -> BTreeMap<&'static str, (Session, u32)> {
    let spec = find_stencil(stencil).unwrap_or_else(|| panic!("no built-in stencil {stencil}"));
    let mut out = BTreeMap::new();
    for master in spec.masters().iter().filter(|spec| spec.is_connector() && !diacraft_engine::schedule::follows_another(spec.id)) {
        let mut s = page_at(k);
        let r = drop_on(&mut s, master.id);
        if !r["master"].is_null() {
            let id = id_of(&r);
            out.insert(master.id, (s, id));
        }
    }
    out
}

/// The one-dimensional masters the stencil `stencil` holds, by id: the sweep's coverage, and the guard's idea of which stencils have one.
fn one_d_masters(stencil: &str) -> Vec<&'static str> {
    let spec = find_stencil(stencil).unwrap_or_else(|| panic!("no built-in stencil {stencil}"));
    spec.masters().iter().filter(|spec| spec.is_connector() && !diacraft_engine::schedule::follows_another(spec.id)).map(|spec| spec.id).collect()
}

/// **The first bug, one stencil.** A line dropped at 1:100 holds its text block in drawing units (`TxtWidth` 150 for a line 150 long); read from an `.odg` it held the master's numbers (1.5).
/// Every line master of the stencil, dropped at 1:100, 1:20, 1:8 and 1:2, has the same text block after a save as `.odg` and a read, and the same lengths in every other cell.
fn sweep(stencil: &str) {
    let lines = one_d_masters(stencil);
    assert!(!lines.is_empty(), "{stencil}: the sweep covers the stencil: {} one-dimensional masters", lines.len());
    let mut failed: Vec<String> = Vec::new();
    let (mut counted, mut refused) = (0, 0);
    for k in [100.0, 20.0, 8.0, 2.0, 0.05] {
        for (id, (mut s, shape)) in one_d_lengths(stencil, k) {
            // A one-dimensional group is refused by an `.odg` save in words, with nothing lost (`odg_limits`).
            if crate::odg_limits::LINE_GROUPS.contains(&id) {
                crate::odg_limits::assert_refused_without_loss(id, crate::odg_limits::LINE_GROUP);
                refused += 1;
                continue;
            }
            counted += 1;
            let before = lengths_of(doc(&s), shape);
            assert!(before.contains_key("TxtWidth"), "{id} at 1:{k}: the dropped line holds a text block");
            let dir = Dir::new();
            let t = reopened(&mut s, &dir, "line.odg");
            let after = lengths_of(doc(&t), first_shape(&t));
            let wrong: Vec<String> = before
                .iter()
                .filter(|(name, n)| after.get(*name).is_none_or(|m| !near(**n, *m)))
                .map(|(name, n)| format!("{name}: {n} before, {:?} after", after.get(name)))
                .collect();
            if !wrong.is_empty() {
                failed.push(format!(
                    "{id} at 1:{k}: {} lengths differ, e.g. {}",
                    wrong.len(),
                    wrong.iter().take(3).cloned().collect::<Vec<_>>().join("; ")
                ));
            }
        }
    }
    assert!(counted + refused > 0, "{stencil}: the sweep covers the stencil's lines: {counted} checked and {refused} refused");
    assert!(failed.is_empty(), "{stencil}: {} drops differ after a trip through an .odg:\n{}", failed.len(), failed.join("\n"));
}

/// One test for each shipped stencil that holds a one-dimensional master, so that nextest runs the sweep in parallel and each test stays well under the 120-second limit. The guard below holds
/// the list to the catalogue: a stencil that holds such a master without a line here fails, a stencil with none is not listed, and so does an id here that the catalogue no longer ships.
macro_rules! sweep_per_stencil {
    ($($test:ident => $stencil:literal),* $(,)?) => {
        $(
            #[test]
            fn $test() {
                sweep($stencil);
            }
        )*

        /// The stencils the sweep covers: today's shipped catalogue that holds a one-dimensional master, one line (and one test) each.
        const SWEPT_STENCILS: &[&str] = &[$($stencil),*];

        #[test]
        fn the_scale_follow_sweep_covers_every_shipped_stencil_with_a_one_dimensional_master() {
            let listed: BTreeSet<&str> = SWEPT_STENCILS.iter().copied().collect();
            let swept: BTreeSet<&str> = stencils()
                .iter()
                .filter(|s| s.masters().iter().any(|m| m.is_connector() && !diacraft_engine::schedule::follows_another(m.id)))
                .map(|s| s.id)
                .collect();
            let missing: Vec<&str> = swept.difference(&listed).copied().collect();
            assert!(missing.is_empty(), "stencils with one-dimensional masters and no scale_follow sweep test: {missing:?}; add each to sweep_per_stencil!");
            let stale: Vec<&str> = listed.difference(&swept).copied().collect();
            assert!(stale.is_empty(), "the scale_follow sweep names stencils with no one-dimensional master or that the catalogue does not ship: {stale:?}");
        }
    };
}

sweep_per_stencil! {
    sweep_arrows => "arrows",
    sweep_audit => "audit",
    sweep_basic => "basic",
    sweep_blocks => "blocks",
    sweep_blocks_perspective => "blocks-perspective",
    sweep_bpmn => "bpmn",
    sweep_brainstorming => "brainstorming",
    sweep_c4 => "c4",
    sweep_callouts => "callouts",
    sweep_cause_effect => "cause-effect",
    sweep_charting => "charting",
    sweep_chen => "chen",
    sweep_com_ole => "com-ole",
    sweep_computers => "computers",
    sweep_computers_3d => "computers-3d",
    sweep_conceptual_web_site => "conceptual-web-site",
    sweep_connectors => "connectors",
    sweep_crime_scene_indoor => "crime-scene-indoor",
    sweep_crime_scene_outdoor => "crime-scene-outdoor",
    sweep_crows_foot => "crows-foot",
    sweep_cubicles => "cubicles",
    sweep_cubicles_classic => "cubicles-classic",
    sweep_data_flow => "data-flow",
    sweep_detailed_network_3d => "detailed-network-3d",
    sweep_drill_down => "drill-down",
    sweep_ee_ic_components => "ee-ic-components",
    sweep_ee_maps_charts => "ee-maps-charts",
    sweep_ee_qualifying_symbols_classic => "ee-qualifying-symbols-classic",
    sweep_ee_telecom => "ee-telecom",
    sweep_ee_terminals_connectors => "ee-terminals-connectors",
    sweep_ee_transmission_paths_classic => "ee-transmission-paths-classic",
    sweep_electrical_telecom => "electrical-telecom",
    sweep_enterprise_application => "enterprise-application",
    sweep_entity_relationship => "entity-relationship",
    sweep_flowchart_misc => "flowchart-misc",
    sweep_gane_sarson => "gane-sarson",
    sweep_gantt => "gantt",
    sweep_garden_accessories => "garden-accessories",
    sweep_garden_accessories_classic => "garden-accessories-classic",
    sweep_graph_math => "graph-math",
    sweep_hvac_controls => "hvac-controls",
    sweep_hvac_controls_equipment => "hvac-controls-equipment",
    sweep_hvac_ductwork => "hvac-ductwork",
    sweep_hvac_equipment => "hvac-equipment",
    sweep_idef0 => "idef0",
    sweep_idef1x => "idef1x",
    sweep_irrigation => "irrigation",
    sweep_language_level => "language-level",
    sweep_ldap => "ldap",
    sweep_marketing => "marketing",
    sweep_me_fluid_power_equipment => "me-fluid-power-equipment",
    sweep_me_fluid_power_valve_assembly => "me-fluid-power-valve-assembly",
    sweep_me_fluid_power_valves => "me-fluid-power-valves",
    sweep_me_gdt => "me-gdt",
    sweep_me_springs_bearings => "me-springs-bearings",
    sweep_me_welding_symbols => "me-welding-symbols",
    sweep_memory_objects => "memory-objects",
    sweep_metro_shapes => "metro-shapes",
    sweep_network => "network",
    sweep_network_3d => "network-3d",
    sweep_network_locations_3d => "network-locations-3d",
    sweep_network_symbols_3d => "network-symbols-3d",
    sweep_object_relational => "object-relational",
    sweep_parking_roads => "parking-roads",
    sweep_parking_roads_classic => "parking-roads-classic",
    sweep_pe_equipment_general => "pe-equipment-general",
    sweep_pe_instruments => "pe-instruments",
    sweep_pe_pipelines => "pe-pipelines",
    sweep_pe_vessels => "pe-vessels",
    sweep_pert => "pert",
    sweep_pipes_1 => "pipes-1",
    sweep_pipes_2 => "pipes-2",
    sweep_planting => "planting",
    sweep_planting_classic => "planting-classic",
    sweep_plumbing => "plumbing",
    sweep_process_improvement => "process-improvement",
    sweep_process_steps => "process-steps",
    sweep_rack_equipment => "rack-equipment",
    sweep_rack_servers_3d => "rack-servers-3d",
    sweep_road_shapes => "road-shapes",
    sweep_sdl => "sdl",
    sweep_servers_3d => "servers-3d",
    sweep_shop_floor_storage => "shop-floor-storage",
    sweep_timeline => "timeline",
    sweep_tqm => "tqm",
    sweep_transportation_shapes => "transportation-shapes",
    sweep_uml_class => "uml-class",
    sweep_uml_communication => "uml-communication",
    sweep_uml_component => "uml-component",
    sweep_uml_database => "uml-database",
    sweep_uml_deployment => "uml-deployment",
    sweep_uml_sequence => "uml-sequence",
    sweep_uml_usecase => "uml-usecase",
    sweep_value_stream => "value-stream",
    sweep_valves_2 => "valves-2",
    sweep_video_surveillance => "video-surveillance",
    sweep_walls_doors_windows => "walls-doors-windows",
    sweep_walls_shell_structure => "walls-shell-structure",
    sweep_web_site_map => "web-site-map",
    sweep_wireframe_mobile_text_and_annotations => "wireframe-mobile-text-and-annotations",
    sweep_wireframe_web_text_and_annotations => "wireframe-web-text-and-annotations",
    sweep_work_flow_diagram => "work-flow-diagram",
    sweep_workflow_departments_3d => "workflow-departments-3d",
    sweep_workflow_objects_3d => "workflow-objects-3d",
    sweep_workflow_steps_3d => "workflow-steps-3d",
    // The Drawing Aids stencils with one-dimensional masters.
    sweep_annotations => "annotations",
    sweep_dimensioning_engineering => "dimensioning-engineering",
    sweep_drawing_tools => "drawing-tools",
    sweep_dimensioning_architectural => "dimensioning-architectural",
    // The Statistical Infographic Pie Slice, a one-dimensional wedge.
    sweep_statistical_infographic => "statistical-infographic",
    // The org chart stencils, whose reporting lines are one-dimensional.
    sweep_orgchart => "orgchart",
    sweep_orgchart_raised => "orgchart-raised",
    sweep_orgchart_round => "orgchart-round",
    sweep_orgchart_shaded => "orgchart-shaded",
    sweep_orgchart_side_bar => "orgchart-side-bar",
    sweep_orgchart_spacious => "orgchart-spacious",
    sweep_orgchart_split => "orgchart-split",
    sweep_orgchart_stack => "orgchart-stack",
    sweep_orgchart_tab => "orgchart-tab",
    sweep_orgchart_underline => "orgchart-underline",
}

/// What a cell of a shape of the first page is, by inheritance.
fn number(d: &Document, id: u32, cell: &str) -> f64 {
    let at = d.find_shape(Owner::Page(first_page(d)), id).unwrap_or_else(|| panic!("no shape {id}"));
    let found = Resolver::new(d).resolve(&SheetRef::Shape(at), &CellAddr::direct(cell)).unwrap_or_else(|| panic!("shape {id} has no {cell}"));
    match val_of(&found) {
        Some(Val::N(n)) => n,
        other => panic!("shape {id}: {cell} holds {other:?}"),
    }
}

/// The text block a line holds is the line's, not the master's, whatever the file: the cells of `network.link` after the second trip are the same as after the first, and a line stretched after the
/// reopen has a text block as long as it is.
#[test]
fn a_line_read_from_an_odg_has_its_text_block_worked_out_by_the_line_it_is() {
    let dir = Dir::new();
    let mut s = page_at(100.0);
    drop_on(&mut s, "network.link");
    let mut t = reopened(&mut s, &dir, "one.odg");
    let once = lengths_of(doc(&t), first_shape(&t));
    assert!(near(once["TxtWidth"], 150.0), "the text block is as long as the line (150 drawing units at 1:100): {}", once["TxtWidth"]);
    // A second trip changes nothing.
    let mut u = reopened(&mut t, &dir, "two.odg");
    let twice = lengths_of(doc(&u), first_shape(&u));
    assert_eq!(twice.keys().collect::<Vec<_>>(), once.keys().collect::<Vec<_>>(), "the same cells");
    assert!(twice.iter().all(|(name, n)| near(*n, once[name])), "the same lengths after a second trip: {twice:?} against {once:?}");
    // A stretch of the reread line works its text block out again: twice as long, so is the block.
    let line = first_shape(&u);
    let page = first_page(doc(&u));
    let end = number(doc(&u), line, "BeginX") + 2.0 * once["Width"];
    run(&mut u, "sheet.set_cell", json!({"id": line, "page": page, "cell": "EndX", "formula": format!("{end}")}));
    let stretched = lengths_of(doc(&u), line);
    assert!(near(stretched["Width"], 2.0 * once["Width"]), "the line is twice as long: {}", stretched["Width"]);
    assert!(near(stretched["TxtWidth"], 2.0 * once["Width"]), "and so is its text block: {}", stretched["TxtWidth"]);
}

// ---- 2. BPMN's Pool at every scale ---------------------------------------------------------------------------------------------------------

/// The scales a pool is dropped on, as drawing inches to a paper inch: within the range of eight (1:1, 1:2, 1:4, 1:6, 1:7, 1:8 and a hair over it, and the enlargements 2:1 and 8:1) and beyond it
/// (1:16, 1:100, 20:1, the least and the greatest a page may have).
const POOL_SCALES: [f64; 14] = [1.0, 2.0, 4.0, 6.0, 7.0, 8.0, 16.0, 100.0, 90_000.0, 0.5, 0.125, 0.05, 0.001, 8.000_000_004];

/// **The second bug.** The Pool is a structure made by code, and its size is the range of eight's: the master's size in drawing units within the range (an eighth of it on paper at 1:8), and
/// its size in inches of paper beyond it (7.2677 by 1.25: M5; the name strip is inside it). A page at 1:6, 1:7 or 1:8 refused it with "`height` must be at least 0.4 inch", the least of a lane held to a drawing size in the page's units.
#[test]
fn bpmn_pool_is_dropped_at_every_scale_at_the_size_the_range_of_eight_gives() {
    for k in POOL_SCALES {
        let mut s = page_at(k);
        let dropped = run(&mut s, "shape.drop", json!({"master": "bpmn.pool", "stencil": "bpmn", "page": 1, "x": 5.5, "y": 4.25}));
        let within = (0.125..=8.0 + 1e-8).contains(&k);
        let pool = (7.2677, 1.25);
        let (width, height) = if within { (pool.0 / k, pool.1 / k) } else { pool };
        let reported = (dropped["width"].as_f64().unwrap_or(f64::NAN), dropped["height"].as_f64().unwrap_or(f64::NAN));
        assert!(near(reported.0, width) && near(reported.1, height), "at 1:{k} the pool is {width} by {height} inches on paper: {dropped}");
        let found = run(&mut s, "swimlane.info", json!({}));
        let rect: Vec<f64> = found["structures"][0]["rect"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
        assert!(
            near(rect[2] - rect[0], width) && near(rect[3] - rect[1], height),
            "at 1:{k} the structure is {width} by {height} paper inches: {rect:?}"
        );
        assert_eq!(found["structures"][0]["lanes"].as_array().map(Vec::len), Some(1), "at 1:{k} one lane");
        assert_eq!(check_session(&s), Ok(()), "at 1:{k}");
    }
}

/// **The same bug in another master.** Every master of every built-in stencil is dropped at the scales round the edge of the range of eight, 1:6, 1:7, 1:8, a hair over 1:8 (the edge counts a
/// little over) and 8:1: none is refused, and the drawing is a valid one. (Only the Pool was, at the first three: the others take the drawing size of the master with no
/// least held to it.)
#[test]
fn every_master_is_dropped_at_the_scales_round_the_edge_of_the_range() {
    let mut failed: Vec<String> = Vec::new();
    for k in [6.0, 7.0, 8.0, 8.000_000_004, 0.125] {
        // A Separator on a bare page is refused.
        // A report master places no shape of its own but a report's table.
        for spec in all_masters().filter(|spec| {
            !spec.id.starts_with("xfunc.separator")
                && spec.report().is_none()
                && spec.built().is_none()
                && !spec.is_pattern_only()
                && !diacraft_engine::schedule::follows_another(spec.id)
        }) {
            let mut s = page_at(k);
            match s.execute("shape.drop", &json!({"master": spec.id, "page": 1, "x": 5.3, "y": 4.1})) {
                Err(e) => failed.push(format!("{} at 1:{k}: {e}", spec.id)),
                Ok(_) => {
                    if let Err(e) = check_session(&s) {
                        failed.push(format!("{} at 1:{k}: {e}", spec.id));
                    }
                }
            }
        }
    }
    assert!(failed.is_empty(), "{} drops failed:\n{}", failed.len(), failed.join("\n"));
}

/// A pool dropped at 1:8 is a pool: a lane can be added to it and it survives a trip through each file type, as it does at 1:1.
#[test]
fn a_pool_dropped_at_the_edge_of_the_range_is_worked_on_as_any_other() {
    for file in ["pool.diacraft", "pool.vsdx", "pool.odg"] {
        let dir = Dir::new();
        let mut s = page_at(8.0);
        run(&mut s, "shape.drop", json!({"master": "bpmn.pool", "stencil": "bpmn", "page": 1, "x": 5.5, "y": 4.25}));
        run(&mut s, "swimlane.insert", json!({"page": 1}));
        let found = run(&mut s, "swimlane.info", json!({}));
        assert_eq!(found["structures"][0]["lanes"].as_array().map(Vec::len), Some(2), "{file}: two lanes");
        let mut t = reopened(&mut s, &dir, file);
        let after = run(&mut t, "swimlane.info", json!({}));
        assert_eq!(after["structures"][0]["lanes"].as_array().map(Vec::len), Some(2), "{file}: two lanes after the reopen");
        assert_eq!(check_session(&t), Ok(()), "{file}");
    }
}

// ---- 3. the formulas of a group instance read from an `.odg` -------------------------------------------------------------------------------------

/// Sets a row of shape data on the shape `id`.
fn set_data(s: &mut Session, id: u32, row: &str, value: Value) {
    run(s, "shapedata.set", json!({ "id": id, "row": row, "value": value }));
}

/// A drop of `master` at 1:100 with the shape data `data` set, saved as `.odg` and read again: the original session, its shape, the reread session and its shape.
fn trip_group(master: &str, data: &[(&str, Value)]) -> (Session, u32, Session, u32, Dir) {
    let dir = Dir::new();
    let mut s = page_at(100.0);
    let id = id_of(&drop_on(&mut s, master));
    for (row, value) in data {
        set_data(&mut s, id, row, value.clone());
    }
    let t = reopened(&mut s, &dir, "group.odg");
    let read = first_shape(&t);
    (s, id, t, read, dir)
}

/// Whether the key of a snapshot is a member's (`m0.Width`), and not the group's own.
fn is_member_key(key: &str) -> bool {
    key.strip_prefix('m').and_then(|rest| rest.chars().next()).is_some_and(|c| c.is_ascii_digit())
}

/// The part of a snapshot whose key `keep` holds for.
fn only(snap: &BTreeMap<String, Val>, keep: impl Fn(&str) -> bool) -> BTreeMap<String, Val> {
    snap.iter().filter(|(key, _)| keep(key)).map(|(key, v)| (key.clone(), v.clone())).collect()
}

/// Asserts that the cells of `keep` that the drawing `a` holds are the drawing `b`'s too, in words that say which.
#[track_caller]
fn assert_same(what: &str, a: &BTreeMap<String, Val>, b: &BTreeMap<String, Val>, keep: impl Fn(&str) -> bool) {
    let (a, b) = (only(a, &keep), only(b, &keep));
    assert!(!a.is_empty(), "{what}: there are cells to compare");
    let bad = differences(&a, &b);
    assert!(bad.is_empty(), "{what}: {} of {} cells differ, e.g. {}", bad.len(), a.len(), bad.iter().take(4).cloned().collect::<Vec<_>>().join("; "));
}

/// **The third bug, BPMN.** A task dropped at 1:100 with its markers set, saved as `.odg` and read again: every cell is what it was; after a resize, the body's geometry (its corner a tenth of an
/// inch on paper: `0.1*IF(Sheet.5!DropOnPageScale>0,...)`, 10 drawing units, which read the factor of the page's shape 5 and came out 0.1) and every marker's `NoShow` are what they were; and a marker
/// set or cleared afterwards shows or hides as it does in the drawing that was never saved (`Sheet.5!Prop.BpmnLoopType` named the page's shape 5). (The frames of the members after a resize are
/// section 4's.)
#[test]
fn a_bpmn_task_read_from_an_odg_keeps_its_lengths_and_its_markers_by_the_group_it_is_in() {
    let data = [("BpmnTaskType", json!("Service")), ("BpmnLoopType", json!("Standard")), ("BpmnIsForCompensation", json!(true))];
    let (mut s, id, mut t, read, _dir) = trip_group("bpmn.task", &data);
    let (a, b) = (snap_of(doc(&s), id), snap_of(doc(&t), read));
    assert!(a.len() > 100, "a task has many cells: {}", a.len());
    assert_same("the task after the reopen", &a, &b, |_| true);
    // A resize works every formula out again.
    assert!(resize_wider(&mut s, id, 100.0) && resize_wider(&mut t, read, 100.0), "the task is resized");
    let (a, b) = (snap_of(doc(&s), id), snap_of(doc(&t), read));
    assert_same("the body after a resize", &a, &b, |key| key.starts_with("m0."));
    assert_same("the group after a resize", &a, &b, |key| !is_member_key(key));
    assert_same("the markers after a resize", &a, &b, |key| key.ends_with(".NoShow"));
    assert!(
        matches!(b.get("m0.GeometrySome(0)#0.X"), Some(Val::N(n)) if near(*n, 10.0)),
        "the corner is 10 drawing units: {:?}",
        b.get("m0.GeometrySome(0)#0.X")
    );
    // Markers set or cleared after the reopen follow the group's data, as in the drawing that was never saved.
    let mut shown: Vec<BTreeMap<String, Val>> = vec![only(&b, |key| key.ends_with(".NoShow"))];
    for (row, value) in [
        ("BpmnLoopType", json!("None")),
        ("BpmnTaskType", json!("None")),
        ("BpmnIsForCompensation", json!(false)),
        ("BpmnLoopType", json!("Parallel MultiInstance")),
        ("BpmnTaskType", json!("User")),
        ("BpmnIsForCompensation", json!(true)),
    ] {
        set_data(&mut s, id, row, value.clone());
        set_data(&mut t, read, row, value);
        let (a, b) = (snap_of(doc(&s), id), snap_of(doc(&t), read));
        assert_same(&format!("the markers with {row} set"), &a, &b, |key| key.ends_with(".NoShow"));
        assert_same(&format!("the body with {row} set"), &a, &b, |key| key.starts_with("m0."));
        shown.push(only(&b, |key| key.ends_with(".NoShow")));
    }
    assert!(
        shown.windows(2).filter(|pair| pair[0] != pair[1]).count() >= 5,
        "the markers show and hide as the shape data is set: they are not frozen"
    );
    assert_eq!(check_session(&t), Ok(()));
}

/// The `Style` of the first `Character` row of each member of a group: the name of a class is italic when it is abstract.
fn name_styles(d: &Document, id: u32) -> Vec<Option<f64>> {
    let at = d.find_shape(Owner::Page(first_page(d)), id).unwrap();
    let res = Resolver::new(d);
    res.effective_members(&at)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|m| match m {
            Member::Local(child) => Some(child),
            _ => None,
        })
        .map(|child| {
            let addr = CellAddr::in_row("Character", None, RowKey::Ix(0), "Style");
            res.resolve(&SheetRef::Shape(child), &addr).as_ref().and_then(val_of).and_then(|v| if let Val::N(n) = v { Some(n) } else { None })
        })
        .collect()
}

/// **The third bug, UML.** A class dropped at 1:100 and read again from an `.odg`: every cell is what it was, also after a resize, and its name is italic when `Abstract` is set after the
/// reopen (`IF(Sheet.5!Prop.Abstract,3,1)` in the name's `Character` row named the page's shape 5, and the name was never italic).
#[test]
fn a_uml_class_read_from_an_odg_keeps_its_lengths_and_its_abstract_name_by_the_group_it_is_in() {
    let (mut s, id, mut t, read, _dir) = trip_group("legacy.uml-class.class", &[]);
    assert_same("the class after the reopen", &snap_of(doc(&s), id), &snap_of(doc(&t), read), |_| true);
    assert!(resize_wider(&mut s, id, 100.0) && resize_wider(&mut t, read, 100.0), "the class is resized");
    assert_same("the class after a resize", &snap_of(doc(&s), id), &snap_of(doc(&t), read), |_| true);
    let plain = name_styles(doc(&t), read);
    set_data(&mut s, id, "Abstract", json!(true));
    set_data(&mut t, read, "Abstract", json!(true));
    let (italic_before, italic_after) = (name_styles(doc(&s), id), name_styles(doc(&t), read));
    assert_ne!(italic_before, plain, "an abstract class's name changes its style in the drawing that was never saved");
    assert_eq!(italic_after, italic_before, "and in the drawing that was read from an .odg");
    set_data(&mut t, read, "Abstract", json!(false));
    assert_eq!(name_styles(doc(&t), read), plain, "a class that is no longer abstract is as it was");
}

/// **The style cells of a member that follow the group's shape data.** A BPMN event's ring is dashed when the event is non-interrupting (`LinePattern` is `IF(STRSAME(Sheet.5!Prop.BpmnEventType,
/// "Intermediate (Non-Interrupting)"),2,1)` in the member), and the fill of a filled marker is its own line colour (`LineColor`). A style cell holds the value the file's attribute says
/// and the formula beside it, which named the page's shape 5 when it was read again, and the ring never turned dashed.
#[test]
fn a_bpmn_event_read_from_an_odg_follows_its_shape_data_in_the_pattern_of_its_ring() {
    let (mut s, id, mut t, read, _dir) = trip_group("bpmn.intermediate-event", &[]);
    assert_same("the event after the reopen", &snap_of(doc(&s), id), &snap_of(doc(&t), read), |_| true);
    let patterns = |snap: &BTreeMap<String, Val>| only(snap, |key| key.ends_with(".LinePattern"));
    let plain = patterns(&snap_of(doc(&t), read));
    assert!(!plain.is_empty(), "a member of the event holds a pattern");
    for event in ["Intermediate (Non-Interrupting)", "Intermediate (Throwing)", "Intermediate"] {
        set_data(&mut s, id, "BpmnEventType", json!(event));
        set_data(&mut t, read, "BpmnEventType", json!(event));
        let (a, b) = (snap_of(doc(&s), id), snap_of(doc(&t), read));
        assert_same(&format!("the pattern of the ring of {event}"), &a, &b, |key| key.ends_with(".LinePattern"));
        if event == "Intermediate (Non-Interrupting)" {
            assert_ne!(patterns(&b), plain, "the ring of a non-interrupting event is dashed in the drawing that was read from an .odg");
        }
    }
    assert_eq!(check_session(&t), Ok(()));
}

/// The `ID`s that the formula `source` names by `Sheet.<id>!`.
fn named_ids(source: &str) -> Vec<u32> {
    let lower = source.to_ascii_lowercase();
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(at) = lower[from..].find("sheet.") {
        let digits_at = from + at + "sheet.".len();
        let digits: String = lower[digits_at..].chars().take_while(char::is_ascii_digit).collect();
        if !digits.is_empty() && lower[digits_at + digits.len()..].starts_with('!') {
            out.extend(digits.parse::<u32>());
        }
        from = digits_at;
    }
    out
}

/// Every formula a shape of the tree holds in a cell of its own, with where it is, and the `ID` of each shape of the tree.
fn formulas_of(shape: &diacraft_doc::Shape, ids: &mut Vec<u32>, out: &mut Vec<(u32, String, String)>) {
    ids.push(shape.id);
    let mut note = |place: String, cell: &diacraft_doc::Cell| {
        if let diacraft_doc::FormulaSlot::Local(f) = &cell.formula {
            out.push((shape.id, place, f.source.to_string()));
        }
    };
    for (name, cell) in shape.sheet.cells.iter() {
        note(name.as_str().to_owned(), cell);
    }
    for section in shape.sheet.sections.iter() {
        for (name, cell) in section.cells.iter() {
            note(format!("{}{:?}.{}", section.name.as_str(), section.ix, name.as_str()), cell);
        }
        for (r, row) in section.rows.iter().enumerate() {
            for (name, cell) in row.cells.iter() {
                note(format!("{}{:?}#{r}.{}", section.name.as_str(), section.ix, name.as_str()), cell);
            }
        }
    }
    for child in shape.children.iter() {
        formulas_of(child, ids, out);
    }
}

/// A group master of two members, the first of which says a point of its outline by the width of the second (`Sheet.7!Width`), and a page that holds an instance with the first member only: the second
/// was taken out of the instance, so nothing of the instance stands for the shape the formula names.
fn lacking_member_drawing() -> Vec<u8> {
    let frame = |pin_x: &str, w: &str| {
        format!(
            r#"<Cell N="PinX" V="{pin_x}"/><Cell N="PinY" V="0.5"/><Cell N="Width" V="{w}"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="0.5"/><Cell N="LocPinY" V="0.5"/>"#
        )
    };
    let outline = |x: &str| {
        format!(
            r#"<Section N="Geometry" IX="0"><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="2"><Cell N="X" V="1" {x}/><Cell N="Y" V="0"/></Row></Section>"#
        )
    };
    let master_shapes = format!(
        r#"<Shape ID="5" Type="Group"><Cell N="PinX" V="1"/><Cell N="PinY" V="0.5"/><Cell N="Width" V="2"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="1"/><Cell N="LocPinY" V="0.5"/><Shapes><Shape ID="6" Type="Shape">{}{}</Shape><Shape ID="7" Type="Shape">{}</Shape></Shapes></Shape>"#,
        frame("0.5", "1"),
        outline(r#"F="Sheet.7!Width*0.5""#),
        frame("1.5", "1"),
    );
    let page_shapes = r#"<Shape ID="1" Type="Group" Master="1"><Cell N="PinX" V="3"/><Cell N="PinY" V="3"/><Shapes><Shape ID="2" Type="Shape" MasterShape="6"/></Shapes></Shape>"#;
    let sheet = r#"<Cell N="PageWidth" V="11"/><Cell N="PageHeight" V="8.5"/><Cell N="PageScale" V="1"/><Cell N="DrawingScale" V="1"/>"#;
    VsdxBuilder::new()
        .master(MasterSpec::new(1, "Group").shapes(&master_shapes))
        .page(PageSpec::new(1, "Page-1").sheet(sheet).shapes(page_shapes))
        .build()
}

/// **A formula that names a shape nothing of the instance stands for** is the constant of its value in the copy, and no formula of the file is left naming the master's number for it.
/// The instance was opened from a VSDX file, saved as `.odg` and read again: the member's outline has the value the formula gave, no other shape of the page is named, and the drawing is valid.
#[test]
fn a_master_formula_that_names_a_shape_the_instance_lacks_is_the_constant_of_its_value() {
    let dir = Dir::new();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": dir.write("lacking.vsdx", &lacking_member_drawing())}));
    let mut t = reopened(&mut s, &dir, "lacking.odg");
    assert_eq!(check_session(&t), Ok(()));
    let top = doc(&t).pages.get(0).unwrap().shapes.get(0).unwrap();
    let (mut ids, mut formulas) = (Vec::new(), Vec::new());
    formulas_of(top, &mut ids, &mut formulas);
    assert!(
        formulas.iter().all(|(_, _, f)| !named_ids(f).contains(&7)),
        "no formula names the master's shape 7, which the page's shape 7 would be: {formulas:?}"
    );
    // The member kept the value the formula gave in the drawing that was saved.
    let member = top.children.get(0).unwrap().id;
    let at = doc(&t).find_shape(Owner::Page(first_page(doc(&t))), member).unwrap();
    let res = Resolver::new(doc(&t));
    let rows = res.effective_rows(&SheetRef::Shape(at), &diacraft_doc::SectionKey::new("Geometry", Some(0))).unwrap();
    let x = rows.get(1).and_then(|row| row.cells.iter().find(|(n, _)| n.as_str() == "X")).and_then(|(_, found)| val_of(found));
    assert!(matches!(x, Some(Val::N(n)) if near(n, 1.0)), "the outline's second point keeps the value the master gave it: {x:?}");
    let _ = &mut t;
}

/// **Every group master of the catalogue.** Dropped at 1:100, saved as `.odg` and read again, each group holds every cell it held, and **each formula that a member holds in a cell of its own names
/// the group or a member of it by the `ID` it has in the page** (a formula the copy took from the master said `Sheet.5` for the master's group, the page's shape 5 when it was read again).
#[test]
fn every_group_master_read_from_an_odg_names_its_own_group_in_the_formulas_it_holds() {
    let mut groups = 0;
    let mut failed: Vec<String> = Vec::new();
    for spec in all_masters().filter(|spec| spec.is_group() && !diacraft_engine::schedule::follows_another(spec.id)) {
        let dir = Dir::new();
        let mut s = page_at(100.0);
        let r = drop_on(&mut s, spec.id);
        if r["master"].is_null() {
            continue;
        }
        groups += 1;
        let id = id_of(&r);
        let page = first_page(doc(&s));
        crate::embellishments::upright_odg_group(&mut s, page, id, spec.id);
        let t = reopened(&mut s, &dir, "sweep.odg");
        let read = first_shape(&t);
        let bad = differences(&snap_of(doc(&s), id), &snap_of(doc(&t), read));
        if !bad.is_empty() {
            failed.push(format!(
                "{} after the reopen: {} cells differ, e.g. {}",
                spec.id,
                bad.len(),
                bad.iter().take(3).cloned().collect::<Vec<_>>().join("; ")
            ));
        }
        let top = doc(&t).pages.get(0).unwrap().shapes.get(0).unwrap();
        let (mut ids, mut formulas) = (Vec::new(), Vec::new());
        formulas_of(top, &mut ids, &mut formulas);
        let stray: Vec<String> = formulas
            .iter()
            // The ties of a list to its items name shapes of the page by design (a classifier's three).
            .filter(|(_, place, _)| place != "Relationships")
            .filter(|(_, _, f)| named_ids(f).iter().any(|named| !ids.contains(named)))
            .map(|(shape, place, f)| format!("shape {shape} {place}: {f}"))
            .collect();
        if !stray.is_empty() {
            failed.push(format!(
                "{} holds {} formulas that name a shape outside the group (its shapes are {ids:?}), e.g. {}",
                spec.id,
                stray.len(),
                stray.iter().take(2).cloned().collect::<Vec<_>>().join("; ")
            ));
        }
    }
    assert!(groups >= 20, "the sweep covers the group masters: {groups}");
    assert!(failed.is_empty(), "{} group masters differ:\n{}", failed.len(), failed.join("\n"));
}

// ---- 4. the frames of a group instance's members after a resize -----------------------------------------------------------------------

/// The cells of a member's frame.
const MEMBER_FRAME: [&str; 6] = ["PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY"];

/// One cell of a member's frame: where it is (`m1.Width`), the formula it resolves to and its value.
#[derive(Clone, Debug)]
struct FrameCell {
    key: String,
    formula: Option<String>,
    value: Option<f64>,
}

/// `source` with each `Sheet.<id>!` written as what `label` calls the shape the `ID` stands for: the formula of a master and the formula of a copy are then the same text when they name the same
/// shapes of the instance.
fn relabelled(source: &str, label: impl Fn(u32) -> String) -> String {
    let lower = source.to_ascii_lowercase();
    let (mut out, mut from) = (String::new(), 0);
    while let Some(at) = lower[from..].find("sheet.") {
        let digits_at = from + at + "sheet.".len();
        let digits: String = lower[digits_at..].chars().take_while(char::is_ascii_digit).collect();
        out.push_str(&source[from..digits_at]);
        if !digits.is_empty() && lower[digits_at + digits.len()..].starts_with('!') {
            out.push_str(&digits.parse::<u32>().map_or_else(|_| digits.clone(), &label));
        } else {
            out.push_str(&digits);
        }
        from = digits_at + digits.len();
    }
    out.push_str(&source[from..]);
    out
}

/// The frame of each member of the instance `id`, through its master: the formula each cell resolves to, with the shapes it names written by their place in the instance (`Sheet.G!` for the
/// group, `Sheet.M2!` for its third member), and the value.
fn member_frames(d: &Document, id: u32) -> Vec<FrameCell> {
    let at = d.find_shape(Owner::Page(first_page(d)), id).unwrap_or_else(|| panic!("no shape {id}"));
    let res = Resolver::new(d);
    let members: Vec<ShapeRef> = res
        .effective_members(&at)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|m| if let Member::Local(child) = m { Some(child) } else { None })
        .collect();
    let ids: Vec<u32> = members.iter().filter_map(|m| res.shape(m).map(|s| s.id)).collect();
    let label = |named: u32| {
        if named == id { "G".to_owned() } else { ids.iter().position(|m| *m == named).map_or_else(|| format!("{named}?"), |k| format!("M{k}")) }
    };
    let mut out = Vec::new();
    for (i, member) in members.iter().enumerate() {
        for name in MEMBER_FRAME {
            let found = res.resolve(&SheetRef::Shape(member.clone()), &CellAddr::direct(name));
            let formula = found.as_ref().and_then(|f| {
                let text = f.formula.cell?.formula.text()?;
                // A formula found on the master names the master's shapes: each is read as the instance's.
                Some(match &f.rebind {
                    Some(rebind) => {
                        relabelled(text, |n| res.rebind(rebind, n).and_then(|r| res.shape(&r)).map_or_else(|| format!("{n}?"), |s| label(s.id)))
                    }
                    None => relabelled(text, label),
                })
            });
            let value = found.as_ref().and_then(|f| f.value.cell?.value.as_ref()?.number());
            out.push(FrameCell { key: format!("m{i}.{name}"), formula, value });
        }
    }
    out
}

/// The instance `id` made twice as wide, its lower-left corner where it was (`shape.resize`).
fn twice_as_wide(s: &mut Session, id: u32) {
    let page = first_page(doc(s));
    let f = diacraft_engine::draw::shape_frame(doc(s), page, id).unwrap();
    run(s, "shape.resize", json!({"id": id, "page": page, "x": f.x, "y": f.y, "width": f.width * 2.0, "height": f.height}));
}

/// The cell `key` of a list of frames, or a panic that says it is not there.
fn cell_of<'a>(frames: &'a [FrameCell], key: &str) -> &'a FrameCell {
    frames.iter().find(|c| c.key == key).unwrap_or_else(|| panic!("no {key} in {frames:?}"))
}

/// The cells whose values differ between `a` and `b`, in words with both formulas.
fn frames_differ(a: &[FrameCell], b: &[FrameCell]) -> Vec<String> {
    if a.len() != b.len() {
        return vec![format!("{} cells against {}", a.len(), b.len())];
    }
    a.iter()
        .zip(b)
        .filter(|(x, y)| x.key != y.key || !matches!((x.value, y.value), (Some(p), Some(q)) if near(p, q)))
        .map(|(x, y)| format!("{}: {:?} ({:?}) against {:?} ({:?})", x.key, x.value, x.formula, y.value, y.formula))
        .collect()
}

/// **The case the limit named**. A BPMN task's type marker is 0.2 inch square, 0.07 inch in from the top left corner, by
/// formulas of its master (`GUARD(0.2*IF(Sheet.5!DropOnPageScale>0,...))`, `GUARD(Sheet.5!Height-0.17*...)`), and its name's block is 0.1 inch narrower than the task. Dropped in a new drawing and made
/// twice as wide, the marker keeps its size and place and the name's block follows the width. Saved as `.odg`, read again and made twice as wide by the same resize, the drawing read from the file
/// stretched the marker to 0.4 inch, as a plain shape is stretched, since a member's frame was a value in the file; a `.diacraft` file kept the formulas. Now the frame of every member comes back
/// from an `.odg` with the formulas of its master, each naming the shapes of the instance, and the two drawings are the same after the resize.
#[test]
fn a_bpmn_task_read_from_an_odg_keeps_its_markers_size_when_it_is_made_twice_as_wide() {
    let dir = Dir::new();
    let task = || {
        let mut s = page_at(1.0);
        let id = id_of(&drop_on(&mut s, "bpmn.task"));
        (s, id)
    };
    // The drawing never saved, and two drops the same, one saved as `.odg` and one as `.diacraft`, each read again.
    let (mut s, id) = task();
    let before = member_frames(doc(&s), id);
    // The type marker is the fifth member, after the four borders; the name's block is the last, the eleventh.
    let marker = cell_of(&before, "m4.Width");
    assert!(marker.value.is_some_and(|w| near(w, 0.2)), "the marker is 0.2 inch wide: {marker:?}");
    let mut from_odg = reopened(&mut task().0, &dir, "task.odg");
    let mut from_diacraft = reopened(&mut task().0, &dir, "task.diacraft");
    let (odg_id, diacraft_id) = (first_shape(&from_odg), first_shape(&from_diacraft));
    let read = member_frames(doc(&from_odg), odg_id);
    assert!(frames_differ(&before, &read).is_empty(), "the frames read from the .odg: {:#?}", frames_differ(&before, &read));
    twice_as_wide(&mut s, id);
    twice_as_wide(&mut from_odg, odg_id);
    twice_as_wide(&mut from_diacraft, diacraft_id);
    let (never, odg, native) = (member_frames(doc(&s), id), member_frames(doc(&from_odg), odg_id), member_frames(doc(&from_diacraft), diacraft_id));
    // The drawing never saved: the marker keeps its size and its place from the top left corner, and the name's block is the new width less 0.1 inch (a task is 1 by 0.75 inch, M5).
    for (key, want) in
        [("m4.Width", 0.2), ("m4.Height", 0.2), ("m4.PinX", 0.17), ("m4.PinY", 0.75 - 0.17), ("m10.Width", 2.0 - 0.1), ("m0.Width", 2.0)]
    {
        let got = cell_of(&never, key);
        assert!(got.value.is_some_and(|v| near(v, want)), "never saved, after the resize: {key} is {want}: {got:?}");
    }
    assert!(frames_differ(&never, &native).is_empty(), "read from a .diacraft file and resized: {:#?}", frames_differ(&never, &native));
    assert!(
        frames_differ(&never, &odg).is_empty(),
        "read from an .odg and resized, against the drawing never saved: {:#?}",
        frames_differ(&never, &odg)
    );
    // The formulas are the master's, naming the shapes of the instance.
    for key in ["m4.Width", "m4.PinY", "m10.Width"] {
        let (a, b) = (cell_of(&never, key), cell_of(&odg, key));
        assert_eq!(a.formula, b.formula, "{key}: the formula of the drawing never saved and of the one read from the .odg");
    }
    assert_eq!(check_session(&from_odg), Ok(()));
}

/// The `ID` of the member at `k` of the instance `id`.
fn member_id(d: &Document, id: u32, k: usize) -> u32 {
    let at = d.find_shape(Owner::Page(first_page(d)), id).unwrap();
    d.shape(&at).and_then(|g| g.children.get(k)).map(|m| m.id).unwrap_or_else(|| panic!("no member {k} of {id}"))
}

/// **A UML class read from an `.odg` grows with its compartments, and they stay inside it**. A class is as tall as its compartments
/// by a formula of its master, and a compartment as tall as its text needs. The class's own formulas ride in its entry of DiaCraft's document file and the compartments keep theirs,
/// so given six lines of attributes after the reopen the compartment and the class grow as they do in the drawing never saved. (Before, the file held the compartments' frames as values and the
/// class held its size, so both stayed.)
#[test]
fn a_uml_class_read_from_an_odg_grows_with_its_compartments_and_they_stay_inside_it_when_a_text_grows() {
    let dir = Dir::new();
    let class = || {
        let mut s = page_at(1.0);
        let id = id_of(&drop_on(&mut s, "legacy.uml-class.class"));
        (s, id)
    };
    let (mut s, id) = class();
    let mut t = reopened(&mut class().0, &dir, "class.odg");
    let read = first_shape(&t);
    let before = member_frames(doc(&t), read);
    let lines = "+ one : int\n+ two : int\n+ three : int\n+ four : int\n+ five : int\n+ six : int";
    for (session, group) in [(&mut s, id), (&mut t, read)] {
        let member = member_id(doc(session), group, 1);
        let page = first_page(doc(session));
        run(session, "shape.set_text", json!({"page": page, "id": member, "text": lines}));
    }
    let (never, odg) = (member_frames(doc(&s), id), member_frames(doc(&t), read));
    let grew = cell_of(&never, "m1.Height");
    assert!(grew.value.is_some_and(|h| h > 0.6), "never saved: six lines make the compartment taller than its least: {grew:?}");
    assert!(!frames_differ(&before, &odg).is_empty(), "read from an .odg: the compartment grew with its text");
    assert!(frames_differ(&never, &odg).is_empty(), "read from an .odg: as the drawing never saved: {:#?}", frames_differ(&never, &odg));
    let page = first_page(doc(&t));
    let group = diacraft_engine::draw::shape_frame(doc(&t), page, read).unwrap();
    for k in 0..3 {
        let m = diacraft_engine::draw::shape_frame(doc(&t), page, member_id(doc(&t), read, k)).unwrap();
        let (bottom, top) = (m.pin_y - m.height / 2.0, m.pin_y + m.height / 2.0);
        assert!(bottom >= -1e-9 && top <= group.height + 1e-9, "member {k} stands inside the class: {m:?} in {group:?}");
    }
}

/// **Every group master of the catalogue**, dropped in a new drawing, saved as `.odg`, read again and made twice as wide: each member's frame is what the same resize gives in the drawing that was
/// never saved (a member whose frame follows the group by a share was right before; one with a fixed length, a marker, a tag, a ring inside a ring or a compartment's least height, was stretched).
#[test]
fn every_group_master_read_from_an_odg_and_made_twice_as_wide_has_the_member_frames_of_the_drawing_never_saved() {
    let mut groups = 0;
    let mut failed: Vec<String> = Vec::new();
    for spec in all_masters().filter(|spec| spec.is_group() && !diacraft_engine::schedule::follows_another(spec.id)) {
        let dir = Dir::new();
        let mut s = page_at(1.0);
        let r = drop_on(&mut s, spec.id);
        if r["master"].is_null() {
            continue;
        }
        let id = id_of(&r);
        let mut saved = page_at(1.0);
        let saved_id = id_of(&drop_on(&mut saved, spec.id));
        let page = first_page(doc(&s));
        crate::embellishments::upright_odg_group(&mut s, page, id, spec.id);
        let saved_page = first_page(doc(&saved));
        crate::embellishments::upright_odg_group(&mut saved, saved_page, saved_id, spec.id);
        let mut t = reopened(&mut saved, &dir, "sweep.odg");
        let read = first_shape(&t);
        let page = first_page(doc(&s));
        let f = diacraft_engine::draw::shape_frame(doc(&s), page, id).unwrap();
        let params = json!({"id": id, "page": page, "x": f.x, "y": f.y, "width": f.width * 2.0, "height": f.height});
        let mut t_params = params.clone();
        t_params["id"] = json!(read);
        t_params["page"] = json!(first_page(doc(&t)));
        match (s.execute("shape.resize", &params), t.execute("shape.resize", &t_params)) {
            (Ok(_), Ok(_)) => {}
            (Err(_), Err(_)) => continue,
            (a, b) => {
                failed.push(format!(
                    "{}: the resize of the drawing never saved {:?}, of the one read from the .odg {:?}",
                    spec.id,
                    a.is_ok(),
                    b.is_ok()
                ));
                continue;
            }
        }
        groups += 1;
        let bad = frames_differ(&member_frames(doc(&s), id), &member_frames(doc(&t), read));
        if !bad.is_empty() {
            failed.push(format!("{}: {} cells differ, e.g. {}", spec.id, bad.len(), bad.iter().take(3).cloned().collect::<Vec<_>>().join("; ")));
        }
    }
    assert!(groups >= 20, "the sweep covers the group masters: {groups}");
    assert!(failed.is_empty(), "{} group masters differ:\n{}", failed.len(), failed.join("\n"));
}

/// **A guarded drop-scale dimension is no member dependence.** The Silt Chain's group height is
/// `GUARD(17.5*IF(DropOnPageScale>0,DropOnPageScale,1))`, a fixed length on the page's drop scale alone, and its terminals'
/// frames are formulas of the group. Read from an `.odg`, the group's size was taken for its members' sum, so the terminals
/// held values and were stretched when the group was made twice as wide; they keep their formulas now. **The contrast** is a
/// UML class, whose height is the sum of its compartments (`GUARD(Sheet.6!Height+...)`): its members kept the values the file gave
/// them until a later change, which carries the group's own formulas in its entry, so they keep their formulas too.
#[test]
fn a_guarded_drop_scale_dimension_and_a_compartment_sum_both_keep_their_members_formulas() {
    let dir = Dir::new();
    let chain = || {
        let mut s = page_at(1.0);
        let id = id_of(&drop_on(&mut s, "embellishments.silt-chain"));
        let page = first_page(doc(&s));
        crate::embellishments::upright_odg_group(&mut s, page, id, "embellishments.silt-chain");
        (s, id)
    };
    let (mut never, id) = chain();
    let before = member_frames(doc(&never), id);
    let mut controls: Vec<(&str, Session, u32)> =
        [("the .diacraft file", "chain.diacraft"), ("the VSDX file", "chain.vsdx"), ("the .odg file", "chain.odg")]
            .into_iter()
            .map(|(label, file)| {
                let t = reopened(&mut chain().0, &dir, file);
                let read = first_shape(&t);
                (label, t, read)
            })
            .collect();
    for (label, t, read) in controls.iter_mut() {
        let read = *read;
        let reread = member_frames(doc(t), read);
        assert!(frames_differ(&before, &reread).is_empty(), "{label}: the frames read: {:#?}", frames_differ(&before, &reread));
        twice_as_wide(t, read);
    }
    twice_as_wide(&mut never, id);
    let wanted = member_frames(doc(&never), id);
    for (label, t, read) in controls.iter() {
        let resized = member_frames(doc(t), *read);
        assert!(frames_differ(&wanted, &resized).is_empty(), "{label}: after a width doubling: {:#?}", frames_differ(&wanted, &resized));
        for key in ["m0.Width", "m0.PinX", "m2.Width", "m2.PinX"] {
            let (a, b) = (cell_of(&wanted, key), cell_of(&resized, key));
            assert_eq!(a.formula, b.formula, "{label}: {key}: the master's formula came back");
            assert!(a.formula.as_deref().is_some_and(|f| f.contains("Sheet.G!")), "{label}: {key}: the terminal's frame names the group: {a:?}");
        }
        assert_eq!(check_session(t), Ok(()));
    }
    assert_eq!(check_session(&never), Ok(()));

    // The class, whose height is its members' sum, keeps those formulas too now: the group's own formulas ride in its entry.
    let class = || {
        let mut s = page_at(1.0);
        let id = id_of(&drop_on(&mut s, "legacy.uml-class.class"));
        (s, id)
    };
    let (never, class_id) = class();
    let from_odg = reopened(&mut class().0, &dir, "class.odg");
    let read = first_shape(&from_odg);
    let kept = member_frames(doc(&from_odg), read);
    assert!(
        frames_differ(&member_frames(doc(&never), class_id), &kept).is_empty(),
        "the compartments keep their frames: {:#?}",
        frames_differ(&member_frames(doc(&never), class_id), &kept)
    );
    let compartment = cell_of(&kept, "m1.Height");
    assert_eq!(
        compartment.formula,
        cell_of(&member_frames(doc(&never), class_id), "m1.Height").formula,
        "a compartment's height is the master's formula, as in the drawing never saved"
    );
}
