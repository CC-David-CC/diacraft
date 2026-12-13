//! The Data Graphic Fields commands, through `Session::execute` as the control channel, the
//! CLI and MCP call them.

use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::edit::drop_shape;
use crate::{blank_session, check_session, run, snapshot};

fn undo_steps(s: &Session) -> usize {
    s.history().map_or(0, |h| h.undo_len())
}

/// The refusal of a command in words, and the drawing, its history and its journal as they were.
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

fn node_fields(s: &mut Session, params: Json) -> Vec<Json> {
    let answer = run(s, "data_graphic.fields", params);
    let nodes = answer["nodes"].as_array().unwrap();
    assert!(nodes.len() <= 1, "one node while the drawing has no data set: {nodes:?}");
    nodes.first().map(|n| n["fields"].as_array().unwrap().clone()).unwrap_or_default()
}

fn field_of(s: &mut Session, params: Json, label: &str) -> Json {
    node_fields(s, params).into_iter().find(|f| f["field"] == label).unwrap_or_else(|| panic!("{label} is listed"))
}

/// What each shape of page 1 has: `(shape, graphic name, "type:field" of each item)`, in the order of the shapes.
fn hosts(s: &mut Session) -> Vec<(u32, String, Vec<String>)> {
    let listed = run(s, "data_graphic.list", json!({"page": 1}));
    listed["shapes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|h| {
            let items =
                h["items"].as_array().unwrap().iter().map(|i| format!("{}:{}", i["type"].as_str().unwrap(), i["field"].as_str().unwrap())).collect();
            (h["shape"].as_u64().unwrap() as u32, h["definition"].as_str().unwrap().to_owned(), items)
        })
        .collect()
}

fn definition(s: &mut Session, name: &str) -> Json {
    run(s, "data_graphic.list", json!({"page": 1}))["definitions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["name"] == name)
        .cloned()
        .unwrap_or_else(|| panic!("there is a definition {name}"))
}

fn graphic_of(s: &mut Session, shape: u32) -> Option<(String, Vec<String>)> {
    hosts(s).into_iter().find(|h| h.0 == shape).map(|h| (h.1, h.2))
}

#[test]
fn a_page_with_a_typed_progress_field_answers_a_shape_data_node_holding_progress() {
    let mut s = blank_session();
    let shape = with_fields(&mut s, 2.0, &[("Progress", "number", "40"), ("Owner", "string", "Ann")]);
    let steps = undo_steps(&s);
    let answer = run(&mut s, "data_graphic.fields", json!({}));
    assert_eq!(answer["nodes"][0]["title"], "Shape Data");
    assert_eq!(answer["nodes"][0]["kind"], "shape_data");
    let listed = node_fields(&mut s, json!({}));
    assert_eq!(
        listed,
        [
            json!({"field": "Progress", "number": true, "shapes": 1, "on": "none", "item": null}),
            json!({"field": "Owner", "number": false, "shapes": 1, "on": "none", "item": null}),
        ],
        "in the order they are met"
    );
    assert_eq!(undo_steps(&s), steps, "a query makes no step");
    // A field with no label is listed by its row's name, and a hidden one is not listed.
    run(
        &mut s,
        "shapedata.define",
        json!({"id": shape, "fields": [
            {"label": "", "name": "Cost", "type": "number", "value": "1"},
            {"label": "Secret", "name": "Secret", "type": "string", "value": "x", "invisible": true}
        ]}),
    );
    let names: Vec<Json> = node_fields(&mut s, json!({})).iter().map(|f| f["field"].clone()).collect();
    assert_eq!(names, ["Cost"]);
}

#[test]
fn a_page_with_no_data_field_has_no_node() {
    let mut s = blank_session();
    drop_shape(&mut s, "rectangle", 2.0, 4.0);
    assert_eq!(run(&mut s, "data_graphic.fields", json!({}))["nodes"], json!([]));
}

#[test]
fn a_number_field_gets_a_data_bar_and_a_text_field_gets_text_in_one_step_each() {
    let mut s = blank_session();
    let shape = with_fields(&mut s, 2.0, &[("Name", "string", "Pump"), ("Value", "number", "7")]);
    let steps = undo_steps(&s);
    let shown = run(&mut s, "data_graphic.field", json!({"field": "Value", "on": true, "ids": [shape]}));
    assert_eq!((shown["changed"].as_bool(), shown["shapes"].clone()), (Some(true), json!([shape])));
    assert_eq!(undo_steps(&s), steps + 1, "one step");
    run(&mut s, "data_graphic.field", json!({"field": "{Name}", "on": true, "ids": [shape]}));
    assert_eq!(undo_steps(&s), steps + 2, "one step");
    let (graphic, items) = graphic_of(&mut s, shape).unwrap();
    assert_eq!(items, ["data_bar:{Value}", "text:{Name}"], "in the order they were shown");
    assert_eq!(definition(&mut s, &graphic)["items"][0]["style"], "Progress bar");
    check_session(&s).unwrap();

    // Showing what is shown is no step.
    let again = run(&mut s, "data_graphic.field", json!({"field": "Name", "on": true, "ids": [shape]}));
    assert_eq!(again["changed"], false);
    assert_eq!(undo_steps(&s), steps + 2);
}

/// With typed fields in place of a linked row.
#[test]
fn unticking_name_leaves_one_item_and_unticking_value_leaves_none_and_the_shape_and_its_data_stay() {
    let mut s = blank_session();
    let shape = with_fields(&mut s, 2.0, &[("Name", "string", "Pump"), ("Value", "number", "7")]);
    for field in ["Name", "Value"] {
        run(&mut s, "data_graphic.field", json!({"field": field, "on": true, "ids": [shape]}));
    }
    assert_eq!(graphic_of(&mut s, shape).unwrap().1.len(), 2);
    assert_eq!(field_of(&mut s, json!({"ids": [shape]}), "Name")["on"], "all");
    let steps = undo_steps(&s);

    run(&mut s, "data_graphic.field", json!({"field": "Name", "on": false, "ids": [shape]}));
    assert_eq!(graphic_of(&mut s, shape).unwrap().1, ["data_bar:{Value}"]);
    assert_eq!(field_of(&mut s, json!({"ids": [shape]}), "Name")["item"], Json::Null, "Configure has no item of Name to open");
    assert_eq!(field_of(&mut s, json!({"ids": [shape]}), "Value")["on"], "all");

    run(&mut s, "data_graphic.field", json!({"field": "Value", "on": false, "ids": [shape]}));
    assert_eq!(graphic_of(&mut s, shape), None, "the shape has no data graphic");
    assert_eq!(undo_steps(&s), steps + 2);
    let data = run(&mut s, "shapedata.list", json!({"id": shape, "page": 1}));
    assert_eq!(data["fields"].as_array().unwrap().len(), 2, "the shape keeps its data");
    check_session(&s).unwrap();

    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(graphic_of(&mut s, shape).unwrap().1.len(), 2, "undo gives them back");
}

#[test]
fn with_nothing_named_a_tick_reaches_every_shape_that_holds_the_field_and_no_other() {
    let mut s = blank_session();
    let three = three_with_progress(&mut s);
    let other = with_fields(&mut s, 9.0, &[("Owner", "string", "Bo")]);
    let steps = undo_steps(&s);
    let shown = run(&mut s, "data_graphic.field", json!({"field": "Progress", "on": true}));
    assert_eq!(shown["shapes"], json!(three));
    assert_eq!(undo_steps(&s), steps + 1);
    let have: Vec<u32> = hosts(&mut s).iter().map(|h| h.0).collect();
    assert_eq!(have, three);
    assert!(!have.contains(&other));
    let names: Vec<String> = hosts(&mut s).iter().map(|h| h.1.clone()).collect();
    assert!(names.iter().all(|n| n == &names[0]), "they share one data graphic: {names:?}");
    assert_eq!(field_of(&mut s, json!({}), "Progress")["on"], "all");
    assert_eq!(field_of(&mut s, json!({"ids": [three[0], other]}), "Progress")["on"], "some");

    // Hiding it with nothing named takes it from every shape that shows it.
    let hidden = run(&mut s, "data_graphic.field", json!({"field": "Progress", "on": false}));
    assert_eq!(hidden["shapes"], json!(three));
    assert!(hosts(&mut s).is_empty());
    let nothing = run(&mut s, "data_graphic.field", json!({"field": "Progress", "on": false}));
    assert_eq!(nothing["changed"], false);
}

#[test]
fn a_change_for_one_shape_leaves_the_others_that_share_its_graphic_as_they_are() {
    let mut s = blank_session();
    let [a, b, c] = three_with_progress(&mut s);
    run(&mut s, "data_graphic.field", json!({"field": "Progress", "on": true}));
    let shared = graphic_of(&mut s, a).unwrap().0;

    run(&mut s, "data_graphic.field", json!({"field": "Progress", "on": false, "ids": [a]}));
    assert_eq!(graphic_of(&mut s, a), None);
    assert_eq!(graphic_of(&mut s, b).unwrap(), (shared.clone(), vec!["data_bar:{Progress}".to_owned()]));
    assert_eq!(graphic_of(&mut s, c).unwrap().0, shared);

    // Shown again, the shape is given the data graphic that holds the same, not a copy of it.
    run(&mut s, "data_graphic.field", json!({"field": "Progress", "on": true, "ids": [a]}));
    assert_eq!(graphic_of(&mut s, a).unwrap().0, shared);
    assert_eq!(run(&mut s, "data_graphic.list", json!({}))["definitions"].as_array().unwrap().len(), 1);
}

#[test]
fn a_field_shown_on_some_shapes_of_a_graphic_gives_them_a_graphic_of_their_own() {
    let mut s = blank_session();
    let [a, b] = [1.5, 4.0].map(|x| with_fields(&mut s, x, &[("Progress", "number", "40"), ("Owner", "string", "Ann")]));
    run(&mut s, "data_graphic.field", json!({"field": "Progress", "on": true}));
    let first = graphic_of(&mut s, b).unwrap().0;
    run(&mut s, "data_graphic.field", json!({"field": "Owner", "on": true, "ids": [a]}));
    let own = graphic_of(&mut s, a).unwrap();
    assert_ne!(own.0, first);
    assert_eq!(own.1, ["data_bar:{Progress}", "text:{Owner}"]);
    assert_eq!(graphic_of(&mut s, b).unwrap(), (first, vec!["data_bar:{Progress}".to_owned()]), "the other keeps what it had");
}

#[test]
fn a_new_item_takes_the_type_the_drawing_last_gave_that_field() {
    let mut s = blank_session();
    let shape = with_fields(&mut s, 2.0, &[("Progress", "number", "40")]);
    run(&mut s, "data_graphic.define", json!({"name": "Mine", "items": [{"type": "icon_set", "field": "{Progress}"}]}));
    run(&mut s, "data_graphic.field", json!({"field": "Progress", "on": true, "ids": [shape]}));
    assert_eq!(graphic_of(&mut s, shape).unwrap().1, ["icon_set:{Progress}"]);
}

#[test]
fn far_left_moves_only_the_items_of_the_field_named() {
    let mut s = blank_session();
    let shape = with_fields(&mut s, 2.0, &[("Name", "string", "Pump"), ("Value", "number", "7")]);
    for field in ["Name", "Value"] {
        run(&mut s, "data_graphic.field", json!({"field": field, "on": true, "ids": [shape]}));
    }
    let graphic = graphic_of(&mut s, shape).unwrap().0;
    let steps = undo_steps(&s);
    let moved = run(&mut s, "data_graphic.position", json!({"field": "Value", "horizontal": "far_left", "ids": [shape]}));
    assert_eq!((moved["changed"].as_bool(), moved["shapes"].clone()), (Some(true), json!([shape])));
    assert_eq!(undo_steps(&s), steps + 1);
    let items = definition(&mut s, &graphic)["items"].clone();
    // The item moved takes its own position, keeping the vertical place it had. The other stays at the default.
    assert_eq!(items[1]["use_default_position"], false);
    assert_eq!((items[1]["horizontal"].as_u64(), items[1]["vertical"].as_u64()), (Some(0), Some(3)));
    assert_eq!(items[0]["use_default_position"], true);

    // Moving it back to the default ticks Use default position again.
    run(&mut s, "data_graphic.position", json!({"field": "Value", "horizontal": "far_right", "ids": [shape]}));
    assert_eq!(definition(&mut s, &graphic)["items"][1]["use_default_position"], true);

    // Where it is already is no step.
    let steps = undo_steps(&s);
    let still = run(&mut s, "data_graphic.position", json!({"field": "Value", "horizontal": "far_right", "vertical": "middle"}));
    assert_eq!(still["changed"], false);
    assert_eq!(undo_steps(&s), steps);
}

#[test]
fn a_position_on_one_shape_leaves_the_others_where_they_were() {
    let mut s = blank_session();
    let [a, b, _] = three_with_progress(&mut s);
    run(&mut s, "data_graphic.field", json!({"field": "Progress", "on": true}));
    let shared = graphic_of(&mut s, b).unwrap().0;
    run(&mut s, "data_graphic.position", json!({"field": "Progress", "vertical": "above", "ids": [a]}));
    let own = graphic_of(&mut s, a).unwrap().0;
    assert_ne!(own, shared);
    assert_eq!(definition(&mut s, &own)["items"][0]["vertical"], 6);
    assert_eq!(definition(&mut s, &shared)["items"][0]["use_default_position"], true);
    assert_eq!(graphic_of(&mut s, b).unwrap().0, shared);
}

#[test]
fn calls_that_cannot_be_answered_are_refused_in_words_and_change_nothing() {
    let mut s = blank_session();
    let shape = with_fields(&mut s, 2.0, &[("Progress", "number", "40")]);
    for (params, words) in [
        (json!({"field": "Progress"}), "on"),
        (json!({"on": true}), "field"),
        (json!({"field": "", "on": true}), "label"),
        (json!({"field": "a{b}", "on": true}), "label"),
        (json!({"field": "Missing", "on": true}), "no shape of the page has a field"),
        (json!({"field": "Progress", "on": true, "ids": [999]}), "999"),
        (json!({"field": "Progress", "on": true, "ids": []}), "ids"),
        (json!({"field": "Progress", "on": true, "ids": [shape, "x"]}), "ids"),
    ] {
        let why = refused(&mut s, "data_graphic.field", params.clone());
        assert!(why.contains(words), "{params}: {why}");
    }
    for (params, words) in [
        (json!({"field": "Progress"}), "horizontal"),
        (json!({"field": "Progress", "horizontal": 7}), "horizontal"),
        (json!({"field": "Progress", "vertical": "sideways"}), "vertical"),
        (json!({"horizontal": 0}), "field"),
    ] {
        let why = refused(&mut s, "data_graphic.position", params.clone());
        assert!(why.contains(words), "{params}: {why}");
    }
}

#[test]
fn a_change_that_names_no_shapes_passes_over_a_shape_on_a_locked_layer() {
    let mut s = blank_session();
    let [a, b, c] = three_with_progress(&mut s);
    run(&mut s, "layer.add", json!({"name": "Held"}));
    run(&mut s, "layer.assign", json!({"ids": [c], "layers": ["Held"]}));
    run(&mut s, "layer.set", json!({"layer": "Held", "lock": true}));

    let shown = run(&mut s, "data_graphic.field", json!({"field": "Progress", "on": true}));
    assert_eq!(shown["shapes"], json!([a, b]));
    assert_eq!(graphic_of(&mut s, c), None, "the locked shape is as it was");
    assert_eq!(field_of(&mut s, json!({}), "Progress")["on"], "all", "of the shapes a change reaches");
    assert_eq!(field_of(&mut s, json!({}), "Progress")["shapes"], 3);
    // Naming it is refused, as every command that changes the drawing refuses it.
    let why = refused(&mut s, "data_graphic.field", json!({"field": "Progress", "on": true, "ids": [c]}));
    assert!(why.contains("locked"), "{why}");
    run(&mut s, "data_graphic.position", json!({"field": "Progress", "vertical": "above"}));
    assert_eq!(graphic_of(&mut s, c), None);
}

#[test]
fn a_page_with_more_shapes_than_a_call_changes_is_refused_in_words() {
    let mut s = blank_session();
    let first = with_fields(&mut s, 1.0, &[("Progress", "number", "1")]);
    for _ in 0..256 {
        run(&mut s, "shape.duplicate", json!({"ids": [first]}));
    }
    assert_eq!(field_of(&mut s, json!({}), "Progress")["shapes"], 257);
    let why = refused(&mut s, "data_graphic.field", json!({"field": "Progress", "on": true}));
    assert!(why.contains("at most 256"), "{why}");
}

/// The drawing of a data graphic refuses a call that holds a guide, so a tick passes over the guide, whether the call names it with other shapes or it holds the field.
#[test]
fn a_tick_on_a_page_that_holds_a_guide_passes_over_it() {
    let mut s = blank_session();
    let [a, b, c] = three_with_progress(&mut s);
    let added = run(&mut s, "guide.add", json!({"page": 1, "orientation": "vertical", "at": 3.0}));
    let guide = u32::try_from(added["id"].as_u64().unwrap()).unwrap();
    run(&mut s, "shapedata.define", json!({"id": guide, "fields": [{"label": "Progress", "name": "Progress", "type": "number", "value": "5"}]}));
    assert_eq!(field_of(&mut s, json!({}), "Progress")["shapes"], 3, "a guide's field is not counted");

    // A selection of the guide and a square.
    let shown = run(&mut s, "data_graphic.field", json!({"field": "Progress", "on": true, "ids": [guide, a]}));
    assert_eq!(shown["shapes"], json!([a]));
    assert_eq!(field_of(&mut s, json!({"ids": [guide, a]}), "Progress")["on"], "all");

    // Nothing named: the other two squares.
    let shown = run(&mut s, "data_graphic.field", json!({"field": "Progress", "on": true}));
    assert_eq!(shown["shapes"], json!([b, c]));
    assert_eq!(graphic_of(&mut s, guide), None);

    let why = refused(&mut s, "data_graphic.field", json!({"field": "Progress", "on": true, "ids": [guide]}));
    assert!(why.contains("guide"), "{why}");
    check_session(&s).unwrap();
}

/// The ids of the shapes that draw the data graphic of shape `host`.
fn drawn(s: &Session, host: u32) -> Vec<u32> {
    super::shape(s, host).children.iter().filter(|c| super::user_of(c, "visDGCalloutItem").is_some()).map(|c| c.id).collect()
}

/// A tick, an untick and a Position draw the shapes they are for. The shapes of a host stand in the reverse of the list of its items.
#[test]
fn a_tick_draws_the_data_graphic_it_gives_a_shape_and_leaves_the_other_shape_as_it_was() {
    let mut s = blank_session();
    let fields = [("Name", "string", "Pump"), ("Value", "number", "7")];
    let a = with_fields(&mut s, 2.0, &fields);
    let b = with_fields(&mut s, 6.0, &fields);
    run(&mut s, "data_graphic.define", json!({"name": "Tags", "items": [{"type": "text", "style": "Sail Tag", "field": "{Name}"}]}));
    run(&mut s, "data_graphic.apply", json!({"graphic": "Tags", "ids": [a, b]}));
    let (of_a, of_b) = (drawn(&s, a), drawn(&s, b));
    assert_eq!((of_a.len(), of_b.len()), (1, 1));

    // A tick for b alone gives b a data graphic of its own, which is drawn on it; a's drawing is not touched.
    run(&mut s, "data_graphic.field", json!({"field": "Value", "on": true, "ids": [b]}));
    let (graphic, items) = graphic_of(&mut s, b).unwrap();
    assert_ne!(graphic, "Tags");
    assert_eq!(items, ["text:{Name}", "data_bar:{Value}"]);
    assert_eq!(drawn(&s, a), of_a);
    let again = drawn(&s, b);
    assert_eq!(again.len(), 2, "the bar and the tag are drawn for the new data graphic");
    assert!(again.iter().all(|id| !of_b.contains(id)), "they are new shapes");

    // Position moves the drawn tag.
    let right = super::num(&s, of_a[0], "PinX");
    run(&mut s, "data_graphic.position", json!({"field": "Name", "horizontal": "far_left", "ids": [a]}));
    let moved = drawn(&s, a);
    assert_eq!(moved.len(), 1);
    assert!(super::num(&s, moved[0], "PinX") < right, "the tag went left");

    // Unticking the field of a drawn item takes its drawing away and no other, and unticking the last field takes the data graphic off.
    run(&mut s, "data_graphic.field", json!({"field": "Name", "on": false, "ids": [b]}));
    assert_eq!(drawn(&s, b), [again[0]], "the tag went and the bar stays");
    run(&mut s, "data_graphic.field", json!({"field": "Name", "on": false, "ids": [a]}));
    assert_eq!(drawn(&s, a), Vec::<u32>::new());
    assert_eq!(graphic_of(&mut s, a), None);
    check_session(&s).unwrap();
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(drawn(&s, a), moved, "one undo brings the tag back");
}
