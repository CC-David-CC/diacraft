//! A data graphic definition and the masters of its styles are held in the reference application's saved form (
//! and the reader's half). The commands are called through `Session::execute`; a master as a reference file holds it
//! is built in the test, since no file of the reference application is used.
//!
//! The order of the list and what a move changes are the reference's census reading of 2026-12-11: the list is the saved order of the members reversed, a move reorders the members, and no
//! item number changes. A Color by Value item has no member and stands after the others.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, FormulaSlot, Master, RawAttrs, RowKey, SectionKey, Shape, ShapeList, ShapeType, Sheet, Value};
use diacraft_engine::Session;
use diacraft_engine::draw::data_graphic::definition::{self, Definition, Horizontal, Item, ItemType, Operator, Vertical};
use serde_json::{Value as Json, json};

use super::doc;
use crate::{blank_session, check_session, run};

// ---- reading the model ---------------------------------------------------------------------------------------------------------

fn text_of(cell: &Cell) -> String {
    cell.value.as_ref().map_or_else(String::new, |v| v.text().to_owned())
}

fn row_cell<'a>(sheet: &'a Sheet, section: &str, row: &str, cell: &str) -> Option<&'a Cell> {
    sheet.section(&SectionKey::new(section, None))?.row(&RowKey::name(row))?.cells.get(cell)
}

/// The value of the `User` row `row`.
fn user(sheet: &Sheet, row: &str) -> Option<String> {
    row_cell(sheet, "User", row, "Value").map(text_of)
}

/// The value of one cell of the Shape Data row `row`.
fn prop(sheet: &Sheet, row: &str, cell: &str) -> Option<String> {
    row_cell(sheet, "Property", row, cell).map(text_of)
}

fn formula(cell: &Cell) -> String {
    match &cell.formula {
        FormulaSlot::Local(f) => f.source.to_string(),
        _ => String::new(),
    }
}

/// The names of the rows of a section, in order.
fn row_names(sheet: &Sheet, section: &str) -> Vec<String> {
    sheet
        .section(&SectionKey::new(section, None))
        .map_or_else(Vec::new, |s| s.rows.iter().filter_map(|r| r.name.as_deref().map(str::to_owned)).collect())
}

fn cell_value(sheet: &Sheet, name: &str) -> Option<String> {
    sheet.cell(name).map(text_of)
}

fn number(text: Option<String>) -> f64 {
    text.expect("the cell is there").parse().expect("a number")
}

pub(super) fn named<'a>(d: &'a Document, name: &str) -> &'a Master {
    let found: Vec<&Master> = d.masters.iter().map(|m| &**m).filter(|m| m.name_u.as_deref() == Some(name)).collect();
    assert_eq!(found.len(), 1, "one master called {name}");
    found[0]
}

/// The style masters: `MasterType` 34.
pub(super) fn style_masters(d: &Document) -> Vec<&Master> {
    d.masters.iter().map(|m| &**m).filter(|m| m.raw.get("MasterType") == Some("34")).collect()
}

/// The one top shape of a master.
pub(super) fn top(master: &Master) -> &Shape {
    assert_eq!(master.shapes.len(), 1, "one top shape");
    master.shapes.get(0).expect("a top shape")
}

pub(super) fn members(master: &Master) -> Vec<&Shape> {
    top(master).children.iter().map(|c| &**c).collect()
}

fn item_ids(master: &Master) -> Vec<String> {
    members(master).iter().map(|m| user(&m.sheet, "visDGItemID").unwrap_or_default()).collect()
}

/// A shape and every shape inside it.
fn every(shape: &Shape) -> Vec<&Shape> {
    let mut out = vec![shape];
    for child in shape.children.iter() {
        out.extend(every(child));
    }
    out
}

/// The name of every named row of a master: of its page sheet and of every shape of it.
pub(super) fn all_row_names(master: &Master) -> Vec<String> {
    let mut out = Vec::new();
    let mut sheets: Vec<&Sheet> = vec![&master.sheet];
    for shape in master.shapes.iter() {
        sheets.extend(every(shape).into_iter().map(|s| &*s.sheet));
    }
    for sheet in sheets {
        for section in &sheet.sections {
            out.extend(section.rows.iter().filter_map(|r| r.name.as_deref().map(str::to_owned)));
        }
    }
    out
}

/// The one `visDGField…` row of a member: its name and value.
fn field_row(member: &Shape) -> (String, String) {
    let rows: Vec<String> = row_names(&member.sheet, "User").into_iter().filter(|n| n.starts_with("visDGField")).collect();
    assert_eq!(rows.len(), 1, "one visDGField row: {rows:?}");
    let value = user(&member.sheet, &rows[0]).unwrap_or_default();
    (rows[0].clone(), value)
}

fn v17(s: &mut Session) {
    run(
        s,
        "data_graphic.define",
        json!({"name": "Data Graphic", "items": [{"type": "text", "field": "{Name}"}, {"type": "data_bar", "field": "{Progress}"}]}),
    );
}

// ----: the definition master ----------------------------------------------------------------------------------------------

#[test]
fn a_new_definition_is_the_references_data_graphic_master() {
    let mut s = blank_session();
    v17(&mut s);
    let master = named(doc(&s), "Data Graphic");
    its_master_row_is_the_references(master);
    its_page_sheet_is_the_references(master);
    its_top_group_holds_a_member_for_each_item(master);
    let found = members(master);
    its_progress_bar_has_the_references_shape_data(&found[0].sheet);
    its_text_callout_has_the_references_shape_data(&found[1].sheet);
    // No part of DiaCraft's old storage.
    assert!(all_row_names(master).iter().all(|n| !n.starts_with("DiaCraftDefinition") && n != "DiaCraftItemType"));
    check_session(&s).unwrap();
}

pub(super) fn its_master_row_is_the_references(master: &Master) {
    assert_eq!(master.name.as_deref(), Some("Data Graphic"));
    for (attribute, value) in [
        ("Hidden", "1"),
        ("MasterType", "2"),
        ("IconSize", "0"),
        ("AlignName", "0"),
        ("MatchByName", "0"),
        ("IconUpdate", "0"),
        ("IsCustomName", "1"),
        ("IsCustomNameU", "1"),
        ("Prompt", ""),
    ] {
        assert_eq!(master.raw.get(attribute), Some(value), "{attribute}");
    }
    assert_eq!(master.pattern_flags, Some(0), "PatternFlags");
    assert!(master.unique_id.is_some() && master.raw.get("BaseID").is_some());
}

pub(super) fn its_page_sheet_is_the_references(master: &Master) {
    // The page-sheet cells.
    for (cell, value) in [
        ("PageWidth", 8.5),
        ("PageHeight", 11.0),
        ("PageScale", 1.0),
        ("DrawingScale", 1.0),
        ("DrawingSizeType", 0.0),
        ("DrawingScaleType", 0.0),
        ("DrawingResizeType", 1.0),
        ("InhibitSnap", 0.0),
        ("PageLockReplace", 0.0),
        ("PageLockDuplicate", 0.0),
        ("UIVisibility", 0.0),
        ("ShdwType", 0.0),
        ("ShdwObliqueAngle", 0.0),
        ("ShdwScaleFactor", 1.0),
        ("ShdwOffsetX", 0.125),
        ("ShdwOffsetY", -0.125),
    ] {
        assert_eq!(number(cell_value(&master.sheet, cell)), value, "{cell}");
    }
    // The six User rows, in order, and no row of DiaCraft's own.
    let rows = row_names(&master.sheet, "User");
    assert_eq!(rows, ["visUSEType", "visDGVisible", "visDGShowBorder", "visDGHideText", "visDGNextItemID", "msvDGCalloutGap"]);
    for (row, value) in rows.iter().zip(["1", "1", "0", "0", "3", "0.0625"]) {
        assert_eq!(user(&master.sheet, row).as_deref(), Some(value), "{row}");
        let prompt = row_cell(&master.sheet, "User", row, "Prompt").map(text_of).unwrap_or_default();
        assert_eq!(prompt, if row == "visDGVisible" { "FALSE" } else { "" }, "the prompt of {row}");
    }
    // One layer row, "Data Graphic".
    let layers = master.sheet.section(&SectionKey::new("Layer", None)).expect("a Layer section");
    assert_eq!(layers.rows.len(), 1);
    let layer = layers.row(&RowKey::Ix(0)).expect("row IX 0");
    for (cell, value) in [
        ("Name", "Data Graphic"),
        ("NameUniv", "Data Graphic"),
        ("Color", "255"),
        ("ColorTrans", "0"),
        ("Status", "0"),
        ("Visible", "1"),
        ("Print", "1"),
        ("Active", "0"),
        ("Lock", "0"),
        ("Snap", "1"),
        ("Glue", "1"),
    ] {
        assert_eq!(layer.cells.get(cell).map(text_of).as_deref(), Some(value), "the layer's {cell}");
    }
}

pub(super) fn its_top_group_holds_a_member_for_each_item(master: &Master) {
    // One top group, with the default position as a point.
    let group = top(master);
    assert_eq!(group.kind, ShapeType::Group);
    assert_eq!((group.name_u.as_deref(), group.master), (None, None));
    assert_eq!(cell_value(&group.sheet, "LayerMember"), None);
    assert_eq!(user(&group.sheet, "visDGDefaultPos").as_deref(), Some("PNT(6,3)"));

    // The members, the highest item number first.
    let found = members(master);
    assert_eq!(found.len(), 2);
    assert_eq!(item_ids(master), ["2", "1"]);
    let names: Vec<_> = found.iter().map(|m| m.name_u.as_deref().unwrap_or_default()).collect();
    assert_eq!(names, ["Progress bar", "Text callout"]);
    let mut field_rows = Vec::new();
    for (member, field) in found.iter().zip(["{Progress}", "{Name}"]) {
        assert_eq!(member.kind, ShapeType::Group);
        assert_eq!((member.master, member.master_shape), (None, None), "not an instance");
        assert_eq!(user(&member.sheet, "visDGDefaultPos").as_deref(), Some("1"));
        assert_eq!(user(&member.sheet, "visDGCalloutField").as_deref(), Some(field));
        assert_eq!(user(&member.sheet, "visDGUseMaster").as_deref(), Some("254"));
        for (row, value) in [("visDGCalloutItem", "5"), ("visDGStackHeight", "0"), ("visVersion", "15")] {
            assert_eq!(user(&member.sheet, row).as_deref(), Some(value), "{row}");
        }
        let (name, value) = field_row(member);
        assert_eq!(value, field);
        let suffix = name.strip_prefix("visDGField").unwrap();
        assert!(!suffix.is_empty() && suffix.chars().all(|c| c.is_ascii_digit() || ('A'..='F').contains(&c)), "{name}: upper-case hexadecimal");
        let reference = row_cell(&member.sheet, "User", "visDGCalloutField", "Value").map(formula).unwrap();
        assert_eq!(reference, format!("User.{name}"), "visDGCalloutField refers to the field row");
        field_rows.push(name);
        let inside = every(member);
        assert!(inside.len() > 1, "a member holds sub-shapes");
        for part in inside {
            assert_eq!(cell_value(&part.sheet, "LayerMember").as_deref(), Some("0"), "on the layer");
        }
    }
    assert_ne!(field_rows[0], field_rows[1], "the two field rows differ");
    assert_eq!(field_rows, ["visDGField1", "visDGField0"], "numbers are given from the lowest, in the order the items were made");
}

/// The Shape Data rows with their values, in the file's order.
pub(super) fn its_progress_bar_has_the_references_shape_data(bar: &Sheet) {
    assert_eq!(
        row_names(bar, "Property"),
        [
            "msvCalloutPropMin",
            "msvCalloutPropMax",
            "msvCalloutPropValuePosition",
            "msvCalloutPropValueFormat",
            "msvCalloutPropValueSize",
            "msvCalloutPropLabelPosition",
            "msvCalloutPropLabel",
            "msvCalloutPropLabelSize",
            "msvCalloutPropOffset",
            "msvCalloutPropWidth",
            "msvCalloutField"
        ]
    );
    for (row, label, kind, value) in [
        ("msvCalloutPropMin", "Minimum Value", "2", "0"),
        ("msvCalloutPropMax", "Maximum Value", "2", "100"),
        ("msvCalloutPropValuePosition", "Value Position", "1", "Interior"),
        ("msvCalloutPropValueFormat", "Value Format", "0", ""),
        ("msvCalloutPropValueSize", "Value Font Size", "2", "0.1111111111111111"),
        ("msvCalloutPropLabelPosition", "Label Position", "1", "Top"),
        ("msvCalloutPropLabel", "Label", "0", "[Default]"),
        ("msvCalloutPropLabelSize", "Label Font Size", "2", "0.1111111111111111"),
        ("msvCalloutPropOffset", "Callout Offset", "1", "None"),
        ("msvCalloutPropWidth", "Callout Width", "2", "0"),
    ] {
        assert_eq!(prop(bar, row, "Label").as_deref(), Some(label), "{row}");
        assert_eq!(prop(bar, row, "Type").as_deref(), Some(kind), "{row}");
        assert_eq!(prop(bar, row, "Value").as_deref(), Some(value), "{row}");
        assert_eq!(prop(bar, row, "Invisible").as_deref(), Some("1"), "{row}");
    }
    assert_eq!(prop(bar, "msvCalloutPropValuePosition", "Format").as_deref(), Some("Not Shown;Left;Right;Top;Bottom;Interior"));
    assert_eq!(prop(bar, "msvCalloutPropOffset", "Format").as_deref(), Some("Left;None;Right"));
}

/// The same of the Text callout.
pub(super) fn its_text_callout_has_the_references_shape_data(text: &Sheet) {
    assert_eq!(
        row_names(text, "Property"),
        [
            "msvCalloutPropShowValue",
            "msvCalloutPropValueFormat",
            "msvCalloutPropValueSize",
            "msvCalloutPropLabelPosition",
            "msvCalloutPropLabel",
            "msvCalloutPropLabelSize",
            "msvCalloutPropBorder",
            "msvCalloutPropFill",
            "msvCalloutPropOffset",
            "msvCalloutPropWidth",
            "msvCalloutField"
        ]
    );
    for (row, kind, value) in [
        ("msvCalloutPropShowValue", "3", "1"),
        ("msvCalloutPropLabelPosition", "1", "Left of Value"),
        ("msvCalloutPropBorder", "1", "Bottom"),
        ("msvCalloutPropFill", "1", "None"),
        ("msvCalloutPropOffset", "1", "None"),
        ("msvCalloutPropWidth", "2", "0"),
    ] {
        assert_eq!(prop(text, row, "Type").as_deref(), Some(kind), "{row}");
        assert_eq!(prop(text, row, "Value").as_deref(), Some(value), "{row}");
    }
    assert_eq!(
        prop(text, "msvCalloutPropLabelPosition", "Format").as_deref(),
        Some("Not Shown;Left of Value;Right of Value;Above Value;Below Value")
    );
    assert_eq!(prop(text, "msvCalloutPropBorder", "Format").as_deref(), Some("None;Bottom;Outline"));
    assert_eq!(prop(text, "msvCalloutPropFill", "Format").as_deref(), Some("None;Filled"));
}

/// The cells the list answers are those it answered before the form changed, with the defaults of the rows as the reference saves them (a Callout Width of 0 on both styles).
#[test]
fn list_answers_the_items_as_the_commands_give_them() {
    let mut s = blank_session();
    run(
        &mut s,
        "data_graphic.define",
        json!({"name": "Status", "items": [{"type": "text", "field": "{Name}"}, {"type": "data_bar", "field": "{Progress}"}]}),
    );
    assert_eq!(
        run(&mut s, "data_graphic.list", json!({}))["definitions"],
        json!([{
            "name": "Status", "hidden": false, "show_border": false, "hides_text": false,
            "default_position": {"horizontal": 6, "vertical": 3},
            "items": [
                {"type": "text", "field": "{Name}", "style": "Text callout", "use_default_position": true, "horizontal": 6, "vertical": 3, "tag": "",
                 "details": {"Show Value": "Yes", "Value Format": "", "Value Font Size": "8 pt", "Label Position": "Left of Value", "Label": "Default",
                             "Label Font Size": "8 pt", "Border Type": "Bottom", "Fill Type": "None", "Callout Offset": "None", "Callout Width": "0"}},
                {"type": "data_bar", "field": "{Progress}", "style": "Progress bar", "use_default_position": true, "horizontal": 6, "vertical": 3, "tag": "",
                 "details": {"Minimum Value": "0", "Maximum Value": "100", "Value Position": "Interior", "Value Format": "", "Value Font Size": "8 pt",
                             "Label Position": "Top", "Label": "Default", "Label Font Size": "8 pt", "Callout Offset": "None", "Callout Width": "0"}}
            ]
        }])
    );
}

// ----: the style masters --------------------------------------------------------------------------------------------------

#[test]
fn each_style_in_use_has_one_master_of_its_own_with_its_rows_and_defaults() {
    let mut s = blank_session();
    v17(&mut s);
    the_style_masters_are_the_references(doc(&s));
    // A second definition with a Progress bar adds no third style master.
    run(&mut s, "data_graphic.define", json!({"name": "Second", "items": [{"type": "data_bar", "field": "{Cost}"}]}));
    assert_eq!(style_masters(doc(&s)).len(), 2);
    // Its field takes the lowest number no data graphic of the drawing has.
    let (name, _) = field_row(members(named(doc(&s), "Second"))[0]);
    assert_eq!(name, "visDGField2");
    check_session(&s).unwrap();
}

/// On the masters of any drawing: the model's, or the one a file holds (reads the file with the format's reader alone).
pub(super) fn the_style_masters_are_the_references(d: &Document) {
    let mut found: Vec<&str> = style_masters(d).iter().filter_map(|m| m.name_u.as_deref()).collect();
    found.sort_unstable();
    assert_eq!(found, ["Progress bar", "Text callout"]);
    for (name, kind, rows) in [
        (
            "Progress bar",
            "Data Bar",
            [("msvCalloutPropMin", "0"), ("msvCalloutPropValuePosition", "Interior"), ("msvCalloutPropLabelPosition", "Top")],
        ),
        (
            "Text callout",
            "Text Callout",
            [("msvCalloutPropShowValue", "1"), ("msvCalloutPropLabelPosition", "Left of Value"), ("msvCalloutPropBorder", "Bottom")],
        ),
    ] {
        let master = named(d, name);
        for (attribute, value) in
            [("Hidden", "1"), ("MasterType", "34"), ("IconSize", "1"), ("AlignName", "2"), ("Prompt", name), ("MatchByName", "0")]
        {
            assert_eq!(master.raw.get(attribute), Some(value), "{name}: {attribute}");
        }
        assert!(master.unique_id.is_some() && master.raw.get("BaseID").is_some());
        assert_eq!(number(cell_value(&master.sheet, "PageWidth")), 1.0);
        assert_eq!(number(cell_value(&master.sheet, "PageHeight")), 0.5);
        assert_eq!(number(cell_value(&master.sheet, "DrawingSizeType")), 3.0);
        assert_eq!(number(cell_value(&master.sheet, "DrawingScale")), 0.039_370_078_740_157_48);
        let group = top(master);
        assert_eq!(group.kind, ShapeType::Group);
        for (row, value) in
            [("msvCalloutType", kind), ("visDGDefaultPos", "0"), ("visDGCalloutItem", "5"), ("visDGStackHeight", "0"), ("visVersion", "15")]
        {
            assert_eq!(user(&group.sheet, row).as_deref(), Some(value), "{name}: {row}");
        }
        for (row, value) in rows {
            assert_eq!(prop(&group.sheet, row, "Value").as_deref(), Some(value), "{name}: {row}");
        }
        assert_eq!(prop(&group.sheet, "msvCalloutField", "SortKey").as_deref(), Some("Label"));
        assert!(!prop(&group.sheet, "msvCalloutField", "Value").unwrap_or_default().is_empty(), "a sample");
        // The editor kind is the prompt.
        let prompt = |row: &str| prop(&group.sheet, row, "Prompt").unwrap_or_default();
        if name == "Text callout" {
            for (row, editor) in [
                ("msvCalloutPropShowValue", "Bool"),
                ("msvCalloutPropValueFormat", "Format"),
                ("msvCalloutPropValueSize", "Font"),
                ("msvCalloutPropLabelPosition", "List"),
                ("msvCalloutPropLabel", "String"),
                ("msvCalloutPropLabelSize", "Font"),
                ("msvCalloutPropBorder", "List"),
                ("msvCalloutPropFill", "List"),
                ("msvCalloutPropOffset", "List"),
                ("msvCalloutPropWidth", "Number"),
            ] {
                assert_eq!(prompt(row), editor, "{row}");
            }
        } else {
            assert_eq!(
                (prompt("msvCalloutPropMin"), prompt("msvCalloutPropValueFormat"), prompt("msvCalloutPropLabel")),
                ("Number".to_owned(), "Format".to_owned(), "String".to_owned())
            );
        }
        assert!(group.children.len() > 1, "{name}: DiaCraft's own drawing is inside");
    }
    // None of the reference's drawing row names, in either style master or in the definition master.
    for master in [named(d, "Progress bar"), named(d, "Text callout"), named(d, "Data Graphic")] {
        for row in all_row_names(master) {
            assert!(!["FullBarWidth", "BarLength", "LabelPos", "ValueText", "LabelPosition2"].contains(&row.as_str()), "{row}");
        }
    }
    // Each member names its style's master.
    for (member, style) in members(named(d, "Data Graphic")).iter().zip(["Progress bar", "Text callout"]) {
        let used = row_cell(&member.sheet, "User", "visDGUseMaster", "Value").map(formula).unwrap();
        assert_eq!(used, format!("USE(\"{style}\")"));
    }
}

#[test]
fn every_style_that_draws_gets_a_master_with_a_drawing_and_one_that_does_not_gets_none() {
    let mut s = blank_session();
    let item = |kind: &str, style: &str, n: usize| json!({"type": kind, "style": style, "field": format!("{{F{n}}}")});
    let styles = [
        ("text", "Sail Tag", true),
        ("data_bar", "Estuary Gauge", true),
        ("data_bar", "Ink Reservoir", true),
        ("data_bar", "Tidal Orbit", true),
        ("data_bar", "Harbor Dial", true),
        ("icon_set", "Flags", true),
        ("icon_set", "Filled circles", true),
        ("text", "Heading 2", true),
        // The styles draws.
        ("data_bar", "Thermometer", true),
        ("icon_set", "Icon set 1", true),
    ];
    let items: Vec<Json> = styles.iter().enumerate().map(|(n, (kind, style, _))| item(kind, style, n)).collect();
    run(&mut s, "data_graphic.define", json!({"name": "All", "items": items}));
    let d = doc(&s);
    for (kind, style, drawn) in styles {
        let master = named(d, style);
        assert_eq!(master.raw.get("MasterType"), Some("34"), "{style}");
        let group = top(master);
        let words = match (kind, style) {
            ("text", "Heading 2") => "Heading",
            ("text", _) => "Text Callout",
            ("data_bar", _) => "Data Bar",
            _ => "Icon Set",
        };
        assert_eq!(user(&group.sheet, "msvCalloutType").as_deref(), Some(words), "{style}");
        assert_eq!(!group.children.is_empty(), drawn, "{style}: a style DiaCraft does not draw yet has no drawing");
    }
    // The members of the definition are copies of the style masters, whatever the style.
    let found = members(named(d, "All"));
    assert_eq!(found.len(), 10);
    for member in found {
        let style = member.name_u.as_deref().unwrap();
        assert_eq!(every(member).len(), every(top(named(d, style))).len(), "{style}");
    }
    check_session(&s).unwrap();
}

#[test]
fn a_master_that_is_not_a_style_master_keeps_its_name_and_the_style_takes_a_number() {
    let mut d = Document::new_blank();
    d.add_master(Master { id: 7, name: Some(Arc::from("Text callout")), name_u: Some(Arc::from("Text callout")), ..Master::default() }).unwrap();
    let mut item = Definition::new("Mine");
    item.items.push(Item::new(ItemType::Text, "{Name}"));
    definition::put(&mut d, item).unwrap();
    let style = named(&d, "Text callout 2");
    assert_eq!(style.raw.get("MasterType"), Some("34"));
    assert_eq!(style.raw.get("Prompt"), Some("Text callout"), "the style it is");
    let member = members(named(&d, "Mine"))[0];
    assert_eq!(member.name_u.as_deref(), Some("Text callout"), "the member keeps the style's name");
    let used = row_cell(&member.sheet, "User", "visDGUseMaster", "Value").map(formula).unwrap();
    assert_eq!(used, "USE(\"Text callout 2\")");

    // The same style asked for again is found, not made a third time.
    let mut other = Definition::new("Other");
    other.items.push(Item::new(ItemType::Text, "{Cost}"));
    definition::put(&mut d, other).unwrap();
    assert_eq!(style_masters(&d).len(), 1);
}

// ----: numbers and order --------------------------------------------------------------------------------------------------

#[test]
fn the_items_keep_their_numbers_the_members_stand_in_the_reverse_of_the_list_and_a_move_reorders_them() {
    let mut s = blank_session();
    v17(&mut s);
    let status = json!({"type": "text", "field": "{Status}", "horizontal": "left", "vertical": "top"});
    run(&mut s, "data_graphic.item", json!({"name": "Data Graphic", "item": status}));
    let next = |s: &Session| user(&named(doc(s), "Data Graphic").sheet, "visDGNextItemID").unwrap();
    let master = named(doc(&s), "Data Graphic");
    assert_eq!(item_ids(master), ["3", "2", "1"]);
    let held: Vec<String> = members(master).iter().map(|m| field_row(m).1).collect();
    assert_eq!(held, ["{Status}", "{Progress}", "{Name}"]);
    assert_eq!(next(&s), "4");
    let found = members(master);
    assert_eq!(found[0].name_u.as_deref(), Some("Text callout"));
    let second = format!("Text callout.{}", found[2].id);
    assert_eq!(found[2].name_u.as_deref(), Some(second.as_str()), "the second member of the style is named with its own ID");
    assert_eq!(listed_fields(&mut s), ["{Name}", "{Progress}", "{Status}"]);

    run(&mut s, "data_graphic.item_move", json!({"name": "Data Graphic", "index": 3, "to": 2}));
    assert_eq!(listed_fields(&mut s), ["{Name}", "{Status}", "{Progress}"]);
    assert_eq!(item_ids(named(doc(&s), "Data Graphic")), ["2", "3", "1"], "the members are reordered and no number changes");
    assert_eq!(next(&s), "4");

    run(&mut s, "data_graphic.item_delete", json!({"name": "Data Graphic", "index": 3}));
    assert_eq!(item_ids(named(doc(&s), "Data Graphic")), ["3", "1"]);
    assert_eq!(next(&s), "4", "a number is never given twice");

    let added = run(
        &mut s,
        "data_graphic.item",
        json!({"name": "Data Graphic", "item": {"type": "color_by_value", "field": "{Cost}", "assignments": [{"value": "21", "fill": "#112233"}]}}),
    );
    assert_eq!(added["index"], 1, "a Color by Value item stands first");
    let master = named(doc(&s), "Data Graphic");
    assert_eq!(item_ids(master), ["3", "1"], "Color by Value draws no member");
    assert_eq!(next(&s), "5");
    let group = top(master);
    // A unique-value item on a field no shape holds (a text field) is the reference's row, a picked colour written as RGB.
    let texts: Vec<String> =
        row_names(&group.sheet, "User").into_iter().filter(|n| n.starts_with("visDGColorItem")).filter_map(|n| user(&group.sheet, &n)).collect();
    assert_eq!(texts, ["4'{Cost}'AD0('21','RGB(17,34,51)',u)R0"]);
    assert_eq!(user(&group.sheet, "DiaCraft4Field"), None);
    let order = ["{Cost}", "{Name}", "{Status}"];
    assert_eq!(listed_fields(&mut s), order, "it comes first");

    // Moving it down, or another item past it, changes nothing: no step.
    let steps = s.history().map_or(0, |h| h.undo_len());
    for (index, to) in [(1, 2), (1, 3), (2, 1), (3, 1)] {
        let moved = run(&mut s, "data_graphic.item_move", json!({"name": "Data Graphic", "index": index, "to": to}));
        assert_eq!(moved["changed"], false, "{index} to {to}");
    }
    assert_eq!(s.history().map_or(0, |h| h.undo_len()), steps);
    assert_eq!(listed_fields(&mut s), order);
    check_session(&s).unwrap();
}

/// The fields `data_graphic.list` answers for the first definition, in list order.
fn listed_fields(s: &mut Session) -> Vec<String> {
    let listed = run(s, "data_graphic.list", json!({}));
    listed["definitions"][0]["items"].as_array().unwrap().iter().map(|i| i["field"].as_str().unwrap().to_owned()).collect()
}

/// The census's own case: members Status 3, Progress 2 and Name 1 (the list Name, Progress, Status), and Status moved up once.
#[test]
fn one_move_up_reorders_the_members_and_changes_no_number() {
    let mut s = blank_session();
    run(
        &mut s,
        "data_graphic.define",
        json!({"name": "Data Graphic", "items": [{"type": "text", "field": "{Name}"}, {"type": "data_bar", "field": "{Progress}"}, {"type": "text", "field": "{Status}"}]}),
    );
    assert_eq!(item_ids(named(doc(&s), "Data Graphic")), ["3", "2", "1"], "a new graphic's members stand the highest number first");
    assert_eq!(listed_fields(&mut s), ["{Name}", "{Progress}", "{Status}"]);

    let steps = s.history().map_or(0, |h| h.undo_len());
    run(&mut s, "data_graphic.item_move", json!({"name": "Data Graphic", "index": 3, "to": 2}));
    assert_eq!(s.history().map_or(0, |h| h.undo_len()), steps + 1, "one undo step");
    assert_eq!(listed_fields(&mut s), ["{Name}", "{Status}", "{Progress}"]);
    let master = named(doc(&s), "Data Graphic");
    assert_eq!(item_ids(master), ["2", "3", "1"], "Progress, Status, Name");
    let held: Vec<String> = members(master).iter().map(|m| field_row(m).1).collect();
    assert_eq!(held, ["{Progress}", "{Status}", "{Name}"]);
    assert_eq!(user(&master.sheet, "visDGNextItemID").as_deref(), Some("4"));

    // An item with no member stands before those that have one, through a save and a reopen.
    run(&mut s, "data_graphic.item", json!({"name": "Data Graphic", "item": {"type": "color_by_value", "field": "{Cost}"}}));
    let order = ["{Cost}", "{Name}", "{Status}", "{Progress}"];
    assert_eq!(listed_fields(&mut s), order);
    let dir = crate::native_common::Dir::new();
    let path = dir.path("order.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut opened = blank_session();
    run(&mut opened, "file.open", json!({"path": path}));
    assert_eq!(listed_fields(&mut opened), order);
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(listed_fields(&mut s), ["{Name}", "{Progress}", "{Status}"]);
    check_session(&s).unwrap();
}

#[test]
fn a_second_member_of_a_style_is_named_with_its_id_and_is_still_that_style() {
    let mut s = blank_session();
    v17(&mut s);
    run(&mut s, "data_graphic.item", json!({"name": "Data Graphic", "item": {"type": "text", "field": "{Status}"}}));
    let names =
        |s: &Session| -> Vec<String> { members(named(doc(s), "Data Graphic")).iter().map(|m| m.name_u.as_deref().unwrap().to_owned()).collect() };
    let found = names(&s);
    let second = format!("Text callout.{}", members(named(doc(&s), "Data Graphic"))[2].id);
    assert_eq!(found, ["Text callout", "Progress bar", second.as_str()], "the first of each style in the file has the style's name");
    let listed = run(&mut s, "data_graphic.list", json!({}));
    let styles: Vec<&str> = listed["definitions"][0]["items"].as_array().unwrap().iter().map(|i| i["style"].as_str().unwrap()).collect();
    assert_eq!(styles, ["Text callout", "Progress bar", "Text callout"]);
    // An edit that keeps the style keeps the name, and the style master is not made again.
    run(&mut s, "data_graphic.item", json!({"name": "Data Graphic", "index": 3, "item": {"type": "text", "field": "{Owner}"}}));
    assert_eq!(names(&s), found);
    assert_eq!(style_masters(doc(&s)).len(), 2);
    check_session(&s).unwrap();
}

#[test]
fn an_edit_of_an_item_keeps_its_number_and_its_field_row() {
    let mut s = blank_session();
    v17(&mut s);
    let before = field_row(members(named(doc(&s), "Data Graphic"))[1]).0;
    run(&mut s, "data_graphic.item", json!({"name": "Data Graphic", "index": 1, "item": {"type": "text", "field": "{Owner}"}}));
    let master = named(doc(&s), "Data Graphic");
    assert_eq!(item_ids(master), ["2", "1"]);
    let (row, field) = field_row(members(master)[1]);
    assert_eq!((row, field), (before, "{Owner}".to_owned()));
    assert_eq!(user(&master.sheet, "visDGNextItemID").as_deref(), Some("3"));

    // The same list given again changes nothing: no step.
    let steps = s.history().map_or(0, |h| h.undo_len());
    let listed = run(&mut s, "data_graphic.list", json!({}))["definitions"][0]["items"].clone();
    let done = run(&mut s, "data_graphic.edit", json!({"name": "Data Graphic", "items": listed}));
    assert_eq!(done["changed"], false);
    assert_eq!(s.history().map_or(0, |h| h.undo_len()), steps);
}

// ----: the settings, the border and the places ----------------------------------------------------------------------------

#[test]
fn the_settings_are_rows_of_the_master_and_show_border_writes_a_border_member() {
    let mut s = blank_session();
    v17(&mut s);
    let master = named(doc(&s), "Data Graphic");
    assert!(members(master).iter().all(|m| user(&m.sheet, "visDGMinBorderSize").is_none()), "no border member");

    run(
        &mut s,
        "data_graphic.edit",
        json!({"name": "Data Graphic", "show_border": true, "hides_text": true, "default_position": {"horizontal": "right", "vertical": "top"}}),
    );
    let master = named(doc(&s), "Data Graphic");
    for (row, value) in [("visDGShowBorder", "1"), ("visDGHideText", "1"), ("visDGVisible", "1")] {
        assert_eq!(user(&master.sheet, row).as_deref(), Some(value), "{row}");
    }
    assert_eq!(user(&top(master).sheet, "visDGDefaultPos").as_deref(), Some("PNT(4,4)"));
    let found = members(master);
    assert_eq!(found.len(), 3, "the border member comes first");
    let border = found[0];
    assert_eq!(user(&border.sheet, "visDGItemID"), None);
    for (row, value) in [("visDGDefaultPos", "0"), ("visDGCalloutItem", "Border"), ("visVersion", "15")] {
        assert_eq!(user(&border.sheet, row).as_deref(), Some(value), "{row}");
    }
    assert!(user(&border.sheet, "visDGMinBorderSize").is_some());
    assert!(border.children.is_empty() && row_names(&border.sheet, "Property").is_empty());

    // Hidden from the gallery is visDGVisible 0.
    run(&mut s, "data_graphic.define", json!({"name": "Data Graphic", "items": [], "hidden": true}));
    assert_eq!(user(&named(doc(&s), "Data Graphic").sheet, "visDGVisible").as_deref(), Some("0"));
    assert!(members(named(doc(&s), "Data Graphic")).is_empty(), "no item and no border");
}

#[test]
fn an_items_own_position_is_the_members_place_alone_and_no_row_of_diacraft_says_it() {
    let mut s = blank_session();
    run(
        &mut s,
        "data_graphic.define",
        json!({"name": "Data Graphic", "items": [
            {"type": "text", "field": "{Name}", "horizontal": "center", "vertical": "below", "tag": "note"},
            {"type": "data_bar", "field": "{Progress}"}
        ]}),
    );
    let master = named(doc(&s), "Data Graphic");
    let (bar, text) = (members(master)[0], members(master)[1]);
    assert_eq!(user(&bar.sheet, "visDGDefaultPos").as_deref(), Some("1"));
    assert_eq!((user(&bar.sheet, "DiaCraftHorizontal"), user(&bar.sheet, "DiaCraftVertical"), user(&bar.sheet, "DiaCraftTag")), (None, None, None));
    assert_eq!(user(&text.sheet, "visDGDefaultPos").as_deref(), Some("0"));
    assert_eq!((user(&text.sheet, "DiaCraftHorizontal"), user(&text.sheet, "DiaCraftVertical")), (None, None), "the place is the formula");
    assert_eq!(user(&text.sheet, "DiaCraftTag").as_deref(), Some("note"));
    // The member of the default position stands right of the group, the gap between them; the other stands under it, in the middle.
    let group = top(master);
    let (width, height) = (number(cell_value(&group.sheet, "Width")), number(cell_value(&group.sheet, "Height")));
    let close = |got: f64, want: f64, what: &str| assert!((got - want).abs() < 1e-6, "{what}: {got} for {want}");
    let at = |m: &Shape, cell: &str| number(cell_value(&m.sheet, cell));
    close(at(bar, "PinX") - at(bar, "Width") / 2.0, width + 0.0625, "the left edge of the bar");
    close(at(bar, "PinY"), height / 2.0, "the middle");
    close(at(text, "PinX"), width / 2.0, "the centre line");
    close(at(text, "PinY") + at(text, "Height") / 2.0, -0.0625, "the top of the item below the shape");
}

// ----: an own position ----------------------------------------------------------------------------------------------------

/// The lower and upper edge of a member along one direction, from its pin, its local pin and its size.
fn edges(member: &Shape, pin: &str, local: &str, size: &str) -> (f64, f64) {
    let length = number(cell_value(&member.sheet, size));
    let low = number(cell_value(&member.sheet, pin)) - cell_value(&member.sheet, local).map_or(length / 2.0, |t| t.parse().expect("a number"));
    (low, low + length)
}

#[test]
fn an_own_position_is_the_members_place_against_the_top_group_and_no_row_of_diacraft() {
    let mut s = blank_session();
    v17(&mut s);
    let status = |h: &str, v: &str| json!({"type": "text", "field": "{Status}", "horizontal": h, "vertical": v});
    run(&mut s, "data_graphic.item", json!({"name": "Data Graphic", "item": status("left", "top")}));
    let close = |got: f64, want: f64, what: &str| assert!((got - want).abs() < 1e-4, "{what}: {got} for {want}");
    let dir = crate::native_common::Dir::new();
    let cases = [("left", "top", 2, 4), ("center", "below", 3, 0), ("far_left", "middle", 0, 3)];
    for (n, (h, v, across, up)) in cases.into_iter().enumerate() {
        if n > 0 {
            run(&mut s, "data_graphic.item", json!({"name": "Data Graphic", "index": 3, "item": status(h, v)}));
        }
        let master = named(doc(&s), "Data Graphic");
        let group = top(master);
        let (width, height) = (number(cell_value(&group.sheet, "Width")), number(cell_value(&group.sheet, "Height")));
        close(width, 1.3333, "the top group's width");
        close(height, 1.0, "the top group's height");
        let found = members(master);
        let own = found[0];
        assert_eq!(field_row(own).1, "{Status}");
        assert_eq!(user(&own.sheet, "visDGDefaultPos").as_deref(), Some("0"));
        assert_eq!((user(&own.sheet, "DiaCraftHorizontal"), user(&own.sheet, "DiaCraftVertical")), (None, None), "{h} {v}");
        for other in &found[1..] {
            assert_eq!((user(&other.sheet, "DiaCraftHorizontal"), user(&other.sheet, "DiaCraftVertical")), (None, None), "at the default");
        }
        let (left, right) = edges(own, "PinX", "LocPinX", "Width");
        let (low, high) = edges(own, "PinY", "LocPinY", "Height");
        match n {
            0 => {
                close(left, 0.0, "the left edge on the group's");
                close(high, height, "the top edge on the group's");
            }
            1 => {
                close((left + right) / 2.0, width / 2.0, "the centre across");
                close(high, -0.0625, "the top edge below the group");
            }
            _ => {
                close(right, -0.0625, "the right edge left of the group");
                close((low + high) / 2.0, height / 2.0, "the middle");
            }
        }
        let path = dir.path(&format!("own{n}.vsdx"));
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut opened = blank_session();
        run(&mut opened, "file.open", json!({"path": path}));
        let item = run(&mut opened, "data_graphic.list", json!({}))["definitions"][0]["items"][2].clone();
        assert_eq!((&item["use_default_position"], &item["horizontal"], &item["vertical"]), (&json!(false), &json!(across), &json!(up)), "{h} {v}");
    }
    check_session(&s).unwrap();
}

// ----: a master as the reference saves it ---------------------------------------------------------------------------------

fn string(value: &str) -> Cell {
    Cell::constant(Value::from_text(value)).with_unit("STR")
}

fn bare(value: &str) -> Cell {
    Cell::constant(Value::from_text(value))
}

fn put_row(sheet: &mut Sheet, section: &str, row: &str, cell: &str, value: Cell) {
    sheet.set_cell(&CellAddr::in_row(section, None, RowKey::name(row), cell), value).unwrap();
}

fn put_user(shape: &mut Shape, row: &str, value: Cell) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    put_row(sheet, "User", row, "Value", value);
}

/// A hidden Shape Data row as the reference saves a Details setting.
fn put_detail(shape: &mut Shape, row: &str, label: &str, kind: &str, value: Cell) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    put_row(sheet, "Property", row, "Value", value);
    put_row(sheet, "Property", row, "Label", string(label));
    put_row(sheet, "Property", row, "Type", bare(kind));
    put_row(sheet, "Property", row, "Invisible", bare("1"));
}

fn named_shape(id: u32, name: Option<&str>, kind: ShapeType) -> Shape {
    Shape { name_u: name.map(Arc::from), name: name.map(Arc::from), kind, ..Shape::new(id) }
}

/// The member of the reference's form for an item: the rows that tie it to the data graphic, and a drawing row of the reference's own, which DiaCraft keeps and never reads.
fn reference_member(id: u32, style: &str, kind: &str, number: &str, field: &str, suffix: &str) -> Shape {
    let mut member = named_shape(id, Some(style), ShapeType::Group);
    put_user(&mut member, "msvCalloutType", string(kind));
    put_user(&mut member, "visDGCalloutItem", bare("5"));
    put_user(&mut member, "visDGStackHeight", bare("0"));
    put_user(&mut member, "visVersion", bare("15"));
    put_user(&mut member, "FullBarWidth", bare("1"));
    put_user(&mut member, "visDGItemID", bare(number));
    put_user(&mut member, "visDGDefaultPos", bare("1"));
    put_user(&mut member, &format!("visDGField{suffix}"), string(field));
    put_user(
        &mut member,
        "visDGCalloutField",
        Cell::with_formula(&format!("User.visDGField{suffix}"), Some(Value::from_text(field))).with_unit("STR"),
    );
    put_user(&mut member, "visDGUseMaster", Cell::with_formula(&format!("USE(\"{style}\")"), Some(Value::from_text("254"))));
    member
}

fn text_callout_member() -> Shape {
    let mut text = reference_member(9, "Text callout", "Text Callout", "1", "{Name}", "A8");
    put_detail(&mut text, "msvCalloutPropShowValue", "Show Value", "3", Cell::constant(Value::from_text("1")).with_unit("BOOL"));
    put_detail(&mut text, "msvCalloutPropValueFormat", "Value Format", "0", string(""));
    put_detail(&mut text, "msvCalloutPropValueSize", "Value Font Size", "2", bare("0.1111111111111111").with_unit("PT"));
    put_detail(&mut text, "msvCalloutPropLabelPosition", "Label Position", "1", string("Left of Value"));
    put_detail(&mut text, "msvCalloutPropLabel", "Label", "0", string("[Default]"));
    put_detail(&mut text, "msvCalloutPropLabelSize", "Label Font Size", "2", bare("0.1111111111111111").with_unit("PT"));
    put_detail(&mut text, "msvCalloutPropBorder", "Border Type", "1", string("Bottom"));
    put_detail(&mut text, "msvCalloutPropFill", "Fill Type", "1", string("None"));
    put_detail(&mut text, "msvCalloutPropOffset", "Callout Offset", "1", string("None"));
    put_detail(&mut text, "msvCalloutPropWidth", "Callout Width", "2", bare("0"));
    text
}

fn progress_bar_member() -> Shape {
    let mut bar = reference_member(6, "Progress bar", "Data Bar", "2", "{Progress}", "A7");
    put_detail(&mut bar, "msvCalloutPropMin", "Minimum Value", "2", bare("0"));
    put_detail(&mut bar, "msvCalloutPropMax", "Maximum Value", "2", bare("100"));
    put_detail(&mut bar, "msvCalloutPropValuePosition", "Value Position", "1", string("Interior"));
    put_detail(&mut bar, "msvCalloutPropValueFormat", "Value Format", "0", string(""));
    put_detail(&mut bar, "msvCalloutPropValueSize", "Value Font Size", "2", bare("0.1111111111111111").with_unit("PT"));
    put_detail(&mut bar, "msvCalloutPropLabelPosition", "Label Position", "1", string("Top"));
    put_detail(&mut bar, "msvCalloutPropLabel", "Label", "0", string("[Default]"));
    put_detail(&mut bar, "msvCalloutPropLabelSize", "Label Font Size", "2", bare("0.1111111111111111").with_unit("PT"));
    put_detail(&mut bar, "msvCalloutPropOffset", "Callout Offset", "1", string("None"));
    put_detail(&mut bar, "msvCalloutPropWidth", "Callout Width", "2", bare("0"));
    bar
}

/// A data graphic master as the reference saves it, with `members` in the top group and the next item number `next`.
fn reference_master(name: &str, next: &str, members: Vec<Shape>) -> Master {
    let mut sheet = Sheet::default();
    for (row, value) in [("visUSEType", "1"), ("visDGVisible", "1"), ("visDGShowBorder", "0"), ("visDGHideText", "0"), ("visDGNextItemID", next)] {
        put_row(&mut sheet, "User", row, "Value", bare(value));
    }
    put_row(&mut sheet, "User", "msvDGCalloutGap", "Value", bare("0.0625"));
    let mut group = named_shape(5, None, ShapeType::Group);
    put_user(&mut group, "visDGDefaultPos", Cell::with_formula("PNT(6,3)", Some(Value::from_text("PNT(6,3)"))).with_unit("PNT"));
    for member in members {
        group.push_member(Arc::new(member));
    }
    let mut raw = RawAttrs::new();
    for (key, value) in [("Hidden", "1"), ("MasterType", "2"), ("BaseID", "{0A0A0A0A-1111-2222-3333-444444444444}")] {
        raw.push(key, value);
    }
    let mut master = Master {
        id: 14,
        name: Some(Arc::from(name)),
        name_u: Some(Arc::from(name)),
        unique_id: Some(Arc::from("{0B0B0B0B-1111-2222-3333-444444444444}")),
        raw,
        sheet: Arc::new(sheet),
        ..Master::default()
    };
    master.edit_shapes(|list| list.push(Arc::new(group)));
    master
}

fn saved_by_the_reference() -> Master {
    reference_master("Data Graphic", "3", vec![progress_bar_member(), text_callout_member()])
}

fn detail<'a>(item: &'a Item, name: &str) -> Option<&'a str> {
    item.details.iter().find(|(n, _)| n == name).map(|(_, v)| v.as_str())
}

#[test]
fn a_master_in_the_references_form_is_read_as_the_same_definition() {
    let found = definition::read(&saved_by_the_reference()).expect("a definition");
    assert_eq!(found.name, "Data Graphic");
    assert!(!found.hidden && !found.show_border && !found.hides_text);
    assert_eq!((found.default_position.horizontal, found.default_position.vertical), (Horizontal::FarRight, Vertical::Middle));
    assert_eq!(found.items.len(), 2, "in the order of their numbers, not of the members");
    let (text, bar) = (&found.items[0], &found.items[1]);
    assert_eq!((text.kind, text.field.as_str(), text.style.as_str()), (ItemType::Text, "{Name}", "Text callout"));
    assert_eq!((bar.kind, bar.field.as_str(), bar.style.as_str()), (ItemType::DataBar, "{Progress}", "Progress bar"));
    assert!(text.use_default_position && bar.use_default_position);
    for (name, value) in [
        ("Show Value", "Yes"),
        ("Value Format", ""),
        ("Value Font Size", "8 pt"),
        ("Label Position", "Left of Value"),
        ("Label", "Default"),
        ("Label Font Size", "8 pt"),
        ("Border Type", "Bottom"),
        ("Fill Type", "None"),
        ("Callout Offset", "None"),
        ("Callout Width", "0"),
    ] {
        assert_eq!(detail(text, name), Some(value), "{name}");
    }
    assert_eq!(
        (detail(bar, "Minimum Value"), detail(bar, "Maximum Value"), detail(bar, "Value Position")),
        (Some("0"), Some("100"), Some("Interior"))
    );

    // What DiaCraft writes for the same two items reads the same way.
    let mut s = blank_session();
    v17(&mut s);
    let ours = definition::find(doc(&s), "data graphic").expect("ours");
    assert_eq!(ours.items.len(), 2);
    for (a, b) in ours.items.iter().zip(&found.items) {
        assert_eq!((a.kind, &a.field, &a.style, &a.details), (b.kind, &b.field, &b.style, &b.details));
    }
}

#[test]
fn master_type_does_not_say_what_is_a_data_graphic_the_next_item_row_does() {
    // A master of MasterType 2 without `visDGNextItemID` is an ordinary master.
    let mut ordinary = saved_by_the_reference();
    let mut sheet = Sheet::default();
    put_row(&mut sheet, "User", "visUSEType", "Value", bare("1"));
    ordinary.sheet = Arc::new(sheet);
    assert!(definition::read(&ordinary).is_none());
    assert!(!definition::is_definition(&ordinary));
    // And one with it and MasterType 5 is a data graphic.
    let mut odd = saved_by_the_reference();
    let mut raw = RawAttrs::new();
    raw.push("MasterType", "5");
    odd.raw = raw;
    assert!(definition::read(&odd).is_some());
    assert!(definition::is_definition(&odd));
}

// ----: an own position that only the member's place holds ----------------------------------------------------------

fn put_cells(shape: &mut Shape, cells: &[(&str, &str)]) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (cell, value) in cells {
        sheet.set_cell(&CellAddr::direct(cell), bare(value)).unwrap();
    }
}

/// The Text callout member with a position of its own, `width` wide and 0.25 high, pinned at `pin`, and no row that names the position.
fn own_member(width: &str, pin: (&str, &str)) -> Shape {
    let mut text = text_callout_member();
    put_user(&mut text, "visDGDefaultPos", bare("0"));
    put_cells(&mut text, &[("Width", width), ("Height", "0.25"), ("PinX", pin.0), ("PinY", pin.1)]);
    text
}

/// A data graphic master with these members in a top group 1.3333 by 1.
fn placed_master(members: Vec<Shape>) -> Master {
    let mut master = reference_master("Placed", "9", members);
    master.edit_shapes(|list| put_cells(Arc::make_mut(list.get_mut(0).expect("the group")), &[("Width", "1.3333"), ("Height", "1")]));
    master
}

/// The position of the item `at` of a master, which is the item's own.
fn own_position(master: &Master, at: usize) -> (Horizontal, Vertical) {
    let found = definition::read(master).expect("a definition");
    let item = &found.items[at];
    assert!(!item.use_default_position);
    (item.position.horizontal, item.position.vertical)
}

#[test]
fn an_items_own_position_is_read_from_the_members_place_when_no_row_names_it() {
    // Centred under the group: its top on the group's foot less the gap.
    let below = placed_master(vec![own_member("1", ("0.66665", "-0.1875"))]);
    assert_eq!(own_position(&below, 0), (Horizontal::Center, Vertical::Below));
    // As wide as the group, with the pins of Left and Top: Left, Center and Right all fit, and Center is taken.
    let wide = placed_master(vec![own_member("1.3333", ("0.66665", "0.875"))]);
    assert_eq!(own_position(&wide, 0), (Horizontal::Center, Vertical::Top));
    // A narrower one at Left is told from one at Center.
    let left = placed_master(vec![own_member("0.5", ("0.25", "0.875"))]);
    assert_eq!(own_position(&left, 0), (Horizontal::Left, Vertical::Top));
    // At no place: Center and Middle.
    let moved = placed_master(vec![own_member("0.5", ("3", "5"))]);
    assert_eq!(own_position(&moved, 0), (Horizontal::Center, Vertical::Middle));
}

/// A member of the reference's form for an own place: item `number`, `width` wide and 0.25 high, with the pins `x` and `y`, each a formula and its value (a formula of no text is a
/// number). The top group of `placed_master` is shape 5.
fn placed_by(number: u32, width: &str, x: (&str, &str), y: (&str, &str)) -> Shape {
    let mut member = own_member(width, ("0", "0"));
    member.id = 20 + number;
    put_user(&mut member, "visDGItemID", bare(&number.to_string()));
    for (cell, (formula, value)) in [("PinX", x), ("PinY", y)] {
        let held = if formula.is_empty() { bare(value) } else { Cell::with_formula(formula, Some(Value::from_text(value))) };
        Arc::make_mut(&mut member.sheet).set_cell(&CellAddr::direct(cell), held).unwrap();
    }
    member
}

/// The pins of the seven places in the reference's form, for a member 1.3333 wide and 0.25 high on a top group of 1.3333 by 1: each refers only to the cells its place needs.
/// A pin as a test writes it: a formula (none for a number) and its value.
type Pin = (&'static str, &'static str);

/// The seven places across and up, in the order.
const PLACES: [(Pin, Pin); 7] = [
    (("Width*(-0.5)-ThePage!User.msvDGCalloutGap", "-0.72915"), ("Height*(-0.5)-ThePage!User.msvDGCalloutGap", "-0.1875")),
    (("", "0"), ("", "0")),
    (("Width*0.5", "0.66665"), ("Height*0.5", "0.125")),
    (("Sheet.5!Width*0.5", "0.66665"), ("Sheet.5!Height*0.5", "0.5")),
    (("Sheet.5!Width-Width*0.5", "0.66665"), ("Sheet.5!Height-Height*0.5", "0.875")),
    (("Sheet.5!Width", "1.3333"), ("Sheet.5!Height", "1")),
    (("Sheet.5!Width+Width*0.5+ThePage!User.msvDGCalloutGap", "2.06245"), ("Sheet.5!Height+Height*0.5+ThePage!User.msvDGCalloutGap", "1.1875")),
];

#[test]
fn the_seven_places_are_read_from_the_cells_the_pins_refer_to_though_three_of_them_give_one_value() {
    // A package in the reference's form, with no row of DiaCraft's. Left, Center and Right all give 0.66665 across, and Bottom, Middle and Top differ only by the height.
    let members: Vec<Shape> = PLACES.iter().zip(1_u32..).map(|((x, y), number)| placed_by(number, "1.3333", *x, *y)).collect();
    let master = placed_master(members.into_iter().rev().collect());
    let found = definition::read(&master).expect("a definition");
    assert_eq!(found.items.len(), 7);
    for (item, k) in found.items.iter().zip(0_u8..) {
        assert!(!item.use_default_position);
        assert_eq!((item.position.horizontal.value(), item.position.vertical.value()), (k, k), "item {}", k + 1);
    }
}

#[test]
fn a_pin_of_diacrafts_own_form_is_read_by_the_values_a_row_of_diacrafts_wins_and_any_other_form_is_read_by_the_values() {
    // DiaCraft's own formulas refer to both sizes at every place: as wide as the group, Left and Top read as Center and Top.
    let ours = placed_by(1, "1.3333", ("Sheet.5!Width*0+Width*0.5", "0.66665"), ("Sheet.5!Height*1+(Height)*0-(0)-Height*0.5", "0.875"));
    assert_eq!(own_position(&placed_master(vec![ours]), 0), (Horizontal::Center, Vertical::Top));
    // A row of DiaCraft's wins over the cells.
    let mut rows = placed_by(1, "1.3333", ("Width*0.5", "0.66665"), ("Sheet.5!Height-Height*0.5", "0.875"));
    put_user(&mut rows, "DiaCraftHorizontal", bare("4"));
    put_user(&mut rows, "DiaCraftVertical", bare("0"));
    assert_eq!(own_position(&placed_master(vec![rows]), 0), (Horizontal::Right, Vertical::Below));
    // A formula a person wrote, over the shape's width alone but at no place: Center and Middle.
    let written = placed_by(1, "0.5", ("Sheet.5!Width*0.25", "0.3333"), ("Sheet.5!Height*0.25", "0.25"));
    assert_eq!(own_position(&placed_master(vec![written]), 0), (Horizontal::Center, Vertical::Middle));
}

#[test]
fn a_member_under_another_in_a_stack_takes_the_position_of_the_one_it_stands_under() {
    let upper = own_member("1", ("0.66665", "-0.1875"));
    let mut lower = progress_bar_member();
    put_user(&mut lower, "visDGDefaultPos", bare("0"));
    put_cells(&mut lower, &[("Width", "1"), ("Height", "0.25"), ("PinX", "0.66665")]);
    let pin = Cell::with_formula(&format!("Sheet.{}!PinY-Sheet.{}!Height*0.5-Height*0.5", upper.id, upper.id), Some(Value::from_text("-0.4375")));
    Arc::make_mut(&mut lower.sheet).set_cell(&CellAddr::direct("PinY"), pin).unwrap();
    let stack = placed_master(vec![lower, upper]);
    assert_eq!(own_position(&stack, 1), (Horizontal::Center, Vertical::Below));
}

#[test]
fn a_member_placed_by_its_pins_alone_keeps_them_until_its_item_is_edited() {
    let mut d = Document::new_blank();
    d.add_master(placed_master(vec![own_member("0.5", ("3", "5"))])).unwrap();
    let of_name = |d: &Document| -> (Option<String>, Option<String>, Option<String>) {
        let found = members(named(d, "Placed"));
        let member = found.into_iter().find(|m| field_row(m).1 == "{Name}").expect("the member");
        (cell_value(&member.sheet, "PinX"), cell_value(&member.sheet, "PinY"), user(&member.sheet, "DiaCraftHorizontal"))
    };
    let as_read = (Some("3".to_owned()), Some("5".to_owned()), None);
    let mut changed = definition::find(&d, "Placed").unwrap();
    changed.items.push(Item::new(ItemType::DataBar, "{Progress}"));
    definition::put(&mut d, changed).unwrap();
    assert_eq!(of_name(&d), as_read, "another item added leaves it where it is");

    let mut changed = definition::find(&d, "Placed").unwrap();
    changed.items[0].tag = "note".to_owned();
    definition::put(&mut d, changed).unwrap();
    let (x, y, row) = of_name(&d);
    assert_eq!(row, None, "no row of DiaCraft's says the position");
    assert_ne!((x, y), (as_read.0, as_read.1), "edited, it is placed again");
}

// ----: an item DiaCraft cannot read whole ----------------------------------------------------------------------------------

#[test]
fn an_item_diacraft_cannot_read_whole_is_listed_and_keeps_its_rows_until_it_is_edited() {
    let mut icons = reference_member(3, "Flags", "Icon Set", "1", "{Progress}", "1");
    put_user(&mut icons, "visDGIconField", string("{Progress}"));
    put_user(&mut icons, "msvCalloutIconCount", bare("5"));
    put_user(&mut icons, "msvCalloutIconNumber", bare("2"));
    let mut master = reference_master("Mixed", "3", vec![icons]);
    master.edit_shapes(|list| {
        let group = Arc::make_mut(list.get_mut(0).expect("the group"));
        put_user(group, "visDGColorItemA", string("2|{Name}|1|Alpha,#ff0000"));
    });
    let mut d = Document::new_blank();
    d.add_master(master).unwrap();

    let found = definition::find(&d, "Mixed").unwrap();
    assert_eq!(found.items.len(), 2);
    // The Color by Value item stands first.
    let (colours, icons) = (&found.items[0], &found.items[1]);
    assert_eq!((icons.kind, icons.field.as_str(), icons.style.as_str()), (ItemType::IconSet, "{Progress}", "Flags"));
    assert_eq!(icons.rules.len(), 5);
    assert!(icons.rules.iter().all(|r| r.operator == Operator::NotUsed));
    assert_eq!((colours.kind, colours.field.as_str()), (ItemType::ColorByValue, "{Name}"));
    assert!(colours.assignments.is_empty());

    // An edit of the definition that leaves both items as they are keeps their rows as read.
    let mut changed = found.clone();
    changed.hides_text = true;
    definition::put(&mut d, changed).unwrap();
    let master = named(&d, "Mixed");
    let member = members(master)[0];
    assert_eq!(user(&member.sheet, "msvCalloutIconNumber").as_deref(), Some("2"));
    assert_eq!(user(&member.sheet, "FullBarWidth").as_deref(), Some("1"), "a row DiaCraft does not read stays");
    assert_eq!(user(&member.sheet, "DiaCraftRule1"), None);
    assert_eq!(user(&top(master).sheet, "visDGColorItemA").as_deref(), Some("2|{Name}|1|Alpha,#ff0000"));
    let again = definition::find(&d, "Mixed").unwrap();
    assert_eq!(again.items.len(), 2);

    // An edit of the icon item writes it in DiaCraft's form.
    let mut changed = again;
    changed.items[1].rules[0].operator = Operator::Equals;
    changed.items[1].rules[0].first = Some(diacraft_engine::draw::data_graphic::definition::Operand {
        kind: diacraft_engine::draw::data_graphic::definition::OperandKind::Value,
        text: "5".to_owned(),
    });
    definition::put(&mut d, changed).unwrap();
    let member = members(named(&d, "Mixed"))[0];
    assert_eq!(user(&member.sheet, "DiaCraftRule1"), None, "no row of DiaCraft's rules");
    let chain = row_cell(&member.sheet, "User", "visDGCalloutIconNumber", "Value").map(formula).unwrap_or_default();
    assert!(chain.starts_with("IF("), "the rules are the formula of the member: {chain}");
    assert_eq!(user(&top(named(&d, "Mixed")).sheet, "visDGColorItemA").as_deref(), Some("2|{Name}|1|Alpha,#ff0000"), "the other item is kept");

    // An edit of the colour item writes it in DiaCraft's form too, and the reference's row goes.
    let mut changed = definition::find(&d, "Mixed").unwrap();
    changed.items[0].coloring = diacraft_engine::draw::data_graphic::definition::ColoringMethod::Range;
    definition::put(&mut d, changed).unwrap();
    let group = top(named(&d, "Mixed"));
    assert_eq!(user(&group.sheet, "visDGColorItemA"), None);
    assert_eq!(user(&group.sheet, "DiaCraft2Field").as_deref(), Some("{Name}"));
    assert_eq!(user(&group.sheet, "DiaCraft2Coloring").as_deref(), Some("range"));
}

#[test]
fn a_definition_replaced_keeps_its_master_its_identity_and_the_rows_diacraft_does_not_read() {
    let mut master = saved_by_the_reference();
    let mut sheet = (*master.sheet).clone();
    put_row(&mut sheet, "User", "acmeNote", "Value", string("kept"));
    put_row(&mut sheet, "User", "msvDGCalloutGap", "Value", bare("0.25"));
    master.sheet = Arc::new(sheet);
    let mut d = Document::new_blank();
    d.add_master(master).unwrap();
    let mut changed = definition::find(&d, "Data Graphic").unwrap();
    changed.show_border = true;
    assert!(definition::put(&mut d, changed).unwrap(), "it replaced one");
    let found = named(&d, "Data Graphic");
    assert_eq!(found.id, 14);
    assert_eq!(found.unique_id.as_deref(), Some("{0B0B0B0B-1111-2222-3333-444444444444}"));
    assert_eq!(found.raw.get("BaseID"), Some("{0A0A0A0A-1111-2222-3333-444444444444}"));
    assert_eq!(user(&found.sheet, "acmeNote").as_deref(), Some("kept"));
    assert_eq!(user(&found.sheet, "msvDGCalloutGap").as_deref(), Some("0.25"), "written as read");
    assert_eq!(user(&found.sheet, "visDGShowBorder").as_deref(), Some("1"));
    assert_eq!(item_ids(found), ["", "2", "1"], "the border first, then the members, the highest first");
    assert_eq!(user(&members(found)[1].sheet, "FullBarWidth").as_deref(), Some("1"));
}

// ----: hostile masters -----------------------------------------------------------------------------------------------------

#[test]
fn a_hostile_master_gives_no_panic_and_what_is_no_item_stays() {
    // A top shape that is not a group: no definition.
    let mut flat = saved_by_the_reference();
    flat.edit_shapes(|list| Arc::make_mut(list.get_mut(0).unwrap()).kind = ShapeType::Shape);
    assert!(definition::read(&flat).is_none());
    // Two top shapes: no definition.
    let mut two = saved_by_the_reference();
    two.edit_shapes(|list| list.push(Arc::new(named_shape(99, None, ShapeType::Group))));
    assert!(definition::read(&two).is_none());
    // No name, and no top shape at all.
    let mut nameless = saved_by_the_reference();
    nameless.name = None;
    nameless.name_u = None;
    assert!(definition::read(&nameless).is_none());
    let mut empty = saved_by_the_reference();
    empty.edit_shapes(|list| *list = ShapeList::from_vec(Vec::new()));
    assert!(definition::read(&empty).is_none());

    // A member with no number, one with a number another has, and numbers no item can have: no item, and the shape stays.
    let mut no_number = text_callout_member();
    Arc::make_mut(&mut no_number.sheet).remove_sections(|s| s.name.as_str() == "User");
    no_number.id = 20;
    let mut twin = progress_bar_member();
    twin.id = 21;
    let mut odd: Vec<Shape> = Vec::new();
    for (id, number) in [(30, "0"), (31, "-1"), (32, "99999999999999999999"), (33, "two"), (34, "")] {
        let mut m = text_callout_member();
        m.id = id;
        put_user(&mut m, "visDGItemID", bare(number));
        odd.push(m);
    }
    let mut all = vec![progress_bar_member(), text_callout_member(), no_number, twin];
    all.extend(odd);
    let hostile = reference_master("Hostile", "1", all);
    let found = definition::read(&hostile).unwrap();
    assert_eq!(found.items.len(), 2);
    let mut d = Document::new_blank();
    d.add_master(hostile).unwrap();
    let mut changed = definition::find(&d, "Hostile").unwrap();
    changed.items.push(Item::new(ItemType::Text, "{Added}"));
    definition::put(&mut d, changed).unwrap();
    // A next number at or below the highest: the new item takes one more than the highest.
    let master = named(&d, "Hostile");
    assert_eq!(user(&master.sheet, "visDGNextItemID").as_deref(), Some("4"));
    assert_eq!(item_ids(master).iter().filter(|n| *n == "3").count(), 1);
    assert_eq!(members(master).len(), 10, "the three items, and the seven shapes that are no item");

    // A default position that is no point, or past the values, is Far Right and Middle.
    for text in ["PNT(99,1)", "PNT(1,99)", "PNT(1)", "banana", "", "PNT(-1,0)", "PNT(NaN,1)"] {
        let mut master = saved_by_the_reference();
        master.edit_shapes(|list| put_user(Arc::make_mut(list.get_mut(0).unwrap()), "visDGDefaultPos", string(text)));
        let found = definition::read(&master).unwrap();
        assert_eq!((found.default_position.horizontal, found.default_position.vertical), (Horizontal::FarRight, Vertical::Middle), "{text:?}");
    }

    // More than 32 members: the first 32 in list order are items.
    let many: Vec<Shape> = (1..=40_u32)
        .map(|n| {
            let mut m = text_callout_member();
            m.id = 100 + n;
            put_user(&mut m, "visDGItemID", bare(&n.to_string()));
            m
        })
        .collect();
    let crowded = reference_master("Crowded", "41", many);
    let found = definition::read(&crowded).unwrap();
    assert_eq!(found.items.len(), 32);
    let mut d = Document::new_blank();
    d.add_master(crowded).unwrap();
    let mut changed = definition::find(&d, "Crowded").unwrap();
    changed.show_border = true;
    definition::put(&mut d, changed).unwrap();
    assert_eq!(definition::find(&d, "Crowded").unwrap().items.len(), 32);
}

// ---- the files keep the form -----------------------------------------------------------------------------------------------------

#[test]
fn a_saved_drawing_reopens_with_the_same_masters_and_rows() {
    let dir = crate::native_common::Dir::new();
    for name in ["form.diacraft", "form.vsdx", "form.odg"] {
        let mut s = blank_session();
        v17(&mut s);
        run(&mut s, "data_graphic.edit", json!({"name": "Data Graphic", "show_border": true}));
        let before = run(&mut s, "data_graphic.list", json!({}))["definitions"].clone();
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut opened = blank_session();
        run(&mut opened, "file.open", json!({"path": path}));
        assert_eq!(run(&mut opened, "data_graphic.list", json!({}))["definitions"], before, "{name}");
        let d = doc(&opened);
        assert_eq!(style_masters(d).len(), 2, "{name}");
        let master = named(d, "Data Graphic");
        assert_eq!(item_ids(master), ["", "2", "1"], "{name}");
        assert_eq!(user(&master.sheet, "visDGNextItemID").as_deref(), Some("3"), "{name}");
        assert_eq!(user(&top(master).sheet, "visDGDefaultPos").as_deref(), Some("PNT(6,3)"), "{name}");
        // A change after the reopen still takes the next number.
        run(&mut opened, "data_graphic.item", json!({"name": "Data Graphic", "item": {"type": "text", "field": "{Status}"}}));
        assert_eq!(item_ids(named(doc(&opened), "Data Graphic")), ["", "3", "2", "1"], "{name}");
        assert_eq!(style_masters(doc(&opened)).len(), 2, "{name}: the style master is found, not made again");
        check_session(&opened).unwrap();
    }
}
