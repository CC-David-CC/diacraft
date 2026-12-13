//! Insert Legend, through `Session::execute` as the control channel, the CLI and MCP call the commands.
//! The entries of a legend are provisional until the reference's are read (census ask 4): the tests that name them say so.

use diacraft_doc::{CellAddr, Owner, Resolver, RowKey, Shape, SheetRef};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use super::{doc, shape, shown_text, value};
use crate::edit::drop_shape;
use crate::{blank_session, check_session, run, snapshot};

fn user_row(name: &str) -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(name), "Value")
}

/// The text of a `User` row of a shape, by inheritance: empty for a shape that has none.
fn user(s: &Session, id: u32, row: &str) -> String {
    value(s, 1, id, &user_row(row)).map(|v| v.text().to_owned()).unwrap_or_default()
}

/// The part of the legend a shape is (`User.msvDGLegendShapeType`), empty for a shape that is none.
fn role(s: &Session, id: u32) -> String {
    user(s, id, "msvDGLegendShapeType")
}

/// The words a part carries (`User.msvDGLegendText`).
fn label(s: &Session, id: u32) -> String {
    user(s, id, "msvDGLegendText")
}

/// The shapes of page 1 that are parts of a legend, in drawing order, with their roles.
fn parts(s: &Session) -> Vec<(u32, String)> {
    let Some(page) = doc(s).page(1) else { return Vec::new() };
    page.shapes.iter().map(|shape| shape.id).filter_map(|id| Some(id).zip(Some(role(s, id)).filter(|r| !r.is_empty()))).collect()
}

fn with_role(s: &Session, wanted: &str) -> Vec<u32> {
    parts(s).into_iter().filter(|(_, role)| role == wanted).map(|(id, _)| id).collect()
}

/// The formula of a shape's `Relationships` cell, empty when it has none.
fn relationships(s: &Session, id: u32) -> String {
    let d = doc(s);
    let Some(at) = d.find_shape(Owner::Page(1), id) else { return String::new() };
    Resolver::new(d)
        .resolve(&SheetRef::Shape(at), &CellAddr::direct("Relationships"))
        .and_then(|r| r.formula.cell.and_then(|c| c.formula.text().map(str::to_owned)))
        .unwrap_or_default()
}

/// The shapes a shape names under `code` of its `Relationships` (2: the members of a list, 5: the list it is in, 1: the members of a container, 4: the container it is in).
fn tied(s: &Session, id: u32, code: u32) -> Vec<u32> {
    let formula = relationships(s, id);
    formula
        .split("DEPENDSON(")
        .skip(1)
        .filter(|call| call.split(',').next().and_then(|c| c.trim().parse::<u32>().ok()) == Some(code))
        .flat_map(|call| call.split("Sheet.").skip(1).filter_map(|rest| rest.split('!').next()?.parse::<u32>().ok()).collect::<Vec<u32>>())
        .collect()
}

/// The box of a top-level shape on page 1 that is not turned: left, bottom, right, top.
fn boxed(s: &Session, id: u32) -> (f64, f64, f64, f64) {
    let at = |cell: &str| {
        value(s, 1, id, &CellAddr::direct(cell)).and_then(|v| v.number()).unwrap_or_else(|| panic!("shape {id} has no number in {cell}"))
    };
    let (x, y) = (at("PinX") - at("LocPinX"), at("PinY") - at("LocPinY"));
    (x, y, x + at("Width"), y + at("Height"))
}

#[track_caller]
fn close(got: f64, want: f64, what: &str) {
    assert!((got - want).abs() < 1.0e-6, "{what}: {got}, wanted {want}");
}

/// A rectangle with the fields Name (text) and Value (a number) that shows Name as Text and Value as a Data Bar: the page.
fn name_and_value(s: &mut Session) -> u32 {
    let id = drop_shape(s, "rectangle", 3.0, 5.0);
    run(
        s,
        "shapedata.define",
        json!({"id": id, "fields": [
            {"label": "Name", "name": "Name", "type": "string", "value": "Ann"},
            {"label": "Value", "name": "Value", "type": "number", "value": "40"}
        ]}),
    );
    run(s, "data_graphic.define", json!({"name": "Both", "items": [{"type": "text", "field": "{Name}"}, {"type": "data_bar", "field": "{Value}"}]}));
    run(s, "data_graphic.apply", json!({"graphic": "Both", "ids": [id]}));
    id
}

/// A rectangle with the fields Status (text) and Progress (a number) whose data graphic has one item of each type.
fn every_type(s: &mut Session) -> u32 {
    let id = drop_shape(s, "rectangle", 3.0, 5.0);
    run(
        s,
        "shapedata.define",
        json!({"id": id, "fields": [
            {"label": "Status", "name": "Status", "type": "string", "value": "On"},
            {"label": "Progress", "name": "Progress", "type": "number", "value": "40"}
        ]}),
    );
    run(
        s,
        "data_graphic.define",
        json!({"name": "Kinds", "items": [
            {"type": "icon_set", "style": "Colored shapes", "field": "{Progress}", "rules": [
                {"operator": "greater_than", "operands": ["50"]}, {"operator": "between", "operands": ["10", "50"]},
                {"operator": "not_used"}, {"operator": "not_used"}, {"operator": "not_used"}]},
            {"type": "text", "field": "{Status}"},
            {"type": "data_bar", "field": "{Progress}"},
            {"type": "color_by_value", "field": "{Status}", "assignments": [{"value": "On", "fill": "#00aa00"}, {"value": "Off", "fill": "#aa0000"}]}
        ]}),
    );
    run(s, "data_graphic.apply", json!({"graphic": "Kinds", "ids": [id]}));
    id
}

fn legend(s: &mut Session, direction: &str) -> Json {
    run(s, "data_graphic.legend", json!({"direction": direction}))
}

/// With two fields (Name as Text, Value as a Data Bar) Insert Legend, Horizontal, makes one outer list, two field containers and two inner lists in one undo step,
/// "Insert Legend"; the outer list holds the containers in order and each holds its inner list, the Name field's text gives one entry and the Data Bar none; selecting the outer list or either
/// container brings no Container Format tab.
#[test]
fn insert_legend_makes_one_outer_list_a_container_and_an_inner_list_for_each_field_in_one_undo_step() {
    let mut s = blank_session();
    name_and_value(&mut s);
    let steps = snapshot(&s).undo_steps;
    let said = legend(&mut s, "horizontal");
    check_session(&s).unwrap();
    assert_eq!(snapshot(&s).undo_steps, steps + 1, "one undo step");
    assert_eq!(snapshot(&s).next_undo.as_deref(), Some("Insert Legend"));
    let (outer, containers, lists) = (with_role(&s, "OuterList"), with_role(&s, "Container"), with_role(&s, "InnerList"));
    assert_eq!((outer.len(), containers.len(), lists.len()), (1, 2, 2), "{:?}", parts(&s));
    assert_eq!(said["legend"], json!(outer[0]));
    assert_eq!(said["direction"], "horizontal");
    // The outer list holds the containers in the order of the fields, and each container its own inner list.
    assert_eq!(tied(&s, outer[0], 2), containers);
    for container in &containers {
        assert_eq!(tied(&s, *container, 5), [outer[0]], "a container names the list it is in");
    }
    for (container, list) in containers.iter().zip(&lists) {
        assert_eq!(tied(&s, *container, 1), [*list]);
        assert_eq!(tied(&s, *list, 4), [*container]);
    }
    assert_eq!((label(&s, containers[0]).as_str(), label(&s, containers[1]).as_str()), ("Name", "Value"));
    // The outer list is titled Legend (census ask 4).
    assert_eq!(label(&s, outer[0]), "Legend");
    // The text item of Name gives one entry, and the data bar of Value a sample that reads 75, in the list of its field.
    assert_eq!(tied(&s, lists[0], 2).len(), 1);
    let sample = tied(&s, lists[1], 2);
    assert_eq!(sample.len(), 1);
    assert_eq!((role(&s, sample[0]).as_str(), label(&s, sample[0]).as_str()), ("DataBarItem", "75"));
    // No Container Format tab for any of them.
    for id in [outer[0], containers[0], containers[1]] {
        let held = user(&s, id, "msvSDContainerNoRibbon");
        assert!(held == "1" || held.eq_ignore_ascii_case("true"), "shape {id} holds msvSDContainerNoRibbon {held:?}");
    }
    let info = run(&mut s, "container.info", json!({"ids": [outer[0], containers[0], containers[1]]}));
    let listed: Vec<u32> = info["containers"].as_array().unwrap().iter().map(|c| u32::try_from(c["id"].as_u64().unwrap()).unwrap()).collect();
    assert!(containers.iter().all(|c| listed.contains(c)), "{info}");
    assert!(info["containers"].as_array().unwrap().iter().all(|c| c["format_tab"] == json!(false)), "{info}");
}

/// Provisional until census ask 4: a Color by Value swatch for each assignment labelled by its value, an icon for each rule that is not [Not Used] labelled by its
/// operator and operands, a text entry for a Text item and nothing for a Data Bar; the fields in the order they first appear.
#[test]
fn the_entries_are_swatches_icons_and_text_by_the_provisional_rule_and_a_data_bar_has_none() {
    let mut s = blank_session();
    every_type(&mut s);
    let said = legend(&mut s, "vertical");
    check_session(&s).unwrap();
    let fields = said["fields"].as_array().unwrap();
    let headings: Vec<&str> = fields.iter().map(|f| f["heading"].as_str().unwrap()).collect();
    assert_eq!(headings, ["Status", "Progress"], "a Color by Value item's field first, then the others in the order of the list");
    let entries = |n: usize| -> Vec<(String, String)> {
        fields[n]["entries"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| u32::try_from(e.as_u64().unwrap()).unwrap())
            .map(|id| (role(&s, id), label(&s, id)))
            .collect()
    };
    let words = |list: &[(&str, &str)]| -> Vec<(String, String)> { list.iter().map(|(a, b)| ((*a).to_owned(), (*b).to_owned())).collect() };
    assert_eq!(entries(0), words(&[("CBVItem", "On"), ("CBVItem", "Off"), ("TextItem", "Text callout")]));
    assert_eq!(entries(1), words(&[("IconItem", "greater than 50"), ("IconItem", "between 10 and 50"), ("DataBarItem", "75")]));
    // Every entry of the first field shows its label, and a swatch is the colour of its assignment.
    let status: Vec<u32> = fields[0]["entries"].as_array().unwrap().iter().map(|e| u32::try_from(e.as_u64().unwrap()).unwrap()).collect();
    for id in &status {
        let group = shape(&s, *id);
        let words = group.children.iter().next_back().unwrap_or_else(|| panic!("entry {id} has no member"));
        assert_eq!(shown_text(words), label(&s, *id), "entry {id} shows its label");
    }
    let swatch = |entry: u32| -> String {
        let first = shape(&s, entry).children.iter().next().map_or(0, |c| c.id);
        value(&s, 1, first, &CellAddr::direct("FillForegnd")).map(|v| v.text().to_ascii_lowercase()).unwrap_or_default()
    };
    assert_eq!((swatch(status[0]).as_str(), swatch(status[1]).as_str()), ("#00aa00", "#aa0000"));
    // The headings show the field names.
    for (n, container) in fields.iter().map(|f| u32::try_from(f["container"].as_u64().unwrap()).unwrap()).enumerate() {
        let group = shape(&s, container);
        let heading = group.children.iter().next_back().unwrap_or_else(|| panic!("container {container} has no member"));
        assert_eq!(shown_text(heading), headings[n], "container {container}");
    }
}

/// Census ask 4 (Insert Legend, Vertical): three items in this order, Color by Value on Status (Off, On), an icon set on Progress with one rule, "equals 21", and a Progress bar: the outer list is
/// titled "Legend", the fields come with the Color by Value item's field first, Status, and each entry holds its role and its words; the Data Bar has a sample that reads 75 in its field's container.
#[test]
fn the_census_setup_gives_status_then_progress_with_the_rule_and_a_sample_bar_that_reads_75() {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 3.0, 5.0);
    run(
        &mut s,
        "shapedata.define",
        json!({"id": id, "fields": [
            {"label": "Status", "name": "Status", "type": "string", "value": "On"},
            {"label": "Progress", "name": "Progress", "type": "number", "value": "21"}
        ]}),
    );
    run(
        &mut s,
        "data_graphic.define",
        json!({"name": "Census", "items": [
            {"type": "color_by_value", "field": "{Status}", "assignments": [{"value": "Off", "fill": "#cc0000"}, {"value": "On", "fill": "#ffbf00"}]},
            {"type": "icon_set", "style": "Flags", "field": "{Progress}", "rules": [
                {"operator": "equals", "operands": [21]}, {"operator": "not_used"}, {"operator": "not_used"}, {"operator": "not_used"}, {"operator": "not_used"}]},
            {"type": "data_bar", "field": "{Progress}"}
        ]}),
    );
    run(&mut s, "data_graphic.apply", json!({"graphic": "Census", "ids": [id]}));
    let steps = snapshot(&s).undo_steps;
    let said = legend(&mut s, "vertical");
    assert_eq!(snapshot(&s).undo_steps, steps + 1);
    assert_eq!(snapshot(&s).next_undo.as_deref(), Some("Insert Legend"));
    check_session(&s).unwrap();
    let outer = u32::try_from(said["legend"].as_u64().unwrap()).unwrap();
    assert_eq!((role(&s, outer).as_str(), label(&s, outer).as_str()), ("OuterList", "Legend"));
    let fields = said["fields"].as_array().unwrap();
    let headings: Vec<&str> = fields.iter().map(|f| f["heading"].as_str().unwrap()).collect();
    assert_eq!(headings, ["Status", "Progress"]);
    let entries = |n: usize| -> Vec<(String, String)> {
        fields[n]["entries"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| u32::try_from(e.as_u64().unwrap()).unwrap())
            .map(|id| (role(&s, id), label(&s, id)))
            .collect()
    };
    let words = |list: &[(&str, &str)]| -> Vec<(String, String)> { list.iter().map(|(a, b)| ((*a).to_owned(), (*b).to_owned())).collect() };
    assert_eq!(entries(0), words(&[("CBVItem", "Off"), ("CBVItem", "On")]));
    assert_eq!(entries(1), words(&[("IconItem", "equals 21"), ("DataBarItem", "75")]));
    // The fields stand top to bottom in that order, under the title.
    let boxed_of = |n: usize| boxed(&s, u32::try_from(fields[n]["container"].as_u64().unwrap()).unwrap());
    assert!(boxed_of(0).1 > boxed_of(1).1, "Status above Progress");
    assert!(boxed(&s, outer).3 > boxed_of(0).3, "the title band stands over the first container");
}

/// Horizontal lays the containers side by side and Vertical one under the next; each inner list is inside its container, and the entries lie one under the next inside it.
#[test]
fn horizontal_lays_the_containers_side_by_side_and_vertical_one_under_the_next() {
    for direction in ["horizontal", "vertical"] {
        let mut s = blank_session();
        let host = every_type(&mut s);
        let said = legend(&mut s, direction);
        check_session(&s).unwrap();
        let outer = boxed(&s, u32::try_from(said["legend"].as_u64().unwrap()).unwrap());
        let host_box = boxed(&s, host);
        assert!(outer.0 >= host_box.2, "{direction}: the legend stands to the right of the shape it shows");
        let fields = said["fields"].as_array().unwrap();
        let id = |field: &Json, key: &str| u32::try_from(field[key].as_u64().unwrap()).unwrap();
        let containers: Vec<(f64, f64, f64, f64)> = fields.iter().map(|f| boxed(&s, id(f, "container"))).collect();
        for pair in containers.windows(2) {
            match direction {
                "horizontal" => {
                    close(pair[1].0, pair[0].2, "the next container starts where the one before ends");
                    close(pair[1].3, pair[0].3, "one top");
                    close(pair[1].1, pair[0].1, "one foot");
                }
                _ => {
                    close(pair[1].3, pair[0].1, "the next container starts under the one before");
                    close(pair[1].0, pair[0].0, "one left edge");
                    close(pair[1].2, pair[0].2, "one right edge");
                }
            }
        }
        // The outer list is the box of the containers.
        let all = containers.iter().fold(containers[0], |a, b| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3)));
        for (got, want, what) in [(outer.0, all.0, "left"), (outer.1, all.1, "foot"), (outer.2, all.2, "right"), (outer.3 - 0.295, all.3, "top")] {
            close(got, want, &format!("{direction}: the outer list's {what}"));
        }
        // Each inner list is inside its container, under the heading, and its entries lie one under the next inside it.
        for (field, container) in fields.iter().zip(&containers) {
            let list = boxed(&s, id(field, "list"));
            assert!(
                list.0 > container.0 && list.2 < container.2 && list.1 > container.1 && list.3 < container.3,
                "{direction}: {list:?} in {container:?}"
            );
            let entries: Vec<(f64, f64, f64, f64)> =
                field["entries"].as_array().unwrap().iter().map(|e| boxed(&s, u32::try_from(e.as_u64().unwrap()).unwrap())).collect();
            for entry in &entries {
                assert!(
                    entry.0 >= list.0 - 1.0e-6 && entry.2 <= list.2 + 1.0e-6 && entry.1 >= list.1 - 1.0e-6 && entry.3 <= list.3 + 1.0e-6,
                    "{direction}: {entry:?} in {list:?}"
                );
            }
            for pair in entries.windows(2) {
                assert!(pair[1].3 <= pair[0].1 + 1.0e-6, "{direction}: one entry under the next");
            }
        }
        // The outer list says which way its members lie (0 left to right, 2 top to bottom).
        let direction_cell = user(&s, u32::try_from(said["legend"].as_u64().unwrap()).unwrap(), "msvSDListDirection");
        assert_eq!(direction_cell, if direction == "horizontal" { "0" } else { "2" });
    }
}

/// A legend inserted twice gives two legends, and the first stays as it was.
#[test]
fn a_second_insert_legend_gives_a_second_legend_and_leaves_the_first_unchanged() {
    let mut s = blank_session();
    every_type(&mut s);
    let first = legend(&mut s, "horizontal");
    let ids = |said: &Json| -> Vec<u32> {
        let mut all = vec![u32::try_from(said["legend"].as_u64().unwrap()).unwrap()];
        for f in said["fields"].as_array().unwrap() {
            all.push(u32::try_from(f["container"].as_u64().unwrap()).unwrap());
            all.push(u32::try_from(f["list"].as_u64().unwrap()).unwrap());
            all.extend(f["entries"].as_array().unwrap().iter().map(|e| u32::try_from(e.as_u64().unwrap()).unwrap()));
        }
        all
    };
    let kept: Vec<(u32, Shape)> = ids(&first).into_iter().map(|id| (id, shape(&s, id))).collect();
    let steps = snapshot(&s).undo_steps;
    let second = legend(&mut s, "vertical");
    check_session(&s).unwrap();
    assert_eq!(snapshot(&s).undo_steps, steps + 1);
    assert_ne!(first["legend"], second["legend"]);
    assert_eq!(with_role(&s, "OuterList").len(), 2);
    for (id, before) in &kept {
        assert!(&shape(&s, *id) == before, "shape {id} of the first legend changed");
    }
    // The second legend stands to the right of the first.
    let (a, b) =
        (boxed(&s, u32::try_from(first["legend"].as_u64().unwrap()).unwrap()), boxed(&s, u32::try_from(second["legend"].as_u64().unwrap()).unwrap()));
    assert!(b.0 >= a.2, "{a:?} {b:?}");
    // Undo takes the second legend away and leaves the first.
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(with_role(&s, "OuterList").len(), 1);
}

/// The legend is static. A later change of a value or of the definition leaves it as it is.
#[test]
fn the_legend_does_not_follow_later_changes() {
    let mut s = blank_session();
    let host = name_and_value(&mut s);
    let said = legend(&mut s, "horizontal");
    let held: Vec<(u32, Shape)> = parts(&s).into_iter().map(|(id, _)| (id, shape(&s, id))).collect();
    run(&mut s, "shapedata.set", json!({"id": host, "row": "Value", "value": "90"}));
    run(&mut s, "data_graphic.item", json!({"name": "Both", "item": {"type": "text", "field": "{Value}"}}));
    for (id, before) in &held {
        assert!(&shape(&s, *id) == before, "legend part {id} changed");
    }
    assert_eq!(said["fields"].as_array().unwrap().len(), 2);
    assert_eq!(with_role(&s, "Container").len(), 2, "no container for the new item: a new legend shows it");
}

/// A page that shows no data graphic is refused in words and nothing changes; so are a missing or a wrong direction.
#[test]
fn a_page_with_no_data_graphic_and_a_wrong_direction_are_refused_in_words() {
    let mut s = blank_session();
    drop_shape(&mut s, "rectangle", 3.0, 5.0);
    let before = snapshot(&s);
    let nothing = s.execute("data_graphic.legend", &json!({"direction": "horizontal"})).unwrap_err().to_string();
    assert!(nothing.contains("no data graphic"), "{nothing}");
    assert_eq!(snapshot(&s), before, "a refused call changes nothing");
    name_and_value(&mut s);
    let before = snapshot(&s);
    for params in [json!({}), json!({"direction": "sideways"}), json!({"direction": 3})] {
        let words = s.execute("data_graphic.legend", &params).unwrap_err().to_string();
        assert!(words.contains("direction"), "{params}: {words}");
    }
    assert_eq!(snapshot(&s), before);
}

/// The legend is shapes and cells, so a `.diacraft` keeps it: after a save and a reopening the parts, their words and what they hold are as they were.
#[test]
fn a_legend_comes_back_from_a_saved_drawing() {
    let dir = std::env::temp_dir().join(format!("diacraft-legend-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("legend.diacraft");
    let mut s = blank_session();
    every_type(&mut s);
    legend(&mut s, "vertical");
    let (outer, containers) = (with_role(&s, "OuterList"), with_role(&s, "Container"));
    run(&mut s, "file.save_as", json!({"path": path.to_str().unwrap()}));
    let mut again = Session::new();
    run(&mut again, "file.open", json!({"path": path.to_str().unwrap()}));
    assert_eq!(with_role(&again, "OuterList"), outer);
    assert_eq!(with_role(&again, "Container"), containers);
    assert_eq!(tied(&again, outer[0], 2), containers);
    assert_eq!(label(&again, containers[0]), "Status");
    let _ = std::fs::remove_dir_all(&dir);
}
