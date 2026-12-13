//! A series past the first 256 through commands and files, and the identities an older drawing holds.
//!
//! The high series are the opt-in synthetic families `synthetic::install_high_series` puts in place of the shipped catalogue: series 255, 256 and 65,535, each with masters at ordinals 1 and 2.
//! Every package is made by the engine's own writer or the testkit's builder; no file from another application is used (AGENTS.md).

use diacraft_engine::Session;
use diacraft_engine::stencil::builtin_stencil;
use diacraft_engine::stencil::synthetic::{self, HIGH_FAMILIES};
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape};
use serde_json::json;

use crate::stencil_open::{Dir, box_cells};
use crate::{check_session, run};

/// The identity of each fixture master: the series 255, 256 and 65,535 in the order of [`HIGH_FAMILIES`], each with the ordinals 1 and 2.
const EXPECTED: [&str; 6] = [
    "{D1AC00FF-0000-4000-8000-000000000001}",
    "{D1AC00FF-0000-4000-8000-000000000002}",
    "{D1AC0100-0000-4000-8000-000000000001}",
    "{D1AC0100-0000-4000-8000-000000000002}",
    "{D1ACFFFF-0000-4000-8000-000000000001}",
    "{D1ACFFFF-0000-4000-8000-000000000002}",
];

/// The fixture masters, in the order of [`EXPECTED`].
fn fixtures() -> Vec<(&'static str, &'static str)> {
    HIGH_FAMILIES
        .iter()
        .flat_map(|family| builtin_stencil(family).unwrap_or_else(|| panic!("no stencil {family}")).masters().iter().map(move |m| (*family, m.id)))
        .collect()
}

/// `(UniqueID, BaseID)` of every master of the drawing, in the drawing's order.
fn identities(s: &Session) -> Vec<(String, String)> {
    s.document()
        .unwrap()
        .masters
        .iter()
        .map(|m| (m.unique_id.as_deref().unwrap_or_default().to_owned(), m.raw.get("BaseID").unwrap_or_default().to_owned()))
        .collect()
}

/// Drops every fixture master twice on the first page, at places of its own.
fn drop_each_twice(s: &mut Session) {
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    for (at, (family, master)) in fixtures().into_iter().enumerate() {
        for copy in 0..2 {
            let (x, y) = (1.0 + at as f64 * 1.25, 1.0 + f64::from(copy) * 1.5);
            run(s, "shape.drop", json!({ "master": master, "stencil": family, "page": page, "x": x, "y": y }));
        }
    }
}

/// The `BaseID`s of [`identities`]: a master's identity (its `UniqueID` is a GUID of its own `stencil/unique.rs`).
fn bases(identities: &[(String, String)]) -> Vec<&str> {
    identities.iter().map(|(_, base)| base.as_str()).collect()
}

#[test]
fn series_255_256_and_65535_drop_save_and_reopen_as_masters_of_their_own_that_a_new_drop_finds_again() {
    let _installed = synthetic::install_high_series();
    for extension in ["diacraft", "vsdx", "odg"] {
        let dir = Dir::new();
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({}));
        drop_each_twice(&mut s);
        let made = identities(&s);
        assert_eq!(bases(&made), EXPECTED, "{extension}: one master for each, whatever the ordinal two series share");
        assert!(made.iter().all(|(unique, base)| unique != base), "{extension}: each made with a UniqueID of its own: {made:?}");
        let masters_of_shapes: Vec<Option<u32>> = s.document().unwrap().pages.get(0).unwrap().shapes.iter().map(|x| x.master).collect();
        let path = dir.path(&format!("series.{extension}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({ "path": path }));
        assert_eq!(identities(&again), made, "{extension}: the file keeps every identity");
        assert_eq!(
            again.document().unwrap().pages.get(0).unwrap().shapes.iter().map(|x| x.master).collect::<Vec<_>>(),
            masters_of_shapes,
            "{extension}: every shape keeps its master"
        );
        drop_each_twice(&mut again);
        assert_eq!(identities(&again), made, "{extension}: no master is added by a drop after the reopen");
        check_session(&again).unwrap();
    }
}

#[test]
fn a_drawing_with_masters_of_a_high_series_and_no_list_opens_their_stencils() {
    // No DiaCraft stencil list: the stencils come from the masters' identities.
    let _installed = synthetic::install_high_series();
    let dir = Dir::new();
    let masters = ["{D1AC0100-0000-4000-8000-000000000001}", "{D1ACFFFF-0000-4000-8000-000000000002}"];
    let mut package = VsdxBuilder::new();
    for (at, guid) in masters.iter().enumerate() {
        let id = u32::try_from(at + 1).unwrap();
        package = package
            .master(MasterSpec::new(id, "High").attrs(&format!(r#" UniqueID="{guid}" BaseID="{guid}""#)).shapes(&shape(5, &box_cells(1.0, 0.75))));
    }
    let instance = r#"<Shape ID="1" Type="Shape" Master="1"><Cell N="PinX" V="3"/><Cell N="PinY" V="4"/></Shape>"#;
    let path = dir.write("high.vsdx", &package.page(PageSpec::new(0, "Page-1").shapes(instance)).build());
    let mut s = Session::isolated();
    let opened = run(&mut s, "file.open", json!({ "path": path }));
    let ids: Vec<&str> = opened["stencils"]["open"].as_array().unwrap().iter().filter_map(|v| v.as_str()).collect();
    assert_eq!(ids, ["syn-hi-0100", "syn-hi-ffff"], "the stencils of the two masters, in the catalogue's order, and no other");
}

/// Drawings of earlier builds hold the identities as text; a drop of the same master finds the drawing's own and adds none. A master renewed (Data
/// and the UML Actor here) writes a new identity and keeps none of before, so a drop of it adds the new master and leaves the drawing's own.
#[test]
fn a_drawing_with_the_identities_of_before_gets_no_second_master() {
    let held = [
        ("rectangle", "{D1AC0001-0000-4000-8000-000000000001}"),
        ("data", "{D1AC0002-0000-4000-8000-000000000004}"),
        ("uml-usecase.actor", "{D1AC000A-0000-4000-8000-000000000001}"),
        ("embellishments.tide-spandrel", "{D1AC0028-0000-4000-8000-000000000001}"),
    ];
    let renewed = [("data", "{D1AC0002-0000-4000-8000-000000000019}"), ("uml-usecase.actor", "{D1AC000A-0000-4000-8000-000000000019}")];
    let dir = Dir::new();
    let mut package = VsdxBuilder::new();
    for (at, (_, guid)) in held.iter().enumerate() {
        let id = u32::try_from(at + 1).unwrap();
        package = package
            .master(MasterSpec::new(id, "Older").attrs(&format!(r#" UniqueID="{guid}" BaseID="{guid}""#)).shapes(&shape(5, &box_cells(1.0, 0.75))));
    }
    let path = dir.write("older.vsdx", &package.page(PageSpec::new(0, "Page-1")).build());
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    let before = identities(&s);
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    for (at, (master, _)) in held.iter().enumerate().skip(1) {
        let answer = run(&mut s, "shape.drop", json!({ "master": master, "page": page, "x": 2.0 + at as f64, "y": 3.0 }));
        let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
        let shape_master = s.document().unwrap().pages.get(0).unwrap().shapes.iter().find(|x| x.id == id).unwrap().master;
        let own = Some(u32::try_from(at + 1).unwrap());
        if renewed.iter().any(|(id, _)| id == master) {
            assert_ne!(shape_master, own, "{master}: the master of before is not taken for it");
        } else {
            assert_eq!(shape_master, own, "{master}: the drawing's own master is used");
        }
    }
    let with_renewed = identities(&s);
    assert_eq!(with_renewed[..before.len()], before[..], "the masters of before are unchanged");
    assert_eq!(bases(&with_renewed[before.len()..]), renewed.map(|(_, guid)| guid), "one new master for each renewed one, and none for the rest");
    // Basic Shapes' Rectangle has an identity for each units now: the drawing's master of before stays as it was, with the shapes it drew, and a drop adds the page's own.
    run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": page, "x": 2.0, "y": 6.0 }));
    let after = identities(&s);
    assert_eq!(after[..with_renewed.len()], with_renewed[..], "the masters of before are unchanged");
    let units = "{D1AC0001-0001-4000-8000-000000000001}";
    assert_eq!(bases(&after[with_renewed.len()..]), [units], "the US page's own master");
}

/// Process gained a size for each unit system after those builds, so a drop beside their master copies the master of the page's units and leaves theirs as it was.
#[test]
fn a_process_of_before_the_unit_sizes_stays_and_the_drop_copies_the_master_of_the_pages_units() {
    let old = "{D1AC0002-0000-4000-8000-000000000001}";
    let dir = Dir::new();
    let package = VsdxBuilder::new()
        .master(MasterSpec::new(1, "Older").attrs(&format!(r#" UniqueID="{old}" BaseID="{old}""#)).shapes(&shape(5, &box_cells(1.0, 0.75))));
    let path = dir.write("older.vsdx", &package.page(PageSpec::new(0, "Page-1")).build());
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    let before = identities(&s);
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    let answer = run(&mut s, "shape.drop", json!({ "master": "process", "page": page, "x": 2.0, "y": 3.0 }));
    let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    let doc = s.document().unwrap();
    let held = doc.pages.get(0).unwrap().shapes.iter().find(|x| x.id == id).unwrap().master.unwrap();
    assert_ne!(held, 1, "the drop's master is the one of the page's units");
    assert_eq!(doc.master(held).unwrap().raw.get("BaseID"), Some("{D1AC0002-0001-4000-8000-000000000001}"));
    let after = identities(&s);
    assert_eq!(after.len(), before.len() + 1);
    assert!(before.iter().all(|kept| after.contains(kept)), "the drawing's own master is as it was");
}
