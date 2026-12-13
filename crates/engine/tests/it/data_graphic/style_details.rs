//! The Details of a Data Bar style, an icon set and a Text style are the hidden Shape Data rows of the member of their item in the data graphic's master, and a `.vsdx` save
//! and a reopen give them back. The commands are called through `Session::execute`.

use diacraft_doc::{Cell, Document, Master, SectionKey, Shape};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use super::{doc, shape, user_of};
use crate::edit::drop_shape;
use crate::native_common::Dir;
use crate::{blank_session, check_session, run};

/// A rectangle with the Shape Data fields Progress and Target, which are numbers, and Status, which is words.
fn host(s: &mut Session) -> u32 {
    let id = drop_shape(s, "rectangle", 3.0, 5.0);
    let fields = json!([
        {"label": "Progress", "name": "Progress", "type": "number", "value": "42"},
        {"label": "Target", "name": "Target", "type": "number", "value": "80"},
        {"label": "Status", "name": "Status", "type": "string", "value": "On"}
    ]);
    run(s, "shapedata.define", json!({"id": id, "fields": fields}));
    id
}

fn rules() -> Json {
    json!([
        {"operator": "equals", "operands": ["1"]},
        {"operator": "between", "operands": [2, 50]},
        {"operator": "greater_than", "operands": [{"kind": "field", "value": "{Target}"}]},
        {"operator": "not_used"},
        {"operator": "not_used"}
    ])
}

/// A definition with one item of a Text style, three of Data Bar styles and two of icon sets, one of the stencil and one of DiaCraft's own, each with Details a person changed.
fn styles() -> Json {
    json!({
        "name": "Styles",
        "items": [
            {"type": "text", "field": "{Status}", "style": "Text callout",
             "details": {"Label": "State", "Callout Width": "1.5 in", "Label Position": "Right of Value", "Fill Type": "Filled"}},
            {"type": "data_bar", "field": "{Progress}", "style": "Multi-bar graph",
             "details": {"Maximum Value": "200", "Callout Height": "1.5 in", "Field 2": "{Target}", "Label 1": "Done", "Label 2": "Goal"}},
            {"type": "data_bar", "field": "{Progress}", "style": "Data bar 2", "details": {"Value Position": "Right", "Value Font Size": "10 pt"}},
            {"type": "data_bar", "field": "{Progress}", "style": "Thermometer", "details": {"Callout Offset": "Left", "Field 3": "{Target}"}},
            {"type": "icon_set", "field": "{Progress}", "style": "Icon set 1", "rules": rules()},
            {"type": "icon_set", "field": "{Progress}", "style": "Flags", "rules": rules()}
        ]
    })
}

fn listed(s: &mut Session) -> Json {
    run(s, "data_graphic.list", json!({}))["definitions"].clone()
}

fn text_of(cell: &Cell) -> String {
    cell.value.as_ref().map_or_else(String::new, |v| v.text().to_owned())
}

fn master_named<'a>(d: &'a Document, name: &str) -> &'a Master {
    let found: Vec<&Master> = d.masters.iter().map(|m| &**m).filter(|m| m.name_u.as_deref() == Some(name)).collect();
    assert_eq!(found.len(), 1, "one master called {name}");
    found[0]
}

/// The members of a data graphic's master, one for each item that draws.
fn members(d: &Document, name: &str) -> Vec<Shape> {
    let master = master_named(d, name);
    let top = master.shapes.iter().find(|s| !s.del).expect("a top shape");
    top.children.iter().filter(|c| !c.del).map(|c| (**c).clone()).collect()
}

/// The name of a hidden Shape Data row of a member of the master whose caption is `caption` and whose value is `value`, if a member has one.
fn hidden_row(members: &[Shape], caption: &str, value: &str) -> Option<String> {
    members.iter().find_map(|member| {
        let section = member.sheet.section(&SectionKey::new("Property", None))?;
        let row = section.rows.iter().filter(|r| !r.del).find(|r| {
            r.cells.get("Label").map(text_of).as_deref() == Some(caption)
                && r.cells.get("Value").map(text_of).as_deref() == Some(value)
                && r.cells.get("Invisible").map(text_of).as_deref() == Some("1")
        })?;
        row.name.as_deref().map(str::to_owned)
    })
}

#[test]
fn the_details_of_each_style_are_hidden_shape_data_rows_of_its_member() {
    let mut s = blank_session();
    run(&mut s, "data_graphic.define", styles());
    let found = members(doc(&s), "Styles");
    assert_eq!(found.len(), 6, "a member for each item");
    for (caption, value) in [
        ("Callout Width", "1.5 in"),
        ("Label Position", "Right of Value"),
        ("Fill Type", "Filled"),
        ("Maximum Value", "200"),
        ("Callout Height", "1.5 in"),
        ("Field 2", "{Target}"),
        ("Label 1", "Done"),
        ("Label 2", "Goal"),
        ("Value Position", "Right"),
        ("Callout Offset", "Left"),
        ("Field 3", "{Target}"),
    ] {
        let row = hidden_row(&found, caption, value).unwrap_or_else(|| panic!("no hidden Shape Data row says {caption} is {value}"));
        assert!(row.starts_with("msvCalloutProp"), "{caption}: {row}");
    }
    check_session(&s).unwrap();
}

#[test]
fn a_vsdx_save_and_reopen_keeps_the_details_of_a_text_style_a_data_bar_style_and_an_icon_set() {
    let dir = Dir::new();
    let mut s = blank_session();
    let id = host(&mut s);
    run(&mut s, "data_graphic.define", styles());
    run(&mut s, "data_graphic.apply", json!({"graphic": "Styles", "ids": [id]}));
    let before = listed(&mut s);
    let items = before[0]["items"].as_array().unwrap();
    assert_eq!(items.len(), 6);
    assert_eq!(items[1]["details"]["Callout Height"], "1.5 in");
    assert_eq!(items[1]["details"]["Field 2"], "{Target}");
    assert_eq!(items[4]["style"], "Icon set 1");
    assert_eq!(items[4]["rules"][1]["operator"], "between");
    let members_before = shape(&s, id).children.iter().filter(|c| user_of(c, "visDGCalloutItem").is_some()).count();
    assert!(members_before >= 5, "the shape draws the items that draw: {members_before}");

    let path = dir.path("styles.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut opened = blank_session();
    run(&mut opened, "file.open", json!({"path": path}));
    assert_eq!(listed(&mut opened), before, "the definition reopens exactly");
    let members_after = shape(&opened, id).children.iter().filter(|c| user_of(c, "visDGCalloutItem").is_some()).count();
    assert_eq!(members_after, members_before, "the shape keeps its members");
    // The Details rows are in the reopened master as they were saved.
    let found = members(doc(&opened), "Styles");
    assert!(hidden_row(&found, "Callout Height", "1.5 in").is_some(), "the Callout Height row is saved and read back");
    check_session(&opened).unwrap();
}

#[test]
fn a_style_chosen_for_an_item_keeps_the_details_it_starts_with_through_a_save() {
    let dir = Dir::new();
    let mut s = blank_session();
    for style in ["Data bar 1", "Data bar 3", "Progress circle", "Speedometer", "Star rating", "Stacked bar 2", "People rating"] {
        run(&mut s, "data_graphic.define", json!({"name": style, "items": [{"type": "data_bar", "field": "{Progress}", "style": style}]}));
    }
    let before = listed(&mut s);
    let path = dir.path("bars.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut opened = blank_session();
    run(&mut opened, "file.open", json!({"path": path}));
    assert_eq!(listed(&mut opened), before, "each style starts with its Details and keeps them");
    check_session(&opened).unwrap();
}
