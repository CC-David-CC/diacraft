//! Raised Bed and the Planting Key tile (design), through the commands a person and a program use.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use diacraft_doc::{CellAddr, Owner, Resolver, RowKey, SectionKey, ShapeType, SheetRef, TextPart};
use serde_json::{Value, json};

use crate::Session;
use crate::draw::actions::{Dialog, drop_dialog};

const BED: &str = "garden-planning.raised-bed";
const KEY: &str = "garden-planning.planting-key";
const MM: f64 = 25.4;

/// A session on the Raised Bed Garden template of `units` (`us` or `metric`).
fn garden(units: &str) -> Session {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({"template": "raised_bed_garden", "units": units}));
    s
}

/// A session on a blank drawing of `units` at 1:1.
fn blank(units: &str) -> Session {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({"units": units}));
    s
}

fn run(s: &mut Session, command: &str, params: Value) -> Value {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
}

fn page(s: &Session) -> u32 {
    s.document().unwrap().pages.iter().next().unwrap().id
}

fn drop_master(s: &mut Session, master: &str) -> u32 {
    let page = page(s);
    let answer = run(s, "shape.drop", json!({"master": master, "page": page, "x": 5.0, "y": 4.0}));
    u32::try_from(answer["id"].as_u64().unwrap_or_else(|| panic!("{answer}"))).unwrap()
}

fn cell(s: &mut Session, id: u32, name: &str) -> Value {
    let page = page(s);
    run(s, "sheet.cell", json!({"id": id, "page": page, "cell": name}))
}

/// The number of a cell in drawing inches, whatever unit it shows.
fn inches(s: &mut Session, id: u32, name: &str) -> f64 {
    let answer = cell(s, id, name);
    let n = answer["value"].as_f64().or_else(|| answer["value"].as_str().and_then(|t| t.parse().ok())).unwrap_or_else(|| panic!("{name}: {answer}"));
    match answer["unit"].as_str() {
        Some("MM") => n / MM,
        Some("FT") => n * 12.0,
        Some("M") => n * 1000.0 / MM,
        _ => n,
    }
}

#[track_caller]
fn near(a: f64, b: f64, what: &str) {
    assert!((a - b).abs() < 1e-6 * b.abs().max(1.0), "{what}: {a}, expected {b}");
}

#[track_caller]
fn assert_size(s: &mut Session, id: u32, (width, height): (f64, f64), what: &str) {
    let (w, h) = (inches(s, id, "Width"), inches(s, id, "Height"));
    near(w, width, &format!("{what}: Width"));
    near(h, height, &format!("{what}: Height"));
}

/// The words a shape shows: its characters and the shown forms of its fields.
fn words(s: &Session, id: u32) -> String {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(page(s)), id).unwrap();
    let text = doc.shape(&at).unwrap().text.as_ref().unwrap_or_else(|| panic!("shape {id} holds no text of its own"));
    text.parts
        .iter()
        .filter_map(|part| match part {
            TextPart::Chars(chars) => Some(chars.to_string()),
            TextPart::Fld { text, .. } => Some(text.to_string()),
            _ => None,
        })
        .collect()
}

/// A length typed into the Shape Data row `row` of the shape `id`.
fn type_data(s: &mut Session, id: u32, row: &str, value: &str) {
    let page = page(s);
    run(s, "shapedata.set", json!({"id": id, "page": page, "row": row, "value": value}));
}

// ---- the stencil -------------------------------------------------------------------------------------------------------------------------

#[test]
fn garden_planning_is_a_stencil_of_maps_with_the_bed_and_the_key_tile() {
    let mut s = blank("us");
    run(&mut s, "stencil.open", json!({"id": "garden-planning"}));
    let listed = run(&mut s, "stencil.list", json!({}));
    let held = listed["stencils"].as_array().unwrap().iter().find(|e| e["id"] == "garden-planning").unwrap_or_else(|| panic!("{listed}"));
    assert_eq!(held["name"], "Garden Planning");
    let path: Vec<&str> = held["category_path"].as_array().unwrap().iter().map(|f| f["id"].as_str().unwrap()).collect();
    assert_eq!(path, ["maps-floor-plans"]);
    let masters = held["masters"].as_array().unwrap();
    let ids: Vec<&str> = masters.iter().map(|m| m["id"].as_str().unwrap()).collect();
    assert_eq!(ids, [BED, KEY]);
    assert_eq!(masters[0]["name"], "Raised Bed");
    assert_eq!(masters[1]["name"], "Planting Key");
    assert!(masters[0].get("built").is_none() && masters[0].get("report").is_none(), "{}", masters[0]);
    assert_eq!(masters[1]["built"], "planting-key", "the window draws the tile from its figure");
    // A search finds both while the stencil is closed.
    let mut other = blank("us");
    for (text, id) in [("raised bed", BED), ("planting key", KEY)] {
        let found = run(&mut other, "stencil.search", json!({ "text": text }));
        let group = found["results"].as_array().unwrap().iter().find(|g| g["id"] == "garden-planning").unwrap_or_else(|| panic!("{text}: {found}"));
        assert!(group["masters"].as_array().unwrap().iter().any(|m| m["id"] == id), "{text}: {group}");
    }
}

#[test]
fn the_raised_bed_garden_template_is_listed_and_opens_its_three_stencils() {
    assert!(crate::template::find("raised_bed_garden").is_some(), "the template is listed once its stencils ship");
    for units in ["us", "metric"] {
        let mut s = garden(units);
        let listed = run(&mut s, "stencil.list", json!({}));
        let open: Vec<&str> = listed["stencils"].as_array().unwrap().iter().map(|e| e["id"].as_str().unwrap()).collect();
        for id in ["garden-planning", "crops-vegetables", "crops-flowers"] {
            assert!(open.contains(&id), "{units}: {id} in {open:?}");
        }
    }
}

// ---- the bed ------------------------------------------------------------------------------------------------------------------------------

/// The width and the height follow the two rows, on a page at 1:1 and on the garden template's own pages, 1 inch to 1 foot and 1 to 10.
#[test]
fn bed_is_the_typed_size() {
    let metre = 1000.0 / MM;
    for (what, mut s, default, typed, wanted, said) in [
        ("blank US 1:1", blank("us"), (72.0, 36.0), ("8 ft", "4 ft"), (96.0, 48.0), "8 ft x 4 ft"),
        ("US garden 1:12", garden("us"), (72.0, 36.0), ("8 ft", "4 ft"), (96.0, 48.0), "8 ft x 4 ft"),
        ("blank metric 1:1", blank("metric"), (1.8 * metre, 0.9 * metre), ("2.4 m", "1.2 m"), (2.4 * metre, 1.2 * metre), "2.4 m x 1.2 m"),
        ("metric garden 1:10", garden("metric"), (1.8 * metre, 0.9 * metre), ("2.4 m", "1.2 m"), (2.4 * metre, 1.2 * metre), "2.4 m x 1.2 m"),
    ] {
        let id = drop_master(&mut s, BED);
        assert_size(&mut s, id, default, &format!("{what}, as dropped"));
        for name in ["Width", "Height"] {
            let formula = cell(&mut s, id, name)["formula"].as_str().unwrap().to_owned();
            assert!(formula.starts_with("GUARD(") && formula.contains("Prop.Bed"), "{what}: {name} = {formula}");
        }
        type_data(&mut s, id, "BedLength", typed.0);
        type_data(&mut s, id, "BedWidth", typed.1);
        assert_size(&mut s, id, wanted, &format!("{what}, typed"));
        assert_eq!(words(&s, id), said, "{what}");
        run(&mut s, "edit.undo", json!({}));
        run(&mut s, "edit.undo", json!({}));
        assert_size(&mut s, id, default, &format!("{what}, undone"));
    }
}

#[test]
fn a_new_bed_comes_with_6_ft_by_3_ft_or_1_8_m_by_0_9_m_and_both_lengths_take_a_unit() {
    let mut s = garden("us");
    let id = drop_master(&mut s, BED);
    for (row, want, unit) in [("Prop.BedLength", 72.0, "FT"), ("Prop.BedWidth", 36.0, "FT")] {
        near(inches(&mut s, id, row), want, row);
        assert_eq!(cell(&mut s, id, row)["unit"], unit, "{row}");
    }
    assert_eq!(words(&s, id), "6 ft x 3 ft");
    // The words the master brought are the words a refresh of the fields gives.
    run(&mut s, "text.update_fields", json!({}));
    assert_eq!(words(&s, id), "6 ft x 3 ft");
    // A number typed with no unit takes the unit the card shows, and any length unit is read.
    type_data(&mut s, id, "BedLength", "10");
    near(inches(&mut s, id, "Width"), 120.0, "10 with no unit is 10 ft");
    type_data(&mut s, id, "BedWidth", "30 in");
    near(inches(&mut s, id, "Height"), 30.0, "30 in");

    let mut s = garden("metric");
    let id = drop_master(&mut s, BED);
    near(inches(&mut s, id, "Prop.BedLength"), 1800.0 / MM, "metric length");
    near(inches(&mut s, id, "Prop.BedWidth"), 900.0 / MM, "metric width");
    assert_eq!(cell(&mut s, id, "Prop.BedLength")["unit"], "M");
    assert_eq!(words(&s, id), "1.8 m x 0.9 m");
    run(&mut s, "text.update_fields", json!({}));
    assert_eq!(words(&s, id), "1.8 m x 0.9 m");
    type_data(&mut s, id, "BedLength", "2");
    near(inches(&mut s, id, "Width"), 2000.0 / MM, "2 with no unit is 2 m");
}

/// A length that is cleared, zero or negative leaves the bed at its starting size: it never vanishes or turns inside out.
#[test]
fn a_length_that_is_not_above_zero_keeps_the_bed_at_its_starting_size() {
    let mut s = garden("us");
    let id = drop_master(&mut s, BED);
    type_data(&mut s, id, "BedLength", "8 ft");
    for value in ["", "0", "-5 ft"] {
        type_data(&mut s, id, "BedLength", value);
        near(inches(&mut s, id, "Width"), 72.0, &format!("BedLength {value:?}"));
        near(inches(&mut s, id, "Height"), 36.0, "the other side stays");
    }
}

#[test]
fn a_bed_is_a_part_that_connectors_do_not_join() {
    let mut s = garden("us");
    let id = drop_master(&mut s, BED);
    assert_eq!(cell(&mut s, id, "User.DiaCraftPart")["value"], "bed");
    assert!(crate::draw::connection_points(s.document().unwrap(), page(&s), id).is_empty(), "no connection point");
    // The two outlines are the soil and the inner edge of the boards: the soil takes the fill, the boards' edge does not.
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(page(&s)), id).unwrap();
    let res = diacraft_doc::Resolver::new(doc);
    let sections = res.effective_sections(&SheetRef::Shape(at.clone()), "Geometry").unwrap();
    assert_eq!(sections.len(), 2, "{sections:?}");
    let no_fill: Vec<f64> = sections
        .iter()
        .map(|key: &SectionKey| {
            res.resolve(&SheetRef::Shape(at.clone()), &CellAddr::in_section("Geometry", key.ix, "NoFill"))
                .and_then(|f| f.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()))
                .unwrap_or(0.0)
        })
        .collect();
    assert_eq!(no_fill, [0.0, 1.0]);
}

// ---- the card of the drop -----------------------------------------------------------------------------------------------------------------

/// A person's drop asks for the length and the width (Q50 (a)). The window asks the engine this, and only for a drop a person made.
#[test]
fn a_person_drop_of_a_bed_asks_for_length_and_width() {
    let mut s = garden("us");
    let id = drop_master(&mut s, BED);
    let dialog = drop_dialog(s.document().unwrap(), page(&s), id);
    assert_eq!(dialog, Some(Dialog::ShapeData(&["BedLength", "BedWidth"])));
    // The card shows rows that the shape has, with their words.
    let on = page(&s);
    let data = run(&mut s, "shapedata.list", json!({"id": id, "page": on}));
    let fields = data["fields"].as_array().unwrap_or_else(|| panic!("{data}"));
    let row = |name: &str| fields.iter().find(|f| f["row"] == name).unwrap_or_else(|| panic!("{name}: {data}"));
    assert_eq!(row("BedLength")["label"], "Length");
    assert_eq!(row("BedWidth")["label"], "Width");
}

#[test]
fn a_program_drop_of_a_bed_opens_nothing() {
    let mut s = garden("us");
    let before = s.history().unwrap().undo_len();
    let page = page(&s);
    let answer = run(&mut s, "shape.drop", json!({"master": BED, "page": page, "x": 5.0, "y": 4.0}));
    assert!(answer.get("opens").is_none() && answer.get("dialog").is_none(), "{answer}");
    assert_eq!(s.history().unwrap().undo_len(), before + 1, "the drop is the one step");
    let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    assert_size(&mut s, id, (72.0, 36.0), "at its starting size");
}

// ---- no connector joins a bed -------------------------------------------------------------------------------------------------------------

/// A bed has no AutoConnect arrows: `connector.autoconnect` refuses it as the shape whose arrow is taken and as the shape `to` names, in words, and a click's nearest
/// neighbour is never a bed.
#[test]
fn autoconnect_takes_no_raised_bed() {
    let mut s = garden("us");
    let page = page(&s);
    // The page is at 1 inch to 1 foot: the bed is 6 by 3 inches of paper, and the rectangle (past the drop's range of eight) its own size.
    let bed = drop_master(&mut s, BED);
    let answer = run(&mut s, "shape.drop", json!({"master": "rectangle", "page": page, "x": 9.5, "y": 4.0}));
    let rect = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    let steps = s.history().unwrap().undo_len();
    for call in [
        json!({"from": bed, "direction": "right"}),
        json!({"from": bed, "direction": "right", "existing": true}),
        json!({"from": bed, "direction": "down", "master": "rectangle"}),
        json!({"from": rect, "direction": "left", "to": bed}),
        // A bed the arrow would make from a master is joined to nothing either.
        json!({"from": rect, "direction": "down", "master": BED}),
    ] {
        let refused = s.execute("connector.autoconnect", &call).expect_err(&format!("{call}"));
        assert!(refused.to_string().contains("Raised Bed"), "{call}: {refused}");
    }
    assert_eq!(s.history().unwrap().undo_len(), steps, "a refusal changes nothing");
    let found = run(&mut s, "connector.neighbour", json!({"from": rect, "direction": "left"}));
    assert_eq!(found["neighbour"], Value::Null, "the bed is no neighbour: {found}");
    // A click toward the bed then makes a copy, as one toward bare page does, and joins nothing to the bed.
    let made = run(&mut s, "connector.autoconnect", json!({"from": rect, "direction": "left", "existing": true}));
    assert_eq!(made["created"], true, "{made}");
    assert_ne!(made["id"], json!(bed), "{made}");
}

// ---- the tile of the key ------------------------------------------------------------------------------------------------------------------

#[test]
fn a_drop_of_the_planting_key_tile_places_the_group_the_rule_builds() {
    let mut s = garden("us");
    let page = page(&s);
    let before = s.history().unwrap().undo_len();
    let answer = run(&mut s, "shape.drop", json!({"master": KEY, "page": page, "x": 8.0, "y": 4.0}));
    assert_eq!((&answer["master"], answer["built"].as_str()), (&Value::Null, Some("planting-key")), "{answer}");
    let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(page), id).unwrap();
    let group = doc.shape(&at).unwrap();
    assert!(group.master.is_none(), "the key is no master's shape");
    assert_eq!(group.kind, ShapeType::Group, "the key is a group");
    assert_eq!(group.children.len(), 2, "the frame and the line for a page with no plants");
    let res = Resolver::new(doc);
    let marker = res
        .resolve(&SheetRef::Shape(at.clone()), &CellAddr::in_row("User", None, RowKey::name("DiaCraftPart"), "Value"))
        .and_then(|f| f.value.cell)
        .and_then(|c| c.value.clone())
        .map(|v| v.text().to_owned());
    assert_eq!(marker.as_deref(), Some("planting-key"), "the key's marker");
    let frame = at.child(0);
    let cell =
        |name: &str| res.resolve(&SheetRef::Shape(frame.clone()), &CellAddr::direct(name)).and_then(|f| f.value.cell).and_then(|c| c.value.clone());
    assert_eq!(cell("FillPattern").and_then(|v| v.number()), Some(1.0), "the frame fills");
    assert_eq!(cell("FillForegnd").map(|v| v.text().to_owned()).as_deref(), Some("#ffffff"), "the frame is white");
    let line = doc.shape(&at.child(1)).unwrap();
    let words: String = line
        .text
        .as_ref()
        .unwrap()
        .parts
        .iter()
        .filter_map(|part| match part {
            TextPart::Chars(chars) => Some(chars.to_string()),
            TextPart::Fld { text, .. } => Some(text.to_string()),
            _ => None,
        })
        .collect();
    assert_eq!(words, "No plants on this page", "the key says the page holds none");
    assert_eq!(s.history().unwrap().undo_len(), before + 1);
    assert_eq!(drop_dialog(s.document().unwrap(), page, id), None);
}
