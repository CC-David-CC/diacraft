//! **The registry answers as the family tables do.** Each hook is asked through the registry as a shipped program asks it (the index and the data of this module) and again with the
//! catalogue reading its tables alone ([`catalogue::with_tables`]), for every master and, where units count, in both. The data a hook keeps of its own is held to the family's table it stands
//! for, master by master, and its size is printed.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};

use super::declared::{HANDLERS, MAKERS};
use super::*;
use crate::Session;
use crate::draw::actions::{Behaviour, Dialog, RowBehaviour};
use crate::stencil::{
    all_masters, family_business_org, family_drawing_aids, family_maps_building, family_maps_services, family_maps_site, family_network, stencils,
};

/// A declaration in words: of each row its name, its effect and its formula, and the dialog of the drop.
type Worded = (Vec<(String, String, Option<String>)>, Option<Dialog>);

/// What a row does in words: a handler by its key and its word, which stay the same where the address of its code may not.
fn behaviour_words(behaviour: &Behaviour) -> String {
    match behaviour {
        Behaviour::Run(handler) => format!("run {} {}", handler.key, handler.word),
        Behaviour::Make(maker) => format!("make {} {}", maker.key, maker.word),
        other => format!("{other:?}"),
    }
}

fn declared_words(declaration: (Vec<RowBehaviour>, Option<Dialog>)) -> Worded {
    let rows = declaration.0.iter().map(|row| (row.row.to_owned(), behaviour_words(&row.behaviour), row.formula.map(str::to_owned)));
    (rows.collect(), declaration.1)
}

#[test]
fn demand14_the_registry_declares_what_the_tables_declare() {
    let (mut with_rows, mut with_dialog) = (0, 0);
    for spec in all_masters() {
        let registry = declared_words(declaration(spec));
        let tables = declared_words(catalogue::with_tables(|| declaration(spec)));
        assert_eq!(registry, tables, "{}", spec.id);
        with_rows += usize::from(!registry.0.is_empty());
        with_dialog += usize::from(registry.1.is_some());
    }
    assert!(with_rows > 300 && with_dialog > 0, "the sweep saw {with_rows} masters with rows and {with_dialog} with a drop dialog");
}

#[test]
fn demand14_every_handler_has_a_key_of_its_own_and_a_master_that_runs_it() {
    let keys: Vec<&str> = HANDLERS.iter().map(|handler| handler.key).chain(MAKERS.iter().map(|maker| maker.key)).collect();
    let unique: BTreeSet<&str> = keys.iter().copied().collect();
    assert_eq!(unique.len(), keys.len(), "two handlers share a key");
    let mut named = BTreeSet::new();
    for master in index::records().unwrap().iter().flat_map(|stencil| stencil.masters.iter()) {
        for action in &master.actions {
            if let index::Does::Run(key) | index::Does::Make(key) = &action.does {
                assert!(
                    unique.contains(key.as_str()),
                    "{}: the row {} names the handler {key}, which the registry does not hold",
                    master.id,
                    action.row
                );
                named.insert(key.clone());
            }
        }
    }
    let unnamed: Vec<&&str> = unique.iter().filter(|key| !named.contains(**key)).collect();
    assert!(unnamed.is_empty(), "no master of the index runs these handlers: {unnamed:?}");
}

#[test]
fn demand14_a_drop_reads_of_the_registry_what_it_read_of_the_tables() {
    let (mut said, mut reports, mut built, mut parts, mut points, mut lanes) = (0, 0, 0, 0, 0, 0);
    for spec in all_masters() {
        lanes += usize::from(lays_lanes(spec));
        let ask = || (dropped_text(spec), report_of(spec).map(|report| report.id), built_of(spec).map(|group| group.id), part_kind(spec));
        let registry = ask();
        assert_eq!(registry, catalogue::with_tables(ask), "{}", spec.id);
        for (width, height) in [(spec.width, spec.height), (1.0, 1.0), (spec.width * 3.0, spec.height * 0.5)] {
            let offsets = connection_offsets(spec, width, height);
            assert_eq!(offsets, spec.connection_offsets_at(width, height), "{}: {width} by {height}", spec.id);
            points += offsets.len();
        }
        said += usize::from(registry.0.is_some());
        reports += usize::from(registry.1.is_some());
        built += usize::from(registry.2.is_some());
        parts += usize::from(registry.3.is_some());
    }
    assert_eq!((reports, built, lanes), (9, 1, 4), "the report masters, the planting key and the swimlane drops");
    assert!(said > 0 && parts >= 2 && points > 1000, "the sweep saw {said} texts, {parts} parts and {points} points");
}

#[test]
fn demand14_the_hooks_own_data_is_the_families_data() {
    let (mut arms, mut evidence_markers, mut widths, mut ducts, mut valves, mut aids, mut positions) = (Vec::new(), 0, Vec::new(), 0, 0, 0, 0);
    for spec in all_masters() {
        let places = family_network::arm_places(spec.id);
        if !places.is_empty() {
            assert_eq!(places, (0..places.len()).collect::<Vec<_>>(), "{}: the arms are the first handles", spec.id);
            arms.push((spec.id, places.len()));
        }
        assert_eq!(evidence::measures(spec.id), family_maps_building::measures(spec), "{}", spec.id);
        evidence_markers += usize::from(evidence::measures(spec.id));
        if let Some((xcon, ycon)) = family_maps_site::width_handle(spec) {
            widths.push((spec.id, xcon, ycon));
        }
        let ties = duct_join::ties(spec.id).map(<[&str]>::to_vec);
        assert_eq!(ties, family_maps_services::joining_ties(spec), "{}", spec.id);
        ducts += usize::from(ties.is_some());
        let ports = pipe_split::ports(spec);
        assert_eq!(ports, catalogue::with_tables(|| pipe_split::ports(spec)), "{}", spec.id);
        valves += usize::from(ports.is_some());
        assert_eq!(fields::has_fields(spec.id), family_drawing_aids::holds_facts(spec), "{}", spec.id);
        aids += usize::from(fields::has_fields(spec.id));
        assert_eq!(family_of(spec), family_business_org::tables_of(spec), "{}", spec.id);
        positions += usize::from(family_of(spec).is_some());
    }
    let sorted = |mut list: Vec<(&'static str, usize)>| {
        list.sort_unstable();
        list
    };
    assert_eq!(sorted(arms), sorted(arms::table().to_vec()));
    let mut table = road_width::table().to_vec();
    table.sort_unstable();
    widths.sort_unstable();
    assert_eq!(widths, table);
    assert_eq!((evidence_markers, ducts, positions), (31, 16, 156));
    assert!(valves > 0 && aids > 100, "{valves} valves, {aids} Drawing Aids masters");
    for (name, bytes) in [
        ("arms", arms::table_bytes()),
        ("Blocks listing", blocks::table_bytes()),
        ("ducts", duct_join::table_bytes()),
        ("evidence markers", evidence::table_bytes()),
        ("Drawing Aids", fields::table_bytes()),
        ("road widths", road_width::table_bytes()),
        ("org chart dressing", org::TABLE_BYTES),
        ("topic looks", topics::TABLE_BYTES),
        ("notation kinds", kinds::RECORD_BYTES * HANDLERS.iter().filter(|h| is_notation_kind(h.key)).count()),
        ("handler lists", size_of_val(HANDLERS) + size_of_val(MAKERS)),
    ] {
        println!("hook data: {name}: {bytes} bytes");
    }
}

/// Whether the handler of `key` changes the kind of a notation's connector (`hooks::kinds`).
fn is_notation_kind(key: &str) -> bool {
    ["uml", "uc_", "message", "crows", "ub_"].iter().any(|start| key.starts_with(start))
}

/// Every master listed by every shipped stencil, with the stencil's id.
fn listings() -> impl Iterator<Item = (&'static str, &'static MasterSpec)> {
    stencils().iter().flat_map(|stencil| stencil.listed().map(move |spec| (stencil.id, spec)))
}

/// Whether two runs made the same pages and masters, as the model compares them. The printed form of a sheet is no measure of it: it shows the sheet's row cache, which one run may have filled
/// and another not.
fn same(a: &Document, b: &Document) -> bool {
    a.pages == b.pages && a.masters == b.masters
}

/// A new drawing in `units` with one shape of `spec` dropped from `stencil`: the session, the page and the shape. `None` where the drop is refused or places no one shape.
fn dropped(stencil: &str, spec: &MasterSpec, units: &str) -> Option<(Session, u32, u32)> {
    let mut session = Session::new();
    session.pin_clock(Some(1_700_000_000));
    session.execute("file.new", &json!({ "units": units })).unwrap();
    let page = session.document().unwrap().first_foreground_page().unwrap().id;
    let answer = session.execute("shape.drop", &json!({ "stencil": stencil, "master": spec.id, "page": page, "x": 4.0, "y": 5.0 })).ok()?;
    let id = u32::try_from(answer.get("id")?.as_u64()?).ok()?;
    Some((session, page, id))
}

#[test]
fn demand14_a_listing_changes_a_drop_as_it_did() {
    let mut changed = 0;
    for (stencil, spec) in listings() {
        let registry = member_change(stencil, spec).is_some();
        assert_eq!(registry, catalogue::with_tables(|| member_change(stencil, spec)).is_some(), "{stencil}: {}", spec.id);
        if !registry {
            continue;
        }
        changed += 1;
        for units in ["us", "metric"] {
            let made = || dropped(stencil, spec, units).and_then(|(session, ..)| session.document().cloned());
            let (Some(by_registry), Some(by_tables)) = (made(), catalogue::with_tables(made)) else {
                panic!("{stencil}: {} ({units}) was refused", spec.id)
            };
            assert!(same(&by_registry, &by_tables), "{stencil}: {} ({units})", spec.id);
        }
    }
    assert_eq!(changed, 13, "the masters Blocks lists with cells of its own");
}

/// What running the row `row` of a shape just dropped from `spec` does: whether the command made its edit, its answer and the drawing after.
fn ran(stencil: &str, spec: &MasterSpec, units: &str, row: &str) -> Option<(bool, String, Document)> {
    let (mut session, page, id) = dropped(stencil, spec, units)?;
    let answer = session.execute("shape.run_action", &json!({ "page": page, "id": id, "row": row }));
    let made = answer.is_ok();
    let words = match answer {
        Ok(value) => Value::to_string(&value),
        Err(error) => error.to_string(),
    };
    Some((made, words, session.document()?.clone()))
}

/// Every row that runs a handler, run on every master that declares one, through the registry and through the tables: the same answer and the same drawing. Counts how often each handler made
/// its edit, so that rows refused both times do not count as proof.
fn run_every_handler(units: &str) {
    let mut made_by: BTreeMap<&str, usize> = BTreeMap::new();
    let mut seen = BTreeSet::new();
    for (stencil, spec) in listings() {
        if !seen.insert(spec.id) {
            continue;
        }
        for declared in declaration(spec).0 {
            let key = match declared.behaviour {
                Behaviour::Run(handler) => handler.key,
                Behaviour::Make(maker) => maker.key,
                _ => continue,
            };
            let run = || ran(stencil, spec, units, declared.row);
            let made = match (run(), catalogue::with_tables(run)) {
                (Some(registry), Some(tables)) => {
                    assert_eq!((registry.0, &registry.1), (tables.0, &tables.1), "{}: the row {} ({units})", spec.id, declared.row);
                    assert!(same(&registry.2, &tables.2), "{}: the row {} ({units}) made another drawing", spec.id, declared.row);
                    registry.0
                }
                (None, None) => false,
                _ => panic!("{}: one catalogue alone refused the drop ({units})", spec.id),
            };
            *made_by.entry(key).or_default() += usize::from(made);
        }
    }
    let never: Vec<&&str> = made_by.iter().filter(|(_, made)| **made == 0).map(|(key, _)| key).collect();
    println!("{units}: {} handlers ran, {} edits made; never on a lone drop: {never:?}", made_by.len(), made_by.values().sum::<usize>());
    assert!(never.len() * 3 < made_by.len(), "too many handlers were never seen to make an edit: {never:?}");
}

/// Whether a handle of the master has a drag law of its own, as the registry's modules name their masters.
fn has_drag_law(id: &str) -> bool {
    let bar = matches!(
        id.strip_prefix("statistical-infographic."),
        Some(
            "pie-slice"
                | "horizontal-bar"
                | "vertical-bar"
                | "3d-vertical-bar"
                | "multi-data-horizontal-bar"
                | "multi-data-vertical-bar"
                | "3d-multi-data-vertical-bar"
        )
    );
    bar || charts::round_chart(id).is_some()
        || id.starts_with("pictogram.")
        || arms::table().iter().any(|(of, _)| *of == id)
        || evidence::measures(id)
        || road_width::table().iter().any(|(of, ..)| *of == id)
        || (id.starts_with("legend.") && id != "legend.legend")
        || todo::fills_on_drop(id)
        || uml_lists::resizes_by_handle(id)
        || id == "embellishments.silt-chain"
}

/// A lone drop of `spec` with a rectangle and a Reference point beside it, the handle at the place `handle` dragged to one of four ends: the rectangle's middle, the connection point on its left
/// side, the Reference point, or a short way off. The command's answer and the drawing after.
fn dragged(stencil: &str, spec: &MasterSpec, units: &str, handle: usize, end: usize) -> Option<(Value, Document)> {
    let (mut session, page, id) = dropped(stencil, spec, units)?;
    // A road's width handle shows only while the road is Custom.
    if road_width::table().iter().any(|(of, ..)| *of == spec.id) {
        session.execute("shape.run_action", &json!({ "page": page, "id": id, "row": "Custom" })).ok()?;
    }
    let rectangle = session.execute("shape.drop", &json!({ "master": "rectangle", "page": page, "x": 9.0, "y": 8.0 })).ok()?;
    session.execute("shape.drop", &json!({ "master": "crime-scene-indoor.reference-point", "page": page, "x": 7.0, "y": 2.0 })).ok()?;
    let left = 9.0 - rectangle.get("width")?.as_f64()? / 2.0;
    let mut params = match end {
        0 => json!({ "x": 9.0, "y": 8.0 }),
        1 => json!({ "x": left, "y": 8.0 }),
        2 => json!({ "x": 7.0, "y": 2.0 }),
        _ => json!({ "dx": 0.37, "dy": 0.23 }),
    };
    params["page"] = json!(page);
    params["id"] = json!(id);
    params["row"] = json!(handle);
    let answer = session.execute("shape.move_control", &params).ok()?;
    Some((answer, session.document()?.clone()))
}

/// Whether this drag is answered by the master's own law, and then does through the registry what it does with the catalogue reading its tables.
fn answered_by_law(stencil: &str, spec: &MasterSpec, units: &str, (handle, end): (usize, usize)) -> bool {
    let run = || dragged(stencil, spec, units, handle, end);
    let Some(registry) = run() else { return false };
    if registry.0["law"] != json!(spec.id) {
        return false;
    }
    let tables = catalogue::with_tables(run).unwrap_or_else(|| panic!("{}: the tables alone refused the drag ({units})", spec.id));
    assert_eq!(registry.0, tables.0, "{} ({units})", spec.id);
    assert!(same(&registry.1, &tables.1), "{}: handle {handle} ({units}) made another drawing", spec.id);
    true
}

/// How many handles a lone drop of `spec` lists.
fn handles_of(stencil: &str, spec: &MasterSpec, units: &str) -> usize {
    let (mut session, page, id) = dropped(stencil, spec, units).unwrap_or_else(|| panic!("{}: the drop was refused ({units})", spec.id));
    let listed = session.execute("shape.controls", &json!({ "page": page, "id": id })).unwrap();
    listed["handles"].as_array().map_or(0, Vec::len)
}

/// Every master with a drag law, its first handles dragged until one is answered by the law.
fn drag_every_law(units: &str) {
    let (mut seen, mut silent) = (BTreeSet::new(), Vec::new());
    for (stencil, spec) in listings() {
        if !has_drag_law(spec.id) || !seen.insert(spec.id) {
            continue;
        }
        let handles = handles_of(stencil, spec, units);
        // A pictogram with no handle has no law to ask.
        if handles == 0 && spec.id.starts_with("pictogram.") {
            continue;
        }
        let mut drags = (0..handles.min(4)).flat_map(|handle| (0..4).map(move |end| (handle, end)));
        if !drags.any(|drag| answered_by_law(stencil, spec, units, drag)) {
            silent.push(spec.id);
        }
    }
    assert!(silent.is_empty(), "no handle of these masters was answered by a law of their own ({units}): {silent:?}");
    assert!(seen.len() >= 95, "the sweep saw {} masters with a law", seen.len());
}

#[test]
fn demand14_every_drag_law_answers_through_the_registry_us() {
    drag_every_law("us");
}

#[test]
fn demand14_every_drag_law_answers_through_the_registry_metric() {
    drag_every_law("metric");
}

#[test]
fn demand14_every_menu_handler_does_through_the_registry_what_it_did_us() {
    run_every_handler("us");
}

#[test]
fn demand14_every_menu_handler_does_through_the_registry_what_it_did_metric() {
    run_every_handler("metric");
}
