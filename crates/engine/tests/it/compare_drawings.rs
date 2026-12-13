//! Compare Drawings, `drawing.compare` and the walk behind it.
//!
//! Fixture **A** is a page with a rectangle (Shape Data `Cost` 5, text `Start`), an ellipse (text `End`) and a connector glued from the first to the second; fixture **B** is A saved
//! and edited: the rectangle moved one inch right, `Cost` set to 7, the ellipse's text `Done`, a triangle added, the connector deleted and the page renamed `Flow`. Every drawing is
//! made by the commands a person uses, and the files by `file.save_as`.

use diacraft_doc::{Document, RawAttrs};
use diacraft_engine::Session;
use diacraft_engine::diff::{self, Kind, Request};
use serde_json::{Value, json};
use std::sync::Arc;

use crate::edit::{doc, drop_shape, id_of};
use crate::native_common::Dir;
use crate::{blank_session, run, snapshot};

/// What a fixture holds: the ids of its rectangle, ellipse and connector.
struct Fixture {
    rect: u32,
    ellipse: u32,
    connector: u32,
}

/// Fixture A.
fn fixture_a() -> (Session, Fixture) {
    let mut s = blank_session();
    let rect = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    let ellipse = drop_shape(&mut s, "ellipse", 5.0, 2.0);
    run(&mut s, "shape.set_text", json!({"id": rect, "text": "Start"}));
    run(&mut s, "shape.set_text", json!({"id": ellipse, "text": "End"}));
    run(&mut s, "shapedata.define", json!({"id": rect, "fields": [{"label": "Cost", "type": "number", "value": 5}]}));
    let connector = id_of(&run(&mut s, "connector.add", json!({"from": {"id": rect}, "to": {"id": ellipse}})));
    (s, Fixture { rect, ellipse, connector })
}

/// Fixture B from fixture A's own session (`a` is the drawing before the edits, kept as a clone of its model).
fn edited(s: &mut Session, f: &Fixture) -> u32 {
    run(s, "shape.move", json!({"ids": [f.rect], "dx": 1.0, "dy": 0.0, "page": 1}));
    run(s, "shapedata.set", json!({"id": f.rect, "row": "Cost", "value": 7}));
    run(s, "shape.set_text", json!({"id": f.ellipse, "text": "Done"}));
    let triangle = drop_shape(s, "triangle", 5.0, 5.0);
    run(s, "shape.delete", json!({"ids": [f.connector]}));
    run(s, "page.rename", json!({"id": 1, "name": "Flow"}));
    triangle
}

fn versions() -> (Document, Document, Fixture, u32) {
    let (mut s, f) = fixture_a();
    let a = doc(&s).clone();
    let triangle = edited(&mut s, &f);
    let b = doc(&s).clone();
    (a, b, f, triangle)
}

fn kinds(answer: &diff::Answer) -> Vec<(&'static str, Option<u32>)> {
    answer.items.iter().map(|i| (i.kind.id(), i.shape.as_ref().map(|s| s.id))).collect()
}

/// B on view against A: the eight items, in order, with the counts of them and the words of each.
#[test]
fn v2_the_edited_drawing_against_the_original_lists_each_change_once_in_order() {
    let (a, b, f, triangle) = versions();
    let answer = diff::compare(&b, &a, ("B", "A"), &Request::default());
    assert!(!answer.same);
    assert_eq!(
        kinds(&answer),
        vec![
            ("page_renamed", None),
            ("moved", Some(f.rect)),
            ("data", Some(f.rect)),
            ("connections", Some(f.rect)),
            ("text", Some(f.ellipse)),
            ("connections", Some(f.ellipse)),
            ("shape_added", Some(triangle)),
            ("shape_removed", Some(f.connector)),
        ],
        "{:#?}",
        answer.items
    );
    assert_eq!(answer.total, 8);
    assert_eq!(answer.counts.iter().map(|(_, n)| *n).sum::<usize>(), 8);
    assert!(!answer.cut);
    // The page, the cell and the values.
    let renamed = &answer.items[0];
    assert_eq!((renamed.was.as_deref(), renamed.now.as_deref()), (Some("Page-1"), Some("Flow")), "{renamed:?}");
    assert_eq!(renamed.page.as_ref().map(|p| p.name.as_str()), Some("Flow"), "the page is told as this drawing names it");
    let moved = &answer.items[1];
    assert_eq!(moved.item.as_deref(), Some("PinX"));
    assert!(moved.was.as_deref().is_some_and(|w| w.starts_with('2')) && moved.now.as_deref().is_some_and(|w| w.starts_with('3')), "{moved:?}");
    let cost = &answer.items[2];
    assert_eq!((cost.item.as_deref(), cost.was.as_deref(), cost.now.as_deref()), (Some("Prop.Cost"), Some("5"), Some("7")), "{cost:?}");
    assert!(cost.words.contains("Cost: was 5, now 7"), "{}", cost.words);
    let text = &answer.items[4];
    assert_eq!((text.was.as_deref(), text.now.as_deref()), (Some("End"), Some("Done")), "{text:?}");
    // A removed shape stands only in the other drawing.
    let removed = &answer.items[7];
    assert_eq!(removed.other.map(|o| o.shape), Some(Some(f.connector)), "{removed:?}");
    assert!(answer.items[..7].iter().all(|i| i.other.is_none()), "only the removed shape is the other drawing's");
}

/// The direction: this drawing older swaps added and removed and the two values.
#[test]
fn v3_this_drawing_older_swaps_the_direction() {
    let (a, b, f, triangle) = versions();
    let older = Request { this_is_newer: false, ..Request::default() };
    let answer = diff::compare(&b, &a, ("B", "A"), &older);
    let by = |id: u32| {
        answer.items.iter().find(|i| i.shape.as_ref().is_some_and(|s| s.id == id) && matches!(i.kind, Kind::ShapeAdded | Kind::ShapeRemoved))
    };
    assert_eq!(by(triangle).map(|i| i.kind), Some(Kind::ShapeRemoved), "the triangle is only in this, the older drawing");
    assert_eq!(by(f.connector).map(|i| i.kind), Some(Kind::ShapeAdded), "the connector is only in the other, the newer drawing");
    let moved = answer.items.iter().find(|i| i.kind == Kind::Moved).expect("a moved item");
    assert!(moved.was.as_deref().is_some_and(|w| w.starts_with('3')) && moved.now.as_deref().is_some_and(|w| w.starts_with('2')), "{moved:?}");
    assert_eq!(answer.total, 8);
}

/// Nothing changes the drawings, and the same drawing is the same.
#[test]
fn a_drawing_is_the_same_as_itself_and_a_comparison_changes_neither() {
    let (a, b, _, _) = versions();
    let (a_before, b_before) = (a.clone(), b.clone());
    let same = diff::compare(&a, &a, ("A", "A"), &Request::default());
    assert!(same.same && same.total == 0 && same.items.is_empty() && !same.cut, "{same:?}");
    let _ = diff::compare(&b, &a, ("B", "A"), &Request::default());
    assert!(a == a_before && b == b_before);
}

/// The same value in another form is no change: a length written in millimetres, and a formula that gives the same value unless the call asks for formulas.
#[test]
fn v4_another_unit_is_no_change_and_a_formula_that_works_out_alike_is_one_only_when_asked() {
    let mut s = blank_session();
    let rect = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    run(&mut s, "sheet.set_cell", json!({"id": rect, "cell": "Width", "formula": "1 in"}));
    let a = doc(&s).clone();
    run(&mut s, "sheet.set_cell", json!({"id": rect, "cell": "Width", "formula": "25.4 mm"}));
    let in_mm = doc(&s).clone();
    run(&mut s, "sheet.set_cell", json!({"id": rect, "cell": "Width", "formula": "GUARD(1 in)"}));
    let guarded = doc(&s).clone();
    let plain = diff::compare(&in_mm, &a, ("B", "A"), &Request::default());
    assert!(plain.items.iter().all(|i| i.kind != Kind::Resized), "{:?}", plain.items);
    assert!(plain.same, "a width of 25.4 mm is the width of 1 in: {:?}", plain.items);
    let with = diff::compare(&guarded, &a, ("B", "A"), &Request::default());
    assert!(with.same, "no formulas asked: {:?}", with.items);
    let asked = diff::compare(&guarded, &a, ("B", "A"), &Request { formulas: true, ..Request::default() });
    assert_eq!(asked.items.iter().filter(|i| i.kind == Kind::Formula).count(), 1, "{:?}", asked.items);
    assert!(asked.items.iter().all(|i| i.kind == Kind::Formula), "{:?}", asked.items);
}

/// Gives the shape `id` of every page the number `to`, and its `UniqueID` when one is given.
fn renumber(doc: &mut Document, id: u32, to: u32, unique: Option<&str>) {
    for p in 0..doc.pages.len() {
        let Some(page) = doc.pages.get_mut(p) else { continue };
        let page = Arc::make_mut(page);
        for at in 0..page.shapes.len() {
            let Some(shape) = page.shapes.get_mut(at) else { continue };
            if shape.id == id {
                let shape = Arc::make_mut(shape);
                shape.id = to;
                if let Some(unique) = unique {
                    shape.raw = RawAttrs::from_pairs([("UniqueID", unique)]);
                }
            }
        }
    }
}

/// Shapes are paired by `ID`, then by `UniqueID`, and by nothing else.
#[test]
fn v5_a_renumbered_shape_is_paired_by_its_unique_id_and_without_one_it_is_removed_and_added() {
    let (s, f) = fixture_a();
    let mut with_unique = doc(&s).clone();
    renumber(&mut with_unique, f.ellipse, 90, Some("{A1B2C3D4-0000-4000-8000-000000000001}"));
    let mut a = doc(&s).clone();
    renumber(&mut a, f.ellipse, f.ellipse, Some("{A1B2C3D4-0000-4000-8000-000000000001}"));
    // The renumbered copy keeps the shape's `UniqueID`: no change for it (its glue follows the new number, which the copy does not carry, so only the connector's glue differs).
    let kept = diff::compare(&with_unique, &a, ("copy", "A"), &Request::default());
    assert!(kept.items.iter().all(|i| !matches!(i.kind, Kind::ShapeAdded | Kind::ShapeRemoved)), "{:?}", kinds(&kept));
    // With no `UniqueID` the shape is left out of the pairing: removed and added.
    let mut bare = doc(&s).clone();
    renumber(&mut bare, f.ellipse, 90, None);
    let lost = diff::compare(&bare, &doc(&s).clone(), ("copy", "A"), &Request::default());
    let removed: Vec<u32> = lost.items.iter().filter(|i| i.kind == Kind::ShapeRemoved).filter_map(|i| i.shape.as_ref().map(|s| s.id)).collect();
    let added: Vec<u32> = lost.items.iter().filter(|i| i.kind == Kind::ShapeAdded).filter_map(|i| i.shape.as_ref().map(|s| s.id)).collect();
    assert_eq!((removed, added), (vec![f.ellipse], vec![90]), "{:?}", kinds(&lost));
}

/// Two shapes the `ID` joins whose `UniqueID`s differ are two shapes that were given one number.
#[test]
fn two_shapes_of_one_id_with_two_unique_ids_are_no_pair() {
    let (s, f) = fixture_a();
    let mut a = doc(&s).clone();
    renumber(&mut a, f.ellipse, f.ellipse, Some("{A1B2C3D4-0000-4000-8000-000000000001}"));
    let mut b = doc(&s).clone();
    renumber(&mut b, f.ellipse, f.ellipse, Some("{A1B2C3D4-0000-4000-8000-000000000002}"));
    let answer = diff::compare(&b, &a, ("B", "A"), &Request::default());
    let lone: Vec<Kind> = answer.items.iter().map(|i| i.kind).filter(|k| matches!(k, Kind::ShapeAdded | Kind::ShapeRemoved)).collect();
    assert_eq!(lone.len(), 2, "{:?}", kinds(&answer));
}

/// A group moved as a whole is one change, and its members are none.
#[test]
fn v6_a_group_that_moved_is_one_change_and_its_members_are_none() {
    let mut s = blank_session();
    let one = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    let two = drop_shape(&mut s, "rectangle", 4.0, 2.0);
    let group = id_of(&run(&mut s, "shape.group", json!({"ids": [one, two]})));
    let a = doc(&s).clone();
    run(&mut s, "shape.move", json!({"ids": [group], "dx": 1.0, "dy": 0.0, "page": 1}));
    let b = doc(&s).clone();
    let answer = diff::compare(&b, &a, ("B", "A"), &Request::default());
    let moved: Vec<Option<u32>> = answer.items.iter().filter(|i| i.kind == Kind::Moved).map(|i| i.shape.as_ref().map(|s| s.id)).collect();
    assert_eq!(moved, vec![Some(group)], "{:?}", kinds(&answer));
}

/// A list is cut at the limit and the counts stay exact; the page and kind filters narrow the answer.
#[test]
fn the_limit_the_pages_and_the_kinds_narrow_the_answer() {
    let (a, b, f, _) = versions();
    let limited = diff::compare(&b, &a, ("B", "A"), &Request { limit: 3, ..Request::default() });
    assert_eq!(limited.items.len(), 3);
    assert_eq!(limited.total, 8, "counts hold every change that was found");
    assert!(limited.cut);
    let moved_only = diff::compare(&b, &a, ("B", "A"), &Request { kinds: Some(vec![Kind::Moved, Kind::Text]), ..Request::default() });
    assert_eq!(kinds(&moved_only), vec![("moved", Some(f.rect)), ("text", Some(f.ellipse))]);
    assert_eq!(moved_only.total, 2);
    let no_such_page = diff::compare(&b, &a, ("B", "A"), &Request { pages: Some(vec![99]), ..Request::default() });
    assert!(no_such_page.items.is_empty());
}

// ------------------------------------------------------------------------------------------------------------------------ the command

/// `drawing.compare` over files: A saved, B on view.
fn with_files() -> (Session, Dir, String, Fixture) {
    let dir = Dir::new();
    let (mut s, f) = fixture_a();
    let path = dir.path("a.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    edited(&mut s, &f);
    (s, dir, path, f)
}

/// The query answers the items from a file, records no undo step and leaves the drawing as it was.
#[test]
fn the_query_reads_the_other_file_and_changes_nothing() {
    let (mut s, _dir, path, f) = with_files();
    let before = snapshot(&s);
    let answer = run(&mut s, "drawing.compare", json!({"other": path}));
    assert_eq!(snapshot(&s), before, "a comparison records no undo step and changes nothing");
    assert_eq!(answer["same"], false);
    assert_eq!(answer["this_is"], "newer");
    assert!(answer["total"].as_u64().unwrap() >= 8, "{answer}");
    let kinds: Vec<&str> = answer["items"].as_array().unwrap().iter().map(|i| i["kind"].as_str().unwrap()).collect();
    assert_eq!(kinds.first(), Some(&"page_renamed"));
    assert!(kinds.contains(&"shape_added") && kinds.contains(&"shape_removed") && kinds.contains(&"moved"), "{kinds:?}");
    assert_eq!(answer["this"]["pages"], 1);
    assert_eq!(answer["other"]["name"], "a.vsdx");
    assert!(answer["counts"]["moved"].as_u64().unwrap() >= 1);
    let removed = answer["items"].as_array().unwrap().iter().find(|i| i["kind"] == "shape_removed").unwrap();
    assert_eq!(removed["other"]["shape"], f.connector);
}

/// The other drawing is this drawing's own file on disk: what changed since the last save.
#[test]
fn a_drawing_is_compared_with_its_own_file_on_disk() {
    let dir = Dir::new();
    let (mut s, f) = fixture_a();
    let path = dir.path("own.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    let same = run(&mut s, "drawing.compare", json!({"other": path}));
    assert_eq!(same["same"], true, "nothing changed since the save: {same}");
    run(&mut s, "shape.move", json!({"ids": [f.rect], "dx": 0.5, "dy": 0.0, "page": 1}));
    let moved = run(&mut s, "drawing.compare", json!({"other": path, "kinds": ["moved"]}));
    // The rectangle moved, and the connector glued to it with it.
    let ids: Vec<u64> = moved["items"].as_array().unwrap().iter().filter_map(|i| i["shape"]["id"].as_u64()).collect();
    assert!(ids.contains(&u64::from(f.rect)), "{moved}");
    assert!(ids.iter().all(|id| *id == u64::from(f.rect) || *id == u64::from(f.connector)), "{moved}");
}

/// A file that does not open is told in words, and nothing is compared; bad params are refused.
#[test]
fn a_missing_file_and_bad_params_are_refused_in_words() {
    let (mut s, dir, _path, _) = with_files();
    let e = s.execute("drawing.compare", &json!({"other": dir.path("nothing.vsdx")})).unwrap_err().to_string();
    assert!(e.contains("did not open"), "{e}");
    for (params, word) in [
        (json!({}), "other"),
        (json!({"other": "x", "this_is": "sideways"}), "this_is"),
        (json!({"other": "x", "kinds": ["no_such_kind"]}), "no kind of change"),
        (json!({"other": "x", "limit": 0}), "limit"),
        (json!({"other": "x", "limit": 10_001}), "limit"),
        (json!({"other": "x", "pages": "all"}), "pages"),
        (json!({"other": "x", "scope": "everything"}), "scope"),
        (json!({"other": "x", "colour": 1}), "colour"),
    ] {
        let e = s.execute("drawing.compare", &params).unwrap_err().to_string();
        assert!(e.contains(word), "{params}: {e}");
    }
}

/// With no drawing open the command is disabled, as every command that reads a drawing is.
#[test]
fn the_query_needs_a_drawing_on_view() {
    let mut s = Session::isolated();
    let e = s.execute("drawing.compare", &json!({"other": "x"})).unwrap_err().to_string();
    assert!(e.to_lowercase().contains("no document") || e.to_lowercase().contains("not enabled") || e.to_lowercase().contains("disabled"), "{e}");
}

/// The organization chart's compare is the same walk on positions only: an executive Ana with two managers Bo and Cy; then Cy reports to Bo, Bo is titled
/// Lead and a position Di is added.
#[test]
fn v11_the_org_scope_lists_the_positions_that_changed_and_not_the_connectors() {
    let put = |s: &mut Session, master: &str, at: (f64, f64)| {
        id_of(&run(s, "shape.drop", json!({"master": format!("orgchart.{master}"), "page": 1, "x": at.0, "y": at.1})))
    };
    // A position dropped onto another reports to it; the middle of the manager is where the report goes.
    let centre = |s: &Session, id: u32| {
        let corners = diacraft_engine::draw::shape_corners(doc(s), 1, id).unwrap();
        (corners.iter().map(|p| p.0).sum::<f64>() / 4.0, corners.iter().map(|p| p.1).sum::<f64>() / 4.0)
    };
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "us"}));
    let ana = put(&mut s, "executive", (4.25, 9.5));
    let at = centre(&s, ana);
    let bo = put(&mut s, "manager", at);
    let at = centre(&s, ana);
    let cy = put(&mut s, "manager", at);
    for (id, name) in [(ana, "Ana"), (bo, "Bo"), (cy, "Cy")] {
        run(&mut s, "shapedata.set", json!({"id": id, "row": "Name", "value": name}));
    }
    let older = doc(&s).clone();
    run(&mut s, "orgchart.link", json!({"id": cy, "manager": bo}));
    run(&mut s, "shapedata.set", json!({"id": bo, "row": "Title", "value": "Lead"}));
    let at = centre(&s, ana);
    let di = put(&mut s, "manager", at);
    run(&mut s, "shapedata.set", json!({"id": di, "row": "Name", "value": "Di"}));
    let newer = doc(&s).clone();
    let answer = diff::compare(&newer, &older, ("v2", "v1"), &Request { org: true, ..Request::default() });
    assert_eq!(kinds(&answer), vec![("title", Some(bo)), ("reports_to", Some(cy)), ("position_added", Some(di))], "{:#?}", answer.items);
    let title = &answer.items[0];
    // The older title is what the master gives a position that has none of its own.
    assert_eq!(title.now.as_deref(), Some("Lead"), "{title:?}");
    assert_ne!(title.was.as_deref(), Some("Lead"), "{title:?}");
    let boss = &answer.items[1];
    assert_eq!((boss.was.as_deref(), boss.now.as_deref()), (Some("Ana"), Some("Bo")), "{boss:?}");
    // The same two drawings through the command: the drawing's scope lists the moves of the reflow that the org scope leaves out.
    let drawing = diff::compare(&newer, &older, ("v2", "v1"), &Request::default());
    assert!(drawing.total > answer.total, "{} against {}", drawing.total, answer.total);
}

/// A big comparison costs steps, not time: it ends, with the list cut, and never fails. (in the size a unit test can build; the budget itself is tested in `diff/tests.rs`.)
#[test]
fn v7_two_drawings_that_differ_in_every_shape_are_answered_with_a_cut_list() {
    let mut older = blank_session();
    let mut newer = blank_session();
    for i in 0..2_000u32 {
        let (x, y) = (1.0 + f64::from(i % 10), 1.0 + f64::from(i / 10) * 0.01);
        drop_shape(&mut older, "rectangle", x, y);
        drop_shape(&mut newer, "rectangle", x + 0.5, y);
    }
    let answer = diff::compare(doc(&newer), doc(&older), ("new", "old"), &Request { limit: 100, ..Request::default() });
    assert!(answer.total >= 2_000);
    assert!(answer.items.len() <= 100 && answer.cut, "{} items", answer.items.len());
    assert_eq!(answer.counts.iter().map(|(_, n)| *n).sum::<usize>(), answer.total);
    let _: Value = answer.to_json();
}

/// The text of a results file after its byte order mark, split into its records (each ended by CR LF, the last too).
fn csv_records(bytes: &[u8]) -> Vec<String> {
    assert_eq!(&bytes[..3], &[0xEF, 0xBB, 0xBF], "the file begins with the byte order mark");
    let text = std::str::from_utf8(&bytes[3..]).expect("the file is UTF-8");
    assert!(text.ends_with("\r\n"), "every record, the last too, ends in CR LF");
    text.split("\r\n").take_while(|record| !record.is_empty()).map(str::to_owned).collect()
}

/// Save Results' file: byte order mark, the header line, then one record per item in the order of the list, `Was` the older drawing's value and `Now` the newer one's.
#[test]
fn v10_the_results_file_has_the_mark_the_header_and_the_items_in_order() {
    let (mut s, dir, path, f) = with_files();
    let target = dir.path("changes.csv");
    let answer = run(&mut s, "drawing.compare", json!({"other": path, "results": target}));
    let bytes = std::fs::read(&target).expect("the results file is written");
    let records = csv_records(&bytes);
    assert_eq!(records[0], "Page,Shape ID,Shape name,Shape text,Kind,Item,Was,Now");
    let items = answer["items"].as_array().unwrap();
    assert_eq!(records.len(), items.len() + 1, "one record per item: {records:?}");
    for (record, item) in records[1..].iter().zip(items) {
        assert!(record.contains(item["words"].as_str().unwrap()), "{record} for {item}");
    }
    let text = items.iter().position(|i| i["kind"] == "text" && i["shape"]["id"] == f.ellipse).expect("the ellipse's text changed");
    assert!(records[text + 1].ends_with(",End,Done"), "was the older drawing's value, now the newer one's: {}", records[text + 1]);
    let told: Vec<&str> = answer["notes"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert!(told.iter().any(|note| note.starts_with("Saved ") && note.contains("changes.csv")), "{told:?}");
    // The drawing is as it was: the file is the only thing written.
    let again = run(&mut s, "drawing.compare", json!({"other": path, "limit": 2, "results": target}));
    assert_eq!(csv_records(&std::fs::read(&target).unwrap()).len(), 3, "the list is cut at the limit, and the file with it: {again}");
}

/// This drawing older: `Was` and `Now` keep the older and the newer drawing's values whichever drawing is on view.
#[test]
fn the_results_say_was_and_now_by_age_and_not_by_the_drawing_on_view() {
    let dir = Dir::new();
    let (mut s, f) = fixture_a();
    let older = dir.path("older.vsdx");
    run(&mut s, "file.save_as", json!({"path": older}));
    edited(&mut s, &f);
    let newer = dir.path("newer.vsdx");
    run(&mut s, "file.save_as", json!({"path": newer}));
    // The older file on view, the newer one named.
    let mut on_view = blank_session();
    run(&mut on_view, "file.open", json!({"path": older}));
    let target = dir.path("back.csv");
    run(&mut on_view, "drawing.compare", json!({"other": newer, "this_is": "older", "results": target}));
    let records = csv_records(&std::fs::read(&target).unwrap());
    assert!(records.iter().any(|r| r.ends_with(",End,Done")), "{records:?}");
}

/// A path that is not a `.csv`, a folder and a name in a folder that is not there are refused in words, and a comparison that fails writes no file; a text that a
/// spreadsheet would run gets its quote in the file, which the answer says.
#[test]
fn a_results_path_that_cannot_be_written_is_refused_and_a_formula_text_is_quoted() {
    let (mut s, dir, path, f) = with_files();
    let e = s.execute("drawing.compare", &json!({"other": path, "results": dir.path("changes.txt")})).unwrap_err().to_string();
    assert!(e.contains("results") && e.contains(".csv"), "{e}");
    std::fs::create_dir(dir.path("folder.csv")).unwrap();
    let e = s.execute("drawing.compare", &json!({"other": path, "results": dir.path("folder.csv")})).unwrap_err().to_string();
    assert!(e.contains("results"), "{e}");
    let e = s.execute("drawing.compare", &json!({"other": path, "results": dir.path("no-such-folder/changes.csv")})).unwrap_err().to_string();
    assert!(e.contains("results"), "{e}");
    let missing = dir.path("nothing.vsdx");
    let target = dir.path("never.csv");
    assert!(s.execute("drawing.compare", &json!({"other": missing, "results": target})).is_err());
    assert!(!std::path::Path::new(&target).exists(), "a comparison that fails writes nothing");
    run(&mut s, "shape.set_text", json!({"id": f.rect, "text": "=1+2"}));
    let target = dir.path("formula.csv");
    let answer = run(&mut s, "drawing.compare", json!({"other": path, "kinds": ["text"], "results": target}));
    let records = csv_records(&std::fs::read(&target).unwrap());
    assert!(records.iter().any(|r| r.contains("'=1+2")), "{records:?}");
    let told: Vec<&str> = answer["notes"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert!(told.iter().any(|note| note.contains("a spreadsheet would run")), "{told:?}");
    assert_eq!(answer["items"][0]["now"], "=1+2", "the answer holds the value as it is, only the file is guarded");
}

/// A link at the results' name is never written through, whatever it leads to (a program could otherwise replace any file a person can write).
#[cfg(unix)]
#[test]
fn a_link_at_the_results_name_is_refused() {
    let (mut s, dir, path, _) = with_files();
    let victim = dir.write("victim.csv", b"keep");
    let link = dir.path("link.csv");
    std::os::unix::fs::symlink(&victim, &link).unwrap();
    let e = s.execute("drawing.compare", &json!({"other": path, "results": link})).unwrap_err().to_string();
    assert!(e.contains("link"), "{e}");
    assert_eq!(std::fs::read(&victim).unwrap(), b"keep");
}
