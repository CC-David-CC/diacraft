//! Crow's Foot's entities are lists of attribute shapes (the owner's ruling
//! Q-CROWSFOOT-HOW (a), 2026-12-08): a drop of Entity or Entity With Attributes makes a Primary Key Attribute, a Primary Key Separator and two Attributes in its list, an Attribute dropped
//! on an entity joins it, and the entity grows as attributes are added and as lines are typed, so that no text runs out of its box.
//!
//! Lengths are inches on a page of the default scale, where they are paper inches.

use serde_json::{Value, json};

use diacraft_engine::Session;

use crate::{blank_session, check_session, run};

/// The two entities and their widths in millimetres (M5, M5).
const ENTITIES: [(&str, f64); 2] = [("crows-foot.entity", 65.0), ("crows-foot.entity-with-attributes", 75.0)];

/// The entity's height on a drop: 40.64 mm (M5).
const ENTITY_IN: f64 = 1.6;

/// An attribute of one line in a list (M5, 9.88 mm), and the header (11 mm: the entity's height less three such lines).
const ITEM_IN: f64 = 9.88 / 25.4;
const HEADER_IN: f64 = 11.0 / 25.4;

/// Nine lines of attributes, as a person types them.
const NINE: &str = "id: Integer\nname: Text\nemail: Text\nstreet: Text\ncity: Text\ncountry: Text\nphone: Text\njoined: Date\nstatus: Text";

/// Lengths nearer than this are the same: a hundredth of a millimetre.
const NEAR: f64 = 0.01 / 25.4;

fn drop(s: &mut Session, master: &str, (x, y): (f64, f64)) -> u32 {
    let answer = run(s, "shape.drop", json!({"page": 1, "stencil": "crows-foot", "master": master, "x": x, "y": y}));
    u32::try_from(answer["id"].as_u64().unwrap_or_else(|| panic!("no id in {answer}"))).unwrap()
}

/// What the formula works out to on the shape `id`: the answer of `sheet.evaluate`, its value in the unit it names.
fn evaluated(s: &mut Session, id: u32, formula: &str) -> Value {
    let answer = run(s, "sheet.evaluate", json!({"page": 1, "id": id, "formula": formula}));
    assert!(answer["error"].is_null() && answer["parse_error"].is_null(), "{formula} on {id}: {answer}");
    answer
}

fn eval(s: &mut Session, id: u32, formula: &str) -> Value {
    evaluated(s, id, formula)["value"].clone()
}

/// A number the formula works out to, a length in inches whatever unit the answer is in (a `User` row written in millimetres answers in them).
fn number(s: &mut Session, id: u32, formula: &str) -> f64 {
    let answer = evaluated(s, id, formula);
    let value = answer["value"].as_f64().unwrap_or_else(|| panic!("{formula} on {id} is no number: {answer}"));
    let per_inch = match answer["unit"].as_str().unwrap_or("").to_ascii_uppercase().as_str() {
        "MM" => 25.4,
        "CM" => 2.54,
        "M" => 0.0254,
        "PT" => 72.0,
        _ => 1.0,
    };
    value / per_inch
}

fn text(s: &mut Session, id: u32, formula: &str) -> String {
    eval(s, id, formula).as_str().map(str::to_owned).unwrap_or_else(|| panic!("{formula} on {id} is no text"))
}

/// The shape's box on the page: left, bottom, right, top (upright shapes).
fn bounds(s: &mut Session, id: u32) -> (f64, f64, f64, f64) {
    let left = number(s, id, "PinX-LocPinX");
    let bottom = number(s, id, "PinY-LocPinY");
    (left, bottom, left + number(s, id, "Width"), bottom + number(s, id, "Height"))
}

fn list_info(s: &mut Session, id: u32) -> Value {
    run(s, "list.info", json!({"page": 1, "id": id}))
}

fn items(s: &mut Session, list: u32) -> Vec<u32> {
    list_info(s, list)["items"].as_array().unwrap().iter().map(|v| u32::try_from(v.as_u64().unwrap()).unwrap()).collect()
}

/// **No text runs out of its box**: the shape's words need no more height than its text block has at its width, and the block lies within the shape.
fn words_fit(s: &mut Session, id: u32, what: &str) {
    let need = number(s, id, "TEXTHEIGHT(TheText,TxtWidth)");
    let block = number(s, id, "TxtHeight");
    assert!(need <= block + NEAR, "{what}: the words need {need} in, the block is {block} in");
    let low = number(s, id, "TxtPinY-TxtLocPinY");
    let height = number(s, id, "Height");
    assert!(low >= -NEAR && low + block <= height + NEAR, "{what}: the block runs from {low} to {} in, the shape is {height} in", low + block);
}

/// **The list holds together**: its items lie one under another from just under the header, each as wide as the entity, and the entity is as tall as the header and the items.
fn laid_out(s: &mut Session, list: u32, what: &str) {
    let (left, bottom, right, top) = bounds(s, list);
    let header = number(s, list, "User.HdrHgt");
    let mut under = top - header;
    for item in items(s, list) {
        let (l, b, r, t) = bounds(s, item);
        assert!((t - under).abs() < NEAR, "{what}: item {item}'s top is {t} in, want {under} in (just under the one above)");
        assert!((l - left).abs() < NEAR && (r - right).abs() < NEAR, "{what}: item {item} spans {l} to {r} in, the entity {left} to {right} in");
        under = b;
    }
    assert!((under - bottom).abs() < NEAR, "{what}: the last item ends at {under} in, the entity at {bottom} in");
}

/// A drop of either entity makes a list of a Primary Key Attribute, a Primary Key Separator and two Attributes under its header, and the entity is the spec's size
/// (its words are, held by `software_notation::vectors`).
#[test]
fn an_entity_dropped_is_a_list_of_its_key_its_separator_and_two_attributes() {
    for (master, width_mm) in ENTITIES {
        let mut s = blank_session();
        let entity = drop(&mut s, master, (4.0, 5.0));
        let info = list_info(&mut s, entity);
        assert_eq!(info["kind"], "classifier", "{master}: {info}");
        assert_eq!(info["laid"], true, "{master}: {info}");
        let held = items(&mut s, entity);
        assert_eq!(held.len(), 4, "{master}: {info}");
        let categories: Vec<String> = held.iter().map(|id| text(&mut s, *id, "User.msvShapeCategories")).collect();
        assert_eq!(
            categories,
            [
                "Database;DbAttribute;DbListItem",
                "Database;DbPkSeparator;DbListItem",
                "Database;DbAttribute;DbListItem",
                "Database;DbAttribute;DbListItem"
            ],
            "{master}"
        );
        let keys: Vec<bool> = [held[0], held[2], held[3]].iter().map(|id| eval(&mut s, *id, "User.PrimaryKey").as_bool() == Some(true)).collect();
        assert_eq!(keys, [true, false, false], "{master}: the first item is the key");
        assert!((number(&mut s, entity, "Width") * 25.4 - width_mm).abs() < 0.05, "{master}");
        assert!((number(&mut s, entity, "Height") - ENTITY_IN).abs() < 0.05 / 25.4, "{master}: {} in", number(&mut s, entity, "Height"));
        laid_out(&mut s, entity, master);
        // The attributes know their place; the separator holds no `User.ItemIndex` (M12).
        for id in [held[0], held[2], held[3]] {
            assert!(number(&mut s, id, "User.ItemIndex") > 0.0, "{master}: item {id} knows its place");
        }
        words_fit(&mut s, entity, master);
        assert_eq!(check_session(&s), Ok(()));
    }
}

/// The brief's repro, typed: nine lines in the entity's name grow its header, and the items move down under it; the box holds them and no line runs over the header line.
#[test]
fn nine_lines_typed_into_an_entity_grow_its_header_and_its_box() {
    for (master, _) in ENTITIES {
        let mut s = blank_session();
        let entity = drop(&mut s, master, (4.0, 5.0));
        let before = number(&mut s, entity, "Height");
        run(&mut s, "shape.set_text", json!({"page": 1, "id": entity, "text": NINE}));
        let header = number(&mut s, entity, "User.HdrHgt");
        assert!(header > 1.0, "{master}: nine lines of 12 points need over an inch, the header is {header} in");
        assert!(number(&mut s, entity, "Height") > before + 0.5, "{master}: the entity grew from {before} in");
        words_fit(&mut s, entity, master);
        laid_out(&mut s, entity, master);
        assert_eq!(check_session(&s), Ok(()));
    }
}

/// The brief's repro, typed into an attribute: nine lines grow the attribute, and the entity grows to hold it.
#[test]
fn nine_lines_typed_into_an_attribute_grow_it_and_its_entity() {
    for (master, _) in ENTITIES {
        let mut s = blank_session();
        let entity = drop(&mut s, master, (4.0, 5.0));
        let before = number(&mut s, entity, "Height");
        let attribute = items(&mut s, entity)[2];
        run(&mut s, "shape.set_text", json!({"page": 1, "id": attribute, "text": NINE}));
        let tall = number(&mut s, attribute, "Height");
        assert!(tall > 1.0, "{master}: nine lines of 10 points need over an inch, the attribute is {tall} in");
        assert!((number(&mut s, entity, "Height") - (before + tall - ITEM_IN)).abs() < NEAR, "{master}: the entity grew by the attribute's growth");
        words_fit(&mut s, attribute, master);
        words_fit(&mut s, entity, master);
        laid_out(&mut s, entity, master);
        assert_eq!(check_session(&s), Ok(()));
    }
}

/// Nine attributes added: each joins the list at its end, and the entity is as tall as all of them.
#[test]
fn nine_attributes_added_grow_the_entity() {
    let mut s = blank_session();
    let entity = drop(&mut s, "crows-foot.entity", (4.0, 5.0));
    let added: Vec<u32> = (0..7).map(|k| drop(&mut s, "crows-foot.attribute", (8.0, 1.0 + 0.6 * f64::from(k)))).collect();
    run(&mut s, "list.insert", json!({"page": 1, "list": entity, "ids": added}));
    let held = items(&mut s, entity);
    assert_eq!(held.len(), 11, "the key, the separator and nine attributes");
    assert_eq!(held[4..], added[..]);
    for id in &held {
        let words = number(&mut s, *id, "Height");
        assert!(words <= ITEM_IN + NEAR || *id == held[1], "item {id} is one line tall in its list: {words} in");
    }
    assert!((number(&mut s, entity, "Height") - (HEADER_IN + 10.0 * ITEM_IN)).abs() < NEAR, "the header and ten lines");
    laid_out(&mut s, entity, "nine attributes");
    assert_eq!(check_session(&s), Ok(()));
}

/// The brief's window finding, by program: an Attribute dropped on an entity joins its list where it was let go, takes its width and a list item's height, and the entity grows.
#[test]
fn an_attribute_dropped_on_an_entity_joins_its_list() {
    for (master, _) in ENTITIES {
        let mut s = blank_session();
        let entity = drop(&mut s, master, (4.0, 5.0));
        let before = number(&mut s, entity, "Height");
        let (_, bottom, _, _) = bounds(&mut s, entity);
        // Let go over the entity's last attribute, below its middle: it goes after it.
        let attribute = drop(&mut s, "crows-foot.attribute", (4.0, bottom + 0.05));
        let held = items(&mut s, entity);
        assert_eq!(held.len(), 5, "{master}: {held:?}");
        assert_eq!(held.last(), Some(&attribute), "{master}: at the end");
        assert!((number(&mut s, attribute, "Height") - ITEM_IN).abs() < NEAR, "{master}: a list item's height");
        assert!((number(&mut s, entity, "Height") - (before + ITEM_IN)).abs() < NEAR, "{master}: the entity grew by one line");
        laid_out(&mut s, entity, master);
        // Moved out of the list, it leaves it, knows it is in none and is an attribute's own size again, and the entity is as it was.
        run(&mut s, "shape.move", json!({"page": 1, "ids": [attribute], "dx": 5.0, "dy": 0.0}));
        assert_eq!(items(&mut s, entity).len(), 4, "{master}: it left");
        assert_eq!(number(&mut s, attribute, "User.ItemIndex"), -1.0, "{master}");
        assert!((number(&mut s, attribute, "Height") * 25.4 - 14.11).abs() < 0.05, "{master}: an attribute alone is 14.11 mm tall");
        assert!((number(&mut s, entity, "Height") - before).abs() < NEAR, "{master}: the entity closed the gap");
        laid_out(&mut s, entity, master);
        assert_eq!(check_session(&s), Ok(()));
    }
}

/// An undo of the drop takes the entity and its four items away in one step.
#[test]
fn an_undo_of_an_entity_drop_takes_its_items_away_too() {
    let mut s = blank_session();
    let shapes = |s: &Session| s.document().and_then(|d| d.page(1)).map_or(0, |p| p.shapes.len());
    let empty = shapes(&s);
    drop(&mut s, "crows-foot.entity", (4.0, 5.0));
    assert_eq!(shapes(&s), empty + 5);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(shapes(&s), empty);
}
