//! Shape data sets through their commands (`shapedata.sets`, `shapedata.set_add`, `shapedata.set_rename`, `shapedata.set_define`, `shapedata.set_delete`,
//! `shapedata.set_apply`), as the control channel, the CLI and MCP call them. The rules are;
//! the vectors are.

use std::sync::Arc;

use diacraft_doc::{CellAddr, CellEdit, Owner, RowKey, SectionKey, SetField, ShapeDataSet, ShapeRef, SheetRef, Value as CellValue, WriteOrigin};
use diacraft_engine::{EngineError, Session};
use serde_json::{Value as Json, json};

use crate::edit::doc;
use crate::hyperlinks::edit_shape;
use crate::protect::lock;
use crate::shapedata::{cell, define, fields, refused, set, shape, value_of};
use crate::{blank_session, check_session, run, snapshot};

fn sets(s: &mut Session) -> Vec<Json> {
    run(s, "shapedata.sets", json!({}))["sets"].as_array().unwrap().clone()
}

fn set_names(s: &mut Session) -> Vec<String> {
    sets(s).iter().map(|x| x["name"].as_str().unwrap().to_owned()).collect()
}

fn rows(s: &mut Session, id: u32) -> Vec<String> {
    fields(s, id).iter().map(|f| f["row"].as_str().unwrap().to_owned()).collect()
}

/// A cell of the `User` row that records the sets applied to a shape.
fn marker(s: &Session, id: u32, cell: &str) -> Option<String> {
    let d = doc(s);
    let at = d.find_shape(Owner::Page(1), id)?;
    let row = d.shape(&at)?.sheet.section(&SectionKey::new("User", None))?.row(&RowKey::name("CPMSetList"))?;
    row.cells.get(cell)?.value.as_ref().map(|v| v.text().to_owned())
}

fn add_from(s: &mut Session, name: &str, id: u32) -> Json {
    run(s, "shapedata.set_add", json!({"name": name, "source": "shape", "shape": id}))
}

fn apply(s: &mut Session, names: &[&str], ids: &[u32]) -> Json {
    run(s, "shapedata.set_apply", json!({"sets": names, "ids": ids}))
}

/// Shape A with a String field `Owner`, and shape B with no field.
fn two_shapes() -> (Session, u32, u32) {
    let mut s = blank_session();
    let a = shape(&mut s);
    let b = shape(&mut s);
    define(&mut s, a, json!([{"label": "Owner", "name": "Owner", "type": "string", "value": "Ann"}]));
    (s, a, b)
}

#[test]
fn a_new_set_holds_one_string_field_and_is_one_undo_step() {
    let mut s = blank_session();
    assert!(sets(&mut s).is_empty());
    let before = snapshot(&s).undo_steps;
    let made = run(&mut s, "shapedata.set_add", json!({"name": "  Asset  "}));
    assert_eq!(made["name"], "Asset", "the name is trimmed");
    assert_eq!(snapshot(&s).undo_steps, before + 1);
    let listed = sets(&mut s);
    assert_eq!(listed.len(), 1);
    let field = &listed[0]["fields"][0];
    assert_eq!((field["row"].as_str(), field["label"].as_str(), field["type"].as_str()), (Some("Property1"), Some("Property1"), Some("string")));
    assert_eq!(listed[0]["fields"].as_array().unwrap().len(), 1);
    run(&mut s, "edit.undo", json!({}));
    assert!(sets(&mut s).is_empty());
    check_session(&s).unwrap();
}

#[test]
fn a_name_is_needed_and_is_not_used_twice() {
    let mut s = blank_session();
    run(&mut s, "shapedata.set_add", json!({"name": "Asset"}));
    assert!(refused(&mut s, "shapedata.set_add", json!({"name": "Asset"})).contains("already has a shape data set named \"Asset\""));
    assert!(refused(&mut s, "shapedata.set_add", json!({"name": "asset"})).contains("already"), "in any case");
    assert!(refused(&mut s, "shapedata.set_add", json!({"name": "   "})).contains("needs a name"));
    assert!(refused(&mut s, "shapedata.set_add", json!({"name": "a;b"})).contains("semicolon"));
    assert!(refused(&mut s, "shapedata.set_add", json!({"name": "x".repeat(129)})).contains("128"));
    assert!(refused(&mut s, "shapedata.set_add", json!({"name": "B", "source": "page"})).contains("there is no source"));
    assert!(refused(&mut s, "shapedata.set_add", json!({"name": "B", "from": "Asset"})).contains("goes only with source set"));
    assert!(refused(&mut s, "shapedata.set_add", json!({"name": "B", "source": "set", "from": "None"})).contains("no shape data set named \"None\""));
    assert_eq!(set_names(&mut s), ["Asset"]);
}

#[test]
fn a_set_made_from_another_set_is_a_copy() {
    let (mut s, a, _) = two_shapes();
    add_from(&mut s, "Asset", a);
    run(&mut s, "shapedata.set_add", json!({"name": "Copy", "source": "set", "from": "Asset"}));
    let listed = sets(&mut s);
    assert_eq!(listed[1]["fields"], listed[0]["fields"]);
    assert_eq!(set_names(&mut s), ["Asset", "Copy"]);
}

/// Make `Asset` from A, apply it to B, delete it: B loses the field and its marker, A keeps its own.
#[test]
fn a_set_is_made_from_a_shape_applied_to_another_and_deleted_again() {
    let (mut s, a, b) = two_shapes();
    let made = add_from(&mut s, "Asset", a);
    assert_eq!(made["fields"][0]["row"], "Owner");
    assert_eq!(made["fields"][0]["value"], "Ann", "the set copies every cell, the value too");
    assert_eq!(marker(&s, a, "Value"), None, "the shape a set is made from records nothing");

    let steps = snapshot(&s).undo_steps;
    let applied = apply(&mut s, &["Asset"], &[b]);
    assert_eq!((applied["changed"].as_bool(), applied["shapes"].as_u64()), (Some(true), Some(1)));
    assert_eq!(snapshot(&s).undo_steps, steps + 1, "one undo step");
    assert_eq!(run(&mut s, "edit.undo", json!({}))["label"], "Apply set");
    assert!(rows(&mut s, b).is_empty() && marker(&s, b, "Value").is_none(), "the step puts B back");
    run(&mut s, "edit.redo", json!({}));

    // The rows with the set's cells, and the marker holding the string `Asset`.
    assert_eq!(rows(&mut s, b), ["Owner"]);
    assert_eq!(value_of(&s, b, "Owner", "Label").as_deref(), Some("Owner"));
    assert_eq!(value_of(&s, b, "Owner", "Value").as_deref(), Some("Ann"));
    assert_eq!(value_of(&s, b, "Owner", "Type").as_deref(), Some("0"));
    assert_eq!(marker(&s, b, "Value").as_deref(), Some("Asset"));
    assert_eq!(marker(&s, b, "Prompt").as_deref(), Some(""));

    let deleted = run(&mut s, "shapedata.set_delete", json!({"name": "Asset"}));
    assert_eq!(deleted["shapes"].as_u64(), Some(1));
    assert!(deleted.get("locked").is_none(), "no shape keeps its fields for a lock: a protected holder refuses the delete whole");
    assert!(rows(&mut s, b).is_empty(), "B loses the field the set put there");
    assert_eq!(marker(&s, b, "Value"), None);
    assert_eq!(rows(&mut s, a), ["Owner"], "A keeps its own");
    assert!(sets(&mut s).is_empty());
    assert!(!doc(&s).shape_data_sets.is_empty(), "the drawing keeps an empty list of sets");
    check_session(&s).unwrap();
}

/// Delete takes the set's rows and the marker and leaves the shape's other rows.
#[test]
fn deleting_a_set_leaves_the_shapes_own_fields() {
    let (mut s, a, b) = two_shapes();
    add_from(&mut s, "Asset", a);
    define(&mut s, b, json!([{"label": "Room", "name": "Room"}]));
    apply(&mut s, &["Asset"], &[b]);
    assert_eq!(rows(&mut s, b), ["Room", "Owner"]);
    run(&mut s, "shapedata.set_delete", json!({"name": "Asset"}));
    assert_eq!(rows(&mut s, b), ["Room"]);
    assert_eq!(marker(&s, b, "Value"), None);
    assert!(cell(&s, b, "Owner", "Value").is_none());
    assert_eq!(rows(&mut s, a), ["Owner"]);
}

/// A field the shape has, of the same row name and label in any case, is written over and keeps its value; of two sets with one such field the one listed first gives the cells.
#[test]
fn applying_writes_over_the_same_field_and_keeps_its_value() {
    let (mut s, a, b) = two_shapes();
    add_from(&mut s, "First", a);
    run(&mut s, "shapedata.set_add", json!({"name": "Second"}));
    run(
        &mut s,
        "shapedata.set_define",
        json!({"name": "Second", "fields": [{"row": "Property1", "label": "Extra"}, {"label": "OWNER", "name": "Owner", "value": "Zed", "prompt": "Second"}]}),
    );
    define(&mut s, b, json!([{"label": "owner", "name": "owner", "value": "Bea"}]));
    apply(&mut s, &["Second", "First"], &[b]);
    assert_eq!(rows(&mut s, b), ["owner", "Property1"], "no row is added twice, whatever its case");
    assert_eq!(value_of(&s, b, "owner", "Value").as_deref(), Some("Bea"), "the shape's value is kept");
    assert_eq!(value_of(&s, b, "owner", "Label").as_deref(), Some("Owner"), "the set listed first gives the cells");
    assert_eq!(value_of(&s, b, "owner", "Prompt").as_deref(), Some(""), "the set listed first gives the cells");
    assert_eq!(marker(&s, b, "Value").as_deref(), Some("First;Second"), "in the order the drawing lists them");
}

// ---- a row name two fields want --------------------------------------------------------------------------------------------------

/// Each field of the shape as its row, its label and its value.
fn shown(s: &mut Session, id: u32) -> Vec<(String, String, String)> {
    let text = |f: &Json, key: &str| f[key].as_str().unwrap_or_default().to_owned();
    fields(s, id).iter().map(|f| (text(f, "row"), text(f, "label"), text(f, "value"))).collect()
}

fn listed(want: &[(&str, &str, &str)]) -> Vec<(String, String, String)> {
    want.iter().map(|(row, label, value)| ((*row).to_owned(), (*label).to_owned(), (*value).to_owned())).collect()
}

/// The two sets of one file, each with its one field in `Row_1`, as a file holds them: `Asset2` has Owner name and `RoomSet` has Room.
fn asset_and_room(s: &mut Session) {
    with_set(s, "Asset2", &[("Row_1", &[("Label", "Owner name"), ("Type", "")])]);
    with_set(s, "RoomSet", &[("Row_1", &[("Label", "Room"), ("Type", "")])]);
}

/// A shape given `Asset2`, whose Owner name is Ann, and then `RoomSet`, whose field has the same row name.
fn owner_and_room() -> (Session, u32) {
    let mut s = blank_session();
    let b = shape(&mut s);
    asset_and_room(&mut s);
    apply(&mut s, &["Asset2"], &[b]);
    set(&mut s, b, "Row_1", "Ann");
    apply(&mut s, &["RoomSet"], &[b]);
    (s, b)
}

#[test]
fn a_set_whose_row_name_another_set_took_gets_a_row_of_its_own_and_both_fields_stay() {
    let (mut s, b) = owner_and_room();
    let both = listed(&[("Row_1", "Owner name", "Ann"), ("Row_1_2", "Room", "")]);
    assert_eq!(shown(&mut s, b), both);
    assert_eq!(marker(&s, b, "Value").as_deref(), Some("Asset2;RoomSet"));
    // One undo step, which puts the shape back as it was.
    assert_eq!(run(&mut s, "edit.undo", json!({}))["label"], "Apply set");
    assert_eq!(shown(&mut s, b), listed(&[("Row_1", "Owner name", "Ann")]));
    assert_eq!(marker(&s, b, "Value").as_deref(), Some("Asset2"));
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(shown(&mut s, b), both);
    // Applying them again finds each field in its own row: nothing changes and there is no step.
    set(&mut s, b, "Row_1_2", "12");
    let steps = snapshot(&s).undo_steps;
    for names in [&["RoomSet"][..], &["Asset2"][..], &["Asset2", "RoomSet"][..]] {
        assert_eq!(apply(&mut s, names, &[b])["changed"], false, "{names:?}");
    }
    assert_eq!(snapshot(&s).undo_steps, steps);
    assert_eq!(shown(&mut s, b), listed(&[("Row_1", "Owner name", "Ann"), ("Row_1_2", "Room", "12")]));
    check_session(&s).unwrap();
}

#[test]
fn a_field_of_the_shapes_own_in_the_row_a_set_names_stays() {
    let mut s = blank_session();
    let b = shape(&mut s);
    asset_and_room(&mut s);
    define(&mut s, b, json!([{"label": "Serial", "name": "Row_1", "type": "number", "value": "7", "prompt": "On the plate"}]));
    apply(&mut s, &["RoomSet"], &[b]);
    assert_eq!(shown(&mut s, b), listed(&[("Row_1", "Serial", "7"), ("Row_1_2", "Room", "")]));
    assert_eq!(value_of(&s, b, "Row_1", "Type").as_deref(), Some("2"), "every cell of it stays");
    assert_eq!(value_of(&s, b, "Row_1", "Prompt").as_deref(), Some("On the plate"));
    // Deleting the set takes the row it was given and not the shape's own.
    run(&mut s, "shapedata.set_delete", json!({"name": "RoomSet"}));
    assert_eq!(shown(&mut s, b), listed(&[("Row_1", "Serial", "7")]));
    assert_eq!(marker(&s, b, "Value"), None);
}

#[test]
fn two_sets_applied_together_give_both_fields_of_one_row_name() {
    let mut s = blank_session();
    let b = shape(&mut s);
    asset_and_room(&mut s);
    let steps = snapshot(&s).undo_steps;
    apply(&mut s, &["RoomSet", "Asset2"], &[b]);
    assert_eq!(snapshot(&s).undo_steps, steps + 1, "one undo step");
    assert_eq!(shown(&mut s, b), listed(&[("Row_1", "Owner name", ""), ("Row_1_2", "Room", "")]), "the set the drawing lists first has the name");
    // Each set takes its own field away.
    run(&mut s, "shapedata.set_delete", json!({"name": "Asset2"}));
    assert_eq!(shown(&mut s, b), listed(&[("Row_1_2", "Room", "")]));
    assert_eq!(marker(&s, b, "Value").as_deref(), Some("RoomSet"));
    run(&mut s, "shapedata.set_delete", json!({"name": "RoomSet"}));
    assert!(shown(&mut s, b).is_empty());
}

/// A field of the same row name and label that the set gave is the set's: a later apply writes the set's cells over it, a new label too, and the shape keeps its value.
#[test]
fn a_field_the_set_gave_is_updated_by_a_later_apply_whatever_row_it_is_in() {
    let (mut s, b) = owner_and_room();
    set(&mut s, b, "Row_1_2", "12");
    run(&mut s, "shapedata.set_define", json!({"name": "Asset2", "fields": [{"row": "Row_1", "prompt": "Who has it"}]}));
    apply(&mut s, &["Asset2"], &[b]);
    assert_eq!(value_of(&s, b, "Row_1", "Prompt").as_deref(), Some("Who has it"), "the same row and label");
    run(&mut s, "shapedata.set_define", json!({"name": "Asset2", "fields": [{"row": "Row_1", "label": "Keeper"}]}));
    run(&mut s, "shapedata.set_define", json!({"name": "RoomSet", "fields": [{"row": "Row_1", "label": "Space"}]}));
    assert_eq!(shown(&mut s, b), listed(&[("Row_1", "Owner name", "Ann"), ("Row_1_2", "Room", "12")]), "defining a set changes no shape");
    apply(&mut s, &["RoomSet"], &[b]);
    assert_eq!(shown(&mut s, b), listed(&[("Row_1", "Owner name", "Ann"), ("Row_1_2", "Space", "12")]));
    apply(&mut s, &["Asset2"], &[b]);
    assert_eq!(shown(&mut s, b), listed(&[("Row_1", "Keeper", "Ann"), ("Row_1_2", "Space", "12")]));
    // A renamed set still finds its field.
    run(&mut s, "shapedata.set_rename", json!({"name": "RoomSet", "to": "Places"}));
    run(&mut s, "shapedata.set_define", json!({"name": "Places", "fields": [{"row": "Row_1", "label": "Hall"}]}));
    apply(&mut s, &["Places"], &[b]);
    assert_eq!(shown(&mut s, b), listed(&[("Row_1", "Keeper", "Ann"), ("Row_1_2", "Hall", "12")]));
    run(&mut s, "shapedata.set_delete", json!({"name": "Places"}));
    assert_eq!(shown(&mut s, b), listed(&[("Row_1", "Keeper", "Ann")]));
}

/// A field the set did not give is not the set's, though the shape records the set: one the set gained later, and one whose own field was taken off the shape by hand.
#[test]
fn a_set_on_the_shape_does_not_take_a_field_it_did_not_give() {
    let mut s = blank_session();
    let b = shape(&mut s);
    with_set(&mut s, "RoomSet", &[("Row_1", &[("Label", "Room")])]);
    apply(&mut s, &["RoomSet"], &[b]);
    define(&mut s, b, json!([{"row": "Row_1"}, {"label": "Floor", "name": "Row_2", "value": "3"}]));
    run(&mut s, "shapedata.set_define", json!({"name": "RoomSet", "fields": [{"row": "Row_1"}, {"label": "Cost", "name": "Row_2"}]}));
    apply(&mut s, &["RoomSet"], &[b]);
    assert_eq!(shown(&mut s, b), listed(&[("Row_1", "Room", ""), ("Row_2", "Floor", "3"), ("Row_2_2", "Cost", "")]));

    let (mut s, b) = owner_and_room();
    define(&mut s, b, json!([{"row": "Row_1"}]));
    assert_eq!(shown(&mut s, b), listed(&[("Row_1", "Owner name", "Ann")]));
    apply(&mut s, &["RoomSet"], &[b]);
    assert_eq!(shown(&mut s, b), listed(&[("Row_1", "Owner name", "Ann"), ("Row_1_2", "Room", "")]), "the field comes back beside it");
    define(&mut s, b, json!([{"row": "Row_1"}]));
    run(&mut s, "shapedata.set_delete", json!({"name": "RoomSet"}));
    assert_eq!(shown(&mut s, b), listed(&[("Row_1", "Owner name", "Ann")]), "deleting the set takes nothing it did not give");
}

#[test]
fn a_new_row_name_is_no_other_name_the_sets_or_the_shape_use() {
    let mut s = blank_session();
    let b = shape(&mut s);
    with_set(&mut s, "Pair", &[("Row_1", &[("Label", "Owner name")]), ("Row_1_2", &[("Label", "Room")])]);
    define(&mut s, b, json!([{"label": "Serial", "name": "row_1", "value": "7"}]));
    apply(&mut s, &["Pair"], &[b]);
    assert_eq!(
        shown(&mut s, b),
        listed(&[("row_1", "Serial", "7"), ("Row_1_3", "Owner name", ""), ("Row_1_2", "Room", "")]),
        "Room keeps the name the set gives it"
    );
    // A name as long as a name can be is cut for the number.
    let long = "R".repeat(128);
    let c = shape(&mut s);
    with_set(&mut s, "Long", &[(long.as_str(), &[("Label", "Room")])]);
    define(&mut s, c, json!([{"label": "Serial", "name": long, "value": "7"}]));
    apply(&mut s, &["Long"], &[c]);
    let got = shown(&mut s, c);
    assert_eq!(got.iter().map(|f| f.1.as_str()).collect::<Vec<_>>(), ["Serial", "Room"]);
    assert_eq!(got[1].0, format!("{}_2", "R".repeat(116)));
    check_session(&s).unwrap();
}

/// Remove existing data sets takes a field of the sets the shape had away, though the new set's field has its row name: the name is free then, and the value goes with the field it was entered in.
#[test]
fn remove_existing_takes_the_old_sets_field_of_the_same_row_name_away() {
    let mut s = blank_session();
    let b = shape(&mut s);
    asset_and_room(&mut s);
    apply(&mut s, &["Asset2"], &[b]);
    set(&mut s, b, "Row_1", "Ann");
    let steps = snapshot(&s).undo_steps;
    run(&mut s, "shapedata.set_apply", json!({"sets": ["RoomSet"], "ids": [b], "remove_existing": true}));
    assert_eq!(snapshot(&s).undo_steps, steps + 1, "one undo step");
    assert_eq!(shown(&mut s, b), listed(&[("Row_1", "Room", "")]));
    assert_eq!(marker(&s, b, "Value").as_deref(), Some("RoomSet"));
    // With both on the shape only the old set's field goes, and the shape's own stays.
    let c = shape(&mut s);
    define(&mut s, c, json!([{"label": "Serial", "name": "Row_1", "value": "7"}]));
    apply(&mut s, &["Asset2", "RoomSet"], &[c]);
    assert_eq!(shown(&mut s, c), listed(&[("Row_1", "Serial", "7"), ("Row_1_2", "Owner name", ""), ("Row_1_3", "Room", "")]));
    set(&mut s, c, "Row_1_3", "12");
    run(&mut s, "shapedata.set_apply", json!({"sets": ["RoomSet"], "ids": [c], "remove_existing": true}));
    assert_eq!(shown(&mut s, c), listed(&[("Row_1", "Serial", "7"), ("Row_1_3", "Room", "12")]));
}

/// A file another program saved records the set's name on the shape and not the rows: the field of the set's row name and label is the set's, and stays so when the set is relabelled.
#[test]
fn a_shape_of_a_file_that_records_no_rows_keeps_following_its_set() {
    let mut s = blank_session();
    let b = shape(&mut s);
    asset_and_room(&mut s);
    let in_the_file: &[(&str, &[(&str, &str)])] = &[("Row_1", &[("Label", "Owner name"), ("Value", "Ann")])];
    crate::shapedata::with_rows(&mut s, b, in_the_file);
    edit_shape(&mut s, b, |shape| {
        let section = Arc::make_mut(&mut shape.sheet).section_mut(&SectionKey::new("User", None)).unwrap();
        let mut row = diacraft_doc::Row { name: Some(Arc::from("CPMSetList")), ..diacraft_doc::Row::default() };
        row.cells.insert("Value".into(), diacraft_doc::Cell::constant(CellValue::from_text("Asset2")).with_unit("STR"));
        section.rows.push(Arc::new(row));
    });
    let steps = snapshot(&s).undo_steps;
    run(&mut s, "shapedata.set_define", json!({"name": "Asset2", "fields": [{"row": "Row_1", "label": "Keeper"}]}));
    assert_eq!(snapshot(&s).undo_steps, steps + 1, "one undo step");
    assert_eq!(shown(&mut s, b), listed(&[("Row_1", "Owner name", "Ann")]), "no field changes");
    apply(&mut s, &["RoomSet"], &[b]);
    apply(&mut s, &["Asset2"], &[b]);
    assert_eq!(shown(&mut s, b), listed(&[("Row_1", "Keeper", "Ann"), ("Row_1_2", "Room", "")]));
    run(&mut s, "shapedata.set_delete", json!({"name": "Asset2"}));
    assert_eq!(shown(&mut s, b), listed(&[("Row_1_2", "Room", "")]));
}

/// A master's own field of the row name stays on it and on its instances, when a set is applied to the master and when it is deleted.
#[test]
fn a_masters_own_field_stays_beside_the_sets_and_its_instances_follow() {
    let mut s = blank_session();
    asset_and_room(&mut s);
    let instance = master_and_instance(&mut s);
    run(&mut s, "shapedata.set_apply", json!({"sets": ["Asset2"], "masters": [90]}));
    run(&mut s, "shapedata.set_apply", json!({"sets": ["RoomSet"], "masters": [90]}));
    let both = listed(&[("Row_1", "Owner name", ""), ("Row_1_2", "Room", "")]);
    assert_eq!(shown(&mut s, instance), both);
    assert_eq!(apply(&mut s, &["RoomSet"], &[instance])["changed"], false, "the instance takes the master's record of the rows");
    // The instance takes both off: RoomSet brings back its own field and not the other.
    define(&mut s, instance, json!([]));
    apply(&mut s, &["RoomSet"], &[instance]);
    assert_eq!(shown(&mut s, instance), listed(&[("Row_1_2", "Room", "")]));
    run(&mut s, "shapedata.set_delete", json!({"name": "RoomSet"}));
    assert!(shown(&mut s, instance).is_empty());
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(shown(&mut s, instance), both);
    run(&mut s, "shapedata.set_delete", json!({"name": "RoomSet"}));
    assert_eq!(shown(&mut s, instance), listed(&[("Row_1", "Owner name", "")]), "the instance keeps the other set's field");
    check_session(&s).unwrap();
}

#[test]
fn remove_existing_replaces_the_sets_and_keeps_the_shapes_own_fields() {
    let mut s = blank_session();
    let b = shape(&mut s);
    for (set, field) in [("One", "Alpha"), ("Two", "Beta")] {
        run(&mut s, "shapedata.set_add", json!({"name": set}));
        run(&mut s, "shapedata.set_define", json!({"name": set, "fields": [{"label": field, "name": field}]}));
    }
    define(&mut s, b, json!([{"label": "Room", "name": "Room"}]));
    apply(&mut s, &["One"], &[b]);
    apply(&mut s, &["Two"], &[b]);
    assert_eq!(rows(&mut s, b), ["Room", "Alpha", "Beta"], "without it the sets stay");
    assert_eq!(marker(&s, b, "Value").as_deref(), Some("One;Two"));
    run(&mut s, "shapedata.set_apply", json!({"sets": ["Two"], "ids": [b], "remove_existing": true}));
    assert_eq!(rows(&mut s, b), ["Room", "Beta"]);
    assert_eq!(marker(&s, b, "Value").as_deref(), Some("Two"));
    // Applying what the shape has already changes nothing and is no undo step.
    let steps = snapshot(&s).undo_steps;
    assert_eq!(apply(&mut s, &["Two"], &[b])["changed"], false);
    assert_eq!(snapshot(&s).undo_steps, steps);
}

#[test]
fn renaming_a_set_renames_it_on_the_shapes_so_that_delete_still_finds_them() {
    let (mut s, a, b) = two_shapes();
    add_from(&mut s, "Asset", a);
    run(&mut s, "shapedata.set_add", json!({"name": "Other"}));
    apply(&mut s, &["Asset", "Other"], &[b]);
    assert!(refused(&mut s, "shapedata.set_rename", json!({"name": "Asset", "to": "other"})).contains("already"));
    assert!(refused(&mut s, "shapedata.set_rename", json!({"name": "Asset", "to": " "})).contains("needs a name"));
    assert_eq!(run(&mut s, "shapedata.set_rename", json!({"name": "Asset", "to": "Asset"}))["changed"], false);
    run(&mut s, "shapedata.set_rename", json!({"name": "Asset", "to": "Equipment"}));
    assert_eq!(set_names(&mut s), ["Equipment", "Other"]);
    assert_eq!(marker(&s, b, "Value").as_deref(), Some("Equipment;Other"));
    run(&mut s, "shapedata.set_delete", json!({"name": "Equipment"}));
    assert_eq!(rows(&mut s, b), ["Property1"]);
    assert_eq!(marker(&s, b, "Value").as_deref(), Some("Other"));
}

/// Define changes the set's definitions only.
#[test]
fn defining_a_set_changes_the_set_and_no_shape() {
    let (mut s, a, b) = two_shapes();
    add_from(&mut s, "Asset", a);
    apply(&mut s, &["Asset"], &[b]);
    let steps = snapshot(&s).undo_steps;
    let answer = run(
        &mut s,
        "shapedata.set_define",
        json!({"name": "Asset", "fields": [{"row": "Owner", "label": "Keeper"}, {"label": "Cost", "name": "Cost", "type": "number", "value": "3 cm"}]}),
    );
    assert_eq!(answer["changed"], true);
    assert_eq!(snapshot(&s).undo_steps, steps + 1);
    assert_eq!(answer["fields"][0]["label"], "Keeper");
    assert_eq!(answer["fields"][0]["value"], "Ann", "a cell the definition does not give stays");
    assert_eq!(answer["fields"][1]["value"], "3 cm");
    assert_eq!(value_of(&s, b, "Owner", "Label").as_deref(), Some("Owner"), "the shape does not change");
    // A list that changes nothing is no step.
    let same = run(&mut s, "shapedata.set_define", json!({"name": "Asset", "fields": [{"row": "Owner"}, {"row": "Cost"}]}));
    assert_eq!(same["changed"], false);
    assert!(refused(&mut s, "shapedata.set_define", json!({"name": "Asset", "fields": [{"row": "Nope"}]})).contains("no shape data row named"));
    assert!(refused(&mut s, "shapedata.set_define", json!({"name": "Nope", "fields": []})).contains("no shape data set named"));
    // A later apply writes what the set says now.
    let c = shape(&mut s);
    apply(&mut s, &["Asset"], &[c]);
    assert_eq!(value_of(&s, c, "Owner", "Label").as_deref(), Some("Keeper"));
    assert_eq!(cell(&s, c, "Cost", "Value").and_then(|c| c.2).as_deref(), Some("CM"), "the value keeps its unit");
}

/// A set's `LangID` is an LCID number, a shape's a language tag.
#[test]
fn a_sets_language_is_a_number_and_the_shapes_a_tag() {
    let mut s = blank_session();
    let a = shape(&mut s);
    let b = shape(&mut s);
    define(&mut s, a, json!([{"label": "Name", "name": "Name", "lang_id": "en-US"}]));
    add_from(&mut s, "Asset", a);
    let held = |s: &Session| doc(s).shape_data_sets.sets[0].fields[0].cell("LangID").to_owned();
    assert_eq!(held(&s), "1033");
    assert_eq!(sets(&mut s)[0]["fields"][0]["lang_id"], "en-US");
    apply(&mut s, &["Asset"], &[b]);
    assert_eq!(value_of(&s, b, "Name", "LangID").as_deref(), Some("en-US"));
}

/// Second half: a set a file holds, with the LCID 1049, applies the tag `ru-RU`.
#[test]
fn a_set_a_file_holds_applies_its_language_as_a_tag() {
    let mut s = blank_session();
    let b = shape(&mut s);
    with_set(&mut s, "Russian", &[("Name", &[("Label", "Name"), ("Type", ""), ("LangID", "1049"), ("Invisible", "0"), ("Ask", "0")])]);
    apply(&mut s, &["Russian"], &[b]);
    assert_eq!(value_of(&s, b, "Name", "LangID").as_deref(), Some("ru-RU"));
}

/// Puts a set in the drawing as a file would: rows and the texts of their cells.
fn with_set(s: &mut Session, name: &str, fields: &[(&str, &[(&str, &str)])]) {
    let fields = fields
        .iter()
        .map(|(row, cells)| {
            let mut field = SetField { row: Arc::from(*row), ..SetField::default() };
            for (cell, text) in *cells {
                field.put(cell, text);
            }
            field
        })
        .collect();
    let set = ShapeDataSet { name: Arc::from(name), fields, kept: Default::default() };
    s.edit("test set", |d| {
        Arc::make_mut(&mut d.shape_data_sets).add(set).unwrap();
        Ok(())
    })
    .unwrap();
}

#[test]
fn a_value_the_sets_field_does_not_take_is_left_out_and_said() {
    let mut s = blank_session();
    let b = shape(&mut s);
    with_set(&mut s, "Odd", &[("Count", &[("Label", "Count"), ("Type", "2"), ("Value", "many")]), ("a b", &[("Label", "A\u{200b}B")])]);
    let applied = apply(&mut s, &["Odd"], &[b]);
    assert!(applied["notes"][0].as_str().unwrap().contains("does not read as a number"));
    assert_eq!(rows(&mut s, b), ["Count", "a_b"], "a row name a formula cannot use is made one it can");
    assert_eq!(value_of(&s, b, "a_b", "Label").as_deref(), Some("AB"));
    check_session(&s).unwrap();
}

/// The first words of what a protected shape makes delete and apply say: one message for both.
const PROTECTED: &str = "Shape Data definitions are protected";

/// Delete with a shape the set was applied to protected (`LockCustProp` 1): set `Asset` made from A and applied to B and C, C locked. The whole delete is refused in words, nothing changes and no undo
/// step is made (census part 34 read this for Delete; the window shows a message with only OK, and no Yes/No question).
#[test]
fn delete_is_refused_whole_when_a_shape_the_set_was_applied_to_is_protected() {
    let (mut s, a, b) = two_shapes();
    add_from(&mut s, "Asset", a);
    let c = shape(&mut s);
    apply(&mut s, &["Asset"], &[b, c]);
    lock(&mut s, c, "LockCustProp", "1");
    let steps = snapshot(&s).undo_steps;
    let said = refused(&mut s, "shapedata.set_delete", json!({"name": "Asset"}));
    assert!(said.contains(PROTECTED) && said.contains("LockCustProp"), "{said}");
    assert_eq!(snapshot(&s).undo_steps, steps, "no undo step");
    assert_eq!(set_names(&mut s), ["Asset"], "the set is still listed");
    for shape in [a, b, c] {
        assert_eq!(rows(&mut s, shape), ["Owner"], "the field is still on all three");
    }
    assert_eq!((marker(&s, b, "Value").as_deref(), marker(&s, c, "Value").as_deref()), (Some("Asset"), Some("Asset")), "the records stay");
    // Once the lock is off the same call goes through.
    lock(&mut s, c, "LockCustProp", "0");
    let deleted = run(&mut s, "shapedata.set_delete", json!({"name": "Asset"}));
    assert_eq!(deleted["shapes"].as_u64(), Some(2));
    assert!(rows(&mut s, b).is_empty() && rows(&mut s, c).is_empty());
}

/// A protected shape that does not hold the set does not stop its delete, and the set it does hold is refused as above.
#[test]
fn a_protected_shape_the_set_was_not_applied_to_does_not_stop_the_delete() {
    let (mut s, a, b) = two_shapes();
    add_from(&mut s, "Asset", a);
    run(&mut s, "shapedata.set_add", json!({"name": "Other"}));
    let c = shape(&mut s);
    apply(&mut s, &["Asset"], &[b]);
    apply(&mut s, &["Other"], &[c]);
    lock(&mut s, c, "LockCustProp", "1");
    let steps = snapshot(&s).undo_steps;
    let deleted = run(&mut s, "shapedata.set_delete", json!({"name": "Asset"}));
    assert_eq!(deleted["shapes"].as_u64(), Some(1));
    assert_eq!(snapshot(&s).undo_steps, steps + 1, "one undo step");
    assert!(rows(&mut s, b).is_empty(), "B loses its field");
    assert_eq!(rows(&mut s, c), ["Property1"], "C keeps the field of the other set");
    assert!(refused(&mut s, "shapedata.set_delete", json!({"name": "Other"})).contains(PROTECTED), "the set C holds is refused");
}

/// Apply to one protected shape with no Shape Data (the census read the same message as for Delete): nothing is added and there is no undo step. A call that names a free shape too is refused
/// whole (ours: the message says one or more shapes), and the free shape gets nothing.
#[test]
fn apply_is_refused_whole_when_a_shape_named_is_protected() {
    let (mut s, a, b) = two_shapes();
    add_from(&mut s, "Asset", a);
    let d = shape(&mut s);
    lock(&mut s, d, "LockCustProp", "1");
    let steps = snapshot(&s).undo_steps;
    let said = refused(&mut s, "shapedata.set_apply", json!({"sets": ["Asset"], "ids": [d]}));
    assert!(said.contains(PROTECTED) && said.contains("LockCustProp"), "{said}");
    assert!(rows(&mut s, d).is_empty(), "D still has no Shape Data");
    assert_eq!(marker(&s, d, "Value"), None);
    let said = refused(&mut s, "shapedata.set_apply", json!({"sets": ["Asset"], "ids": [b, d]}));
    assert!(said.contains(PROTECTED), "{said}");
    assert!(rows(&mut s, b).is_empty(), "the free shape named with it is left as it was");
    assert_eq!(snapshot(&s).undo_steps, steps, "no undo step");
    // Remove existing data sets is refused the same.
    assert!(refused(&mut s, "shapedata.set_apply", json!({"sets": ["Asset"], "ids": [d], "remove_existing": true})).contains(PROTECTED));
    // The free shape alone is given the field, and the answer no longer lists locked shapes.
    let applied = apply(&mut s, &["Asset"], &[b]);
    assert_eq!((applied["changed"].as_bool(), applied["shapes"].as_u64()), (Some(true), Some(1)));
    assert!(applied.get("locked").is_none());
    assert_eq!(rows(&mut s, b), ["Owner"]);
}

/// A master of one shape, id 90, with an instance of it on the page → the instance.
fn master_and_instance(s: &mut Session) -> u32 {
    let id = crate::edit::drop_shape(s, "rectangle", 6.0, 6.0);
    s.edit("test master", |d| {
        let shape = diacraft_doc::Shape { id: 1, ..diacraft_doc::Shape::default() };
        let mut master = diacraft_doc::Master { id: 90, ..diacraft_doc::Master::default() };
        master.shapes.push(Arc::new(shape));
        d.masters.push(Arc::new(master));
        Ok(())
    })
    .unwrap();
    edit_shape(s, id, |shape| {
        shape.master = Some(90);
        shape.master_shape = Some(1);
    });
    id
}

/// Turns `LockCustProp` on for the first shape of master 90, as a file holds the lock.
fn lock_master(s: &mut Session) {
    s.edit("test: a lock on a master's shape", |d| {
        let sheet = SheetRef::Shape(ShapeRef::top(Owner::Master(90), 0));
        d.write_cell(&sheet, &CellAddr::direct("LockCustProp"), CellEdit::Value(CellValue::from_text("1")), WriteOrigin::Drawing)
            .map(|_| ())
            .map_err(|e| EngineError::Internal { cmd: "test".into(), msg: e.to_string() })
    })
    .unwrap();
}

/// A master whose first shape is protected refuses an apply to the master and a delete of a set applied to it, and the instances that follow its lock are refused as shapes.
#[test]
fn a_protected_master_refuses_the_apply_and_the_delete() {
    let (mut s, a, _) = two_shapes();
    add_from(&mut s, "Asset", a);
    run(&mut s, "shapedata.set_add", json!({"name": "Other"}));
    let instance = master_and_instance(&mut s);
    run(&mut s, "shapedata.set_apply", json!({"sets": ["Asset"], "masters": [90]}));
    assert_eq!(rows(&mut s, instance), ["Owner"]);
    lock_master(&mut s);
    assert!(refused(&mut s, "shapedata.set_apply", json!({"sets": ["Other"], "masters": [90]})).contains(PROTECTED), "apply to the protected master");
    assert!(
        refused(&mut s, "shapedata.set_apply", json!({"sets": ["Other"], "ids": [instance]})).contains(PROTECTED),
        "the instance follows the master's lock"
    );
    assert!(refused(&mut s, "shapedata.set_delete", json!({"name": "Asset"})).contains(PROTECTED), "delete of a set the master holds");
    assert_eq!(rows(&mut s, instance), ["Owner"]);
    assert_eq!(set_names(&mut s), ["Asset", "Other"]);
}

#[test]
fn a_set_is_applied_to_a_master_and_its_instances_follow() {
    let (mut s, a, _) = two_shapes();
    add_from(&mut s, "Asset", a);
    // A master of one shape, and an instance of it on the page.
    let id = master_and_instance(&mut s);
    run(&mut s, "shapedata.set_apply", json!({"sets": ["Asset"], "masters": [90]}));
    assert_eq!(rows(&mut s, id), ["Owner"], "the instance takes the master's rows");
    // A field the instance took away comes back when the set is applied to it.
    define(&mut s, id, json!([]));
    assert!(rows(&mut s, id).is_empty());
    apply(&mut s, &["Asset"], &[id]);
    assert_eq!(rows(&mut s, id), ["Owner"]);
    run(&mut s, "shapedata.set_delete", json!({"name": "Asset"}));
    assert!(rows(&mut s, id).is_empty());
}

#[test]
fn the_calls_refuse_hostile_params_in_words() {
    let (mut s, a, b) = two_shapes();
    add_from(&mut s, "Asset", a);
    for (params, said) in [
        (json!({}), "`sets` must be"),
        (json!({"sets": []}), "between 1 and"),
        (json!({"sets": [1], "ids": [b]}), "`sets` must be"),
        (json!({"sets": ["Asset"]}), "give `ids`"),
        (json!({"sets": ["Asset"], "ids": []}), "ids"),
        (json!({"sets": ["Asset"], "masters": []}), "master ids"),
        (json!({"sets": ["Asset"], "masters": [77]}), "there is no master 77"),
        (json!({"sets": ["Nope"], "ids": [b]}), "no shape data set named"),
        (json!({"sets": ["Asset"], "ids": [999]}), "999"),
    ] {
        let message = refused(&mut s, "shapedata.set_apply", params.clone());
        assert!(message.contains(said), "{params}: {message}");
    }
    assert!(refused(&mut s, "shapedata.set_delete", json!({})).contains("missing `name`"));
}

#[test]
fn sets_are_kept_by_a_diacraft_save() {
    let (mut s, a, b) = two_shapes();
    add_from(&mut s, "Asset", a);
    apply(&mut s, &["Asset"], &[b]);
    let dir = crate::native_common::Dir::new();
    let path = dir.path("sets.diacraft");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({ "path": path }));
    assert_eq!(again.document().unwrap().shape_data_sets, s.document().unwrap().shape_data_sets);
    assert_eq!(set_names(&mut again), ["Asset"]);
}
