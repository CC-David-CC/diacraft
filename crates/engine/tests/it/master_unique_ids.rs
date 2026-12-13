//! The reference app keeps only the first three groups of a master's `UniqueID` (it puts a value of its own in the last two on load) and keeps `BaseID` as written. The
//! masters of a stencil that differ in their last two groups only were one master there: every drop from a DiaCraft stencil gave the first master dropped, and a paste between two DiaCraft
//! drawings gave the destination's master of that place. So **the first three groups of the `UniqueID` DiaCraft writes tell every master apart** (a hash of the master's identity and what it
//! holds), `BaseID` stays the master's fixed identity, and a master a file already had keeps both as the file had them. These tests read the XML a save writes.

use std::collections::BTreeMap;

use diacraft_engine::Session;
use diacraft_engine::stencil::{ensure_master, stencils};
use diacraft_opc::{Limits, Package};
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape, shape_with};
use serde_json::json;

use crate::stencil_open::{CT_STENCIL, Dir, box_cells};
use crate::{blank_session, run};

/// The attributes of one `Master` row of a saved file's `masters.xml`.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Row {
    name_u: String,
    unique: String,
    base: String,
}

fn attr(tag: &str, name: &str) -> String {
    let key = format!(" {name}=\"");
    let from = tag.find(&key).map_or(0, |at| at + key.len());
    if from == 0 {
        return String::new();
    }
    tag[from..].split('"').next().unwrap_or_default().to_owned()
}

/// The `Master` rows of the file's `masters.xml`, as the file says them (the text of each attribute, untouched).
fn rows(bytes: &[u8]) -> Vec<Row> {
    let pkg = Package::read(bytes, &Limits::default()).unwrap();
    let part = pkg.parts().find(|p| p.ends_with("/masters/masters.xml")).expect("the file has a masters part").to_owned();
    let xml = String::from_utf8(pkg.part(&part).unwrap().to_vec()).unwrap();
    let mut out = Vec::new();
    let mut rest = xml.as_str();
    while let Some(at) = rest.find("<Master ") {
        let tag = &rest[at..];
        let end = tag.find('>').unwrap();
        let tag = &tag[..end];
        out.push(Row { name_u: attr(tag, "NameU"), unique: attr(tag, "UniqueID"), base: attr(tag, "BaseID") });
        rest = &rest[at + end..];
    }
    out
}

/// The first three groups of a GUID text (the whole text when it has fewer groups), in capitals: all the reference app keeps of a `UniqueID`.
fn prefix(guid: &str) -> String {
    let groups: Vec<&str> = guid.trim().split('-').collect();
    let first = if groups.len() >= 3 { groups[..3].join("-") } else { guid.trim().to_owned() };
    first.to_ascii_uppercase()
}

fn assert_distinct_prefixes(what: &str, rows: &[Row]) {
    let mut seen: BTreeMap<String, String> = BTreeMap::new();
    for row in rows {
        assert!(!row.unique.is_empty(), "{what}: {} has no UniqueID", row.name_u);
        if let Some(other) = seen.insert(prefix(&row.unique), row.name_u.clone()) {
            panic!("{what}: {} and {other} read as one master in the reference app: {}", row.name_u, row.unique);
        }
    }
}

fn saved(s: &mut Session, dir: &Dir, name: &str) -> Vec<u8> {
    run(s, "file.save_as", json!({ "path": dir.path(name) }));
    std::fs::read(dir.path(name)).unwrap()
}

/// A session whose drawing holds every master of `ids` (a drop of each by its id, as a person's drops add them).
fn session_with(ids: &[&str]) -> Session {
    let mut s = blank_session();
    for (n, id) in ids.iter().enumerate() {
        run(&mut s, "shape.drop", json!({"master": id, "page": 1, "x": 1.0 + n as f64, "y": 2.0}));
    }
    s
}

#[test]
fn a_stencil_file_of_each_built_in_stencil_holds_masters_whose_unique_ids_differ_in_their_first_three_groups() {
    let dir = Dir::new();
    // Every master written, by its BaseID (a hidden line end that two stencils' connectors bring is one master).
    let mut all: BTreeMap<String, Row> = BTreeMap::new();
    for stencil in stencils() {
        let mut s = blank_session();
        s.edit("All masters", |doc| {
            for master in stencil.masters() {
                ensure_master(doc, master).unwrap();
            }
            Ok(())
        })
        .unwrap();
        let bytes = saved(&mut s, &dir, &format!("{}.vssx", stencil.id));
        let found = rows(&bytes);
        assert!(found.len() >= stencil.masters().len(), "{}: a master row for each master", stencil.id);
        assert_distinct_prefixes(stencil.id, &found);
        for row in &found {
            assert_ne!(row.unique, row.base, "{}: the UniqueID is not the BaseID's text: {}", stencil.id, row.name_u);
            assert!(row.base.starts_with("{D1AC"), "{}: the BaseID is the fixed identity: {}", stencil.id, row.base);
        }
        for row in found {
            all.insert(row.base.clone(), row);
        }
    }
    // Across stencils too: a drawing that holds masters of several of them (a drop from each) tells every one apart.
    assert!(all.len() > 150, "the whole catalogue: {}", all.len());
    assert_distinct_prefixes("every stencil", &all.values().cloned().collect::<Vec<_>>());
}

#[test]
fn two_drawings_with_different_built_in_masters_at_the_same_place_write_unique_ids_that_differ_in_their_first_three_groups() {
    let dir = Dir::new();
    let (mut one, mut two) = (session_with(&["process"]), session_with(&["decision"]));
    let (a, b) = (rows(&saved(&mut one, &dir, "one.vsdx")), rows(&saved(&mut two, &dir, "two.vsdx")));
    assert_eq!((a.len(), b.len()), (1, 1), "the one master each drawing's drop made");
    assert_eq!((a[0].name_u.as_str(), b[0].name_u.as_str()), ("Process", "Decision"));
    assert_ne!(prefix(&a[0].unique), prefix(&b[0].unique), "{} {}", a[0].unique, b[0].unique);
    assert_ne!(a[0].base, b[0].base);
}

#[test]
fn the_same_built_in_master_in_two_new_drawings_has_the_same_unique_id_and_base_id() {
    let dir = Dir::new();
    // A master with one size (no US and metric variants), so its `BaseID` is the one of its descriptor.
    let (mut one, mut two) = (session_with(&["arrows.simple"]), session_with(&["arrows.flexible", "arrows.simple"]));
    let (a, b) = (rows(&saved(&mut one, &dir, "one.vsdx")), rows(&saved(&mut two, &dir, "two.vsdx")));
    let again = b.iter().find(|r| r.name_u == "Simple Arrow").expect("the second drawing has a Simple Arrow");
    assert_eq!(&a[0], again, "the same text in both files");
    assert_eq!(a[0].base, "{D1AC0005-0000-4000-8000-000000000009}", "the BaseID keeps the text the master had");
    assert_ne!(a[0].unique, a[0].base);
}

/// A file another program wrote, whose two masters have one first three groups (as the reference app writes them after it has read a file of DiaCraft's).
fn foreign() -> Vec<u8> {
    let sheet = |w: f64| shape(5, &box_cells(w, 1.0));
    VsdxBuilder::new()
        .master(
            MasterSpec::new(1, "Box")
                .attrs(r#" UniqueID="{AB000001-0000-4000-8E40-00608CF305B2}" BaseID="{BA5E0001-1111-4222-8333-444444444444}""#)
                .shapes(&sheet(1.0)),
        )
        .master(
            MasterSpec::new(2, "Tall")
                .attrs(r#" UniqueID="{AB000001-0000-4000-8E40-00608CF305B3}" BaseID="{ba5e0002-1111-4222-8333-444444444444}""#)
                .shapes(&sheet(2.0)),
        )
        .page(PageSpec::new(1, "Page-1").shapes(&shape(7, &box_cells(2.0, 1.0))))
        .build()
}

#[test]
fn a_file_from_another_program_keeps_every_master_id_it_had_when_saved_unedited_and_edited() {
    let dir = Dir::new();
    let first = rows(&foreign());
    assert_eq!(first.len(), 2);
    // Saved as another file (written from the drawing), unedited.
    let mut as_copy = Session::isolated();
    run(&mut as_copy, "file.open", json!({ "path": dir.write("foreign.vsdx", &foreign()) }));
    assert_eq!(rows(&saved(&mut as_copy, &dir, "copy.vsdx")), first, "a Save As of the drawing as it was");
    // Saved over its own file (spliced into it): unedited, after a move, and after a drop that adds a master of DiaCraft's.
    let path = dir.write("own.vsdx", &foreign());
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    run(&mut s, "file.save", json!({}));
    assert_eq!(rows(&std::fs::read(&path).unwrap()), first, "a Save with no edit");
    run(&mut s, "shape.move", json!({"ids": [7], "page": 1, "dx": 1.0, "dy": 0.5}));
    run(&mut s, "file.save", json!({}));
    assert_eq!(rows(&std::fs::read(&path).unwrap()), first, "a Save after a move");
    run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 5.0, "y": 5.0}));
    run(&mut s, "file.save", json!({}));
    let spliced = rows(&std::fs::read(&path).unwrap());
    assert_eq!(spliced.len(), 3, "the master the drop added is in the file: {spliced:?}");
    assert_eq!(&spliced[..2], &first[..], "a Save after the drop: the file's own masters, as they were");
    assert_ne!(prefix(&spliced[2].unique), prefix(&first[0].unique), "the one added is told apart from the file's");
    assert_ne!(spliced[2].unique, spliced[2].base);
    // The same drawing written from the model gives the added master the same ids as the splice does.
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({ "path": dir.write("again.vsdx", &foreign()) }));
    run(&mut again, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 5.0, "y": 5.0}));
    assert_eq!(rows(&saved(&mut again, &dir, "dropped.vsdx")), spliced, "a Save As gives the added master the ids a Save does");
}

/// The `UniqueID` of the master called `name` in the model of a session.
fn model_unique(s: &Session, name: &str) -> Option<String> {
    s.document().unwrap().masters.iter().find(|m| m.name_u.as_deref() == Some(name)).and_then(|m| m.unique_id.as_deref().map(str::to_owned))
}

// The built-in masters of these files are three arrows of one series with one size each, so that `guid_for` is `guid`.
const SIMPLE_ARROW: &str = "{D1AC0005-0000-4000-8000-000000000009}";
const SIMPLE_DOUBLE_ARROW: &str = "{D1AC0005-0000-4000-8000-00000000000A}";
const MODERN_ARROW: &str = "{D1AC0005-0000-4000-8000-00000000000B}";

/// A file whose masters of three built-in arrows hold the `BaseID`'s text as their `UniqueID`, as another program may write a master. The page holds one instance of the first.
fn old_form_file(stencil: bool) -> Vec<u8> {
    let rows: [(&str, &str); 3] = [("Simple Arrow", SIMPLE_ARROW), ("Simple Double Arrow", SIMPLE_DOUBLE_ARROW), ("Modern Arrow", MODERN_ARROW)];
    let mut b = VsdxBuilder::new();
    if stencil {
        b = b.document_type(CT_STENCIL);
    }
    for (n, (name, guid)) in rows.iter().enumerate() {
        let id = u32::try_from(n + 1).unwrap();
        b = b.master(MasterSpec::new(id, name).attrs(&format!(r#" UniqueID="{guid}" BaseID="{guid}""#)).shapes(&shape(5, &box_cells(1.0, 1.0))));
    }
    b.page(PageSpec::new(1, "Page-1").shapes(&shape_with(7, r#" Master="1""#, &box_cells(1.0, 1.0)))).build()
}

/// No compatibility with older DiaCraft before 1.0.0 (owner, 2026-12-05): a master whose `UniqueID` is its `BaseID`'s text, as 0.2.3 wrote it, is not repaired. A save writes it as read, and a
/// drop still finds it by its `BaseID`.
#[test]
fn a_master_whose_unique_id_is_its_base_id_is_written_as_read_and_a_drop_finds_it_by_the_base_id() {
    let dir = Dir::new();
    let old = rows(&old_form_file(false));
    let path = dir.write("old.vsdx", &old_form_file(false));
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    run(&mut s, "shape.drop", json!({"master": "arrows.simple", "page": 1, "x": 4.0, "y": 4.0}));
    run(&mut s, "shape.drop", json!({"master": "arrows.modern", "page": 1, "x": 6.0, "y": 4.0}));
    assert_eq!(s.document().unwrap().masters.len(), 3, "two drops of masters the drawing held add none");
    assert_eq!(model_unique(&s, "Simple Arrow").as_deref(), Some(SIMPLE_ARROW), "as read");
    run(&mut s, "file.save", json!({}));
    assert_eq!(rows(&std::fs::read(&path).unwrap()), old, "a Save into the file");
    for name in ["as.vsdx", "as.vssx", "as.vstx"] {
        assert_eq!(rows(&saved(&mut s, &dir, name)), old, "{name}");
    }
}

#[test]
fn a_drop_from_an_opened_stencil_of_either_form_of_unique_id_finds_the_master_the_drawing_holds_by_its_base_id() {
    let dir = Dir::new();
    // A stencil file whose masters hold the `BaseID`'s text as their `UniqueID`, and one DiaCraft writes, each with the Simple Arrow.
    let old_stencil = dir.write("old.vssx", &old_form_file(true));
    let new_stencil = saved(&mut session_with(&["arrows.simple"]), &dir, "new.vssx");
    assert_ne!(rows(&new_stencil)[0].unique, rows(&new_stencil)[0].base);
    for (stencil_name, drawing_old) in [("old.vssx", false), ("new.vssx", false), ("old.vssx", true), ("new.vssx", true)] {
        let mut s = Session::isolated();
        if drawing_old {
            run(&mut s, "file.open", json!({ "path": dir.write("held.vsdx", &old_form_file(false)) }));
        } else {
            s = session_with(&["arrows.simple"]);
        }
        let (held, unique) = (s.document().unwrap().masters.len(), model_unique(&s, "Simple Arrow"));
        assert!(unique.is_some());
        let path = if stencil_name == "old.vssx" { old_stencil.clone() } else { dir.path(stencil_name) };
        run(&mut s, "stencil.open", json!({ "path": path }));
        run(&mut s, "shape.drop", json!({"master": "Simple Arrow", "stencil": "file-1", "page": 1, "x": 5.0, "y": 5.0}));
        let what = format!("{stencil_name} into a drawing of the {} form", if drawing_old { "old" } else { "new" });
        assert_eq!(s.document().unwrap().masters.len(), held, "{what}: the master the drawing holds is used");
        assert_eq!(model_unique(&s, "Simple Arrow"), unique, "{what}: and it keeps its id");
    }
}

#[test]
fn a_stencil_file_of_another_program_whose_masters_share_three_groups_is_opened_as_it_is() {
    let dir = Dir::new();
    let path = dir.write(
        "foreign.vssx",
        &VsdxBuilder::new()
            .document_type(CT_STENCIL)
            .master(
                MasterSpec::new(1, "Box")
                    .attrs(r#" UniqueID="{AB000001-0000-4000-8E40-00608CF305B2}" BaseID="{BA5E0001-1111-4222-8333-444444444444}""#)
                    .shapes(&shape(5, &box_cells(1.0, 1.0))),
            )
            .build(),
    );
    let mut s = blank_session();
    run(&mut s, "stencil.open", json!({ "path": path }));
    run(&mut s, "shape.drop", json!({"master": "Box", "stencil": "file-1", "page": 1, "x": 3.0, "y": 3.0}));
    let found = rows(&saved(&mut s, &dir, "out.vsdx"));
    assert_eq!(found.len(), 1);
    assert_eq!(
        (found[0].unique.as_str(), found[0].base.as_str()),
        ("{AB000001-0000-4000-8E40-00608CF305B2}", "{BA5E0001-1111-4222-8333-444444444444}"),
        "a master brought in keeps its ids"
    );
}
