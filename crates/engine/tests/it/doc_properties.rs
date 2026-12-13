use diacraft_engine::Session;
use serde_json::json;
use std::sync::Arc;

use crate::{native_common::Dir, run, snapshot};

#[test]
fn document_properties_edit_and_remove_in_single_undo_steps() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    let before = snapshot(&s);
    run(&mut s, "document.set_properties", json!({}));
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps);
    let set = run(
        &mut s,
        "document.set_properties",
        json!({"title":"Road plan","author":"A. Planner","custom":[
            {"name":"Length","type":"number","value":"3.5"},
            {"name":"Checked","type":"yes_no","value":"true"},
            {"name":"Issue date","type":"date","value":"2026-12-12"}
        ]}),
    );
    assert_eq!(set["title"], "Road plan");
    assert_eq!(set["author"], "A. Planner");
    assert_eq!(set["custom"].as_array().unwrap().len(), 3);
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1);
    let removed = run(&mut s, "document.set_properties", json!({"custom":[{"index":1,"remove":true}]}));
    assert_eq!(removed["custom"][1]["name"], "Issue date");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(run(&mut s, "document.properties", json!({})), set);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document);
}

#[test]
fn renaming_a_custom_property_keeps_the_exact_original_encoding() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    s.edit("Imported metadata", |doc| {
        Arc::make_mut(&mut doc.props).custom.push(diacraft_doc::CustomProp {
            format: diacraft_doc::Format::Vsdx,
            name: Arc::from("Old"),
            value_type: Arc::from("vt:i8"),
            value: Arc::from("9223372036854775807"),
            raw: diacraft_doc::RawAttrs::from_pairs([("pid", "4")]),
        });
        Ok(())
    })
    .unwrap();
    run(
        &mut s,
        "document.set_properties",
        json!({
            "custom":[{"index":0,"name":"New","type":"number","value":"9223372036854775807"}]
        }),
    );
    let prop = &s.document().unwrap().props.custom[0];
    assert_eq!(prop.name.as_ref(), "New");
    assert_eq!(prop.value_type.as_ref(), "vt:i8");
    assert_eq!(prop.value.as_ref(), "9223372036854775807");
    assert_eq!(prop.raw.get("pid"), Some("4"));
}

#[test]
fn document_properties_survive_an_in_place_save_in_each_format() {
    let dir = Dir::new();
    for extension in ["diacraft", "vsdx", "odg"] {
        let path = dir.path(&format!("properties.{extension}"));
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({}));
        run(&mut s, "file.save_as", json!({"path":path}));
        run(&mut s, "file.open", json!({"path":path}));
        run(
            &mut s,
            "document.set_properties",
            json!({
                "title":"Maintenance", "author":"A. Author","manager":"M. Lead","company":"Local Works", "category":"Plans",
                "custom":[{"name":"Signed","type":"yes_no","value":"true"},{"name":"Issue date","type":"date","value":"2026-12-12"}]
            }),
        );
        run(&mut s, "file.save", json!({}));
        run(&mut s, "file.open", json!({"path":path}));
        let properties = run(&mut s, "document.properties", json!({}));
        assert_eq!(properties["title"], "Maintenance", "{extension}");
        assert_eq!(properties["author"], "A. Author", "{extension}");
        assert_eq!(properties["company"], "Local Works", "{extension}");
        assert_eq!(properties["manager"], "M. Lead", "{extension}");
        assert_eq!(properties["category"], "Plans", "{extension}");
        let custom = properties["custom"].as_array().unwrap();
        assert!(custom.iter().any(|entry| entry["name"] == "Signed" && entry["type"] == "yes_no"), "{extension}");
        assert!(custom.iter().any(|entry| entry["name"] == "Issue date" && entry["type"] == "date"), "{extension}");
    }
}

/// The names of the custom properties a drawing lists, in order.
fn custom_names(s: &mut Session) -> Vec<String> {
    run(s, "document.properties", json!({}))["custom"].as_array().unwrap().iter().map(|entry| entry["name"].as_str().unwrap().to_owned()).collect()
}

/// A second session's reading of the file on disk, so that the session that saved it keeps the model it had.
fn custom_names_in(path: &str) -> Vec<String> {
    let mut reader = Session::isolated();
    run(&mut reader, "file.open", json!({"path":path}));
    custom_names(&mut reader)
}

#[test]
fn saving_a_new_vsdx_drawing_again_keeps_the_build_number_and_the_unit_system() {
    let dir = Dir::new();
    let path = dir.path("again.vsdx");
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    run(&mut s, "file.save_as", json!({"path":path}));
    let first = custom_names_in(&path);
    assert_eq!(first, ["BuildNumberEdited", "IsMetric"], "the first save writes them");
    // The model of the drawing never held them: a Save with no edit and a Save after an edit of the title are no edit of the list.
    run(&mut s, "file.save", json!({}));
    assert_eq!(custom_names_in(&path), first, "a save with no edit");
    run(&mut s, "document.set_properties", json!({"title":"Second save"}));
    run(&mut s, "file.save", json!({}));
    assert_eq!(custom_names_in(&path), first, "a save after the title changed");
}

#[test]
fn a_property_added_after_the_first_save_joins_the_two_the_file_holds_under_a_number_of_its_own() {
    let dir = Dir::new();
    let path = dir.path("added.vsdx");
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    run(&mut s, "file.save_as", json!({"path":path}));
    run(&mut s, "document.set_properties", json!({"custom":[{"name":"Project","type":"text","value":"Road"}]}));
    run(&mut s, "file.save", json!({}));
    let mut reader = Session::isolated();
    run(&mut reader, "file.open", json!({"path":path}));
    let doc = reader.document().unwrap();
    let names: Vec<&str> = doc.props.custom.iter().map(|prop| &*prop.name).collect();
    assert_eq!(names, ["BuildNumberEdited", "IsMetric", "Project"]);
    let numbers: std::collections::BTreeSet<&str> = doc.props.custom.iter().filter_map(|prop| prop.raw.get("pid")).collect();
    assert_eq!(numbers.len(), 3, "each property has a number of its own");
}

#[test]
fn taking_the_last_custom_property_away_is_written_to_a_file_that_listed_it() {
    let dir = Dir::new();
    // A file whose list is a person's one property, and a file whose list is the two a first save writes.
    for (name, own) in [("own.vsdx", true), ("made.vsdx", false)] {
        let path = dir.path(name);
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({}));
        if own {
            run(&mut s, "document.set_properties", json!({"custom":[{"name":"Project","type":"text","value":"Road"}]}));
        }
        run(&mut s, "file.save_as", json!({"path":path}));
        let mut opened = Session::isolated();
        run(&mut opened, "file.open", json!({"path":path}));
        let listed = custom_names(&mut opened);
        assert_eq!(listed.len(), if own { 1 } else { 2 }, "{name}");
        let removals: Vec<_> = (0..listed.len()).map(|index| json!({"index":index,"remove":true})).collect();
        run(&mut opened, "document.set_properties", json!({"custom":removals}));
        run(&mut opened, "file.save", json!({}));
        assert!(custom_names_in(&path).is_empty(), "{name}: a list taken down to nothing is written empty");
    }
}

/// A new drawing's own property, given after its first save, is the person's to take away or rename: a later save writes what the model lists after the build number and the
/// unit system the first save wrote, and keeps no name the model no longer has.
#[test]
fn a_property_renamed_or_taken_away_after_the_first_save_of_a_new_drawing_is_so_in_the_file() {
    let dir = Dir::new();
    let path = dir.path("taken.vsdx");
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    run(&mut s, "file.save_as", json!({"path":path}));
    run(&mut s, "document.set_properties", json!({"custom":[{"name":"Project","type":"text","value":"Road"}]}));
    run(&mut s, "file.save", json!({}));
    assert_eq!(custom_names_in(&path), ["BuildNumberEdited", "IsMetric", "Project"]);
    run(&mut s, "document.set_properties", json!({"custom":[{"index":0,"name":"Owner","type":"text","value":"Road"}]}));
    run(&mut s, "file.save", json!({}));
    assert_eq!(custom_names_in(&path), ["BuildNumberEdited", "IsMetric", "Owner"], "a renamed property is not written twice");
    run(&mut s, "document.set_properties", json!({"custom":[{"index":0,"remove":true}]}));
    run(&mut s, "file.save", json!({}));
    assert_eq!(custom_names_in(&path), ["BuildNumberEdited", "IsMetric"], "a property taken away is gone from the file");
}

/// A save with nothing changed after a property was added to a new drawing writes nothing: the list the file holds is the one the model would write.
#[test]
fn a_save_with_no_edit_after_a_property_was_added_to_a_new_drawing_is_no_edit() {
    let dir = Dir::new();
    let path = dir.path("again.vsdx");
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    run(&mut s, "file.save_as", json!({"path":path}));
    run(&mut s, "document.set_properties", json!({"custom":[{"name":"Project","type":"text","value":"Road"}]}));
    run(&mut s, "file.save", json!({}));
    let again = run(&mut s, "file.save", json!({}));
    let parts = &again["parts"];
    assert_eq!((&parts["added"], &parts["rewritten"], &parts["removed"]), (&json!(0), &json!(0), &json!(0)), "the next save is no edit: {again}");
    assert_eq!(custom_names_in(&path), ["BuildNumberEdited", "IsMetric", "Project"]);
}

/// What `document.set_properties` cannot write it refuses in words, and the drawing stays as it was: a control character or a text past its limit, a field that is not text, a
/// custom list that is no list or longer than a call takes, an index that names no property or one named twice, a removal with no index, a blank or long name, a type it does
/// not know, and a value its type cannot hold.
#[test]
fn set_properties_refuses_what_it_cannot_write_and_changes_nothing() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    run(&mut s, "document.set_properties", json!({"custom":[{"name":"Project","type":"text","value":"Road"}]}));
    let before = run(&mut s, "document.properties", json!({}));
    let steps = snapshot(&s).undo_steps;
    let many: Vec<_> = (0..257).map(|n| json!({"name": format!("P{n}"), "type": "text", "value": "v"})).collect();
    for params in [
        json!({"title": "a\u{1}b"}),
        json!({"comments": "\u{fffe}"}),
        json!({"subject": "x".repeat(8_193)}),
        json!({"author": 7}),
        json!({"custom": "not a list"}),
        json!({"custom": many}),
        json!({"custom": [{"index": 1, "remove": true}]}),
        json!({"custom": [{"index": 0, "remove": true}, {"index": 0, "name": "X", "type": "text", "value": "v"}]}),
        json!({"custom": [{"remove": true}]}),
        json!({"custom": [{"name": "   ", "type": "text", "value": "v"}]}),
        json!({"custom": [{"name": "n".repeat(256), "type": "text", "value": "v"}]}),
        json!({"custom": [{"name": "N", "type": "colour", "value": "red"}]}),
        json!({"custom": [{"name": "N", "type": "number", "value": "NaN"}]}),
        json!({"custom": [{"name": "N", "type": "number", "value": "1e999"}]}),
        json!({"custom": [{"name": "N", "type": "yes_no", "value": "yes"}]}),
        json!({"custom": [{"name": "N", "type": "date", "value": "12/12/2026"}]}),
        json!({"custom": [{"name": "N", "type": "text"}]}),
    ] {
        assert!(s.execute("document.set_properties", &params).is_err(), "{params}");
    }
    assert_eq!(run(&mut s, "document.properties", json!({})), before);
    assert_eq!(snapshot(&s).undo_steps, steps);
}

/// The answer lists the first 256 custom properties and says how many there are; a list that long takes no more, while its properties can still be changed by index. A field past
/// the limit is answered cut to it and named read-only.
#[test]
fn a_drawing_past_the_limits_is_answered_in_part_and_takes_no_more_properties() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    s.edit("Imported metadata", |doc| {
        doc.title = Arc::from("t".repeat(9_000));
        let props = Arc::make_mut(&mut doc.props);
        for n in 0..300 {
            props.custom.push(diacraft_doc::CustomProp {
                format: diacraft_doc::Format::Vsdx,
                name: Arc::from(format!("P{n}")),
                value_type: Arc::from("vt:lpwstr"),
                value: Arc::from("v"),
                raw: diacraft_doc::RawAttrs::from_pairs([("pid", (n + 2).to_string())]),
            });
        }
        Ok(())
    })
    .unwrap();
    let read = run(&mut s, "document.properties", json!({}));
    assert_eq!((read["custom"].as_array().unwrap().len(), read["custom_total"].as_u64()), (256, Some(300)));
    assert_eq!(read["title"].as_str().unwrap().chars().count(), 8_192);
    assert_eq!(read["readonly"], json!(["title"]));
    assert!(s.execute("document.set_properties", &json!({"custom":[{"name":"More","type":"text","value":"v"}]})).is_err(), "no more than 256");
    run(&mut s, "document.set_properties", json!({"custom":[{"index":299,"name":"Last","type":"text","value":"w"}]}));
    let last = &s.document().unwrap().props.custom[299];
    assert_eq!((&*last.name, &*last.value, last.raw.get("pid")), ("Last", "w", Some("301")));
}

/// A drawing whose custom properties part is held as it is (it says more than a list) refuses a change of its list, and its summary fields are still edited.
#[test]
fn a_custom_part_held_as_it_is_refuses_a_change_of_the_list_but_not_of_the_fields() {
    use diacraft_testkit::package::{OD, PageSpec, Pkg, VsdxBuilder, cell, shape};
    let custom = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/custom-properties" xmlns:vt="http://schemas.openxmlformats.org/officeDocument/2006/docPropsVTypes"><!-- kept --><property fmtid="{D5CDD505-2E9C-101B-9397-08002B2CF9AE}" pid="2" name="A"><vt:lpwstr>a</vt:lpwstr></property></Properties>"#;
    let extra = Pkg::new().part("/docProps/custom.xml", "application/vnd.openxmlformats-officedocument.custom-properties+xml", custom).rel(
        "/",
        "rId9",
        &format!("{OD}custom-properties"),
        "docProps/custom.xml",
    );
    let bytes = VsdxBuilder::new().page(PageSpec::new(1, "A").shapes(&shape(1, &cell("PinX", "1")))).with(extra).build();
    let dir = Dir::new();
    let path = dir.write("held.vsdx", &bytes);
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path":path}));
    let refused = s.execute("document.set_properties", &json!({"custom":[{"name":"B","type":"text","value":"b"}]})).unwrap_err();
    assert!(refused.to_string().contains("opaque"), "{refused}");
    run(&mut s, "document.set_properties", json!({"title":"Kept part"}));
    run(&mut s, "file.save", json!({}));
    let mut reader = Session::isolated();
    run(&mut reader, "file.open", json!({"path":path}));
    assert_eq!(run(&mut reader, "document.properties", json!({}))["title"], "Kept part");
}
