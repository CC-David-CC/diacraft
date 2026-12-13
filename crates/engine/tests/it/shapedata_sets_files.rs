//! The shape data sets of a drawing through its files, by the commands a person's own work goes through (the vector):
//! saved as a VSDX file, opened again, taken through `.diacraft` and `.odg`, and saved as a VSDX file with the same part.

use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::native_common::Dir;
use crate::{blank_session, run};

fn sets(s: &mut Session) -> Json {
    run(s, "shapedata.sets", json!({}))["sets"].clone()
}

fn open(path: &str) -> Session {
    let mut s = Session::isolated();
    s.execute("file.open", &json!({ "path": path })).unwrap_or_else(|e| panic!("{path} did not open: {e}"));
    s
}

fn save_as(s: &mut Session, path: &str) {
    run(s, "file.save_as", json!({ "path": path }));
}

/// The one solution part of the file that holds the sets.
fn sets_part(bytes: &[u8]) -> String {
    let package = diacraft_opc::Package::read(bytes, &diacraft_opc::Limits::default()).unwrap();
    let mut found: Vec<String> = package
        .parts()
        .filter_map(|name| package.part(name))
        .filter_map(|part| String::from_utf8(part.to_vec()).ok())
        .filter(|text| text.contains(r#"<SolutionXML Name="CustomPropertySets""#))
        .collect();
    assert_eq!(found.len(), 1, "one sets part: {found:?}");
    found.remove(0)
}

#[test]
fn a_drawing_keeps_its_sets_in_every_file_it_is_saved_in_and_the_vsdx_part_stays_the_same() {
    let mut s = blank_session();
    run(&mut s, "shapedata.set_add", json!({"name": "Asset"}));
    run(
        &mut s,
        "shapedata.set_define",
        json!({"name": "Asset", "fields": [
            {"label": "Owner", "name": "Owner", "type": "string"},
            {"label": "Cost", "name": "Cost", "type": "number", "lang_id": "en-US"},
        ]}),
    );
    let made = sets(&mut s);
    let dir = Dir::new();

    // One part, `Version` 11.0, the set and its two fields, the types and the language as a number.
    save_as(&mut s, &dir.path("a.vsdx"));
    let part = sets_part(&dir.read("a.vsdx"));
    assert!(part.contains(r#"<Custom_Property_Sets Version="11.0">"#), "{part}");
    assert!(part.contains(r#"<Set name="Asset">"#), "{part}");
    assert!(part.contains(r#"<CustProp rowname="Owner">"#) && part.contains(r#"<CustProp rowname="Cost">"#), "{part}");
    assert!(part.contains(r#"<Type result=""/>"#) && part.contains(r#"<Type result="2"/>"#), "{part}");
    assert!(part.contains(r#"<LangID result="1033"/>"#) && !part.contains("en-US"), "{part}");

    let mut vsdx = open(&dir.path("a.vsdx"));
    assert_eq!(sets(&mut vsdx), made, "opened again, the set and its two fields");

    // Through `.diacraft`, and back.
    save_as(&mut vsdx, &dir.path("b.diacraft"));
    let mut native = open(&dir.path("b.diacraft"));
    assert_eq!(sets(&mut native), made);
    save_as(&mut native, &dir.path("c.vsdx"));
    assert_eq!(sets_part(&dir.read("c.vsdx")), part, "VSDX, .diacraft, VSDX: the same part");

    // Through `.odg`, and back.
    let mut again = open(&dir.path("a.vsdx"));
    save_as(&mut again, &dir.path("d.odg"));
    let mut odg = open(&dir.path("d.odg"));
    assert_eq!(sets(&mut odg), made);
    save_as(&mut odg, &dir.path("e.vsdx"));
    assert_eq!(sets_part(&dir.read("e.vsdx")), part, "VSDX, .odg, VSDX: the same part");
}

/// The text of the entry `name` of a ZIP package.
fn entry(bytes: &[u8], name: &str) -> String {
    let mut archive = diacraft_container::zip::Archive::read(bytes, &diacraft_container::Limits::default()).unwrap();
    let at = archive.position(name).unwrap_or_else(|| panic!("the package has no {name}"));
    String::from_utf8(archive.inflate(at, &mut diacraft_container::Work::default()).unwrap()).unwrap()
}

/// The item is `shape-data-sets` in both of DiaCraft's own places (`docs/diacraft-format.md`, 3.10 and 7.3): the name says which sets these are, beside the data a drawing links from outside.
#[test]
fn the_sets_are_the_item_shape_data_sets_in_a_diacraft_file_and_in_an_odg() {
    let mut s = blank_session();
    run(&mut s, "shapedata.set_add", json!({"name": "Asset"}));
    let dir = Dir::new();

    save_as(&mut s, &dir.path("a.diacraft"));
    let document = entry(&dir.read("a.diacraft"), "document.xml");
    assert!(document.contains("<diacraft:shape-data-sets>"), "{document}");
    assert!(!document.contains("diacraft:data-sets"), "{document}");

    save_as(&mut s, &dir.path("b.odg"));
    let docfile = entry(&dir.read("b.odg"), "DiaCraft/document.xml");
    assert!(docfile.contains(r#"of="shape-data-sets""#) && docfile.contains("<diacraft:shape-data-sets>"), "{docfile}");
    assert!(!docfile.contains(r#"of="data-sets""#) && !docfile.contains("diacraft:data-sets"), "{docfile}");
}

#[test]
fn a_set_made_in_an_opened_file_is_saved_into_it_and_a_deleted_one_leaves_it() {
    let mut s = blank_session();
    run(&mut s, "shapedata.set_add", json!({"name": "Asset"}));
    let dir = Dir::new();
    for (file, again) in [("one.vsdx", "two.vsdx"), ("one.odg", "two.odg")] {
        save_as(&mut s, &dir.path(file));
        let mut opened = open(&dir.path(file));
        run(&mut opened, "shapedata.set_add", json!({"name": "Pump"}));
        save_as(&mut opened, &dir.path(again));
        let mut back = open(&dir.path(again));
        let names: Vec<String> = sets(&mut back).as_array().unwrap().iter().map(|x| x["name"].as_str().unwrap().to_owned()).collect();
        assert_eq!(names, ["Asset", "Pump"], "{file}");
        run(&mut back, "shapedata.set_delete", json!({"name": "Asset"}));
        run(&mut back, "shapedata.set_delete", json!({"name": "Pump"}));
        run(&mut back, "file.save", json!({}));
        let mut last = open(&dir.path(again));
        assert_eq!(sets(&mut last), json!([]), "{file}");
    }
}

/// Each field of shape `id` as its row, its label and its value.
fn shown(s: &mut Session, id: u32) -> Vec<(String, String, String)> {
    let text = |f: &Json, key: &str| f[key].as_str().unwrap_or_default().to_owned();
    crate::shapedata::fields(s, id).iter().map(|f| (text(f, "row"), text(f, "label"), text(f, "value"))).collect()
}

/// Two sets with a field in a row of one name, both on one shape: the fields are there after a save and an open, and each set still knows its own.
#[test]
fn two_fields_of_one_row_name_are_kept_by_every_file() {
    let mut s = blank_session();
    let id = crate::shapedata::shape(&mut s);
    for (set, label) in [("Asset2", "Owner name"), ("RoomSet", "Room")] {
        run(&mut s, "shapedata.set_add", json!({"name": set}));
        run(&mut s, "shapedata.set_define", json!({"name": set, "fields": [{"label": label, "name": "Row_1"}]}));
    }
    run(&mut s, "shapedata.set_apply", json!({"sets": ["Asset2"], "ids": [id]}));
    crate::shapedata::set(&mut s, id, "Row_1", "Ann");
    run(&mut s, "shapedata.set_apply", json!({"sets": ["RoomSet"], "ids": [id]}));
    let field = |row: &str, label: &str, value: &str| (row.to_owned(), label.to_owned(), value.to_owned());
    let both = vec![field("Row_1", "Owner name", "Ann"), field("Row_1_2", "Room", "")];
    assert_eq!(shown(&mut s, id), both);
    let dir = Dir::new();
    for file in ["two.vsdx", "two.diacraft", "two.odg"] {
        save_as(&mut s, &dir.path(file));
        let mut opened = open(&dir.path(file));
        assert_eq!(shown(&mut opened, id), both, "{file}");
        let again = run(&mut opened, "shapedata.set_apply", json!({"sets": ["Asset2", "RoomSet"], "ids": [id]}));
        assert_eq!(again["changed"], false, "{file}: each set finds its field");
        run(&mut opened, "shapedata.set_define", json!({"name": "RoomSet", "fields": [{"row": "Row_1", "label": "Space"}]}));
        run(&mut opened, "shapedata.set_apply", json!({"sets": ["RoomSet"], "ids": [id]}));
        assert_eq!(shown(&mut opened, id), [field("Row_1", "Owner name", "Ann"), field("Row_1_2", "Space", "")], "{file}");
        run(&mut opened, "shapedata.set_delete", json!({"name": "RoomSet"}));
        assert_eq!(shown(&mut opened, id), [field("Row_1", "Owner name", "Ann")], "{file}");
    }
}
