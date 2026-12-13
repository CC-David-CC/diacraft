//! What a gallery tile gives a field (`data_graphic.field` with `type` and `style`, b-data V9) and what the tile menu of a data graphic does to it
//! (`data_graphic.rename`, `data_graphic.duplicate`, `data_graphic.delete`), through `Session::execute` as the control channel, the CLI and MCP call them.

use diacraft_engine::Session;
use diacraft_engine::draw::data_graphic::offered_fill;
use serde_json::{Value as Json, json};

use crate::edit::drop_shape;
use crate::{blank_session, check_session, run, snapshot};

fn undo_steps(s: &Session) -> usize {
    s.history().map_or(0, |h| h.undo_len())
}

/// The refusal of a command in words, the drawing, its history and its journal as they were.
fn refused(s: &mut Session, id: &str, params: Json) -> String {
    let before = snapshot(s);
    let error = s.execute(id, &params).expect_err(&format!("{id} {params} is refused"));
    assert_eq!(snapshot(s), before, "{id} {params}: a refused call changes nothing");
    error.to_string()
}

/// A rectangle at `x` with the fields given: `(label, type, value)`.
fn with_fields(s: &mut Session, x: f64, fields: &[(&str, &str, &str)]) -> u32 {
    let id = drop_shape(s, "rectangle", x, 4.0);
    let rows: Vec<Json> = fields
        .iter()
        .enumerate()
        .map(|(n, (label, kind, value))| json!({"label": label, "name": label, "type": kind, "value": value, "sort_key": format!("{n}")}))
        .collect();
    run(s, "shapedata.define", json!({"id": id, "fields": rows}));
    id
}

/// Three squares with a typed number field Progress.
fn three_with_progress(s: &mut Session) -> [u32; 3] {
    [1.5, 4.0, 6.5].map(|x| with_fields(s, x, &[("Progress", "number", "40")]))
}

fn listed(s: &mut Session) -> Json {
    run(s, "data_graphic.list", json!({"page": 1}))
}

/// What each shape of page 1 has: `(shape, definition name, "type:field:style" of each item)`, in the order of the shapes.
fn hosts(s: &mut Session) -> Vec<(u32, String, Vec<String>)> {
    let found = listed(s);
    let definitions = found["definitions"].as_array().unwrap().clone();
    found["shapes"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|h| h["definition"].is_string())
        .map(|h| {
            let name = h["definition"].as_str().unwrap();
            let items = definitions.iter().find(|d| d["name"] == name).map_or_else(Vec::new, |d| d["items"].as_array().unwrap().clone());
            let items = items
                .iter()
                .map(|i| format!("{}:{}:{}", i["type"].as_str().unwrap(), i["field"].as_str().unwrap(), i["style"].as_str().unwrap_or("")))
                .collect();
            (h["shape"].as_u64().unwrap() as u32, name.to_owned(), items)
        })
        .collect()
}

fn names(s: &mut Session) -> Vec<String> {
    listed(s)["definitions"].as_array().unwrap().iter().map(|d| d["name"].as_str().unwrap().to_owned()).collect()
}

fn definition(s: &mut Session, name: &str) -> Json {
    listed(s)["definitions"].as_array().unwrap().iter().find(|d| d["name"] == name).cloned().unwrap_or_else(|| panic!("there is a definition {name}"))
}

/// b-data V9: with Progress highlighted and nothing selected, the Progress bar tile gives each of three shapes one item, in one undo step.
#[test]
fn a_type_tile_with_nothing_named_gives_each_shape_that_holds_the_field_one_item_in_one_undo_step() {
    let mut s = blank_session();
    let three = three_with_progress(&mut s);
    let other = with_fields(&mut s, 9.0, &[("Owner", "string", "Bo")]);
    let steps = undo_steps(&s);
    let given = run(&mut s, "data_graphic.field", json!({"field": "Progress", "on": true, "type": "data_bar", "style": "Progress bar"}));
    assert_eq!(given["shapes"], json!(three), "every shape that holds the field and no other");
    assert_eq!((given["type"].as_str(), given["style"].as_str()), (Some("data_bar"), Some("Progress bar")));
    assert_eq!(undo_steps(&s), steps + 1, "one undo step");
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Apply Callout for Recordset field"));
    let held = hosts(&mut s);
    assert_eq!(held.iter().map(|h| h.0).collect::<Vec<_>>(), three, "the other shape has none");
    assert!(held.iter().all(|h| h.2 == ["data_bar:{Progress}:Progress bar"]), "one item each: {held:?}");
    assert!(held.iter().all(|h| h.0 != other));
    check_session(&s).unwrap();
    run(&mut s, "edit.undo", json!({}));
    assert!(hosts(&mut s).is_empty(), "one undo takes all three back");
}

#[test]
fn a_style_alone_names_its_type_and_a_type_alone_takes_the_types_default_style() {
    let mut s = blank_session();
    let shape = with_fields(&mut s, 2.0, &[("Name", "string", "Pump"), ("Value", "number", "7")]);
    run(&mut s, "data_graphic.field", json!({"field": "Name", "on": true, "ids": [shape], "style": "sail tag"}));
    run(&mut s, "data_graphic.field", json!({"field": "Value", "on": true, "ids": [shape], "type": "icon_set"}));
    run(&mut s, "data_graphic.field", json!({"field": "Value", "on": true, "ids": [shape], "style": "Traffic signal 1"}));
    assert_eq!(
        hosts(&mut s)[0].2,
        ["text:{Name}:Sail Tag", "icon_set:{Value}:Traffic signal 1"],
        "the icon set of Value took the style in its place"
    );
    check_session(&s).unwrap();
}

#[test]
fn a_shape_with_the_type_on_the_field_gets_the_style_in_its_place_and_keeps_its_place_and_the_same_style_again_is_no_step() {
    let mut s = blank_session();
    let shape = with_fields(&mut s, 2.0, &[("Progress", "number", "40")]);
    run(&mut s, "data_graphic.field", json!({"field": "Progress", "on": true, "ids": [shape], "style": "Progress bar"}));
    let name = hosts(&mut s)[0].1.clone();
    // The person moved the item: its own position stays when the style changes.
    run(&mut s, "data_graphic.position", json!({"field": "Progress", "horizontal": "far_left", "ids": [shape]}));
    let before = definition(&mut s, &name)["items"][0].clone();
    assert_eq!(before["use_default_position"], false);
    let steps = undo_steps(&s);
    let again = run(&mut s, "data_graphic.field", json!({"field": "Progress", "on": true, "ids": [shape], "style": "Progress bar"}));
    assert_eq!((again["changed"].as_bool(), undo_steps(&s)), (Some(false), steps), "the same style is no step");

    let changed = run(&mut s, "data_graphic.field", json!({"field": "Progress", "on": true, "ids": [shape], "style": "Estuary Gauge"}));
    assert_eq!((changed["changed"].as_bool(), undo_steps(&s)), (Some(true), steps + 1));
    let held = hosts(&mut s);
    assert_eq!((held.len(), held[0].2.clone()), (1, vec!["data_bar:{Progress}:Estuary Gauge".to_owned()]), "one item, not two");
    let after = definition(&mut s, &held[0].1)["items"][0].clone();
    assert_eq!((&after["use_default_position"], &after["horizontal"]), (&before["use_default_position"], &before["horizontal"]), "its place stays");
    assert_eq!(after["details"], json!({"Minimum Value": "0", "Maximum Value": "100"}), "its details start as the style's");
    check_session(&s).unwrap();
}

#[test]
fn an_item_of_another_type_on_the_field_stays_and_the_tile_adds_its_own() {
    let mut s = blank_session();
    let shape = with_fields(&mut s, 2.0, &[("Progress", "number", "40")]);
    run(&mut s, "data_graphic.field", json!({"field": "Progress", "on": true, "ids": [shape], "style": "Progress bar"}));
    run(&mut s, "data_graphic.field", json!({"field": "Progress", "on": true, "ids": [shape], "type": "icon_set", "style": "Traffic signal 1"}));
    run(&mut s, "data_graphic.field", json!({"field": "Progress", "on": true, "ids": [shape], "type": "text", "style": "Text callout"}));
    assert_eq!(
        hosts(&mut s)[0].2,
        ["data_bar:{Progress}:Progress bar", "icon_set:{Progress}:Traffic signal 1", "text:{Progress}:Text callout"],
        "a field may show as a bar, an icon and a text at once"
    );
}

#[test]
fn shapes_that_share_a_graphic_with_shapes_not_named_get_their_own() {
    let mut s = blank_session();
    let [a, b, c] = three_with_progress(&mut s);
    run(&mut s, "data_graphic.field", json!({"field": "Progress", "on": true, "style": "Progress bar"}));
    let shared = hosts(&mut s)[0].1.clone();
    assert!(hosts(&mut s).iter().all(|h| h.1 == shared), "the three share one data graphic");
    run(&mut s, "data_graphic.field", json!({"field": "Progress", "on": true, "ids": [a], "style": "Estuary Gauge"}));
    let held = hosts(&mut s);
    let of = |id: u32| held.iter().find(|h| h.0 == id).unwrap().clone();
    assert_eq!(of(a).2, ["data_bar:{Progress}:Estuary Gauge"]);
    assert_eq!((of(b).2, of(c).2), (vec!["data_bar:{Progress}:Progress bar".to_owned()], vec!["data_bar:{Progress}:Progress bar".to_owned()]));
    assert_eq!((of(b).1, of(c).1), (shared.clone(), shared), "the others keep theirs");
    assert_ne!(of(a).1, of(b).1);
}

#[test]
fn a_color_by_value_tile_starts_with_four_ranges_for_numbers_and_a_row_for_each_value_for_text() {
    let mut s = blank_session();
    let a = with_fields(&mut s, 2.0, &[("Progress", "number", "40"), ("Status", "string", "On")]);
    let b = with_fields(&mut s, 5.0, &[("Progress", "number", "90"), ("Status", "string", "Off")]);
    let c = with_fields(&mut s, 8.0, &[("Progress", "number", "10"), ("Status", "string", "On")]);
    run(&mut s, "data_graphic.field", json!({"field": "Progress", "on": true, "type": "color_by_value"}));
    run(&mut s, "data_graphic.field", json!({"field": "Status", "on": true, "type": "color_by_value"}));
    let held = hosts(&mut s);
    assert_eq!(held.iter().map(|h| h.0).collect::<Vec<_>>(), [a, b, c]);
    let name = held[0].1.clone();
    let items = definition(&mut s, &name)["items"].as_array().unwrap().clone();
    let by = |field: &str| items.iter().find(|i| i["field"] == field).unwrap_or_else(|| panic!("{field}: {items:?}")).clone();
    let (progress, status) = (by("{Progress}"), by("{Status}"));
    assert_eq!(progress["coloring_method"], "range");
    let ranges: Vec<(String, String)> = progress["assignments"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| (r["from"].as_str().unwrap().to_owned(), r["to"].as_str().unwrap().to_owned()))
        .collect();
    assert_eq!(ranges, [("75", "100"), ("50", "75"), ("25", "50"), ("0", "25")].map(|(f, t)| (f.to_owned(), t.to_owned())));
    assert!(progress["assignments"].as_array().unwrap().iter().all(|r| r["fill"].is_null()), "a range row has no fill");
    assert_eq!(status["coloring_method"], "unique");
    let values: Vec<&str> = status["assignments"].as_array().unwrap().iter().map(|r| r["value"].as_str().unwrap()).collect();
    assert_eq!(values, ["Off", "On"], "each value once, ascending");
    // The same tile again leaves what the person may have changed as it is.
    let steps = undo_steps(&s);
    let again = run(&mut s, "data_graphic.field", json!({"field": "Status", "on": true, "type": "color_by_value"}));
    assert_eq!((again["changed"].as_bool(), undo_steps(&s)), (Some(false), steps));
    check_session(&s).unwrap();
}

#[test]
fn a_color_by_value_tile_takes_the_generators_colours_for_unique_values_and_no_fill_for_ranges() {
    let mut s = blank_session();
    with_fields(&mut s, 2.0, &[("Status", "string", "Bravo"), ("Progress", "number", "40")]);
    with_fields(&mut s, 5.0, &[("Status", "string", "alpha"), ("Progress", "number", "90")]);
    with_fields(&mut s, 8.0, &[("Status", "string", "Charlie"), ("Progress", "number", "10")]);
    run(&mut s, "data_graphic.field", json!({"field": "Status", "on": true, "type": "color_by_value"}));
    run(&mut s, "data_graphic.field", json!({"field": "Progress", "on": true, "type": "color_by_value", "coloring_method": "range"}));
    let held = hosts(&mut s);
    let items = definition(&mut s, &held[0].1)["items"].as_array().unwrap().clone();
    let by = |field: &str| items.iter().find(|i| i["field"] == field).unwrap_or_else(|| panic!("{field}: {items:?}")).clone();
    let status = by("{Status}");
    let rows = status["assignments"].as_array().unwrap();
    let fills: Vec<&str> = rows.iter().map(|r| r["fill"].as_str().unwrap()).collect();
    let want: Vec<String> = (1..=3).map(offered_fill).collect();
    assert_eq!(fills, want, "the generator's first three colours in the reference's form");
    assert_eq!(fills[0], "Theme(RGB(191, 64, 64))", "the first is the theme of the generator's first RGB");
    let values: Vec<&str> = rows.iter().map(|r| r["value"].as_str().unwrap()).collect();
    assert_eq!(values, ["alpha", "Bravo", "Charlie"], "the rows stand ascending, the letter case not told apart");
    let progress = by("{Progress}");
    assert_eq!(progress["coloring_method"], "range");
    let ranges = progress["assignments"].as_array().unwrap();
    assert_eq!(ranges.len(), 4);
    assert!(ranges.iter().all(|r| r["fill"].is_null()), "a range row has no fill");
    check_session(&s).unwrap();
}

#[test]
fn the_two_color_by_value_tiles_name_their_method_and_the_other_method_starts_the_item_again() {
    let mut s = blank_session();
    let ids = [2.0, 5.0, 8.0].map(|x| with_fields(&mut s, x, &[("Progress", "number", &format!("{}", x * 10.0))]));
    let tile = |s: &mut Session, method: &str| {
        run(s, "data_graphic.field", json!({"field": "Progress", "on": true, "type": "color_by_value", "coloring_method": method}))
    };
    let item = |s: &mut Session| {
        let held = hosts(s);
        let items = definition(s, &held[0].1)["items"].as_array().unwrap().clone();
        assert_eq!(items.len(), 1, "one Color by Value item of the field: {items:?}");
        items[0].clone()
    };
    tile(&mut s, "unique");
    let first = item(&mut s);
    assert_eq!(first["coloring_method"], "unique");
    let rows: Vec<&str> = first["assignments"].as_array().unwrap().iter().map(|r| r["value"].as_str().unwrap()).collect();
    assert_eq!(rows, ["20", "50", "80"], "one row for each value the shapes hold, though they are numbers");
    let steps = undo_steps(&s);
    assert_eq!(tile(&mut s, "unique")["changed"], false, "the same method is no step");
    assert_eq!(undo_steps(&s), steps);
    assert_eq!(tile(&mut s, "range")["changed"], true);
    assert_eq!(undo_steps(&s), steps + 1);
    let second = item(&mut s);
    assert_eq!((second["coloring_method"].clone(), second["assignments"].as_array().unwrap().len()), (json!("range"), 4));
    assert_eq!(hosts(&mut s).iter().map(|h| h.0).collect::<Vec<_>>(), ids);
    // A text field has ranges when the tile asks for them.
    let word = with_fields(&mut s, 9.5, &[("Status", "string", "On")]);
    run(&mut s, "data_graphic.field", json!({"field": "Status", "on": true, "ids": [word], "type": "color_by_value", "coloring_method": "range"}));
    let held = hosts(&mut s);
    let name = &held.iter().find(|h| h.0 == word).unwrap().1.clone();
    let status = definition(&mut s, name)["items"].as_array().unwrap().iter().find(|i| i["field"] == "{Status}").unwrap().clone();
    assert_eq!((status["coloring_method"].clone(), status["assignments"].as_array().unwrap().len()), (json!("range"), 4));
    check_session(&s).unwrap();
}

#[test]
fn a_tile_that_names_no_style_the_table_has_or_a_style_of_another_type_is_refused_in_words_and_changes_nothing() {
    let mut s = blank_session();
    let shape = with_fields(&mut s, 2.0, &[("Progress", "number", "40")]);
    let base = json!({"field": "Progress", "on": true, "ids": [shape]});
    let with = |extra: Json| {
        let mut p = base.clone();
        p.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        p
    };
    let words = refused(&mut s, "data_graphic.field", with(json!({"style": "Sparkle bar"})));
    assert!(words.contains("there is no data graphic style `Sparkle bar`"), "{words}");
    let words = refused(&mut s, "data_graphic.field", with(json!({"type": "text", "style": "Progress bar"})));
    assert!(words.contains("`Progress bar` is not a style of the type text"), "{words}");
    let words = refused(&mut s, "data_graphic.field", with(json!({"type": "gauge"})));
    assert!(words.contains("`type` is text, data_bar, icon_set or color_by_value"), "{words}");
    let words = refused(&mut s, "data_graphic.field", with(json!({"on": false, "style": "Progress bar"})));
    assert!(words.contains("go with `on` true"), "{words}");
    let words = refused(&mut s, "data_graphic.field", with(json!({"type": "text", "coloring_method": "unique"})));
    assert!(words.contains("`coloring_method` goes with the type color_by_value"), "{words}");
    let words = refused(&mut s, "data_graphic.field", with(json!({"type": "color_by_value", "coloring_method": "sparkle"})));
    assert!(words.contains("`coloring_method` is unique or range"), "{words}");
    let words = refused(&mut s, "data_graphic.field", with(json!({"type": 4})));
    assert!(words.contains("`type` must be text"), "{words}");
}

fn two_shapes_with_a_graphic(s: &mut Session) -> [u32; 2] {
    let a = with_fields(s, 2.0, &[("Progress", "number", "40")]);
    let b = with_fields(s, 5.0, &[("Progress", "number", "80")]);
    run(
        s,
        "data_graphic.define",
        json!({"name": "Plan", "items": [{"type": "data_bar", "field": "{Progress}"}, {"type": "text", "field": "{Progress}"}]}),
    );
    run(s, "data_graphic.apply", json!({"graphic": "Plan", "ids": [a, b]}));
    [a, b]
}

#[test]
fn rename_keeps_the_shapes_and_the_items_and_is_one_undo_step_and_a_name_in_use_is_refused() {
    let mut s = blank_session();
    let [a, b] = two_shapes_with_a_graphic(&mut s);
    run(&mut s, "data_graphic.define", json!({"name": "Other", "items": []}));
    let steps = undo_steps(&s);
    let renamed = run(&mut s, "data_graphic.rename", json!({"name": "plan", "to": "Roadmap"}));
    assert_eq!((renamed["from"].as_str(), renamed["name"].as_str(), renamed["changed"].as_bool()), (Some("plan"), Some("Roadmap"), Some(true)));
    assert_eq!(undo_steps(&s), steps + 1);
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Rename Data Graphic"));
    assert_eq!(names(&mut s), ["Roadmap", "Other"]);
    let held = hosts(&mut s);
    assert_eq!(held.iter().map(|h| (h.0, h.1.as_str())).collect::<Vec<_>>(), [(a, "Roadmap"), (b, "Roadmap")], "the shapes follow");
    assert_eq!(held[0].2, ["data_bar:{Progress}:Progress bar", "text:{Progress}:Text callout"], "the items stay");
    check_session(&s).unwrap();

    let words = refused(&mut s, "data_graphic.rename", json!({"name": "Roadmap", "to": "OTHER"}));
    assert!(words.contains("already has a master called `OTHER`"), "{words}");
    let words = refused(&mut s, "data_graphic.rename", json!({"name": "Nothing", "to": "Plan"}));
    assert!(words.contains("there is no data graphic called `Nothing`"), "{words}");
    let words = refused(&mut s, "data_graphic.rename", json!({"name": "Roadmap", "to": "   "}));
    assert!(words.contains("1 to"), "{words}");

    let steps = undo_steps(&s);
    let same = run(&mut s, "data_graphic.rename", json!({"name": "Roadmap", "to": "Roadmap"}));
    assert_eq!((same["changed"].as_bool(), undo_steps(&s)), (Some(false), steps), "the name it has is no step");
    // Another letter case is a rename.
    run(&mut s, "data_graphic.rename", json!({"name": "Roadmap", "to": "ROADMAP"}));
    assert!(names(&mut s).contains(&"ROADMAP".to_owned()));
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(hosts(&mut s)[0].1, "Plan", "undo gives the name back");
}

#[test]
fn duplicate_makes_a_copy_with_no_shape_named_with_the_number_of_its_master_or_the_name_given() {
    let mut s = blank_session();
    let [a, _] = two_shapes_with_a_graphic(&mut s);
    let steps = undo_steps(&s);
    let first = run(&mut s, "data_graphic.duplicate", json!({"name": "plan"}));
    let copy_name = first["name"].as_str().unwrap().to_owned();
    // The copy of "Data Graphic" was "Data Graphic.15", `<name>.<ID>`.
    let master_id = |s: &Session, name: &str| s.document().unwrap().masters.iter().find(|m| m.name.as_deref() == Some(name)).map(|m| m.id);
    assert_eq!(first["from"].as_str(), Some("plan"));
    assert_eq!(Some(copy_name.clone()), master_id(&s, &copy_name).map(|id| format!("Plan.{id}")), "the number is the new master's ID");
    assert_eq!(undo_steps(&s), steps + 1);
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Duplicate Data Graphic"));
    let again = run(&mut s, "data_graphic.duplicate", json!({"name": "Plan"}))["name"].as_str().unwrap().to_owned();
    assert_ne!(again, copy_name, "a second copy has a name of its own");
    assert!(again.starts_with("Plan."), "{again}");
    let of_a_copy = run(&mut s, "data_graphic.duplicate", json!({"name": &copy_name}))["name"].as_str().unwrap().to_owned();
    assert!(of_a_copy.starts_with("Plan.") && of_a_copy.matches('.').count() == 1, "the copy of a copy loses its number first: {of_a_copy}");
    assert_eq!(run(&mut s, "data_graphic.duplicate", json!({"name": "Plan", "to": "Copy"}))["name"], "Copy");
    assert_eq!(names(&mut s), ["Plan".to_owned(), copy_name.clone(), again, of_a_copy, "Copy".to_owned()]);
    let (original, copy) = (definition(&mut s, "Plan")["items"].clone(), definition(&mut s, &copy_name)["items"].clone());
    assert_eq!(original, copy, "the same items");
    assert_eq!(hosts(&mut s).iter().filter(|h| h.1 != "Plan").count(), 0, "no shape has a copy");
    assert!(hosts(&mut s).iter().any(|h| h.0 == a));
    let words = refused(&mut s, "data_graphic.duplicate", json!({"name": "Plan", "to": "COPY"}));
    assert!(words.contains("already has a master called `COPY`"), "{words}");
    let words = refused(&mut s, "data_graphic.duplicate", json!({"name": "Nothing"}));
    assert!(words.contains("there is no data graphic called `Nothing`"), "{words}");
    check_session(&s).unwrap();
}

#[test]
fn delete_takes_the_graphic_off_every_shape_that_has_it_and_the_data_graphic_out_of_the_drawing_in_one_undo_step() {
    let mut s = blank_session();
    let [a, b] = two_shapes_with_a_graphic(&mut s);
    run(&mut s, "data_graphic.define", json!({"name": "Spare", "items": [{"type": "text", "field": "{Progress}"}]}));
    let steps = undo_steps(&s);
    let deleted = run(&mut s, "data_graphic.delete", json!({"name": "PLAN"}));
    assert_eq!((deleted["name"].as_str(), deleted["shapes"].as_u64()), (Some("Plan"), Some(2)));
    assert_eq!(undo_steps(&s), steps + 1, "one undo step");
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Delete Data Graphic"));
    assert_eq!(names(&mut s), ["Spare"], "the other data graphic stays");
    assert!(hosts(&mut s).is_empty(), "no shape has a data graphic now");
    let doc = s.document().unwrap();
    for id in [a, b] {
        assert!(doc.find_shape(diacraft_doc::Owner::Page(1), id).is_some(), "the shape {id} stays");
    }
    check_session(&s).unwrap();
    let words = refused(&mut s, "data_graphic.delete", json!({"name": "Plan"}));
    assert!(words.contains("there is no data graphic called `Plan`"), "{words}");

    run(&mut s, "edit.undo", json!({}));
    assert_eq!(names(&mut s), ["Plan", "Spare"]);
    assert_eq!(hosts(&mut s).iter().map(|h| h.0).collect::<Vec<_>>(), [a, b], "one undo gives the data graphic back, on both shapes");
}
