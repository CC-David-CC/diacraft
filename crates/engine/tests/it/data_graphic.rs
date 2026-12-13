//! The sixteen data graphic styles (`data_graphic.designs`, `data_graphic.apply`, `data_graphic.remove`, `data_graphic.list`), through `Session::execute` as the control channel, the CLI
//! and MCP call them. The names, the board places, the inks, the proportions and the values shown are those of DiaCraft's own design boards
//! (`docs/design/decorative-sets/0.2.6/MANIFEST.md`, "Data graphic styles"); the pictures are not part of the program. Five of the sixteen follow a Shape Data field; the other eleven show the
//! boards' sample values (`docs/editing-commands.md`, "Data graphics").

use std::collections::BTreeMap;

use diacraft_doc::{CellAddr, Document, Owner, Resolver, SectionKey, Shape, ShapeType, SheetRef, TextPart};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::edit::drop_shape;
use crate::native_common::Dir;
use crate::{blank_session, check_session, run, snapshot};

mod after_link;
mod bar_styles;
mod clipboard;
mod colour_rows;
mod definitions;
mod field_sets;
mod fields;
mod gallery;
mod hosts;
mod icon_rules;
mod icon_sets;
mod layers;
mod legend;
mod odg_paths;
mod packages;
mod page;
mod placing;
mod saved_form;
mod style_details;
mod text_styles;
mod types;

/// The sixteen designs in board order: name, board, row, column, the logical field, and what a design follows (`min_max`: the number of a field between a minimum and a maximum; `text`:
/// the text of a field; nothing for a design that shows its sample).
type Recipe = (&'static str, &'static str, u64, u64, (f64, f64), Option<&'static str>);

const DESIGNS: [Recipe; 16] = [
    ("Estuary Gauge", "data-01", 1, 1, (120.0, 32.0), Some("min_max")),
    ("Reef Beads", "data-01", 1, 2, (120.0, 32.0), None),
    ("Ink Reservoir", "data-01", 1, 3, (32.0, 120.0), Some("min_max")),
    ("Lantern States", "data-01", 2, 1, (120.0, 32.0), None),
    ("Salt Horizon", "data-01", 2, 2, (120.0, 32.0), None),
    ("Shingle Stack", "data-01", 2, 3, (48.0, 48.0), None),
    ("Tidal Orbit", "data-01", 3, 1, (48.0, 48.0), Some("min_max")),
    ("Quill Tally", "data-01", 3, 2, (120.0, 32.0), None),
    ("Harbor Dial", "data-02", 1, 1, (48.0, 48.0), Some("min_max")),
    ("Sedge Flags", "data-02", 1, 2, (120.0, 32.0), None),
    ("Pearl Steps", "data-02", 1, 3, (120.0, 32.0), None),
    ("Kelp Spark", "data-02", 2, 1, (120.0, 32.0), None),
    ("Sail Tag", "data-02", 2, 2, (120.0, 32.0), Some("text")),
    ("Cove Signal", "data-02", 2, 3, (120.0, 32.0), None),
    ("Mica Meter", "data-02", 3, 1, (120.0, 32.0), None),
    ("Current Split", "data-02", 3, 2, (120.0, 32.0), None),
];

/// The values the boards show for the four bar designs, as shares of the range.
const SAMPLE_SHARES: [(&str, f64); 4] = [("estuary-gauge", 0.65), ("ink-reservoir", 0.60), ("tidal-orbit", 0.72), ("harbor-dial", 0.68)];

const BARS: [&str; 4] = ["estuary-gauge", "ink-reservoir", "tidal-orbit", "harbor-dial"];

const PAPER: &str = "#efe9dc";
const INK: &str = "#0b0b0c";
const TEAL: &str = "#007a8c";
const MIST: &str = "#c3dcd6";
const RUST: &str = "#ae6549";
const OCHRE: &str = "#cca252";

fn slug(name: &str) -> String {
    name.to_ascii_lowercase().replace(' ', "-")
}

fn doc(s: &Session) -> &Document {
    s.document().unwrap()
}

fn shape_of(d: &Document, page: u32, id: u32) -> Option<&Shape> {
    let at = d.find_shape(Owner::Page(page), id)?;
    d.shape(&at).map(|found| &**found)
}

fn shape(s: &Session, id: u32) -> Shape {
    shape_of(doc(s), 1, id).unwrap_or_else(|| panic!("no shape {id}")).clone()
}

fn value(s: &Session, page: u32, id: u32, addr: &CellAddr) -> Option<diacraft_doc::Value> {
    let d = doc(s);
    let at = d.find_shape(Owner::Page(page), id)?;
    Resolver::new(d).resolve(&SheetRef::Shape(at), addr).and_then(|r| r.value.cell.and_then(|c| c.value.clone()))
}

fn num(s: &Session, id: u32, cell: &str) -> f64 {
    value(s, 1, id, &CellAddr::direct(cell)).and_then(|v| v.number()).unwrap_or_else(|| panic!("shape {id} has no number in {cell}"))
}

fn txt(s: &Session, id: u32, cell: &str) -> String {
    value(s, 1, id, &CellAddr::direct(cell)).map(|v| v.text().to_ascii_lowercase()).unwrap_or_else(|| panic!("shape {id} has no value in {cell}"))
}

fn user_of(shape: &Shape, row: &str) -> Option<String> {
    let user = shape.sheet.sections.iter().find(|sec| sec.name.as_str() == "User")?;
    let row = user.rows.iter().find(|r| r.name.as_deref() == Some(row))?;
    row.cells.get("Value").and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned())
}

fn user_num(s: &Session, id: u32, row: &str) -> f64 {
    user_of(&shape(s, id), row).and_then(|t| t.parse().ok()).unwrap_or_else(|| panic!("shape {id} has no number in User.{row}"))
}

/// The members of a graphic by the part each is (`User.DiaCraftPart`), in drawing order.
fn parts(s: &Session, graphic: u32) -> BTreeMap<String, Shape> {
    let group = shape(s, graphic);
    assert_eq!(group.kind, ShapeType::Group, "a graphic is a group");
    group
        .children
        .iter()
        .map(|c| (user_of(c, "DiaCraftPart").unwrap_or_else(|| panic!("member {} of {graphic} has no part", c.id)), (**c).clone()))
        .collect()
}

fn part(s: &Session, graphic: u32, name: &str) -> Shape {
    let all = parts(s, graphic);
    all.get(name).unwrap_or_else(|| panic!("graphic {graphic} has no part {name}: {:?}", all.keys().collect::<Vec<_>>())).clone()
}

/// The parts a design draws: every part but the field that holds its box.
fn drawn(s: &Session, graphic: u32) -> BTreeMap<String, Shape> {
    let mut all = parts(s, graphic);
    assert!(all.remove("field").is_some(), "graphic {graphic} has the part that holds its box");
    all
}

/// The box of a member in the logical units of the design's field, from the top left: left, top, width, height.
fn units(s: &Session, graphic: u32, member: u32, field: (f64, f64)) -> (f64, f64, f64, f64) {
    let scale = num(s, graphic, "Width") / field.0;
    let height = num(s, graphic, "Height");
    assert!((height / field.1 - scale).abs() < 1.0e-9, "the graphic keeps the proportions of its field");
    let (w, h) = (num(s, member, "Width"), num(s, member, "Height"));
    let left = num(s, member, "PinX") - num(s, member, "LocPinX");
    let bottom = num(s, member, "PinY") - num(s, member, "LocPinY");
    (left / scale, (height - bottom - h) / scale, w / scale, h / scale)
}

/// The fill of a member when it is filled.
fn fill(s: &Session, member: u32) -> Option<String> {
    (num(s, member, "FillPattern") != 0.0).then(|| txt(s, member, "FillForegnd"))
}

/// The line of a member when it is stroked: its ink and its width in pixels of the design's logical units (a pixel is 1/96 inch on paper).
fn line(s: &Session, member: u32) -> Option<(String, f64)> {
    (num(s, member, "LinePattern") != 0.0).then(|| (txt(s, member, "LineColor"), num(s, member, "LineWeight") * 96.0))
}

fn near(got: f64, want: f64) -> bool {
    (got - want).abs() < 1.0e-6
}

#[track_caller]
fn close(got: f64, want: f64, what: &str) {
    assert!((got - want).abs() < 0.001, "{what}: {got}, wanted {want}");
}

/// The cached `X` and `Y` of the rows of the first `Geometry` section of a member, in the units of its own box (from the left and from the bottom).
fn rows(member: &Shape) -> Vec<(String, f64, f64)> {
    let geometry =
        member.sheet.sections.iter().find(|sec| sec.name.as_str() == "Geometry").unwrap_or_else(|| panic!("member {} has no geometry", member.id));
    geometry
        .rows
        .iter()
        .map(|r| {
            let get = |n: &str| {
                r.cells.get(n).and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap_or_else(|| panic!("a row of {} has no {n}", member.id))
            };
            (r.row_type.as_deref().unwrap_or("").to_owned(), get("X"), get("Y"))
        })
        .collect()
}

/// The text a member shows: its characters and what its fields show.
fn shown_text(member: &Shape) -> String {
    member
        .text
        .as_ref()
        .map(|t| {
            t.parts
                .iter()
                .filter_map(|p| match p {
                    TextPart::Chars(c) => Some(c.to_string()),
                    TextPart::Fld { text, .. } => Some(text.to_string()),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default()
}

/// A rectangle with the Shape Data fields of the tests: a number, a percentage, an amount, a text, a number with a format, and a truth value.
fn host(s: &mut Session, x: f64, y: f64) -> u32 {
    let id = drop_shape(s, "rectangle", x, y);
    run(
        s,
        "shapedata.define",
        json!({"id": id, "fields": [
            {"label": "Progress", "name": "Progress", "type": "number", "value": "40"},
            {"label": "Load", "name": "Load", "type": "number", "value": "90"},
            {"label": "Spend", "name": "Spend", "type": "currency", "value": "25"},
            {"label": "Owner", "name": "Owner", "type": "string", "value": "Ann"},
            {"label": "Score", "name": "Score", "type": "number", "format": "0.00", "value": "3.5"},
            {"label": "Done", "name": "Done", "type": "boolean", "value": "true"}
        ]}),
    );
    id
}

fn apply(s: &mut Session, design: &str, params: Json) -> u32 {
    let mut params = params;
    params.as_object_mut().unwrap().insert("design".to_owned(), json!(design));
    let said = run(s, "data_graphic.apply", params);
    let graphics = said["graphics"].as_array().unwrap_or_else(|| panic!("{design}: no graphics in {said}"));
    assert_eq!(graphics.len(), 1, "{said}");
    u32::try_from(graphics[0]["graphic"].as_u64().unwrap()).unwrap()
}

/// Applies `design` to `id`, with the field the design follows when it follows one.
fn apply_to(s: &mut Session, design: &str, id: u32) -> u32 {
    let follows = DESIGNS.iter().find(|d| slug(d.0) == design).unwrap_or_else(|| panic!("no design {design}")).5;
    match follows {
        Some("min_max") => apply(s, design, json!({"ids": [id], "field": "Progress"})),
        Some(_) => apply(s, design, json!({"ids": [id], "field": "Owner"})),
        None => apply(s, design, json!({"ids": [id]})),
    }
}

/// The graphics of the page: `(graphic, host)`.
fn graphics(s: &mut Session) -> Vec<(u32, u32)> {
    let said = run(s, "data_graphic.list", json!({"page": 1}));
    said["graphics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| (u32::try_from(g["graphic"].as_u64().unwrap()).unwrap(), u32::try_from(g["shape"].as_u64().unwrap()).unwrap()))
        .collect()
}

#[test]
fn the_designs_are_the_sixteen_of_the_boards_with_their_places_fields_inks_and_what_they_follow() {
    let mut s = Session::isolated();
    let said = run(&mut s, "data_graphic.designs", json!({}));
    let list = said["designs"].as_array().unwrap_or_else(|| panic!("no designs: {said}"));
    let names: Vec<&str> = list.iter().map(|d| d["name"].as_str().unwrap()).collect();
    assert_eq!(names, DESIGNS.map(|d| d.0), "the sixteen names in board order");
    for (design, (name, board, row, column, (width, height), follows)) in list.iter().zip(DESIGNS) {
        assert_eq!(design["id"].as_str().unwrap(), slug(name));
        assert_eq!(design["board"].as_str().unwrap(), format!("data-graphics/{board}"), "{name}");
        assert_eq!((design["row"].as_u64(), design["column"].as_u64()), (Some(row), Some(column)), "{name}");
        assert_eq!((design["width"].as_f64(), design["height"].as_f64()), (Some(width), Some(height)), "{name}");
        assert_eq!(design["follows"].as_str(), follows, "{name}");
        assert_eq!(design["linked"].as_bool(), Some(follows.is_some()), "{name}");
    }
    let linked: Vec<&str> = list.iter().filter(|d| d["linked"] == true).map(|d| d["name"].as_str().unwrap()).collect();
    assert_eq!(linked, ["Estuary Gauge", "Ink Reservoir", "Tidal Orbit", "Harbor Dial", "Sail Tag"], "five designs follow a field");
}

/// The recipe table of the manifest: the names, the board places and the inks of each design.
#[test]
fn the_names_places_and_inks_are_those_of_the_recipe_table_of_the_manifest() {
    let manifest = include_str!("../../../../docs/design/decorative-sets/0.2.6/MANIFEST.md");
    let section = manifest.split("## Data graphic styles").nth(1).and_then(|t| t.split("## Embellishments").next()).expect("the section");
    let recipes: Vec<(String, String, u64, u64, Vec<String>)> = section
        .lines()
        .filter(|l| l.starts_with("| [data-01](") || l.starts_with("| [data-02]("))
        .map(|line| {
            let cells: Vec<&str> = line.split('|').map(str::trim).collect();
            let board = cells[1].trim_start_matches('[').split(']').next().unwrap().to_owned();
            let mut place = cells[2].split(' ');
            let row: u64 = place.next().unwrap().trim_start_matches('R').parse().unwrap();
            let column: u64 = place.next().unwrap().trim_start_matches('C').parse().unwrap();
            let inks = cells[5].split('`').filter(|t| t.starts_with('#')).map(str::to_ascii_lowercase).collect();
            (cells[3].to_owned(), board, row, column, inks)
        })
        .collect();
    assert_eq!(recipes.len(), 16, "{recipes:?}");
    let mut s = Session::isolated();
    let said = run(&mut s, "data_graphic.designs", json!({}));
    for (design, (name, board, row, column, inks)) in said["designs"].as_array().unwrap().iter().zip(recipes) {
        assert_eq!(design["name"].as_str().unwrap(), name);
        assert_eq!(design["board"].as_str().unwrap(), format!("data-graphics/{board}"), "{name}");
        assert_eq!((design["row"].as_u64().unwrap(), design["column"].as_u64().unwrap()), (row, column), "{name}");
        let mut got: Vec<String> = design["inks"].as_array().unwrap().iter().map(|i| i.as_str().unwrap().to_ascii_lowercase()).collect();
        let mut want = inks;
        got.sort();
        want.sort();
        assert_eq!(got, want, "{name}: the inks of its recipe");
    }
}

#[test]
fn every_design_makes_a_group_of_editable_shapes_in_its_inks_beside_the_shape_in_one_undo_step() {
    let listed = run(&mut Session::isolated(), "data_graphic.designs", json!({}));
    for (n, (name, ..)) in DESIGNS.iter().enumerate() {
        let design = slug(name);
        let inks: Vec<String> = listed["designs"][n]["inks"].as_array().unwrap().iter().map(|i| i.as_str().unwrap().to_ascii_lowercase()).collect();
        let mut s = blank_session();
        let id = host(&mut s, 3.0, 5.0);
        let host_before = shape(&s, id);
        let before = snapshot(&s);
        let graphic = apply_to(&mut s, &design, id);
        let after = snapshot(&s);
        assert_eq!(after.undo_steps, before.undo_steps + 1, "{name} is one undo step");
        assert_eq!(shape(&s, id), host_before, "{name}: the shape, its data, geometry and text are as they were");
        assert_eq!(graphics(&mut s), [(graphic, id)], "{name}");
        let group = shape(&s, graphic);
        assert_eq!(user_of(&group, "DiaCraftDataGraphic").as_deref(), Some(design.as_str()));
        assert!(!group.children.is_empty(), "{name} is made of shapes");
        let field = part(&s, graphic, "field");
        assert_eq!((fill(&s, field.id), line(&s, field.id)), (None, None), "{name}: the field shows nothing");
        let size = DESIGNS[n].4;
        let (x, y, w, h) = units(&s, graphic, field.id, size);
        close(x, 0.0, name);
        close(y, 0.0, name);
        close(w, size.0, name);
        close(h, size.1, name);
        for member in group.children.iter() {
            assert!(member.foreign.is_none(), "{name}: {} is a picture", member.id);
            assert!(member.sheet.sections.iter().any(|sec| sec.name.as_str() == "Geometry"), "{name}: {} has geometry", member.id);
            if let Some(ink) = fill(&s, member.id) {
                assert!(inks.contains(&ink), "{name}: {} is filled in {ink}, not one of {inks:?}", member.id);
            }
            if let Some((ink, _)) = line(&s, member.id) {
                assert!(inks.contains(&ink), "{name}: {} is stroked in {ink}, not one of {inks:?}", member.id);
            }
        }
        // The graphic stands below the shape, centred on it.
        let (hx, hy, hh) = (num(&s, id, "PinX"), num(&s, id, "PinY"), num(&s, id, "Height"));
        close(num(&s, graphic, "PinX"), hx, name);
        let top = num(&s, graphic, "PinY") + num(&s, graphic, "Height") * 0.5;
        assert!(top < hy - hh * 0.5, "{name}: its top {top} is under the shape");
        check_session(&s).unwrap();
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(snapshot(&s).document, before.document, "{name}: undo takes the whole graphic away");
        run(&mut s, "edit.redo", json!({}));
        assert_eq!(snapshot(&s).document, after.document, "{name}: redo puts it back");
    }
}

#[test]
fn the_sizes_are_the_fields_of_the_recipe_at_96_units_to_the_inch() {
    for (name, _, _, _, (w, h), _) in DESIGNS {
        let mut s = blank_session();
        let id = host(&mut s, 3.0, 5.0);
        let graphic = apply_to(&mut s, &slug(name), id);
        close(num(&s, graphic, "Width"), w / 96.0, name);
        close(num(&s, graphic, "Height"), h / 96.0, name);
    }
}

#[test]
fn estuary_gauge_is_a_mist_track_a_teal_bar_and_a_notch_at_80_percent() {
    let mut s = blank_session();
    let id = host(&mut s, 3.0, 5.0);
    let g = apply(&mut s, "estuary-gauge", json!({"ids": [id], "field": "Progress"}));
    let (track, bar, keyline, notch) = (part(&s, g, "track"), part(&s, g, "bar"), part(&s, g, "keyline"), part(&s, g, "notch"));
    assert_eq!(drawn(&s, g).len(), 4);
    assert_eq!((fill(&s, track.id).as_deref(), line(&s, track.id)), (Some(MIST), None));
    assert_eq!(fill(&s, keyline.id), None);
    assert_eq!(line(&s, keyline.id).map(|l| (l.0, l.1.round())), Some((INK.to_owned(), 2.0)), "a 2 px keyline over the bar");
    let order: Vec<String> = shape(&s, g).children.iter().filter_map(|c| user_of(c, "DiaCraftPart")).collect();
    assert_eq!(order, ["field", "track", "bar", "keyline", "notch"], "the keyline and the notch are over the bar");
    assert_eq!((fill(&s, bar.id).as_deref(), line(&s, bar.id)), (Some(TEAL), None), "square ends, no outline");
    let (tx, ty, tw, th) = units(&s, g, track.id, (120.0, 32.0));
    close(tx, 0.0, "track left");
    close(tw, 120.0, "track width");
    assert!(near(ty + th * 0.5, 16.0), "the track is across the middle: {ty} {th}");
    assert_eq!(units(&s, g, bar.id, (120.0, 32.0)).0, tx, "the bar starts at the left edge");
    let (nx, _, _, _) = units(&s, g, notch.id, (120.0, 32.0));
    let notch_x = nx + rows(&notch)[0].1 / num(&s, notch.id, "Width").max(1.0e-12) * units(&s, g, notch.id, (120.0, 32.0)).2;
    close(notch_x, 0.8 * 120.0, "the notch is at 80% of the track");
    assert_eq!(line(&s, notch.id).map(|l| (l.0, l.1)), Some((INK.to_owned(), 1.5)), "a 1.5 px black notch");
}

/// The share of its range a graphic shows, read from the shapes that draw it (not from the cell that says so).
fn drawn_share(s: &Session, design: &str, g: u32) -> f64 {
    match design {
        "estuary-gauge" => {
            let bar = part(s, g, "bar");
            let widest = rows(&bar).iter().map(|r| r.1).fold(0.0_f64, f64::max);
            widest / num(s, part(s, g, "track").id, "Width")
        }
        "ink-reservoir" => {
            let level = part(s, g, "level");
            let highest = rows(&level).iter().map(|r| r.2).fold(0.0_f64, f64::max);
            highest / num(s, level.id, "Height")
        }
        "tidal-orbit" => {
            let arc = part(s, g, "arc");
            if arc_hidden(&arc) {
                return 0.0;
            }
            // The third row ends the outer arc: its angle from the top, clockwise.
            let (_, x, y) = rows(&arc)[2].clone();
            let (w, h) = (num(s, arc.id, "Width"), num(s, arc.id, "Height"));
            let angle = (y - h * 0.5).atan2(x - w * 0.5);
            let turned = (std::f64::consts::FRAC_PI_2 - angle).rem_euclid(std::f64::consts::TAU) / std::f64::consts::TAU;
            if turned < 1.0e-9 { 1.0 } else { turned }
        }
        "harbor-dial" => {
            let needle = part(s, g, "needle");
            let points = rows(&needle);
            let (dx, dy) = (points[1].1 - points[0].1, points[1].2 - points[0].2);
            1.0 - dy.atan2(dx) / std::f64::consts::PI
        }
        other => panic!("{other} follows no number"),
    }
}

fn arc_hidden(arc: &Shape) -> bool {
    arc.sheet
        .sections
        .iter()
        .find(|sec| sec.name.as_str() == "Geometry")
        .and_then(|sec| sec.cells.get("NoShow"))
        .and_then(|c| c.value.as_ref())
        .and_then(|v| v.number())
        .is_some_and(|n| n != 0.0)
}

#[test]
fn each_bar_design_draws_the_share_its_field_is_of_the_range_and_follows_every_change() {
    for design in BARS {
        let mut s = blank_session();
        let id = host(&mut s, 3.0, 5.0);
        let g = apply(&mut s, design, json!({"ids": [id], "field": "Progress"}));
        close(drawn_share(&s, design, g), 0.40, design);
        close(user_num(&s, g, "DataFraction"), 0.40, design);
        assert_eq!(user_of(&shape(&s, g), "DiaCraftDataField").as_deref(), Some("Progress"));
        for (typed, share) in [("80", 0.80), ("5", 0.05), ("100", 1.0), ("0", 0.0), ("250", 1.0), ("-30", 0.0), ("37.5", 0.375), ("40", 0.40)] {
            let steps = snapshot(&s).undo_steps;
            run(&mut s, "shapedata.set", json!({"id": id, "row": "Progress", "value": typed}));
            assert_eq!(snapshot(&s).undo_steps, steps + 1, "the change of the value is one step");
            close(drawn_share(&s, design, g), share, &format!("{design} at {typed}"));
        }
        // An empty value draws nothing, and the value brought back draws again.
        run(&mut s, "shapedata.set", json!({"id": id, "row": "Progress", "value": ""}));
        close(drawn_share(&s, design, g), 0.0, &format!("{design} with no value"));
        run(&mut s, "edit.undo", json!({}));
        close(drawn_share(&s, design, g), 0.40, &format!("{design} undone"));
        run(&mut s, "edit.redo", json!({}));
        close(drawn_share(&s, design, g), 0.0, &format!("{design} redone"));
        check_session(&s).unwrap();
    }
}

#[test]
fn the_minimum_is_empty_and_the_maximum_full_whatever_they_are() {
    // Minimum 15, maximum 150, value 15 empty and 150 full.
    for design in BARS {
        let mut s = blank_session();
        let id = host(&mut s, 3.0, 5.0);
        run(&mut s, "shapedata.set", json!({"id": id, "row": "Progress", "value": "15"}));
        let g = apply(&mut s, design, json!({"ids": [id], "field": "Progress", "min": 15, "max": 150}));
        close(drawn_share(&s, design, g), 0.0, design);
        for (typed, share) in [("150", 1.0), ("82.5", 0.5), ("10", 0.0), ("300", 1.0)] {
            run(&mut s, "shapedata.set", json!({"id": id, "row": "Progress", "value": typed}));
            close(drawn_share(&s, design, g), share, &format!("{design} at {typed}"));
        }
    }
}

#[test]
fn a_number_with_no_value_reads_as_zero_when_the_graphic_is_applied() {
    let mut s = blank_session();
    let id = host(&mut s, 3.0, 5.0);
    run(&mut s, "shapedata.set", json!({"id": id, "row": "Progress", "value": ""}));
    let g = apply(&mut s, "estuary-gauge", json!({"ids": [id], "field": "Progress", "min": -10, "max": 10}));
    close(drawn_share(&s, "estuary-gauge", g), 0.5, "an unset number is 0, halfway from -10 to 10");
}

#[test]
fn a_percentage_and_an_amount_are_read_as_the_field_shows_them() {
    let mut s = blank_session();
    let id = host(&mut s, 3.0, 5.0);
    run(&mut s, "shapedata.set", json!({"id": id, "row": "Progress", "value": "40%"}));
    let percent = apply(&mut s, "estuary-gauge", json!({"ids": [id], "field": "Progress"}));
    close(drawn_share(&s, "estuary-gauge", percent), 0.40, "a percentage runs from 0% to 100%");
    run(&mut s, "shapedata.set", json!({"id": id, "row": "Progress", "value": "75%"}));
    close(drawn_share(&s, "estuary-gauge", percent), 0.75, "and follows");
    let other = host(&mut s, 6.0, 5.0);
    let amount = apply(&mut s, "ink-reservoir", json!({"ids": [other], "field": "Spend", "min": 0, "max": 50}));
    close(drawn_share(&s, "ink-reservoir", amount), 0.5, "an amount of money, 25 of 50");
    run(&mut s, "shapedata.set", json!({"id": other, "row": "Spend", "value": "10"}));
    close(drawn_share(&s, "ink-reservoir", amount), 0.2, "and follows");
    let third = host(&mut s, 3.0, 8.0);
    let within = apply(&mut s, "estuary-gauge", json!({"ids": [third], "field": "Progress", "min": 20, "max": 80}));
    run(&mut s, "shapedata.set", json!({"id": third, "row": "Progress", "value": "50"}));
    close(drawn_share(&s, "estuary-gauge", within), 0.5, "50 of 20 to 80");
}

#[test]
fn a_percentage_field_takes_its_minimum_and_maximum_as_percentages() {
    let mut s = blank_session();
    let id = host(&mut s, 3.0, 5.0);
    run(&mut s, "shapedata.set", json!({"id": id, "row": "Progress", "value": "40%"}));
    let g = apply(&mut s, "estuary-gauge", json!({"ids": [id], "field": "Progress", "min": 20, "max": 60}));
    close(drawn_share(&s, "estuary-gauge", g), 0.5, "40% of 20% to 60%");
}

#[test]
fn a_changed_value_changes_the_designs_that_follow_it_and_no_other_and_no_other_data() {
    let mut s = blank_session();
    // Each shape has its own values, and five graphics follow five different ones.
    let mut hosts = Vec::new();
    for (k, design) in ["estuary-gauge", "ink-reservoir", "tidal-orbit", "harbor-dial", "sail-tag"].iter().enumerate() {
        let id = host(&mut s, 2.0 + k as f64 * 1.5, 7.0);
        let typed = format!("{}", 10 * (k + 1));
        run(&mut s, "shapedata.set", json!({"id": id, "row": "Progress", "value": typed}));
        run(&mut s, "shapedata.set", json!({"id": id, "row": "Owner", "value": format!("owner {k}")}));
        let field = if *design == "sail-tag" { "Owner" } else { "Progress" };
        let g = apply(&mut s, design, json!({"ids": [id], "field": field}));
        hosts.push((design.to_string(), id, g));
    }
    // The other eleven, on shapes of their own with the same data.
    let mut samples = Vec::new();
    for (k, design) in DESIGNS.iter().filter(|d| d.5.is_none()).enumerate() {
        let id = host(&mut s, 1.0 + k as f64 * 0.7, 3.0);
        let g = apply(&mut s, &slug(design.0), json!({"ids": [id]}));
        samples.push((slug(design.0), id, g));
    }
    let sample_shapes = |s: &Session| -> Vec<Shape> { samples.iter().map(|(_, _, g)| shape(s, *g)).collect() };
    let sample_hosts = |s: &Session| -> Vec<Shape> { samples.iter().map(|(_, h, _)| shape(s, *h)).collect() };
    let (sample_graphics_before, sample_hosts_before) = (sample_shapes(&s), sample_hosts(&s));
    // Change the data of every host: the followed values and an unrelated one.
    let hosts_before: Vec<Shape> = hosts.iter().map(|(_, h, _)| shape(&s, *h)).collect();
    let graphics_before: Vec<Shape> = hosts.iter().map(|(_, _, g)| shape(&s, *g)).collect();
    let (changed_design, changed_host, changed_graphic) = hosts[0].clone();
    run(&mut s, "shapedata.set", json!({"id": changed_host, "row": "Progress", "value": "95"}));
    close(drawn_share(&s, &changed_design, changed_graphic), 0.95, "the changed one follows");
    for (n, (design, h, g)) in hosts.iter().enumerate().skip(1) {
        assert_eq!(shape(&s, *g), graphics_before[n], "{design}: another shape's graphic does not change");
        assert_eq!(shape(&s, *h), hosts_before[n], "{design}: another shape's data does not change");
    }
    // The text design follows its own shape's text.
    let (_, tag_host, tag) = hosts[4].clone();
    assert_eq!(shown_text(&part(&s, tag, "tag")), "owner 4");
    run(&mut s, "shapedata.set", json!({"id": tag_host, "row": "Owner", "value": "Bo"}));
    assert_eq!(shown_text(&part(&s, tag, "tag")), "Bo", "the tag follows the text");
    // A value no design follows changes none of them.
    let all_before: Vec<Shape> = hosts.iter().map(|(_, _, g)| shape(&s, *g)).collect();
    run(&mut s, "shapedata.set", json!({"id": changed_host, "row": "Load", "value": "1"}));
    let all_after: Vec<Shape> = hosts.iter().map(|(_, _, g)| shape(&s, *g)).collect();
    assert_eq!(all_after, all_before, "a field no graphic follows");
    // The sample designs have not moved, and neither has any data of their shapes.
    for (_, h, _) in &samples {
        run(&mut s, "shapedata.set", json!({"id": h, "row": "Progress", "value": "99"}));
    }
    assert_eq!(sample_shapes(&s), sample_graphics_before, "a sample design follows nothing");
    for (n, shape_after) in sample_hosts(&s).iter().enumerate() {
        assert_eq!(shape_after.sheet.sections.len(), sample_hosts_before[n].sheet.sections.len(), "no row is added to a host");
    }
}

#[test]
fn sail_tag_shows_the_text_of_its_field_through_the_format_of_the_field_in_place_of_the_strokes() {
    let mut s = blank_session();
    let id = host(&mut s, 3.0, 5.0);
    let g = apply(&mut s, "sail-tag", json!({"ids": [id], "field": "Score"}));
    let tag = part(&s, g, "tag");
    assert_eq!(shown_text(&tag), "3.50", "through the format of the field");
    assert_eq!(fill(&s, tag.id).as_deref(), Some(TEAL));
    assert_eq!(
        value(&s, 1, tag.id, &CellAddr::in_row("Character", None, diacraft_doc::RowKey::Ix(0), "Color")).map(|v| v.text().to_ascii_lowercase()),
        Some(PAPER.to_owned()),
        "paper letters on teal"
    );
    assert!(!parts(&s, g).contains_key("stroke-1"), "the words take the place of the strokes that mark them");
    run(&mut s, "shapedata.set", json!({"id": id, "row": "Score", "value": "12"}));
    assert_eq!(shown_text(&part(&s, g, "tag")), "12.00");
    // A number with no value reads as 0, as any field of it does.
    run(&mut s, "shapedata.set", json!({"id": id, "row": "Score", "value": ""}));
    assert_eq!(shown_text(&part(&s, g, "tag")), "0.00", "a number with no value is 0");
    // A text with no value shows nothing, and a date that was never set shows nothing until it has one.
    let other = drop_shape(&mut s, "rectangle", 6.0, 5.0);
    run(
        &mut s,
        "shapedata.define",
        json!({"id": other, "fields": [{"label": "Owner", "name": "Owner", "type": "string", "value": "Ann"}, {"label": "When", "name": "When", "type": "date"}]}),
    );
    let name = apply(&mut s, "sail-tag", json!({"ids": [other], "field": "Owner"}));
    run(&mut s, "shapedata.set", json!({"id": other, "row": "Owner", "value": ""}));
    assert_eq!(shown_text(&part(&s, name, "tag")), "", "an empty text shows nothing");
    let when = apply(&mut s, "sail-tag", json!({"ids": [other], "field": "When"}));
    assert_eq!(shown_text(&part(&s, when, "tag")), "", "a date never set shows nothing");
    run(&mut s, "shapedata.set", json!({"id": other, "row": "When", "value": "2026-03-04"}));
    assert!(shown_text(&part(&s, when, "tag")).contains("2026"), "{:?}", shown_text(&part(&s, when, "tag")));
    run(&mut s, "shapedata.set", json!({"id": other, "row": "When", "value": ""}));
    assert_eq!(shown_text(&part(&s, when, "tag")), "", "cleared, it shows nothing again");
    // An amount of money is shown through the field's format.
    let paid = host(&mut s, 3.0, 8.0);
    let money = apply(&mut s, "sail-tag", json!({"ids": [paid], "field": "Spend"}));
    run(&mut s, "shapedata.set", json!({"id": paid, "row": "Spend", "value": "31"}));
    assert!(shown_text(&part(&s, money, "tag")).contains("31"), "{:?}", shown_text(&part(&s, money, "tag")));
}

/// The fill and the line of a part, by their inks.
type Inks = (Option<String>, Option<String>);

/// The parts of each sample design as the recipe states them, by name.
fn look(s: &Session, g: u32) -> BTreeMap<String, Inks> {
    drawn(s, g).into_iter().map(|(name, m)| (name, (fill(s, m.id), line(s, m.id).map(|l| l.0)))).collect()
}

fn on(s: &mut Session, design: &str) -> u32 {
    let id = host(s, 3.0, 5.0);
    apply(s, design, json!({"ids": [id]}))
}

fn filled(ink: &str) -> Inks {
    (Some(ink.to_owned()), None)
}

fn ringed(fill: &str, line: &str) -> Inks {
    (Some(fill.to_owned()), Some(line.to_owned()))
}

fn stroked(ink: &str) -> Inks {
    (None, Some(ink.to_owned()))
}

fn listed(entries: &[(&str, Inks)]) -> BTreeMap<String, Inks> {
    entries.iter().map(|(n, l)| ((*n).to_owned(), l.clone())).collect()
}

#[test]
fn reef_beads_are_seven_outlined_circles_the_first_four_teal() {
    let mut s = blank_session();
    let g = on(&mut s, "reef-beads");
    let mut want = Vec::new();
    for k in 1..=7 {
        want.push((format!("bead-{k}"), ringed(if k <= 4 { TEAL } else { PAPER }, INK)));
    }
    assert_eq!(look(&s, g), want.into_iter().collect());
    let mut last_right = 0.0;
    for k in 1..=7 {
        let bead = part(&s, g, &format!("bead-{k}"));
        assert_eq!(line(&s, bead.id).map(|l| l.1.round()), Some(2.0), "2 px outlines");
        assert_eq!(rows(&bead)[0].0, "Ellipse");
        let (x, y, w, h) = units(&s, g, bead.id, (120.0, 32.0));
        close(w, h, "a circle");
        close(y + h * 0.5, 16.0, "on the middle line");
        assert!(x >= last_right, "evenly spaced from the left");
        last_right = x + w;
    }
    let gaps: Vec<f64> = (2..=7)
        .map(|k| {
            units(&s, g, part(&s, g, &format!("bead-{k}")).id, (120.0, 32.0)).0
                - units(&s, g, part(&s, g, &format!("bead-{}", k - 1)).id, (120.0, 32.0)).0
        })
        .collect();
    assert!(gaps.windows(2).all(|w| near(w[0], w[1])), "one pitch: {gaps:?}");
}

#[test]
fn ink_reservoir_is_a_thermometer_with_a_rust_bulb_and_a_teal_level_to_60_percent() {
    let mut s = blank_session();
    let g = {
        let id = host(&mut s, 3.0, 5.0);
        run(&mut s, "shapedata.set", json!({"id": id, "row": "Progress", "value": "60"}));
        apply(&mut s, "ink-reservoir", json!({"ids": [id], "field": "Progress"}))
    };
    assert_eq!(look(&s, g), listed(&[("glass", filled(PAPER)), ("level", filled(TEAL)), ("bulb", filled(RUST)), ("outline", stroked(INK))]));
    let (outline, level, bulb) = (part(&s, g, "outline"), part(&s, g, "level"), part(&s, g, "bulb"));
    assert_eq!(line(&s, outline.id).map(|l| l.1.round()), Some(2.0), "a slim 2 px ink thermometer");
    let (lx, ly, lw, lh) = units(&s, g, level.id, (32.0, 120.0));
    let (bx, by, bw, bh) = units(&s, g, bulb.id, (32.0, 120.0));
    close(bw, bh, "a round bulb");
    close(bx + bw * 0.5, 16.0, "in the middle");
    assert!(lw < bw && ly + lh <= by + bh * 0.5 && lx + lw * 0.5 > 15.9 && lx + lw * 0.5 < 16.1, "the column stands over the bulb");
    close(drawn_share(&s, "ink-reservoir", g), 0.60, "the level");
}

#[test]
fn lantern_states_are_a_capsule_with_three_lamps_each_with_a_mark_of_its_own() {
    let mut s = blank_session();
    let g = on(&mut s, "lantern-states");
    assert_eq!(
        look(&s, g),
        listed(&[
            ("capsule", ringed(PAPER, INK)),
            ("lamp-1", ringed(RUST, INK)),
            ("lamp-2", ringed(OCHRE, INK)),
            ("lamp-3", ringed(TEAL, INK)),
            ("mark-1", stroked(INK)),
            ("mark-2", stroked(INK)),
            ("mark-3", stroked(INK)),
        ])
    );
    let shapes: Vec<Vec<String>> = (1..=3).map(|k| rows(&part(&s, g, &format!("mark-{k}"))).into_iter().map(|r| r.0).collect()).collect();
    assert!(shapes[0] != shapes[1] && shapes[1] != shapes[2] && shapes[0] != shapes[2], "three different marks: {shapes:?}");
    for k in 1..=3 {
        let (mx, my, mw, mh) = units(&s, g, part(&s, g, &format!("mark-{k}")).id, (120.0, 32.0));
        let (lx, ly, lw, lh) = units(&s, g, part(&s, g, &format!("lamp-{k}")).id, (120.0, 32.0));
        assert!(mx >= lx && my >= ly && mx + mw <= lx + lw && my + mh <= ly + lh, "mark {k} is inside its lamp");
        assert_eq!(line(&s, part(&s, g, &format!("mark-{k}")).id).map(|l| l.1), Some(1.5), "a 1.5 px secondary stroke");
    }
}

#[test]
fn salt_horizon_is_three_teal_bars_of_75_50_and_30_percent_from_one_baseline() {
    let mut s = blank_session();
    let g = on(&mut s, "salt-horizon");
    assert_eq!(look(&s, g), listed(&[("bar-1", filled(TEAL)), ("bar-2", filled(TEAL)), ("bar-3", filled(TEAL))]));
    let boxes: Vec<_> = (1..=3).map(|k| units(&s, g, part(&s, g, &format!("bar-{k}")).id, (120.0, 32.0))).collect();
    for (b, share) in boxes.iter().zip([0.75, 0.50, 0.30]) {
        close(b.0, 0.0, "the shared baseline");
        close(b.2, 120.0 * share, "the length");
    }
    assert!(boxes[0].1 + boxes[0].3 < boxes[1].1 && boxes[1].1 + boxes[1].3 < boxes[2].1, "one under the other: {boxes:?}");
}

#[test]
fn shingle_stack_is_two_columns_of_five_blocks_six_teal_from_the_bottom() {
    let mut s = blank_session();
    let g = on(&mut s, "shingle-stack");
    let all = drawn(&s, g);
    assert_eq!(all.len(), 10);
    let mut blocks: Vec<(f64, f64, String)> =
        all.values().map(|m| (units(&s, g, m.id, (48.0, 48.0)).1, units(&s, g, m.id, (48.0, 48.0)).0, fill(&s, m.id).unwrap())).collect();
    blocks.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.total_cmp(&b.1)));
    let inks: Vec<&str> = blocks.iter().map(|b| b.2.as_str()).collect();
    assert_eq!(&inks[..6], [TEAL; 6], "the six from the bottom");
    assert_eq!(&inks[6..], [MIST; 4], "the four above");
    let columns: std::collections::BTreeSet<i64> = blocks.iter().map(|b| b.1.round() as i64).collect();
    let rows_of: std::collections::BTreeSet<i64> = blocks.iter().map(|b| b.0.round() as i64).collect();
    assert_eq!((columns.len(), rows_of.len()), (2, 5), "two columns of five");
    assert!(all.values().all(|m| line(&s, m.id) == Some((INK.to_owned(), 1.5))), "thin ink outlines: the blocks are small");
}

#[test]
fn tidal_orbit_is_a_ring_a_tenth_thick_with_the_teal_arc_clockwise_to_72_percent() {
    let mut s = blank_session();
    let g = {
        let id = host(&mut s, 3.0, 5.0);
        run(&mut s, "shapedata.set", json!({"id": id, "row": "Progress", "value": "72"}));
        apply(&mut s, "tidal-orbit", json!({"ids": [id], "field": "Progress"}))
    };
    assert_eq!(look(&s, g), listed(&[("track", filled(MIST)), ("arc", filled(TEAL))]));
    let (track, arc) = (part(&s, g, "track"), part(&s, g, "arc"));
    for m in [&track, &arc] {
        let (x, y, w, h) = units(&s, g, m.id, (48.0, 48.0));
        close(x, 0.0, "x");
        close(y, 0.0, "y");
        close(w, 48.0, "the ring fills the field");
        close(h, 48.0, "h");
    }
    // The inner radius is 0.4 of the box: a band a tenth of the diameter thick.
    let (w, h) = (num(&s, arc.id, "Width"), num(&s, arc.id, "Height"));
    let inner: Vec<f64> = rows(&arc).iter().map(|r| ((r.1 - w * 0.5).powi(2) + (r.2 - h * 0.5).powi(2)).sqrt() / w).collect();
    assert!(inner.iter().any(|r| near(*r, 0.5)) && inner.iter().any(|r| near(*r, 0.4)), "{inner:?}");
    // It starts at the top and runs clockwise: the end of the outer arc is at the angle of 72 percent.
    let (_, x, y) = rows(&arc)[0].clone();
    close(x / w, 0.5, "starts at the top");
    close(y / h, 1.0, "starts at the top");
    close(drawn_share(&s, "tidal-orbit", g), 0.72, "72 percent");
}

#[test]
fn quill_tally_is_four_teal_strokes_and_one_slash_across_them_4_px_wide() {
    let mut s = blank_session();
    let g = on(&mut s, "quill-tally");
    let want: Vec<(&str, _)> = ["stroke-1", "stroke-2", "stroke-3", "stroke-4", "slash"].map(|n| (n, stroked(TEAL))).to_vec();
    assert_eq!(look(&s, g), listed(&want));
    for m in drawn(&s, g).values() {
        assert_eq!(line(&s, m.id).map(|l| l.1.round()), Some(4.0));
    }
    let xs: Vec<f64> = (1..=4).map(|k| units(&s, g, part(&s, g, &format!("stroke-{k}")).id, (120.0, 32.0)).0).collect();
    assert!(xs.windows(2).all(|w| w[0] < w[1]), "four strokes from the left: {xs:?}");
    let slash = units(&s, g, part(&s, g, "slash").id, (120.0, 32.0));
    assert!(slash.0 < xs[0] && slash.0 + slash.2 > xs[3], "the slash crosses all four: {slash:?} {xs:?}");
    let ends = rows(&part(&s, g, "slash"));
    assert!(ends[1].2 > ends[0].2, "it rises to the right");
}

#[test]
fn harbor_dial_is_a_mist_half_ring_an_ink_needle_to_the_upper_right_and_a_rust_pivot() {
    let mut s = blank_session();
    let g = {
        let id = host(&mut s, 3.0, 5.0);
        run(&mut s, "shapedata.set", json!({"id": id, "row": "Progress", "value": "68"}));
        apply(&mut s, "harbor-dial", json!({"ids": [id], "field": "Progress"}))
    };
    assert_eq!(look(&s, g), listed(&[("band", filled(MIST)), ("needle", stroked(INK)), ("pivot", filled(RUST))]));
    assert_eq!(line(&s, part(&s, g, "needle").id).map(|l| l.1.round()), Some(4.0), "4 px needle");
    let points = rows(&part(&s, g, "needle"));
    assert!(points[1].1 > points[0].1 && points[1].2 > points[0].2, "to the upper right: {points:?}");
    close(drawn_share(&s, "harbor-dial", g), 0.68, "the needle");
    let (px, py, pw, ph) = units(&s, g, part(&s, g, "pivot").id, (48.0, 48.0));
    let (bx, by, bw, bh) = units(&s, g, part(&s, g, "band").id, (48.0, 48.0));
    close(pw, ph, "a round pivot");
    close(px + pw * 0.5, bx + bw * 0.5, "at the middle of the half ring");
    close(py + ph * 0.5, by + bh, "on its baseline");
}

#[test]
fn sedge_flags_are_three_pennants_on_rising_poles_two_teal_and_one_mist() {
    let mut s = blank_session();
    let g = on(&mut s, "sedge-flags");
    assert_eq!(
        look(&s, g),
        listed(&[
            ("pole-1", stroked(INK)),
            ("pole-2", stroked(INK)),
            ("pole-3", stroked(INK)),
            ("flag-1", filled(TEAL)),
            ("flag-2", filled(TEAL)),
            ("flag-3", filled(MIST)),
        ])
    );
    let poles: Vec<_> = (1..=3).map(|k| units(&s, g, part(&s, g, &format!("pole-{k}")).id, (120.0, 32.0))).collect();
    assert!(poles[0].3 < poles[1].3 && poles[1].3 < poles[2].3, "rising: {poles:?}");
    for pole in &poles {
        close(pole.1 + pole.3, poles[0].1 + poles[0].3, "on one ground line");
    }
    for k in 1..=3 {
        let flag = units(&s, g, part(&s, g, &format!("flag-{k}")).id, (120.0, 32.0));
        close(flag.1, poles[k - 1].1, "at the top of its pole");
        assert!(flag.0 >= poles[k - 1].0, "to the right of its pole");
    }
}

#[test]
fn pearl_steps_are_five_teal_circles_from_6_to_22_across_on_a_baseline() {
    let mut s = blank_session();
    let g = on(&mut s, "pearl-steps");
    let mut want = vec![("baseline", stroked(INK))];
    want.extend(["pearl-1", "pearl-2", "pearl-3", "pearl-4", "pearl-5"].map(|n| (n, filled(TEAL))));
    assert_eq!(look(&s, g), listed(&want));
    let base = units(&s, g, part(&s, g, "baseline").id, (120.0, 32.0));
    assert_eq!(line(&s, part(&s, g, "baseline").id).map(|l| l.1), Some(1.5), "a subtle line");
    let mut last_right = 0.0;
    for (k, across) in [6.0, 10.0, 14.0, 18.0, 22.0].into_iter().enumerate() {
        let (x, y, w, h) = units(&s, g, part(&s, g, &format!("pearl-{}", k + 1)).id, (120.0, 32.0));
        close(w, across, "diameter");
        close(h, across, "round");
        close(y + h, base.1 + base.3 * 0.5, "resting on the baseline");
        assert!(x >= last_right, "in a row");
        last_right = x + w;
    }
}

#[test]
fn kelp_spark_is_a_jagged_teal_line_of_five_points_with_a_rust_dot_at_its_end() {
    let mut s = blank_session();
    let g = on(&mut s, "kelp-spark");
    assert_eq!(look(&s, g), listed(&[("spark", stroked(TEAL)), ("end", filled(RUST))]));
    let spark = part(&s, g, "spark");
    assert_eq!(line(&s, spark.id).map(|l| l.1.round()), Some(3.0), "3 px");
    let points = rows(&spark);
    assert_eq!(points.len(), 5, "five points");
    assert!(points.windows(2).all(|w| w[0].1 < w[1].1), "left to right");
    let turns: Vec<bool> = points.windows(2).map(|w| w[1].2 > w[0].2).collect();
    assert!(turns.windows(2).all(|w| w[0] != w[1]), "it zigzags: {points:?}");
    let (x, y, w, h) = units(&s, g, spark.id, (120.0, 32.0));
    let last = points[4].clone();
    let (ex, ey) = (x + last.1 / num(&s, spark.id, "Width") * w, y + h - last.2 / num(&s, spark.id, "Height") * h);
    let dot = units(&s, g, part(&s, g, "end").id, (120.0, 32.0));
    close(dot.0 + dot.2 * 0.5, ex, "the dot is at the end");
    close(dot.1 + dot.3 * 0.5, ey, "the dot is at the end");
}

#[test]
fn sail_tag_without_a_field_is_not_made_and_its_sample_has_two_paper_strokes() {
    let mut s = blank_session();
    let id = host(&mut s, 3.0, 5.0);
    assert!(refused(&mut s, "data_graphic.apply", json!({"design": "sail-tag", "ids": [id]})).contains("field"));
    let sample = diacraft_engine::draw::data_graphic::sample("sail-tag").unwrap();
    let page = sample.first_foreground_page().unwrap();
    let group = page.shapes.iter().find(|sh| sh.kind == ShapeType::Group).expect("a graphic");
    let names: Vec<String> = group.children.iter().filter_map(|c| user_of(c, "DiaCraftPart")).collect();
    assert_eq!(names, ["field", "tag", "stroke-1", "stroke-2"]);
    let inks: Vec<Option<String>> = group
        .children
        .iter()
        .skip(1)
        .map(|c| {
            let name = if user_of(c, "DiaCraftPart").as_deref() == Some("tag") { "FillForegnd" } else { "LineColor" };
            c.sheet.cell(name).and_then(|cell| cell.value.as_ref()).map(|v| v.text().to_ascii_lowercase())
        })
        .collect();
    assert_eq!(inks, [Some(TEAL.to_owned()), Some(PAPER.to_owned()), Some(PAPER.to_owned())]);
    // The tag is pointed at the right: its rows end one point past the others.
    let tag = &group.children.iter().nth(1).unwrap();
    let xs: Vec<f64> = rows(tag).iter().map(|r| r.1).collect();
    let right = xs.iter().copied().fold(0.0_f64, f64::max);
    assert_eq!(xs.iter().filter(|x| near(**x, right)).count(), 1, "one tip at the right: {xs:?}");
    assert_eq!(rows(tag).len(), 6, "a pentagon closed on itself");
}

#[test]
fn cove_signal_is_a_teal_triangle_up_an_ink_bar_and_a_rust_triangle_down() {
    let mut s = blank_session();
    let g = on(&mut s, "cove-signal");
    assert_eq!(look(&s, g), listed(&[("up", filled(TEAL)), ("flat", filled(INK)), ("down", filled(RUST))]));
    let (up, flat, down) = (part(&s, g, "up"), part(&s, g, "flat"), part(&s, g, "down"));
    let apex = |m: &Shape, top: bool| {
        let points = rows(m);
        let h = num(&s, m.id, "Height");
        points.iter().filter(|r| near(r.2, if top { h } else { 0.0 })).count()
    };
    assert_eq!((apex(&up, true), apex(&down, false)), (1, 1), "one corner at the top of up, one at the foot of down");
    let (_, _, w, h) = units(&s, g, flat.id, (120.0, 32.0));
    assert!(w > h * 3.0, "a flat bar");
    let xs: Vec<f64> = [&up, &flat, &down].iter().map(|m| units(&s, g, m.id, (120.0, 32.0)).0).collect();
    assert!(xs.windows(2).all(|w| w[0] < w[1]), "up, flat, down: {xs:?}");
}

#[test]
fn mica_meter_is_five_diamonds_three_teal_and_two_hollow_with_a_2_px_teal_edge() {
    let mut s = blank_session();
    let g = on(&mut s, "mica-meter");
    let mut want = Vec::new();
    for k in 1..=5 {
        let look = if k <= 3 { filled(TEAL) } else { stroked(TEAL) };
        want.push((format!("diamond-{k}"), look));
    }
    assert_eq!(look(&s, g), want.into_iter().collect());
    let widths: Vec<f64> = (1..=5).map(|k| units(&s, g, part(&s, g, &format!("diamond-{k}")).id, (120.0, 32.0)).2).collect();
    assert!(widths.windows(2).all(|w| near(w[0], w[1])), "equal: {widths:?}");
    for k in 4..=5 {
        assert_eq!(line(&s, part(&s, g, &format!("diamond-{k}")).id).map(|l| l.1.round()), Some(2.0));
    }
    let diamond = rows(&part(&s, g, "diamond-1"));
    assert_eq!(diamond.len(), 5, "four corners closed on itself");
}

#[test]
fn current_split_is_a_bar_of_50_30_and_20_percent_in_a_thin_ink_frame() {
    let mut s = blank_session();
    let g = on(&mut s, "current-split");
    assert_eq!(
        look(&s, g),
        listed(&[("segment-1", filled(TEAL)), ("segment-2", filled(MIST)), ("segment-3", filled(RUST)), ("frame", stroked(INK))])
    );
    let frame = units(&s, g, part(&s, g, "frame").id, (120.0, 32.0));
    assert_eq!(line(&s, part(&s, g, "frame").id).map(|l| l.1), Some(1.5), "a thin ink frame");
    let mut left = frame.0;
    for (k, share) in [0.50, 0.30, 0.20].into_iter().enumerate() {
        let b = units(&s, g, part(&s, g, &format!("segment-{}", k + 1)).id, (120.0, 32.0));
        close(b.0, left, "end to end");
        close(b.2, frame.2 * share, "the share");
        close(b.1, frame.1, "the frame's height");
        close(b.3, frame.3, "the frame's height");
        left += b.2;
    }
}

/// The distance from `p` to the path a member draws, in inches, in the member's own frame.
fn off_path(s: &Session, member: &Shape, p: (f64, f64)) -> f64 {
    let d = doc(s);
    let at = d.find_shape(Owner::Page(1), member.id).unwrap();
    let rows = Resolver::new(d).effective_rows(&SheetRef::Shape(at), &SectionKey::new("Geometry", Some(0))).expect("a Geometry section");
    let (geometry, skipped) = diacraft_render::geom_rows(&rows);
    assert_eq!(skipped, 0, "a row of a type nobody reads");
    let path = diacraft_geom::build_path(&geometry, kurbo::Size::new(num(s, member.id, "Width"), num(s, member.id, "Height"))).expect("a path");
    let (mut last, mut nearest) = (kurbo::Point::ZERO, f64::INFINITY);
    let q = kurbo::Point::new(p.0, p.1);
    kurbo::flatten(path.elements().iter().copied(), 1.0e-6, |el| match el {
        kurbo::PathEl::MoveTo(to) => last = to,
        kurbo::PathEl::LineTo(to) => {
            let line = to - last;
            let t = if line.hypot2() > 0.0 { ((q - last).dot(line) / line.hypot2()).clamp(0.0, 1.0) } else { 0.0 };
            nearest = nearest.min((q - (last + line * t)).hypot());
            last = to;
        }
        _ => {}
    });
    nearest
}

/// A circle of a design, in the units of its field from the left and from the top, and angles (degrees, from the right, counterclockwise) at which the part named draws it.
type Round = (&'static str, &'static str, (f64, f64), f64, &'static [f64]);

/// **The round parts are round**: a part whose box is not square draws its arcs as circles, not as ellipses of its box.
#[test]
fn the_arcs_of_every_design_are_circles_whatever_the_shape_of_the_part_they_are_in() {
    const ROUND: [Round; 12] = [
        ("lantern-states", "capsule", (31.5, 16.0), 15.0, &[135.0, 225.0]),
        ("lantern-states", "capsule", (88.5, 16.0), 15.0, &[45.0, -45.0]),
        ("ink-reservoir", "outline", (16.0, 9.0), 8.0, &[45.0, 135.0]),
        ("ink-reservoir", "outline", (16.0, 104.0), 15.0, &[0.0, 180.0, -45.0, 225.0]),
        ("ink-reservoir", "glass", (16.0, 104.0), 15.0, &[0.0, 180.0, -45.0, 225.0]),
        ("harbor-dial", "band", (24.0, 34.0), 24.0, &[45.0, 135.0, 20.0]),
        ("harbor-dial", "band", (24.0, 34.0), 18.0, &[45.0, 135.0, 20.0]),
        ("tidal-orbit", "track", (24.0, 24.0), 24.0, &[45.0, 200.0, -70.0]),
        ("tidal-orbit", "track", (24.0, 24.0), 19.2, &[45.0, 200.0]),
        ("tidal-orbit", "arc", (24.0, 24.0), 24.0, &[45.0, -45.0, -135.0]),
        ("tidal-orbit", "arc", (24.0, 24.0), 19.2, &[45.0, -45.0, -135.0]),
        ("reef-beads", "bead-1", (9.0, 16.0), 7.5, &[30.0, 135.0, -100.0]),
    ];
    for (design, name, centre, radius, angles) in ROUND {
        let mut s = blank_session();
        let id = host(&mut s, 3.0, 5.0);
        if design == "tidal-orbit" {
            run(&mut s, "shapedata.set", json!({"id": id, "row": "Progress", "value": "72"}));
        }
        let g = apply_to(&mut s, design, id);
        let member = part(&s, g, name);
        let size = DESIGNS.iter().find(|d| slug(d.0) == design).unwrap().4;
        let scale = num(&s, g, "Width") / size.0;
        let (left, top, _, height) = units(&s, g, member.id, size);
        for angle in angles {
            let turned = angle.to_radians();
            let (x, y) = (centre.0 + radius * turned.cos(), centre.1 - radius * turned.sin());
            let local = ((x - left) * scale, (height - (y - top)) * scale);
            let off = off_path(&s, &member, local);
            assert!(off < 1.0e-3, "{design} {name}: the circle of radius {radius} at {angle} degrees is {off} in from the path");
        }
    }
}

#[test]
fn each_design_looks_different_and_its_sample_shows_the_values_of_the_boards() {
    let mut seen: Vec<(String, &str)> = Vec::new();
    for (name, ..) in DESIGNS {
        let sample = diacraft_engine::draw::data_graphic::sample(&slug(name)).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        let page = sample.first_foreground_page().unwrap();
        assert_eq!(page.shapes.len(), 1, "{name}: only the graphic");
        let group = page.shapes.iter().next().unwrap();
        let mut look = String::new();
        for m in group.children.iter() {
            for n in ["PinX", "PinY", "Width", "Height", "FillForegnd", "LineColor"] {
                look.push_str(&m.sheet.cell(n).and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned()).unwrap_or_default());
                look.push(',');
            }
            look.push_str(&format!("{};", m.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").map(|s| s.rows.len()).sum::<usize>()));
        }
        if let Some((_, other)) = seen.iter().find(|(l, _)| *l == look) {
            panic!("{name} looks like {other}");
        }
        seen.push((look, name));
    }
    for (design, share) in SAMPLE_SHARES {
        let sample = diacraft_engine::draw::data_graphic::sample(design).unwrap();
        let group = sample.first_foreground_page().unwrap().shapes.iter().next().unwrap().clone();
        let stated = user_of(&group, "DataFraction").and_then(|t| t.parse::<f64>().ok());
        assert!(stated.is_some_and(|v| near(v, share)), "{design}: {stated:?}");
    }
    assert!(diacraft_engine::draw::data_graphic::sample("nothing").is_err());
}

#[test]
fn a_second_design_takes_the_place_of_the_first_and_none_takes_it_off_leaving_the_data() {
    let mut s = blank_session();
    let id = host(&mut s, 3.0, 5.0);
    let host_before = shape(&s, id);
    let first = apply(&mut s, "estuary-gauge", json!({"ids": [id], "field": "Progress"}));
    let with_first = snapshot(&s);
    let second = apply(&mut s, "reef-beads", json!({"ids": [id]}));
    assert_ne!(first, second);
    assert!(shape_of(doc(&s), 1, first).is_none(), "the first went");
    assert_eq!(graphics(&mut s), [(second, id)], "one graphic for a shape");
    assert_eq!(shape(&s, id), host_before);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, with_first.document, "one undo brings the first back");
    run(&mut s, "edit.redo", json!({}));
    // Applying the same design again is a change (the old one is taken off and a new one made), and removing leaves the data.
    let steps = snapshot(&s).undo_steps;
    let said = run(&mut s, "data_graphic.remove", json!({"ids": [id]}));
    assert_eq!(said["changed"], true, "{said}");
    assert_eq!(said["removed"], json!([second]), "{said}");
    assert_eq!(snapshot(&s).undo_steps, steps + 1);
    assert!(graphics(&mut s).is_empty());
    assert_eq!(shape(&s, id), host_before, "the shape and its data are as they were");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(graphics(&mut s).len(), 1);
    // A graphic stands for its shape: removing by the graphic does the same, and removing nothing is no step.
    run(&mut s, "data_graphic.remove", json!({"ids": [second]}));
    assert!(graphics(&mut s).is_empty());
    let steps = snapshot(&s).undo_steps;
    let said = run(&mut s, "data_graphic.remove", json!({"ids": [id]}));
    assert_eq!(said["changed"], false, "{said}");
    assert_eq!(snapshot(&s).undo_steps, steps, "nothing removed is no step");
}

#[test]
fn several_shapes_take_a_design_each_with_their_own_value_in_one_step() {
    let mut s = blank_session();
    let ids: Vec<u32> = (0..3)
        .map(|k| {
            let id = host(&mut s, 2.0 + k as f64 * 2.0, 5.0);
            run(&mut s, "shapedata.set", json!({"id": id, "row": "Progress", "value": format!("{}", 25 * (k + 1))}));
            id
        })
        .collect();
    let steps = snapshot(&s).undo_steps;
    let said = run(&mut s, "data_graphic.apply", json!({"design": "tidal-orbit", "ids": ids, "field": "Progress"}));
    assert_eq!(snapshot(&s).undo_steps, steps + 1);
    assert_eq!((said["changed"].as_bool(), said["linked"].as_bool(), said["field"].as_str()), (Some(true), Some(true), Some("Progress")), "{said}");
    let made: Vec<(u32, u32)> = said["graphics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| (u32::try_from(g["graphic"].as_u64().unwrap()).unwrap(), u32::try_from(g["shape"].as_u64().unwrap()).unwrap()))
        .collect();
    assert_eq!(made.iter().map(|m| m.1).collect::<Vec<_>>(), ids);
    for (k, (g, _)) in made.iter().enumerate() {
        close(drawn_share(&s, "tidal-orbit", *g), 0.25 * (k as f64 + 1.0), "its own value");
    }
    // A repeated ID is one shape.
    run(&mut s, "data_graphic.remove", json!({"ids": ids}));
    let said = run(&mut s, "data_graphic.apply", json!({"design": "cove-signal", "ids": [ids[0], ids[0]]}));
    assert_eq!(said["graphics"].as_array().unwrap().len(), 1, "{said}");
    assert_eq!((said["linked"].as_bool(), said["field"].as_str()), (Some(false), None), "a sample design links nothing: {said}");
}

/// A refusal in words that leaves the document, the history and the journal as they were.
fn refused(s: &mut Session, command: &str, params: Json) -> String {
    let before = snapshot(s);
    let e = s.execute(command, &params).expect_err("the call is refused");
    assert_eq!(snapshot(s), before, "{command} {params}: a refusal changes nothing");
    match &e {
        diacraft_engine::EngineError::BadParams { msg, .. } | diacraft_engine::EngineError::Failed { msg, .. } => msg.clone(),
        other => panic!("expected a refusal in words, got {other:?}"),
    }
}

#[test]
fn a_call_that_cannot_be_done_for_every_shape_changes_nothing_and_says_why() {
    let mut s = blank_session();
    let good = host(&mut s, 3.0, 5.0);
    let bare = drop_shape(&mut s, "rectangle", 6.0, 5.0);
    run(&mut s, "data_graphic.apply", json!({"design": "reef-beads", "ids": [good]}));
    let cases: [(Json, &str); 22] = [
        (json!({"design": "no-such", "ids": [good]}), "design"),
        (json!({"ids": [good]}), "design"),
        (json!({"design": "reef-beads"}), "ids"),
        (json!({"design": "reef-beads", "ids": []}), "ids"),
        (json!({"design": "reef-beads", "ids": "1"}), "ids"),
        (json!({"design": "reef-beads", "ids": [-1]}), "ids"),
        (json!({"design": "reef-beads", "ids": [good, 999_999]}), "999999"),
        (json!({"design": "reef-beads", "ids": [good], "field": "Progress"}), "sample"),
        (json!({"design": "reef-beads", "ids": [good], "max": 10}), "sample"),
        (json!({"design": "estuary-gauge", "ids": [good]}), "field"),
        (json!({"design": "estuary-gauge", "ids": [good], "field": "Missing"}), "Missing"),
        (json!({"design": "estuary-gauge", "ids": [good, bare], "field": "Progress"}), "Progress"),
        (json!({"design": "estuary-gauge", "ids": [good], "field": "Owner"}), "number"),
        (json!({"design": "estuary-gauge", "ids": [good], "field": "Done"}), "number"),
        (json!({"design": "estuary-gauge", "ids": [good], "field": "Progress", "min": 5, "max": 5}), "maximum"),
        (json!({"design": "estuary-gauge", "ids": [good], "field": "Progress", "min": 10, "max": 5}), "maximum"),
        (json!({"design": "estuary-gauge", "ids": [good], "field": "Progress", "min": 0, "max": 4.0e-10}), "maximum"),
        (json!({"design": "estuary-gauge", "ids": [good], "field": "Progress", "min": "0"}), "min"),
        (json!({"design": "estuary-gauge", "ids": [good], "field": "Progress", "min": -1.0e308, "max": 1.0e308}), "maximum"),
        (json!({"design": "sail-tag", "ids": [good], "field": "Owner", "min": 1}), "min"),
        (json!({"design": "estuary-gauge", "ids": [good], "field": 4}), "field"),
        (json!({"design": "estuary-gauge", "ids": [good], "field": "Prop.Progress)+1"}), "Progress"),
    ];
    for (params, word) in cases {
        let words = refused(&mut s, "data_graphic.apply", params.clone());
        assert!(words.contains(word), "{params}: {words}");
    }
    assert!(refused(&mut s, "data_graphic.remove", json!({"ids": [999_999]})).contains("999999"));
    // The error of one shape leaves the graphic of another as it was.
    assert_eq!(graphics(&mut s).len(), 1);
    // The `Prop.` prefix is accepted, as `shapedata.set` accepts a row's name.
    let g = apply(&mut s, "estuary-gauge", json!({"ids": [good], "field": "Prop.Progress"}));
    close(drawn_share(&s, "estuary-gauge", g), 0.40, "with the prefix");
}

#[test]
fn the_number_of_shapes_one_call_takes_is_capped() {
    let mut s = blank_session();
    let many: Vec<u32> = (1..=300).collect();
    let words = refused(&mut s, "data_graphic.apply", json!({"design": "reef-beads", "ids": many}));
    assert!(words.contains("256"), "{words}");
    let words = refused(&mut s, "data_graphic.remove", json!({"ids": many}));
    assert!(words.contains("256"), "{words}");
}

#[test]
fn a_graphic_follows_its_shape_when_it_moves_and_when_it_grows_and_goes_when_it_is_deleted() {
    let mut s = blank_session();
    let id = host(&mut s, 3.0, 5.0);
    let g = apply(&mut s, "estuary-gauge", json!({"ids": [id], "field": "Progress"}));
    let gap = num(&s, id, "PinY") - num(&s, id, "Height") * 0.5 - (num(&s, g, "PinY") + num(&s, g, "Height") * 0.5);
    assert!(gap > 0.0);
    run(&mut s, "shape.move", json!({"ids": [id], "dx": 1.0, "dy": -0.5}));
    close(num(&s, g, "PinX"), num(&s, id, "PinX"), "moved");
    close(num(&s, id, "PinY") - num(&s, id, "Height") * 0.5 - (num(&s, g, "PinY") + num(&s, g, "Height") * 0.5), gap, "the same gap");
    run(&mut s, "shape.resize", json!({"id": id, "x": 2.0, "y": 3.0, "width": 3.0, "height": 2.0}));
    close(num(&s, id, "PinY") - num(&s, id, "Height") * 0.5 - (num(&s, g, "PinY") + num(&s, g, "Height") * 0.5), gap, "under the grown shape");
    close(num(&s, g, "PinX"), num(&s, id, "PinX"), "centred on it");
    let with = snapshot(&s);
    run(&mut s, "shape.delete", json!({"ids": [id]}));
    assert!(shape_of(doc(&s), 1, g).is_none(), "the graphic goes with its shape");
    assert!(graphics(&mut s).is_empty());
    check_session(&s).unwrap();
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, with.document, "one undo brings both back");
    // Deleting the graphic alone leaves the shape.
    run(&mut s, "shape.delete", json!({"ids": [g]}));
    assert!(shape_of(doc(&s), 1, id).is_some());
    assert!(graphics(&mut s).is_empty());
}

#[test]
fn a_graphic_whose_pin_y_does_not_read_its_shape_is_not_taken_for_a_follower() {
    let mut s = blank_session();
    let id = host(&mut s, 3.0, 5.0);
    let g = apply(&mut s, "estuary-gauge", json!({"ids": [id], "field": "Progress"}));
    // A hand-edited PinY no longer follows the shape, so only PinX would take the graphic along.
    let y = num(&s, g, "PinY");
    run(&mut s, "sheet.set_cell", json!({"id": g, "cell": "PinY", "formula": y.to_string()}));
    run(&mut s, "shape.move", json!({"ids": [id, g], "dx": 1.0, "dy": -0.5}));
    close(num(&s, g, "PinY"), y - 0.5, "the graphic is moved with the selection, not left behind");
}

#[test]
fn a_shape_inside_a_group_takes_a_graphic_that_follows_it_on_the_page() {
    let mut s = blank_session();
    let a = host(&mut s, 3.0, 5.0);
    let b = drop_shape(&mut s, "rectangle", 5.0, 5.0);
    let group = u32::try_from(run(&mut s, "shape.group", json!({"ids": [a, b]}))["id"].as_u64().unwrap()).unwrap();
    let g = apply(&mut s, "estuary-gauge", json!({"ids": [a], "field": "Progress"}));
    let top_level = doc(&s).page(1).unwrap().shapes.iter().any(|sh| sh.id == g);
    assert!(top_level, "the graphic stands on the page");
    let host_centre = 3.0;
    close(num(&s, g, "PinX"), host_centre, "under the member where it is drawn");
    run(&mut s, "shape.move", json!({"ids": [group], "dx": 2.0, "dy": 0.0}));
    close(num(&s, g, "PinX"), host_centre + 2.0, "and moves with the group");
    run(&mut s, "shape.delete", json!({"ids": [group]}));
    assert!(graphics(&mut s).is_empty(), "the member goes, and so does its graphic");
}

#[test]
fn a_graphic_pasted_on_another_page_without_its_shape_keeps_its_picture_and_follows_nothing() {
    let mut s = blank_session();
    let id = host(&mut s, 3.0, 5.0);
    let g = apply(&mut s, "estuary-gauge", json!({"ids": [id], "field": "Progress"}));
    let second = u32::try_from(run(&mut s, "page.add", json!({"name": "Second"}))["id"].as_u64().unwrap()).unwrap();
    run(&mut s, "edit.copy", json!({"ids": [g]}));
    let said = run(&mut s, "edit.paste", json!({"page": second}));
    let pasted = u32::try_from(said["ids"][0].as_u64().unwrap()).unwrap();
    let listed = run(&mut s, "data_graphic.list", json!({"page": second}));
    let graphic = &listed["graphics"][0];
    assert_eq!(
        (graphic["graphic"].as_u64(), graphic["shape"].as_u64(), graphic["linked"].as_bool()),
        (Some(u64::from(pasted)), None, Some(false)),
        "{listed}"
    );
    assert_eq!(graphic["share"].as_f64(), Some(0.4), "the picture it had: {listed}");
    // Nothing on the first page changes it.
    run(&mut s, "shapedata.set", json!({"id": id, "row": "Progress", "value": "90"}));
    assert_eq!(run(&mut s, "data_graphic.list", json!({"page": second}))["graphics"][0]["share"].as_f64(), Some(0.4));
    let words = refused(&mut s, "data_graphic.apply", json!({"design": "reef-beads", "ids": [pasted], "page": second}));
    assert!(words.contains("no shape"), "{words}");
    check_session(&s).unwrap();
}

#[test]
fn a_copy_of_a_shape_takes_a_copy_of_its_graphic_which_follows_the_copy() {
    let mut s = blank_session();
    let id = host(&mut s, 3.0, 5.0);
    let g = apply(&mut s, "estuary-gauge", json!({"ids": [id], "field": "Progress"}));
    let copy = {
        let said = run(&mut s, "shape.duplicate", json!({"ids": [id]}));
        said["ids"].as_array().unwrap().iter().map(|v| u32::try_from(v.as_u64().unwrap()).unwrap()).collect::<Vec<_>>()
    };
    assert_eq!(copy.len(), 2, "the shape and its graphic: {copy:?}");
    let all = graphics(&mut s);
    assert_eq!(all.len(), 2, "{all:?}");
    let (new_graphic, new_host) = *all.iter().find(|(graphic, _)| *graphic != g).unwrap();
    assert_ne!(new_host, id);
    run(&mut s, "shapedata.set", json!({"id": new_host, "row": "Progress", "value": "90"}));
    close(drawn_share(&s, "estuary-gauge", new_graphic), 0.9, "the copy follows the copy");
    close(drawn_share(&s, "estuary-gauge", g), 0.4, "the original follows the original");
    // Cut and paste takes the graphic with the shape.
    run(&mut s, "edit.cut", json!({"ids": [new_host]}));
    assert_eq!(graphics(&mut s), [(g, id)], "cut with its shape");
    run(&mut s, "edit.paste", json!({}));
    assert_eq!(graphics(&mut s).len(), 2, "pasted with its shape");
    check_session(&s).unwrap();
}

#[test]
fn the_graphics_of_a_drawing_come_back_from_a_diacraft_drawing_and_from_a_vsdx_one_and_still_follow() {
    for name in ["data.diacraft", "data.vsdx"] {
        let mut s = blank_session();
        let mut made: Vec<(String, u32, u32)> = Vec::new();
        for (k, design) in ["estuary-gauge", "ink-reservoir", "tidal-orbit", "harbor-dial", "sail-tag", "reef-beads", "kelp-spark"].iter().enumerate()
        {
            let id = host(&mut s, 2.0 + (k % 4) as f64 * 2.0, 8.0 - (k / 4) as f64 * 3.0);
            let g = apply_to(&mut s, design, id);
            made.push((design.to_string(), id, g));
        }
        let before: Vec<Vec<(String, [f64; 4])>> = made.iter().map(|(_, _, g)| picture(&s, *g)).collect();
        let dir = Dir::new();
        run(&mut s, "file.save_as", json!({ "path": dir.path(name) }));
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({ "path": dir.path(name) }));
        assert_eq!(graphics(&mut again).len(), made.len(), "{name}");
        for ((design, id, g), was) in made.iter().zip(&before) {
            assert_eq!(&picture(&again, *g), was, "{name} {design}: the same shapes");
            let members = parts(&again, *g);
            assert!(members.values().all(|m| m.foreign.is_none()), "{name} {design}: editable shapes");
            if BARS.contains(&design.as_str()) {
                close(drawn_share(&again, design, *g), 0.40, &format!("{name} {design}"));
                run(&mut again, "shapedata.set", json!({"id": id, "row": "Progress", "value": "85"}));
                close(drawn_share(&again, design, *g), 0.85, &format!("{name} {design} follows after the reopen"));
            } else if design == "sail-tag" {
                assert_eq!(shown_text(&part(&again, *g, "tag")), "Ann", "{name}");
                run(&mut again, "shapedata.set", json!({"id": id, "row": "Owner", "value": "Cy"}));
                assert_eq!(shown_text(&part(&again, *g, "tag")), "Cy", "{name} follows after the reopen");
            }
            // The graphic still moves with its shape.
            run(&mut again, "shape.move", json!({"ids": [id], "dx": 0.5, "dy": 0.0}));
            close(num(&again, *g, "PinX"), num(&again, *id, "PinX"), &format!("{name} {design} follows its shape"));
        }
    }
}

/// What a graphic draws: for each member, its part and the box it has on the page, in inches.
fn picture(s: &Session, graphic: u32) -> Vec<(String, [f64; 4])> {
    parts(s, graphic)
        .into_iter()
        .map(|(name, m)| {
            let round = |v: f64| (v * 1.0e6).round() / 1.0e6;
            (name, ["PinX", "PinY", "Width", "Height"].map(|c| round(num(s, m.id, c))))
        })
        .collect()
}

#[test]
fn the_graphics_of_a_drawing_come_back_from_an_odg_as_shapes_that_draw_the_same() {
    let mut s = blank_session();
    let mut made: Vec<(String, u32, u32)> = Vec::new();
    for (k, design) in ["estuary-gauge", "tidal-orbit", "harbor-dial", "sail-tag", "mica-meter"].iter().enumerate() {
        let id = host(&mut s, 2.0 + (k % 3) as f64 * 2.5, 8.0 - (k / 3) as f64 * 3.0);
        let g = apply_to(&mut s, design, id);
        made.push((design.to_string(), id, g));
    }
    let before: Vec<Vec<(String, [f64; 4])>> = made.iter().map(|(_, _, g)| picture(&s, *g)).collect();
    let dir = Dir::new();
    let said = run(&mut s, "file.save_as", json!({ "path": dir.path("data.odg") }));
    // A group's place and its members' places come back from an `.odg`, so the check names no formula lost.
    let lost = said["checked"]["classes"].as_array().is_some_and(|list| list.iter().any(|c| c["class"] == "formulas"));
    assert!(!lost, "the save names no formula lost: {said}");
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({ "path": dir.path("data.odg") }));
    assert_eq!(graphics(&mut again).len(), made.len());
    for ((design, id, g), was) in made.iter().zip(&before) {
        let now = picture(&again, *g);
        assert_eq!(now.len(), was.len(), "{design}: {now:?}");
        for (a, b) in now.iter().zip(was) {
            assert_eq!(a.0, b.0, "{design}");
            for (x, y) in a.1.iter().zip(b.1) {
                assert!((x - y).abs() < 0.001, "{design} {}: {a:?} and {b:?}", a.0);
            }
        }
        if BARS.contains(&design.as_str()) {
            close(drawn_share(&again, design, *g), 0.40, design);
            run(&mut again, "shapedata.set", json!({"id": id, "row": "Progress", "value": "85"}));
            close(drawn_share(&again, design, *g), 0.85, &format!("{design} follows after the reopen"));
        } else if design == "sail-tag" {
            assert_eq!(shown_text(&part(&again, *g, "tag")), "Ann");
        }
        // The group's place keeps its formula through an `.odg`, so the graphic follows its shape when it moves.
        let at = num(&again, *g, "PinX");
        run(&mut again, "shape.move", json!({"ids": [id], "dx": 0.5, "dy": 0.0}));
        close(num(&again, *g, "PinX"), at + 0.5, &format!("{design}: an .odg graphic follows a move"));
        close(num(&again, *g, "PinX"), num(&again, *id, "PinX"), &format!("{design}: and keeps its shape's place"));
    }
}

#[test]
fn the_list_says_what_each_graphic_follows_and_what_it_shows() {
    let mut s = blank_session();
    let id = host(&mut s, 3.0, 5.0);
    let other = host(&mut s, 6.0, 5.0);
    let g = apply(&mut s, "estuary-gauge", json!({"ids": [id], "field": "Progress", "min": 0, "max": 80}));
    let h = apply(&mut s, "pearl-steps", json!({"ids": [other]}));
    let said = run(&mut s, "data_graphic.list", json!({"page": 1}));
    let first = &said["graphics"][0];
    assert_eq!(
        (first["graphic"].as_u64(), first["shape"].as_u64(), first["design"].as_str(), first["linked"].as_bool(), first["field"].as_str()),
        (Some(u64::from(g)), Some(u64::from(id)), Some("estuary-gauge"), Some(true), Some("Progress")),
        "{said}"
    );
    assert_eq!((first["min"].as_f64(), first["max"].as_f64(), first["share"].as_f64()), (Some(0.0), Some(80.0), Some(0.5)), "{said}");
    let second = &said["graphics"][1];
    assert_eq!((second["graphic"].as_u64(), second["linked"].as_bool(), second["field"].as_str()), (Some(u64::from(h)), Some(false), None), "{said}");
    let one = run(&mut s, "data_graphic.list", json!({"id": other}));
    assert_eq!(one["graphics"].as_array().unwrap().len(), 1, "the graphic of one shape: {one}");
    assert_eq!(one["graphics"][0]["graphic"].as_u64(), Some(u64::from(h)));
}
