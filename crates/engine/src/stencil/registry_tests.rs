//! The registration of families, through the commands a person and a program use, on the shipped catalogue with the family of the tests' own beside it
//! (`synthetic::registry`): metadata that makes no identity, folders that open one stencil twice, aliases, the default Quick Shapes against a saved choice, memberships, long ids and the
//! finisher.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::{BTreeMap, BTreeSet};

use diacraft_doc::Document;
use serde_json::{Value, json};

use super::family::{Alias, Family};
use super::flowchart_tests::Dir;
use super::synthetic::registry::{
    self, CAPS, FINISHED, FORMER_TITLE, GROUP, HIDDEN, LINE, LONG_IDS, OBSERVED, ONE, OWN, THREE, TWIN_TITLE, TWO, VARIANTS, WORD, long_id,
};
use super::{MAX_SECTIONS, MasterSpec, Units, build_master_in, find_master, find_master_in, find_stencil, quick, stencils, tree, work};
use crate::Session;

fn session() -> Session {
    let mut s = Session::new();
    // US units: a blank drawing takes the system's measurement region, and these tests read a page measured in inches.
    s.execute("file.new", &json!({"units": "us"})).unwrap();
    s
}

fn run(s: &mut Session, command: &str, params: Value) -> Value {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
}

fn page(s: &Session) -> u32 {
    s.document().unwrap().pages.iter().next().unwrap().id
}

fn metric(s: &mut Session, page: u32) {
    run(s, "page.scale", json!({"page": page, "paper": 1, "paper_unit": "mm", "drawing": 1, "drawing_unit": "mm"}));
}

fn drop(s: &mut Session, params: Value) -> Value {
    run(s, "shape.drop", params)
}

fn id_of(answer: &Value) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

fn number(v: &Value) -> f64 {
    v.as_f64().or_else(|| v.as_str().and_then(|t| t.parse().ok())).unwrap_or_else(|| panic!("no number in {v}"))
}

/// A cell of a shape as `sheet.cell` answers it, its number in inches.
fn inches(s: &mut Session, id: u32, cell: &str) -> f64 {
    let page = page(s);
    let answer = run(s, "sheet.cell", json!({"id": id, "page": page, "cell": cell}));
    let shown = number(&answer["value"]);
    if answer["unit"] == "MM" { shown / 25.4 } else { shown }
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

/// The entry of `stencil.list` for the stencil `id`, open or available.
fn entry(listing: &Value, id: &str) -> Value {
    let all = listing["stencils"].as_array().unwrap().iter().chain(listing["available"].as_array().unwrap());
    let found: Vec<&Value> = all.filter(|s| s["id"] == id).collect();
    assert_eq!(found.len(), 1, "{id} is listed once");
    found[0].clone()
}

fn open(s: &mut Session, id: &str) -> Value {
    run(s, "stencil.open", json!({"id": id}));
    let listing = run(s, "stencil.list", json!({}));
    entry(&listing, id)
}

fn master_entry(stencil: &Value, id: &str) -> Value {
    stencil["masters"].as_array().unwrap().iter().find(|m| m["id"] == id).unwrap_or_else(|| panic!("{id} in {stencil}")).clone()
}

fn spec(id: &str) -> &'static MasterSpec {
    find_master(id).unwrap_or_else(|| panic!("{id}"))
}

/// The master ids of the group `stencil.quick` gives for the stencil.
fn group(s: &mut Session, stencil: &str) -> Vec<String> {
    let answer = run(s, "stencil.quick", json!({"stencil": stencil}));
    answer["stencils"][0]["masters"].as_array().unwrap().iter().map(|m| m["id"].as_str().unwrap().to_owned()).collect()
}

fn found(s: &mut Session, text: &str) -> BTreeMap<String, Vec<String>> {
    let answer = run(s, "stencil.search", json!({"text": text}));
    answer["results"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| {
            let ids = g["masters"].as_array().unwrap().iter().map(|m| m["id"].as_str().unwrap().to_owned()).collect();
            (g["id"].as_str().unwrap().to_owned(), ids)
        })
        .collect()
}

// ---- a second master with known rows and one observed size -----------------------------------------------------------------------------

#[test]
fn a_master_with_known_rows_and_one_observed_size_keeps_one_identity_and_one_size_on_every_page() {
    let _installed = registry::install();
    let mut s = session();
    let before = spec(OBSERVED).guid();
    assert_eq!(spec(OBSERVED).identities(), std::slice::from_ref(&before), "metadata alone makes no identity");
    assert!(!spec(OBSERVED).has_unit_sizes());
    let listed = master_entry(&open(&mut s, ONE), OBSERVED);
    assert!(listed.get("variants").is_none() && listed.get("units").is_none(), "no variant is claimed: {listed}");
    let observed = &listed["observed"];
    assert!(observed.get("us").is_none(), "{observed}");
    assert!(near(number(&observed["metric"]["width"]), 25.0 / 25.4) && near(number(&observed["metric"]["height"]), 10.0 / 25.4), "{observed}");
    let p = page(&s);
    let first = drop(&mut s, json!({"master": OBSERVED, "page": p, "x": 3.0, "y": 3.0}));
    metric(&mut s, p);
    let second = drop(&mut s, json!({"master": OBSERVED, "page": p, "x": 5.0, "y": 3.0}));
    assert_eq!(first["master"], second["master"], "one master in the drawing");
    assert_eq!(s.document().unwrap().masters.len(), 1);
    let master = s.document().unwrap().master(u32::try_from(first["master"].as_u64().unwrap()).unwrap()).unwrap().clone();
    assert_eq!(master.raw.get("BaseID"), Some(before.as_str()), "one identity (the `BaseID`; the `UniqueID` is a GUID of its own)");
    for answer in [&first, &second] {
        let id = id_of(answer);
        assert!(near(inches(&mut s, id, "Width"), 25.0 / 25.4) && near(inches(&mut s, id, "Height"), 10.0 / 25.4));
    }
    // The rows: Shape Data, the menu (a hidden row left out, a greyed one shown), the `User` rows at the built size and a formula worked out.
    let id = id_of(&first);
    let fields = run(&mut s, "shapedata.list", json!({"id": id, "page": p}));
    assert_eq!(fields["fields"].as_array().unwrap().iter().map(|f| f["row"].as_str().unwrap()).collect::<Vec<_>>(), ["Cost", "Owner"]);
    let menu = run(&mut s, "shape.actions", json!({"id": id, "page": p}));
    let shown: Vec<(&str, bool)> =
        menu["items"].as_array().unwrap().iter().map(|i| (i["row"].as_str().unwrap(), i["enabled"].as_bool().unwrap())).collect();
    assert_eq!(shown, [("Greyed", false), ("Properties", true)], "hidden rows are not on the menu, a greyed one is: {menu}");
    assert!(near(inches(&mut s, id, "User.DefaultWidth"), 25.0 / 25.4) && near(inches(&mut s, id, "User.DefaultHeight"), 10.0 / 25.4));
    assert!(near(inches(&mut s, id, "User.Twice"), 50.0 / 25.4), "settled");
    // A resize shows the row that is hidden while the width is the default.
    run(&mut s, "shape.resize", json!({"id": id, "page": p, "x": 1.0, "y": 1.0, "width": 2.0, "height": 1.0}));
    let menu = run(&mut s, "shape.actions", json!({"id": id, "page": p}));
    assert!(menu["items"].as_array().unwrap().iter().any(|i| i["row"] == "Restore"), "{menu}");
    // A row that declares an effect of DiaCraft's own holds the cells it says and no other: no `Disabled`, no `Action` formula, a tick; and the dialog of a drop is the catalogue's.
    let master = s.document().unwrap().masters.iter().next().unwrap().clone();
    let menu_rows = &master.shapes.get(0).unwrap().sheet.sections.iter().find(|s| s.name.as_str() == "Actions").unwrap().rows;
    let ticked = menu_rows.iter().find(|r| r.name.as_deref() == Some("Ticked")).unwrap();
    let held: Vec<&str> = ticked.cells.keys().map(diacraft_doc::CellName::as_str).collect();
    assert_eq!(held, ["Checked", "Invisible", "Menu"]);
    assert!(matches!(spec(OBSERVED).catalog().unwrap().on_drop, Some(crate::draw::actions::Dialog::LineEnds)));
    assert!(spec(OBSERVED).catalog().unwrap().actions.iter().any(|a| a.does.is_some()));
    // The layers are data for the drop's owner, and the unknown fields are said.
    assert_eq!(spec(OBSERVED).layers_in(None), ["Flowchart"]);
    assert_eq!(spec(OBSERVED).unknown(), ["the US size"]);
}

#[test]
fn only_two_sizes_that_are_variants_make_identities_in_the_shipped_catalogue() {
    for master in stencils().iter().flat_map(|s| s.masters()) {
        let expected = if master.has_unit_sizes() { 2 } else { 1 };
        assert_eq!(master.identities().len(), expected, "{}", master.id);
    }
    // Process and Decision of Basic Flowchart have an observed size for each unit system.
    let flowchart = find_stencil("flowchart").unwrap();
    assert_eq!(flowchart.masters().iter().filter(|m| m.has_unit_sizes()).map(|m| m.id).collect::<Vec<_>>(), ["process", "decision"]);
    // The Decision has the variants of its two units.
    assert!(spec("decision").has_unit_sizes());
    // The General batch: its variants are exactly its masters whose specs record a US size beside the metric one.
    let evidence = super::family_general::us_evidence();
    let general: BTreeSet<&str> = super::family_general::own_ids().filter(|id| spec(id).has_unit_sizes()).collect();
    assert_eq!(general, evidence);
    assert_eq!(evidence.len(), 46);
    // A master with a metric reading alone has no variants: the Pentagon, which has the identity of ordinal 56 alone.
    let pentagon = spec("pentagon");
    assert!(!pentagon.has_unit_sizes());
    assert_eq!(pentagon.identities(), ["{D1AC0001-0000-4000-8000-000000000038}"]);
}

// ---- a default size held in a `User` row, on a scaled page -------------------------------------------------------------------------------

/// The nominal size in inches of each master that holds default size rows, on a US and on a metric page.
const DEFAULTS: [(&str, [(f64, f64); 2]); 3] = [
    (OBSERVED, [(25.0 / 25.4, 10.0 / 25.4), (25.0 / 25.4, 10.0 / 25.4)]),
    (GROUP, [(2.0, 1.0), (60.0 / 25.4, 30.0 / 25.4)]),
    (LINE, [(1.0, 0.0), (40.0 / 25.4, 0.0)]),
];

/// The drawing scales, as drawing units to a paper unit, and the factor each gives a length that keeps its size on paper: 1 within the range of eight.
const SCALES: [(f64, f64); 5] = [(1.0, 1.0), (2.0, 1.0), (20.0, 20.0), (100.0, 100.0), (0.05, 0.05)];

/// The two default size cells of the shape.
fn default_size(s: &mut Session, id: u32) -> (f64, f64) {
    (inches(s, id, "User.DefaultWidth"), inches(s, id, "User.DefaultHeight"))
}

#[test]
fn a_default_size_row_is_the_masters_size_on_paper_at_every_drawing_scale_and_stays_it_after_a_resize() {
    let _installed = registry::install();
    let mut wrong: Vec<String> = Vec::new();
    for (master, sizes) in DEFAULTS {
        for (in_millimetres, (width, height)) in [false, true].into_iter().zip(sizes) {
            for (k, factor) in SCALES {
                let mut s = session();
                let p = page(&s);
                if in_millimetres {
                    run(&mut s, "page.scale", json!({"page": p, "paper": 1, "paper_unit": "mm", "drawing": k, "drawing_unit": "mm"}));
                } else if k != 1.0 {
                    run(&mut s, "page.scale", json!({"page": p, "paper": 1.0, "drawing": k}));
                }
                let id = id_of(&drop(&mut s, json!({"master": master, "page": p, "x": 5.0, "y": 4.0})));
                let at = format!("{master} at 1:{k}, metric {in_millimetres}");
                let got = default_size(&mut s, id);
                if !(near(got.0, width * factor) && near(got.1, height * factor)) {
                    wrong.push(format!("{at}: the default is {got:?}, the master's size on paper {:?}", (width * factor, height * factor)));
                }
                // The frame the drop gave and the default agree.
                assert!(near(inches(&mut s, id, "Width"), width * factor), "{at}: the width of the drop");
                let cell = run(&mut s, "sheet.cell", json!({"id": id, "page": p, "cell": "User.DefaultWidth"}));
                assert_eq!(cell["unit"], if in_millimetres && master != OBSERVED { "MM" } else { "IN" }, "{at}: {cell}");
                if master != LINE {
                    run(&mut s, "shape.resize", json!({"id": id, "page": p, "x": 1.0, "y": 1.0, "width": 3.0, "height": 2.0}));
                    assert!(!near(inches(&mut s, id, "Width"), width * factor), "{at}: resized");
                    let after = default_size(&mut s, id);
                    if after != got {
                        wrong.push(format!("{at}: the default moved with a resize, {got:?} to {after:?}"));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} of the defaults are wrong:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn a_default_size_a_person_types_stands_and_the_scale_survives_every_file() {
    let _installed = registry::install();
    let mut s = session();
    let p = page(&s);
    run(&mut s, "page.scale", json!({"page": p, "paper": 1.0, "drawing": 20.0}));
    drop(&mut s, json!({"master": OBSERVED, "page": p, "x": 3.0, "y": 3.0}));
    let typed = id_of(&drop(&mut s, json!({"master": OBSERVED, "page": p, "x": 8.0, "y": 3.0})));
    // A constant typed into the instance is not scaled, and a resize leaves it.
    run(&mut s, "sheet.set_cell", json!({"id": typed, "page": p, "cell": "User.DefaultWidth", "formula": "3 in"}));
    run(&mut s, "shape.resize", json!({"id": typed, "page": p, "x": 6.0, "y": 2.0, "width": 40.0, "height": 20.0}));
    assert!(near(inches(&mut s, typed, "User.DefaultWidth"), 3.0));
    assert!(near(inches(&mut s, typed, "User.DefaultHeight"), 200.0 / 25.4), "the other row keeps the master's");
    let dir = Dir::new();
    for name in ["default.diacraft", "default.vsdx", "default.odg"] {
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut other = Session::new();
        run(&mut other, "file.open", json!({"path": path}));
        let page = page(&other);
        let shapes: Vec<u32> = other.document().unwrap().page(page).unwrap().shapes.iter().map(|shape| shape.id).collect();
        assert_eq!(shapes.len(), 2, "{name}");
        assert!(near(inches(&mut other, shapes[0], "User.DefaultWidth"), 500.0 / 25.4), "{name}: scaled once");
        assert!(near(inches(&mut other, shapes[0], "Width"), 500.0 / 25.4), "{name}");
        assert!(near(inches(&mut other, shapes[1], "User.DefaultWidth"), 3.0), "{name}: the typed one");
        run(&mut other, "shape.resize", json!({"id": shapes[0], "page": page, "x": 1.0, "y": 1.0, "width": 7.0, "height": 5.0}));
        assert!(near(inches(&mut other, shapes[0], "User.DefaultWidth"), 500.0 / 25.4), "{name}: after a resize");
    }
}

#[test]
fn a_group_the_finisher_makes_drops_as_a_group_at_the_size_of_the_pages_units() {
    let _installed = registry::install();
    let mut s = session();
    let p = page(&s);
    metric(&mut s, p);
    let answer = drop(&mut s, json!({"master": GROUP, "page": p, "x": 4.0, "y": 4.0}));
    let id = id_of(&answer);
    let doc = s.document().unwrap();
    let at = doc.find_shape(diacraft_doc::Owner::Page(p), id).unwrap();
    let shape = doc.shape(&at).unwrap();
    assert_eq!(shape.children.len(), 2, "the members are listed");
    let master = doc.master(shape.master.unwrap()).unwrap();
    assert_eq!(master.raw.get("BaseID"), Some(spec(GROUP).guid_for(Units::Metric).as_str()), "the master of the page's units");
    assert!(near(inches(&mut s, id, "Width"), 60.0 / 25.4) && near(inches(&mut s, id, "Height"), 30.0 / 25.4));
    assert!(near(number(&answer["width"]), 60.0 / 25.4), "{answer}");
}

#[test]
fn a_connector_with_two_lengths_drops_at_the_length_of_the_pages_units() {
    let _installed = registry::install();
    let mut s = session();
    let p = page(&s);
    metric(&mut s, p);
    let id = id_of(&drop(&mut s, json!({"master": LINE, "page": p, "x": 4.0, "y": 4.0})));
    let length = inches(&mut s, id, "EndX") - inches(&mut s, id, "BeginX");
    assert!(near(length, 40.0 / 25.4), "{length}");
    let master = s.document().unwrap().masters.iter().next().unwrap().raw.get("BaseID").map(str::to_owned);
    assert_eq!(master.as_deref(), Some(spec(LINE).guid_for(Units::Metric).as_str()));
}

#[test]
fn the_finisher_is_unit_aware_its_formulas_are_settled_and_the_caps_hold() {
    let _installed = registry::install();
    let finished = build_master_in(spec(FINISHED), 1, Units::Metric);
    let shape = finished.shapes.get(0).unwrap();
    let user = shape.sheet.sections.iter().find(|s| s.name.as_str() == "User").unwrap();
    let value = |row: &str| {
        let row = user.rows.iter().find(|r| r.name.as_deref() == Some(row)).unwrap();
        row.cells.get(&diacraft_doc::CellName::new("Value")).and_then(|c| c.value.clone()).unwrap()
    };
    assert_eq!(value("Units").text(), "metric");
    assert!(near(value("Twice").number().unwrap(), 2.0), "settled after the finisher");
    let capped = build_master_in(spec(CAPS), 2, Units::Us);
    let sections = &capped.shapes.get(0).unwrap().sheet.sections;
    let geometry: Vec<_> = sections.iter().filter(|s| s.name.as_str() == "Geometry").collect();
    assert_eq!(geometry.len(), MAX_SECTIONS);
    assert!(geometry.iter().map(|s| s.rows.len()).sum::<usize>() <= super::MAX_ROWS);
}

// ---- one stencil by two paths ------------------------------------------------------------------------------------------------------------

#[test]
fn a_stencil_in_two_folders_is_one_stencil_listed_opened_and_searched_once() {
    let _installed = registry::install();
    let mut s = session();
    work::reset();
    let listing = run(&mut s, "stencil.list", json!({}));
    let c = work::counts();
    assert_eq!((c.masters, c.geometry), (0, 0), "a list makes no master");
    let two = entry(&listing, TWO);
    assert_eq!(two["category"], "Flowchart");
    assert_eq!(two["category_path"], json!([{"id": "flowchart", "name": "Flowchart"}]));
    assert_eq!(two["also_paths"], json!([[{"id": "business", "name": "Business"}, {"id": "business-process", "name": "Business Process"}]]));
    assert!(entry(&listing, ONE).get("also_paths").is_none(), "one folder says no others");
    let arrows = entry(&listing, "arrows");
    assert_eq!(arrows["category"], "Flowchart");
    assert_eq!(arrows["also_paths"][0][1]["id"], tree::BUSINESS_PROCESS.id);
    assert_eq!(run(&mut s, "stencil.open", json!({"id": TWO}))["already_open"], false);
    assert_eq!(run(&mut s, "stencil.open", json!({"id": TWO}))["already_open"], true);
    assert_eq!(s.stencils().open_builtins().iter().filter(|id| **id == TWO).count(), 1);
    // Searched once: one group, each master once.
    let hits = found(&mut s, "registry own");
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert_eq!(hits[TWO], [OWN]);
    let hits = found(&mut s, "bent arrow");
    assert_eq!(hits["arrows"], ["arrows.bent", "arrows.sharp-bent"], "a stencil in two folders is one group of the answer");
}

// ---- aliases ------------------------------------------------------------------------------------------------------------------------------

/// What is wrong with the aliases of `families` against the catalogue the calling thread reads: a target that is no master, a stencil that is none, a key that is a different shown
/// master's id or name in its scope, and one key meaning two masters in one scope.
fn alias_problems(families: &[&Family]) -> Vec<String> {
    let simple = |t: &str| super::catalogue::simple(t);
    let mut seen: BTreeMap<(Option<&str>, String), &str> = BTreeMap::new();
    let mut problems = Vec::new();
    for alias in families.iter().flat_map(|f| f.aliases) {
        let target = super::catalogue::current().find_exact(alias.master);
        if target.is_none() {
            problems.push(format!("{}: no master `{}`", alias.key, alias.master));
        }
        if alias.stencil.is_some_and(|s| find_stencil(s).is_none()) {
            problems.push(format!("{}: no stencil", alias.key));
        }
        let key = simple(alias.key);
        if key.is_empty() || alias.key.len() > quick::MAX_KEY_BYTES {
            problems.push(format!("{}: no usable key", alias.key));
        }
        let mut shown: Box<dyn Iterator<Item = &'static MasterSpec>> = match alias.stencil.and_then(find_stencil) {
            Some(stencil) => Box::new(stencil.listed()),
            None => Box::new(stencils().iter().flat_map(|s| s.masters())),
        };
        let other = shown.find(|m| !m.is_hidden() && m.id != alias.master && (simple(m.id) == key || simple(m.name) == key));
        if let Some(other) = other {
            problems.push(format!("{}: is {}'s", alias.key, other.id));
        }
        if seen.insert((alias.stencil, key), alias.master).is_some_and(|m| m != alias.master) {
            problems.push(format!("{}: means two masters", alias.key));
        }
    }
    problems
}

#[test]
fn every_family_alias_names_a_master_and_hides_none() {
    assert_eq!(alias_problems(super::family::FAMILIES), Vec::<String>::new(), "the shipped families");
    let _installed = registry::install();
    assert_eq!(alias_problems(registry::families()), Vec::<String>::new(), "the tests' family");
    // The check sees each fault.
    static BAD: [Alias; 5] = [
        Alias::name("Nobody", "syn-reg.nobody"),
        Alias::name("Rectangle", OBSERVED),
        Alias::name("Elsewhere", OBSERVED).in_stencil("syn-nowhere"),
        Alias::name("Twice", OBSERVED),
        Alias::name("twice", VARIANTS),
    ];
    let bad = Family { aliases: &BAD, ..Family::EMPTY };
    let problems = alias_problems(&[&bad]);
    for word in ["no master", "is rectangle's", "no stencil", "means two masters"] {
        assert!(problems.iter().any(|p| p.contains(word)), "{word}: {problems:?}");
    }
}

#[test]
fn an_alias_resolves_a_drop_a_scoped_one_only_in_its_stencil_and_a_name_is_searched() {
    let _installed = registry::install();
    let (one, two) = (find_stencil(ONE).unwrap(), find_stencil(TWO).unwrap());
    for key in ["Former Observed", "former-observed", "syn-reg.old-id"] {
        assert_eq!(find_master(key).map(|m| m.id), Some(OBSERVED), "{key}");
        assert_eq!(find_master_in(one, key).map(|m| m.id), Some(OBSERVED), "{key}");
    }
    assert!(find_master("Moved Line").is_none(), "held in one stencil only");
    assert_eq!(find_master_in(two, "Moved Line").map(|m| m.id), Some(LINE));
    assert!(find_master_in(one, "Moved Line").is_none());
    // A scoped alias may lead to a master the stencil does not list.
    assert_eq!(find_master_in(two, "syn-reg-two.moved").map(|m| m.id), Some(VARIANTS));
    // A shipped name wins over any alias, and a hidden master comes after the aliases.
    assert_eq!(find_master("Registry Hidden").map(|m| m.id), Some(HIDDEN));
    let mut s = session();
    let p = page(&s);
    let answer = drop(&mut s, json!({"master": "Former Observed", "page": p, "x": 2.0, "y": 2.0}));
    assert!(answer["name"].as_str().unwrap().starts_with("Registry Observed"), "{answer}");
    drop(&mut s, json!({"master": "Moved Line", "stencil": TWO, "page": p, "x": 2.0, "y": 4.0}));
    assert!(s.execute("shape.drop", &json!({"master": "Moved Line", "page": p, "x": 1.0, "y": 1.0})).is_err());
    assert_eq!(found(&mut s, "former observed")[ONE], [OBSERVED], "a name alias is a search word");
    assert_eq!(found(&mut s, WORD)[ONE], [OBSERVED], "and the family's words");
    // The engineering stencils' Datum (old) is found by its own name: no stencil of these fixtures is.
    assert!(!found(&mut s, "old").contains_key(ONE) && !found(&mut s, "old").contains_key(TWO), "an id alias is not");
    assert!(found(&mut s, "moved line").contains_key(TWO) && !found(&mut s, "moved line").contains_key(ONE), "a scoped name in its stencil");
}

#[test]
fn a_former_title_is_taken_by_the_commands_and_said_by_no_listing_and_a_twin_or_unknown_one_is_refused() {
    let _installed = registry::install();
    let mut s = session();
    let typed = "old registry title - BRAND 2013";
    assert_eq!(run(&mut s, "stencil.open", json!({"id": typed}))["id"], ONE);
    let listing = run(&mut s, "stencil.list", json!({})).to_string();
    assert!(!listing.contains("Brand 2013") && !listing.contains(TWIN_TITLE), "input only");
    assert!(found(&mut s, "brand 2013").is_empty());
    let p = page(&s);
    drop(&mut s, json!({"master": "Registry Variants", "stencil": FORMER_TITLE, "page": p, "x": 2.0, "y": 2.0}));
    assert_eq!(run(&mut s, "stencil.quick", json!({"stencil": FORMER_TITLE}))["stencils"][0]["stencil"], ONE);
    assert_eq!(run(&mut s, "stencil.close", json!({"id": FORMER_TITLE}))["closed"], true);
    for key in [TWIN_TITLE, "No Such Registry Title"] {
        let open = s.execute("stencil.open", &json!({"id": key})).unwrap_err().to_string();
        assert!(open.contains("no built-in stencil"), "{open}");
        assert!(s.execute("shape.drop", &json!({"master": "rectangle", "stencil": key, "page": p, "x": 1.0, "y": 1.0})).is_err(), "{key}");
    }
    assert!(find_stencil(&format!("{FORMER_TITLE}{}", "x".repeat(quick::MAX_KEY_BYTES))).is_none());
}

// ---- default Quick Shapes against a saved choice -------------------------------------------------------------------------------------------

#[test]
fn the_default_quick_shapes_are_the_stencils_own_and_a_saved_choice_wins_over_them() {
    let _installed = registry::install();
    let mut s = session();
    assert_eq!(group(&mut s, ONE), [VARIANTS, OBSERVED, LINE], "the declared ones, in order, a connector among them, no hidden or unknown one");
    assert!(group(&mut s, TWO).is_empty(), "an explicit empty default");
    assert_eq!(
        group(&mut s, THREE),
        ["syn-reg-three.box-1", "syn-reg-three.box-2", "syn-reg-three.box-3", "syn-reg-three.box-4"],
        "unspecified: the first four shown masters that are no connector"
    );
    // The strip offers no connector and no hidden master of the group.
    let offer = run(&mut s, "stencil.quick", json!({"stencil": THREE}));
    let offered: Vec<&str> = offer["offer"]["masters"].as_array().unwrap().iter().map(|m| m["id"].as_str().unwrap()).collect();
    assert!(!offered.contains(&"syn-reg-three.hidden") && !offered.contains(&"syn-reg-three.line"), "{offered:?}");
    // A person's choice holds, saved and reopened, whatever the default says; Reset Stencil gives the declared default back.
    run(&mut s, "stencil.remove_quick", json!({"stencil": ONE, "master": VARIANTS}));
    run(&mut s, "stencil.add_quick", json!({"stencil": ONE, "master": "Former Observed", "at": 1}));
    assert_eq!(group(&mut s, ONE), [LINE, OBSERVED]);
    let dir = std::env::temp_dir().join(format!("diacraft-registry-quick-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for name in ["quick.diacraft", "quick.vsdx"] {
        let path = dir.join(name);
        run(&mut s, "file.save_as", json!({"path": path.to_str().unwrap()}));
        let mut other = Session::new();
        run(&mut other, "file.open", json!({"path": path.to_str().unwrap()}));
        run(&mut other, "stencil.open", json!({"id": ONE}));
        assert_eq!(group(&mut other, ONE), [LINE, OBSERVED], "{name}");
        assert_eq!(run(&mut other, "stencil.reset", json!({"stencil": ONE}))["changed"], true);
        assert_eq!(group(&mut other, ONE), [VARIANTS, OBSERVED, LINE], "{name}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_saved_name_of_a_former_id_is_read_through_its_alias() {
    let _installed = registry::install();
    let mut s = session();
    // The data as an earlier build with the former id wrote it.
    let held = quick::Held::of(s.document()).unwrap();
    assert_eq!(held, quick::Held::default());
    s.edit_view("test", |doc: &mut Document| {
        doc.set_diacraft_child(quick::CHILD, Some(&[("v", r#"[["b","syn-reg",["syn-reg.old-id","syn-reg.gone"]]]"#)]));
        Ok(((), true))
    })
    .unwrap();
    assert_eq!(group(&mut s, ONE), [OBSERVED], "the former id is the master, and a name nobody holds is passed over");
    // Added again under its present id it stands once, and taken out it is gone, former name and all.
    assert_eq!(run(&mut s, "stencil.add_quick", json!({"stencil": ONE, "master": OBSERVED}))["changed"], true);
    assert_eq!(group(&mut s, ONE), [OBSERVED]);
    assert_eq!(run(&mut s, "stencil.remove_quick", json!({"stencil": ONE, "master": OBSERVED}))["changed"], true);
    assert!(group(&mut s, ONE).is_empty());
}

// ---- memberships --------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_member_of_two_stencils_is_one_definition_and_its_context_is_the_instances() {
    let _installed = registry::install();
    let mut s = session();
    let two = open(&mut s, TWO);
    let ids: Vec<&str> = two["masters"].as_array().unwrap().iter().map(|m| m["id"].as_str().unwrap()).collect();
    assert_eq!(ids, [LINE, OWN, OBSERVED], "the members in order");
    let shared = master_entry(&two, LINE);
    assert_eq!(shared["member_of"], TWO);
    assert!(near(number(&shared["observed"]["metric"]["width"]), 19.0 / 25.4), "{shared}");
    assert!(master_entry(&two, OBSERVED).get("member_of").is_none(), "a member with nothing different says nothing");
    assert!(master_entry(&open(&mut s, ONE), LINE).get("member_of").is_none(), "its home");
    assert_eq!(find_master_in(find_stencil(TWO).unwrap(), "Registry Line").map(|m| m.id), Some(LINE));
    assert_eq!(super::stencil_of_guid(&spec(LINE).guid_for(Units::Us)), Some(ONE), "a drawing's masters name the home");
    // The search lists it under each stencil that lists it.
    let hits = found(&mut s, "registry line");
    assert_eq!((hits[ONE].clone(), hits[TWO].clone()), (vec![LINE.to_owned()], vec![LINE.to_owned()]), "{hits:?}");
    let p = page(&s);
    metric(&mut s, p);
    let home = id_of(&drop(&mut s, json!({"master": LINE, "page": p, "x": 4.0, "y": 4.0})));
    let there = drop(&mut s, json!({"master": LINE, "stencil": TWO, "page": p, "x": 4.0, "y": 2.0}));
    let there_id = id_of(&there);
    assert_eq!(s.document().unwrap().masters.len(), 1, "one master in the drawing");
    let length = |s: &mut Session, id| inches(s, id, "EndX") - inches(s, id, "BeginX");
    assert!(near(length(&mut s, home), 40.0 / 25.4), "the home's length");
    assert!(near(length(&mut s, there_id), 19.0 / 25.4), "this stencil's");
    assert!(near(number(&there["width"]), 19.0 / 25.4), "{there}");
    assert!(near(inches(&mut s, there_id, "LineWeight"), 0.75 / 72.0));
    assert!(!near(inches(&mut s, home, "LineWeight"), 0.75 / 72.0));
    assert_eq!(spec(LINE).layers_in(Some(TWO)), ["Connector"]);
    assert!(spec(LINE).layers_in(None).is_empty());
}

// ---- long keys ------------------------------------------------------------------------------------------------------------------------------

#[test]
fn ids_up_to_the_key_budget_resolve_everywhere_and_persist_and_a_longer_key_names_nothing() {
    let _installed = registry::install();
    let one = find_stencil(ONE).unwrap();
    for bytes in LONG_IDS {
        let id = long_id(bytes);
        assert_eq!(id.len(), bytes);
        assert_eq!(find_master(&id).map(|m| m.id), Some(id.as_str()), "{bytes}");
        assert_eq!(find_master_in(one, &id).map(|m| m.id), Some(id.as_str()), "{bytes}");
    }
    let longest = long_id(quick::MAX_KEY_BYTES);
    let over = format!("{longest}x");
    assert!(find_master(&over).is_none(), "refused, not cut to the id it starts with");
    assert!(find_master_in(one, &over).is_none());
    assert!(find_master(&long_id(129)).is_none());
    // A scoped import name past 64 bytes.
    let imported = long_id(100).replace("long", "import");
    assert_eq!(find_master_in(one, &imported).map(|m| m.id), Some(OBSERVED));
    let mut s = session();
    let p = page(&s);
    assert!(s.execute("shape.drop", &json!({"master": over, "page": p, "x": 1.0, "y": 1.0})).is_err());
    drop(&mut s, json!({"master": long_id(69), "page": p, "x": 2.0, "y": 2.0}));
    for bytes in LONG_IDS {
        run(&mut s, "stencil.add_quick", json!({"stencil": ONE, "master": long_id(bytes)}));
    }
    let dir = std::env::temp_dir().join(format!("diacraft-registry-long-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("long.vsdx");
    run(&mut s, "file.save_as", json!({"path": path.to_str().unwrap()}));
    let mut other = Session::new();
    run(&mut other, "file.open", json!({"path": path.to_str().unwrap()}));
    run(&mut other, "stencil.open", json!({"id": ONE}));
    let kept: BTreeSet<String> = group(&mut other, ONE).into_iter().collect();
    for bytes in LONG_IDS {
        assert!(kept.contains(&long_id(bytes)), "{bytes}: {kept:?}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_family_adds_nothing_to_the_cost_of_a_list_and_a_lookup_reads_one_table() {
    let _installed = registry::install();
    let mut s = session();
    find_master(OBSERVED).unwrap();
    work::reset();
    run(&mut s, "stencil.list", json!({}));
    find_master("Former Observed").unwrap();
    let c = work::counts();
    assert_eq!((c.masters, c.geometry), (0, 0), "{c:?}");
    assert_eq!(c.indexed, 0, "the index is made once: {c:?}");
}
