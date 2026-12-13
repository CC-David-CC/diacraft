//! The family's own tests: the identities the masters of the first batches keep, the catalogue against the specs' facts, and every declared menu effect run from the shortcut
//! menu of a real drop, one undo step each. The commands a person and a program use are tested in `crates/engine/tests/it/software_notation.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use diacraft_doc::{CellAddr, Owner, Resolver, RowKey, SheetRef};
use serde_json::{Value, json};

use super::facts::{FACTS, LOOKS};
use super::tables::CATALOG;
use crate::Session;
use crate::stencil::catalogue;
use crate::stencil::meta::Sizes;

/// The identities of the masters of the first batches on the base of the task (`d1369ceb9`): `(id, series, ordinal)`. A drawing names a master by the GUID they make.
const KEPT: [(&str, u16, u16); 60] = [
    // Class, Interface and Enumeration left ordinals 1 to 3 when they became lists (owner ruling 2026-12-03): the old identities name no master
    // (`uml_class::tests::each_classifier_has_one_identity_and_the_one_of_before_the_lists_names_nothing`).
    ("uml-class.class", 9, 20),
    ("uml-class.interface", 9, 21),
    ("uml-class.enumeration", 9, 22),
    ("uml-class.package", 9, 4),
    ("uml-class.data-type", 9, 5),
    ("uml-class.object", 9, 6),
    ("uml-class.note", 9, 7),
    ("uml-class.association", 9, 8),
    ("uml-class.directed-association", 9, 9),
    ("uml-class.aggregation", 9, 10),
    ("uml-class.composition", 9, 11),
    ("uml-class.generalization", 9, 12),
    ("uml-class.realization", 9, 13),
    ("uml-class.dependency", 9, 14),
    ("uml-class.note-link", 9, 15),
    ("uml-usecase.actor", 10, 1),
    ("uml-usecase.use-case", 10, 2),
    ("uml-usecase.subject", 10, 3),
    ("uml-usecase.note", 10, 4),
    ("uml-usecase.association", 10, 5),
    ("uml-usecase.include", 10, 6),
    ("uml-usecase.extend", 10, 7),
    ("uml-usecase.generalization", 10, 8),
    ("uml-usecase.note-link", 10, 9),
    ("uml-sequence.lifeline", 11, 1),
    ("uml-sequence.actor-lifeline", 11, 2),
    ("uml-sequence.activation", 11, 3),
    ("uml-sequence.fragment", 11, 4),
    ("uml-sequence.destruction", 11, 5),
    ("uml-sequence.operand-separator", 11, 6),
    ("uml-sequence.interaction-use", 11, 7),
    ("uml-sequence.note", 11, 8),
    ("uml-sequence.message", 11, 9),
    ("uml-sequence.async-message", 11, 10),
    ("uml-sequence.reply-message", 11, 11),
    ("uml-sequence.create-message", 11, 12),
    ("uml-sequence.self-message", 11, 13),
    ("uml-sequence.note-link", 11, 14),
    ("crows-foot.entity", 20, 1),
    ("crows-foot.entity-with-keys", 20, 2),
    ("crows-foot.note", 20, 3),
    ("crows-foot.relationship", 20, 4),
    ("crows-foot.one-to-one", 20, 5),
    ("crows-foot.one-to-many", 20, 6),
    ("crows-foot.many-to-many", 20, 7),
    ("crows-foot.note-link", 20, 8),
    ("chen.entity", 21, 1),
    ("chen.relationship", 21, 2),
    ("chen.attribute", 21, 3),
    ("chen.key-attribute", 21, 4),
    ("chen.weak-entity", 21, 5),
    ("chen.associative-entity", 21, 6),
    ("chen.identifying-relationship", 21, 7),
    ("chen.multivalued-attribute", 21, 8),
    ("chen.derived-attribute", 21, 9),
    ("chen.link", 21, 10),
    ("chen.total-participation", 21, 11),
    ("gane-sarson.interface", 6, 1),
    ("gane-sarson.process", 6, 2),
    ("gane-sarson.data-store", 6, 3),
];

/// A master's series and ordinal are its place in the family's tables, and the GUID it writes too, but for a master renewed, whose new GUID `catalogue_tests::renewed`
/// holds.
#[test]
fn every_master_of_the_first_batches_keeps_its_id_series_ordinal_and_guid() {
    for (id, series, ordinal) in KEPT {
        let master = catalogue::current().find_exact(id).unwrap_or_else(|| panic!("{id} is still a master"));
        assert_eq!(master.identity, (series, ordinal), "{id} keeps its identity");
        if master.written_identity() == master.identity {
            assert_eq!(master.guid(), format!("{{D1AC{series:04X}-0000-4000-8000-{ordinal:012X}}}"), "{id} keeps its GUID");
        }
    }
    let flow = catalogue::current().find_exact("gane-sarson.data-flow").unwrap();
    assert_eq!(flow.identity, (6, 4), "the Data Flow keeps its identity");
}

#[test]
fn the_catalogue_holds_each_masters_metric_size_and_point_count_as_its_facts_say() {
    for facts in &FACTS {
        let master = catalogue::current().find_exact(facts.id).unwrap_or_else(|| panic!("{} is a master", facts.id));
        let catalog = CATALOG
            .iter()
            .find(|(identity, _)| *identity == master.identity)
            .map(|(_, c)| *c)
            .unwrap_or_else(|| panic!("{} is catalogued", facts.id));
        let size = match catalog.sizes {
            Sizes::Observed { us: None, metric: Some(size) } => size,
            // UML Class's Class was read in US units too, so it is a master for each unit system.
            Sizes::Variants { metric, .. } if facts.id == "uml-class.class" => metric,
            _ => panic!("{}: one observed metric size", facts.id),
        };
        assert!((size.width * 25.4 - facts.metric_mm.0).abs() < 0.01, "{}: width", facts.id);
        assert_eq!(catalog.points, crate::stencil::meta::Points::Observed(u16::try_from(facts.points.len()).unwrap()), "{}: points", facts.id);
        assert_eq!(master.points.len(), facts.points.len(), "{}: the descriptor holds the points the window previews", facts.id);
    }
    assert_eq!(FACTS.len(), 170);
    assert_eq!(LOOKS.len(), FACTS.len());
}

fn session() -> Session {
    let mut s = Session::new();
    s.execute("file.new", &json!({"units": "metric"})).unwrap();
    s
}

fn run(s: &mut Session, command: &str, params: Value) -> Value {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
}

fn undo_len(s: &Session) -> usize {
    s.history().map_or(0, |h| h.undo_len())
}

/// The cell `name` of the shape `id` on page 1, worked out, as a number.
fn number(s: &Session, id: u32, addr: &CellAddr) -> Option<f64> {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id)?;
    Resolver::new(doc).resolve(&SheetRef::Shape(at), addr).and_then(|r| r.value.cell?.value.as_ref()?.number())
}

fn formula(s: &Session, id: u32, cell: &str) -> String {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let shape = doc.shape(&at).unwrap();
    shape.sheet.cell(cell).and_then(|c| c.formula.text().map(str::to_owned)).unwrap_or_default()
}

/// The worked radius of the first corner of a rounded outline: its first row leaves the box's bottom left corner at that distance along the bottom.
fn corner_radius(s: &Session, id: u32) -> f64 {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    Resolver::new(doc)
        .resolve(&SheetRef::Shape(at), &CellAddr::in_row("Geometry", Some(0), RowKey::Ix(1), "X"))
        .unwrap()
        .value
        .cell
        .unwrap()
        .value
        .as_ref()
        .unwrap()
        .number()
        .unwrap()
}

#[test]
fn a_rounded_masters_corners_follow_its_rounding_cell_and_zero_gives_square_corners() {
    let mut s = session();
    let id = u32::try_from(
        run(&mut s, "shape.drop", json!({"stencil": "gane-sarson", "master": "gane-sarson.process", "x": 4.0, "y": 4.0, "page": 1}))["id"]
            .as_u64()
            .unwrap(),
    )
    .unwrap();
    let rounding = CellAddr::direct("Rounding");
    let own = corner_radius(&s, id);
    assert!(own > 0.0, "the master draws rounded corners: {own}");
    run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "Rounding", "formula": "0"}));
    assert_eq!(corner_radius(&s, id), 0.0, "Rounding 0 gives square corners: no arc bulges past the box corner");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(number(&s, id, &rounding), Some(own), "the Rounding cell is the master's own again");
    assert_eq!(corner_radius(&s, id), own, "at the master's own rounding the outline is the one it had");
}

#[test]
fn every_declared_menu_effect_runs_from_the_shortcut_menu_of_a_real_drop_in_one_undo_step() {
    let mut ran = 0;
    for (facts, look) in FACTS.iter().zip(LOOKS.iter()) {
        let master = catalogue::current().find_exact(facts.id).unwrap();
        let Some(catalog) = CATALOG.iter().find(|(identity, _)| *identity == master.identity).map(|(_, c)| *c) else { continue };
        // A row the master hides or greys is refused, as every such row is: the ones a person can choose are run.
        for row in catalog
            .actions
            .iter()
            .filter(|r| r.does.is_some() && r.invisible == crate::stencil::look::Flag::Off && r.disabled == crate::stencil::look::Flag::Off)
        {
            let mut s = session();
            let id = u32::try_from(
                run(&mut s, "shape.drop", json!({"stencil": look.stencil, "master": facts.id, "x": 4.0, "y": 4.0, "page": 1}))["id"]
                    .as_u64()
                    .unwrap(),
            )
            .unwrap();
            let before = undo_len(&s);
            let snapshot = s.document().cloned();
            let answer = run(&mut s, "shape.run_action", json!({"id": id, "page": 1, "row": row.row}));
            let after = undo_len(&s);
            assert!(after <= before + 1, "{} {}: one undo step at most", facts.id, row.row);
            if after == before + 1 {
                run(&mut s, "edit.undo", json!({}));
                assert_eq!(s.document().cloned(), snapshot, "{} {}: one undo puts the drawing back", facts.id, row.row);
            } else {
                assert_eq!(answer["changed"], false, "{} {}: a run that records no step changes nothing", facts.id, row.row);
            }
            ran += 1;
        }
    }
    assert!(ran >= 60, "the declared effects are run: {ran}");
}

#[test]
fn set_connector_type_turns_an_association_into_a_composition_with_the_filled_diamond_and_moves_the_tick() {
    let mut s = session();
    let id = u32::try_from(
        run(&mut s, "shape.drop", json!({"stencil": "uml-class", "master": "uml-class.association", "x": 4.0, "y": 4.0, "page": 1}))["id"]
            .as_u64()
            .unwrap(),
    )
    .unwrap();
    let tick = |s: &Session, row: &str| number(s, id, &CellAddr::in_row("Actions", None, RowKey::name(row), "Checked"));
    assert_eq!(tick(&s, "Row_4"), Some(1.0), "Association is checked on drop");
    let before = undo_len(&s);
    run(&mut s, "shape.run_action", json!({"id": id, "page": 1, "row": "Row_5"}));
    assert_eq!(undo_len(&s), before + 1, "one undo step");
    assert!(formula(&s, id, "BeginArrow").starts_with("USE("), "the begin is the filled diamond: {}", formula(&s, id, "BeginArrow"));
    let doc = s.document().unwrap();
    assert!(doc.masters.iter().any(|m| m.name_u.as_deref() == Some("Filled Diamond")), "the line end's master is brought into the drawing");
    assert_eq!(tick(&s, "Row_5"), Some(1.0), "Composition is checked");
    assert_eq!(tick(&s, "Row_4"), Some(0.0), "Association is not");
    run(&mut s, "shape.run_action", json!({"id": id, "page": 1, "row": "Row_9"}));
    assert_eq!(number(&s, id, &CellAddr::direct("EndArrow")), Some(14.0), "Realization ends in the hollow triangle");
    assert_eq!(number(&s, id, &CellAddr::direct("LinePattern")), Some(2.0), "Realization is dashed");
}

#[test]
fn uu_v2_an_association_set_to_include_is_dashed_with_the_include_end_and_keyword_and_one_undo_puts_it_back() {
    let mut s = session();
    let id = u32::try_from(
        run(&mut s, "shape.drop", json!({"stencil": "uml-usecase", "master": "uml-usecase.association", "x": 4.0, "y": 4.0, "page": 1}))["id"]
            .as_u64()
            .unwrap(),
    )
    .unwrap();
    let snapshot = s.document().cloned();
    let doc = s.document().unwrap();
    let rows: Vec<String> = Resolver::new(doc)
        .effective_rows(&SheetRef::Shape(doc.find_shape(Owner::Page(1), id).unwrap()), &diacraft_doc::SectionKey::new("Actions", None))
        .unwrap_or_default()
        .into_iter()
        .filter_map(|r| if let RowKey::Name(n) = r.key { Some(n.to_string()) } else { None })
        .collect();
    assert!(rows.iter().any(|r| r == "Row_6"), "the Association lists its rows: {rows:?}");
    // The Association's flyout holds Association, Generalization and Dependency (M11): Dependency is row 6.
    run(&mut s, "shape.run_action", json!({"id": id, "page": 1, "row": "Row_6"}));
    assert_eq!(number(&s, id, &CellAddr::direct("LinePattern")), Some(2.0));
    assert_eq!(number(&s, id, &CellAddr::direct("EndArrow")), Some(12.0));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(s.document().cloned(), snapshot, "one undo puts the Association back");
}

#[test]
fn a_chen_entity_turned_weak_draws_its_inner_rectangle_and_turned_back_hides_it() {
    let mut s = session();
    let id = u32::try_from(
        run(&mut s, "shape.drop", json!({"stencil": "chen", "master": "chen.entity", "x": 4.0, "y": 4.0, "page": 1}))["id"].as_u64().unwrap(),
    )
    .unwrap();
    let hidden = |s: &Session| number(s, id, &CellAddr::in_section("Geometry", Some(1), "NoShow"));
    assert_eq!(hidden(&s), Some(1.0), "an entity's inner rectangle is hidden");
    run(&mut s, "shape.run_action", json!({"id": id, "page": 1, "row": "Row_1"}));
    assert_eq!(hidden(&s), Some(0.0), "Set Weak Entity shows it");
    assert_eq!(number(&s, id, &CellAddr::in_row("Actions", None, RowKey::name("Row_1"), "Checked")), Some(1.0), "and ticks the item");
    run(&mut s, "shape.run_action", json!({"id": id, "page": 1, "row": "Row_1"}));
    assert_eq!(hidden(&s), Some(1.0), "a second run hides it again");
}
