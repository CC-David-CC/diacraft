//! The catalogue's data held against: the keys, the identities, the units of a page and what a master of each size holds.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::HashSet;

use diacraft_doc::{Cell, CellAddr, CellName, Document, Owner, Value};

use super::{Units, catalog_of};
use crate::stencil::flowchart::FLOW_ACTIONS;
use crate::stencil::{self, MasterSpec, ensure_master_in, find_master};

fn decision() -> &'static MasterSpec {
    find_master("decision").unwrap()
}

#[test]
fn process_and_decision_alone_have_two_sizes_and_the_extras_hold_no_data() {
    // The sizes of Process and Decision are observed in both unit files; every other master's US size is not known.
    // The General batch's variants are its own (the next test), and so are the Business visual stencils' (its SV2 test)
    // and the Network batch's (its family's tests).
    let general: std::collections::BTreeSet<&str> = stencil::family_general::own_ids()
        .chain(stencil::family_business_visual::own_ids())
        .chain(stencil::family_network::own_ids())
        // The legend's parts have their two sizes (held by its family's tests).
        .chain(stencil::family_galleries::own_ids())
        .collect();
    // The five Process Improvement masters take the US size of their order table (held by its own tests), and the Building Plan masters with a
    // US size of a sample or the scale table hold it (held by its own tests), and so do the site and map masters the scale table measures
    // and the building services masters a US template page measured, and the org chart masters whose order table gives one (held
    // by the family's SV2).
    let held: Vec<&str> = stencil::all_masters()
        .filter(|m| {
            m.has_unit_sizes()
                && !general.contains(m.id)
                && !m.id.starts_with("process-improvement.")
                && !stencil::family_maps_building::owns(m.id)
                && !stencil::family_maps_site::owns(m.id)
                && !stencil::family_maps_services::owns(m.id)
                && !m.id.starts_with("orgchart")
        })
        // The engineering masters whose US size the part and assembly pages or the sample census record (held by its own tests).
        .filter(|m| !stencil::family_engineering_process::has_us_size(m.id))
        // The electrical masters take the US size their census copies give (held by its own tests).
        .filter(|m| !m.id.starts_with("ee-"))
        // The Drawing Aids masters with a census US size and the engineering Room measure of the US templates (held by its own tests).
        .filter(|m| !stencil::family_drawing_aids::owns(m.id))
        // The Raised Bed has a starting size of each unit system (held by its family's tests).
        .filter(|m| !m.id.starts_with("garden-planning."))
        // UML Class's Class takes the US size read on a US page (held by the drop size table).
        .filter(|m| m.id != "uml-class.class")
        .map(|m| m.id)
        .collect();
    assert_eq!(held, ["process", "decision"]);
    let extra = find_master("multiple_documents").unwrap();
    assert_eq!(extra.data_keys(), Vec::new(), "no extra is given invented data");
    assert!(extra.unknown().is_empty());
}

#[test]
fn the_decision_has_its_variants_and_a_master_without_a_second_reading_is_given_none() {
    assert!(decision().has_unit_sizes());
    // The General batch's variants are exactly its masters whose specs record a US size; a metric reading alone makes none: the Pentagon.
    let variants: std::collections::BTreeSet<&str> =
        stencil::family_general::own_ids().filter(|id| find_master(id).unwrap().has_unit_sizes()).collect();
    assert_eq!(variants, stencil::family_general::us_evidence(), "no master is given invented data");
    assert!(!find_master("pentagon").unwrap().has_unit_sizes());
    // (Process carries its specification's Shape Data; the extras that hold none are checked above.)
}

#[test]
fn the_two_sizes_are_the_two_the_samples_show_and_neither_is_the_other_rounded() {
    let m = decision();
    assert_eq!(m.size_in(Units::Us), (1.0, 0.75));
    assert_eq!((m.width, m.height), (1.0, 0.75), "the listed size is the US one");
    let (w, h) = m.size_in(Units::Metric);
    assert_eq!((w * 25.4, h * 25.4), (25.0, 15.0), "to the last digit");
}

#[test]
fn the_keys_hold_ids_and_row_names_and_no_displayed_word() {
    let m = decision();
    // The name is the one table's, keyed by the master's id: the catalogue holds no second one.
    assert_eq!(stencil::MASTER_NAMES.iter().filter(|(id, _)| *id == m.id).map(|(_, name)| *name).collect::<Vec<_>>(), [m.name]);
    let rows = m.data_keys();
    assert_eq!(rows.len(), 7);
    assert_eq!(
        rows[1],
        ("ProcessNumber", "master.decision.data.ProcessNumber.label".to_owned(), "master.decision.data.ProcessNumber.prompt".to_owned())
    );
    assert_eq!(m.action_keys(), FLOW_ACTIONS.iter().map(|a| (a.row, format!("master.decision.action.{}.menu", a.row))).collect::<Vec<_>>());
    let mut all: Vec<String> = rows.into_iter().flat_map(|(_, a, b)| [a, b]).collect();
    all.extend(m.action_keys().into_iter().map(|(_, k)| k));
    assert_eq!(all.iter().collect::<HashSet<_>>().len(), all.len(), "every key names one thing");
    assert!(all.iter().all(|k| k.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'_' || b == b'-')), "{all:?}");
}

#[test]
fn what_nobody_knows_is_said_and_not_made_up() {
    let unknown = decision().unknown();
    for word in ["default values", "prompts", "resize rows", "Resize with Text", "US file"] {
        assert!(unknown.iter().any(|u| u.contains(word)), "{word} in {unknown:?}");
    }
    let catalog = catalog_of(decision()).unwrap();
    assert!(catalog.data.iter().all(|f| f.value.is_empty() && f.prompt.is_empty()));
    assert!(catalog.actions.iter().filter(|a| a.action.is_none()).count() == 2);
    assert_eq!(catalog.layers, ["Flowchart"]);
}

#[test]
fn each_size_has_its_own_identity_and_a_master_of_one_size_has_one() {
    let m = decision();
    let (us, metric) = (m.guid_for(Units::Us), m.guid_for(Units::Metric));
    assert_eq!(us, "{D1AC0002-0001-4000-8000-000000000002}");
    assert_eq!(metric, "{D1AC0002-0002-4000-8000-000000000002}");
    assert_eq!(m.identities(), [us, metric.clone()]);
    let others: HashSet<String> = stencil::all_masters().flat_map(MasterSpec::identities).collect();
    let all: usize = stencil::all_masters().map(|m| m.identities().len()).sum();
    assert_eq!(others.len(), all, "no identity is two masters'");
    let data = find_master("data").unwrap();
    assert_eq!(data.guid_for(Units::Metric), data.guid(), "a master with one size has one identity");
    assert_eq!(data.identities(), [data.guid()]);
    assert_eq!(stencil::stencil_of_guid(&metric), Some(stencil::FLOWCHART_ID));
}

/// No compatibility with older DiaCraft before 1.0.0 (owner, 2026-12-05): a drawing's master under an identity only an older build wrote is no master of DiaCraft's.
#[test]
fn a_master_under_an_identity_only_an_older_build_wrote_is_foreign() {
    for (old, what) in [
        ("{D1AC0002-0000-4000-8000-000000000002}", "the Decision before its US and metric sizes"),
        ("{D1AC0009-0000-4000-8000-000000000001}", "the UML Class before it was a list"),
        ("{D1AC0004-0000-4000-8000-000000000008}", "the generic Ribbon"),
        ("{D1AC0001-0000-4000-8000-000000000008}", "the Pentagon of 0.2.5"),
        ("{D1AC000F-0000-4000-8000-000000000001}", "the BPMN Task of 0.2.5"),
    ] {
        assert_eq!(stencil::stencil_of_guid(old), None, "{what}");
        let mut master = diacraft_doc::Master::default();
        master.raw.push("BaseID", old);
        assert!(stencil::builtin_of_master(&master).is_none(), "{what}");
    }
}

fn page_unit(unit: Option<&str>, paper: Option<&str>) -> Document {
    let mut doc = Document::new_blank();
    let page = std::sync::Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let sheet = std::sync::Arc::make_mut(&mut page.sheet);
    for (name, unit) in [("DrawingScale", unit), ("PageScale", paper)] {
        sheet.cells.remove(&CellName::new(name));
        if let Some(unit) = unit {
            sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_text("1")).with_unit(unit));
        }
    }
    doc
}

#[test]
fn a_page_is_metric_when_its_drawing_scale_shows_a_metric_length() {
    for unit in ["MM", "mm", "CM", "M", "KM"] {
        assert_eq!(Units::of_page(&page_unit(Some(unit), Some("IN")), 1), Units::Metric, "{unit}");
    }
    for unit in ["IN", "IN_F", "FT", "YD", "MI", "PT", "NM", "DL", "garbage", "", "DEG"] {
        assert_eq!(Units::of_page(&page_unit(Some(unit), None), 1), Units::Us, "{unit}");
    }
    // The page scale's unit speaks where the drawing scale says nothing, and nothing at all is US.
    assert_eq!(Units::of_page(&page_unit(None, Some("MM")), 1), Units::Metric);
    assert_eq!(Units::of_page(&page_unit(None, None), 1), Units::Us);
    assert_eq!(Units::of_page(&page_unit(Some("DL"), Some("CM")), 1), Units::Metric, "a drawing scale of no stated length is passed over");
    assert_eq!(Units::of_page(&Document::new_blank(), 99), Units::Us);
    assert_eq!(Units::of_drawing(None), Units::Us);
    assert_eq!(Units::of_drawing(Some(&page_unit(Some("MM"), None))), Units::Metric);
}

#[test]
fn the_drawings_units_are_those_of_its_first_page_that_is_no_background() {
    let mut doc = page_unit(Some("MM"), None);
    doc.add_page(None).unwrap();
    std::sync::Arc::make_mut(doc.pages.get_mut(0).unwrap()).background = true;
    assert_eq!(Units::of_drawing(Some(&doc)), Units::Us);
}

#[test]
fn a_master_of_each_size_holds_its_units_its_exact_size_its_rows_and_its_menu() {
    for (units, unit, size) in [(Units::Us, "IN", (1.0, 0.75)), (Units::Metric, "MM", (25.0 / 25.4, 15.0 / 25.4))] {
        let mut doc = Document::new_blank();
        let id = ensure_master_in(&mut doc, decision(), units).unwrap();
        assert_eq!(ensure_master_in(&mut doc, decision(), units).unwrap(), id, "copied once");
        let master = doc.master(id).unwrap();
        assert_eq!(master.raw.get("Prompt"), None, "no prompt is known, so none is written");
        // The `UniqueID` is a GUID of its own, and the identity of the size is the `BaseID`'s.
        assert_ne!(master.unique_id.as_deref(), Some(decision().guid_for(units).as_str()));
        assert_eq!(master.raw.get("BaseID"), Some(decision().guid_for(units).as_str()));
        for name in ["PageWidth", "PageHeight"] {
            assert_eq!(master.sheet.cell(name).unwrap().unit.as_deref(), Some(unit), "{units:?} {name}");
        }
        let shape = master.shapes.get(0).unwrap();
        for (name, want) in [("Width", size.0), ("Height", size.1)] {
            let cell = shape.sheet.cell(name).unwrap();
            assert_eq!(cell.unit.as_deref(), Some(unit), "{units:?} {name}");
            assert_eq!(cell.value.as_ref().and_then(Value::number), Some(want), "{units:?} {name}: every digit");
        }
        let property = shape.sheet.sections.iter().find(|s| s.name.as_str() == "Property").unwrap();
        assert_eq!(property.rows.len(), 7);
        let actions = shape.sheet.sections.iter().find(|s| s.name.as_str() == "Actions").unwrap();
        assert_eq!(actions.rows.len(), 3);
        // Every cached value agrees with the size to the last digits, the metric ones too.
        for (name, of) in [("PinX", size.0 / 2.0), ("LocPinX", size.0 / 2.0), ("PinY", size.1 / 2.0), ("LocPinY", size.1 / 2.0)] {
            let got = shape.sheet.cell(name).and_then(|c| c.value.as_ref()).and_then(Value::number).unwrap();
            assert!((got - of).abs() < 1e-14, "{units:?} {name}: {got} for {of}");
        }
        let on_master = |row: &str, cell: &str| {
            let address = CellAddr::in_row("Actions", None, diacraft_doc::RowKey::name(row), cell);
            let at = diacraft_doc::ShapeRef::top(Owner::Master(id), 0);
            diacraft_doc::Resolver::new(&doc).resolve(&diacraft_doc::SheetRef::Shape(at), &address).and_then(|r| r.value.cell.cloned())
        };
        assert_eq!(on_master("Row_1", "Menu").unwrap().value.unwrap().text(), "%Properties");
        assert!(on_master("SetDefaultSize", "Action").is_none(), "no formula: the restore is a command of ours");
        // Both resize rows are hidden on a fresh drop, and neither is disabled.
        for row in ["SetDefaultSize", "ResizeWithText"] {
            assert_eq!(on_master(row, "Invisible").unwrap().value.unwrap().text(), "1", "{row}");
            assert!(on_master(row, "Disabled").is_none(), "{row}");
        }
        doc.validate().unwrap();
    }
}
