//! `data.refresh`, `data.configure_refresh`, `data.refresh_status`, `data.conflicts` and `data.resolve`, part E, as the control
//! channel, the CLI and MCP call them. The files are real ones in a scratch folder. All values are invented.

use std::sync::Arc;

use base64::Engine as _;
use diacraft_doc::data_sets::{OPTION_KEY_FIXED, OPTION_NOT_IN_WINDOW};
use diacraft_doc::{CellAddr, Owner, Resolver, SheetRef};
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::edit::{doc, drop_shape};
use crate::native_common::Dir;
use crate::shapedata::{cell, refused, set as type_value, value_of, with_rows};
use crate::{blank_session, run, snapshot};

/// `ID,Name,Cost` with rows `1,Ann,12`, `2,Bo,20` and `3,Cy,7`.
const COSTS: &str = "ID,Name,Cost\n1,Ann,12\n2,Bo,20\n3,Cy,7\n";
/// The file: the rows in another order, `3` and `2` with other costs, and a row `4`.
const CHANGED: &str = "ID,Name,Cost\n1,Ann,12\n3,Cy,9\n2,Bo,21\n4,Di,5\n";

/// A session with `costs.csv` imported from a scratch folder.
struct Costs {
    s: Session,
    dir: Dir,
    set: u32,
}

fn number_of(value: &Value) -> u32 {
    u32::try_from(value.as_u64().unwrap()).unwrap()
}

/// `text` written as `name` in the folder and imported with the key `key`; the id of the data set.
fn import(s: &mut Session, dir: &Dir, name: &str, text: &str, key: Value) -> u32 {
    let path = dir.write(name, text.as_bytes());
    number_of(&run(s, "data.import", json!({"kind": "csv", "path": path, "key": key}))["set"])
}

fn costs_keyed(key: Value) -> Costs {
    let dir = Dir::new();
    let mut s = blank_session();
    let set = import(&mut s, &dir, "costs.csv", COSTS, key);
    Costs { s, dir, set }
}

fn costs() -> Costs {
    costs_keyed(json!(["ID"]))
}

impl Costs {
    /// Writes `text` in place of the file.
    fn file(&self, text: &str) {
        self.dir.write("costs.csv", text.as_bytes());
    }

    fn rect(&mut self, x: f64) -> u32 {
        drop_shape(&mut self.s, "rectangle", x, 4.0)
    }

    fn link(&mut self, row: u32, shape: u32) {
        run(&mut self.s, "data.link", json!({"set": self.set, "row": row, "shapes": [shape]}));
    }

    /// Three rectangles linked to rows 1, 2 and 3.
    fn three_linked(&mut self) -> (u32, u32, u32) {
        let (a, b, c) = (self.rect(2.0), self.rect(5.0), self.rect(8.0));
        self.link(1, a);
        self.link(2, b);
        self.link(3, c);
        (a, b, c)
    }

    /// A rectangle linked to row `row`.
    fn linked(&mut self, row: u32) -> u32 {
        let shape = self.rect(2.0);
        self.link(row, shape);
        shape
    }

    fn refresh(&mut self) -> Value {
        run(&mut self.s, "data.refresh", json!({}))
    }

    fn rows(&mut self) -> Vec<(u32, Vec<String>)> {
        rows(&mut self.s, self.set)
    }

    /// The rows by their ids, and what their `ID` column holds.
    fn ids(&mut self) -> Vec<(u32, String)> {
        self.rows().into_iter().map(|(id, values)| (id, values[0].clone())).collect()
    }
}

fn rows(s: &mut Session, set: u32) -> Vec<(u32, Vec<String>)> {
    let answer = run(s, "data.rows", json!({"set": set}));
    let list = answer["rows"].as_array().unwrap();
    list.iter()
        .map(|r| (number_of(&r["id"]), r["values"].as_array().unwrap().iter().map(|v| v.as_str().unwrap_or_default().to_owned()).collect()))
        .collect()
}

fn row(id: u32, values: [&str; 3]) -> (u32, Vec<String>) {
    (id, values.iter().map(|v| (*v).to_owned()).collect())
}

/// The shapes linked to row `row` of the set.
fn linked_to(s: &mut Session, set: u32, row: u32) -> Vec<u32> {
    let answer = run(s, "data.rows", json!({"set": set}));
    let list = answer["rows"].as_array().unwrap();
    let Some(found) = list.iter().find(|r| r["id"] == json!(row)) else { return Vec::new() };
    found["shapes"].as_array().unwrap().iter().map(|x| number_of(&x["shape"])).collect()
}

fn cost(s: &Session, shape: u32) -> String {
    value_of(s, shape, "_VisDM_Cost", "Value").unwrap()
}

fn linked_flag(s: &Session, shape: u32) -> String {
    value_of(s, shape, "_VisDM_Cost", "DataLinked").unwrap()
}

/// What `data.conflicts` lists, with the names the Refresh Conflicts list shows.
fn named_conflicts(s: &mut Session) -> Vec<Value> {
    run(s, "data.conflicts", json!({}))["conflicts"].as_array().unwrap().clone()
}

/// What `data.conflicts` lists, without those names.
fn conflicts(s: &mut Session) -> Vec<Value> {
    let mut listed = named_conflicts(s);
    for conflict in &mut listed {
        let map = conflict.as_object_mut().unwrap();
        for key in ["set_name", "page_name", "shape_name"] {
            assert!(map.remove(key).is_some(), "{key} is in the answer");
        }
    }
    listed
}

fn deleted_row(set: u32, shape: u32, row: u32) -> Value {
    json!({"set": set, "page": 1, "shape": shape, "row": row, "kind": "deleted_row", "rows": []})
}

fn repeated_row(set: u32, shape: u32, row: u32, candidates: &[u32]) -> Value {
    json!({"set": set, "page": 1, "shape": shape, "row": row, "kind": "repeated_row", "rows": candidates})
}

fn steps(s: &Session) -> usize {
    snapshot(s).undo_steps
}

fn undo_name(s: &Session) -> Option<String> {
    snapshot(s).next_undo
}

fn number(s: &Session, id: u32, name: &str) -> f64 {
    let d = doc(s);
    let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap());
    let found = Resolver::new(d).resolve(&sheet, &CellAddr::direct(name));
    found.and_then(|f| f.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number())).unwrap()
}

fn exists(s: &Session, id: u32) -> bool {
    doc(s).find_shape(Owner::Page(1), id).is_some()
}

// ------------------------------------------------------------------------------------------------------------ matching the rows

#[test]
fn a_row_keeps_its_id_by_its_key_though_the_file_changes_its_order() {
    let mut c = costs();
    let b = c.linked(2);
    let before = (c.rows(), steps(&c.s));
    c.file(CHANGED);
    let answer = c.refresh();
    assert_eq!(answer["changed"], json!(true));
    let result = &answer["results"][0];
    assert_eq!(
        (result["status"].as_str(), result["added"].clone(), result["removed"].clone(), result["conflicts"].clone(), result["shapes"].clone()),
        (Some("completed"), json!(1), json!(0), json!(0), json!(1))
    );
    assert_eq!(c.rows(), [row(1, ["1", "Ann", "12"]), row(3, ["3", "Cy", "9"]), row(2, ["2", "Bo", "21"]), row(4, ["4", "Di", "5"])]);
    assert_eq!(cost(&c.s, b), "21", "matching by place would give 9");
    assert_eq!(linked_to(&mut c.s, c.set, 2), [b]);
    assert_eq!((steps(&c.s), undo_name(&c.s).as_deref()), (before.1 + 1, Some("Refresh Data")));
    run(&mut c.s, "edit.undo", json!({}));
    assert_eq!(c.rows(), before.0);
    assert_eq!(cost(&c.s, b), "20");
}

#[test]
fn by_row_order_the_nth_row_of_the_file_is_row_n() {
    let mut c = costs_keyed(json!("row_order"));
    let b = c.linked(2);
    c.file(CHANGED);
    let result = c.refresh()["results"][0].clone();
    assert_eq!((result["added"].clone(), result["removed"].clone()), (json!(1), json!(0)));
    assert_eq!(c.rows(), [row(1, ["1", "Ann", "12"]), row(2, ["3", "Cy", "9"]), row(3, ["2", "Bo", "21"]), row(4, ["4", "Di", "5"])]);
    assert_eq!(cost(&c.s, b), "9");
}

#[test]
fn by_row_order_a_shorter_file_leaves_the_shape_of_the_last_row_in_conflict() {
    let mut c = costs_keyed(json!("row_order"));
    let (_, _, last) = c.three_linked();
    c.file("ID,Name,Cost\n1,Ann,12\n3,Cy,7\n");
    c.refresh();
    assert_eq!(conflicts(&mut c.s), [deleted_row(c.set, last, 3)]);
    // The file has a third row again: it is row 3, and the shape is linked to it.
    c.file("ID,Name,Cost\n1,Ann,12\n3,Cy,7\n4,Di,5\n");
    c.refresh();
    assert!(conflicts(&mut c.s).is_empty());
    assert_eq!((linked_to(&mut c.s, c.set, 3), cost(&c.s, last)), (vec![last], "5".to_owned()));
}

#[test]
fn a_row_id_of_a_row_that_went_is_never_given_again() {
    let mut c = costs();
    c.file("ID,Name,Cost\n1,Ann,12\n2,Bo,20\n");
    c.refresh();
    assert_eq!(c.ids(), [(1, "1".to_owned()), (2, "2".to_owned())]);
    c.file("ID,Name,Cost\n1,Ann,12\n2,Bo,20\n5,Ed,1\n");
    c.refresh();
    assert_eq!(c.ids(), [(1, "1".to_owned()), (2, "2".to_owned()), (4, "5".to_owned())]);
    c.file("ID,Name,Cost\n1,Ann,12\n2,Bo,20\n6,Flo,2\n");
    c.refresh();
    assert_eq!(c.ids(), [(1, "1".to_owned()), (2, "2".to_owned()), (5, "6".to_owned())]);
}

#[test]
fn the_rows_left_out_at_import_stay_out_and_a_new_row_is_kept() {
    let dir = Dir::new();
    let mut s = blank_session();
    let path = dir.write("costs.csv", COSTS.as_bytes());
    let set = number_of(&run(&mut s, "data.import", json!({"kind": "csv", "path": path, "key": ["ID"], "filter": [1, 3]}))["set"]);
    dir.write("costs.csv", b"ID,Name,Cost\n1,Ann,12\n2,Bo,20\n3,Cy,7\n4,Di,5\n");
    run(&mut s, "data.refresh", json!({}));
    assert_eq!(rows(&mut s, set), [row(1, ["1", "Ann", "12"]), row(2, ["3", "Cy", "7"]), row(3, ["4", "Di", "5"])]);
    // Another key tells the same rows apart: Bo stays out.
    run(&mut s, "data.configure_refresh", json!({"set": set, "key": ["Name"]}));
    run(&mut s, "data.refresh", json!({}));
    assert_eq!(rows(&mut s, set).len(), 3);
    assert!(rows(&mut s, set).iter().all(|(_, values)| values[1] != "Bo"));
}

#[test]
fn a_column_gone_from_the_file_reads_blank_with_a_note_and_a_new_one_is_not_added() {
    let mut c = costs();
    let b = c.linked(2);
    c.file("ID,Title,Cost\n1,Ann,12\n2,Bo,30\n3,Cy,7\n");
    let result = c.refresh()["results"][0].clone();
    assert_eq!(result["status"], json!("completed"));
    assert!(result["notes"][0].as_str().unwrap().contains("Name"), "{result}");
    assert_eq!(c.rows()[1], row(2, ["2", "", "30"]));
    assert_eq!(value_of(&c.s, b, "_VisDM_Name", "Value").as_deref(), Some(""));
    assert_eq!(cost(&c.s, b), "30");
}

#[test]
fn a_file_without_the_key_column_is_not_taken() {
    let mut c = costs();
    c.linked(2);
    c.file("Number,Name,Cost\n1,Ann,12\n");
    let before = (c.rows(), steps(&c.s));
    let answer = c.refresh();
    assert_eq!(answer["changed"], json!(false));
    assert_eq!(answer["results"][0]["status"], json!("failed"));
    assert!(answer["results"][0]["reason"].as_str().unwrap().contains("\"ID\""), "{answer}");
    assert_eq!((c.rows(), steps(&c.s)), before);
}

#[test]
fn a_file_that_is_gone_fails_its_set_and_the_others_still_refresh() {
    let mut c = costs();
    let parts = import(&mut c.s, &c.dir, "parts.csv", "Part,Count\nbolt,4\n", json!(["Part"]));
    std::fs::remove_file(c.dir.path("parts.csv")).unwrap();
    c.file(CHANGED);
    let answer = c.refresh();
    assert_eq!(answer["changed"], json!(true));
    assert_eq!((answer["results"][0]["set"].clone(), answer["results"][0]["status"].clone()), (json!(c.set), json!("completed")));
    assert_eq!((answer["results"][1]["set"].clone(), answer["results"][1]["status"].clone()), (json!(parts), json!("failed")));
    assert!(answer["results"][1]["reason"].as_str().unwrap().contains("no such file"), "{answer}");
    assert_eq!(rows(&mut c.s, parts), [(1, vec!["bolt".to_owned(), "4".to_owned()])]);
    assert_eq!(c.rows().len(), 4);
}

#[test]
fn the_bytes_of_a_file_are_read_instead_of_the_file() {
    let mut c = costs();
    std::fs::remove_file(c.dir.path("costs.csv")).unwrap();
    let bytes = base64::engine::general_purpose::STANDARD.encode(CHANGED);
    assert!(refused(&mut c.s, "data.refresh", json!({"bytes": bytes})).contains("`sets`"));
    let answer = run(&mut c.s, "data.refresh", json!({"sets": [c.set], "bytes": bytes}));
    assert_eq!(answer["results"][0]["status"], json!("completed"));
    assert_eq!(c.rows().len(), 4);
}

// ------------------------------------------------------------------------------------------------------------ which fields a refresh writes

#[test]
fn what_a_person_typed_stays_unless_the_set_overwrites() {
    let mut c = costs();
    let b = c.linked(2);
    type_value(&mut c.s, b, "_VisDM_Cost", "99");
    assert_eq!(linked_flag(&c.s, b), "0");
    c.file("ID,Name,Cost\n1,Ann,12\n2,Bo,30\n3,Cy,7\n");
    c.refresh();
    assert_eq!(cost(&c.s, b), "99");
    // The field typed on is the only one that stays: the others are linked.
    assert_eq!(c.rows()[1], row(2, ["2", "Bo", "30"]));
    run(&mut c.s, "data.configure_refresh", json!({"set": c.set, "overwrite": true}));
    c.refresh();
    assert_eq!((cost(&c.s, b), linked_flag(&c.s, b)), ("30".to_owned(), "1".to_owned()));
}

#[test]
fn a_guarded_field_is_never_written_and_a_setatref_one_writes_the_cell_it_names() {
    let mut c = costs();
    let (guarded, passing) = (c.rect(2.0), c.rect(5.0));
    with_rows(&mut c.s, guarded, &[("_VisDM_Cost", &[("Label", "Cost"), ("Type", "2"), ("Value", "=GUARD(5)")])]);
    with_rows(&mut c.s, passing, &[("_VisDM_Cost", &[("Label", "Cost"), ("Type", "2"), ("Value", "=SETATREF(Width)")])]);
    c.link(3, guarded);
    c.link(1, passing);
    c.file("ID,Name,Cost\n1,Ann,2\n2,Bo,20\n3,Cy,8\n");
    let before = cell(&c.s, guarded, "_VisDM_Cost", "Value");
    c.refresh();
    assert_eq!(cell(&c.s, guarded, "_VisDM_Cost", "Value"), before);
    assert_eq!(number(&c.s, passing, "Width"), 2.0);
    run(&mut c.s, "data.configure_refresh", json!({"set": c.set, "overwrite": true}));
    c.refresh();
    assert_eq!(cell(&c.s, guarded, "_VisDM_Cost", "Value"), before, "not with overwrite either");
}

#[test]
fn a_linked_shape_on_a_locked_layer_is_refreshed_like_any_other() {
    // Census: a linked shape on a layer with Lock ticked took the new value, with no message and no conflict, in the one step "Refresh Data" (owner's: follow
    // the census).
    let mut c = costs();
    let (a, b, _) = c.three_linked();
    run(&mut c.s, "layer.add", json!({"name": "Frozen"}));
    run(&mut c.s, "layer.assign", json!({"ids": [b], "layers": ["Frozen"]}));
    run(&mut c.s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    c.file("ID,Name,Cost\n1,Ann,13\n2,Bo,99\n3,Cy,7\n");
    let before = steps(&c.s);
    let result = c.refresh()["results"][0].clone();
    assert_eq!((cost(&c.s, a), cost(&c.s, b), linked_flag(&c.s, b)), ("13".to_owned(), "99".to_owned(), "1".to_owned()));
    assert_eq!((result["status"].clone(), result["shapes"].clone(), result["conflicts"].clone()), (json!("completed"), json!(3), json!(0)));
    assert!(result.get("locked").is_none() && result.get("notes").is_none(), "no count of shapes passed over and no message: {result}");
    assert!(conflicts(&mut c.s).is_empty());
    assert_eq!((steps(&c.s), undo_name(&c.s).as_deref()), (before + 1, Some("Refresh Data")));
}

// ------------------------------------------------------------------------------------------------------------ conflicts

#[test]
fn a_shape_whose_row_went_is_listed_and_keep_shape_ends_it_and_undo_brings_it_back() {
    let mut c = costs();
    let (_, b, _) = c.three_linked();
    c.file("ID,Name,Cost\n1,Ann,12\n3,Cy,7\n");
    let result = c.refresh()["results"][0].clone();
    assert_eq!((result["removed"].clone(), result["conflicts"].clone()), (json!(1), json!(1)));
    assert_eq!(conflicts(&mut c.s), [deleted_row(c.set, b, 2)]);
    assert_eq!((cost(&c.s, b), linked_flag(&c.s, b)), ("20".to_owned(), "1".to_owned()));
    let before = steps(&c.s);
    let answer = run(&mut c.s, "data.resolve", json!({"set": c.set, "shape": b, "action": "keep"}));
    assert_eq!((answer["resolved"].clone(), answer["conflicts"].clone()), (json!([{"page": 1, "shape": b}]), json!(0)));
    assert_eq!((cost(&c.s, b), linked_flag(&c.s, b)), ("20".to_owned(), "0".to_owned()));
    assert!(conflicts(&mut c.s).is_empty());
    // Census ask 3: Undo after Keep Shape offers "Delete Conflict".
    assert_eq!((steps(&c.s), undo_name(&c.s).as_deref()), (before + 1, Some("Delete Conflict")));
    run(&mut c.s, "edit.undo", json!({}));
    assert_eq!(conflicts(&mut c.s), [deleted_row(c.set, b, 2)]);
    assert_eq!(linked_flag(&c.s, b), "1");
}

#[test]
fn a_refresh_of_the_census_reading_keeps_a_typed_value_lists_the_removed_row_and_leaves_the_new_row_unlinked() {
    // Census ask 3 (refresh half, read 2026-12-11): three shapes linked to rows 1 to 3, a value typed on the second; the file then has row 2's cost changed, row 3 removed and a row 4
    // added. The typed value stays while the window's row holds the file's, rows 1 and 2 stay linked, row 4 is not linked and the shape of row 3 is listed.
    let mut c = costs();
    let (a, b, d) = c.three_linked();
    type_value(&mut c.s, b, "_VisDM_Cost", "99");
    c.file("ID,Name,Cost\n1,Ann,12\n2,Bo,25\n4,Di,5\n");
    let result = c.refresh()["results"][0].clone();
    assert_eq!(result["status"], json!("completed"), "no security notice: the person picked the file");
    assert_eq!((result["added"].clone(), result["removed"].clone(), result["conflicts"].clone()), (json!(1), json!(1), json!(1)));
    assert_eq!(cost(&c.s, b), "99");
    assert_eq!(c.rows(), [row(1, ["1", "Ann", "12"]), row(2, ["2", "Bo", "25"]), row(4, ["4", "Di", "5"])]);
    let set = c.set;
    assert_eq!(
        [1, 2, 4].map(|id| linked_to(&mut c.s, set, id)),
        [vec![a], vec![b], Vec::<u32>::new()],
        "rows 1 and 2 stay linked and the new row is not"
    );
    assert_eq!(conflicts(&mut c.s), [deleted_row(set, d, 3)]);
    // The next row is 5, and row 3's id is not given again.
    assert_eq!(doc(&c.s).data_sets.get(set).unwrap().next_row_id(), 5);
}

#[test]
fn the_conflict_list_gives_the_names_of_the_data_set_the_shape_and_its_page() {
    // Census ask 3: the Refresh Conflicts list shows the data set and the shape (`Data: Rectangle.3`) under the page's name (`Page-1`).
    let mut c = costs();
    let (_, _, d) = c.three_linked();
    c.file("ID,Name,Cost\n1,Ann,12\n2,Bo,20\n");
    c.refresh();
    let listed = named_conflicts(&mut c.s);
    assert_eq!(listed.len(), 1);
    let page_name = doc(&c.s).page(1).unwrap().name.to_string();
    let shape = {
        let doc = doc(&c.s);
        let shape = doc.shape(&doc.find_shape(Owner::Page(1), d).unwrap()).unwrap();
        let named = shape.name.as_deref().filter(|n| !n.is_empty()).or_else(|| shape.name_u.as_deref().filter(|n| !n.is_empty()));
        named.map_or_else(|| format!("Sheet.{d}"), str::to_owned)
    };
    assert!(!page_name.is_empty() && !shape.is_empty());
    assert_eq!(listed[0]["set_name"], json!("costs"));
    assert_eq!(listed[0]["page_name"], json!(page_name));
    assert_eq!(listed[0]["shape_name"], json!(shape));
}

#[test]
fn a_conflict_stays_until_it_is_resolved_and_undo_of_the_refresh_takes_it_away() {
    let mut c = costs();
    let (_, b, _) = c.three_linked();
    c.file("ID,Name,Cost\n1,Ann,12\n3,Cy,7\n");
    c.refresh();
    // A second refresh still lists it.
    c.refresh();
    assert_eq!(conflicts(&mut c.s), [deleted_row(c.set, b, 2)]);
    run(&mut c.s, "edit.undo", json!({}));
    run(&mut c.s, "edit.undo", json!({}));
    assert!(conflicts(&mut c.s).is_empty());
    assert_eq!(linked_to(&mut c.s, c.set, 2), [b]);
}

#[test]
fn delete_shape_deletes_the_shape_asked_and_delete_all_deletes_every_one_listed_in_one_step() {
    let mut c = costs();
    let (a, b, last) = c.three_linked();
    let twin = c.rect(10.0);
    c.link(2, twin);
    c.file("ID,Name,Cost\n3,Cy,7\n");
    c.refresh();
    assert_eq!(conflicts(&mut c.s).len(), 3);
    run(&mut c.s, "data.resolve", json!({"set": c.set, "shape": b, "action": "delete"}));
    assert!(!exists(&c.s, b));
    assert!(exists(&c.s, twin), "only the shape asked");
    let before = steps(&c.s);
    let answer = run(&mut c.s, "data.resolve", json!({"set": c.set, "action": "delete"}));
    assert_eq!(answer["conflicts"], json!(0));
    assert!(!exists(&c.s, a) && !exists(&c.s, twin) && exists(&c.s, last));
    assert_eq!(steps(&c.s), before + 1);
    run(&mut c.s, "edit.undo", json!({}));
    assert!(exists(&c.s, a) && exists(&c.s, twin));
    assert_eq!(conflicts(&mut c.s).len(), 2);
}

#[test]
fn keep_all_keeps_every_shape_listed_in_one_step() {
    let mut c = costs();
    let (a, b, _) = c.three_linked();
    c.file("ID,Name,Cost\n3,Cy,7\n");
    c.refresh();
    let before = steps(&c.s);
    let answer = run(&mut c.s, "data.resolve", json!({"set": c.set, "action": "keep"}));
    assert_eq!(answer["resolved"], json!([{"page": 1, "shape": a}, {"page": 1, "shape": b}]));
    assert_eq!((linked_flag(&c.s, a), linked_flag(&c.s, b)), ("0".to_owned(), "0".to_owned()));
    assert_eq!(steps(&c.s), before + 1);
    assert_eq!(undo_name(&c.s).as_deref(), Some("Delete Conflict"));
}

/// Two rows with `ID` 1, the others as before.
const TWICE: &str = "ID,Name,Cost\n1,Ann,12\n1,Amy,13\n2,Bo,20\n3,Cy,7\n";

#[test]
fn rows_with_one_key_put_the_shape_in_conflict_and_select_matching_row_links_the_one_picked() {
    let mut c = costs();
    let (a, _, _) = c.three_linked();
    c.file(TWICE);
    c.refresh();
    assert_eq!(conflicts(&mut c.s), [repeated_row(c.set, a, 1, &[1, 4])]);
    assert_eq!(cost(&c.s, a), "12", "the shape keeps its values until a row is picked");
    assert!(refused(&mut c.s, "data.resolve", json!({"set": c.set, "shape": a, "action": "keep"})).contains("cannot be told"));
    assert!(refused(&mut c.s, "data.resolve", json!({"set": c.set, "shape": a, "action": "row", "row": 2})).contains("row 2"));
    let before = steps(&c.s);
    run(&mut c.s, "data.resolve", json!({"set": c.set, "shape": a, "action": "row", "row": 4}));
    assert_eq!((cost(&c.s, a), linked_to(&mut c.s, c.set, 4)), ("13".to_owned(), vec![a]));
    assert!(conflicts(&mut c.s).is_empty());
    assert_eq!(steps(&c.s), before + 1);
    run(&mut c.s, "edit.undo", json!({}));
    assert_eq!(conflicts(&mut c.s), [repeated_row(c.set, a, 1, &[1, 4])]);
    assert_eq!(cost(&c.s, a), "12");
}

#[test]
fn picking_the_row_a_shape_has_already_gives_it_that_rows_values() {
    let mut c = costs();
    let a = c.linked(1);
    c.file("ID,Name,Cost\n1,Ann,14\n1,Amy,13\n");
    c.refresh();
    run(&mut c.s, "data.resolve", json!({"set": c.set, "shape": a, "action": "row", "row": 1}));
    assert_eq!(cost(&c.s, a), "14");
    assert!(conflicts(&mut c.s).is_empty());
}

#[test]
fn ignore_all_unlinks_the_shapes_and_keeps_their_values_and_both_rows() {
    let mut c = costs();
    let (a, b, _) = c.three_linked();
    c.file(TWICE);
    c.refresh();
    let before = steps(&c.s);
    run(&mut c.s, "data.resolve", json!({"set": c.set, "action": "ignore_all"}));
    assert!(conflicts(&mut c.s).is_empty());
    assert!(linked_to(&mut c.s, c.set, 1).is_empty());
    assert_eq!((cost(&c.s, a), linked_flag(&c.s, a)), ("12".to_owned(), "0".to_owned()));
    assert_eq!(c.rows().len(), 4);
    assert_eq!(linked_to(&mut c.s, c.set, 2), [b], "a shape with no conflict keeps its link");
    assert_eq!(steps(&c.s), before + 1);
}

#[test]
fn key_values_that_repeat_at_import_are_conflicts_at_the_first_refresh() {
    let dir = Dir::new();
    let mut s = blank_session();
    let set = import(&mut s, &dir, "twice.csv", "ID,Name,Cost\n1,Ann,12\n1,Amy,13\n", json!(["ID"]));
    let a = drop_shape(&mut s, "rectangle", 2.0, 4.0);
    run(&mut s, "data.link", json!({"set": set, "row": 1, "shapes": [a]}));
    run(&mut s, "data.refresh", json!({}));
    assert_eq!(conflicts(&mut s), [repeated_row(set, a, 1, &[1, 2])]);
}

#[test]
fn a_shape_linked_by_hand_is_no_longer_in_conflict() {
    let mut c = costs();
    let (_, b, _) = c.three_linked();
    c.file("ID,Name,Cost\n1,Ann,12\n3,Cy,7\n");
    c.refresh();
    c.link(3, b);
    assert!(conflicts(&mut c.s).is_empty());
}

#[test]
fn a_resolve_that_has_nothing_to_resolve_says_so() {
    let mut c = costs();
    let (a, _, _) = c.three_linked();
    for params in [
        json!({"set": c.set, "action": "keep"}),
        json!({"set": c.set, "action": "delete", "shape": a}),
        json!({"set": c.set, "action": "ignore_all"}),
        json!({"set": c.set, "action": "row", "shape": a}),
        json!({"set": c.set, "action": "ignore_all", "shape": a}),
        json!({"set": c.set, "action": "keep", "row": 1}),
        json!({"set": c.set, "action": "forget"}),
        json!({"set": 9, "action": "keep"}),
    ] {
        refused(&mut c.s, "data.resolve", params);
    }
}

// ------------------------------------------------------------------------------------------------------------ trust

/// The drawing of `c`, saved as `name` and opened in a session that picked no file.
fn reopened(c: &mut Costs, name: &str) -> Session {
    let drawing = c.dir.path(name);
    run(&mut c.s, "file.save_as", json!({"path": drawing}));
    let mut other = blank_session();
    run(&mut other, "file.open", json!({"path": drawing}));
    other
}

#[test]
fn a_file_the_person_did_not_pick_in_this_session_is_read_only_with_their_yes() {
    let mut c = costs();
    let b = c.linked(2);
    let mut other = reopened(&mut c, "drawing.diacraft");
    c.file(CHANGED);
    let status = run(&mut other, "data.refresh_status", json!({}));
    assert_eq!(status["sets"][0]["trusted"], json!(false));
    let (document, count) = (snapshot(&other).document, steps(&other));
    let answer = run(&mut other, "data.refresh", json!({}));
    assert_eq!(answer["changed"], json!(false));
    assert_eq!(answer["results"][0]["status"], json!("needs_trust"));
    assert_eq!(answer["results"][0]["path"], json!(c.dir.path("costs.csv")));
    assert_eq!((snapshot(&other).document, steps(&other)), (document, count));
    let answer = run(&mut other, "data.refresh", json!({"trust": true}));
    assert_eq!(answer["results"][0]["status"], json!("completed"));
    assert_eq!(cost(&other, b), "21");
    // The yes holds for the rest of the session.
    c.file(COSTS);
    let answer = run(&mut other, "data.refresh", json!({}));
    assert_eq!(answer["results"][0]["status"], json!("completed"));
}

#[test]
fn a_yes_for_one_data_set_is_not_one_for_another() {
    let mut c = costs();
    let parts = import(&mut c.s, &c.dir, "parts.csv", "Part,Count\nbolt,4\n", json!(["Part"]));
    let mut other = reopened(&mut c, "two.diacraft");
    let answer = run(&mut other, "data.refresh", json!({"trust": [parts]}));
    assert_eq!(answer["results"][0]["status"], json!("needs_trust"));
    assert_eq!(answer["results"][1]["status"], json!("completed"));
    for wrong in [json!("yes"), json!(["a"]), json!([])] {
        refused(&mut other, "data.refresh", json!({"trust": wrong}));
    }
}

// ------------------------------------------------------------------------------------------------------------ settings and sources

#[test]
fn configure_refresh_is_one_step_and_nothing_when_nothing_changes() {
    let mut c = costs();
    let before = steps(&c.s);
    let answer = run(&mut c.s, "data.configure_refresh", json!({"set": c.set, "interval": 5, "overwrite": true, "key": "row_order"}));
    assert_eq!(answer["changed"], json!(true));
    let set = &answer["sets"][0];
    assert_eq!(
        (set["settings"]["interval"].clone(), set["settings"]["overwrite"].clone(), set["key"].clone()),
        (json!(5), json!(true), json!({"by": "row_order"}))
    );
    // Census: Undo after Change Data Source offers "Configure Data Refresh".
    assert_eq!((steps(&c.s), undo_name(&c.s).as_deref()), (before + 1, Some("Configure Data Refresh")));
    let again = run(&mut c.s, "data.configure_refresh", json!({"set": c.set, "interval": 5}));
    assert_eq!((again["changed"].clone(), steps(&c.s)), (json!(false), before + 1));
    run(&mut c.s, "edit.undo", json!({}));
    assert_eq!(c.rows().len(), 3);
}

#[test]
fn configure_refresh_refuses_what_it_cannot_do() {
    let mut c = costs();
    let set = c.set;
    for (params, said) in [
        (json!({"set": set}), "at least one"),
        (json!({"set": set, "interval": 1441}), "1440"),
        (json!({"set": set, "key": ["Colour"]}), "Colour"),
        (json!({"set": set, "key": []}), "at least one column"),
        (json!({"set": set, "key": ["ID", "ID"]}), "ID"),
        (json!({"set": set, "source": "costs.csv"}), "`source`"),
        (json!({"set": set, "source": {"kind": "csv", "path": "x.csv", "sheet": 1}}), "`source`"),
        (json!({"set": set, "source": {"kind": "csv", "path": c.dir.path("no.csv")}}), "no such file"),
        (json!({"set": 9, "interval": 1}), "9"),
    ] {
        let why = refused(&mut c.s, "data.configure_refresh", params.clone());
        assert!(why.contains(said), "{params}: {why}");
    }
    c.s.edit("test: a key that cannot change", |d| {
        Arc::make_mut(&mut d.data_sets).get_mut(set).unwrap().settings_mut().options = OPTION_KEY_FIXED;
        Ok(())
    })
    .unwrap();
    for params in [json!({"set": set, "key": "row_order"}), json!({"set": set, "overwrite": true})] {
        refused(&mut c.s, "data.configure_refresh", params);
    }
    run(&mut c.s, "data.configure_refresh", json!({"set": set, "interval": 3}));
}

#[test]
fn change_data_source_records_the_new_file_and_the_next_refresh_reads_it_keeping_links_by_key() {
    let mut c = costs();
    let b = c.linked(2);
    let path = c.dir.write("new.csv", b"ID,Name,Cost,Extra\n3,Cy,7,x\n2,Bob,22,y\n");
    let before = c.rows();
    let answer = run(&mut c.s, "data.configure_refresh", json!({"set": c.set, "source": {"kind": "csv", "path": path}}));
    assert_eq!(answer["sets"][0]["source"]["path"], json!(path));
    assert_eq!(c.rows(), before, "the rows change at the next refresh");
    let result = c.refresh()["results"][0].clone();
    assert_eq!((result["status"].clone(), result["removed"].clone()), (json!("completed"), json!(1)));
    assert_eq!(c.rows(), [row(3, ["3", "Cy", "7"]), row(2, ["2", "Bob", "22"])]);
    assert_eq!(cost(&c.s, b), "22");
    let missing = c.dir.write("other.csv", b"Number,Name,Cost\n1,Ann,1\n");
    let why = refused(&mut c.s, "data.configure_refresh", json!({"set": c.set, "source": {"kind": "csv", "path": missing}}));
    assert!(why.contains("\"ID\""), "{why}");
}

#[test]
fn a_set_that_takes_no_part_in_a_refresh_is_left_out() {
    let mut c = costs();
    let set = c.set;
    c.s.edit("test: not in the window", |d| {
        Arc::make_mut(&mut d.data_sets).get_mut(set).unwrap().settings_mut().options = OPTION_NOT_IN_WINDOW;
        Ok(())
    })
    .unwrap();
    assert_eq!(c.refresh()["results"], json!([]));
    let answer = run(&mut c.s, "data.refresh", json!({"sets": [set]}));
    assert_eq!(answer["results"][0]["status"], json!("skipped"));
}

#[test]
fn a_data_set_is_due_when_its_minutes_have_passed_and_not_again_after_a_try() {
    let dir = Dir::new();
    let mut s = blank_session();
    let start = 1_800_000_000;
    s.pin_clock(Some(start));
    let set = import(&mut s, &dir, "costs.csv", COSTS, json!(["ID"]));
    let due = |s: &mut Session| run(s, "data.refresh_status", json!({}))["due"].clone();
    assert_eq!(due(&mut s), json!([]), "no interval");
    run(&mut s, "data.configure_refresh", json!({"set": set, "interval": 5}));
    s.pin_clock(Some(start + 299));
    assert_eq!(due(&mut s), json!([]));
    s.pin_clock(Some(start + 300));
    assert_eq!(due(&mut s), json!([set]));
    run(&mut s, "data.refresh", json!({}));
    assert_eq!(due(&mut s), json!([]));
    // A refresh that fails is tried again only after the interval.
    std::fs::remove_file(dir.path("costs.csv")).unwrap();
    s.pin_clock(Some(start + 600));
    assert_eq!(due(&mut s), json!([set]));
    run(&mut s, "data.refresh", json!({}));
    assert_eq!(due(&mut s), json!([]));
    s.pin_clock(Some(start + 900));
    assert_eq!(due(&mut s), json!([set]));
}

#[test]
fn show_refresh_data_on_open_is_kept_with_the_drawing_and_is_no_undo_step() {
    let mut c = costs();
    let before = steps(&c.s);
    let answer = run(&mut c.s, "data.view", json!({"refresh_on_open": true}));
    assert_eq!((answer["changed"].clone(), answer["refresh_on_open"].clone(), steps(&c.s)), (json!(true), json!(true), before));
    // Save As writes a .diacraft file, a VSDX file and an .odg package (it does not write a flat .fodg).
    for name in ["on.diacraft", "on.vsdx", "on.odg"] {
        let mut other = reopened(&mut c, name);
        assert_eq!(run(&mut other, "data.refresh_status", json!({}))["refresh_on_open"], json!(true), "{name}");
    }
    run(&mut c.s, "data.view", json!({"refresh_on_open": false}));
    let mut other = reopened(&mut c, "off.vsdx");
    assert_eq!(run(&mut other, "data.refresh_status", json!({}))["refresh_on_open"], json!(false));
}

// ------------------------------------------------------------------------------------------------------------ Autolink After Refresh

#[test]
fn autolink_after_refresh_links_the_new_rows_by_the_pairs_of_the_last_link_data() {
    let dir = Dir::new();
    let mut s = blank_session();
    let set = import(&mut s, &dir, "parts.csv", "Code,Cost\nA-1,1\n", json!(["Code"]));
    let (a, b) = (drop_shape(&mut s, "rectangle", 2.0, 4.0), drop_shape(&mut s, "rectangle", 5.0, 4.0));
    for (id, text) in [(a, "A-1"), (b, "A-2")] {
        run(&mut s, "shape.set_text", json!({"id": id, "text": text}));
    }
    let answer = run(&mut s, "data.refresh", json!({"autolink": true}));
    assert_eq!(answer["results"][0]["needs_rules"], json!(true), "{answer}");
    run(&mut s, "data.autolink", json!({"set": set, "rules": [{"column": "Code", "to": "text"}]}));
    dir.write("parts.csv", b"Code,Cost\nA-1,1\nA-2,5\n");
    let before = steps(&s);
    let answer = run(&mut s, "data.refresh", json!({"autolink": true}));
    assert_eq!(answer["results"][0]["linked"], json!([b]));
    assert_eq!(cost(&s, b), "5");
    assert_eq!(steps(&s), before + 1);
    run(&mut s, "edit.undo", json!({}));
    assert!(linked_to(&mut s, set, 2).is_empty());
}
