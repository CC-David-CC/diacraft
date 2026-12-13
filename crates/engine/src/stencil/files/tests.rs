//! The pre-built stencil files: which stencils have one, that a build is the same bytes each time, and that a file opened as a person opens one holds the
//! masters the tables build, cell for cell, for US and metric pages.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::{BTreeSet, HashSet};
use std::path::PathBuf;
use std::sync::Arc;

use diacraft_doc::{Document, Master, Shape, ShapeList, SharedVec};
use diacraft_native::{Kind, Limits};
use diacraft_sheetxml::model::{MemBlobs, encode_master};
use serde_json::json;

use super::super::{MasterSpec, ModelCost, OpenedStencil, Units, bring_master, build_master_in, find_any, stencils};
use super::{BASIC_SET, StencilFile, build, ids};
use crate::Session;
use crate::memory::Budget;

/// Stencils chosen for the kinds of master they hold: plain figures, a US and a metric size, looks whose cells show the page's units, a rack drawn to scale, a
/// connector of a default length, a callout measured by its text, drops that are built by code, a scaled plan, and hidden masters beside the shown ones.
const SAMPLE: [&str; 9] = [
    "arrows",
    "orgchart",
    "orgchart-raised",
    "rack-equipment",
    "connectors",
    "callouts",
    "cross-functional",
    "walls-shell-structure",
    "web-site-map",
];

const UNITS: [Units; 2] = [Units::Us, Units::Metric];

/// The masters the built-in stencil `id` lists.
fn listed(id: &str) -> Vec<&'static MasterSpec> {
    stencils().iter().find(|s| s.id == id).unwrap_or_else(|| panic!("no stencil {id}")).listed().collect()
}

/// A master as the native writer writes it: every cell, row, section and shape.
fn encoded(master: &Master) -> String {
    let tree = encode_master(master, &mut MemBlobs::new()).unwrap();
    let mut bytes = Vec::new();
    diacraft_container::xml::write_element(&mut bytes, &tree).unwrap();
    String::from_utf8(bytes).unwrap()
}

/// The part of `file` the master `spec` reads on a page of `units`.
fn number_of(file: &StencilFile, spec: &MasterSpec, units: Units) -> u32 {
    let found: Vec<u32> = file.parts.iter().filter(|p| p.master == spec.id && p.units == units).map(|p| p.number).collect();
    assert_eq!(found.len(), 1, "{}: {units:?}: one part is named, not {found:?}", spec.id);
    found[0]
}

/// A path for a file the test writes, in a folder of this process's own in the temporary folder (`TMPDIR` when the run names one).
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("stencil-files-tests-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir.join(name)
}

#[test]
fn the_files_are_every_built_in_stencil_outside_the_basic_set_and_no_other() {
    let mut expected: Vec<&str> = stencils().iter().map(|s| s.id).filter(|id| *id != "basic" && *id != "flowchart").collect();
    expected.extend([
        "crops-flowers",
        "crops-field-fibre",
        "crops-kitchen-garden",
        "crops-vegetables",
        "crops-fruit",
        "residential-electrical-clipart",
    ]);
    assert!(expected.len() > 200, "the catalogue is read: {}", expected.len());
    assert_eq!(ids(), expected);
    assert_eq!(BASIC_SET, ["basic", "flowchart"]);
    // The other five stencils a new session opens are files.
    for id in ["cross-functional", "arrows", "decorative", "orgchart", "gane-sarson"] {
        assert!(ids().contains(&id), "{id}");
    }
    let distinct: BTreeSet<&str> = ids().into_iter().collect();
    assert_eq!(distinct.len(), ids().len(), "each once");
}

#[test]
fn two_builds_give_the_same_bytes_and_the_same_parts() {
    for id in SAMPLE {
        let (first, second) = (build(id).unwrap(), build(id).unwrap());
        assert_eq!(first.id, id);
        assert!(!first.bytes.is_empty(), "{id}");
        assert!(first.bytes == second.bytes, "{id}: two builds differ");
        assert_eq!(first.parts, second.parts, "{id}");
    }
}

#[test]
fn a_file_opens_with_stencil_open_and_holds_the_masters_the_tables_build_cell_for_cell() {
    for id in SAMPLE {
        let file = build(id).unwrap();
        let path = scratch(&format!("{id}.diacraft-stencil"));
        std::fs::write(&path, &file.bytes).unwrap();
        let mut s = Session::new();
        let answer = s.execute("stencil.open", &json!({ "path": path })).unwrap();
        assert_eq!(answer["file"]["warning_count"], 0, "{id}: {answer}");
        let opened = Arc::clone(s.stencils().iter().next().unwrap());
        for spec in listed(id) {
            for units in UNITS {
                let number = number_of(&file, spec, units);
                let entry = opened.entry_by_id(number).unwrap_or_else(|| panic!("{}: the file has no master {number}", spec.id));
                let held = opened.master(entry).unwrap();
                assert_eq!(encoded(&held), encoded(&build_master_in(spec, number, units)), "{}: {units:?}", spec.id);
            }
        }
        let named: HashSet<u32> = file.parts.iter().map(|p| p.number).collect();
        let held: HashSet<u32> = opened.entries().iter().map(|entry| entry.id).collect();
        assert_eq!(named, held, "{id}: every master of the file is named by a part and every part is in the file");
        assert_eq!(opened.ignored(), 0, "{id}: each `ID` once");
        std::fs::remove_file(&path).ok();
    }
}

#[test]
fn a_master_has_two_parts_when_its_us_and_metric_builds_differ_and_one_when_they_do_not() {
    let (mut shared, mut two_sizes, mut one_identity) = (0, 0, 0);
    for id in SAMPLE {
        let file = build(id).unwrap();
        for spec in listed(id) {
            let [us, metric] = UNITS.map(|units| number_of(&file, spec, units));
            let same = encoded(&build_master_in(spec, 1, Units::Us)) == encoded(&build_master_in(spec, 1, Units::Metric));
            assert_eq!(us == metric, same, "{}", spec.id);
            match (spec.has_unit_sizes(), same) {
                (true, _) => {
                    assert_ne!(us, metric, "{}: a US and a metric size are two parts", spec.id);
                    two_sizes += 1;
                }
                (false, false) => one_identity += 1,
                (false, true) => shared += 1,
            }
        }
    }
    // The sample holds each of the three cases, so that the rule above was tried on each.
    assert!(shared > 0 && two_sizes > 0 && one_identity > 0, "shared {shared}, two sizes {two_sizes}, one identity {one_identity}");
}

#[test]
fn a_stencils_hidden_masters_are_in_its_file() {
    let hidden: Vec<&MasterSpec> = listed("web-site-map").into_iter().filter(|m| m.is_hidden()).collect();
    assert!(!hidden.is_empty(), "web-site-map has hidden masters");
    let file = build("web-site-map").unwrap();
    for spec in hidden {
        for units in UNITS {
            number_of(&file, spec, units);
        }
    }
}

#[test]
fn a_master_a_master_brings_is_in_the_file_before_it() {
    let (id, spec, brought) = stencils()
        .iter()
        .filter(|s| !BASIC_SET.contains(&s.id))
        .flat_map(|s| s.listed().map(move |m| (s.id, m)))
        .find_map(|(id, m)| m.more.brings.iter().find_map(|name| find_any(name)).map(|brought| (id, m, brought)))
        .expect("some built-in master brings another");
    let file = build(id).unwrap();
    for units in UNITS {
        assert!(number_of(&file, brought, units) <= number_of(&file, spec, units), "{id}: {} brings {}", spec.id, brought.id);
    }
}

#[test]
fn a_file_is_a_stencil_of_one_blank_page_that_holds_no_date() {
    let file = build("arrows").unwrap();
    let read = crate::nativefile::read_native(&file.bytes, &Limits::default()).unwrap();
    assert_eq!(read.opened.kind, Kind::Stencil);
    assert_eq!(read.doc.pages.len(), 1);
    assert!(read.doc.pages.iter().all(|page| page.shapes.is_empty()), "the page is blank");
    let props = &read.doc.props;
    assert!(props.created.is_none() && props.modified.is_none() && props.last_printed.is_none(), "{props:?}");
    let mut archive = diacraft_container::zip::Archive::read(&file.bytes, &diacraft_container::Limits::default()).unwrap();
    assert!(archive.position("preview.png").is_none(), "a stencil has no picture");
    let manifest = archive.position("manifest.xml").unwrap();
    let manifest = String::from_utf8(archive.inflate(manifest, &mut diacraft_container::Work::default()).unwrap()).unwrap();
    assert!(manifest.contains(&format!("written-by=\"DiaCraft {}\"", env!("CARGO_PKG_VERSION"))), "{manifest}");
}

#[test]
fn a_bundled_file_is_given_byte_for_byte() {
    for source in &super::BUNDLED_SOURCES {
        let file = build(source.id).unwrap();
        assert!(file.bytes == source.bytes, "{}", source.id);
        assert!(file.parts.is_empty(), "{}", source.id);
    }
}

#[test]
fn the_basic_set_and_an_unknown_id_have_no_file() {
    for id in ["basic", "flowchart", "no-such-stencil", "", "ARROWS"] {
        let why = build(id).map(|f| f.id).unwrap_err();
        assert!(why.contains("outside the basic set"), "{id}: {why}");
    }
}

/// Opens `bytes` as a person opens a stencil file, under `name` in this process's scratch folder → the session and the stencil.
fn opened_by_a_person(name: &str, bytes: &[u8]) -> (Session, Arc<OpenedStencil>) {
    let path = scratch(&format!("{name}.diacraft-stencil"));
    std::fs::write(&path, bytes).unwrap();
    let mut s = Session::new();
    s.execute("stencil.open", &json!({ "path": path })).unwrap();
    let opened = Arc::clone(s.stencils().iter().next().unwrap());
    std::fs::remove_file(&path).ok();
    (s, opened)
}

#[test]
fn a_stencil_file_a_person_opens_keeps_no_master_parsed_and_a_drop_reads_one() {
    let (mut s, opened) = opened_by_a_person("arrows-counted", &build("arrows").unwrap().bytes);
    let masters = opened.entries().len() as u64;
    assert!(masters > 2);
    assert_eq!(opened.masters_inflated(), masters, "the open read each master once, for the listing");
    let held = opened.memory_bytes();

    // A lookup, the matching of masters, a search and a listing read no part.
    let entry = opened.entries()[0].clone();
    assert_eq!(opened.find(&entry.name).map(|m| m.id), Some(entry.id));
    let _ = (opened.identity(&entry), opened.keywords(&entry), opened.prompt(&entry));
    s.execute("stencil.list", &json!({})).unwrap();
    let found = s.execute("stencil.search", &json!({ "text": entry.name })).unwrap();
    assert!(found.to_string().contains("file-1"), "{found}");
    assert_eq!(opened.masters_inflated(), masters);
    assert_eq!(opened.memory_bytes(), held);

    // A drop reads the part of its master, which is then kept and counted.
    s.execute("file.new", &json!({})).unwrap();
    let page = s.document().unwrap().pages.iter().next().unwrap().id;
    let drop_it = json!({ "master": entry.id.to_string(), "stencil": "file-1", "page": page, "x": 3.0, "y": 3.0 });
    s.execute("shape.drop", &drop_it).unwrap();
    assert_eq!(opened.masters_inflated(), masters + 1, "one part read");
    assert!(opened.memory_bytes() > held, "the kept master is counted: {} and {held}", opened.memory_bytes());
    s.execute("shape.drop", &drop_it).unwrap();
    assert_eq!(opened.masters_inflated(), masters + 1, "and not read again");
}

#[test]
fn a_file_kept_as_its_bytes_says_and_drops_every_master_as_the_whole_model_does() {
    let mut files: Vec<(&str, Vec<u8>)> = SAMPLE.iter().map(|id| (*id, build(id).unwrap().bytes)).collect();
    files.extend(super::BUNDLED_SOURCES.iter().map(|source| (source.id, source.bytes.to_vec())));
    let mut compared = 0_usize;
    for (id, bytes) in &files {
        // The reader that reads every part, as it was before there was another.
        let doc = crate::nativefile::read_native(bytes, &Limits::default()).unwrap().doc;
        let eager = OpenedStencil::new("file-1".to_owned(), (*id).to_owned(), None, bytes.len() as u64, ModelCost::default(), doc);
        let (_session, lazy) = opened_by_a_person(&format!("{id}-same"), bytes);
        assert_eq!((lazy.entries().len(), lazy.ignored()), (eager.entries().len(), eager.ignored()), "{id}");
        for (kept, whole) in lazy.entries().iter().zip(eager.entries()) {
            let what = format!("{id}: {}", whole.name);
            assert_eq!(kept.to_json(), whole.to_json(), "{what}");
            assert_eq!(lazy.identity(kept), eager.identity(whole), "{what}");
            assert_eq!(lazy.keywords(kept), eager.keywords(whole), "{what}");
            assert_eq!(lazy.prompt(kept), eager.prompt(whole), "{what}");
            assert_eq!(lazy.icon_text(kept), eager.icon_text(whole), "{what}");
            assert_eq!(lazy.find(&kept.name).map(|m| m.id), eager.find(&whole.name).map(|m| m.id), "{what}");
            // What a drop and Change Shape bring into a drawing.
            let (from, at) = lazy.source(kept).unwrap();
            let (other, there) = eager.source(whole).unwrap();
            let (mut by_bytes, mut by_model) = (Document::new_blank(), Document::new_blank());
            let brought = bring_master(&mut by_bytes, &from, at, lazy.identity(kept));
            assert_eq!(brought, bring_master(&mut by_model, &other, there, eager.identity(whole)), "{what}");
            assert!(by_bytes.masters == by_model.masters, "{what}: the masters brought differ");
            assert!(by_bytes.styles == by_model.styles, "{what}: the styles brought differ");
            assert!(by_bytes.colors == by_model.colors && by_bytes.fonts == by_model.fonts, "{what}: the colours or the faces differ");
            compared += 1;
        }
    }
    assert!(compared > 300, "{compared}");
}

#[test]
fn a_master_too_large_to_keep_is_read_only_where_there_is_room_for_it() {
    // A group of 120,000 shapes: more model than a package keeps parsed.
    let mut group = Shape::new(1);
    group.children = ShapeList::from_vec((2..=120_001).map(|id| Arc::new(Shape::new(id))).collect());
    let master = Master { id: 1, name: Some(Arc::from("Large")), shapes: ShapeList::from_vec(vec![Arc::new(group)]), ..Master::default() };
    let mut doc = Document::new_blank();
    doc.masters = SharedVec::from_vec(vec![Arc::new(master)]);
    let options = diacraft_native::WriteOptions { kind: Kind::Stencil, ..diacraft_native::WriteOptions::default() };
    let bytes = diacraft_native::write(&doc, &diacraft_native::State::default(), None, &options).unwrap().bytes;
    let path = scratch("large.diacraft-stencil");
    std::fs::write(&path, &bytes).unwrap();

    let budget = Budget::private();
    let mut s = Session::with_budget(budget.clone());
    s.execute("file.new", &json!({})).unwrap();
    s.execute("stencil.open", &json!({ "path": path })).unwrap();
    std::fs::remove_file(&path).ok();
    let opened = Arc::clone(s.stencils().iter().next().unwrap());
    let held = opened.memory_bytes();
    let entry = opened.entries()[0].clone();
    opened.master(&entry).unwrap();
    assert_eq!(opened.memory_bytes(), held, "it is larger than what is kept parsed");

    // Everything but a little of the budget is held elsewhere.
    let others = budget.hold(diacraft_vsdx::MAX_MEMORY.saturating_sub(budget.held()).saturating_sub(1 << 20));
    let page = s.document().unwrap().pages.iter().next().unwrap().id;
    let read_before = opened.masters_inflated();
    let error = s.execute("shape.drop", &json!({ "master": "Large", "stencil": "file-1", "page": page, "x": 3.0, "y": 3.0 })).unwrap_err();
    assert!(error.to_string().contains("not enough memory for it"), "{error}");
    assert_eq!(opened.masters_inflated(), read_before, "and its part was not read");
    drop(others);
}
