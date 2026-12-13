//! The owner's rulings of 2026-12-05, 12:15, 14:28 and 14:43 UTC: the 119 masters 0.2.5 shipped that 0.2.6 changed under their identities
//! take new ones, the next free ordinals of their series, and keep none of the old. A drop into a drawing that holds the master of 0.2.5 adds this version's master beside it, and the shapes of
//! 0.2.5 stay as they were. The table below is the spec's, so that it holds the list the catalogue renews them by.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_doc::{Document, Master, RawAttrs};
use serde_json::json;

use super::*;

/// `(stencil, id, series, the ordinal 0.2.5 wrote, the BaseID written now)`: the two tables, in their order.
const CAT_R16: [(&str, &str, u16, u16, &str); 105] = [
    ("flowchart", "terminator", 2, 3, "{D1AC0002-0000-4000-8000-000000000018}"),
    ("flowchart", "data", 2, 4, "{D1AC0002-0000-4000-8000-000000000019}"),
    ("flowchart", "document", 2, 5, "{D1AC0002-0000-4000-8000-00000000001A}"),
    ("flowchart", "predefined_process", 2, 7, "{D1AC0002-0000-4000-8000-00000000001B}"),
    ("flowchart", "on_page_reference", 2, 11, "{D1AC0002-0000-4000-8000-00000000001C}"),
    ("flowchart", "off_page_reference", 2, 12, "{D1AC0002-0000-4000-8000-00000000001D}"),
    ("flowchart", "database", 2, 13, "{D1AC0002-0000-4000-8000-00000000001E}"),
    ("arrows", "arrows.bent", 5, 8, "{D1AC0005-0000-4000-8000-000000000024}"),
    ("gane-sarson", "gane-sarson.interface", 6, 1, "{D1AC0006-0000-4000-8000-000000000005}"),
    ("gane-sarson", "gane-sarson.process", 6, 2, "{D1AC0006-0000-4000-8000-000000000006}"),
    ("gane-sarson", "gane-sarson.data-store", 6, 3, "{D1AC0006-0000-4000-8000-000000000007}"),
    ("gane-sarson", "gane-sarson.data-flow", 6, 4, "{D1AC0006-0000-4000-8000-000000000008}"),
    ("cross-functional", "xfunc.swimlane", 7, 1, "{D1AC0007-0000-4000-8000-000000000008}"),
    ("cross-functional", "xfunc.separator", 7, 2, "{D1AC0007-0000-4000-8000-000000000009}"),
    ("uml-class", "uml-class.package", 9, 4, "{D1AC0009-0000-4000-8000-000000000017}"),
    ("uml-class", "uml-class.note", 9, 7, "{D1AC0009-0000-4000-8000-000000000018}"),
    ("uml-class", "uml-class.association", 9, 8, "{D1AC0009-0000-4000-8000-000000000019}"),
    ("uml-class", "uml-class.directed-association", 9, 9, "{D1AC0009-0000-4000-8000-00000000001A}"),
    ("uml-class", "uml-class.aggregation", 9, 10, "{D1AC0009-0000-4000-8000-00000000001B}"),
    ("uml-class", "uml-class.composition", 9, 11, "{D1AC0009-0000-4000-8000-00000000001C}"),
    ("uml-class", "uml-class.generalization", 9, 12, "{D1AC0009-0000-4000-8000-00000000001D}"),
    ("uml-class", "uml-class.realization", 9, 13, "{D1AC0009-0000-4000-8000-00000000001E}"),
    ("uml-class", "uml-class.dependency", 9, 14, "{D1AC0009-0000-4000-8000-00000000001F}"),
    ("uml-usecase", "uml-usecase.actor", 10, 1, "{D1AC000A-0000-4000-8000-00000000000B}"),
    ("uml-usecase", "uml-usecase.use-case", 10, 2, "{D1AC000A-0000-4000-8000-00000000000C}"),
    ("uml-usecase", "uml-usecase.subject", 10, 3, "{D1AC000A-0000-4000-8000-00000000000D}"),
    ("uml-usecase", "uml-usecase.association", 10, 5, "{D1AC000A-0000-4000-8000-00000000000E}"),
    ("uml-usecase", "uml-usecase.include", 10, 6, "{D1AC000A-0000-4000-8000-00000000000F}"),
    ("uml-usecase", "uml-usecase.extend", 10, 7, "{D1AC000A-0000-4000-8000-000000000010}"),
    ("uml-usecase", "uml-usecase.generalization", 10, 8, "{D1AC000A-0000-4000-8000-000000000011}"),
    ("uml-sequence", "uml-sequence.lifeline", 11, 1, "{D1AC000B-0000-4000-8000-000000000014}"),
    ("uml-sequence", "uml-sequence.actor-lifeline", 11, 2, "{D1AC000B-0000-4000-8000-000000000015}"),
    ("uml-sequence", "uml-sequence.activation", 11, 3, "{D1AC000B-0000-4000-8000-000000000016}"),
    ("uml-sequence", "uml-sequence.message", 11, 9, "{D1AC000B-0000-4000-8000-000000000017}"),
    ("uml-sequence", "uml-sequence.async-message", 11, 10, "{D1AC000B-0000-4000-8000-000000000018}"),
    ("uml-sequence", "uml-sequence.reply-message", 11, 11, "{D1AC000B-0000-4000-8000-000000000019}"),
    ("uml-sequence", "uml-sequence.self-message", 11, 13, "{D1AC000B-0000-4000-8000-00000000001A}"),
    ("network", "network.modem", 17, 7, "{D1AC0011-0000-4000-8000-000000000025}"),
    ("network", "network.comm-link", 17, 11, "{D1AC0011-0000-4000-8000-000000000026}"),
    ("crows-foot", "crows-foot.entity", 20, 1, "{D1AC0014-0000-4000-8000-00000000000D}"),
    ("crows-foot", "crows-foot.relationship", 20, 4, "{D1AC0014-0000-4000-8000-00000000000E}"),
    ("chen", "chen.entity", 21, 1, "{D1AC0015-0000-4000-8000-00000000000C}"),
    ("chen", "chen.relationship", 21, 2, "{D1AC0015-0000-4000-8000-00000000000D}"),
    ("chen", "chen.attribute", 21, 3, "{D1AC0015-0000-4000-8000-00000000000E}"),
    ("chen", "chen.key-attribute", 21, 4, "{D1AC0015-0000-4000-8000-00000000000F}"),
    ("chen", "chen.weak-entity", 21, 5, "{D1AC0015-0000-4000-8000-000000000010}"),
    ("chen", "chen.associative-entity", 21, 6, "{D1AC0015-0000-4000-8000-000000000011}"),
    ("chen", "chen.identifying-relationship", 21, 7, "{D1AC0015-0000-4000-8000-000000000012}"),
    ("chen", "chen.multivalued-attribute", 21, 8, "{D1AC0015-0000-4000-8000-000000000013}"),
    ("chen", "chen.derived-attribute", 21, 9, "{D1AC0015-0000-4000-8000-000000000014}"),
    ("chen", "chen.link", 21, 10, "{D1AC0015-0000-4000-8000-000000000015}"),
    ("flowchart", "multiple_documents", 2, 6, "{D1AC0002-0000-4000-8000-00000000001F}"),
    ("flowchart", "manual_input", 2, 8, "{D1AC0002-0000-4000-8000-000000000020}"),
    ("flowchart", "manual_operation", 2, 9, "{D1AC0002-0000-4000-8000-000000000021}"),
    ("flowchart", "preparation", 2, 10, "{D1AC0002-0000-4000-8000-000000000022}"),
    ("flowchart", "internal_storage", 2, 14, "{D1AC0002-0000-4000-8000-000000000023}"),
    ("flowchart", "delay", 2, 15, "{D1AC0002-0000-4000-8000-000000000024}"),
    ("flowchart", "display", 2, 16, "{D1AC0002-0000-4000-8000-000000000025}"),
    ("flowchart", "summing_junction", 2, 17, "{D1AC0002-0000-4000-8000-000000000026}"),
    ("flowchart", "or", 2, 18, "{D1AC0002-0000-4000-8000-000000000027}"),
    ("decorative", "decorative.star-8", 4, 3, "{D1AC0004-0000-4000-8000-00000000001B}"),
    ("decorative", "decorative.burst", 4, 4, "{D1AC0004-0000-4000-8000-00000000001C}"),
    ("arrows", "arrows.right", 5, 1, "{D1AC0005-0000-4000-8000-000000000025}"),
    ("arrows", "arrows.left", 5, 2, "{D1AC0005-0000-4000-8000-000000000026}"),
    ("arrows", "arrows.up", 5, 3, "{D1AC0005-0000-4000-8000-000000000027}"),
    ("arrows", "arrows.down", 5, 4, "{D1AC0005-0000-4000-8000-000000000028}"),
    ("arrows", "arrows.left-right", 5, 5, "{D1AC0005-0000-4000-8000-000000000029}"),
    ("arrows", "arrows.up-down", 5, 6, "{D1AC0005-0000-4000-8000-00000000002A}"),
    ("arrows", "arrows.four-way", 5, 7, "{D1AC0005-0000-4000-8000-00000000002B}"),
    ("uml-class", "uml-class.data-type", 9, 5, "{D1AC0009-0000-4000-8000-000000000020}"),
    ("uml-class", "uml-class.object", 9, 6, "{D1AC0009-0000-4000-8000-000000000021}"),
    ("uml-class", "uml-class.note-link", 9, 15, "{D1AC0009-0000-4000-8000-000000000022}"),
    ("uml-usecase", "uml-usecase.note", 10, 4, "{D1AC000A-0000-4000-8000-000000000012}"),
    ("uml-usecase", "uml-usecase.note-link", 10, 9, "{D1AC000A-0000-4000-8000-000000000013}"),
    ("uml-sequence", "uml-sequence.fragment", 11, 4, "{D1AC000B-0000-4000-8000-00000000001B}"),
    ("uml-sequence", "uml-sequence.destruction", 11, 5, "{D1AC000B-0000-4000-8000-00000000001C}"),
    ("uml-sequence", "uml-sequence.operand-separator", 11, 6, "{D1AC000B-0000-4000-8000-00000000001D}"),
    ("uml-sequence", "uml-sequence.interaction-use", 11, 7, "{D1AC000B-0000-4000-8000-00000000001E}"),
    ("uml-sequence", "uml-sequence.note", 11, 8, "{D1AC000B-0000-4000-8000-00000000001F}"),
    ("uml-sequence", "uml-sequence.create-message", 11, 12, "{D1AC000B-0000-4000-8000-000000000020}"),
    ("uml-sequence", "uml-sequence.note-link", 11, 14, "{D1AC000B-0000-4000-8000-000000000021}"),
    ("c4", "c4.person", 16, 1, "{D1AC0010-0000-4000-8000-00000000000D}"),
    ("c4", "c4.software-system", 16, 2, "{D1AC0010-0000-4000-8000-00000000000E}"),
    ("c4", "c4.container", 16, 3, "{D1AC0010-0000-4000-8000-00000000000F}"),
    ("c4", "c4.component", 16, 4, "{D1AC0010-0000-4000-8000-000000000010}"),
    ("c4", "c4.database-container", 16, 5, "{D1AC0010-0000-4000-8000-000000000011}"),
    ("c4", "c4.queue-container", 16, 6, "{D1AC0010-0000-4000-8000-000000000012}"),
    ("c4", "c4.boundary", 16, 7, "{D1AC0010-0000-4000-8000-000000000013}"),
    ("c4", "c4.deployment-node", 16, 8, "{D1AC0010-0000-4000-8000-000000000014}"),
    ("c4", "c4.infrastructure-node", 16, 9, "{D1AC0010-0000-4000-8000-000000000015}"),
    ("c4", "c4.title", 16, 10, "{D1AC0010-0000-4000-8000-000000000016}"),
    ("c4", "c4.key", 16, 11, "{D1AC0010-0000-4000-8000-000000000017}"),
    ("c4", "c4.relationship", 16, 12, "{D1AC0010-0000-4000-8000-000000000018}"),
    ("network", "network.cloud", 17, 4, "{D1AC0011-0000-4000-8000-000000000027}"),
    ("network", "network.load-balancer", 17, 6, "{D1AC0011-0000-4000-8000-000000000028}"),
    ("network", "network.internet", 17, 8, "{D1AC0011-0000-4000-8000-000000000029}"),
    ("network", "network.link", 17, 12, "{D1AC0011-0000-4000-8000-00000000002A}"),
    ("computers", "computers.storage", 18, 15, "{D1AC0012-0000-4000-8000-000000000029}"),
    ("crows-foot", "crows-foot.entity-with-keys", 20, 2, "{D1AC0014-0000-4000-8000-00000000000F}"),
    ("crows-foot", "crows-foot.note", 20, 3, "{D1AC0014-0000-4000-8000-000000000010}"),
    ("crows-foot", "crows-foot.one-to-one", 20, 5, "{D1AC0014-0000-4000-8000-000000000011}"),
    ("crows-foot", "crows-foot.one-to-many", 20, 6, "{D1AC0014-0000-4000-8000-000000000012}"),
    ("crows-foot", "crows-foot.many-to-many", 20, 7, "{D1AC0014-0000-4000-8000-000000000013}"),
    ("crows-foot", "crows-foot.note-link", 20, 8, "{D1AC0014-0000-4000-8000-000000000014}"),
    ("chen", "chen.total-participation", 21, 11, "{D1AC0015-0000-4000-8000-000000000016}"),
];

/// The first row of each stencil, with the size it had in 0.2.5 in millimetres, or `None` where the size did not change.
const FIRST_ROWS: [(&str, Option<(f64, f64)>); 13] = [
    ("terminator", Some((38.1, 15.24))),
    ("arrows.bent", Some((35.56, 27.94))),
    ("gane-sarson.interface", Some((40.64, 22.86))),
    ("xfunc.swimlane", Some((76.2, 19.05))),
    ("uml-class.package", Some((60.96, 40.64))),
    ("uml-usecase.actor", Some((12.7, 25.4))),
    ("uml-sequence.lifeline", Some((30.48, 76.2))),
    ("network.modem", Some((25.4, 12.7))),
    ("crows-foot.entity", Some((50.8, 30.48))),
    ("chen.entity", Some((35.56, 17.78))),
    ("decorative.star-8", None),
    ("c4.person", None),
    ("computers.storage", None),
];

/// The `BaseID` of ordinal `at` of `series`.
fn base_id(series: u16, at: u16) -> String {
    format!("{{D1AC{series:04X}-0000-4000-8000-{at:012X}}}")
}

/// The masters of [`CAT_R16`] that 0.2.7 changed again, when it gave them other drop sizes or moved their words and redrew their figure, with the ordinal each writes now.
const CHANGED_AGAIN: [(&str, u16); 23] = [
    ("chen.link", 23),
    ("crows-foot.entity", 23),
    ("crows-foot.relationship", 21),
    ("gane-sarson.data-flow", 9),
    ("uml-class.aggregation", 35),
    ("uml-class.association", 36),
    ("uml-class.composition", 37),
    ("uml-class.dependency", 38),
    ("uml-class.directed-association", 39),
    ("uml-class.generalization", 40),
    ("uml-class.package", 47),
    ("uml-class.realization", 41),
    ("uml-sequence.actor-lifeline", 38),
    ("uml-sequence.async-message", 35),
    ("uml-sequence.message", 36),
    ("uml-sequence.reply-message", 37),
    ("uml-sequence.self-message", 34),
    ("uml-usecase.actor", 25),
    ("uml-usecase.association", 20),
    ("uml-usecase.extend", 22),
    ("uml-usecase.generalization", 23),
    ("uml-usecase.include", 24),
    ("uml-usecase.subject", 26),
];

/// The `BaseID` the master `id` writes today: the one gave it (`given`), or the one of a later change.
fn written_now(id: &str, series: u16, given: &str) -> String {
    CHANGED_AGAIN.iter().find(|(changed, _)| *changed == id).map_or_else(|| given.to_owned(), |(_, at)| base_id(series, *at))
}

/// A drawing's master that holds the `BaseID` `base`, as a drawing of 0.2.5 does, with a `UniqueID` of its own.
fn held_master(base: &str) -> Master {
    let mut raw = RawAttrs::new();
    raw.push("BaseID", base);
    Master { id: 1, unique_id: Some(Arc::from("{5A1D0001-1111-4222-8333-000000000001}")), raw, ..Master::default() }
}

/// How many of the drawing's masters hold the `BaseID` `base`.
fn count(doc: &Document, base: &str) -> usize {
    doc.masters.iter().filter(|m| m.raw.get("BaseID") == Some(base)).count()
}

#[test]
fn every_master_of_cat_r16_writes_its_new_identity_and_keeps_none_of_the_old() {
    let mut wrong = Vec::new();
    for (stencil, id, series, was, given) in CAT_R16 {
        let spec = crate::stencil::find_any(id).unwrap_or_else(|| panic!("no master {id}"));
        let (old, now) = (base_id(series, was), written_now(id, series, given));
        let new = now.as_str();
        if spec.guid() != new || spec.identities() != [new.to_owned()] {
            wrong.push(format!("{id}: writes {} with {:?}, wanted {new} alone", spec.guid(), spec.identities()));
            continue;
        }
        assert!(!spec.has_unit_sizes(), "{id}: a renewed master has one size");
        assert_eq!(crate::stencil::stencil_of_guid(new), Some(stencil), "{id}: the stencil of the new identity");
        assert_eq!(crate::stencil::stencil_of_guid(&old), None, "{id}: the identity of 0.2.5 is no built-in master's");
        assert_eq!(crate::stencil::builtin_of_master(&held_master(new)).map(|m| m.id), Some(id), "{id}: a drawing's master of the new identity");
        assert!(crate::stencil::builtin_of_master(&held_master(&old)).is_none(), "{id}: the master of 0.2.5 is the drawing's own");
    }
    assert!(wrong.is_empty(), "{} of 105 masters:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn a_drop_into_a_drawing_that_holds_the_master_of_0_2_5_adds_the_new_master_beside_it() {
    let mut wrong = Vec::new();
    for (_, id, series, was, given) in CAT_R16 {
        let spec = crate::stencil::find_any(id).unwrap_or_else(|| panic!("no master {id}"));
        let (old, now) = (base_id(series, was), written_now(id, series, given));
        let new = now.as_str();
        let mut doc = Document::new_blank();
        doc.add_master(held_master(&old)).unwrap();
        let added = crate::stencil::ensure_master(&mut doc, spec).unwrap();
        let base = doc.master(added).unwrap().raw.get("BaseID").map(str::to_owned);
        if added == 1 || base.as_deref() != Some(new) || count(&doc, &old) != 1 || count(&doc, new) != 1 {
            wrong.push(format!("{id}: master {added} with {base:?}, wanted a new one with {new} beside {old}"));
        }
    }
    assert!(wrong.is_empty(), "{} of 105 masters:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn no_two_masters_write_one_identity_and_no_master_declares_a_new_ordinal() {
    let all: Vec<&MasterSpec> = stencils().iter().flat_map(|s| s.masters()).chain(line_ends::MASTERS.iter()).collect();
    let mut written: BTreeMap<String, &str> = BTreeMap::new();
    for master in &all {
        for guid in master.identities() {
            if let Some(other) = written.insert(guid.clone(), master.id) {
                assert_eq!(other, master.id, "{guid} is two masters' identity");
            }
        }
    }
    for (_, id, series, _, new) in CAT_R16 {
        for master in all.iter().filter(|m| m.identity.0 == series) {
            assert_ne!(base_id(series, master.identity.1), new, "{}: it declares the ordinal {id} writes", master.id);
        }
    }
}

/// The master of 0.2.5 of the row at `at` of [`FIRST_ROWS`], as far as a drawing needs to tell it from today's: its name and its size, as a square under a series nobody has, so that no family's
/// catalogue or finisher touches it.
fn old_build(at: u16, name: &'static str, (width, height): (f64, f64)) -> MasterSpec {
    MasterSpec {
        identity: (999, at),
        id: "test.old-build",
        name,
        width,
        height,
        outline: Outline::Polygon(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]),
        points: &SIDES,
        more: &More::PLACEABLE,
    }
}

#[test]
fn a_drawing_that_holds_the_masters_of_0_2_5_reads_back_as_it_was_and_a_drop_adds_the_new_master_beside_each() {
    let rows: Vec<(&str, u16, u16, &str, MasterSpec)> = FIRST_ROWS
        .iter()
        .zip(1_u16..)
        .map(|((id, size), at)| {
            let (_, _, series, was, new) = *CAT_R16.iter().find(|row| row.1 == *id).unwrap_or_else(|| panic!("{id} is no row of the renewed list"));
            let spec = crate::stencil::find_any(id).unwrap_or_else(|| panic!("no master {id}"));
            let size = size.map_or((spec.width, spec.height), |(w, h)| (w / 25.4, h / 25.4));
            (*id, series, was, new, old_build(at, spec.name, size))
        })
        .collect();
    let mut s = Session::new();
    s.execute("file.new", &json!({"units": "us"})).unwrap();
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    s.edit_view("test", |doc: &mut Document| {
        for (at, (_, series, was, _, old)) in rows.iter().enumerate() {
            draw::drop_shape(doc, page, old, 2.0 + 3.0 * (at % 3) as f64, 2.0 + 3.0 * (at / 3) as f64).unwrap();
            let held = doc.masters.iter().position(|m| m.raw.get("BaseID") == Some(old.guid().as_str())).unwrap();
            let id = doc.masters.get(held).unwrap().id;
            let mut master = build_master_in(old, id, Units::Us);
            let base = base_id(*series, *was);
            master.unique_id = Some(format!("{{5A1D{at:04X}-1111-4222-8333-000000000001}}").into());
            let mut raw = RawAttrs::new();
            raw.push("BaseID", &base);
            master.raw = raw;
            *doc.masters.get_mut(held).unwrap() = Arc::new(master);
        }
        Ok(((), true))
    })
    .unwrap();
    let shapes = |doc: &Document| -> Vec<u32> { doc.pages.get(0).unwrap().shapes.iter().map(|shape| shape.id).collect() };
    let ids = shapes(s.document().unwrap());
    assert_eq!(ids.len(), rows.len());
    let before: Vec<_> = ids.iter().map(|id| drawn(s.document().unwrap(), *id)).collect();
    let dir = super::super::flowchart_tests::Dir::new();
    for name in ["old.diacraft", "old.vsdx", "old.odg"] {
        let path = dir.path(name);
        s.execute("file.save_as", &json!({"path": path})).unwrap_or_else(|e| panic!("{name}: save: {e:?}"));
        let mut other = Session::new();
        other.execute("file.open", &json!({"path": path})).unwrap_or_else(|e| panic!("{name}: open: {e:?}"));
        let read = shapes(other.document().unwrap());
        let after: Vec<_> = read.iter().map(|id| drawn(other.document().unwrap(), *id)).collect();
        assert_eq!(after, before, "{name}: what the old masters' shapes draw");
        // A drop past the page's edge would grow the page by a sheet and move every shape (Auto Size), a page's own law and none of the identities'.
        let page = other.document().unwrap().pages.get(0).unwrap().id;
        other.execute("page.auto_size", &json!({"on": false, "page": page})).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        for (at, (id, series, was, new, _)) in rows.iter().enumerate() {
            let held = other.document().unwrap().masters.len();
            let page = other.document().unwrap().pages.get(0).unwrap().id;
            other
                .execute("shape.drop", &json!({"master": id, "page": page, "x": 2.0 + 3.0 * (at % 3) as f64, "y": 2.0 + 3.0 * (at / 3) as f64 + 1.0}))
                .unwrap_or_else(|e| panic!("{name}: {id}: drop: {e:?}"));
            let doc = other.document().unwrap();
            let old = base_id(*series, *was);
            // A master 0.2.7 changed again writes its later identity (CHANGED_AGAIN).
            let new = &written_now(id, *series, new);
            // A Swimlane dropped makes the lanes of a flowchart and copies no master, so the drawing's own of 0.2.5 stays alone.
            if *id == "xfunc.swimlane" {
                assert_eq!((count(doc, new), count(doc, &old), doc.masters.len()), (0, 1, held), "{name}: {id}: no master is copied");
                continue;
            }
            assert_eq!((count(doc, new), count(doc, &old)), (1, 1), "{name}: {id}: the new master beside the old one");
            assert!(doc.masters.len() > held, "{name}: {id}: a master was added");
        }
        let still: Vec<_> = read.iter().map(|id| drawn(other.document().unwrap(), *id)).collect();
        assert_eq!(still, before, "{name}: the old shapes after the new drops");
    }
}
