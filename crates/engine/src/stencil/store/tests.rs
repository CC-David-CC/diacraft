//! The store of built-in masters (point 4, of the stencils-on-demand design): through the tables it answers as before for every
//! master and both units, through the files it answers as through the tables, the commands that make a built-in master read it there, and a file that cannot be used is words that
//! change nothing.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::Arc;

use diacraft_doc::{Document, Master, RawAttrs};
use diacraft_sheetxml::model::{MemBlobs, encode_master, encode_page};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

use super::{MasterError, Provider, Why, with_provider};
use crate::stencil::{
    self, MasterSpec, Units, all_masters, build_master_in, catalogue, files, find_any, index, line_ends, master_shape, models_parsed,
};
use crate::{EngineError, Session};

const UNITS: [Units; 2] = [Units::Us, Units::Metric];

/// The walks of every master are cut in this many tests, so that each is short.
const SHARDS: usize = 4;

/// A folder of this test's own, removed when it is dropped.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let dir = std::env::temp_dir().join(format!("stencil-store-{}-{name}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(&dir).unwrap();
        Folder(dir)
    }

    /// A folder that holds the files of `ids`, each under the name the index gives it.
    fn with(name: &str, ids: &[&str]) -> Folder {
        let folder = Folder::new(name);
        for id in ids {
            std::fs::write(folder.path_of(id), files::build(id).unwrap().bytes).unwrap();
        }
        folder
    }

    fn path_of(&self, id: &str) -> PathBuf {
        self.0.join(&record(id).file.as_ref().unwrap().name)
    }

    fn provider(&self) -> Provider {
        Provider::files(&self.0)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).ok();
    }
}

fn record(id: &str) -> &'static index::Stencil {
    index::records().unwrap().iter().find(|r| r.id == id).unwrap_or_else(|| panic!("the index holds no {id}"))
}

/// A master as the native writer writes it: every cell, row, section and shape.
fn encoded(master: &Master) -> String {
    let tree = encode_master(master, &mut MemBlobs::new()).unwrap();
    let mut bytes = Vec::new();
    diacraft_container::xml::write_element(&mut bytes, &tree).unwrap();
    String::from_utf8(bytes).unwrap()
}

/// Every master a program may make: those of the shipped stencils and the hidden line ends.
fn every_master() -> impl Iterator<Item = &'static MasterSpec> {
    all_masters().chain(line_ends::MASTERS.iter())
}

/// The rule that decided whether a drop makes a group before there was a store.
fn makes_a_group(spec: &MasterSpec, units: Units) -> bool {
    spec.is_group() || (catalogue::current().finisher_of(spec).is_some() && !master_shape(spec, units).children.is_empty())
}

#[test]
fn the_provider_is_the_tables_unless_a_caller_chooses_another_for_its_own_work() {
    assert!(matches!(super::current(), Provider::Tables));
    let files = Provider::files("/no/such/folder");
    with_provider(&files, || {
        assert!(matches!(super::current(), Provider::Files(_)));
        with_provider(&Provider::Tables, || assert!(matches!(super::current(), Provider::Tables)));
        assert!(matches!(super::current(), Provider::Files(_)));
        let other = std::thread::spawn(|| matches!(super::current(), Provider::Tables)).join().unwrap();
        assert!(other, "another thread has the tables");
    });
    assert!(matches!(super::current(), Provider::Tables));
    let inside = std::panic::catch_unwind(|| with_provider(&files, || panic!("inside")));
    assert!(inside.is_err());
    assert!(matches!(super::current(), Provider::Tables), "a panic gives the provider back");
}

fn through_the_tables(shard: usize) {
    let mut seen = 0_usize;
    for spec in every_master().skip(shard).step_by(SHARDS) {
        for units in UNITS {
            let read = super::master(spec, 7, units).unwrap();
            assert!(read == build_master_in(spec, 7, units), "{}: {units:?}", spec.id);
            assert_eq!(stencil::drops_as_group(spec, units), makes_a_group(spec, units), "{}: {units:?}", spec.id);
        }
        assert_eq!(super::brings(spec), spec.more.brings, "{}", spec.id);
        assert!(UNITS.iter().all(|units| super::ready(spec, *units).is_ok()), "{}", spec.id);
        seen += 1;
    }
    assert!(seen > 1_500, "{seen}");
}

#[test]
fn through_the_tables_every_master_of_both_units_is_what_it_was_part_1() {
    through_the_tables(0);
}

#[test]
fn through_the_tables_every_master_of_both_units_is_what_it_was_part_2() {
    through_the_tables(1);
}

#[test]
fn through_the_tables_every_master_of_both_units_is_what_it_was_part_3() {
    through_the_tables(2);
}

#[test]
fn through_the_tables_every_master_of_both_units_is_what_it_was_part_4() {
    through_the_tables(3);
}

/// Every master that a stencil's file holds, read from the files and compared with what the tables build.
fn through_the_files(shard: usize) {
    let ids: Vec<&str> =
        files::ids().into_iter().filter(|id| !record(id).bundled && !record(id).masters.is_empty()).skip(shard).step_by(SHARDS).collect();
    assert!(ids.len() > 50, "{}", ids.len());
    let folder = Folder::with(&format!("equal-{shard}"), &ids);
    let provider = folder.provider();
    let before = models_parsed();
    let mut compared = 0_usize;
    for id in &ids {
        for held in &record(id).masters {
            let spec = find_any(&held.id).unwrap_or_else(|| panic!("no master {}", held.id));
            for units in UNITS {
                let (read, group, brings) =
                    with_provider(&provider, || (super::master(spec, 7, units).unwrap(), stencil::drops_as_group(spec, units), super::brings(spec)));
                let built = build_master_in(spec, 7, units);
                assert!(encoded(&read) == encoded(&built), "{}: {units:?}:\n{}\nthe tables:\n{}", spec.id, encoded(&read), encoded(&built));
                assert!(read == built, "{}: {units:?}: the models differ though they are written the same", spec.id);
                assert_eq!(group, makes_a_group(spec, units), "{}: {units:?}", spec.id);
                assert_eq!(brings, spec.more.brings, "{}", spec.id);
                compared += 1;
            }
        }
    }
    assert_eq!(models_parsed() - before, ids.len() as u64, "each file was read, and once");
    assert!(compared > 2_000, "{compared}");
}

#[test]
fn through_the_files_every_master_of_both_units_is_what_the_tables_give_part_1() {
    through_the_files(0);
}

#[test]
fn through_the_files_every_master_of_both_units_is_what_the_tables_give_part_2() {
    through_the_files(1);
}

#[test]
fn through_the_files_every_master_of_both_units_is_what_the_tables_give_part_3() {
    through_the_files(2);
}

#[test]
fn through_the_files_every_master_of_both_units_is_what_the_tables_give_part_4() {
    through_the_files(3);
}

fn drawing(units: &str) -> Session {
    let mut s = Session::new();
    s.execute("file.new", &json!({ "units": units })).unwrap();
    s
}

fn run(s: &mut Session, command: &str, params: Value) -> Value {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
}

fn id_of(answer: &Value) -> u64 {
    answer["id"].as_u64().unwrap_or_else(|| panic!("no id in {answer}"))
}

/// The parameters of a `shape.drop` of `master` at `x` on the drawing's first page.
fn on_first_page(s: &Session, master: &str, x: f64) -> Value {
    json!({ "page": s.document().unwrap().pages.get(0).unwrap().id, "master": master, "x": x, "y": 4.0 })
}

/// Drops `master` at `x` on the drawing's first page → what `shape.drop` answers.
fn dropped(s: &mut Session, master: &str, x: f64) -> Value {
    let params = on_first_page(s, master, x);
    run(s, "shape.drop", params)
}

/// What the drawing holds of its masters and its pages, as the native writer writes them.
fn held(s: &Session) -> Vec<String> {
    let doc = s.document().unwrap();
    let mut found: Vec<String> = doc.masters.iter().map(|m| encoded(m)).collect();
    for page in &doc.pages {
        let tree = encode_page(page, &mut MemBlobs::new()).unwrap();
        let mut bytes = Vec::new();
        diacraft_container::xml::write_element(&mut bytes, &tree).unwrap();
        found.push(String::from_utf8(bytes).unwrap());
    }
    found
}

/// Runs `steps` on a new drawing of each units through the tables and through the files, and holds the two drawings to be the same, the files having been read.
fn same_through_both(name: &str, stencils: &[&str], steps: &dyn Fn(&mut Session)) {
    let folder = Folder::with(name, stencils);
    for units in ["us", "metric"] {
        let mut by_tables = drawing(units);
        steps(&mut by_tables);
        let provider = folder.provider();
        let before = models_parsed();
        let mut by_files = drawing(units);
        with_provider(&provider, || steps(&mut by_files));
        assert!(models_parsed() > before, "{units}: no file was read");
        assert!(held(&by_tables) == held(&by_files), "{units}: the two drawings differ");
        assert!(!by_tables.document().unwrap().masters.is_empty(), "{units}: the steps made no master");
    }
}

#[test]
fn a_drop_is_the_same_through_the_files() {
    same_through_both("drop", &["uml-class", "arrows", "orgchart"], &|s| {
        for (k, master) in ["uml-class.composition", "uml-class.class", "arrows.simple", "arrows.four-way", "orgchart.manager"].iter().enumerate() {
            dropped(s, master, 1.5 + k as f64);
        }
        let doc = s.document().unwrap();
        // The line end the composition brings stands before it.
        let at = |name: &str| doc.masters.iter().position(|m| m.name_u.as_deref() == Some(name));
        let end = at(find_any("line-end.filled-diamond").unwrap().name);
        assert!(end.is_some() && end < at("Composition"), "{end:?} {:?}", at("Composition"));
    });
}

#[test]
fn change_shape_and_autoconnect_are_the_same_through_the_files() {
    same_through_both("change", &["arrows"], &|s| {
        let made = id_of(&dropped(s, "rectangle", 2.0));
        let changed = run(s, "shape.change", json!({ "ids": [made], "master": "arrows.four-way" }));
        let now = changed["changed"][0].as_u64().unwrap_or_else(|| panic!("nothing changed: {changed}"));
        run(s, "connector.autoconnect", json!({ "from": now, "direction": "right", "master": "arrows.four-way" }));
    });
}

#[test]
fn a_pattern_the_format_painter_applies_is_the_same_through_the_files() {
    same_through_both("pattern", &["fill-patterns-scaled"], &|s| {
        let made = id_of(&dropped(s, "rectangle", 2.0));
        run(s, "shape.format", json!({ "ids": [made], "fill_pattern_master": "fill-patterns-scaled.brick-running-bond" }));
    });
}

#[test]
fn a_templates_own_master_is_the_same_through_the_files() {
    same_through_both("template", &["orgchart"], &|s| {
        run(s, "file.new", json!({ "template": "organization_chart" }));
    });
}

#[test]
fn the_basic_set_the_line_ends_and_a_listing_read_no_file() {
    let nowhere = Provider::files("/nonexistent/diacraft-stencils");
    let before = models_parsed();
    with_provider(&nowhere, || {
        let mut s = drawing("us");
        for master in ["rectangle", "process", "decision"] {
            dropped(&mut s, master, 4.0);
        }
        let mut doc = Document::new_blank();
        stencil::ensure_master(&mut doc, find_any("line-end.filled-diamond").unwrap()).unwrap();
        run(&mut s, "stencil.open", json!({ "id": "arrows" }));
        run(&mut s, "stencil.list", json!({}));
        let found = run(&mut s, "stencil.search", json!({ "text": "arrow" }));
        assert!(found.to_string().contains("arrows."), "{found}");
        assert!(stencil::drops_as_group(find_any("uml-class.class").unwrap(), Units::Us));
    });
    assert_eq!(models_parsed(), before);
}

/// Drops `arrows.simple` on a new drawing through `provider`, which must be refused and leave the drawing as it was → the words.
fn refused(provider: &Provider) -> String {
    let mut s = drawing("us");
    let before = held(&s);
    let steps = s.history().unwrap().undo_len();
    let params = on_first_page(&s, "arrows.simple", 4.0);
    let error = with_provider(provider, || s.execute("shape.drop", &params)).unwrap_err();
    assert!(held(&s) == before, "{error}: the drawing changed");
    assert_eq!(s.history().unwrap().undo_len(), steps, "{error}: an undo step was made");
    error.to_string()
}

#[test]
fn a_file_that_cannot_be_used_is_words_and_changes_nothing_and_is_tried_again() {
    let folder = Folder::with("bad", &["arrows"]);
    let path = folder.path_of("arrows");
    let good = std::fs::read(&path).unwrap();
    let title = "Arrow Shapes could not be opened:";
    let no_folder = refused(&Provider::files(folder.0.join("nowhere")));
    assert!(no_folder.contains(title) && no_folder.contains("the stencil files are not installed (looked in `"), "{no_folder}");
    let provider = folder.provider();
    std::fs::remove_file(&path).unwrap();
    let missing = refused(&provider);
    assert!(missing.contains(title) && missing.contains("its file is missing from `"), "{missing}");
    let mut changed = good.clone();
    changed[good.len() / 2] ^= 1;
    let mut grown = good.clone();
    grown.push(0);
    // Another size is refused before the file is read, and another SHA-256 before a byte of it is parsed.
    let parsed = models_parsed();
    for (what, bytes) in [("truncated", &good[..good.len() - 10]), ("a byte changed", &changed), ("grown", &grown), ("empty", &[])] {
        std::fs::write(&path, bytes).unwrap();
        let words = refused(&provider);
        assert!(words.contains(title) && words.contains("from another version of DiaCraft, or damaged"), "{what}: {words}");
        assert_eq!(models_parsed(), parsed, "{what}: nothing was parsed");
    }
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    let words = refused(&provider);
    assert!(words.contains(title), "a folder in the file's place: {words}");
    // The failure was not kept: the same provider reads the file that is there now.
    std::fs::remove_dir(&path).unwrap();
    std::fs::write(&path, &good).unwrap();
    let mut s = drawing("us");
    with_provider(&provider, || dropped(&mut s, "arrows.simple", 4.0));
    assert_eq!(s.document().unwrap().masters.len(), 1);
}

#[test]
fn a_master_whose_file_cannot_be_used_brings_nothing_into_the_drawing() {
    let spec = find_any("uml-class.composition").unwrap();
    let mut doc = Document::new_blank();
    let error = with_provider(&Provider::files("/nonexistent/diacraft-stencils"), || stencil::ensure_master(&mut doc, spec)).unwrap_err();
    assert!(matches!(&error, MasterError::Unavailable(u) if u.stencil == "uml-class" && matches!(u.why, Why::NoFolder(_))), "{error:?}");
    assert!(doc.masters.is_empty(), "not the line end alone");
}

#[test]
fn bytes_that_are_no_stencil_file_are_refused_in_words() {
    let options = diacraft_native::WriteOptions {
        kind: diacraft_native::Kind::Drawing,
        written_by: "DiaCraft".to_owned(),
        preview: None,
        limits: diacraft_native::Limits::default(),
    };
    let drawing = diacraft_native::write(&Document::new_blank(), &diacraft_native::State::default(), None, &options).unwrap().bytes;
    assert_eq!(super::parse_stencil(drawing).map(|_| ()), Err(Why::WrongFile), "a drawing is no stencil");
    for bytes in [&b"not a package"[..], &b""[..]] {
        assert!(matches!(super::parse_stencil(bytes.to_vec()).map(|_| ()), Err(Why::Unreadable(_))), "{bytes:?}");
    }
}

#[test]
fn a_loaded_stencil_is_read_once_shared_by_the_sessions_and_charged_to_the_budget() {
    let folder = Folder::with("once", &["arrows"]);
    let provider = folder.provider();
    let before = models_parsed();
    with_provider(&provider, || {
        for _ in 0..2 {
            let mut s = drawing("us");
            dropped(&mut s, "arrows.four-way", 4.0);
            dropped(&mut s, "arrows.simple", 6.0);
        }
    });
    assert_eq!(models_parsed() - before, 1);
    let kept = crate::memory::held();
    drop(provider);
    assert!(crate::memory::held() < kept, "the stencil was charged and is given back with its provider: {kept}");
}

/// How many master parts `provider` has read of the file of `stencil`, if it has opened it.
fn inflated(provider: &Provider, stencil: &str) -> Option<u64> {
    let Provider::Files(files) = provider else { return None };
    files.loaded.lock().unwrap().get(stencil).map(|loaded| loaded.file.masters_inflated())
}

#[test]
fn a_file_is_opened_without_reading_a_master_part_and_a_drop_reads_one() {
    let loaded = super::parse_stencil(files::build("arrows").unwrap().bytes).unwrap();
    assert!(loaded.file.master_count() > 2);
    assert_eq!(loaded.file.masters_inflated(), 0, "an open reads no master part");

    let folder = Folder::with("one-part", &["arrows"]);
    let provider = folder.provider();
    with_provider(&provider, || {
        let mut s = drawing("us");
        run(&mut s, "stencil.open", json!({ "id": "arrows" }));
        run(&mut s, "stencil.list", json!({}));
        run(&mut s, "stencil.search", json!({ "text": "arrow" }));
        assert_eq!(inflated(&provider, "arrows"), None, "a listing and a search open no file");
        dropped(&mut s, "arrows.simple", 4.0);
        assert_eq!(inflated(&provider, "arrows"), Some(1), "a drop reads the part of its master and no other");
        dropped(&mut s, "arrows.simple", 6.0);
        assert_eq!(inflated(&provider, "arrows"), Some(1), "and the part is kept");
        dropped(&mut s, "arrows.four-way", 2.0);
        assert_eq!(inflated(&provider, "arrows"), Some(2));
    });
}

/// The file of the stencil `id` with its masters changed by `change`, in a folder of its own, and the index's record of the stencil with the size and the SHA-256
/// of these bytes: what a build whose file held this would say.
fn remade(id: &str, name: &str, change: impl FnOnce(&mut Document)) -> (Folder, &'static index::Stencil) {
    let original = files::build(id).unwrap().bytes;
    let mut doc = crate::nativefile::read_native(&original, &diacraft_native::Limits::default()).unwrap().doc;
    change(&mut doc);
    let options = diacraft_native::WriteOptions { kind: diacraft_native::Kind::Stencil, ..diacraft_native::WriteOptions::default() };
    let bytes = diacraft_native::write(&doc, &diacraft_native::State::default(), None, &options).unwrap().bytes;
    let mut record = record(id).clone();
    let file = record.file.as_mut().unwrap();
    file.bytes = bytes.len() as u64;
    file.sha256 = Sha256::digest(&bytes).iter().map(|byte| format!("{byte:02x}")).collect();
    let folder = Folder::new(name);
    std::fs::write(folder.0.join(&file.name), &bytes).unwrap();
    (folder, Box::leak(Box::new(record)))
}

#[test]
fn a_part_the_index_does_not_name_is_never_read() {
    const EXTRA: u32 = 60_000;
    let (folder, remade) = remade("arrows", "unnamed", |doc| {
        let mut extra = (**doc.masters.get(0).unwrap()).clone();
        extra.id = EXTRA;
        doc.masters.push(Arc::new(extra));
    });
    let Provider::Files(files) = folder.provider() else { panic!("a provider of files") };
    let mut named = BTreeSet::new();
    for part in &remade.parts {
        let spec = find_any(&part.master).unwrap();
        for units in UNITS {
            files.part(remade, spec, units).unwrap();
        }
        named.extend([part.us, part.metric]);
    }
    assert!(!named.is_empty() && !named.contains(&EXTRA));
    let loaded = files.stencil(remade).unwrap();
    assert_eq!(loaded.file.master_count(), named.len() + 1, "the file holds one master more than the index names");
    assert_eq!(loaded.file.masters_inflated(), named.len() as u64, "every part the index names was read, and no other");
}

#[test]
fn a_part_that_is_not_what_the_index_says_or_names_a_master_it_does_not_list_is_refused() {
    const OTHER: &str = "{00000000-0000-0000-0000-000000000001}";
    let spec = find_any("arrows.simple").unwrap();
    let number = record("arrows").parts.iter().find(|part| part.master == spec.id).unwrap().us;
    let at = |doc: &Document| doc.masters.iter().position(|master| master.id == number).unwrap();
    let (names_another, record_a) = remade("arrows", "names-another", |doc| {
        let at = at(doc);
        let master = Arc::make_mut(doc.masters.get_mut(at).unwrap());
        Arc::make_mut(master.shapes.get_mut(0).unwrap()).master = Some(60_000);
    });
    let (another_identity, record_b) = remade("arrows", "another-identity", |doc| {
        let at = at(doc);
        let master = Arc::make_mut(doc.masters.get_mut(at).unwrap());
        let raw = RawAttrs::from_pairs(master.raw.iter().map(|(name, value)| (name, if name == "BaseID" { OTHER } else { value })));
        master.raw = raw;
    });
    for (what, folder, record) in [("names another", names_another, record_a), ("another identity", another_identity, record_b)] {
        let Provider::Files(files) = folder.provider() else { panic!("a provider of files") };
        let error = files.part(record, spec, Units::Us).map(drop).expect_err(what);
        assert_eq!(error.why, Why::WrongFile, "{what}: {error}");
        let other = record.parts.iter().find(|part| part.us != number && part.metric != number).unwrap();
        files.part(record, find_any(&other.master).unwrap(), Units::Us).unwrap();
    }
}

// ---- where the files are --------------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn the_folders_are_looked_for_in_the_order_of_the_design() {
    let program = std::path::Path::new("/opt/diacraft/bin");
    let found = super::candidates(Some(std::ffi::OsStr::new("/set/by/hand")), Some(program));
    let expected = [
        "/set/by/hand",
        "/opt/diacraft/bin/stencils",
        "/opt/diacraft/bin/../share/diacraft/stencils",
        "/opt/diacraft/bin/../Resources/stencils",
        "/opt/diacraft/bin/DiaCraft.app/Contents/Resources/stencils",
    ];
    assert_eq!(found, expected.map(PathBuf::from));
    assert_eq!(super::candidates(Some(std::ffi::OsStr::new("")), None), Vec::<PathBuf>::new(), "an empty variable names nothing");
}

#[test]
fn the_first_folder_that_exists_is_read_and_with_none_the_one_of_the_installation_is_named() {
    let root = Folder::new("search");
    let program = root.0.join("bin");
    std::fs::create_dir_all(&program).unwrap();
    assert_eq!(super::find_folder(None, Some(&program)), root.0.join("share/diacraft/stencils"), "a Linux installation");
    assert_eq!(super::find_folder(None, Some(&root.0.join("MacOS"))), root.0.join("Resources/stencils"), "a macOS application");
    assert_eq!(super::find_folder(None, Some(&root.0.join("DiaCraft"))), root.0.join("DiaCraft/stencils"), "a Windows folder");
    std::fs::create_dir_all(root.0.join("share/diacraft/stencils")).unwrap();
    assert_eq!(super::find_folder(None, Some(&program)), program.join("../share/diacraft/stencils"));
    std::fs::create_dir_all(program.join("stencils")).unwrap();
    assert_eq!(super::find_folder(None, Some(&program)), program.join("stencils"), "beside the program comes first");
    let named = root.0.join("named");
    assert_eq!(super::find_folder(Some(named.as_os_str()), Some(&program)), program.join("stencils"), "a folder that is not there is passed over");
    std::fs::create_dir_all(&named).unwrap();
    assert_eq!(super::find_folder(Some(named.as_os_str()), Some(&program)), named, "the variable's comes before all");
}

// ---- errors in words -----------------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_stencil_that_cannot_be_had_answers_with_the_code_and_the_words() {
    let mut s = drawing("us");
    let params = on_first_page(&s, "arrows.simple", 4.0);
    let error = with_provider(&Provider::files("/nonexistent/diacraft-stencils"), || s.execute("shape.drop", &params)).unwrap_err();
    let EngineError::StencilUnavailable { cmd, stencil, msg } = &error else { panic!("{error:?}") };
    assert_eq!((cmd.as_str(), stencil.as_str()), ("shape.drop", "arrows"));
    assert_eq!(
        msg,
        "Arrow Shapes could not be opened: the stencil files are not installed (looked in `/nonexistent/diacraft-stencils`). Reinstall DiaCraft to repair it."
    );
    assert_eq!(error.to_string(), format!("`shape.drop` failed (stencil_unavailable): {msg}"));
}

#[test]
fn the_format_painter_and_change_shape_say_the_same_of_a_stencil_that_cannot_be_had() {
    let mut s = drawing("us");
    let made = id_of(&dropped(&mut s, "rectangle", 2.0));
    let before = held(&s);
    let nowhere = Provider::files("/nonexistent/diacraft-stencils");
    for (command, params, wanted) in [
        ("shape.format", json!({ "ids": [made], "fill_pattern_master": "fill-patterns-scaled.brick-running-bond" }), "fill-patterns-scaled"),
        ("shape.change", json!({ "ids": [made], "master": "arrows.four-way" }), "arrows"),
    ] {
        let error = with_provider(&nowhere, || s.execute(command, &params)).unwrap_err();
        assert!(matches!(&error, EngineError::StencilUnavailable { stencil, .. } if stencil == wanted), "{command}: {error:?}");
        assert!(held(&s) == before, "{command}: the drawing changed");
    }
}

#[test]
fn with_no_way_to_load_files_the_basic_set_drops_and_every_other_stencil_says_why() {
    with_provider(&Provider::Missing, || {
        let mut s = drawing("us");
        dropped(&mut s, "rectangle", 2.0);
        dropped(&mut s, "process", 5.0);
        let params = on_first_page(&s, "arrows.simple", 4.0);
        let error = s.execute("shape.drop", &params).unwrap_err().to_string();
        assert!(error.contains("Arrow Shapes could not be opened: this copy of DiaCraft cannot load stencil files."), "{error}");
        let error = s.execute("stencil.open", &json!({ "id": "crops-flowers" })).unwrap_err().to_string();
        assert!(error.contains("Flowers could not be opened: this copy of DiaCraft cannot load stencil files."), "{error}");
        run(&mut s, "stencil.list", json!({}));
    });
}

#[test]
fn a_bundled_stencil_is_read_from_the_folder_and_a_file_that_cannot_be_used_is_words() {
    let folder = Folder::with("clipart", &["crops-flowers"]);
    let row = stencil::bundled_rows::find("crops-flowers").unwrap();
    let opening = |provider: &Provider| {
        let mut s = drawing("us");
        let done = with_provider(provider, || s.execute("stencil.open", &json!({ "id": "crops-flowers" })));
        let open = s.stencils().bundled_open("crops-flowers").is_some();
        (done, open)
    };
    let (done, open) = opening(&folder.provider());
    assert_eq!((done.unwrap()["masters_total"].as_u64().unwrap(), open), (row.masters as u64, true));
    let path = folder.path_of("crops-flowers");
    let good = std::fs::read(&path).unwrap();
    let mut changed = good.clone();
    changed[100] ^= 1;
    for (what, bytes, words) in [
        ("a byte changed", Some(changed.as_slice()), "from another version of DiaCraft, or damaged"),
        ("truncated", Some(&good[..good.len() - 1]), "from another version of DiaCraft, or damaged"),
        ("missing", None, "its file is missing from `"),
    ] {
        match bytes {
            Some(bytes) => std::fs::write(&path, bytes).unwrap(),
            None => std::fs::remove_file(&path).unwrap(),
        }
        let (done, open) = opening(&folder.provider());
        let error = done.unwrap_err();
        assert!(matches!(&error, EngineError::StencilUnavailable { stencil, .. } if stencil == "crops-flowers"), "{what}: {error:?}");
        assert!(error.to_string().contains("Flowers could not be opened: ") && error.to_string().contains(words), "{what}: {error}");
        assert!(!open, "{what}: nothing was opened");
    }
}

// ---- the files a page fetches -------------------------------------------------------------------------------------------------------------

/// The bytes of the file of the stencil `id`, as the page would fetch them.
fn file_of_stencil(id: &str) -> Vec<u8> {
    files::build(id).unwrap().bytes
}

#[test]
fn a_master_of_a_stencil_whose_file_has_not_come_answers_not_loaded_and_changes_nothing() {
    with_provider(&Provider::fetched(), || {
        let mut s = drawing("us");
        // The basic set needs no file, and asks for none.
        dropped(&mut s, "rectangle", 2.0);
        dropped(&mut s, "process", 3.0);
        assert!(super::take_wanted().is_empty());
        let before = held(&s);
        let steps = s.history().unwrap().undo_len();
        let params = on_first_page(&s, "arrows.simple", 4.0);
        let error = s.execute("shape.drop", &params).unwrap_err();
        let EngineError::NotLoaded { cmd, stencil, msg } = &error else { panic!("{error:?}") };
        assert_eq!((cmd.as_str(), stencil.as_str(), msg.as_str()), ("shape.drop", "arrows", "Arrow Shapes is not loaded yet."));
        assert_eq!(error.to_string(), "`shape.drop` failed (not_loaded): Arrow Shapes is not loaded yet.");
        assert!(held(&s) == before && s.history().unwrap().undo_len() == steps, "the drawing changed");
        // The store noted the request, with what the page needs to fetch the file.
        let wanted = super::take_wanted();
        assert_eq!(wanted.len(), 1);
        let file = record("arrows").file.as_ref().unwrap();
        assert_eq!((wanted[0].id, wanted[0].title, wanted[0].name), ("arrows", "Arrow Shapes", file.name.as_str()));
        assert_eq!((wanted[0].bytes, wanted[0].sha256), (file.bytes, file.sha256.as_str()));
        assert!(super::take_wanted().is_empty(), "the page is told once");
        assert_eq!(super::load_state("arrows"), super::LoadState::Loading);
        // Asked again while the file is on its way, the answer is the same and nothing more is asked for.
        assert!(matches!(s.execute("shape.drop", &params), Err(EngineError::NotLoaded { .. })));
        assert!(super::take_wanted().is_empty());
    });
}

#[test]
fn listing_opening_and_searching_a_stencil_ask_for_no_file() {
    with_provider(&Provider::fetched(), || {
        let mut s = drawing("us");
        run(&mut s, "stencil.open", json!({ "id": "arrows" }));
        run(&mut s, "stencil.list", json!({}));
        let found = run(&mut s, "stencil.search", json!({ "text": "arrow" }));
        assert!(found.to_string().contains("arrows."), "{found}");
        assert!(stencil::drops_as_group(find_any("uml-class.class").unwrap(), Units::Us));
        assert!(super::take_wanted().is_empty());
        assert_eq!(super::load_state("arrows"), super::LoadState::Idle, "nobody asked for it");
    });
}

#[test]
fn once_the_file_is_supplied_the_same_command_succeeds_and_makes_what_the_tables_make() {
    for units in ["us", "metric"] {
        let mut by_tables = drawing(units);
        dropped(&mut by_tables, "arrows.simple", 4.0);
        let mut s = drawing(units);
        let params = on_first_page(&s, "arrows.simple", 4.0);
        with_provider(&Provider::fetched(), || {
            assert!(matches!(s.execute("shape.drop", &params), Err(EngineError::NotLoaded { .. })));
            assert_eq!(super::take_wanted().len(), 1);
            let before = models_parsed();
            super::supply("arrows", file_of_stencil("arrows")).unwrap();
            assert!(models_parsed() > before, "{units}: the file was opened");
            assert_eq!(super::load_state("arrows"), super::LoadState::Ready);
            run(&mut s, "shape.drop", params.clone());
        });
        assert!(held(&s) == held(&by_tables), "{units}: the drawing is not the tables'");
    }
}

#[test]
fn change_shape_the_format_painter_autoconnect_and_a_batch_wait_for_their_file_too() {
    with_provider(&Provider::fetched(), || {
        let mut s = drawing("us");
        let made = id_of(&dropped(&mut s, "rectangle", 2.0));
        let before = held(&s);
        let drop = on_first_page(&s, "arrows.simple", 6.0);
        for (command, params, wanted) in [
            ("shape.change", json!({ "ids": [made], "master": "arrows.four-way" }), "arrows"),
            ("shape.format", json!({ "ids": [made], "fill_pattern_master": "fill-patterns-scaled.brick-running-bond" }), "fill-patterns-scaled"),
            ("connector.autoconnect", json!({ "from": made, "direction": "right", "master": "arrows.four-way" }), "arrows"),
            ("command.batch", json!({ "commands": [{ "command": "shape.drop", "params": drop }] }), "arrows"),
        ] {
            let error = s.execute(command, &params).unwrap_err();
            assert!(matches!(&error, EngineError::NotLoaded { cmd, stencil, .. } if cmd == command && stencil == wanted), "{command}: {error:?}");
            assert!(held(&s) == before, "{command}: the drawing changed");
        }
        let wanted: Vec<&str> = super::take_wanted().iter().map(|want| want.id).collect();
        assert_eq!(wanted, ["arrows", "fill-patterns-scaled"], "each asked for once, in the order the commands came");
    });
}

#[test]
fn an_action_that_adds_a_master_waits_for_its_file_and_then_does_its_work() {
    let mut s = drawing("us");
    run(&mut s, "file.new", json!({ "template": "organization_chart" }));
    let before = held(&s);
    let change = json!({ "family": "shaded", "layout": false });
    with_provider(&Provider::fetched(), || {
        let error = s.execute("orgchart.change_family", &change).unwrap_err();
        assert!(matches!(&error, EngineError::NotLoaded { cmd, .. } if cmd == "orgchart.change_family"), "{error:?}");
        assert!(held(&s) == before, "the drawing changed");
        let wanted = super::take_wanted();
        assert_eq!(wanted.len(), 1, "{wanted:?}");
        super::supply(wanted[0].id, file_of_stencil(wanted[0].id)).unwrap();
        let done = run(&mut s, "orgchart.change_family", change.clone());
        assert!(done["changed"].as_u64().unwrap_or(0) > 0, "{done}");
    });
}

#[test]
fn a_bundled_stencil_waits_for_its_file_to_be_opened() {
    let row = stencil::bundled_rows::find("crops-flowers").unwrap();
    with_provider(&Provider::fetched(), || {
        let mut s = drawing("us");
        let error = s.execute("stencil.open", &json!({ "id": "crops-flowers" })).unwrap_err();
        assert!(matches!(&error, EngineError::NotLoaded { cmd, stencil, .. } if cmd == "stencil.open" && stencil == "crops-flowers"), "{error:?}");
        assert!(s.stencils().bundled_open("crops-flowers").is_none(), "nothing was opened");
        assert_eq!(super::take_wanted().iter().map(|want| want.id).collect::<Vec<_>>(), ["crops-flowers"]);
        super::supply("crops-flowers", file_of_stencil("crops-flowers")).unwrap();
        let opened = run(&mut s, "stencil.open", json!({ "id": "crops-flowers" }));
        assert_eq!(opened["masters_total"].as_u64().unwrap(), row.masters as u64);
        assert!(s.stencils().bundled_open("crops-flowers").is_some());
    });
}

#[test]
fn a_file_that_is_not_this_builds_is_words_and_is_not_kept_and_the_next_command_asks_once_more() {
    let good = file_of_stencil("arrows");
    let mut changed = good.clone();
    changed[100] ^= 1;
    let words = "Arrow Shapes could not be opened: its file is from another version of DiaCraft, or damaged. Reload the page to update DiaCraft.";
    for (what, bytes) in [
        ("a byte changed", changed),
        ("truncated", good[..good.len() - 1].to_vec()),
        ("grown", [good.clone(), vec![0]].concat()),
        ("empty", Vec::new()),
    ] {
        with_provider(&Provider::fetched(), || {
            super::request("arrows");
            let error = super::supply("arrows", bytes).unwrap_err();
            assert_eq!(error.to_string(), words, "{what}");
            assert_eq!(super::load_state("arrows"), super::LoadState::Failed(error), "{what}");
            assert!(super::take_wanted().is_empty(), "{what}: a failed file is not fetched again by itself");
            // The next command that needs it asks once more, and the page then gets the right file.
            let mut s = drawing("us");
            let params = on_first_page(&s, "arrows.simple", 4.0);
            assert!(matches!(s.execute("shape.drop", &params), Err(EngineError::NotLoaded { .. })), "{what}");
            assert_eq!(super::load_state("arrows"), super::LoadState::Loading, "{what}");
            assert_eq!(super::take_wanted().len(), 1, "{what}");
            super::supply("arrows", good.clone()).unwrap();
            run(&mut s, "shape.drop", params);
        });
    }
}

#[test]
fn what_went_wrong_in_the_fetch_is_told_in_words_and_try_again_asks_once_more() {
    for (why, words) in [
        (Why::Server(404), "Arrow Shapes could not be loaded: the server answered 404."),
        (Why::Server(503), "Arrow Shapes could not be loaded: the server answered 503."),
        (Why::Network, "Arrow Shapes could not be loaded: the network is not reachable. Check the connection and try again."),
        (Why::Memory, "Arrow Shapes could not be opened: there is not enough memory for it. Close a stencil or a drawing and try again."),
        (
            Why::OtherVersion,
            "Arrow Shapes could not be opened: its file is from another version of DiaCraft, or damaged. Reload the page to update DiaCraft.",
        ),
    ] {
        with_provider(&Provider::fetched(), || {
            super::request("arrows");
            assert_eq!(super::take_wanted().len(), 1);
            super::fail("arrows", why.clone());
            let super::LoadState::Failed(failure) = super::load_state("arrows") else { panic!("{why:?}") };
            assert_eq!((failure.stencil, failure.to_string().as_str()), ("arrows", words));
            let mut s = drawing("us");
            let params = on_first_page(&s, "arrows.simple", 4.0);
            let EngineError::NotLoaded { .. } = s.execute("shape.drop", &params).unwrap_err() else { panic!("{why:?}") };
            // Try Again.
            super::fail("arrows", why.clone());
            super::retry("arrows");
            assert_eq!(super::load_state("arrows"), super::LoadState::Loading);
            assert_eq!(super::take_wanted().iter().map(|want| want.id).collect::<Vec<_>>(), ["arrows"]);
            // A stencil that did not fail is left as it is.
            super::supply("arrows", file_of_stencil("arrows")).unwrap();
            super::retry("arrows");
            assert_eq!(super::load_state("arrows"), super::LoadState::Ready);
        });
    }
}

#[test]
fn the_requests_are_made_once_and_in_the_order_they_came_and_only_for_stencils_that_have_files() {
    with_provider(&Provider::fetched(), || {
        for id in ["fill-patterns-scaled", "arrows", "fill-patterns-scaled", super::BASIC_SET[0], "no-such-stencil"] {
            super::request(id);
        }
        assert_eq!(super::take_wanted().iter().map(|want| want.id).collect::<Vec<_>>(), ["fill-patterns-scaled", "arrows"]);
        assert!(super::take_wanted().is_empty());
        super::request("arrows");
        assert!(super::take_wanted().is_empty(), "asked for already");
        for id in [super::BASIC_SET[0], super::BASIC_SET[1], "no-such-stencil"] {
            assert_eq!(super::load_state(id), super::LoadState::Ready, "{id}");
        }
        assert_eq!(super::file_of("arrows.simple"), Some("arrows"));
        assert_eq!(super::file_of("rectangle"), None);
        assert_eq!(super::file_of("line-end.filled-diamond"), None);
    });
}

#[test]
fn a_provider_that_reads_the_files_itself_has_nothing_to_wait_for() {
    for provider in [Provider::Tables, Provider::files("/nonexistent/diacraft-stencils"), Provider::Missing] {
        with_provider(&provider, || {
            assert_eq!(super::load_state("arrows"), super::LoadState::Ready);
            super::request("arrows");
            assert!(super::take_wanted().is_empty());
            let refused = super::supply("arrows", file_of_stencil("arrows")).unwrap_err();
            assert_eq!(refused.why, Why::NoLoader);
        });
    }
}
