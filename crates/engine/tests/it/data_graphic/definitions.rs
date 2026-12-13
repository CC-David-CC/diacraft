//! The data graphic definitions of a drawing, through `Session::execute` as
//! the control channel, the CLI and MCP call the commands.

use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use super::doc;
use crate::edit::drop_shape;
use crate::native_common::Dir;
use crate::{blank_session, check_session, run, snapshot};

/// The refusal of a command in words, and the drawing, its history and its journal as they were.
fn refused(s: &mut Session, id: &str, params: Json) -> String {
    let before = snapshot(s);
    let error = s.execute(id, &params).expect_err(&format!("{id} {params} is refused"));
    assert_eq!(snapshot(s), before, "{id} {params}: a refused call changes nothing");
    error.to_string()
}

fn undo_steps(s: &Session) -> usize {
    s.history().map_or(0, |h| h.undo_len())
}

fn definitions(s: &mut Session) -> Vec<Json> {
    run(s, "data_graphic.list", json!({}))["definitions"].as_array().expect("`definitions` is a list").clone()
}

fn only_definition(s: &mut Session) -> Json {
    let mut all = definitions(s);
    assert_eq!(all.len(), 1, "one definition: {all:?}");
    all.remove(0)
}

fn fields(definition: &Json) -> Vec<String> {
    definition["items"].as_array().unwrap().iter().map(|i| i["field"].as_str().unwrap().to_owned()).collect()
}

fn text_item(field: &str) -> Json {
    json!({"type": "text", "field": field})
}

fn two_items(s: &mut Session) -> Json {
    run(s, "data_graphic.define", json!({"name": "Status", "items": [text_item("{Name}"), {"type": "data_bar", "field": "{Progress}"}]}))
}

#[test]
fn define_of_two_items_then_list_answers_them_in_order() {
    let mut s = blank_session();
    let steps = undo_steps(&s);
    let made = two_items(&mut s);
    assert_eq!(made["name"], "Status");
    assert_eq!(made["replaced"], false);
    assert_eq!(made["items"], 2);
    assert_eq!(undo_steps(&s), steps + 1, "one undo step");

    let found = only_definition(&mut s);
    assert_eq!(found["name"], "Status");
    // Every setting of a definition is off, and the default position is Far Right and Middle.
    assert_eq!(found["hidden"], false);
    assert_eq!(found["show_border"], false);
    assert_eq!(found["hides_text"], false);
    assert_eq!(found["default_position"], json!({"horizontal": 6, "vertical": 3}));
    assert_eq!(fields(&found), ["{Name}", "{Progress}"]);

    let text = &found["items"][0];
    assert_eq!(text["type"], "text");
    assert_eq!(text["style"], "Text callout");
    assert_eq!(text["use_default_position"], true);
    assert_eq!(text["tag"], "");
    // The details a new Text callout starts with.
    for (name, value) in [
        ("Show Value", "Yes"),
        ("Value Format", ""),
        ("Value Font Size", "8 pt"),
        ("Label Position", "Left of Value"),
        ("Label", "Default"),
        ("Label Font Size", "8 pt"),
        ("Border Type", "Bottom"),
        ("Fill Type", "None"),
    ] {
        assert_eq!(text["details"][name], value, "{name}");
    }
    let bar = &found["items"][1];
    assert_eq!(bar["type"], "data_bar");
    assert_eq!(bar["style"], "Progress bar");
    for (name, value) in [("Minimum Value", "0"), ("Maximum Value", "100"), ("Label Position", "Top"), ("Value Position", "Interior")] {
        assert_eq!(bar["details"][name], value, "{name}");
    }
    check_session(&s).unwrap();
}

#[test]
fn a_definition_is_a_hidden_master_of_the_drawing_of_the_data_graphic_kind() {
    let mut s = blank_session();
    let pages = doc(&s).pages.clone();
    two_items(&mut s);
    let d = doc(&s);
    let master = d.masters.iter().find(|m| m.name.as_deref() == Some("Status")).expect("a master of the definition's name");
    assert_eq!(master.raw.get("Hidden"), Some("1"), "kept out of the Shapes window");
    assert_eq!(master.raw.get("MasterType"), Some("2"), "as the reference saves a data graphic");
    assert!(master.unique_id.is_some());
    assert_eq!(master.shapes.len(), 1, "one top group");
    assert_eq!(master.shapes.get(0).unwrap().children.len(), 2, "one member for each item");
    assert_eq!(d.pages, pages, "no shape of a page is made or changed");
}

#[test]
fn item_move_of_2_to_1_reverses_the_items() {
    let mut s = blank_session();
    two_items(&mut s);
    let steps = undo_steps(&s);
    let moved = run(&mut s, "data_graphic.item_move", json!({"name": "Status", "index": 2, "to": 1}));
    assert_eq!(moved["changed"], true);
    assert_eq!(fields(&only_definition(&mut s)), ["{Progress}", "{Name}"]);
    assert_eq!(undo_steps(&s), steps + 1, "one undo step");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(fields(&only_definition(&mut s)), ["{Name}", "{Progress}"]);

    let stayed = run(&mut s, "data_graphic.item_move", json!({"name": "Status", "index": 2, "to": 2}));
    assert_eq!(stayed["changed"], false, "a move to its own place is no step");
    assert_eq!(undo_steps(&s), steps);
    for (index, to) in [(0, 1), (3, 1), (1, 3), (1, 0)] {
        let why = refused(&mut s, "data_graphic.item_move", json!({"name": "Status", "index": index, "to": to}));
        assert!(why.contains("from 1 to 2"), "{why}");
    }
}

#[test]
fn a_definition_with_33_items_is_refused_in_words() {
    let mut s = blank_session();
    let many = |n: usize| (0..n).map(|i| text_item(&format!("{{F{i}}}"))).collect::<Vec<_>>();
    let why = refused(&mut s, "data_graphic.define", json!({"name": "Many", "items": many(33)}));
    assert!(why.contains("at most 32 items"), "{why}");

    run(&mut s, "data_graphic.define", json!({"name": "Many", "items": many(32)}));
    assert_eq!(only_definition(&mut s)["items"].as_array().unwrap().len(), 32);
    let why = refused(&mut s, "data_graphic.item", json!({"name": "Many", "item": text_item("{One more}")}));
    assert!(why.contains("at most 32 items"), "{why}");
    let why = refused(&mut s, "data_graphic.edit", json!({"name": "Many", "items": many(33)}));
    assert!(why.contains("at most 32 items"), "{why}");
}

#[test]
fn the_limits_of_rules_and_colour_assignments_are_refused_in_words() {
    let mut s = blank_session();
    let rules = |n: usize| vec![json!({"operator": "not_used"}); n];
    for n in [0, 4, 6] {
        let why = refused(&mut s, "data_graphic.define", json!({"items": [{"type": "icon_set", "field": "{A}", "rules": rules(n)}]}));
        assert!(why.contains("exactly 5 rules"), "{n}: {why}");
    }
    let rows = |n: usize| (0..n).map(|i| json!({"value": i, "fill": "#112233"})).collect::<Vec<_>>();
    let cbv = |n: usize| json!({"items": [{"type": "color_by_value", "field": "{A}", "assignments": rows(n)}]});
    let why = refused(&mut s, "data_graphic.define", cbv(257));
    assert!(why.contains("at most 256"), "{why}");
    run(&mut s, "data_graphic.define", cbv(256));
    assert_eq!(only_definition(&mut s)["items"][0]["assignments"].as_array().unwrap().len(), 256);
}

#[test]
fn a_second_define_of_the_same_name_replaces_it_and_each_is_one_undo_step() {
    let mut s = blank_session();
    let steps = undo_steps(&s);
    run(&mut s, "data_graphic.define", json!({"name": "Status", "items": [text_item("{A}")], "show_border": true}));
    let master = doc(&s).masters.iter().map(|m| (m.id, m.unique_id.clone())).collect::<Vec<_>>();
    // Another letter case is the same name: the definition keeps its spelling, its master and its UniqueID.
    let again = run(&mut s, "data_graphic.define", json!({"name": "STATUS", "items": [text_item("{B}"), text_item("{C}")]}));
    assert_eq!(again["replaced"], true);
    assert_eq!(again["name"], "Status");
    assert_eq!(undo_steps(&s), steps + 2, "one undo step each");
    let found = only_definition(&mut s);
    assert_eq!(found["name"], "Status");
    assert_eq!(fields(&found), ["{B}", "{C}"]);
    assert_eq!(found["show_border"], false, "a replaced definition is the new one, whole");
    assert_eq!(doc(&s).masters.iter().map(|m| (m.id, m.unique_id.clone())).collect::<Vec<_>>(), master);

    run(&mut s, "edit.undo", json!({}));
    assert_eq!(fields(&only_definition(&mut s)), ["{A}"]);
    run(&mut s, "edit.undo", json!({}));
    assert!(definitions(&mut s).is_empty());
    run(&mut s, "edit.redo", json!({}));
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(fields(&only_definition(&mut s)), ["{B}", "{C}"]);
    check_session(&s).unwrap();
}

#[test]
fn a_definition_without_a_name_takes_the_next_free_one() {
    let mut s = blank_session();
    // "Data Graphic" first, then "Data Graphic.<n>", n the master's own ID.
    let master_id = |s: &Session, name: &str| doc(s).masters.iter().find(|m| m.name.as_deref() == Some(name)).map(|m| m.id);
    let first = run(&mut s, "data_graphic.define", json!({"items": []}));
    assert_eq!(first["name"], "Data Graphic", "the first has no number");
    let second = run(&mut s, "data_graphic.define", json!({"items": []}));
    let name = second["name"].as_str().unwrap().to_owned();
    let id = master_id(&s, &name).expect("a master of that name");
    assert_eq!(name, format!("Data Graphic.{id}"), "the number is the new master's ID");
    assert_eq!(second["replaced"], false);
    run(&mut s, "data_graphic.define", json!({"name": "data graphic.99", "items": []}));
    let fourth = run(&mut s, "data_graphic.define", json!({"items": []}));
    let name = fourth["name"].as_str().unwrap().to_owned();
    let id = master_id(&s, &name).expect("a master of that name");
    assert_eq!(name, format!("Data Graphic.{id}"));
    assert!(!name.eq_ignore_ascii_case("data graphic.99"), "a name a master holds, in any letter case, is not taken again");
    assert_eq!(definitions(&mut s).len(), 4);
}

#[test]
fn a_name_is_1_to_255_characters_and_no_other_masters() {
    let mut s = blank_session();
    for name in ["", "   ", &"n".repeat(256), "a\u{1}b"] {
        let why = refused(&mut s, "data_graphic.define", json!({"name": name, "items": []}));
        assert!(why.contains("name of a data graphic"), "{name:?}: {why}");
    }
    run(&mut s, "data_graphic.define", json!({"name": "n".repeat(255), "items": []}));
    // A shape's master keeps its name to itself.
    drop_shape(&mut s, "rectangle", 2.0, 2.0);
    let why = refused(&mut s, "data_graphic.define", json!({"name": "rectangle", "items": []}));
    assert!(why.contains("already has a master"), "{why}");
}

/// A definition that uses every field of the spec, as `data_graphic.define` takes it.
fn everything() -> Json {
    json!({
        "name": "Everything \u{e9} <&\">",
        "hidden": true,
        "show_border": true,
        "hides_text": true,
        "default_position": {"horizontal": "right", "vertical": "top_edge"},
        "items": [
            {"type": "text", "field": "{Status}", "style": "Heading 2", "details": {"Show Value": "No", "Label": "State", "Callout Width": "1.5"},
             "use_default_position": false, "horizontal": 1, "vertical": 0, "tag": "first <&> \"item\""},
            {"type": "data_bar", "field": "Sheet.5!Width", "style": "Harbor Dial", "details": {"Minimum Value": 20, "Maximum Value": 80.5}},
            {"type": "icon_set", "field": "{Progress}", "style": "Trend arrows 2", "horizontal": "right", "vertical": "top",
             "rules": [
                {"operator": "equals", "operands": ["0"]},
                {"operator": "between", "operands": [1, {"kind": "field", "value": "{Target}"}]},
                {"operator": "greater_than_or_equal_to", "operands": [{"kind": "expression", "value": "=Width*2"}]},
                {"operator": "does_not_contain", "operands": [{"kind": "date", "value": "2026-12-10"}]},
                {"operator": "not_used"}
             ]},
            {"type": "color_by_value", "field": "{Progress}", "coloring_method": "range", "assignments": [
                {"from": 101, "to": 100, "fill": "#FF0000", "text_color": "#FFFFFF"},
                {"from": 50, "to": 75, "fill": "theme:accent2:40"},
                {"from": "25", "to": "50", "fill": "#00ff00", "text_color": "default"}
            ]},
            {"type": "color_by_value", "field": "{Status}", "assignments": [{"value": "On", "fill": "theme:accent1", "text_color": "theme:dark"}, {"value": "", "fill": "#000000"}]}
        ]
    })
}

/// What [`everything`] reads back as: the spellings and values the model holds.
fn check_everything(found: &Json) {
    assert_eq!(found["name"], "Everything \u{e9} <&\">");
    assert_eq!((&found["hidden"], &found["show_border"], &found["hides_text"]), (&json!(true), &json!(true), &json!(true)));
    assert_eq!(found["default_position"], json!({"horizontal": 4, "vertical": 5}));
    let items = found["items"].as_array().unwrap();
    assert_eq!(items.len(), 5);
    // The Color by Value items stand first, in the order of their numbers, and then the items that draw.
    let text = &items[2];
    assert_eq!(text["type"], "text");
    assert_eq!(text["style"], "Heading 2");
    assert_eq!(text["field"], "{Status}");
    // The details of the style, with what was given in their places and after them.
    assert_eq!(
        text["details"],
        json!({"Value Format": "", "Value Font Size": "8 pt", "Horizontal Offset": "None", "Border Type": "Bottom", "Fill Type": "None", "Callout Width": "1.5",
            "Vertical Offset": "None", "Show Value": "No", "Label": "State"})
    );
    assert_eq!(text["use_default_position"], false);
    assert_eq!((&text["horizontal"], &text["vertical"]), (&json!(1), &json!(0)));
    assert_eq!(text["tag"], "first <&> \"item\"");

    let bar = &items[3];
    assert_eq!(bar["style"], "Harbor Dial");
    assert_eq!(bar["field"], "Sheet.5!Width");
    assert_eq!(bar["details"], json!({"Minimum Value": "20", "Maximum Value": "80.5"}));
    assert_eq!(bar["use_default_position"], true);

    let icons = &items[4];
    assert_eq!(icons["style"], "Trend arrows 2");
    // Right and Top is not the default of Right and Top Edge, so it is the item's own.
    assert_eq!(icons["use_default_position"], false);
    assert_eq!((&icons["horizontal"], &icons["vertical"]), (&json!(4), &json!(4)));
    assert_eq!(
        icons["rules"],
        json!([
            {"operator": "equals", "operands": [{"kind": "value", "value": "0"}]},
            {"operator": "between", "operands": [{"kind": "value", "value": "1"}, {"kind": "field", "value": "{Target}"}]},
            {"operator": "greater_than_or_equal_to", "operands": [{"kind": "expression", "value": "=Width*2"}]},
            {"operator": "does_not_contain", "operands": [{"kind": "date", "value": "2026-12-10"}]},
            {"operator": "not_used"}
        ])
    );

    let ranges = &items[0];
    assert_eq!(ranges["type"], "color_by_value");
    assert_eq!(ranges["coloring_method"], "range");
    // A reversed range is kept as typed.
    assert_eq!(
        ranges["assignments"],
        json!([
            {"from": "101", "to": "100", "fill": "#ff0000", "text_color": "#ffffff"},
            {"from": "50", "to": "75", "fill": "theme:accent2:40", "text_color": "default"},
            {"from": "25", "to": "50", "fill": "#00ff00", "text_color": "default"}
        ])
    );
    assert_eq!(ranges["use_default_position"], true);

    assert_eq!(items[1]["coloring_method"], "unique");
    assert_eq!(
        items[1]["assignments"],
        json!([
            {"value": "On", "fill": "theme:accent1", "text_color": "theme:dark"},
            {"value": "", "fill": "#000000", "text_color": "default"}
        ])
    );
}

#[test]
fn a_diacraft_round_trip_keeps_every_field() {
    let dir = Dir::new();
    let mut s = blank_session();
    run(&mut s, "data_graphic.define", everything());
    run(&mut s, "data_graphic.define", json!({"name": "Second", "items": []}));
    let before = definitions(&mut s);
    check_everything(&before[0]);

    let path = dir.path("drawing.diacraft");
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut opened = blank_session();
    run(&mut opened, "file.open", json!({"path": path}));
    assert_eq!(definitions(&mut opened), before, "the definitions reopen exactly");
    check_session(&opened).unwrap();
}

/// Saves a drawing with a definition that uses every field as `name`, opens it and checks that the definitions come back as they were.
fn keeps_every_field(name: &str) {
    let dir = Dir::new();
    let mut s = blank_session();
    run(&mut s, "data_graphic.define", everything());
    let before = definitions(&mut s);
    let path = dir.path(name);
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut opened = blank_session();
    run(&mut opened, "file.open", json!({"path": path}));
    assert_eq!(definitions(&mut opened), before, "{name}");
    check_session(&opened).unwrap();
}

#[test]
fn a_vsdx_round_trip_keeps_every_field() {
    keeps_every_field("drawing.vsdx");
}

#[test]
fn an_odg_round_trip_keeps_every_field() {
    keeps_every_field("drawing.odg");
}

#[test]
fn what_list_answers_can_be_given_back() {
    let mut s = blank_session();
    run(&mut s, "data_graphic.define", everything());
    let found = only_definition(&mut s);
    let again = run(&mut s, "data_graphic.define", found.clone());
    assert_eq!(again["replaced"], true);
    assert_eq!(only_definition(&mut s), found);
    // Each item too, as `data_graphic.item` takes one.
    for (n, item) in found["items"].as_array().unwrap().iter().enumerate() {
        let done = run(&mut s, "data_graphic.item", json!({"name": found["name"], "index": n + 1, "item": item}));
        assert_eq!(done["changed"], false, "item {}", n + 1);
    }
}

#[test]
fn an_item_at_the_default_position_uses_the_default() {
    let mut s = blank_session();
    run(
        &mut s,
        "data_graphic.define",
        json!({"name": "P", "items": [
            {"type": "text", "field": "{A}"},
            {"type": "data_bar", "field": "{B}"},
            {"type": "color_by_value", "field": "{C}"},
            {"type": "icon_set", "field": "{D}", "horizontal": "right", "vertical": "top", "use_default_position": false},
            {"type": "text", "field": "{E}", "horizontal": "far_right", "vertical": "middle", "use_default_position": false}
        ]}),
    );
    let found = only_definition(&mut s);
    // The Color by Value item stands before those that draw.
    assert_eq!(fields(&found), ["{C}", "{A}", "{B}", "{D}", "{E}"]);
    // A new Text, Data Bar or Color by Value item uses the default; the Icon Set at Right and Top keeps its own; an item at Far Right and Middle uses the default.
    let uses: Vec<&Json> = found["items"].as_array().unwrap().iter().map(|i| &i["use_default_position"]).collect();
    assert_eq!(uses, [&json!(true), &json!(true), &json!(true), &json!(false), &json!(true)]);
    assert_eq!((&found["items"][1]["horizontal"], &found["items"][1]["vertical"]), (&json!(6), &json!(3)));
    assert!(found["items"][0].get("horizontal").is_none(), "Color by Value has no position");

    // The default moved onto an item's own position takes the item to the default.
    run(&mut s, "data_graphic.edit", json!({"name": "P", "default_position": {"horizontal": "right", "vertical": "top"}}));
    let found = only_definition(&mut s);
    assert_eq!(found["items"][3]["use_default_position"], true);
}

#[test]
fn edit_changes_the_settings_and_draws_nothing() {
    let mut s = blank_session();
    two_items(&mut s);
    drop_shape(&mut s, "rectangle", 2.0, 2.0);
    let pages = doc(&s).pages.clone();
    let steps = undo_steps(&s);
    let edited = run(
        &mut s,
        "data_graphic.edit",
        json!({"name": "status", "hides_text": true, "show_border": true, "default_position": {"vertical": "above"}}),
    );
    assert_eq!(edited["changed"], true);
    assert_eq!(edited["name"], "Status");
    assert_eq!(undo_steps(&s), steps + 1);
    let found = only_definition(&mut s);
    assert_eq!((&found["hides_text"], &found["show_border"]), (&json!(true), &json!(true)));
    assert_eq!(found["default_position"], json!({"horizontal": 6, "vertical": 6}), "a part left out stays as it is");
    assert_eq!(fields(&found), ["{Name}", "{Progress}"]);
    assert_eq!(doc(&s).pages, pages, "no shape changes");

    run(&mut s, "data_graphic.edit", json!({"name": "Status", "items": [text_item("{Z}")]}));
    assert_eq!(fields(&only_definition(&mut s)), ["{Z}"]);
    let same = run(&mut s, "data_graphic.edit", json!({"name": "Status", "hides_text": true}));
    assert_eq!(same["changed"], false);
    assert_eq!(undo_steps(&s), steps + 2, "an edit that changes nothing is no step");

    let why = refused(&mut s, "data_graphic.edit", json!({"name": "Nothing", "hides_text": true}));
    assert!(why.contains("no data graphic called `Nothing`"), "{why}");
}

#[test]
fn item_adds_and_replaces_and_item_delete_takes_one_out() {
    let mut s = blank_session();
    two_items(&mut s);
    let added = run(&mut s, "data_graphic.item", json!({"name": "Status", "item": {"type": "icon_set", "field": "{Rank}"}}));
    assert_eq!((&added["index"], &added["items"]), (&json!(3), &json!(3)));
    let found = only_definition(&mut s);
    assert_eq!(found["items"][2]["style"], "Boxes");
    // The rules a new item is offered are each equals with no value, and a rule with no value is saved as [Not Used].
    assert_eq!(found["items"][2]["rules"], json!(vec![json!({"operator": "not_used"}); 5]));

    let steps = undo_steps(&s);
    run(&mut s, "data_graphic.item", json!({"name": "Status", "index": 1, "item": {"type": "data_bar", "field": "{Name}", "style": "thermometer"}}));
    let found = only_definition(&mut s);
    assert_eq!(found["items"][0]["style"], "Thermometer", "the style in DiaCraft's spelling");
    assert_eq!(fields(&found), ["{Name}", "{Progress}", "{Rank}"]);

    let gone = run(&mut s, "data_graphic.item_delete", json!({"name": "Status", "index": 2}));
    assert_eq!(gone["items"], 2);
    assert_eq!(fields(&only_definition(&mut s)), ["{Name}", "{Rank}"]);
    assert_eq!(undo_steps(&s), steps + 2, "one undo step each");

    for index in [0, 3] {
        let why = refused(&mut s, "data_graphic.item_delete", json!({"name": "Status", "index": index}));
        assert!(why.contains("from 1 to 2"), "{why}");
    }
    let why = refused(&mut s, "data_graphic.item", json!({"name": "Status", "index": 3, "item": text_item("{A}")}));
    assert!(why.contains("from 1 to 2"), "{why}");

    run(&mut s, "data_graphic.item_delete", json!({"name": "Status", "index": 2}));
    run(&mut s, "data_graphic.item_delete", json!({"name": "Status", "index": 1}));
    assert_eq!(only_definition(&mut s)["items"], json!([]), "a definition may hold no item");
}

#[test]
fn what_an_item_cannot_be_is_refused_in_words() {
    let mut s = blank_session();
    let one = |item: Json| json!({"name": "X", "items": [item]});
    let cases = [
        (json!({"field": "{A}"}), "has a `type`"),
        (json!({"type": "chart", "field": "{A}"}), "no item type"),
        (json!({"type": "text"}), "has a `field`"),
        (json!({"type": "text", "field": "{}"}), "in braces"),
        (json!({"type": "text", "field": "{A"}), "in braces"),
        (json!({"type": "text", "field": "{A}{B}"}), "in braces"),
        (json!({"type": "text", "field": "SUM("}), "in braces"),
        (json!({"type": "text", "field": "  "}), "in braces"),
        (json!({"type": "text", "field": "{A}", "style": "Progress bar"}), "no Text style"),
        (json!({"type": "text", "field": "{A}", "rules": []}), "has no `rules`"),
        (json!({"type": "data_bar", "field": "{A}", "assignments": []}), "has no `assignments`"),
        (json!({"type": "color_by_value", "field": "{A}", "style": "Boxes"}), "has no `style`"),
        (json!({"type": "color_by_value", "field": "{A}", "horizontal": 3}), "has no `horizontal`"),
        (json!({"type": "color_by_value", "field": "{A}", "use_default_position": false}), "no position of its own"),
        (json!({"type": "color_by_value", "field": "{A}", "coloring_method": "split"}), "unique or range"),
        (json!({"type": "color_by_value", "field": "{A}", "assignments": [{"value": "1"}]}), "needs `fill`"),
        (json!({"type": "color_by_value", "field": "{A}", "assignments": [{"value": "1", "fill": "default"}]}), "must be a colour"),
        (json!({"type": "color_by_value", "field": "{A}", "assignments": [{"value": "1", "fill": "red"}]}), "colour"),
        (
            json!({"type": "color_by_value", "field": "{A}", "coloring_method": "range", "assignments": [{"from": 1, "fill": "#000000"}]}),
            "needs `to`",
        ),
        (json!({"type": "text", "field": "{A}", "horizontal": 7}), "from 0 to 6"),
        (json!({"type": "text", "field": "{A}", "vertical": "sideways"}), "from 0 to 6"),
        (json!({"type": "text", "field": "{A}", "colour": "#000000"}), "an item has no `colour`"),
        (
            json!({"type": "icon_set", "field": "{A}", "rules": [{"operator": "near"}, {"operator": "not_used"}, {"operator": "not_used"}, {"operator": "not_used"}, {"operator": "not_used"}]}),
            "no operator `near`",
        ),
        (
            json!({"type": "icon_set", "field": "{A}", "rules": [{"operator": "equals", "operands": [1, 2]}, {"operator": "not_used"}, {"operator": "not_used"}, {"operator": "not_used"}, {"operator": "not_used"}]}),
            "takes one operand",
        ),
        (json!({"type": "text", "field": "{A}", "details": {"Label": ["x"]}}), "must be text"),
    ];
    for (item, words) in cases {
        let why = refused(&mut s, "data_graphic.define", one(item.clone()));
        assert!(why.contains(words), "{item}: {why}");
    }
    for field in ["{A}", "{A longer label}", "Width", "Sheet.5!Width", "Prop.Cost*2"] {
        run(&mut s, "data_graphic.define", one(text_item(field)));
    }
}

#[test]
fn list_answers_the_definition_a_shape_names_and_its_items() {
    let mut s = blank_session();
    two_items(&mut s);
    let shape = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    let other = drop_shape(&mut s, "rectangle", 5.0, 2.0);
    assert_eq!(run(&mut s, "data_graphic.list", json!({}))["shapes"], json!([]));

    run(&mut s, "sheet.add_section", json!({"id": shape, "section": "User"}));
    run(&mut s, "sheet.add_row", json!({"id": shape, "section": "User", "name": "visDGDisplayFormat"}));
    run(&mut s, "sheet.set_cell", json!({"id": shape, "cell": "User.visDGDisplayFormat", "formula": "USE(\"Status\")"}));
    let listed = run(&mut s, "data_graphic.list", json!({}));
    assert_eq!(
        listed["shapes"],
        json!([{"shape": shape, "definition": "Status", "items": [{"type": "text", "field": "{Name}"}, {"type": "data_bar", "field": "{Progress}"}]}])
    );
    assert_eq!(run(&mut s, "data_graphic.list", json!({"id": other}))["shapes"], json!([]));
    assert_eq!(run(&mut s, "data_graphic.list", json!({"id": shape}))["shapes"].as_array().unwrap().len(), 1);
}

/// The model holds what a person's four cases need: a Text callout below the shape, a traffic signal on a text field, and a check or a cross on a Boolean field. Showing and hiding data
/// graphics is not a setting of a definition.
#[test]
fn the_model_holds_a_callout_below_and_icon_rules_on_text_and_truth_values() {
    let mut s = blank_session();
    let unused = json!({"operator": "not_used"});
    let equals = |value: Json| json!({"operator": "equals", "operands": [value]});
    run(
        &mut s,
        "data_graphic.define",
        json!({"name": "Review", "items": [
            {"type": "text", "field": "{System}", "horizontal": "center", "vertical": "below"},
            {"type": "icon_set", "field": "{Risk}", "style": "Traffic signal 1", "rules": [equals(json!("low")), equals(json!("medium")), equals(json!("high")), unused, unused]},
            {"type": "icon_set", "field": "{Compliant}", "style": "Status icons", "rules": [equals(json!(true)), equals(json!(false)), unused, unused, unused]},
            {"type": "color_by_value", "field": "{Compliant}", "assignments": [{"value": true, "fill": "#00ff00"}, {"value": false, "fill": "#ff0000"}]}
        ]}),
    );
    let found = only_definition(&mut s);
    // The Color by Value item stands first.
    let callout = &found["items"][1];
    assert_eq!(callout["use_default_position"], false);
    assert_eq!((&callout["horizontal"], &callout["vertical"]), (&json!(3), &json!(0)), "Center and Below Shape");
    let compared = |item: usize, rule: usize| found["items"][item]["rules"][rule]["operands"][0]["value"].clone();
    assert_eq!([compared(2, 0), compared(2, 1), compared(2, 2)], [json!("low"), json!("medium"), json!("high")]);
    // A truth is the text a Boolean Shape Data field shows.
    assert_eq!([compared(3, 0), compared(3, 1)], [json!("TRUE"), json!("FALSE")]);
    assert_eq!(found["items"][0]["assignments"][0]["value"], "TRUE");
    assert_eq!(found["items"][0]["assignments"][1]["value"], "FALSE");
}

#[test]
fn the_commands_need_a_drawing() {
    let mut s = Session::new();
    for (id, params) in [
        ("data_graphic.define", json!({"items": []})),
        ("data_graphic.edit", json!({"name": "X"})),
        ("data_graphic.item", json!({"name": "X", "item": text_item("{A}")})),
        ("data_graphic.item_delete", json!({"name": "X", "index": 1})),
        ("data_graphic.item_move", json!({"name": "X", "index": 1, "to": 1})),
    ] {
        let error = s.execute(id, &params).expect_err(id);
        assert!(error.to_string().contains("no document open"), "{id}: {error}");
    }
}
