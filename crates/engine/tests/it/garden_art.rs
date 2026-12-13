//! The six stencil files of the garden and panel work: the five crop stencils of `assets/stencils/` (`crops-flowers`, `crops-field-fibre`,
//! `crops-kitchen-garden`, `crops-vegetables` and `crops-fruit`) and `residential-electrical-clipart.diacraft-stencil`.
//!
//! **The files are made by this test code** (`garden_art/`), so that nothing of the generator ships. It reads the archive on `site/downloads/0.2.6/`, checks the pinned SHA-256
//! digests before it reads anything, builds a `diacraft_doc::Document` of masters and writes it with the native writer. It uses no network and no clock, so the same input
//! gives the same bytes. `regenerate` (ignored) writes the files when `DIACRAFT_WRITE_ART=1`.
//!
//! The rules the tests hold are those of the garden and panel design, and the owner's five lists of 2026-12-03.

mod icon;
mod make;
mod outline;
mod plant;
mod seam;
mod source;

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use diacraft_doc::{Document, Master, Shape};
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::native_common::Dir;
use crate::run;

/// The most bytes of each file (the plan's table), of the five crop files together, and of the six together. The five hold the 250 crops that were one file of
/// 1,739,598 bytes, so they may be at most 5 percent more than it together.
const LIMITS: [(&str, u64); 6] = [
    ("crops-flowers", 132_000),
    ("crops-field-fibre", 140_000),
    ("crops-kitchen-garden", 640_000),
    ("crops-vegetables", 690_000),
    ("crops-fruit", 222_000),
    ("residential-electrical-clipart", 85_000),
];
const CROPS_TOTAL_LIMIT: u64 = 1_739_598 * 105 / 100;
const TOTAL_LIMIT: u64 = 1_885_000;

/// The SHA-256 of each file of `assets/stencils/`: a change of a file is seen, and the clipart is the file made, byte for byte.
const DIGESTS: [(&str, &str); 6] = [
    ("crops-flowers", "75bd705b48457530e81f67ad73890602070dcd824eea4c4f9500a19d5cbe985b"),
    ("crops-field-fibre", "9d12083ca1279809019d218632a04e5b4a3bf0c8b455c1bae1d2414dd098fbaa"),
    ("crops-kitchen-garden", "6818cc20b9fe8ea2cb58e02ef56f2119af8b6f4b6cb3ee78d2d2bfb262238f04"),
    ("crops-vegetables", "a2f72abdaf8e6ab59ac201ae1f96dbed3e90cf478cb6de500b4d771ab07d8525"),
    ("crops-fruit", "916e29b178121dacfcb8698610dfdd68989a6bd115586dfb03f39b022e7fb7be"),
    ("residential-electrical-clipart", "4ac11c086638bc8965d7291e7525d0ac1f07f049a0de315b32e949e38093ea3c"),
];

/// The names of the six files.
fn files() -> Vec<String> {
    make::SETS.iter().map(make::Set::file).chain([make::CLIPART.to_owned()]).collect()
}

/// The models of the five committed crop stencils, each with its set.
fn crop_stencils() -> Vec<(&'static make::Set, Document)> {
    make::SETS.iter().map(|set| (set, stencil(&set.file()))).collect()
}

/// Every master of the five committed crop stencils, by its name.
fn committed_crops() -> BTreeMap<String, std::sync::Arc<Master>> {
    let mut out = BTreeMap::new();
    for (set, doc) in crop_stencils() {
        for master in doc.masters.iter() {
            let name = master.name.as_deref().unwrap_or("").to_owned();
            assert!(out.insert(name.clone(), std::sync::Arc::clone(master)).is_none(), "{name}: in {} and in another stencil", set.title);
        }
    }
    out
}

/// The first three groups of a GUID, in capitals.
fn prefix(guid: &str) -> String {
    guid.splitn(4, '-').take(3).collect::<Vec<_>>().join("-").to_ascii_uppercase()
}

/// The downloaded master of the crop `name`.
fn downloaded<'a>(source: &'a source::Source, name: &str) -> &'a Master {
    source.crops.masters.iter().find(|m| m.name.as_deref() == Some(name)).unwrap_or_else(|| panic!("{name}: not in the download"))
}

/// The folder of the stencil files in the repository.
fn assets() -> PathBuf {
    source::repo_root().join("assets/stencils")
}

/// The committed file `name`.
fn committed(name: &str) -> Vec<u8> {
    let path = assets().join(name);
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The model of the committed stencil `name`.
fn stencil(name: &str) -> Document {
    let (doc, opened) = diacraft_native::read(&committed(name), &diacraft_native::Limits::default()).unwrap_or_else(|e| panic!("{name}: {e}"));
    assert_eq!(opened.kind, diacraft_native::Kind::Stencil, "{name}: a stencil");
    assert!(opened.notes.is_empty(), "{name}: read with no note: {:?}", opened.notes);
    doc
}

/// The one top-level shape of a master.
fn top(master: &Master) -> &Shape {
    assert_eq!(master.shapes.len(), 1, "{:?}: one top-level shape", master.name);
    master.shapes.iter().next().unwrap()
}

fn cell<'a>(shape: &'a Shape, name: &str) -> &'a str {
    shape.sheet.cell(name).and_then(|c| c.value.as_ref()).map_or("", |v| v.text())
}

#[test]
fn the_committed_files_are_what_the_generator_makes() {
    let made = make::generate().unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(made.iter().map(|(name, _)| name.clone()).collect::<Vec<_>>(), files());
    // The folder holds these files and no other: a file that the generator no longer makes is gone from it.
    let mut held_names: Vec<String> = std::fs::read_dir(assets()).unwrap().map(|e| e.unwrap().file_name().to_str().unwrap().to_owned()).collect();
    held_names.sort();
    let mut wanted = files();
    wanted.sort();
    assert_eq!(held_names, wanted, "assets/stencils");
    for (name, bytes) in &made {
        let held = committed(name);
        assert!(
            held == *bytes,
            "{name}: the committed file ({} bytes) is not what the generator makes ({} bytes); run `regenerate` with DIACRAFT_WRITE_ART=1",
            held.len(),
            bytes.len()
        );
    }
}

/// The digests of the six files are pinned: the clipart's is the one the file has.
#[test]
fn each_file_has_its_pinned_digest() {
    for (id, digest) in DIGESTS {
        let found = source::digest(&committed(&format!("{id}.diacraft-stencil")));
        assert_eq!(found, digest, "{id}");
    }
}

/// Writes the six files when `DIACRAFT_WRITE_ART=1`, and says the size and digest of each.
#[test]
#[ignore = "writes the files of assets/stencils: run it with DIACRAFT_WRITE_ART=1"]
fn regenerate() {
    if std::env::var("DIACRAFT_WRITE_ART").as_deref() != Ok("1") {
        return;
    }
    std::fs::create_dir_all(assets()).unwrap();
    for (name, bytes) in make::generate().unwrap_or_else(|e| panic!("{e}")) {
        std::fs::write(assets().join(&name), &bytes).unwrap();
        println!("{name}: {} bytes, SHA-256 {}", bytes.len(), source::digest(&bytes));
    }
}

/// The owner's five lists (2026-12-03), as the repository holds them: one line `stencil TAB crop` for each of the 250.
const SETS_FILE: &str = "crates/engine/tests/it/garden_art/sets.tsv";

#[test]
fn the_five_crop_lists_hold_each_crop_once_and_not_the_three() {
    let path = source::repo_root().join(SETS_FILE);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    let mut names = BTreeSet::new();
    for line in text.lines() {
        let (set, name) = line.split_once('\t').unwrap_or_else(|| panic!("a line of two columns: {line:?}"));
        *counts.entry(set).or_insert(0) += 1;
        assert!(names.insert(name.to_owned()), "{name}: in two stencils, or twice in one");
    }
    let wanted = [("Field and Fibre Crops", 16), ("Flowers", 13), ("Fruit", 26), ("Kitchen Garden", 92), ("Vegetables", 103)];
    assert_eq!(counts, BTreeMap::from(wanted));
    assert_eq!(names.len(), 250);
    assert_eq!(make::LEFT_OUT, ["Cannabis", "Hemp", "Psilocybin Mushroom"]);
    assert!(make::LEFT_OUT.iter().all(|n| !names.contains(*n)), "the three are in no list");
    // The lists and the three are the source index, and nothing else.
    let source = source::read().unwrap_or_else(|e| panic!("{e}"));
    let mut all: BTreeSet<String> = names;
    all.extend(make::LEFT_OUT.iter().map(|n| (*n).to_owned()));
    assert_eq!(all, source.index.iter().map(|r| r.name.clone()).collect::<BTreeSet<_>>(), "the 250 and the three are the rows of the index");
}

/// Each crop of the source index but the three is a master of one of the five stencils, the one its list says, with the comment, the SVG path and the licence of the
/// download, its `ID`, and a `UniqueID` and `BaseID` of its own: the picture moved to the centre of the ring, so every crop master took new identities (the owner, 2026-12-08).
#[test]
fn every_crop_of_the_source_index_but_the_three_is_in_one_stencil() {
    let source = source::read().unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(source.index.len(), 253, "the rows of the source index");
    for (set, doc) in crop_stencils() {
        assert_eq!(doc.title.as_ref(), set.title);
        let names: BTreeSet<&str> = doc.masters.iter().map(|m| m.name.as_deref().unwrap_or("")).collect();
        assert_eq!(names, set.crops(), "{}: the crops of its list", set.title);
    }
    let by_name = committed_crops();
    assert_eq!(by_name.len(), 250);
    let mut paths = BTreeSet::new();
    // The first three groups of every GUID of the download, and of every new one: all the VSDX application keeps of a `UniqueID`, so what tells two masters apart there.
    let mut prefixes: BTreeSet<String> =
        source.crops.masters.iter().flat_map(|m| [m.unique_id.as_deref(), m.raw.get("BaseID")]).map(|g| prefix(g.unwrap())).collect();
    assert_eq!(prefixes.len(), 506, "two GUIDs for each master of the download");
    for row in &source.index {
        if make::LEFT_OUT.contains(&row.name.as_str()) {
            assert!(!by_name.contains_key(&row.name), "{}: in a stencil", row.name);
            continue;
        }
        let master = by_name.get(&row.name).unwrap_or_else(|| panic!("{}: no master", row.name));
        let comment = cell(top(master), "Comment");
        assert!(comment.contains(&row.svg) && comment.ends_with("CC0-1.0"), "{}: the comment names its SVG and the licence: {comment}", row.name);
        assert!(paths.insert(row.svg.as_str()), "{}: the SVG path twice", row.svg);
        let theirs = downloaded(&source, &row.name);
        for (what, guid) in [("UniqueID", master.unique_id.as_deref()), ("BaseID", master.raw.get("BaseID"))] {
            let guid = guid.unwrap_or_else(|| panic!("{}: no {what}", row.name));
            let groups: Vec<&str> = guid.strip_prefix('{').and_then(|g| g.strip_suffix('}')).expect("braces").split('-').collect();
            assert_eq!(groups.iter().map(|g| g.len()).collect::<Vec<_>>(), [8, 4, 4, 4, 12], "{}: {what} {guid}", row.name);
            assert!(groups.concat().bytes().all(|b| b.is_ascii_digit() || (b'A'..=b'F').contains(&b)), "{}: {what} {guid}", row.name);
            assert!(groups[2].starts_with('4') && "89AB".contains(&groups[3][..1]), "{}: {what} {guid} is of the version 4 form", row.name);
            assert!(prefixes.insert(prefix(guid)), "{}: {what} {guid} is the download's, or another master's", row.name);
        }
        assert_eq!(master.id, theirs.id, "{}: the ID is kept", row.name);
    }
    for crop in ["Corn", "Pumpkin"] {
        for name in [crop.to_owned(), format!("{crop} (24 px Design)"), format!("{crop} (32 px Design)"), format!("{crop} (64 px Design)")] {
            assert!(by_name.contains_key(&name), "{name}");
        }
    }
}

#[test]
fn each_file_is_within_its_byte_limit() {
    let (mut total, mut crops) = (0, 0);
    for (id, limit) in LIMITS {
        let length = committed(&format!("{id}.diacraft-stencil")).len() as u64;
        println!("{id}: {length} bytes of {limit}");
        assert!(length <= limit, "{id}: {length} bytes, over its limit of {limit}");
        total += length;
        if id.starts_with("crops-") {
            crops += length;
        }
    }
    println!("the five crop files: {crops} bytes of {CROPS_TOTAL_LIMIT}; all: {total} bytes of {TOTAL_LIMIT}");
    assert!(crops <= CROPS_TOTAL_LIMIT, "{crops} bytes of crops, over {CROPS_TOTAL_LIMIT}");
    assert!(total <= TOTAL_LIMIT, "{total} bytes in all, over {TOTAL_LIMIT}");
}

/// The `Art` members of a plant master.
fn art_members(master: &Master) -> Vec<&Shape> {
    top(master).children.iter().map(|c| &**c).filter(|c| c.name.as_deref().is_some_and(|n| n.starts_with("Art "))).collect()
}

#[test]
fn no_crop_shows_a_seam() {
    let source = source::read().unwrap_or_else(|e| panic!("{e}"));
    let crops = committed_crops();
    assert_eq!(crops.len(), 250);
    let results: Vec<(String, seam::Difference)> = crops
        .values()
        .map(|master| {
            let label = master.name.as_deref().unwrap_or("");
            let theirs = downloaded(&source, label);
            let reference = seam::draw(top(theirs)).unwrap_or_else(|e| panic!("{label}: {e}"));
            let ours = seam::draw(top(master)).unwrap_or_else(|e| panic!("{label}: {e}"));
            (label.to_owned(), seam::compare(&reference, &ours).unwrap_or_else(|e| panic!("{label}: {e}")))
        })
        .collect();
    let report = seam::report(&results);
    println!("{report}");
    let failed: Vec<&str> = results.iter().filter(|(_, r)| !r.holds()).map(|(name, _)| name.as_str()).collect();
    assert!(failed.is_empty(), "{} crops show a seam or change too much:\n{report}", failed.len());
}

/// The Shape Data rows of a plant, in their order, with the value of each: the source holds no spacing, dates or germination days.
fn expected_data(variety: &str) -> Vec<[String; 6]> {
    let row = |name: &str, kind: &str, label: &str, format: &str, value: String, unit: &str| {
        [name.to_owned(), kind.to_owned(), label.to_owned(), format.to_owned(), value, unit.to_owned()]
    };
    vec![
        row("Variety", "0", "Variety", "", variety.to_owned(), "STR"),
        row("Spacing", "2", "Spacing", "0.## u", "0".to_owned(), "IN"),
        row("Sown", "5", "Sowing date", &diacraft_calc::field_picture(24), "0".to_owned(), ""),
        row("GermMin", "2", "Germination from (days)", "0", "0".to_owned(), ""),
        row("GermMax", "2", "Germination to (days)", "0", "0".to_owned(), ""),
    ]
}

const PROMPTS: [&str; 5] = [
    "Plants with the same name share the values below. Keep each variety's name different.",
    "Distance between the centers of two plants, such as 6 in or 15 cm.",
    "Type 2027-05-01, or 5/1/2027 with the month first.",
    "The first day the seeds may come up, in days after sowing.",
    "The last day the seeds should have come up, in days after sowing.",
];

fn section<'a>(shape: &'a Shape, name: &str) -> &'a diacraft_doc::Section {
    shape.sheet.sections.iter().find(|s| s.name.as_str() == name).map(|s| &**s).unwrap_or_else(|| panic!("{:?}: no {name} section", shape.name))
}

fn row_value<'a>(row: &'a diacraft_doc::Row, name: &str) -> &'a str {
    row.cells.get(name).and_then(|c| c.value.as_ref()).map_or("", |v| v.text())
}

fn row_unit<'a>(row: &'a diacraft_doc::Row, name: &str) -> &'a str {
    row.cells.get(name).and_then(|c| c.unit.as_deref()).unwrap_or("")
}

fn formula_of(shape: &Shape, name: &str) -> String {
    let found = shape.sheet.cell(name).unwrap_or_else(|| panic!("{:?}: no {name}", shape.name));
    match &found.formula {
        diacraft_doc::FormulaSlot::Local(f) => f.source.to_string(),
        other => panic!("{:?}.{name}: not a local formula: {other:?}", shape.name),
    }
}

/// Checks the shape tree of one plant master against as revised at 4a2a529a3.
fn check_plant(master: &Master, variety: &str, comment: &str) {
    let name = variety.to_owned();
    let group = top(master);
    check_group(group, &name, variety, comment);
    check_data(group, &name, variety);
    check_rows(group, &name);
    // The members: the footprint, the art, and the dates.
    let members: Vec<&Shape> = group.children.iter().map(|c| &**c).collect();
    assert!(members.len() >= 3, "{name}: a footprint, art and the dates");
    let ids: Vec<u32> = members.iter().map(|m| m.id).collect();
    assert_eq!(ids, (6..6 + members.len() as u32).collect::<Vec<_>>(), "{name}: the IDs");
    check_footprint(members[0], &name);
    check_art(&members[1..members.len() - 1], &name);
    check_dates(members[members.len() - 1], &name);
    check_icon(master, &name);
}

fn check_group(group: &Shape, name: &str, variety: &str, comment: &str) {
    assert_eq!(group.id, 5, "{name}: the group's ID");
    assert_eq!(group.kind, diacraft_doc::ShapeType::Group);
    assert_eq!(group.name.as_deref(), Some(variety));
    assert_eq!(group.name_u.as_deref(), Some(variety));
    assert!(group.text.is_none(), "{name}: the group has no text");
    assert!(group.sheet.sections.iter().all(|s| s.name.as_str() != "Geometry"), "{name}: the group has no geometry");
    assert_eq!(cell(group, "Comment"), comment, "{name}: the comment is the master's, unchanged");
    for (cell_name, wanted) in [("LockAspect", "1"), ("LockRotate", "1"), ("SelectMode", "1"), ("IsTextEditTarget", "0"), ("ObjType", "4")] {
        assert_eq!(cell(group, cell_name), wanted, "{name}: {cell_name}");
    }
    for cell_name in ["FillPattern", "LinePattern"] {
        assert_eq!(cell(group, cell_name), "0", "{name}: {cell_name}");
    }
    assert_eq!(formula_of(group, "Width"), "GUARD(IF(Prop.Spacing>0,Prop.Spacing,1*IF(DropOnPageScale>0,DropOnPageScale,1)))", "{name}");
    assert_eq!(formula_of(group, "Height"), "GUARD(Width)", "{name}");
    assert_eq!(formula_of(group, "LocPinX"), "Width*0.5", "{name}");
    assert_eq!(formula_of(group, "LocPinY"), "Height*0.5", "{name}");
}

fn check_data(group: &Shape, name: &str, variety: &str) {
    // Shape Data, in order.
    let data = section(group, "Property");
    let rows: Vec<_> = data.rows.iter().collect();
    let wanted = expected_data(variety);
    assert_eq!(rows.len(), wanted.len(), "{name}: five rows");
    for ((row, want), (index, prompt)) in rows.iter().zip(&wanted).zip(PROMPTS.iter().enumerate()) {
        let [row_name, kind, label, format, value, unit] = want;
        assert_eq!(row.name.as_deref(), Some(row_name.as_str()), "{name}");
        assert_eq!(row_value(row, "Type"), kind, "{name}.{row_name}: Type");
        assert_eq!(row_value(row, "Label"), label, "{name}.{row_name}: Label");
        assert_eq!(row_value(row, "Prompt"), *prompt, "{name}.{row_name}: Prompt");
        assert_eq!(row_value(row, "Format"), format, "{name}.{row_name}: Format");
        assert_eq!(row_value(row, "Value"), value, "{name}.{row_name}: Value");
        assert_eq!(row_unit(row, "Value"), unit, "{name}.{row_name}: unit");
        assert_eq!(row_value(row, "SortKey"), format!("{:04}", index + 1), "{name}.{row_name}: SortKey");
        assert_eq!(row_value(row, "Verify"), "1", "{name}.{row_name}: Verify");
        assert_eq!(row_value(row, "Invisible"), "0", "{name}.{row_name}: Invisible");
        assert_eq!(row_value(row, "Calendar"), "0", "{name}.{row_name}: Calendar");
    }
}

/// The `User` rows and the menu row.
fn check_rows(group: &Shape, name: &str) {
    // User rows.
    let user: Vec<_> = section(group, "User").rows.iter().collect();
    let names: Vec<_> = user.iter().map(|r| r.name.as_deref().unwrap_or("")).collect();
    assert_eq!(names, ["DiaCraftPart", "Block", "BlockRow", "BlockColumn", "Tint"], "{name}: the User rows");
    assert_eq!((row_value(user[0], "Value"), row_unit(user[0], "Value")), ("plant", "STR"), "{name}: the marker");
    for row in &user[1..4] {
        assert_eq!((row_value(row, "Value"), row_unit(row, "Value")), ("0", ""), "{name}: {:?}", row.name);
    }
    let tint = user[4].cells.get("Value").unwrap();
    assert!(matches!(&tint.formula, diacraft_doc::FormulaSlot::Local(f) if &*f.source == "RGB(112,146,86)"), "{name}: Tint");

    // The menu row.
    let actions: Vec<_> = section(group, "Actions").rows.iter().collect();
    assert_eq!(actions.len(), 1, "{name}: one menu row");
    assert_eq!(actions[0].name.as_deref(), Some("RepeatPlants"));
    assert_eq!(row_value(actions[0], "Menu"), "Repeat Plants...");
    assert_eq!(row_value(actions[0], "Action"), "");
    assert_eq!(actions[0].cells.len(), 2, "{name}: Menu and an empty Action and no other cell");
}

fn check_footprint(footprint: &Shape, name: &str) {
    assert_eq!(footprint.name.as_deref(), Some("Footprint"));
    check_frame(footprint, name, "GUARD(Sheet.5!Width*0.5)", "GUARD(Sheet.5!Height*0.5)", "GUARD(Sheet.5!Width)", "GUARD(Sheet.5!Height)");
    assert_eq!((cell(footprint, "FillPattern"), cell(footprint, "LinePattern")), ("0", "2"), "{name}: a dashed ring with no fill");
    assert!(footprint.sheet.cell("FillForegndTrans").is_none(), "{name}: no transparency");
    assert_eq!(formula_of(footprint, "LineColor"), "Sheet.5!User.Tint", "{name}");
    let ring = section(footprint, "Geometry");
    assert_eq!(ring.rows.len(), 1);
    assert_eq!(ring.rows.iter().next().unwrap().row_type.as_deref(), Some("Ellipse"));
    let no_show = ring.cells.get("NoShow").unwrap_or_else(|| panic!("{name}: NoShow"));
    assert!(matches!(&no_show.formula, diacraft_doc::FormulaSlot::Local(f) if &*f.source == "Sheet.5!Prop.Spacing<=0"), "{name}: NoShow");
}

fn check_art(art: &[&Shape], name: &str) {
    for (at, member) in art.iter().enumerate() {
        assert_eq!(member.name.as_deref(), Some(format!("Art {}", at + 1).as_str()), "{name}");
        check_frame(
            member,
            name,
            "GUARD(Sheet.5!Width*0.5)",
            "GUARD(Sheet.5!Height*0.5)",
            "GUARD(Sheet.5!Width*IF(Sheet.5!Prop.Spacing>0,0.6,1))",
            "GUARD(Sheet.5!Height*IF(Sheet.5!Prop.Spacing>0,0.6,1))",
        );
        assert_eq!((cell(member, "LinePattern"), cell(member, "FillPattern")), ("0", "1"), "{name}");
        assert!(cell(member, "FillForegnd").starts_with('#'), "{name}: the art's own colour as a constant");
        let geometry: Vec<_> = member.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").collect();
        assert!((1..=8).contains(&geometry.len()), "{name}: at most 8 sections, {}", geometry.len());
        for part in geometry {
            assert_eq!(part.cells.get("NoLine").and_then(|c| c.value.as_ref()).map(|v| v.text()), Some("1"), "{name}: NoLine");
            let kinds: Vec<_> = part.rows.iter().map(|r| r.row_type.as_deref().unwrap_or("")).collect();
            assert!(!kinds.is_empty() && kinds.len() % 2 == 0, "{name}: pairs of rows");
            for pair in kinds.chunks(2) {
                assert_eq!(pair, ["RelMoveTo", "PolylineTo"], "{name}: a RelMoveTo row and one PolylineTo row");
            }
        }
    }
}

fn check_dates(dates: &Shape, name: &str) {
    assert_eq!(dates.name.as_deref(), Some("Dates"));
    assert!(dates.text.is_none(), "{name}: no text in the master");
    check_frame(dates, name, "GUARD(Sheet.5!Width*0.5)", "GUARD(Sheet.5!Height*0.2)", "GUARD(Sheet.5!Width)", "GUARD(Sheet.5!Height*0.4)");
    for margin in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"] {
        assert_eq!(cell(dates, margin), "0", "{name}: {margin}");
    }
    assert_eq!((cell(dates, "VerticalAlign"), cell(dates, "LockTextEdit")), ("1", "1"), "{name}");
    let paragraph = section(dates, "Paragraph").rows.iter().next().unwrap().clone();
    assert_eq!((paragraph.ix, row_value(&paragraph, "HorzAlign")), (Some(0), "1"), "{name}");
    let character = section(dates, "Character").rows.iter().next().unwrap().clone();
    assert_eq!(character.ix, Some(0));
    let size = character.cells.get("Size").unwrap();
    assert!((size.value.as_ref().unwrap().number().unwrap() - 6.0 / 72.0).abs() < 1e-9 && size.unit.as_deref() == Some("PT"), "{name}: 6 pt");
    let colour = character.cells.get("Color").unwrap();
    assert!(matches!(&colour.formula, diacraft_doc::FormulaSlot::Local(f) if &*f.source == "RGB(31,58,45)"), "{name}: Color");
    let rect = section(dates, "Geometry");
    let flag = |n: &str| rect.cells.get(n).and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned());
    assert_eq!((flag("NoFill"), flag("NoLine")), (Some("1".to_owned()), Some("1".to_owned())), "{name}: no fill and no line");
    let kinds: Vec<_> = rect.rows.iter().map(|r| r.row_type.as_deref().unwrap_or("")).collect();
    assert_eq!(kinds, ["RelMoveTo", "RelLineTo", "RelLineTo", "RelLineTo", "RelLineTo"], "{name}");
}

fn check_frame(member: &Shape, name: &str, pin_x: &str, pin_y: &str, width: &str, height: &str) {
    for (cell_name, wanted) in [("PinX", pin_x), ("PinY", pin_y), ("Width", width), ("Height", height)] {
        assert_eq!(formula_of(member, cell_name), wanted, "{name}.{:?}: {cell_name}", member.name);
    }
    assert_eq!(formula_of(member, "LocPinX"), "Width*0.5", "{name}.{:?}", member.name);
    assert_eq!(formula_of(member, "LocPinY"), "Height*0.5", "{name}.{:?}", member.name);
}

fn check_icon(master: &Master, name: &str) {
    use base64::Engine as _;
    let text = master.icon.as_deref().unwrap_or_else(|| panic!("{name}: no icon"));
    let bytes = base64::engine::general_purpose::STANDARD.decode(text).unwrap_or_else(|e| panic!("{name}: {e}"));
    assert!(bytes.len() <= 4_096, "{name}: an icon of {} bytes", bytes.len());
    let reader = png::Decoder::new(std::io::Cursor::new(&bytes)).read_info().unwrap_or_else(|e| panic!("{name}: {e}"));
    let info = reader.info();
    assert_eq!((info.width, info.height), (32, 32), "{name}: 32 x 32");
}

#[test]
fn every_plant_holds_the_rows_the_garden_rules_read() {
    let source = source::read().unwrap_or_else(|e| panic!("{e}"));
    let comment_of = |variety: &str| {
        let m = source.crops.masters.iter().find(|m| m.name.as_deref() == Some(variety)).unwrap_or_else(|| panic!("{variety}: not in the download"));
        cell(top(m), "Comment").to_owned()
    };
    let complete = committed_crops();
    assert_eq!(complete.len(), 250);
    for master in complete.values() {
        let variety = master.name.as_deref().unwrap_or("").to_owned();
        check_plant(master, &variety, &comment_of(&variety));
    }
}

/// A cell's number on the page, through the engine.
fn number(s: &Session, id: u32, cell_name: &str) -> f64 {
    let doc = s.document().unwrap();
    let page = doc.pages.iter().next().unwrap().id;
    let at = doc.find_shape(diacraft_doc::Owner::Page(page), id).unwrap_or_else(|| panic!("no shape {id}"));
    diacraft_doc::Resolver::new(doc)
        .resolve(&diacraft_doc::SheetRef::Shape(at), &diacraft_doc::CellAddr::direct(cell_name))
        .and_then(|r| r.value.cell.and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number))
        .unwrap_or_else(|| panic!("{cell_name}: no number"))
}

#[test]
fn a_drop_sizes_a_plant_by_its_spacing_and_the_page_scale() {
    let dir = Dir::new();
    for (scale, plain_width) in [(None, 1.0), (Some((1.0, 12.0)), 12.0)] {
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({}));
        if let Some((paper, drawing)) = scale {
            run(&mut s, "page.scale", json!({ "paper": paper, "drawing": drawing }));
        }
        let page = s.document().unwrap().pages.iter().next().unwrap().id;
        // A plant of each of the five stencils sizes itself the same way.
        for (set, first) in make::SETS.iter().zip(["Borage", "Barley", "Adjuma Pepper", "Acorn Squash", "Almond"]) {
            let file = set.file();
            let path = dir.write(&file, &committed(&file));
            let stencil = run(&mut s, "stencil.open", json!({ "path": path }))["id"].as_str().unwrap().to_owned();
            let made = run(&mut s, "shape.drop", json!({ "stencil": stencil, "master": first, "page": page, "x": 5.0, "y": 8.0 }));
            let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
            assert!((number(&s, id, "Width") - plain_width).abs() < 1e-9, "{scale:?}: {first}");
            run(&mut s, "edit.undo", json!({}));
            run(&mut s, "stencil.close", json!({ "id": stencil }));
        }
        // The plants a person grows in a bed are in Vegetables.
        let vegetables = make::SETS[3].file();
        let path = dir.write(&vegetables, &committed(&vegetables));
        let opened = run(&mut s, "stencil.open", json!({ "path": path }))["id"].as_str().unwrap().to_owned();
        let drop = |s: &mut Session, master: &str, x: f64| -> u32 {
            let made = run(s, "shape.drop", json!({ "stencil": opened, "master": master, "page": page, "x": x, "y": 4.0 }));
            u32::try_from(made["id"].as_u64().unwrap()).unwrap()
        };
        let carrot = drop(&mut s, "Carrot", 3.0);
        let width = number(&s, carrot, "Width");
        assert!((width - plain_width).abs() < 1e-9, "{scale:?}: with no spacing {width}, not {plain_width}");
        // The file holds no spacing: it is typed in Shape Data, and it sizes the plant.
        let space = |s: &mut Session, id: u32, value: &str| run(s, "shapedata.set", json!({ "id": id, "row": "Spacing", "value": value }));
        let lettuce = drop(&mut s, "Bibb Lettuce", 6.0);
        space(&mut s, lettuce, "12 in");
        let width = number(&s, lettuce, "Width");
        assert!((width - 12.0).abs() < 1e-9, "{scale:?}: a spacing of 12 in makes it {width} wide");
        let radish = drop(&mut s, "Cherry Bell Radish", 8.0);
        space(&mut s, radish, "6 in");
        assert!((number(&s, radish, "Width") - 6.0).abs() < 1e-9, "{scale:?}: a spacing of 6 in");
        assert!((number(&s, radish, "Height") - 6.0).abs() < 1e-9, "{scale:?}");
        // With no spacing the art fills the box and no ring shows; with one the art takes 0.6 of it, at its centre, and the ring shows.
        for (plant, spaced, size) in [(carrot, false, plain_width), (lettuce, true, 12.0), (radish, true, 6.0)] {
            let doc = s.document().unwrap();
            let group = doc.pages.iter().next().unwrap().shapes.iter().find(|sh| sh.id == plant).unwrap();
            let members: Vec<u32> = group.children.iter().map(|c| c.id).collect();
            let at = doc.find_shape(diacraft_doc::Owner::Page(page), members[0]).unwrap();
            let ring = diacraft_doc::Resolver::new(doc)
                .resolve(&diacraft_doc::SheetRef::Shape(at), &diacraft_doc::CellAddr::in_section("Geometry", Some(0), "NoShow"))
                .and_then(|r| r.value.cell.and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number));
            assert_eq!(ring, Some(if spaced { 0.0 } else { 1.0 }), "{scale:?}: the footprint's NoShow");
            let share = if spaced { 0.6 } else { 1.0 };
            let (art_width, art_pin) = (number(&s, members[1], "Width"), number(&s, members[1], "PinY"));
            assert!((art_width - size * share).abs() < 1e-9, "{scale:?}: art {art_width} wide in a plant of {size}");
            assert!((art_pin - size * 0.5).abs() < 1e-9, "{scale:?}: art pinned at {art_pin}");
        }
    }
}

/// The corners `(left, bottom, right, top)` of what the member of a master paints, as shares of the member's box: the start of each outline (its `RelMoveTo` row) and the points of its
/// `POLYLINE` constant.
fn painted_shares(member: &Shape) -> Vec<(f64, f64)> {
    let mut points = Vec::new();
    for section in member.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry") {
        for row in section.rows.iter() {
            match row.row_type.as_deref() {
                Some("RelMoveTo") => points.push((row_value(row, "X").parse().unwrap(), row_value(row, "Y").parse().unwrap())),
                Some("PolylineTo") => {
                    let text = row_value(row, "A").strip_prefix("POLYLINE(0,0,").and_then(|t| t.strip_suffix(')')).expect("a constant of shares");
                    let numbers: Vec<f64> = text.split(',').map(|n| n.parse().unwrap()).collect();
                    points.extend(numbers.as_chunks::<2>().0.iter().map(|&[x, y]| (x, y)));
                }
                other => panic!("a row of type {other:?}"),
            }
        }
    }
    points
}

/// The centre of a box that holds every point.
fn centre_of(points: &[(f64, f64)]) -> (f64, f64) {
    let (mut low, mut high) = ((f64::MAX, f64::MAX), (f64::MIN, f64::MIN));
    for (x, y) in points {
        low = (low.0.min(*x), low.1.min(*y));
        high = (high.0.max(*x), high.1.max(*y));
    }
    assert!(!points.is_empty(), "a picture paints something");
    ((low.0 + high.0) * 0.5, (low.1 + high.1) * 0.5)
}

/// A plant with a spacing has its crop picture at the centre of its dashed ring, on the Raised Bed Garden template in both unit systems (the owner's ruling of 2026-12-08; the date words
/// may lie over the picture). The picture's frame is centred exactly; what it paints is centred to within the margins the source art keeps inside its own box, which are at most
/// 0.06 of the box, so 0.036 of the ring's width at the picture's share of 0.6.
#[test]
fn a_plant_with_a_spacing_has_its_picture_at_the_centre_of_its_ring() {
    let crops = [
        ("crops-vegetables", "Bibb Lettuce"),
        ("crops-vegetables", "Carrot"),
        ("crops-vegetables", "Cherry Bell Radish"),
        ("crops-flowers", "Sunflower"),
        ("crops-fruit", "Strawberry"),
        // The widest margin of the 250.
        ("crops-kitchen-garden", "Sage"),
    ];
    for (units, spacing) in [("us", "12 in"), ("metric", "30 cm")] {
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({ "template": "raised_bed_garden", "units": units }));
        let page = s.document().unwrap().pages.iter().next().unwrap().id;
        for (set, crop) in crops {
            run(&mut s, "stencil.open", json!({ "id": set }));
            let made = run(&mut s, "shape.drop", json!({ "stencil": set, "master": crop, "page": page, "x": 3.0, "y": 4.0 }));
            let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
            run(&mut s, "shapedata.set", json!({ "id": id, "page": page, "row": "Spacing", "value": spacing }));
            let committed = stencil(&format!("{set}.diacraft-stencil"));
            let master = committed.masters.iter().find(|m| m.name.as_deref() == Some(crop)).unwrap_or_else(|| panic!("{crop}: no master"));
            let pictures: Vec<&Shape> = top(master)
                .children
                .iter()
                .map(std::sync::Arc::as_ref)
                .filter(|c| c.name.as_deref().is_some_and(|n| n.starts_with("Art ")))
                .collect();
            let members: Vec<u32> = {
                let doc = s.document().unwrap();
                let group = doc.pages.iter().next().unwrap().shapes.iter().find(|sh| sh.id == id).unwrap();
                group.children.iter().map(|c| c.id).collect()
            };
            // The first member is the ring, the last the dates, the others the picture.
            assert_eq!(members.len(), pictures.len() + 2, "{units} {crop}");
            let ring = members[0];
            let ring_width = number(&s, ring, "Width");
            let ring_centre = (number(&s, ring, "PinX"), number(&s, ring, "PinY"));
            assert!(ring_width > 0.0, "{units} {crop}: a ring");
            let mut painted = Vec::new();
            for (member, shape) in members[1..members.len() - 1].iter().zip(&pictures) {
                let (width, height) = (number(&s, *member, "Width"), number(&s, *member, "Height"));
                let (x, y) = (number(&s, *member, "PinX"), number(&s, *member, "PinY"));
                assert!(
                    (x - ring_centre.0).abs() < 1e-9 && (y - ring_centre.1).abs() < 1e-9,
                    "{units} {crop}: the picture's frame is pinned at ({x}, {y}), the ring's centre is {ring_centre:?}"
                );
                painted.extend(painted_shares(shape).into_iter().map(|(u, v)| (x + (u - 0.5) * width, y + (v - 0.5) * height)));
            }
            let (x, y) = centre_of(&painted);
            let off = (x - ring_centre.0).abs().max((y - ring_centre.1).abs()) / ring_width;
            assert!(off < 0.036, "{units} {crop}: what the picture paints is centred {off:.4} of the ring's width from the ring's centre");
        }
    }
}

/// The pixels of a master's icon as RGBA, with the side it is.
fn icon_of(master: &Master) -> (u32, u32, Vec<[u8; 4]>, usize) {
    use base64::Engine as _;
    let name = master.name.as_deref().unwrap_or("");
    let text = master.icon.as_deref().unwrap_or_else(|| panic!("{name}: no icon"));
    let bytes = base64::engine::general_purpose::STANDARD.decode(text).unwrap_or_else(|e| panic!("{name}: {e}"));
    let (width, height, pixels) = icon::decode_png(&bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
    (width, height, pixels, bytes.len())
}

#[test]
fn every_icon_is_a_small_png_of_at_most_64_colours() {
    let crops = committed_crops();
    assert_eq!(crops.len(), 250);
    for master in crops.values() {
        let label = master.name.as_deref().unwrap_or("");
        let (width, height, pixels, length) = icon_of(master);
        assert_eq!((width, height), (32, 32), "{label}");
        assert!(length <= icon::MOST_BYTES, "{label}: an icon of {length} bytes");
        let colours: BTreeSet<[u8; 4]> = pixels.into_iter().collect();
        assert!(colours.len() <= icon::MOST_COLOURS, "{label}: {} colours", colours.len());
    }
}

#[test]
fn the_clipart_keeps_its_credits() {
    let source = source::read().unwrap_or_else(|e| panic!("{e}"));
    let doc = stencil(make::CLIPART);
    assert_eq!(doc.masters.len(), 11);
    assert_eq!(source.clipart.masters.len(), 11);
    let mut cc_by = Vec::new();
    for (ours, theirs) in doc.masters.iter().zip(source.clipart.masters.iter()) {
        let name = ours.name.as_deref().unwrap_or("").to_owned();
        assert_eq!(ours.name, theirs.name);
        assert_eq!((ours.id, &ours.unique_id, &ours.icon), (theirs.id, &theirs.unique_id, &theirs.icon), "{name}: the master is unchanged");
        assert_eq!(ours.shapes, theirs.shapes, "{name}: the shapes are unchanged");
        let credits = top(ours);
        let data = section(credits, "Property");
        let value = |row: &str| {
            data.rows
                .iter()
                .find(|r| r.name.as_deref() == Some(row))
                .map(|r| row_value(r, "Value").to_owned())
                .unwrap_or_else(|| panic!("{name}: no {row} row"))
        };
        for row in ["Artist", "Licence", "Source", "Adaptation"] {
            assert!(!value(row).is_empty(), "{name}: {row}");
        }
        if value("Licence").contains("CC BY 4.0") {
            // The licence asks for its link; the public-domain pieces of the download hold none.
            assert_eq!(value("Artist"), "im_tau", "{name}");
            assert!(value("LicenceURL").contains("creativecommons.org/licenses/by/4.0"), "{name}");
            cc_by.push(name);
        } else {
            assert_eq!(value("Artist"), "MdeVicente", "{name}");
        }
    }
    assert_eq!(cc_by.len(), 3, "the three breaker symbols: {cc_by:?}");
    assert!(cc_by.iter().all(|n| n.contains("breaker symbol")), "{cc_by:?}");
}

#[test]
fn every_file_opens_and_drops() {
    let dir = Dir::new();
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    let page = s.document().unwrap().pages.iter().next().unwrap().id;
    // A master of each file, by the order of `files`.
    let named = ["Sunflower", "Wheat", "Basil", "Cherry Tomato", "Almond", "Dwelling distribution board"];
    for (name, master) in files().iter().zip(named) {
        let total = if name == make::CLIPART { 11 } else { stencil(name).masters.len() };
        let path = dir.write(name, &committed(name));
        let opened: Value = run(&mut s, "stencil.open", json!({ "path": path }));
        assert_eq!(opened["masters_total"], total, "{name}: {opened}");
        assert_eq!(opened["file"]["warning_count"], 0, "{name}: {opened}");
        assert_eq!(opened["file"]["variant"], "diacraft-stencil", "{name}");
        let id = opened["id"].as_str().unwrap().to_owned();
        let dropped = run(&mut s, "shape.drop", json!({ "stencil": id, "master": master, "page": page, "x": 4.0, "y": 4.0 }));
        assert!(dropped["id"].as_u64().is_some(), "{name}: {dropped}");
        run(&mut s, "stencil.close", json!({ "id": id }));
    }
}

/// The pictures of a form of the art against the downloaded art.
fn differences(source: &source::Source, form: outline::Form) -> Vec<(String, seam::Difference)> {
    let doc = make::all_crops(&source.crops, form).unwrap_or_else(|e| panic!("{e}"));
    doc.masters
        .iter()
        .map(|ours| {
            let name = ours.name.as_deref().unwrap_or("");
            let theirs = downloaded(source, name);
            let reference = seam::draw(top(theirs)).unwrap_or_else(|e| panic!("{name}: {e}"));
            let made = seam::draw(top(ours)).unwrap_or_else(|e| panic!("{name}: {e}"));
            (name.to_owned(), seam::compare(&reference, &made).unwrap_or_else(|e| panic!("{name}: {e}")))
        })
        .collect()
}

/// A measurement, not a check: each form of the art against the downloaded art, with the bytes of its file and the sizes of its geometry.
#[test]
#[ignore = "a measurement of the forms of the art: run it with --run-ignored only"]
fn measure_the_forms() {
    let source = source::read().unwrap_or_else(|e| panic!("{e}"));
    for form in [outline::Form::PerPolygon, outline::Form::Packed, outline::Form::United] {
        let (mut members, mut rings, mut points, mut downloaded) = (0_usize, 0_usize, 0_usize, 0_usize);
        for master in source.crops.masters.iter().filter(|m| !make::LEFT_OUT.contains(&m.name.as_deref().unwrap_or(""))) {
            let polygons = outline::polygons_of(master).unwrap_or_else(|e| panic!("{e}"));
            downloaded += polygons.len();
            let areas = outline::areas(&polygons, form).unwrap_or_else(|e| panic!("{e}"));
            members += areas.len();
            for area in &areas {
                rings += area.sections.len();
                points += area.sections.iter().map(Vec::len).sum::<usize>();
            }
        }
        let doc = make::all_crops(&source.crops, form).unwrap_or_else(|e| panic!("{e}"));
        let bytes = make::written(&doc).unwrap_or_else(|e| panic!("{e}")).len();
        println!("{form:?}: {downloaded} downloaded polygons, {members} members, {rings} sections, {points} points, {bytes} bytes for the file");
        println!("{}", seam::report(&differences(&source, form)));
    }
}

/// Contact sheets of the 250 crops (downloaded, generated, differences) into `DIACRAFT_ART_SHEETS`.
#[test]
#[ignore = "writes contact sheets into DIACRAFT_ART_SHEETS: run it with --run-ignored only"]
fn contact_sheets() {
    let Ok(folder) = std::env::var("DIACRAFT_ART_SHEETS") else { return };
    let source = source::read().unwrap_or_else(|e| panic!("{e}"));
    let forms: [(outline::Form, &str); 2] = [(outline::Form::Packed, "before"), (outline::Form::United, "after")];
    for (form, tag) in forms {
        let doc = make::all_crops(&source.crops, form).unwrap_or_else(|e| panic!("{e}"));
        let pairs: Vec<(seam::Picture, seam::Picture)> = doc
            .masters
            .iter()
            .map(|ours| (seam::draw(top(downloaded(&source, ours.name.as_deref().unwrap()))).unwrap(), seam::draw(top(ours)).unwrap()))
            .collect();
        for (sheet, chunk) in pairs.chunks(45).enumerate() {
            let png = seam::contact_sheet(chunk, 5).unwrap_or_else(|e| panic!("{e}"));
            std::fs::write(std::path::Path::new(&folder).join(format!("{tag}-{sheet:02}.png")), png).unwrap();
        }
    }
}

/// A crop's name with its icon's pixels, downloaded and as the file holds them.
type IconPair = (String, Vec<[u8; 4]>, Vec<[u8; 4]>);

/// Icons before (the downloaded pictures) and after (the files' PNGs), drawn as the Shapes window draws a tile's picture (its art square is 43 points, filtered), on one sheet
/// in `DIACRAFT_ART_SHEETS`, with the worst ten named by their mean difference.
#[test]
#[ignore = "writes icon sheets into DIACRAFT_ART_SHEETS: run it with --run-ignored only"]
fn icon_sheets() {
    use base64::Engine as _;
    let Ok(folder) = std::env::var("DIACRAFT_ART_SHEETS") else { return };
    let source = source::read().unwrap_or_else(|e| panic!("{e}"));
    let crops = committed_crops();
    let engine = base64::engine::general_purpose::STANDARD;
    let pairs: Vec<IconPair> = crops
        .iter()
        .map(|(name, ours)| {
            let theirs = downloaded(&source, name);
            let before = icon::pixels(&engine.decode(theirs.icon.as_deref().unwrap()).unwrap()).unwrap();
            let after = icon_of(ours).2;
            (name.clone(), before, after)
        })
        .collect();
    let mut errors: Vec<(f64, usize)> = pairs
        .iter()
        .enumerate()
        .map(|(at, (_, before, after))| {
            let sum: f64 = before
                .iter()
                .zip(after)
                .map(|(a, b)| (0..4).map(|c| (f64::from(a[c]) - f64::from(b[c])).powi(2)).sum::<f64>() * f64::from(a[3].max(b[3])) / 255.0)
                .sum();
            ((sum / 1024.0).sqrt(), at)
        })
        .collect();
    errors.sort_by(|a, b| b.0.total_cmp(&a.0));
    println!("most mean differences:");
    for (error, at) in errors.iter().take(12) {
        println!("  {} {error:.1} (index {at})", pairs[*at].0);
    }
    let sheet = |side: usize, columns: usize, chosen: &[usize]| -> Vec<u8> {
        let gap = 10;
        let cell = side * 2 + gap * 2;
        let rows = chosen.len().div_ceil(columns);
        let (width, height) = (columns * cell, rows * (side + gap));
        let mut rgba = vec![255_u8; width * height * 4];
        for (place, &at) in chosen.iter().enumerate() {
            let (x0, y0) = ((place % columns) * cell, (place / columns) * (side + gap));
            for (half, pixels) in [&pairs[at].1, &pairs[at].2].into_iter().enumerate() {
                for y in 0..side {
                    for x in 0..side {
                        // Bilinear on premultiplied colour, as a filtered texture is drawn, then over white.
                        let (u, v) = ((x as f64 + 0.5) * 32.0 / side as f64 - 0.5, (y as f64 + 0.5) * 32.0 / side as f64 - 0.5);
                        let (ix, iy) = (u.floor(), v.floor());
                        let (fx, fy) = (u - ix, v - iy);
                        let mut mixed = [0.0_f64; 4];
                        for (dx, dy, weight) in [(0, 0, (1.0 - fx) * (1.0 - fy)), (1, 0, fx * (1.0 - fy)), (0, 1, (1.0 - fx) * fy), (1, 1, fx * fy)] {
                            let px = (ix as i64 + dx).clamp(0, 31) as usize;
                            let py = (iy as i64 + dy).clamp(0, 31) as usize;
                            let p = pixels[py * 32 + px];
                            let a = f64::from(p[3]) / 255.0;
                            for c in 0..3 {
                                mixed[c] += weight * f64::from(p[c]) * a;
                            }
                            mixed[3] += weight * a;
                        }
                        let at = ((y0 + y) * width + x0 + half * (side + 2) + x) * 4;
                        for c in 0..3 {
                            rgba[at + c] = (mixed[c] + 255.0 * (1.0 - mixed[3])).round().clamp(0.0, 255.0) as u8;
                        }
                    }
                }
            }
            for y in 0..side {
                let at = ((y0 + y) * width + x0 + cell - 6) * 4;
                rgba[at..at + 3].copy_from_slice(&[128, 128, 128]);
            }
        }
        diacraft_render::export::encode_png(width as u32, height as u32, &rgba, None).unwrap()
    };
    let all: Vec<usize> = (0..pairs.len()).collect();
    let folder = std::path::Path::new(&folder);
    std::fs::write(folder.join("icons-43.png"), sheet(43, 11, &all)).unwrap();
    std::fs::write(folder.join("icons-86-a.png"), sheet(86, 6, &all[..132])).unwrap();
    std::fs::write(folder.join("icons-86-b.png"), sheet(86, 6, &all[132..])).unwrap();
    let worst: Vec<usize> = errors.iter().take(12).map(|(_, at)| *at).collect();
    std::fs::write(folder.join("icons-worst-172.png"), sheet(172, 3, &worst)).unwrap();
}

/// Whether `p` is inside the ring, by the odd-crossings rule.
fn inside(p: (f64, f64), ring: &[(f64, f64)]) -> bool {
    let mut odd = false;
    for (i, a) in ring.iter().enumerate() {
        let b = ring[(i + 1) % ring.len()];
        if (a.1 > p.1) != (b.1 > p.1) && p.0 < (b.0 - a.0) * (p.1 - a.1) / (b.1 - a.1) + a.0 {
            odd = !odd;
        }
    }
    odd
}

/// The holes of the united outlines of a crop.
fn holes_of(master: &Master) -> usize {
    let polygons = outline::polygons_of(master).unwrap();
    outline::united_rings(&polygons)
        .unwrap()
        .iter()
        .map(|(_, rings)| {
            (0..rings.len())
                .filter(|&i| {
                    let mid = ((rings[i][0].0 + rings[i][1].0) / 2.0, (rings[i][0].1 + rings[i][1].1) / 2.0);
                    (0..rings.len()).filter(|&j| j != i && inside(mid, &rings[j])).count() % 2 == 1
                })
                .count()
        })
        .sum()
}

/// The three crops with the most holes as a one-inch drawing each, bridged (as the files hold them) and with each outline its own section (no bridge), exported to PDF and SVG into
/// `DIACRAFT_ART_SHEETS`, to be drawn by readers of those formats at a high zoom.
#[test]
#[ignore = "writes the bridge probes into DIACRAFT_ART_SHEETS: run it with --run-ignored only"]
fn bridge_exports() {
    let Ok(folder) = std::env::var("DIACRAFT_ART_SHEETS") else { return };
    let folder = std::path::PathBuf::from(folder);
    let source = source::read().unwrap_or_else(|e| panic!("{e}"));
    let mut ranked: Vec<(usize, usize)> = source
        .crops
        .masters
        .iter()
        .enumerate()
        .filter(|(_, m)| !make::LEFT_OUT.contains(&m.name.as_deref().unwrap_or("")))
        .map(|(at, m)| (holes_of(m), at))
        .collect();
    ranked.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    let doc = make::all_crops(&source.crops, outline::Form::United).unwrap();
    for (place, &(holes, at)) in ranked.iter().take(3).enumerate() {
        let theirs = source.crops.masters.iter().nth(at).unwrap();
        let name = theirs.name.as_deref().unwrap_or("");
        println!("{place}: {name}: {holes} holes");
        let master = doc.masters.iter().find(|m| m.name == theirs.name).unwrap();
        // The same plant with each united ring a section of its own and no bridge: all of them in one member each, past the limit of a member's sections, only to be compared.
        let areas: Vec<outline::Area> = outline::united_rings(&outline::polygons_of(theirs).unwrap())
            .unwrap()
            .into_iter()
            .map(|(colour, rings)| outline::Area { colour, sections: rings })
            .collect();
        let unbridged = plant::master((**master).clone(), &plant::Plant { variety: name, comment: "", areas: &areas }).unwrap();
        let unbridged = top(&unbridged).clone();
        for (tag, shape) in [("bridged", top(master).clone()), ("split", unbridged)] {
            let mut drawing = diacraft_doc::Document::new_blank();
            let mut page = (**drawing.pages.iter().next().unwrap()).clone();
            for (cell_name, value) in [("PageWidth", "1"), ("PageHeight", "1"), ("PageScale", "1"), ("DrawingScale", "1")] {
                std::sync::Arc::make_mut(&mut page.sheet).cells.insert(
                    diacraft_doc::CellName::new(cell_name),
                    diacraft_doc::Cell::constant(diacraft_doc::Value::from_text(value)).with_unit("IN"),
                );
            }
            let mut shape = shape;
            for pin in ["PinX", "PinY"] {
                std::sync::Arc::make_mut(&mut shape.sheet)
                    .cells
                    .insert(diacraft_doc::CellName::new(pin), diacraft_doc::Cell::constant(diacraft_doc::Value::from_text("0.5")));
            }
            page.shapes.push(std::sync::Arc::new(shape));
            drawing.pages = diacraft_doc::SharedVec::from_vec(vec![std::sync::Arc::new(page)]);
            let bytes =
                diacraft_native::write(&drawing, &diacraft_native::State::default(), None, &diacraft_native::WriteOptions::default()).unwrap().bytes;
            let path = folder.join(format!("bridge-{place}-{tag}.diacraft"));
            std::fs::write(&path, bytes).unwrap();
            let mut s = Session::isolated();
            run(&mut s, "file.open", json!({ "path": path }));
            for extension in ["pdf", "svg", "png"] {
                let out = folder.join(format!("bridge-{place}-{tag}.{extension}"));
                let mut params = json!({ "path": out });
                if extension == "png" {
                    params["dpi"] = json!(2400);
                }
                run(&mut s, "file.export", params);
            }
        }
    }
}

/// The points of `ring` in units of the fourth decimal, so that the geometry below is exact.
fn units(ring: &[(f64, f64)]) -> Vec<(i64, i64)> {
    ring.iter().map(|(x, y)| ((x * 10_000.0).round() as i64, (y * 10_000.0).round() as i64)).collect()
}

/// A segment of a path, its ends in order.
type Segment = ((i64, i64), (i64, i64));

/// The segments of a closed path that are walked twice (its bridges), as the path holds them, with the number of times each is walked.
fn doubled(path: &[(i64, i64)]) -> Vec<(Segment, usize)> {
    let mut walked: BTreeMap<Segment, usize> = BTreeMap::new();
    for (i, a) in path.iter().enumerate() {
        let b = path[(i + 1) % path.len()];
        if *a != b {
            *walked.entry((*a, b)).or_insert(0) += 1;
        }
    }
    let mut out: Vec<(Segment, usize)> = Vec::new();
    let mut seen: BTreeSet<Segment> = BTreeSet::new();
    for (i, a) in path.iter().enumerate() {
        let b = path[(i + 1) % path.len()];
        if *a == b {
            continue;
        }
        let (there, back) = ((*a, b), (b, *a));
        let (Some(&forward), Some(&reverse)) = (walked.get(&there), walked.get(&back)) else { continue };
        // Report each bridge once, as the path first takes it, so that a segment walked twice the same way is no bridge.
        let pair = if there <= back { there } else { back };
        if seen.insert(pair) {
            out.push((there, forward + reverse));
        }
    }
    out
}

/// Whether the odd-crossings rule fills the point, in floating units.
fn filled(p: (f64, f64), path: &[(i64, i64)]) -> bool {
    let ring: Vec<(f64, f64)> = path.iter().map(|&(x, y)| (x as f64, y as f64)).collect();
    inside(p, &ring)
}

/// Whether both sides of the segment, a thousandth of a unit off its middle, are filled.
fn filled_both_sides(a: (i64, i64), b: (i64, i64), path: &[(i64, i64)]) -> bool {
    let (dx, dy) = ((b.0 - a.0) as f64, (b.1 - a.1) as f64);
    let length = (dx * dx + dy * dy).sqrt();
    let middle = ((a.0 + b.0) as f64 / 2.0, (a.1 + b.1) as f64 / 2.0);
    let off = |side: f64| (middle.0 - side * dy / length * 1e-3, middle.1 + side * dx / length * 1e-3);
    filled(off(1.0), path) && filled(off(-1.0), path)
}

fn square(x0: f64, y0: f64, x1: f64, y1: f64) -> outline::Ring {
    vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
}

#[test]
fn a_segment_walked_twice_the_same_way_is_no_bridge() {
    let path = [(0, 0), (1, 0), (2, 0), (0, 0), (1, 0), (2, 0)];
    let bridges = doubled(&path);
    assert!(bridges.is_empty(), "a segment walked twice the same way is no bridge: {bridges:?}");
}

#[test]
fn holes_join_the_outline_through_the_filled_area_only() {
    // A square with two holes, and a square apart from it.
    let rings = vec![square(0.1, 0.1, 0.6, 0.9), square(0.2, 0.2, 0.3, 0.3), square(0.4, 0.5, 0.5, 0.8), square(0.7, 0.1, 0.9, 0.3)];
    let paths = outline::join_holes(&rings).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(paths.len(), 2, "one path for each outer outline: {paths:?}");
    let first = units(&paths[0]);
    // Two holes give two bridges, each walked once out and once back, and both sides of each are filled.
    let bridges = doubled(&first);
    assert_eq!(bridges.len(), 2, "{bridges:?}");
    for ((a, b), count) in bridges {
        assert_eq!(count, 2);
        assert!(filled_both_sides(a, b, &first), "{a:?} to {b:?} leaves the filled area");
    }
    // The path fills what the rings fill, by the odd-crossings rule.
    for p in [(1_500.0, 1_500.0), (2_500.0, 2_500.0), (4_500.0, 6_500.0), (3_500.0, 4_000.0), (5_900.0, 8_900.0), (6_500.0, 5_000.0)] {
        let by_rings = rings[..3].iter().filter(|r| filled(p, &units(r))).count() % 2 == 1;
        assert_eq!(filled(p, &first), by_rings, "{p:?}");
    }
    assert_eq!(units(&paths[1]), units(&rings[3]), "a ring with no holes is its own path");
}

#[test]
fn no_bridge_of_the_files_leaves_the_filled_area() {
    let crops = committed_crops();
    let mut bridges = 0;
    for master in crops.values() {
        let label = master.name.as_deref().unwrap_or("");
        for member in art_members(master) {
            for part in member.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry") {
                let mut rows = part.rows.iter();
                let (start, line) = (rows.next().unwrap(), rows.next().unwrap());
                assert!(rows.next().is_none(), "{label}: one pair of rows in a section");
                let number = |row: &diacraft_doc::Row, name: &str| {
                    row.cells
                        .get(name)
                        .and_then(|c| c.value.as_ref())
                        .and_then(diacraft_doc::Value::number)
                        .unwrap_or_else(|| panic!("{label}: {name}"))
                };
                let first = (number(start, "X"), number(start, "Y"));
                let constructor = row_value(line, "A").trim_start_matches("POLYLINE(").trim_end_matches(')');
                let numbers: Vec<f64> = constructor.split(',').skip(2).map(|n| n.parse().unwrap_or_else(|e| panic!("{label}: {n}: {e}"))).collect();
                let mut ring = vec![first];
                ring.extend(numbers.chunks(2).map(|p| (p[0], p[1])));
                let path = units(&ring);
                for ((a, b), count) in doubled(&path) {
                    bridges += 1;
                    assert_eq!(count, 2, "{label}: a segment walked {count} times");
                    assert!(filled_both_sides(a, b, &path), "{label}: {a:?} to {b:?} leaves the filled area");
                }
            }
        }
    }
    assert!(bridges > 100, "the art has holes: {bridges} bridges");
}
