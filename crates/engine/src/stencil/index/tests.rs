//! The stencil index: the committed files are what the tables give, every lookup answers from the index as it answers from the tables, the index holds each fact a listing says,
//! and text that is not the format is refused.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::{HashMap, HashSet};

use serde_json::{Value, json};

use super::format::{self, Master, Stencil};
use super::{records, write};
use crate::stencil::catalogue::{self, Catalogue, simple};
use crate::stencil::family::FAMILIES;
use crate::stencil::{
    MasterSpec, StencilSpec, Units, builtin_stencil, files, find_master, is_builtin_guid, line_ends, master_json_in, stencil_of_guid, stencils,
};

const AGAIN: &str = "run `cargo xtask stencils` and commit what it writes";

/// The records the program reads.
fn held() -> &'static [Stencil] {
    records().unwrap_or_else(|| panic!("the build packed no index: {AGAIN}"))
}

/// The shipped catalogue, which answers from the index, and the one that reads the tables.
fn both() -> (&'static Catalogue, &'static Catalogue) {
    let (indexed, tables) = (catalogue::shipped(), catalogue::with_tables(catalogue::current));
    assert!(indexed.indexed().is_some(), "the shipped catalogue reads no index: {AGAIN}");
    assert!(tables.indexed().is_none());
    (indexed, tables)
}

fn same(a: Option<&'static MasterSpec>, b: Option<&'static MasterSpec>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => std::ptr::eq(a, b),
        (None, None) => true,
        _ => false,
    }
}

fn every_master() -> impl Iterator<Item = &'static MasterSpec> {
    stencils().iter().flat_map(|s| s.masters()).chain(line_ends::MASTERS.iter())
}

/// The spellings a person or a program may write a key in.
fn spellings(text: &str) -> [String; 4] {
    [text.to_owned(), text.to_ascii_uppercase(), text.replace(['_', '.'], " "), format!("  {} ", text.replace(' ', "-"))]
}

/// Texts no master has, in forms that have gone wrong before.
const JUNK: [&str; 8] = ["", " ", "-", "_", "zzz", "Ünï", "process\u{a0}", "{D1AC0001-0000-4000-8000-000000000001}"];

#[test]
fn the_shipped_catalogue_reads_the_index() {
    assert!(records().is_some(), "the build packed no index: {AGAIN}");
    assert!(catalogue::shipped().indexed().is_some());
}

#[test]
fn the_committed_index_is_what_the_tables_give() {
    let order: Vec<&str> = held().iter().map(|r| r.id.as_str()).collect();
    assert_eq!(order, write::ids(), "the stencils of the index are not the tables': {AGAIN}");
    let stale: Vec<&str> = held()
        .iter()
        .filter(|record| {
            let mut written = (*record).clone();
            // What the generator measures of a stencil's file is held by `cargo xtask stencils --check`, which makes every file.
            (written.file, written.parts) = (None, Vec::new());
            write::record(&record.id).ok() != Some(written)
        })
        .map(|record| record.id.as_str())
        .collect();
    assert!(stale.is_empty(), "the committed stencil index is stale for {stale:?}: {AGAIN}");
}

#[test]
fn a_record_reads_back_as_it_was_written() {
    for id in write::ids() {
        let record = write::record(id).unwrap();
        let text = format::write(&record).unwrap();
        assert_eq!(format::parse(&text).unwrap(), record, "{id}");
    }
    let order = write::order_text().unwrap();
    assert_eq!(format::parse_order(&order).unwrap(), write::ids());
}

#[test]
fn the_parts_of_a_stencils_file_are_in_its_record() {
    for id in ["arrows", "uml-class", "bpmn", "decorative"] {
        let made = files::build(id).unwrap();
        let written = format::parse(&write::stencil_text(id, None, &made.parts).unwrap()).unwrap();
        let record = held().iter().find(|r| r.id == id).unwrap();
        assert_eq!(record.parts, written.parts, "{id}: {AGAIN}");
        for spec in builtin_stencil(id).unwrap().listed() {
            assert!(record.parts.iter().any(|p| p.master == spec.id), "{id}: {} has no part", spec.id);
        }
        let file = record.file.as_ref().unwrap_or_else(|| panic!("{id} has no file"));
        assert!(file.name.starts_with(&format!("{id}.")) && file.name.ends_with(".diacraft-stencil") && file.bytes > 0, "{file:?}");
        assert!(file.name.contains(&file.sha256[..16]), "{file:?}");
    }
    for id in ["basic", "flowchart"] {
        let record = held().iter().find(|r| r.id == id).unwrap();
        assert!(record.file.is_none() && record.parts.is_empty(), "{id} stays in the program");
    }
}

#[test]
fn every_lookup_by_key_answers_from_the_index_as_from_the_tables() {
    let (indexed, tables) = both();
    let mut keys: Vec<String> = every_master().flat_map(|m| [m.id, m.name]).flat_map(spellings).collect();
    keys.extend(FAMILIES.iter().flat_map(|f| f.aliases).flat_map(|a| spellings(a.key)));
    keys.extend(JUNK.map(str::to_owned));
    let mut found = 0_usize;
    for key in &keys {
        let wanted = simple(key);
        let by_tables = tables.find(&wanted);
        assert!(same(indexed.find(&wanted), by_tables), "{key:?}");
        assert!(same(find_master(key), by_tables), "{key:?} by the public lookup");
        assert!(same(indexed.find_exact(key), tables.find_exact(key)), "{key:?} exact");
        found += usize::from(by_tables.is_some());
    }
    assert!(found > 5_000, "{found}");
    let (mut by_index, mut by_table) = (indexed.masters(), tables.masters());
    loop {
        match (by_index.next(), by_table.next()) {
            (None, None) => break,
            (a, b) => assert!(same(a, b), "all masters in one order: {:?} and {:?}", a.map(|m| m.id), b.map(|m| m.id)),
        }
    }
}

/// The keys worth asking one stencil: what it lists, the aliases that could mean something in it, and a few it does not hold.
fn keys_in(stencil: &StencilSpec, tables: &'static Catalogue) -> Vec<String> {
    let listed: Vec<&MasterSpec> = tables.listed(stencil).collect();
    let ids: HashSet<&str> = listed.iter().map(|m| m.id).collect();
    let mut keys: Vec<String> = listed.iter().flat_map(|m| [m.id, m.name]).flat_map(spellings).collect();
    let held = FAMILIES.iter().flat_map(|f| f.aliases).filter(|a| a.stencil == Some(stencil.id) || (a.stencil.is_none() && ids.contains(a.master)));
    keys.extend(held.map(|a| a.key.to_owned()));
    keys.extend(["rectangle", "process", "decision", "server"].map(str::to_owned));
    keys.extend(JUNK.map(str::to_owned));
    keys
}

#[test]
fn every_stencil_answers_from_the_index_as_from_the_tables() {
    let (indexed, tables) = both();
    for stencil in tables.stencils() {
        let id = stencil.id;
        assert!(builtin_stencil(id).is_some_and(|found| std::ptr::eq(found, stencil)), "{id}");
        assert!(indexed.stencil(&id.to_ascii_uppercase()).is_none(), "{id}: the id is exact");
        let listed: Vec<*const MasterSpec> = indexed.listed(stencil).map(std::ptr::from_ref).collect();
        assert_eq!(listed, tables.listed(stencil).map(std::ptr::from_ref).collect::<Vec<_>>(), "{id}: its listing");
        for key in keys_in(stencil, tables) {
            let wanted = simple(&key);
            assert!(same(indexed.find_in(stencil, &wanted), tables.find_in(stencil, &wanted)), "{id}: {key:?}");
        }
        for spec in tables.listed(stencil) {
            assert_eq!(indexed.keywords(spec.id), tables.keywords(spec.id), "{}", spec.id);
            let words: Vec<&str> = indexed.alias_words(id, spec.id).collect();
            assert_eq!(words, tables.alias_words(id, spec.id).collect::<Vec<_>>(), "{id}: {}", spec.id);
        }
    }
    assert!(builtin_stencil("no-such-stencil").is_none());
    let titles = FAMILIES.iter().flat_map(|f| f.stencil_aliases).flat_map(|(title, _)| spellings(title));
    for title in titles.chain(JUNK.map(str::to_owned)) {
        assert_eq!(indexed.titled(&title).map(|s| s.id), tables.titled(&title).map(|s| s.id), "{title:?}");
    }
}

#[test]
fn every_identity_of_every_master_in_both_units_answers_from_the_index_as_from_the_tables() {
    let (indexed, tables) = both();
    let identities = |catalogue: &'static Catalogue| {
        let mut all = Vec::new();
        catalogue.each_identity(|guid, stencil, master| all.push((guid, stencil, std::ptr::from_ref(master))));
        all
    };
    let wanted = identities(tables);
    assert!(wanted.len() > 5_000, "{}", wanted.len());
    assert_eq!(identities(indexed), wanted, "every identity, in order, with its stencil and master");
    for spec in stencils().iter().flat_map(|s| s.masters()) {
        for units in [Units::Us, Units::Metric] {
            let guid = spec.guid_for(units);
            let found = tables.by_identity(&guid);
            assert_eq!(indexed.by_identity(&guid).map(|(s, m)| (s, m.id)), found.map(|(s, m)| (s, m.id)), "{guid}");
            assert_eq!(stencil_of_guid(&format!("  {} ", guid.to_ascii_lowercase())), found.map(|(s, _)| s), "{guid}");
        }
        assert!(spec.identities().iter().all(|guid| is_builtin_guid(guid)), "{}", spec.id);
    }
    for text in JUNK {
        assert_eq!(indexed.by_identity(text).map(|(s, _)| s), tables.by_identity(text).map(|(s, _)| s), "{text:?}");
    }
    for spec in line_ends::MASTERS.iter() {
        assert!(stencil_of_guid(&spec.guid()).is_none(), "{} is in no stencil", spec.id);
        assert!(is_builtin_guid(&spec.guid()), "{}", spec.id);
    }
}

#[test]
fn a_dropped_shape_is_known_by_its_master() {
    let mut session = crate::Session::with_test_document(crate::snap::blank_drawing()).unwrap();
    let page = session.document().unwrap().pages.iter().next().unwrap().id;
    for id in ["rectangle", "decision", "bpmn.task", "uml-class.class", "orgchart.manager", "network.server"] {
        let dropped = session.execute("shape.drop", &json!({"master": id, "page": page, "x": 3.0, "y": 3.0})).unwrap();
        let shape = u32::try_from(dropped["id"].as_u64().unwrap()).unwrap();
        let found = crate::stencil::builtin_of_shape(session.document().unwrap(), page, shape);
        assert_eq!(found.map(|m| m.id), Some(id), "{dropped}");
    }
}

fn declared(master: &Master, units: Units) -> (f64, f64) {
    match (master.variants, units) {
        (Some((us, _)), Units::Us) => us,
        (Some((_, metric)), Units::Metric) => metric,
        (None, _) => master.size,
    }
}

/// The size a drop makes, from the record alone.
fn size_in(master: &Master, units: Units) -> (f64, f64) {
    let built = match units {
        Units::Us => master.built_us,
        Units::Metric => master.built_metric,
    };
    built.unwrap_or_else(|| declared(master, units))
}

/// A connection point of a box of `width` by `height`, from the record alone (`stencil::Co`).
fn at(coordinate: &format::Coordinate, width: f64, height: f64) -> f64 {
    let [w, h, min, k, rad, rs] = *coordinate;
    let least = width.min(height);
    let corner = if rs == 0.0 { 0.0 } else { rs * rad.min(least * 0.25) };
    w * width + h * height + min * least + k + corner
}

fn observed(us: Option<(f64, f64)>, metric: Option<(f64, f64)>) -> Option<Value> {
    let size = |(width, height)| json!({"width": width, "height": height});
    let held: serde_json::Map<String, Value> =
        [("us", us), ("metric", metric)].into_iter().filter_map(|(word, held)| held.map(|s| (word.to_owned(), size(s)))).collect();
    (!held.is_empty()).then_some(Value::Object(held))
}

/// The entry `stencil.list` gives of a master in the listing of `stencil`, made from the index alone.
fn listing(stencil: &Stencil, master: &Master) -> Value {
    let (width, height) = if master.scaled { size_in(master, Units::Us) } else { master.size };
    let mut value = json!({"id": master.id, "name": master.name, "width": width, "height": height, "connection_points": master.points.len()});
    let map = value.as_object_mut().unwrap();
    let mut say = |key: &str, held: Value| {
        map.insert(key.to_owned(), held);
    };
    if master.variants.is_some() {
        let size = |units| {
            let (width, height) = size_in(master, units);
            json!({"width": width, "height": height})
        };
        say("units", json!("us"));
        say("variants", json!({"us": size(Units::Us), "metric": size(Units::Metric)}));
    }
    if let Some(observed) = observed(master.observed_us, master.observed_metric) {
        say("observed", observed);
    }
    if master.connector {
        say("one_d", json!(true));
    }
    if let Some((begin, end, pattern)) = master.ends {
        say("ends", json!({"begin": begin, "end": end, "pattern": pattern}));
    }
    if master.part {
        say("part", json!(true));
    }
    if let Some(report) = &master.report {
        say("report", json!(report));
    }
    if let Some(built) = &master.built {
        say("built", json!(built));
    }
    if let Some(pattern) = &master.pattern {
        say("pattern", json!(pattern.split('-').next()));
    }
    if !master.connector && !master.strip {
        say("autoconnect", json!(false));
    }
    let context = stencil.members.iter().find(|m| m.id == master.id).filter(|m| m.context);
    if let Some(member) = context {
        say("member_of", json!(stencil.id));
        if let Some(observed) = observed(member.observed_us, member.observed_metric) {
            say("observed", observed);
        }
    }
    value
}

#[test]
fn the_index_holds_each_fact_a_listing_says() {
    let masters: HashMap<&str, &Master> = held().iter().flat_map(|s| &s.masters).map(|m| (m.id.as_str(), m)).collect();
    for record in held().iter().filter(|r| !r.bundled) {
        let stencil = builtin_stencil(&record.id).unwrap();
        let listed: Vec<&str> = if record.members.is_empty() {
            record.masters.iter().map(|m| m.id.as_str()).collect()
        } else {
            record.members.iter().map(|m| m.id.as_str()).collect()
        };
        assert_eq!(listed, stencil.listed().map(|m| m.id).collect::<Vec<_>>(), "{}", record.id);
        for spec in stencil.listed() {
            let master = masters.get(spec.id).copied().unwrap_or_else(|| panic!("{}: no record", spec.id));
            assert_eq!(listing(record, master), master_json_in(stencil, spec), "{}: {}", record.id, spec.id);
        }
        let shown = stencil.listed().filter(|m| !m.is_hidden()).count();
        assert_eq!(usize::try_from(record.shown).unwrap(), shown, "{}", record.id);
        assert_eq!((record.title.as_str(), record.folder.as_str(), record.default_open), (stencil.name, stencil.folder.id, stencil.default_open));
    }
}

#[test]
fn the_index_holds_each_fact_of_every_master_in_both_units() {
    let masters: HashMap<&str, &Master> = held().iter().flat_map(|s| &s.masters).map(|m| (m.id.as_str(), m)).collect();
    for spec in stencils().iter().flat_map(|s| s.masters()) {
        let id = spec.id;
        let master = masters.get(id).copied().unwrap_or_else(|| panic!("{id}: no record"));
        assert_eq!(super::identities(master), spec.identities(), "{id}");
        assert_eq!(master.variants.is_some(), spec.has_unit_sizes(), "{id}");
        for units in [Units::Us, Units::Metric] {
            assert_eq!(declared(master, units), spec.declared_size_in(units), "{id}: declared, {units:?}");
            let (width, height) = size_in(master, units);
            assert_eq!((width, height), spec.size_in(units), "{id}: {units:?}");
            let points: Vec<(f64, f64)> = master.points.iter().map(|[x, y]| (at(x, width, height), at(y, width, height))).collect();
            assert_eq!(points, spec.connection_offsets_at(width, height), "{id}: {units:?}");
        }
        assert_eq!(
            (master.hidden, master.connector, master.fixed_1d, master.part, master.container),
            (spec.is_hidden(), spec.is_connector(), spec.is_fixed_1d(), spec.is_part(), spec.is_container()),
            "{id}"
        );
        assert_eq!((master.structure, master.strip, master.group), (spec.makes_structure(), spec.on_strip(), spec.is_group()), "{id}");
        assert_eq!(master.layers, spec.catalog().map_or(&[][..], |c| c.layers), "{id}");
        let rows: Vec<&str> = master.data.iter().map(|f| f.row.as_str()).collect();
        assert_eq!(rows, spec.page_data().iter().map(|f| f.row).collect::<Vec<_>>(), "{id}");
    }
}

#[test]
fn a_master_says_whether_its_drop_makes_a_group() {
    let masters: HashMap<&str, &Master> = held().iter().flat_map(|s| &s.masters).map(|m| (m.id.as_str(), m)).collect();
    for spec in stencils().iter().flat_map(|s| s.masters()).step_by(7) {
        let master = masters[spec.id];
        let said = (master.drops_group_us, master.drops_group_metric);
        let made = (crate::stencil::drops_as_group(spec, Units::Us), crate::stencil::drops_as_group(spec, Units::Metric));
        assert_eq!(said, made, "{}", spec.id);
    }
}

#[test]
fn the_index_holds_what_a_master_brings() {
    let masters: HashMap<&str, &Master> = held().iter().flat_map(|s| &s.masters).map(|m| (m.id.as_str(), m)).collect();
    let mut bringing = 0;
    for spec in stencils().iter().flat_map(|s| s.masters()) {
        assert_eq!(masters[spec.id].brings, spec.more.brings, "{}: {AGAIN}", spec.id);
        bringing += usize::from(!spec.more.brings.is_empty());
    }
    assert!(bringing >= 3, "{bringing} masters bring another");
}

/// A stencil's file with one master, the base of the broken forms.
const GOOD: &str = "stencil\ta\ttitle=A\tfolder=general\tshown=1\nmaster\ta.one\tOne\tid=9:1\tsize=1:1\n";

#[test]
fn text_that_is_not_the_format_is_refused_in_words() {
    assert_eq!(format::parse(GOOD).unwrap().masters.len(), 1);
    let with = |line: &str| format!("{GOOD}{line}\n");
    let broken: Vec<String> = [
        "<<<<<<< HEAD",
        "=======",
        ">>>>>>> task/other",
        "mystery\tx",
        "stencil\tb\ttitle=B\tfolder=general\tshown=0",
        "master\ta.two",
        "master\ta.two\tTwo\tsize=1:1",
        "master\ta.two\tTwo\tid=9:2",
        "master\ta.two\tTwo\tid=9:2\tsize=NaN:1",
        "master\ta.two\tTwo\tid=9:2\tsize=inf:1",
        "master\ta.two\tTwo\tid=9:2\tsize=1",
        "master\ta.two\tTwo\tid=70000:2\tsize=1:1",
        "master\ta.two\tTwo\tid=9:2\tsize=1:1\tsize=1:1",
        "master\ta.two\tTwo\tid=9:2\tsize=1:1\tus=1:1",
        "master\ta.two\tTwo\tid=9:2\tsize=1:1\tmystery=1",
        "master\ta.two\tTwo\tid=9:2\tsize=1:1\tmystery",
        "master\ta.two\tTwo\tid=9:2\tsize=1:1\tpoints=1",
        "master\ta.two\tTwo\tid=9:2\tsize=1:1\tpoints=1:2:3:4:5:6:7,0",
        "master\ta.two\tTwo\tid=9:2\tsize=1:1\tends=1:2",
        "entry\t1\tOne\tsize=1:1\tpoints=0",
        "data\tr\tl",
        "file\tn\t1\tabc",
        "part\ta.one\t1",
        "act",
        "act\tRow_1",
        "act\tRow_1\tmystery",
        "act\tRow_1\tsize\tmystery=1",
        "act\tRow_1\trun",
        "act\tRow_1\tmake",
        "act\tRow_1\ttoggle",
        "act\tRow_1\ttoggle\tcell=x:A",
        "act\tRow_1\tchoose\tcell=u:A",
        "act\tRow_1\tchoose\tcell=u:A\tn=NaN",
        "act\tRow_1\tchoose\tcell=u:A\tb=yes",
        "act\tRow_1\tstep\tcell=u:A\tby=40000\tlow=0\thigh=1",
        "act\tRow_1\tstep\tcell=u:A\tby=1\tlow=0",
        "drop",
        "drop\tmystery",
        "drop\town",
        "drop\tends\ndrop\tends",
        "says",
        "says\tfields\tfield=0:0:a",
        "says\tfield=0:2:a",
        "says\tfield=x:0:a",
        "says\tfield=0:0",
        "says\twords=a\\q",
        "says\twords=a\nsays\twords=b",
    ]
    .iter()
    .map(|line| with(line))
    .chain([
        String::new(),
        "# a comment alone\n".to_owned(),
        "master\ta.one\tOne\tid=9:1\tsize=1:1\n".to_owned(),
        "stencil\ta\ttitle=A\tshown=1\n".to_owned(),
        "stencil\ta\ttitle=A\tfolder=general\tshown=1\ndata\tr\tl\tstring\t\t\t\n".to_owned(),
        with(&format!("master\ta.two\t{}\tid=9:2\tsize=1:1", "x".repeat(format::MAX_LINE_BYTES))),
        format!("{GOOD}{}", "#\n".repeat(format::MAX_FILE_BYTES / 2)),
    ])
    .collect();
    for text in broken {
        let refused = format::parse(&text);
        assert!(refused.as_ref().is_err_and(|why| !why.is_empty()), "{:?} is read: {refused:?}", text.chars().take(200).collect::<String>());
    }
    assert!(format::parse_order("a\tb\n").is_err());
    assert!(format::parse_order("<<<<<<< HEAD\n").is_err());
    assert!(format::unpack("stencil\ta\n").is_err(), "a pack names each file");
    assert!(format::unpack(&format::pack(&[("b".to_owned(), GOOD.to_owned())])).is_err(), "a file holds the stencil it is named for");
    assert_eq!(format::unpack(&format::pack(&[("a".to_owned(), GOOD.to_owned())])).unwrap().len(), 1);
    for bytes in [&b""[..], b"not deflate", &[0xff; 64]] {
        assert!(super::decode(bytes).is_none(), "{bytes:?}");
    }
}

/// A bundled stencil's file with one master of its stencil file, the base of the broken forms.
const BUNDLED: &str = "bundled\tb\ttitle=B\tfolder=general\tshown=1\nentry\t3\tBee\tsize=1:2\tpoints=4\ticon=png:99\twords=honey\n";

#[test]
fn the_masters_of_a_bundled_stencils_file_are_read_back_as_they_were_written() {
    let mut stencil = format::parse(BUNDLED).unwrap();
    let bee = format::FileMaster {
        number: 3,
        name: "Bee".to_owned(),
        size: (1.0, 2.0),
        points: 4,
        icon: Some(("png".to_owned(), 99)),
        words: vec!["honey".to_owned()],
        ..format::FileMaster::default()
    };
    assert_eq!(stencil.entries, std::slice::from_ref(&bee));
    stencil.entries.push(format::FileMaster {
        number: 4,
        name: "A = b".to_owned(),
        one_d: true,
        hidden: true,
        part: true,
        icon: None,
        words: vec!["two\nlines".to_owned(), "a\ttab and a = sign \\".to_owned()],
        ..bee
    });
    let text = format::write(&stencil).unwrap();
    assert_eq!(format::parse(&text).unwrap(), stencil, "{text}");
    for line in [
        "entry",
        "entry\t1",
        "entry\t1\tOne",
        "entry\t1\tOne\tsize=1:1",
        "entry\t1\tOne\tpoints=0",
        "entry\tx\tOne\tsize=1:1\tpoints=0",
        "entry\t1\tOne\tsize=NaN:1\tpoints=0",
        "entry\t1\tOne\tsize=1:1\tpoints=-1",
        "entry\t1\tOne\tsize=1:1\tpoints=0\ticon=png",
        "entry\t1\tOne\tsize=1:1\tpoints=0\ticon=png:x",
        "entry\t1\tOne\tsize=1:1\tpoints=0\twords=a\\q",
        "entry\t1\tOne\tsize=1:1\tpoints=0\tmystery",
        "entry\t1\tOne\tsize=1:1\tpoints=0\tsize=1:1",
    ] {
        assert!(format::parse(&format!("{BUNDLED}{line}\n")).is_err(), "{line}");
    }
}

#[test]
fn what_the_hooks_read_of_a_master_is_read_back_as_it_was_written() {
    let cell = |property: bool, name: &str| format::Local { property, name: name.to_owned() };
    let act = |row: &str, does: format::Does| format::Action { row: row.to_owned(), formula: None, does };
    let own = |text: &str| text.to_owned();
    let mut stencil = format::parse(GOOD).unwrap();
    let mut actions = vec![
        act("a", format::Does::Size),
        act("b", format::Does::Choose { cell: cell(false, "X"), value: format::Written::Number(-1.5) }),
        act("c", format::Does::Choose { cell: cell(true, "Y"), value: format::Written::Bool(true) }),
        act("d", format::Does::Choose { cell: cell(true, "Y"), value: format::Written::Text(own("two words: here")) }),
        act("e", format::Does::Toggle { cell: cell(false, "Z") }),
        act("f", format::Does::Step { cell: cell(false, "N"), by: -1, low: 1, top: format::Top::Fixed(9), wrap: true }),
        act("g", format::Does::Step { cell: cell(false, "N"), by: 1, low: 0, top: format::Top::Of(cell(false, "Max")), wrap: false }),
        act("h", format::Does::Open(format::Opens::Data(vec![own("One"), own("Two")]))),
        act("i", format::Does::Open(format::Opens::Data(Vec::new()))),
        act("j", format::Does::Open(format::Opens::Ends)),
        act("k", format::Does::Open(format::Opens::Own(own("org_arrange")))),
        act("l", format::Does::Run(own("flip_wall"))),
        act("m", format::Does::Make(own("org_to_staff"))),
    ];
    actions[12].formula = Some(own("SETF(GetRef(User.A),1)"));
    stencil.masters[0].actions = actions;
    stencil.masters[0].on_drop = Some(format::Opens::Data(vec![own("Name")]));
    let shown = |chars: u32, text: &str, line_after: bool| format::Shown { chars, text: own(text), line_after };
    for says in [
        format::Says::Words(own("two\nlines, a\ttab, a \\ and a\rreturn")),
        format::Says::Fields(Vec::new()),
        format::Says::Fields(vec![shown(0, "a:b", true), shown(7, "", false)]),
    ] {
        stencil.masters[0].says = Some(says);
        let text = format::write(&stencil).unwrap();
        assert_eq!(format::parse(&text).unwrap(), stencil, "{text}");
    }
}

#[test]
fn a_writer_refuses_a_value_that_would_break_a_line() {
    let mut stencil = format::parse(GOOD).unwrap();
    for text in ["a\tb", "a\nb", "a\rb"] {
        stencil.title = text.to_owned();
        assert!(format::write(&stencil).is_err(), "{text:?}");
    }
    stencil.title = "A".to_owned();
    stencil.masters[0].size = (f64::NAN, 1.0);
    assert!(format::write(&stencil).is_err());
}

#[test]
fn an_alias_of_joined_words_is_written_with_the_words_apart_and_read_as_it_was() {
    let mut stencil = format::parse(GOOD).unwrap();
    let alias = |key: &str| format::Alias { key: key.to_owned(), scope: None, searched: true };
    stencil.masters[0].aliases = vec![alias("NewWheelchair"), alias("two words"), alias("HTTPServer"), alias("aB")];
    let text = format::write(&stencil).unwrap();
    for written in ["alias=New|Wheelchair", "alias=two words", "alias=HTTPServer", "alias=a|B"] {
        assert!(text.split(['\t', '\n']).any(|field| field == written), "{written}: {text}");
    }
    assert_eq!(format::parse(&text).unwrap().masters[0].aliases, stencil.masters[0].aliases);
    stencil.masters[0].aliases = vec![alias("a|b")];
    assert!(format::write(&stencil).is_err(), "a `|` of the alias itself would be lost");
}
