//! The rules of an Icon Set item in the saved form, the host's layout row and the border (the reference census case of 2026-12-11).
//! The commands are called through `Session::execute`; a master as a reference file holds it is built in the test.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, FormulaSlot, Master, RawAttrs, RowKey, SectionKey, Shape, ShapeType, Sheet, Value};
use diacraft_engine::Session;
use diacraft_engine::draw::data_graphic::definition::{self, ItemType, Operator};
use serde_json::{Value as Json, json};

use super::{doc, shape, user_of};
use crate::edit::drop_shape;
use crate::native_common::Dir;
use crate::{blank_session, check_session, run};

// ---- reading the rows ----------------------------------------------------------------------------------------------------------

fn text_of(cell: &Cell) -> String {
    cell.value.as_ref().map_or_else(String::new, |v| v.text().to_owned())
}

fn user_cell<'a>(sheet: &'a Sheet, row: &str, cell: &str) -> Option<&'a Cell> {
    sheet.section(&SectionKey::new("User", None))?.row(&RowKey::name(row))?.cells.get(cell)
}

/// The value of the `User` row `row`.
fn user(sheet: &Sheet, row: &str) -> Option<String> {
    user_cell(sheet, row, "Value").map(text_of)
}

/// The formula of the `User` row `row`; empty for a row with none.
fn formula_of(sheet: &Sheet, row: &str) -> String {
    match user_cell(sheet, row, "Value").map(|c| &c.formula) {
        Some(FormulaSlot::Local(f)) => f.source.to_string(),
        _ => String::new(),
    }
}

/// The names of the `User` rows, in order.
fn user_rows(sheet: &Sheet) -> Vec<String> {
    sheet
        .section(&SectionKey::new("User", None))
        .map_or_else(Vec::new, |s| s.rows.iter().filter_map(|r| r.name.as_deref().map(str::to_owned)).collect())
}

/// The `visDGField` rows of a sheet by the number their suffix writes in hexadecimal digits: the suffix, the row's name and its value.
fn field_rows(sheet: &Sheet) -> Vec<(u32, String, String)> {
    let mut found: Vec<(u32, String, String)> = user_rows(sheet)
        .into_iter()
        .filter_map(|name| {
            let suffix = u32::from_str_radix(name.strip_prefix("visDGField")?, 16).ok()?;
            let value = user(sheet, &name).unwrap_or_default();
            Some((suffix, name, value))
        })
        .collect();
    found.sort();
    found
}

fn named<'a>(d: &'a Document, name: &str) -> &'a Master {
    let found: Vec<&Master> = d.masters.iter().map(|m| &**m).filter(|m| m.name_u.as_deref() == Some(name)).collect();
    assert_eq!(found.len(), 1, "one master called {name}");
    found[0]
}

fn top(master: &Master) -> &Shape {
    assert_eq!(master.shapes.len(), 1, "one top shape");
    master.shapes.get(0).expect("a top shape")
}

fn members(master: &Master) -> Vec<&Shape> {
    top(master).children.iter().map(|c| &**c).collect()
}

// ---- the definitions of the vectors ---------------------------------------------------------------------------------------------

/// The rules: 1 "greater than or equal to" 60, 2 "between" 30 and 59, 3 "less than" 30, 4 and 5 [Not Used].
fn census_rules() -> Json {
    json!([
        {"operator": "greater_than_or_equal_to", "operands": [60]},
        {"operator": "between", "operands": [30, 59]},
        {"operator": "less_than", "operands": [30]},
        {"operator": "not_used"},
        {"operator": "not_used"}
    ])
}

fn signal(rules: Json) -> Json {
    json!({"type": "icon_set", "style": "Traffic signal 1", "field": "{Progress}", "horizontal": "left", "vertical": "top", "rules": rules})
}

fn define(s: &mut Session, name: &str, items: Json) {
    run(s, "data_graphic.define", json!({"name": name, "items": items}));
}

// ----: the member, written and read ---------------------------------------------------------------------------------------

#[test]
fn an_icon_sets_rules_are_visdgfield_rows_and_one_formula_and_no_row_of_diacrafts() {
    let mut s = blank_session();
    define(&mut s, "Signal", json!([signal(census_rules())]));
    let master = named(doc(&s), "Signal");
    let found = members(master);
    assert_eq!(found.len(), 1);
    let member = found[0];
    assert_eq!(member.name_u.as_deref(), Some("Traffic signal 1"));
    for (row, want) in [
        ("visDGItemID", "1"),
        ("msvCalloutType", "Icon Set"),
        ("visDGDefaultPos", "0"),
        ("visDGCalloutItem", "19"),
        ("msvCalloutIconCount", "5"),
        // The icon number is the style master's: the fourth icon of Traffic signal 1, as read.
        ("msvCalloutIconNumber", "3"),
    ] {
        assert_eq!(user(&member.sheet, row).as_deref(), Some(want), "{row}");
    }
    let fields = field_rows(&member.sheet);
    let values: Vec<&str> = fields.iter().map(|(_, _, v)| v.as_str()).collect();
    assert_eq!(values, ["30", "59", "60", "{Progress}"], "one row for each operand value, each once, and the field's last");
    let order: Vec<String> = user_rows(&member.sheet).into_iter().filter(|n| n.starts_with("visDGField")).collect();
    assert_eq!(order.last(), fields.last().map(|(_, name, _)| name), "the field's row is the last of the member's rows");
    let chain = formula_of(&member.sheet, "visDGCalloutIconNumber");
    assert!(chain.starts_with("IF("), "{chain}");
    // The formula refers to the field's row and to the rows of 30 and 60, not to 59's: the bounds of between are numbers in the formula, and their rows are written all the same.
    let refers = |value: &str| fields.iter().find(|(_, _, v)| v == value).map(|(_, name, _)| chain.contains(&format!("User.{name}")));
    assert_eq!((refers("{Progress}"), refers("30"), refers("60"), refers("59")), (Some(true), Some(true), Some(true), Some(false)), "{chain}");
    assert!(chain.contains("<=59"), "the second bound is a number in the formula: {chain}");
    let rows = user_rows(&member.sheet);
    assert!(rows.iter().all(|n| n != "visDGCalloutField" && n != "visDGIconField" && !n.starts_with("DiaCraftRule")), "{rows:?}");
    check_session(&s).unwrap();
}

fn rules_of(s: &mut Session) -> Json {
    run(s, "data_graphic.list", json!({}))["definitions"][0]["items"][0]["rules"].clone()
}

#[test]
fn the_rules_come_back_from_every_format_and_a_text_operand_is_a_row_of_its_own() {
    let dir = Dir::new();
    for name in ["rules.vsdx", "rules.diacraft", "rules.odg"] {
        let mut s = blank_session();
        define(&mut s, "Signal", json!([signal(census_rules())]));
        let before = rules_of(&mut s);
        assert_eq!(before[1]["operator"], "between");
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut opened = blank_session();
        run(&mut opened, "file.open", json!({"path": path}));
        assert_eq!(rules_of(&mut opened), before, "{name}");
        check_session(&opened).unwrap();
    }
    // Rule 1 changed to "equals" the text On: its operand is a row of its own, a text between double quotes.
    let mut s = blank_session();
    let rules = json!([
        {"operator": "equals", "operands": ["On"]},
        {"operator": "between", "operands": [30, 59]},
        {"operator": "less_than", "operands": [30]},
        {"operator": "not_used"},
        {"operator": "not_used"}
    ]);
    define(&mut s, "Signal", json!([signal(rules)]));
    let member = members(named(doc(&s), "Signal"))[0];
    let rows = field_rows(&member.sheet);
    let on = rows.iter().find(|(_, _, v)| v == "On").unwrap_or_else(|| panic!("no row holds On: {rows:?}"));
    assert_eq!(formula_of(&member.sheet, &on.1), "\"On\"", "the operand is a text between double quotes");
    let again = rules_of(&mut s);
    assert_eq!(again[0], json!({"operator": "equals", "operands": [{"kind": "value", "value": "On"}]}));
}

#[test]
fn every_operand_kind_and_a_blank_operand_come_back_as_they_were_set() {
    let mut s = blank_session();
    let rules = json!([
        {"operator": "equals", "operands": [{"kind": "date", "value": "2026-03-04"}]},
        {"operator": "between", "operands": [{"kind": "expression", "value": "20+20"}, {"kind": "field", "value": "{Target}"}]},
        {"operator": "contains", "operands": ["x\"y"]},
        {"operator": "not_between", "operands": [4]},
        {"operator": "does_not_equal", "operands": [40.0]}
    ]);
    define(&mut s, "Signal", json!([signal(rules)]));
    let before = rules_of(&mut s);
    let listed = run(&mut s, "data_graphic.list", json!({}))["definitions"][0]["items"].clone();
    run(&mut s, "data_graphic.edit", json!({"name": "Signal", "items": listed}));
    assert_eq!(rules_of(&mut s), before, "the same list again changes nothing");
    let dir = Dir::new();
    let path = dir.path("kinds.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut opened = blank_session();
    run(&mut opened, "file.open", json!({"path": path}));
    assert_eq!(rules_of(&mut opened), before);
}

// ---- a member whose formula is of another form --------------------------------------------------------------------------

fn string(value: &str) -> Cell {
    Cell::constant(Value::from_text(value)).with_unit("STR")
}

fn bare(value: &str) -> Cell {
    Cell::constant(Value::from_text(value))
}

fn put_row(sheet: &mut Sheet, row: &str, value: Cell) {
    sheet.set_cell(&CellAddr::in_row("User", None, RowKey::name(row), "Value"), value).unwrap();
}

fn put_user(shape: &mut Shape, row: &str, value: Cell) {
    put_row(Arc::make_mut(&mut shape.sheet), row, value);
}

/// An Icon Set member as a reference file holds it, with the formula `chain` in `visDGCalloutIconNumber`.
fn icon_member(chain: &str) -> Shape {
    let name: Arc<str> = Arc::from("Flags");
    let mut member = Shape { name: Some(Arc::clone(&name)), name_u: Some(name), kind: ShapeType::Group, ..Shape::new(3) };
    for (row, value) in [
        ("msvCalloutType", string("Icon Set")),
        ("visDGCalloutItem", bare("19")),
        ("visDGStackHeight", bare("0")),
        ("visVersion", bare("15")),
        ("visDGItemID", bare("1")),
        ("visDGDefaultPos", bare("1")),
        ("visDGField0", bare("30")),
        ("visDGField1", string("{Progress}")),
        ("msvCalloutIconCount", bare("5")),
        ("msvCalloutIconNumber", bare("3")),
        ("AcmeNote", string("kept")),
    ] {
        put_user(&mut member, row, value);
    }
    put_user(&mut member, "visDGCalloutIconNumber", Cell::with_formula(chain, Some(Value::from_text("2"))));
    member
}

fn reference_master(member: Shape) -> Master {
    let mut sheet = Sheet::default();
    for (row, value) in [("visUSEType", "1"), ("visDGVisible", "1"), ("visDGShowBorder", "0"), ("visDGHideText", "0"), ("visDGNextItemID", "2")] {
        put_row(&mut sheet, row, bare(value));
    }
    let mut group = Shape { kind: ShapeType::Group, ..Shape::new(5) };
    put_user(&mut group, "visDGDefaultPos", Cell::with_formula("PNT(6,3)", Some(Value::from_text("PNT(6,3)"))).with_unit("PNT"));
    group.push_member(Arc::new(member));
    let mut raw = RawAttrs::new();
    for (key, value) in [("Hidden", "1"), ("MasterType", "2")] {
        raw.push(key, value);
    }
    let mut master = Master {
        id: 14,
        name: Some(Arc::from("Mixed")),
        name_u: Some(Arc::from("Mixed")),
        unique_id: Some(Arc::from("{0B0B0B0B-1111-2222-3333-444444444444}")),
        raw,
        sheet: Arc::new(sheet),
        ..Master::default()
    };
    master.edit_shapes(|list| list.push(Arc::new(group)));
    master
}

#[test]
fn a_formula_of_another_form_lists_the_item_with_its_field_and_five_unused_rules_and_keeps_its_rows() {
    for chain in ["0", "IF(User.visDGField1>User.visDGField0,7,-1)", "SUM(User.visDGField0,User.visDGField1)"] {
        let mut d = Document::new_blank();
        d.add_master(reference_master(icon_member(chain))).unwrap();
        let found = definition::find(&d, "Mixed").expect("a definition");
        assert_eq!(found.items.len(), 1, "{chain}");
        let item = &found.items[0];
        assert_eq!((item.kind, item.field.as_str(), item.style.as_str()), (ItemType::IconSet, "{Progress}", "Flags"), "{chain}");
        assert_eq!(item.rules.len(), 5);
        assert!(item.rules.iter().all(|r| r.operator == Operator::NotUsed), "{chain}");

        // An edit that leaves the item as it is keeps its rows as read.
        let mut changed = found.clone();
        changed.hides_text = true;
        definition::put(&mut d, changed).unwrap();
        let member = members(named(&d, "Mixed"))[0];
        assert_eq!(formula_of(&member.sheet, "visDGCalloutIconNumber"), chain);
        assert_eq!(user(&member.sheet, "AcmeNote").as_deref(), Some("kept"));
        assert_eq!(user(&member.sheet, "msvCalloutIconNumber").as_deref(), Some("3"));

        // An edit of the rules writes the item in DiaCraft's form, with no row of DiaCraft's rules.
        let mut changed = definition::find(&d, "Mixed").unwrap();
        changed.items[0].rules[2] = definition::Rule {
            operator: Operator::LessThan,
            first: Some(definition::Operand { kind: definition::OperandKind::Value, text: "30".to_owned() }),
            second: None,
        };
        definition::put(&mut d, changed).unwrap();
        let member = members(named(&d, "Mixed"))[0];
        let written = formula_of(&member.sheet, "visDGCalloutIconNumber");
        assert!(written.starts_with("IF(") && written.contains(",2,"), "{written}");
        assert!(user_rows(&member.sheet).iter().all(|n| !n.starts_with("DiaCraftRule")));
        let again = definition::find(&d, "Mixed").unwrap();
        assert_eq!(again.items[0].rules[2].operator, Operator::LessThan, "{chain}");
    }
}

// ----: the page's member --------------------------------------------------------------------------------------------------

/// A rectangle with a number field Progress of `value`.
fn progress_host(s: &mut Session, value: &str) -> u32 {
    let id = drop_shape(s, "rectangle", 3.0, 5.0);
    run(s, "shapedata.define", json!({"id": id, "fields": [{"label": "Progress", "name": "Progress", "type": "number", "value": value}]}));
    id
}

fn give(s: &mut Session, name: &str, ids: &[u32]) {
    run(s, "data_graphic.apply", json!({"graphic": name, "ids": ids}));
}

fn set(s: &mut Session, id: u32, value: &str) {
    run(s, "shapedata.set", json!({"id": id, "row": "Progress", "value": value}));
}

/// The members of the shape `host` that draw its data graphic, in the order it holds them.
fn page_members(s: &Session, host: u32) -> Vec<Shape> {
    shape(s, host).children.iter().filter(|c| user_of(c, "visDGCalloutItem").is_some()).map(|c| (**c).clone()).collect()
}

/// The icon the one member of `host` shows: its drawing's Display Icon row, 0 for none.
fn shown(s: &Session, host: u32) -> String {
    let members = page_members(s, host);
    assert_eq!(members.len(), 1, "one member");
    members[0]
        .children
        .iter()
        .find_map(|c| {
            let row = c.sheet.section(&SectionKey::new("Property", None))?.row(&RowKey::name("DisplayIcon"))?;
            row.cells.get("Value").map(text_of)
        })
        .expect("a drawing with a Display Icon row")
}

#[test]
fn a_page_member_holds_its_own_field_row_and_the_number_of_its_icon_by_a_formula() {
    let mut s = blank_session();
    let host = progress_host(&mut s, "21");
    define(&mut s, "Signal", json!([signal(census_rules())]));
    give(&mut s, "Signal", &[host]);
    let square = shape(&s, host);
    assert_eq!(user_of(&square, "msvLayoutIncludeSubshapes").as_deref(), Some("1"));
    assert!(user_rows(&square.sheet).iter().all(|n| !n.starts_with("DiaCraftDgValue")), "no row of DiaCraft's for a field of Shape Data");
    let found = page_members(&s, host);
    assert_eq!(found.len(), 1);
    let member = &found[0];
    let master = doc(&s).master(member.master.expect("an instance")).expect("its master");
    assert_eq!(master.name_u.as_deref(), Some("Traffic signal 1"));
    let fields = field_rows(&member.sheet);
    assert_eq!(fields.len(), 1, "one visDGField row of its own: {fields:?}");
    let (_, row, value) = &fields[0];
    assert_eq!(value, "21");
    assert_eq!(formula_of(&member.sheet, row), format!("Sheet.{host}!Prop.Progress"));
    // No other row of the drawing, on a definition or a page, has its suffix.
    let taken: Vec<String> =
        doc(&s).masters.iter().flat_map(|m| m.shapes.iter().flat_map(|t| t.children.iter().flat_map(|c| user_rows(&c.sheet)))).collect();
    assert!(!taken.contains(row), "{row} is new: {taken:?}");
    assert_eq!(user(&member.sheet, "msvCalloutIconNumber").as_deref(), Some("2"));
    let chain = formula_of(&member.sheet, "msvCalloutIconNumber");
    assert!(
        chain.contains(&format!("User.{row}")) && chain.matches("visDGField").count() == chain.matches(&format!("User.{row}")).count(),
        "{chain}"
    );
    assert_eq!(shown(&s, host), "3", "the third icon");

    for (value, number, icon) in [("45", "1", "2"), ("75", "0", "1"), ("10", "2", "3")] {
        set(&mut s, host, value);
        let member = &page_members(&s, host)[0];
        assert_eq!(user(&member.sheet, "msvCalloutIconNumber").as_deref(), Some(number), "{value}");
        assert_eq!(shown(&s, host), icon, "{value}");
    }

    // With rule 3 [Not Used] and Progress 21 no rule holds: -1 and no icon.
    set(&mut s, host, "21");
    let mut rules = census_rules();
    rules[2] = json!({"operator": "not_used"});
    define(&mut s, "Signal", json!([signal(rules)]));
    let member = &page_members(&s, host)[0];
    assert_eq!(user(&member.sheet, "msvCalloutIconNumber").as_deref(), Some("-1"));
    assert_eq!(shown(&s, host), "0", "no icon");
    check_session(&s).unwrap();
}

// ----: the border -----------------------------------------------------------------------------------------------------------

fn is_border(d: &Document, member: &Shape) -> bool {
    member.master.and_then(|id| d.master(id)).is_some_and(|m| m.name_u.as_deref() == Some("Border rectangle"))
}

#[test]
fn the_border_is_written_only_with_an_item_at_the_default_position() {
    let mut s = blank_session();
    let host = progress_host(&mut s, "21");
    run(&mut s, "data_graphic.define", json!({"name": "Boxed", "show_border": true, "items": [signal(census_rules())]}));
    give(&mut s, "Boxed", &[host]);
    let master = named(doc(&s), "Boxed");
    assert_eq!(user(&master.sheet, "visDGShowBorder").as_deref(), Some("1"));
    assert!(members(master).iter().all(|m| user(&m.sheet, "visDGMinBorderSize").is_none()), "no border member in the definition");
    assert!(page_members(&s, host).iter().all(|m| !is_border(doc(&s), m)), "and none on the host");

    // A second item, at the default position: one border member, first among the others.
    run(&mut s, "data_graphic.item", json!({"name": "Boxed", "item": {"type": "text", "field": "{Progress}"}}));
    let master = named(doc(&s), "Boxed");
    let found = members(master);
    assert_eq!(found.len(), 3);
    assert!(user(&found[0].sheet, "visDGMinBorderSize").is_some(), "the border member is first in the master's group");
    let on_page = page_members(&s, host);
    assert!(is_border(doc(&s), &on_page[0]) && on_page.iter().filter(|m| is_border(doc(&s), m)).count() == 1, "and first among the host's members");

    // That item deleted: both borders go and the setting stays.
    let listed = run(&mut s, "data_graphic.list", json!({}))["definitions"].clone();
    let boxed = listed.as_array().and_then(|all| all.iter().find(|d| d["name"] == "Boxed")).expect("the definition is listed");
    // An item's index counts from 1.
    let text = boxed["items"].as_array().and_then(|all| all.iter().position(|item| item["type"] == "text")).expect("the text item is listed") + 1;
    run(&mut s, "data_graphic.item_delete", json!({"name": "Boxed", "index": text}));
    let master = named(doc(&s), "Boxed");
    assert_eq!(user(&master.sheet, "visDGShowBorder").as_deref(), Some("1"));
    assert!(
        members(master).iter().all(|m| user(&m.sheet, "visDGMinBorderSize").is_none()),
        "no border member once no item stands at the default position"
    );
    assert!(page_members(&s, host).iter().all(|m| !is_border(doc(&s), m)));
    check_session(&s).unwrap();
}

// ----: three items, the border and the page, as the 2024 build has them ---------------------------

/// Three items made in this order: Progress as an Icon Set of Traffic signal 1 at Right and Top, Status as an Icon Set of Flags, and Name as a Text callout; the last two at the default position
/// or, with `own`, at their own.
pub(super) fn mixed(own: bool) -> Json {
    let place = |mut item: Json| {
        if own {
            item["horizontal"] = json!("left");
            item["vertical"] = json!("top");
        }
        item
    };
    json!([
        {"type": "icon_set", "style": "Traffic signal 1", "field": "{Progress}", "horizontal": "right", "vertical": "top", "rules": [
            {"operator": "equals", "operands": [21]},
            {"operator": "not_between", "operands": [30, 59]},
            {"operator": "less_than_or_equal_to", "operands": [25]},
            {"operator": "not_used"},
            {"operator": "does_not_equal", "operands": [42]}
        ]},
        place(json!({"type": "icon_set", "style": "Flags", "field": "{Status}", "rules": [
            {"operator": "equals", "operands": ["On"]},
            {"operator": "contains", "operands": ["f"]},
            {"operator": "does_not_contain", "operands": ["x"]},
            {"operator": "not_used"},
            {"operator": "not_used"}
        ]})),
        place(json!({"type": "text", "field": "{Name}"}))
    ])
}

#[test]
fn three_items_and_the_border_are_the_members_the_2024_build_holds_and_the_rules_come_back() {
    let mut s = blank_session();
    run(&mut s, "data_graphic.define", json!({"name": "Mixed", "show_border": true, "items": mixed(false)}));
    let master = named(doc(&s), "Mixed");
    let found = members(master);
    let names: Vec<&str> = found.iter().map(|m| m.name_u.as_deref().unwrap_or("")).collect();
    assert_eq!(names, ["Border rectangle", "Text callout", "Flags", "Traffic signal 1"], "the border first, then the items, the last made first");
    let border = found[0];
    assert!(border.children.is_empty() && border.master.is_none(), "a shape with no master and no sub-shape");
    for (row, want) in [("visDGCalloutItem", "Border"), ("visDGDefaultPos", "0"), ("visVersion", "15")] {
        assert_eq!(user(&border.sheet, row).as_deref(), Some(want), "{row}");
    }
    assert!(user(&border.sheet, "visDGMinBorderSize").is_some() && user(&border.sheet, "visDGItemID").is_none());
    let ids: Vec<Option<String>> = found.iter().map(|m| user(&m.sheet, "visDGItemID")).collect();
    assert_eq!(ids, [None, Some("3".to_owned()), Some("2".to_owned()), Some("1".to_owned())]);

    // Traffic signal 1: at its own position, 19, and its style master's icon number, 3.
    let signal = found[3];
    assert_eq!((user(&signal.sheet, "visDGCalloutItem").as_deref(), user(&signal.sheet, "msvCalloutIconNumber").as_deref()), (Some("19"), Some("3")));
    let fields = field_rows(&signal.sheet);
    let values: Vec<&str> = fields.iter().map(|(_, _, v)| v.as_str()).collect();
    assert_eq!(values, ["21", "25", "30", "42", "59", "{Progress}"], "the operand rows ascend, then the field's");
    let suffixes: Vec<u32> = fields.iter().map(|(n, _, _)| *n).collect();
    assert!(suffixes.windows(2).all(|pair| pair[0] < pair[1]), "in the order of their suffixes: {suffixes:?}");
    let chain = formula_of(&signal.sheet, "visDGCalloutIconNumber");
    let refers = |value: &str| fields.iter().find(|(_, _, v)| v == value).map(|(_, name, _)| chain.contains(&format!("User.{name}")));
    assert_eq!(
        (refers("{Progress}"), refers("21"), refers("25"), refers("42"), refers("30"), refers("59")),
        (Some(true), Some(true), Some(true), Some(true), Some(false), Some(false)),
        "the field's row and the one-operand rules' rows, not the bounds of not between: {chain}"
    );
    assert!(chain.contains("OR(") && chain.contains("<30") && chain.contains(">59"), "{chain}");

    // Flags: at the default position, 5, the icon number 0; the text operands in rows between double quotes, in alphabetical order.
    let flags = found[2];
    assert_eq!((user(&flags.sheet, "visDGCalloutItem").as_deref(), user(&flags.sheet, "msvCalloutIconNumber").as_deref()), (Some("5"), Some("0")));
    let fields = field_rows(&flags.sheet);
    let values: Vec<&str> = fields.iter().map(|(_, _, v)| v.as_str()).collect();
    assert_eq!(values, ["f", "On", "x", "{Status}"]);
    assert_eq!(formula_of(&flags.sheet, &fields[1].1), "\"On\"");
    let chain = formula_of(&flags.sheet, "visDGCalloutIconNumber");
    assert!(fields.iter().all(|(_, name, _)| chain.contains(&format!("User.{name}"))), "refers to all four rows: {chain}");
    assert!(chain.contains("ISERRVALUE(FIND(") && chain.contains("NOT(ISERRVALUE(FIND("), "contains and does not contain use ISERRVALUE: {chain}");
    check_session(&s).unwrap();

    // Saved and opened again, the three items and their rules come back as set.
    let before = run(&mut s, "data_graphic.list", json!({}))["definitions"][0]["items"].clone();
    let dir = Dir::new();
    for name in ["mixed.vsdx", "mixed.diacraft"] {
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut opened = blank_session();
        run(&mut opened, "file.open", json!({"path": path}));
        let after = run(&mut opened, "data_graphic.list", json!({}))["definitions"][0]["items"].clone();
        assert_eq!(after.as_array().map(Vec::len), Some(3), "{name}");
        for at in 0..3 {
            for key in ["type", "style", "field", "rules"] {
                assert_eq!(after[at][key], before[at][key], "{name}: item {at} {key}");
            }
        }
        check_session(&opened).unwrap();
    }
}

#[test]
fn the_page_holds_the_border_first_and_each_icon_follows_the_first_rule_that_holds() {
    let mut s = blank_session();
    let host = drop_shape(&mut s, "rectangle", 3.0, 5.0);
    let fields = json!([
        {"label": "Progress", "name": "Progress", "type": "number", "value": "21"},
        {"label": "Status", "name": "Status", "type": "string", "value": "On"},
        {"label": "Name", "name": "Name", "type": "string", "value": "Ann"}
    ]);
    run(&mut s, "shapedata.define", json!({"id": host, "fields": fields}));
    run(&mut s, "data_graphic.define", json!({"name": "Mixed", "show_border": true, "items": mixed(false)}));
    give(&mut s, "Mixed", &[host]);
    let kids = page_members(&s, host);
    let names: Vec<String> = kids
        .iter()
        .map(|m| m.master.and_then(|id| doc(&s).master(id)).and_then(|master| master.name_u.as_deref().map(str::to_owned)).unwrap_or_default())
        .collect();
    assert_eq!(names, ["Border rectangle", "Text callout", "Flags", "Traffic signal 1"], "the border first among the host's members");
    let border = &kids[0];
    let at = user(&border.sheet, "visDGDefaultPos").unwrap_or_default();
    assert!(at.contains("5,2") || at.contains("5, 2"), "the default-position point, one less than (6, 3): {at}");
    assert!(user(&border.sheet, "visDGMinBorderSize").is_some(), "the member's own least size");
    let number = |s: &Session, at: usize| user(&page_members(s, host)[at].sheet, "msvCalloutIconNumber");
    // Progress 21 holds rules 1, 3 and 5 and Status On rules 1 and 3: the first of them wins.
    assert_eq!((number(&s, 3).as_deref(), number(&s, 2).as_deref()), (Some("0"), Some("0")));
    for (value, want) in [("45", "4"), ("42", "-1")] {
        set(&mut s, host, value);
        assert_eq!(number(&s, 3).as_deref(), Some(want), "Progress {value}");
    }
    run(&mut s, "shapedata.set", json!({"id": host, "row": "Status", "value": "Off"}));
    assert_eq!(number(&s, 2).as_deref(), Some("1"), "Off contains f");
    // The Text callout and Flags at their own positions: nothing stands at the default, so no border child.
    run(&mut s, "data_graphic.define", json!({"name": "Mixed", "show_border": true, "items": mixed(true)}));
    assert!(page_members(&s, host).iter().all(|m| !is_border(doc(&s), m)), "no border child");
    check_session(&s).unwrap();
}
