//! A data graphic definition applied to shapes,
//! through `Session::execute` as the control channel, the CLI and MCP call the commands.

use diacraft_doc::{Cell, CellAddr, Document, Lookup, RowKey, SectionKey, Shape, ShapeType};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use super::{doc, host, num, shape, shape_of, shown_text, txt, user_of, value};
use crate::clip_shapes::{fragment_of, paste_from};
use crate::edit::drop_shape;
use crate::{blank_session, check_session, run, snapshot};

/// The row a member of a data graphic says it is one by.
const ITEM_ROW: &str = "visDGCalloutItem";
/// The row a shape names its data graphic by.
const NAME_ROW: &str = "visDGDisplayFormat";
/// The room between a shape and an item outside it, in inches: the page's `msvDGCalloutGap`.
const GAP: f64 = 0.0625;

fn undo_steps(s: &Session) -> usize {
    snapshot(s).undo_steps
}

/// The members of shape `host` that draw its data graphic, in drawing order.
fn members(s: &Session, host: u32) -> Vec<Shape> {
    shape(s, host).children.iter().filter(|c| user_of(c, ITEM_ROW).is_some()).map(|c| (**c).clone()).collect()
}

/// Whether a member is the border: an instance of the Border rectangle master.
fn is_border(s: &Session, member: &Shape) -> bool {
    member.master.and_then(|id| doc(s).master(id)).is_some_and(|m| m.name_u.as_deref() == Some("Border rectangle"))
}

/// The members that draw an item (not the border), in the order of the list: the shape holds them the other way round.
fn items(s: &Session, host: u32) -> Vec<Shape> {
    members(s, host).into_iter().rev().filter(|m| !is_border(s, m)).collect()
}

fn only_member(s: &Session, host: u32) -> u32 {
    let all = members(s, host);
    assert_eq!(all.len(), 1, "one member of shape {host}");
    all[0].id
}

/// The box of a member in the frame of its host: left, bottom, right, top (neither is turned).
fn local_box(s: &Session, member: u32) -> (f64, f64, f64, f64) {
    let (x, y, w, h) = (num(s, member, "PinX"), num(s, member, "PinY"), num(s, member, "Width"), num(s, member, "Height"));
    (x - w * 0.5, y - h * 0.5, x + w * 0.5, y + h * 0.5)
}

/// The lower left corner of an upright shape on the page.
fn corner(s: &Session, id: u32) -> (f64, f64) {
    (num(s, id, "PinX") - num(s, id, "LocPinX"), num(s, id, "PinY") - num(s, id, "LocPinY"))
}

/// Where the middle of a member of an upright host is on the page.
fn centre_on_page(s: &Session, host: u32, member: u32) -> (f64, f64) {
    let (x, y) = corner(s, host);
    (x + num(s, member, "PinX"), y + num(s, member, "PinY"))
}

#[track_caller]
fn close(got: f64, want: f64, what: &str) {
    assert!((got - want).abs() < 1.0e-6, "{what}: {got}, wanted {want}");
}

fn bar_item(field: &str) -> Json {
    json!({"type": "data_bar", "style": "Estuary Gauge", "field": field})
}

fn tag_item(field: &str) -> Json {
    json!({"type": "text", "style": "Sail Tag", "field": field})
}

fn define(s: &mut Session, name: &str, items: Json) {
    run(s, "data_graphic.define", json!({"name": name, "items": items}));
}

fn give(s: &mut Session, name: &str, ids: &[u32]) -> Json {
    run(s, "data_graphic.apply", json!({"graphic": name, "ids": ids}))
}

/// The name of the data graphic each shape of page 1 has.
fn hosts_listed(s: &mut Session) -> Vec<(u32, String)> {
    run(s, "data_graphic.list", json!({"page": 1}))["shapes"]
        .as_array()
        .expect("`shapes` is a list")
        .iter()
        .map(|h| (u32::try_from(h["shape"].as_u64().unwrap()).unwrap(), h["definition"].as_str().unwrap().to_owned()))
        .collect()
}

fn definition_names(s: &mut Session) -> Vec<String> {
    run(s, "data_graphic.list", json!({}))["definitions"].as_array().unwrap().iter().map(|d| d["name"].as_str().unwrap().to_owned()).collect()
}

fn local_cell(s: &Session, id: u32, name: &str) -> Option<Cell> {
    match shape(s, id).sheet.lookup(&CellAddr::direct(name)) {
        Lookup::Found(c) => Some(c.clone()),
        _ => None,
    }
}

fn hidden_text(s: &Session, id: u32) -> bool {
    value(s, 1, id, &CellAddr::direct("HideText")).and_then(|v| v.number()) == Some(1.0)
}

fn fill_of(s: &Session, id: u32) -> String {
    txt(s, id, "FillForegnd")
}

fn text_colour(s: &Session, id: u32) -> Option<String> {
    value(s, 1, id, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Color")).map(|v| v.text().to_ascii_lowercase())
}

fn set_field(s: &mut Session, id: u32, row: &str, v: &str) {
    run(s, "shapedata.set", json!({"id": id, "row": row, "value": v}));
}

fn connects_to(s: &Session, id: u32) -> usize {
    doc(s).page(1).unwrap().connects.iter().filter(|c| c.to_sheet == id).count()
}

/// A host of 1 by 1 inch whose middle is at (4, 4).
fn square_host(s: &mut Session) -> u32 {
    let id = host(s, 4.0, 4.0);
    run(s, "shape.resize", json!({"id": id, "x": 3.5, "y": 3.5, "width": 1.0, "height": 1.0}));
    id
}

// ----: the structure ------------------------------------------------------------------------------------------------------

#[test]
fn applying_to_a_rectangle_makes_it_a_group_with_one_member_and_keeps_its_id_geometry_text_and_glue() {
    let mut s = blank_session();
    let a = host(&mut s, 2.0, 4.0);
    let b = drop_shape(&mut s, "rectangle", 6.0, 4.0);
    run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}}));
    run(&mut s, "shape.set_text", json!({"id": a, "text": "Pump"}));
    define(&mut s, "Gauge", json!([bar_item("{Progress}")]));
    let before = shape(&s, a);
    let frame = |s: &Session| ["PinX", "PinY", "Width", "Height"].map(|c| num(s, a, c));
    let was_frame = frame(&s);
    let glued = connects_to(&s, a);
    let steps = undo_steps(&s);

    let said = give(&mut s, "Gauge", &[a]);
    assert_eq!(said["changed"], true, "{said}");
    assert_eq!(said["shapes"], json!([a]), "{said}");
    assert_eq!(undo_steps(&s), steps + 1, "one undo step");

    let now = shape(&s, a);
    assert_eq!(now.kind, ShapeType::Group, "the shape is a group");
    assert_eq!(now.children.len(), 1, "one member for the one drawn item");
    assert_eq!(members(&s, a).len(), 1);
    assert_eq!(frame(&s), was_frame, "the group keeps the shape's frame");
    assert_eq!(connects_to(&s, a), glued, "the connector stays glued to it");
    assert_eq!(shown_text(&now), "Pump", "and keeps its text");
    let geometry = |sh: &Shape| sh.sheet.sections.iter().filter(|x| x.name.as_str() == "Geometry").count();
    assert_eq!(geometry(&now), geometry(&before), "and its own geometry");
    assert_eq!(user_of(&now, NAME_ROW).as_deref(), Some("254"), "the shape names its data graphic");
    assert_eq!(hosts_listed(&mut s), [(a, "Gauge".to_owned())]);
    check_session(&s).unwrap();

    run(&mut s, "edit.undo", json!({}));
    assert_eq!(shape(&s, a).kind, ShapeType::Shape);
    assert!(shape(&s, a).children.is_empty());
    assert!(hosts_listed(&mut s).is_empty());
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(members(&s, a).len(), 1);
    check_session(&s).unwrap();
}

#[test]
fn the_host_keeps_its_frame_when_a_member_is_changed() {
    let mut s = blank_session();
    let a = square_host(&mut s);
    define(&mut s, "Gauge", json!([bar_item("{Progress}")]));
    give(&mut s, "Gauge", &[a]);
    let member = only_member(&s, a);
    let frame = ["PinX", "PinY", "Width", "Height"].map(|c| num(&s, a, c));
    run(&mut s, "sheet.set_cell", json!({"id": member, "cell": "Width", "formula": "3 in"}));
    assert_eq!(["PinX", "PinY", "Width", "Height"].map(|c| num(&s, a, c)), frame, "an item does not stretch the shape");
}

#[test]
fn a_data_bar_member_reads_the_shapes_field_and_follows_it() {
    let mut s = blank_session();
    let a = host(&mut s, 3.0, 5.0);
    define(&mut s, "Gauge", json!([bar_item("{Progress}")]));
    give(&mut s, "Gauge", &[a]);
    let member = only_member(&s, a);
    let share =
        |s: &Session| value(s, 1, member, &CellAddr::in_row("User", None, RowKey::name("DataFraction"), "Value")).and_then(|v| v.number()).unwrap();
    close(share(&s), 0.4, "40 of 0 to 100");
    set_field(&mut s, a, "Progress", "90");
    close(share(&s), 0.9, "the bar follows the field");
}

#[test]
fn a_text_item_shows_the_fields_text_and_follows_it() {
    let mut s = blank_session();
    let a = host(&mut s, 3.0, 5.0);
    define(&mut s, "Name", json!([tag_item("{Owner}")]));
    give(&mut s, "Name", &[a]);
    let shown = |s: &Session| -> String { items(s, a)[0].children.iter().map(|c| shown_text(c)).collect::<Vec<_>>().concat() };
    assert_eq!(shown(&s), "Ann");
    set_field(&mut s, a, "Owner", "Bo");
    assert_eq!(shown(&s), "Bo");
    check_session(&s).unwrap();
}

#[test]
fn an_item_reads_a_shapesheet_expression_in_the_shapes_own_sheet() {
    let mut s = blank_session();
    let a = square_host(&mut s);
    define(&mut s, "Wide", json!([{"type": "data_bar", "style": "Estuary Gauge", "field": "Width/1 in*10", "details": {"Maximum Value": "20"}}]));
    give(&mut s, "Wide", &[a]);
    let member = only_member(&s, a);
    let share =
        |s: &Session| value(s, 1, member, &CellAddr::in_row("User", None, RowKey::name("DataFraction"), "Value")).and_then(|v| v.number()).unwrap();
    close(share(&s), 0.5, "a width of 1 inch is 10 of 0 to 20");
    run(&mut s, "shape.resize", json!({"id": a, "x": 3.5, "y": 3.5, "width": 2.0, "height": 1.0}));
    close(share(&s), 1.0, "the expression is of the shape's own cells");
}

#[test]
fn an_item_whose_field_a_shape_lacks_draws_nothing_on_it_and_the_shape_keeps_the_definition() {
    let mut s = blank_session();
    let bare = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    define(
        &mut s,
        "Gauge",
        json!([bar_item("{Progress}"), {"type": "color_by_value", "field": "{Progress}", "assignments": [{"value": "40", "fill": "#ff0000"}]}]),
    );
    let fill_before = local_cell(&s, bare, "FillForegnd");
    give(&mut s, "Gauge", &[bare]);
    assert_eq!(shape(&s, bare).kind, ShapeType::Shape, "nothing to draw makes no group");
    assert_eq!(local_cell(&s, bare, "FillForegnd"), fill_before, "its colours stay");
    assert_eq!(hosts_listed(&mut s), [(bare, "Gauge".to_owned())]);
    check_session(&s).unwrap();
}

// ----: places ------------------------------------------------------------------------------------------------------

#[test]
fn the_fourteen_places_of_an_item_are_those_of_the_vector() {
    let mut s = blank_session();
    let a = square_host(&mut s);
    let place = |horizontal: u64, vertical: u64| json!([{"type": "data_bar", "style": "Estuary Gauge", "field": "{Progress}", "use_default_position": false, "horizontal": horizontal, "vertical": vertical}]);
    define(&mut s, "Place", place(3, 3));
    give(&mut s, "Place", &[a]);
    // The item's box is 0.5 by 0.25 inch: its place is a formula of its own size and of the shape's.
    let boxed = |s: &mut Session| -> (f64, f64) {
        let member = only_member(s, a);
        run(s, "sheet.set_cell", json!({"id": member, "cell": "Width", "formula": "0.5 in"}));
        run(s, "sheet.set_cell", json!({"id": member, "cell": "Height", "formula": "0.25 in"}));
        centre_on_page(s, a, member)
    };
    // The page's gap of 0.0625 in stands between the shape and an item at the four outside places.
    let across = [3.25 - GAP, 3.5, 3.75, 4.0, 4.25, 4.5, 4.75 + GAP];
    for (horizontal, want) in across.iter().enumerate() {
        define(&mut s, "Place", place(horizontal as u64, 3));
        let (x, y) = boxed(&mut s);
        close(x, *want, &format!("horizontal {horizontal}"));
        close(y, 4.0, "middle");
    }
    let up = [3.375 - GAP, 3.5, 3.625, 4.0, 4.375, 4.5, 4.625 + GAP];
    for (vertical, want) in up.iter().enumerate() {
        define(&mut s, "Place", place(3, vertical as u64));
        let (x, y) = boxed(&mut s);
        close(x, 4.0, "centre");
        close(y, *want, &format!("vertical {vertical}"));
    }
}

#[test]
fn a_new_item_stands_far_right_and_middle_and_the_default_moves_the_items_that_use_it() {
    let mut s = blank_session();
    let a = square_host(&mut s);
    // A Right, Top item with the box clear, and a new one.
    define(
        &mut s,
        "Two",
        json!([bar_item("{Progress}"), {"type": "data_bar", "style": "Estuary Gauge", "field": "{Load}", "use_default_position": false, "horizontal": "right", "vertical": "top"}]),
    );
    give(&mut s, "Two", &[a]);
    let at = |s: &Session, k: usize| local_box(s, items(s, a)[k].id);
    // The first stands with its left edge the page's gap from the shape's right edge, centred.
    close(at(&s, 0).0, 1.0 + GAP, "far right");
    close((at(&s, 0).1 + at(&s, 0).3) * 0.5, 0.5, "middle");
    close(at(&s, 1).2, 1.0, "right");
    close(at(&s, 1).3, 1.0, "top");

    // The box ticked: it takes the default (Far Right, Middle) beside the first.
    run(&mut s, "data_graphic.item", json!({"name": "Two", "index": 2, "item": bar_item("{Load}")}));
    close(at(&s, 1).0, 1.0 + GAP, "far right now");
    close((at(&s, 0).3 + at(&s, 1).1) * 0.5, 0.5, "the two stack about the middle");

    // A default moved moves every item that uses it.
    run(&mut s, "data_graphic.edit", json!({"name": "Two", "default_position": {"horizontal": "far_left"}}));
    close(at(&s, 0).2, -GAP, "far left");
    close(at(&s, 1).2, -GAP, "far left");
    check_session(&s).unwrap();
}

#[test]
fn items_at_one_place_stack_in_their_order_without_overlap() {
    let mut s = blank_session();
    let a = square_host(&mut s);
    define(&mut s, "Stack", json!([bar_item("{Progress}"), bar_item("{Load}"), tag_item("{Owner}")]));
    give(&mut s, "Stack", &[a]);
    let boxes: Vec<_> = items(&s, a).iter().map(|m| local_box(&s, m.id)).collect();
    assert_eq!(boxes.len(), 3);
    for pair in boxes.windows(2) {
        close(pair[0].1, pair[1].3, "each stands right under the one before it");
    }
    close((boxes[0].3 + boxes[2].1) * 0.5, 0.5, "the stack is centred on the middle");
    for b in &boxes {
        close(b.0, 1.0 + GAP, "each a gap from the right edge");
    }
}

#[test]
fn the_members_follow_the_shape_when_it_moves_and_is_sized() {
    let mut s = blank_session();
    let a = square_host(&mut s);
    define(&mut s, "Gauge", json!([bar_item("{Progress}")]));
    give(&mut s, "Gauge", &[a]);
    let member = only_member(&s, a);
    let size = (num(&s, member, "Width"), num(&s, member, "Height"));
    let first = centre_on_page(&s, a, member);
    run(&mut s, "shape.move", json!({"ids": [a], "dx": 1.0, "dy": -0.5}));
    let moved = centre_on_page(&s, a, member);
    close(moved.0 - first.0, 1.0, "across");
    close(moved.1 - first.1, -0.5, "down");
    run(&mut s, "shape.resize", json!({"id": a, "x": 4.5, "y": 3.0, "width": 3.0, "height": 2.0}));
    let (left, bottom, _, top) = local_box(&s, member);
    close(left, 3.0 + GAP, "the left edge a gap from the new right edge");
    close((bottom + top) * 0.5, 1.0, "the new middle");
    close(num(&s, member, "Width"), size.0, "an item keeps its size");
    close(num(&s, member, "Height"), size.1, "an item keeps its size");
    check_session(&s).unwrap();
}

#[test]
fn a_member_moved_by_hand_keeps_its_place_when_the_definition_changes() {
    let mut s = blank_session();
    let a = square_host(&mut s);
    define(&mut s, "Gauge", json!([bar_item("{Progress}"), bar_item("{Load}")]));
    give(&mut s, "Gauge", &[a]);
    let first = items(&s, a)[0].id;
    run(&mut s, "shape.move", json!({"ids": [first], "dx": 0.5, "dy": 0.75}));
    let held = (num(&s, first, "PinX"), num(&s, first, "PinY"));
    run(&mut s, "data_graphic.edit", json!({"name": "Gauge", "default_position": {"horizontal": "far_left"}}));
    let now = items(&s, a);
    close(num(&s, now[0].id, "PinX"), held.0, "the hand's place wins: across");
    close(num(&s, now[0].id, "PinY"), held.1, "the hand's place wins: up");
    close(local_box(&s, now[1].id).2, -GAP, "the other follows the new default");
}

#[test]
fn show_border_draws_one_border_round_the_items_at_the_default_position() {
    let mut s = blank_session();
    let a = square_host(&mut s);
    run(
        &mut s,
        "data_graphic.define",
        json!({"name": "Boxed", "show_border": true, "items": [bar_item("{Progress}"), bar_item("{Load}"),
            {"type": "data_bar", "style": "Estuary Gauge", "field": "{Score}", "use_default_position": false, "horizontal": "center", "vertical": "above"}]}),
    );
    give(&mut s, "Boxed", &[a]);
    let all = members(&s, a);
    assert_eq!(all.len(), 4, "three items and one border");
    let border: Vec<_> = all.iter().filter(|m| is_border(&s, m)).collect();
    assert_eq!(border.len(), 1);
    let b = local_box(&s, border[0].id);
    for item in &items(&s, a)[..2] {
        let i = local_box(&s, item.id);
        assert!(b.0 <= i.0 && b.1 <= i.1 && b.2 >= i.2 && b.3 >= i.3, "the border holds {i:?}: {b:?}");
    }
    let above = local_box(&s, items(&s, a)[2].id);
    assert!(above.1 > b.3 - 1.0e-9, "an item of another place is outside it");
    assert!(num(&s, border[0].id, "FillPattern") == 0.0, "a border fills nothing");
    assert!(num(&s, border[0].id, "LinePattern") != 0.0);

    run(&mut s, "data_graphic.edit", json!({"name": "Boxed", "show_border": false}));
    assert_eq!(members(&s, a).len(), 3);
}

// ----: Color by Value ----------------------------------------------------------------------------------------------

const RED: &str = "#ff0000";
const ORANGE: &str = "#ffa500";
const YELLOW: &str = "#ffff00";
const GREEN: &str = "#00ff00";
const WHITE: &str = "#ffffff";

fn heat(s: &mut Session) {
    define(
        s,
        "Heat",
        json!([{"type": "color_by_value", "field": "{Progress}", "coloring_method": "range", "assignments": [
            {"from": 75, "to": 100, "fill": RED},
            {"from": 50, "to": 75, "fill": ORANGE},
            {"from": 25, "to": 50, "fill": YELLOW},
            {"from": 0, "to": 25, "fill": GREEN, "text_color": WHITE}
        ]}]),
    );
}

#[test]
fn color_by_value_fills_each_shape_by_its_range_and_no_data_graphic_gives_the_old_colours_back() {
    let mut s = blank_session();
    let shapes: Vec<u32> = ["21", "42", "63", "75", "120"]
        .iter()
        .enumerate()
        .map(|(n, v)| {
            let id = host(&mut s, 1.0 + 2.0 * n as f64, 3.0);
            set_field(&mut s, id, "Progress", v);
            id
        })
        .collect();
    run(&mut s, "shape.format", json!({"ids": shapes, "fill": "#123456"}));
    let before: Vec<_> =
        shapes.iter().map(|id| (local_cell(&s, *id, "FillForegnd"), local_cell(&s, *id, "FillPattern"), text_colour(&s, *id))).collect();
    heat(&mut s);
    let steps = undo_steps(&s);
    give(&mut s, "Heat", &shapes);
    assert_eq!(undo_steps(&s), steps + 1, "one undo step");
    let fills: Vec<String> = shapes.iter().map(|id| fill_of(&s, *id)).collect();
    // 75 is the end of two ranges: the first row of the table wins.
    assert_eq!(fills, [GREEN, YELLOW, ORANGE, RED, "#123456"], "21, 42, 63, 75, 120");
    assert_eq!(text_colour(&s, shapes[0]).as_deref(), Some(WHITE), "the text colour of the assignment that has one");
    // A shape that meets no assignment with a text colour keeps its own: the cell holds a formula whose last else is the colour it had, which a cell with no value of its own gives as black.
    assert_ne!(text_colour(&s, shapes[1]).as_deref(), Some(WHITE), "else the shape's own, not the assignment's");
    for id in &shapes {
        assert_eq!(shape(&s, *id).kind, ShapeType::Shape, "colouring draws nothing");
    }
    check_session(&s).unwrap();

    run(&mut s, "data_graphic.remove", json!({"ids": shapes}));
    for (id, was) in shapes.iter().zip(&before) {
        assert_eq!(local_cell(&s, *id, "FillForegnd"), was.0, "shape {id}: the old fill");
        assert_eq!(local_cell(&s, *id, "FillPattern"), was.1, "shape {id}: the old pattern");
        assert_eq!(text_colour(&s, *id), was.2, "shape {id}: the old text colour");
        assert_eq!(user_of(&shape(&s, *id), NAME_ROW), None);
    }
    check_session(&s).unwrap();
}

#[test]
fn a_change_of_the_value_recolours_the_shape_in_the_same_undo_step() {
    let mut s = blank_session();
    let a = host(&mut s, 3.0, 5.0);
    set_field(&mut s, a, "Progress", "21");
    heat(&mut s);
    // The fill the shape has: colour index 1, which Color by Value keeps as the white it is, written as an RGB colour.
    assert_eq!(fill_of(&s, a), "1");
    let plain = "#ffffff";
    give(&mut s, "Heat", &[a]);
    assert_eq!(fill_of(&s, a), GREEN);
    let steps = undo_steps(&s);
    set_field(&mut s, a, "Progress", "80");
    assert_eq!(undo_steps(&s), steps + 1);
    assert_eq!(fill_of(&s, a), RED);
    // A value that meets no range gives the shape the fill it had.
    set_field(&mut s, a, "Progress", "900");
    assert_eq!(fill_of(&s, a), plain);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(fill_of(&s, a), RED);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(fill_of(&s, a), GREEN);
    check_session(&s).unwrap();
}

#[test]
fn color_by_value_of_unique_values_matches_the_value_and_a_reversed_range_meets_nothing() {
    let mut s = blank_session();
    let a = host(&mut s, 3.0, 5.0);
    let b = host(&mut s, 6.0, 5.0);
    set_field(&mut s, b, "Owner", "Bo");
    define(
        &mut s,
        "Who",
        json!([{"type": "color_by_value", "field": "{Owner}", "assignments": [{"value": "Ann", "fill": RED}, {"value": "Bo", "fill": GREEN}]}]),
    );
    give(&mut s, "Who", &[a, b]);
    assert_eq!((fill_of(&s, a), fill_of(&s, b)), (RED.to_owned(), GREEN.to_owned()));
    // A truth compared with is written TRUE.
    define(&mut s, "Who", json!([{"type": "color_by_value", "field": "{Done}", "assignments": [{"value": true, "fill": ORANGE}]}]));
    assert_eq!(fill_of(&s, a), ORANGE);

    let c = host(&mut s, 9.0, 5.0);
    assert_eq!(fill_of(&s, c), "1");
    let plain = "#ffffff";
    define(
        &mut s,
        "Back",
        json!([{"type": "color_by_value", "field": "{Progress}", "coloring_method": "range", "assignments": [{"from": 101, "to": 100, "fill": RED}]}]),
    );
    give(&mut s, "Back", &[c]);
    set_field(&mut s, c, "Progress", "100");
    assert_eq!(fill_of(&s, c), plain, "101 to 100 holds no value");
}

#[test]
fn a_theme_colour_assignment_is_written_as_the_themes_formula() {
    let mut s = blank_session();
    let a = host(&mut s, 3.0, 5.0);
    define(&mut s, "Themed", json!([{"type": "color_by_value", "field": "{Progress}", "assignments": [{"value": "40", "fill": "theme:accent2"}]}]));
    give(&mut s, "Themed", &[a]);
    // The colour of the assignment the value meets is the row `visDGCBVFill`'s, which the fill follows.
    let formula = match shape(&s, a).sheet.lookup(&CellAddr::in_row("User", None, RowKey::name("visDGCBVFill"), "Value")) {
        Lookup::Found(c) => c.formula.text().map(str::to_owned).unwrap_or_default(),
        _ => String::new(),
    };
    assert!(formula.contains("THEMEVAL"), "a theme colour follows the theme: {formula}");
}

#[test]
fn hides_text_hides_the_shapes_text_and_removing_shows_it_again() {
    let mut s = blank_session();
    let a = host(&mut s, 3.0, 5.0);
    run(&mut s, "data_graphic.define", json!({"name": "Quiet", "hides_text": true, "items": [bar_item("{Progress}")]}));
    give(&mut s, "Quiet", &[a]);
    assert!(hidden_text(&s, a));
    assert!(
        !members(&s, a)[0].sheet.cell("HideText").is_some_and(|c| c.value.as_ref().and_then(|v| v.number()) == Some(1.0)),
        "the item's own text stays"
    );
    run(&mut s, "data_graphic.remove", json!({"ids": [a]}));
    assert!(!hidden_text(&s, a));
}

// ----: apply, edit, remove ----------------------------------------------------------------------------------------------

#[test]
fn apply_with_nothing_selected_reaches_every_shape_that_holds_the_field_and_no_other() {
    let mut s = blank_session();
    let a = host(&mut s, 2.0, 5.0);
    let b = host(&mut s, 6.0, 5.0);
    let bare = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    let other = drop_shape(&mut s, "rectangle", 6.0, 2.0);
    run(&mut s, "shapedata.define", json!({"id": other, "fields": [{"label": "Colour", "type": "string", "value": "red"}]}));
    define(&mut s, "Gauge", json!([bar_item("{Progress}")]));
    let steps = undo_steps(&s);
    let said = run(&mut s, "data_graphic.apply", json!({"graphic": "Gauge"}));
    assert_eq!(said["shapes"], json!([a, b]), "{said}");
    assert_eq!(undo_steps(&s), steps + 1, "one undo step");
    assert_eq!(hosts_listed(&mut s), [(a, "Gauge".to_owned()), (b, "Gauge".to_owned())]);
    for id in [bare, other] {
        assert!(shape(&s, id).children.is_empty());
    }
    check_session(&s).unwrap();
}

#[test]
fn apply_with_nothing_selected_passes_over_a_shape_on_a_locked_layer() {
    let mut s = blank_session();
    let a = host(&mut s, 2.0, 5.0);
    let frozen = host(&mut s, 6.0, 5.0);
    run(&mut s, "layer.add", json!({"name": "Frozen"}));
    run(&mut s, "layer.assign", json!({"ids": [frozen], "layers": ["Frozen"]}));
    // A locked layer takes no new shapes, so it is locked last.
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    define(&mut s, "Gauge", json!([bar_item("{Progress}")]));
    let was = shape(&s, frozen);
    let said = run(&mut s, "data_graphic.apply", json!({"graphic": "Gauge"}));
    assert_eq!(said["shapes"], json!([a]), "{said}");
    assert_eq!(shape(&s, frozen), was, "the shape on the locked layer is left without a graphic");
    assert_eq!(hosts_listed(&mut s), [(a, "Gauge".to_owned())]);
    // Named, it is refused as any edit of it is.
    let e = s.execute("data_graphic.apply", &json!({"graphic": "Gauge", "ids": [frozen]})).expect_err("a locked shape named").to_string();
    assert!(e.contains("locked"), "{e}");
    check_session(&s).unwrap();
}

#[test]
fn apply_with_nothing_selected_and_no_shape_with_the_field_changes_nothing() {
    let mut s = blank_session();
    drop_shape(&mut s, "rectangle", 2.0, 2.0);
    define(&mut s, "Gauge", json!([bar_item("{Progress}")]));
    let steps = undo_steps(&s);
    let said = run(&mut s, "data_graphic.apply", json!({"graphic": "Gauge"}));
    assert_eq!((said["changed"].clone(), said["shapes"].clone()), (json!(false), json!([])), "{said}");
    assert_eq!(undo_steps(&s), steps);
}

#[test]
fn apply_refuses_a_definition_the_drawing_lacks_and_both_or_neither_of_design_and_graphic() {
    let mut s = blank_session();
    let a = host(&mut s, 3.0, 5.0);
    define(&mut s, "Gauge", json!([bar_item("{Progress}")]));
    let before = snapshot(&s);
    for (params, words) in [
        (json!({"graphic": "Nothing", "ids": [a]}), "no data graphic called"),
        (json!({"ids": [a]}), "`design` or `graphic`"),
        (json!({"graphic": "Gauge", "design": "reef-beads", "ids": [a]}), "`design` or `graphic`"),
        (json!({"graphic": "Gauge", "ids": [a], "field": "Progress"}), "`field`"),
        (json!({"graphic": "Gauge", "ids": [999]}), "no shape 999"),
    ] {
        let e = s.execute("data_graphic.apply", &params).expect_err(&format!("{params} is refused")).to_string();
        assert!(e.contains(words), "{params}: {e}");
        assert_eq!(snapshot(&s), before, "{params}: a refusal changes nothing");
    }
}

#[test]
fn a_graphic_replaces_the_data_graphic_a_shape_had() {
    let mut s = blank_session();
    let a = host(&mut s, 3.0, 5.0);
    define(&mut s, "Gauge", json!([bar_item("{Progress}")]));
    define(&mut s, "Other", json!([bar_item("{Load}"), bar_item("{Progress}")]));
    run(&mut s, "data_graphic.apply", json!({"design": "reef-beads", "ids": [a]}));
    give(&mut s, "Gauge", &[a]);
    assert!(run(&mut s, "data_graphic.list", json!({}))["graphics"].as_array().unwrap().is_empty(), "the old design graphic went");
    assert_eq!(members(&s, a).len(), 1);
    give(&mut s, "Other", &[a]);
    assert_eq!(members(&s, a).len(), 2);
    assert_eq!(hosts_listed(&mut s), [(a, "Other".to_owned())]);
    // A member named stands for its shape.
    let member = members(&s, a)[0].id;
    give(&mut s, "Gauge", &[member]);
    assert_eq!(hosts_listed(&mut s), [(a, "Gauge".to_owned())]);
    // And a design replaces a definition.
    run(&mut s, "data_graphic.apply", json!({"design": "reef-beads", "ids": [a]}));
    assert!(members(&s, a).is_empty());
    assert!(hosts_listed(&mut s).is_empty());
    assert_eq!(run(&mut s, "data_graphic.list", json!({}))["graphics"].as_array().unwrap().len(), 1);
    check_session(&s).unwrap();
}

#[test]
fn remove_takes_the_members_off_and_leaves_the_shape_a_group_with_its_glue() {
    let mut s = blank_session();
    let a = host(&mut s, 2.0, 4.0);
    let b = drop_shape(&mut s, "rectangle", 6.0, 4.0);
    run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}}));
    define(&mut s, "Gauge", json!([bar_item("{Progress}"), tag_item("{Owner}")]));
    give(&mut s, "Gauge", &[a]);
    let glued = connects_to(&s, a);
    let member = members(&s, a)[1].id;
    let steps = undo_steps(&s);
    // A member named takes the whole data graphic of its shape off.
    let said = run(&mut s, "data_graphic.remove", json!({"ids": [member]}));
    assert_eq!(said["changed"], true, "{said}");
    assert_eq!(undo_steps(&s), steps + 1);
    assert!(shape(&s, a).children.is_empty());
    assert_eq!(shape(&s, a).kind, ShapeType::Group, "the shape stays the group it was made");
    assert_eq!(connects_to(&s, a), glued);
    assert!(hosts_listed(&mut s).is_empty());
    check_session(&s).unwrap();
    let said = run(&mut s, "data_graphic.remove", json!({"ids": [a]}));
    assert_eq!(said["changed"], false, "{said}");
    assert_eq!(undo_steps(&s), steps + 1, "taking off nothing is no step");
}

#[test]
fn editing_a_definition_draws_every_shape_that_uses_it_again_in_one_step() {
    let mut s = blank_session();
    let a = host(&mut s, 2.0, 5.0);
    let b = host(&mut s, 6.0, 5.0);
    let free = host(&mut s, 2.0, 2.0);
    define(&mut s, "Gauge", json!([bar_item("{Progress}")]));
    give(&mut s, "Gauge", &[a, b]);
    let counts = |s: &Session| (members(s, a).len(), members(s, b).len(), members(s, free).len());
    assert_eq!(counts(&s), (1, 1, 0));

    let steps = undo_steps(&s);
    run(&mut s, "data_graphic.item", json!({"name": "Gauge", "item": tag_item("{Owner}")}));
    assert_eq!(counts(&s), (2, 2, 0), "an item added is drawn");
    assert_eq!(undo_steps(&s), steps + 1);

    run(&mut s, "data_graphic.item_move", json!({"name": "Gauge", "index": 2, "to": 1}));
    let first = items(&s, a)[0].master.and_then(|id| doc(&s).master(id)).and_then(|m| m.name_u.as_deref().map(str::to_owned));
    assert_eq!(first.as_deref(), Some("Sail Tag"), "the order is the definition's");

    run(&mut s, "data_graphic.item_delete", json!({"name": "Gauge", "index": 1}));
    assert_eq!(counts(&s), (1, 1, 0));

    run(&mut s, "data_graphic.edit", json!({"name": "Gauge", "items": [bar_item("{Progress}"), bar_item("{Load}"), bar_item("{Score}")]}));
    assert_eq!(counts(&s), (3, 3, 0));

    define(&mut s, "Gauge", json!([bar_item("{Load}")]));
    assert_eq!(counts(&s), (1, 1, 0), "a definition made again is drawn again");
    let steps = undo_steps(&s);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(counts(&s), (3, 3, 0), "one step undoes the redraw with the change");
    assert_eq!(undo_steps(&s), steps - 1);
    check_session(&s).unwrap();
}

#[test]
fn only_selected_shapes_takes_a_copy_under_the_next_free_name() {
    let mut s = blank_session();
    let shapes: Vec<u32> = (0..3).map(|n| host(&mut s, 2.0 + 3.0 * f64::from(n), 5.0)).collect();
    define(&mut s, "Two", json!([tag_item("{Owner}"), bar_item("{Progress}")]));
    give(&mut s, "Two", &shapes);

    // All shapes with this data graphic.
    let steps = undo_steps(&s);
    run(&mut s, "data_graphic.edit", json!({"name": "Two", "hides_text": true}));
    assert!(shapes.iter().all(|id| hidden_text(&s, *id)), "all three texts are hidden");
    assert_eq!(undo_steps(&s), steps + 1);
    assert_eq!(definition_names(&mut s), ["Two"]);
    run(&mut s, "edit.undo", json!({}));

    // Only selected shapes.
    let steps = undo_steps(&s);
    let said = run(&mut s, "data_graphic.edit", json!({"name": "Two", "hides_text": true, "scope": "selected", "ids": [shapes[0]]}));
    assert_eq!(said["name"], "Data Graphic", "{said}");
    assert_eq!(undo_steps(&s), steps + 1, "one undo step");
    assert_eq!(shapes.iter().map(|id| hidden_text(&s, *id)).collect::<Vec<_>>(), [true, false, false]);
    assert_eq!(definition_names(&mut s), ["Two", "Data Graphic"]);
    assert_eq!(hosts_listed(&mut s), [(shapes[0], "Data Graphic".to_owned()), (shapes[1], "Two".to_owned()), (shapes[2], "Two".to_owned())]);
    assert_eq!(members(&s, shapes[0]).len(), 2);
    check_session(&s).unwrap();
}

#[test]
fn a_selected_scope_needs_ids_and_an_edit_that_changes_nothing_copies_nothing() {
    let mut s = blank_session();
    let a = host(&mut s, 3.0, 5.0);
    define(&mut s, "Gauge", json!([bar_item("{Progress}")]));
    give(&mut s, "Gauge", &[a]);
    let before = snapshot(&s);
    for (params, words) in [
        (json!({"name": "Gauge", "hides_text": true, "scope": "selected"}), "`ids`"),
        (json!({"name": "Gauge", "hides_text": true, "ids": [a]}), "`scope`"),
        (json!({"name": "Gauge", "hides_text": true, "scope": "some"}), "`scope`"),
    ] {
        let e = s.execute("data_graphic.edit", &params).expect_err(&format!("{params} is refused")).to_string();
        assert!(e.contains(words), "{params}: {e}");
        assert_eq!(snapshot(&s), before);
    }
    let said = run(&mut s, "data_graphic.edit", json!({"name": "Gauge", "hides_text": false, "scope": "selected", "ids": [a]}));
    assert_eq!(said["changed"], false, "{said}");
    assert_eq!(definition_names(&mut s), ["Gauge"]);
}

// ---- the group is the shape it was ------------------------------------------------------------------------------------------------

#[test]
fn formatting_the_host_colours_the_shape_and_not_its_items() {
    let mut s = blank_session();
    let a = host(&mut s, 3.0, 5.0);
    define(&mut s, "Gauge", json!([bar_item("{Progress}")]));
    give(&mut s, "Gauge", &[a]);
    let parts = |s: &Session| -> Vec<Option<Cell>> { members(s, a)[0].children.iter().map(|c| c.sheet.cell("FillForegnd").cloned()).collect() };
    let was = parts(&s);
    run(&mut s, "shape.format", json!({"ids": [a], "fill": "#123456"}));
    assert_eq!(fill_of(&s, a), "#123456", "the shape is filled");
    assert_eq!(parts(&s), was, "the item is not");
    let look = run(&mut s, "shape.formatting", json!({"ids": [a]}));
    assert_eq!(look["shapes"][0]["fill"].as_str(), Some("#123456"), "the controls show the shape's own fill: {look}");
}

#[test]
fn ungrouping_a_shape_with_a_data_graphic_takes_nothing_apart_and_is_one_undo_step() {
    let mut s = blank_session();
    let a = host(&mut s, 3.0, 5.0);
    run(&mut s, "shape.set_text", json!({"id": a, "text": "Customer"}));
    set_field(&mut s, a, "Progress", "50");
    define(&mut s, "Name", json!([tag_item("{Progress}")]));
    give(&mut s, "Name", &[a]);
    let member = only_member(&s, a);
    let before = snapshot(&s);
    let steps = undo_steps(&s);

    let said = run(&mut s, "shape.ungroup", json!({"ids": [a]}));
    assert_eq!(said, json!({"page": 1, "ungrouped": 0, "ids": []}), "nothing is taken apart");
    assert_eq!(undo_steps(&s), steps + 1, "one undo step");
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Ungroup"));
    let after = snapshot(&s);
    assert_eq!(after.document, before.document, "the shape, its members, its text, its data and its glue are as they were");
    assert_eq!(after.revision, before.revision + 1, "the step moves the revision");
    let data = run(&mut s, "shapedata.list", json!({"id": a, "page": 1}));
    let progress =
        data["fields"].as_array().expect("`fields` is a list").iter().find(|f| f["label"] == json!("Progress")).unwrap_or_else(|| panic!("{data}"));
    assert_eq!(progress["value"], json!("50"), "the field stays");
    assert_eq!(hosts_listed(&mut s), [(a, "Name".to_owned())], "the graphic stays");
    let d = doc(&s);
    assert_eq!(d.page(1).unwrap().shapes.iter().map(|s| s.id).collect::<Vec<_>>(), vec![a], "one shape at the top level");
    let now = shape(&s, a);
    assert_eq!(now.kind, ShapeType::Group, "the shape stays the group it was made");
    assert_eq!(shown_text(&now), "Customer", "the text stays");
    assert_eq!(members(&s, a).len(), 1, "the member stays");
    assert_eq!(members(&s, a)[0].id, member);
    check_session(&s).unwrap();
}

#[test]
fn a_connector_glued_to_a_shape_with_a_data_graphic_stays_glued_when_it_is_ungrouped() {
    let mut s = blank_session();
    let a = host(&mut s, 2.0, 4.0);
    let b = drop_shape(&mut s, "rectangle", 6.0, 4.0);
    run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}}));
    define(&mut s, "Gauge", json!([bar_item("{Progress}")]));
    give(&mut s, "Gauge", &[a]);
    let glued = connects_to(&s, a);
    assert!(glued > 0, "the connector is glued to the shape");
    run(&mut s, "shape.ungroup", json!({"ids": [a]}));
    assert_eq!(connects_to(&s, a), glued, "the connector stays glued to the shape");
    check_session(&s).unwrap();
}

// ----: Ungroup of a shape with a data graphic --------------------------------------------------------------

/// A Text callout item for a field: the item of B.
fn callout_item(field: &str) -> Json {
    json!({"type": "text", "style": "Text callout", "field": field})
}

/// Two rectangles grouped, the group given the Shape Data field Progress 50 and then the data graphic `name` of `items`: the drawing of B. → the two rectangles and the group.
fn group_with_a_graphic(s: &mut Session, name: &str, items: Json) -> (u32, u32, u32) {
    let a = drop_shape(s, "rectangle", 2.0, 4.0);
    let b = drop_shape(s, "rectangle", 6.0, 4.0);
    let said = run(s, "shape.group", json!({"ids": [a, b]}));
    let g = u32::try_from(said["id"].as_u64().expect("the group's id")).expect("a small id");
    run(s, "shapedata.define", json!({"id": g, "fields": [{"label": "Progress", "name": "Progress", "type": "number", "value": "50"}]}));
    define(s, name, items);
    give(s, name, &[g]);
    (a, b, g)
}

/// What a shape shows in its own text and in the text of each shape directly inside it.
fn shown_by(shape: &Shape) -> String {
    format!("{}|{}", shown_text(shape), shape.children.iter().map(|c| shown_text(c)).collect::<Vec<_>>().join("|"))
}

/// The shape and every shape inside it, a deleted-member marker apart.
fn inside(shape: &Shape) -> Vec<&Shape> {
    let mut out = vec![shape];
    for child in shape.children.iter().filter(|c| !c.del) {
        out.extend(inside(child));
    }
    out
}

/// The text of every formula of the shape and of each shape inside it.
fn formulas_of(shape: &Shape) -> Vec<String> {
    let mut found = Vec::new();
    for one in inside(shape) {
        let mut cells: Vec<&Cell> = one.sheet.cells.values().collect();
        for section in &one.sheet.sections {
            cells.extend(section.cells.values());
            for row in &section.rows {
                cells.extend(row.cells.values());
            }
        }
        found.extend(cells.into_iter().filter_map(|c| c.formula.text()).map(str::to_owned));
    }
    found
}

/// Every cell of the shape and of each shape inside it whose formula names the shape `id` by `Sheet.<id>!`: the formula's text.
fn formulas_naming(shape: &Shape, id: u32) -> Vec<String> {
    let needle = format!("Sheet.{id}!");
    formulas_of(shape).into_iter().filter(|f| f.contains(needle.as_str())).collect()
}

fn layer_of(shape: &Shape) -> Option<String> {
    shape.sheet.cell("LayerMember").and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned())
}

/// The number of the page's layer `Data Graphic`, as the shapes on it name it.
fn data_layer_ix(s: &mut Session) -> String {
    let listed = run(s, "layer.list", json!({}));
    let found: Vec<Json> = listed["layers"].as_array().expect("`layers` is a list").iter().filter(|l| l["name"] == "Data Graphic").cloned().collect();
    assert_eq!(found.len(), 1, "one layer called Data Graphic: {listed}");
    found[0]["id"].to_string()
}

/// The `Value` cell of the row `row` of a section of a shape.
fn row_cell<'a>(shape: &'a Shape, section: &str, row: &str) -> Option<&'a Cell> {
    shape.sheet.section(&SectionKey::new(section, None))?.row(&RowKey::name(row))?.cells.get("Value")
}

/// The names of the `User` rows of a shape that start with `prefix`.
fn user_rows_with(shape: &Shape, prefix: &str) -> Vec<String> {
    let Some(user) = shape.sheet.section(&SectionKey::new("User", None)) else { return Vec::new() };
    user.rows.iter().filter(|r| !r.del).filter_map(|r| r.name.as_deref()).filter(|n| n.starts_with(prefix)).map(str::to_owned).collect()
}

fn top_level(s: &Session) -> Vec<u32> {
    let mut ids: Vec<u32> = doc(s).page(1).expect("page 1").shapes.iter().map(|x| x.id).collect();
    ids.sort_unstable();
    ids
}

#[test]
fn ungrouping_a_shape_with_a_data_graphic_twice_makes_two_steps_and_keeps_the_shape_its_member_its_definition_and_the_glue() {
    let mut s = blank_session();
    let a = host(&mut s, 2.0, 4.0);
    let b = drop_shape(&mut s, "rectangle", 6.0, 4.0);
    run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}}));
    run(&mut s, "shape.set_text", json!({"id": a, "text": "Customer"}));
    set_field(&mut s, a, "Progress", "50");
    define(&mut s, "Progress callout", json!([callout_item("{Progress}")]));
    give(&mut s, "Progress callout", &[a]);
    let member = only_member(&s, a);
    let glued = connects_to(&s, a);
    assert!(glued > 0, "the connector is glued to the shape");
    let before = snapshot(&s);
    let steps = undo_steps(&s);

    for n in 1..=2 {
        let said = run(&mut s, "shape.ungroup", json!({"ids": [a]}));
        assert_eq!(said, json!({"page": 1, "ungrouped": 0, "ids": []}), "ungroup {n}: nothing is taken apart");
        assert_eq!(undo_steps(&s), steps + n, "ungroup {n}: one more step");
        assert_eq!(s.history().unwrap().next_undo_label(), Some("Ungroup"), "ungroup {n}");
    }
    assert_eq!(snapshot(&s).document, before.document, "the shape, its member, its definition and its glue are as they were");
    assert_eq!(shape(&s, a).kind, ShapeType::Group);
    assert_eq!(only_member(&s, a), member);
    assert_eq!(hosts_listed(&mut s), [(a, "Progress callout".to_owned())], "the graphic stays");
    assert_eq!(connects_to(&s, a), glued, "the connector stays glued to the shape");
    check_session(&s).unwrap();
}

/// The drawing of B, and what taking its group apart did to it.
struct Taken {
    s: Session,
    a: u32,
    b: u32,
    g: u32,
    member: u32,
    /// The drawing before the call.
    before: Document,
    /// The callout before the call.
    callout: Shape,
    /// Where the middles of the two rectangles and of the callout were on the page, and their sizes.
    places: Vec<(f64, f64)>,
    sizes: Vec<(f64, f64)>,
    steps: usize,
    /// What `shape.ungroup` of the group answered.
    said: Json,
}

/// Two rectangles grouped, the group given Progress 50 and a Progress Text callout, taken apart.
fn a_group_with_a_callout_taken_apart() -> Taken {
    let mut s = blank_session();
    let (a, b, g) = group_with_a_graphic(&mut s, "Progress callout", json!([callout_item("{Progress}")]));
    let member = only_member(&s, g);
    let callout = shape(&s, member);
    let places = [a, b, member].iter().map(|id| centre_on_page(&s, g, *id)).collect();
    let sizes = [a, b, member].iter().map(|id| (num(&s, *id, "Width"), num(&s, *id, "Height"))).collect();
    let before = doc(&s).clone();
    let steps = undo_steps(&s);
    let said = run(&mut s, "shape.ungroup", json!({"ids": [g]}));
    Taken { s, a, b, g, member, before, callout, places, sizes, steps, said }
}

#[test]
fn ungrouping_a_group_that_got_a_data_graphic_takes_it_apart_in_one_step_and_everything_is_drawn_where_it_was() {
    let mut t = a_group_with_a_callout_taken_apart();
    let (a, b, g, member) = (t.a, t.b, t.g, t.member);
    assert_eq!(t.said["ungrouped"], json!(1), "the group is taken apart: {}", t.said);
    let mut taken: Vec<u32> =
        t.said["ids"].as_array().expect("`ids` is a list").iter().map(|n| u32::try_from(n.as_u64().unwrap()).unwrap()).collect();
    taken.sort_unstable();
    let mut wanted = vec![a, b, member];
    wanted.sort_unstable();
    assert_eq!(taken, wanted, "the members are the two rectangles and the callout");
    assert_eq!(undo_steps(&t.s), t.steps + 1, "one undo step");
    assert_eq!(t.s.history().unwrap().next_undo_label(), Some("Ungroup"));
    assert_eq!(top_level(&t.s), wanted, "the page holds the two rectangles and the callout at its top level");
    assert!(shape_of(doc(&t.s), 1, g).is_none(), "the group is gone");
    assert!(hosts_listed(&mut t.s).is_empty(), "no shape has a data graphic");
    for (id, place) in [a, b, member].iter().zip(&t.places) {
        close(num(&t.s, *id, "PinX"), place.0, &format!("shape {id}: its place across"));
        close(num(&t.s, *id, "PinY"), place.1, &format!("shape {id}: its place up"));
    }
    for (id, size) in [a, b, member].iter().zip(&t.sizes) {
        close(num(&t.s, *id, "Width"), size.0, &format!("shape {id}: its width"));
        close(num(&t.s, *id, "Height"), size.1, &format!("shape {id}: its height"));
    }
    check_session(&t.s).unwrap();
}

#[test]
fn after_ungrouping_the_rectangles_show_no_graphic_and_hold_no_progress() {
    let mut t = a_group_with_a_callout_taken_apart();
    for id in [t.a, t.b] {
        let rectangle = shape(&t.s, id);
        assert_eq!(rectangle.kind, ShapeType::Shape, "a rectangle stays a shape");
        assert_eq!(user_of(&rectangle, NAME_ROW), None, "it shows no graphic");
        assert!(row_cell(&rectangle, "Property", "Progress").is_none(), "it holds no Progress");
        let data = run(&mut t.s, "shapedata.list", json!({"id": id, "page": 1}));
        assert!(data["fields"].as_array().expect("`fields` is a list").iter().all(|f| f["label"] != json!("Progress")), "{data}");
    }
}

#[test]
fn after_ungrouping_the_callout_stands_on_its_own_and_shows_what_it_showed() {
    let mut t = a_group_with_a_callout_taken_apart();
    let (g, member) = (t.g, t.member);
    assert!(!formulas_naming(&t.callout, g).is_empty(), "before, the callout read the cells of the group");
    let callout = shape(&t.s, member);
    assert_eq!(callout.kind, ShapeType::Group);
    assert_eq!(callout.master, t.callout.master, "still an instance of the Text callout master");
    assert_eq!(callout.name_u, t.callout.name_u);
    assert_eq!(user_of(&callout, ITEM_ROW).as_deref(), Some("0"), "it holds its row as it was");
    assert!(row_cell(&callout, "Property", "Progress").is_none(), "it holds no Progress either");
    assert!(formulas_naming(&callout, g).is_empty(), "no cell reads the group that went: {:?}", formulas_naming(&callout, g));
    let shown = row_cell(&callout, "Property", "msvCalloutField").expect("it holds the value it shows");
    assert_eq!(
        (shown.formula.text(), shown.value.as_ref().map(|v| v.text())),
        (None, Some("50")),
        "the value is a constant of what the formula gave"
    );
    assert_eq!(shown_by(&callout), shown_by(&t.callout), "it shows what it showed");
    assert!(shown_by(&callout).contains("50"), "{}", shown_by(&callout));
    let layer = data_layer_ix(&mut t.s);
    for part in inside(&callout) {
        assert_eq!(layer_of(part).as_deref(), Some(layer.as_str()), "shape {} is on the Data Graphic layer", part.id);
    }
    check_session(&t.s).unwrap();
}

#[test]
fn after_ungrouping_the_callout_is_in_no_group_to_be_taken_out_of() {
    let mut t = a_group_with_a_callout_taken_apart();
    let kept = snapshot(&t.s);
    let e = t.s.execute("shape.remove_from_group", &json!({"ids": [t.member]})).expect_err("the callout is in no group").to_string();
    assert!(e.contains("not in a group"), "{e}");
    assert_eq!(snapshot(&t.s), kept, "the refusal changes nothing");
}

#[test]
fn one_undo_gives_back_the_group_with_its_shape_data_and_its_graphic() {
    let mut t = a_group_with_a_callout_taken_apart();
    run(&mut t.s, "edit.undo", json!({}));
    assert_eq!(doc(&t.s), &t.before, "the drawing is as it was before the call");
    assert_eq!(hosts_listed(&mut t.s), [(t.g, "Progress callout".to_owned())]);
    assert_eq!(shape(&t.s, t.g).kind, ShapeType::Group);
    assert_eq!(top_level(&t.s), vec![t.g]);
    check_session(&t.s).unwrap();
}

#[test]
fn an_icon_a_group_that_got_a_data_graphic_leaves_behind_shows_the_icon_it_showed_with_its_numbers_as_constants() {
    let mut s = blank_session();
    let rules: Vec<Json> = (1..=5).map(|n| json!({"operator": "equals", "operands": [n]})).collect();
    let item = json!({"type": "icon_set", "field": "{Progress}", "style": "Traffic signal 1", "rules": rules});
    let (_, _, g) = group_with_a_graphic(&mut s, "Signal", json!([item]));
    run(&mut s, "shapedata.set", json!({"id": g, "row": "Progress", "value": "3"}));
    let member = only_member(&s, g);
    let before = shape(&s, member);
    let number = |m: &Shape| {
        row_cell(m, "User", "msvCalloutIconNumber").map(|c| (c.formula.text().map(str::to_owned), c.value.as_ref().map(|v| v.text().to_owned())))
    };
    let fields = user_rows_with(&before, "visDGField");
    assert_eq!(fields.len(), 1, "one field row of its own: {fields:?}");
    assert!(
        number(&before).is_some_and(|(formula, value)| formula.is_some() && value.is_some()),
        "the number is worked out by a formula: {:?}",
        number(&before)
    );
    let icon = |s: &Session, m: &Shape| {
        let held = m.children.iter().find(|c| !c.del).map(|c| c.id).expect("the icon's drawing");
        value(s, 1, held, &CellAddr::in_row("User", None, RowKey::name("Icon"), "Value")).and_then(|v| v.number())
    };
    let shown = icon(&s, &before);
    assert!(shown.is_some(), "the icon says which one it shows");

    run(&mut s, "shape.ungroup", json!({"ids": [g]}));
    assert_eq!(top_level(&s).len(), 3, "the two rectangles and the icon");
    let after = shape(&s, member);
    assert_eq!(after.master, before.master, "still an instance of the master of its set");
    assert!(formulas_naming(&after, g).is_empty(), "no cell reads the group that went: {:?}", formulas_naming(&after, g));
    let (formula, held) = number(&after).expect("it holds its number");
    assert_eq!(formula, None, "the number is a constant");
    assert_eq!(held, number(&before).and_then(|(_, v)| v), "of the number it gave");
    let field = row_cell(&after, "User", &fields[0]).expect("it holds its field row");
    assert_eq!((field.formula.text(), field.value.as_ref().map(|v| v.text())), (None, Some("3")), "the field row is a constant of the value it read");
    assert_eq!(icon(&s, &after), shown, "it shows the icon it showed");
    assert!(hosts_listed(&mut s).is_empty());
    check_session(&s).unwrap();
}

/// The `ID`s that the text of a formula names by `Sheet.<id>!`.
fn sheets_named(formula: &str) -> Vec<u32> {
    let digits_after = |rest: &str| -> Option<u32> {
        let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
        rest.get(digits.len()..).filter(|after| after.starts_with('!')).and(digits.parse().ok())
    };
    formula.split("Sheet.").skip(1).filter_map(digits_after).collect()
}

/// A group of two rectangles given a graphic of the default place, the seven own places and two items stacked at one own place, taken apart: the pins stand a gap from the group, refer to the
/// page's gap row and to their neighbours.
struct Places {
    s: Session,
    g: u32,
    /// The two rectangles and the drawings of the graphic.
    ids: Vec<u32>,
    places: Vec<(f64, f64)>,
    sizes: Vec<(f64, f64)>,
}

fn a_group_with_every_place_taken_apart() -> Places {
    let mut s = blank_session();
    let own = |h: &str, v: &str| json!({"type": "text", "field": "{Progress}", "use_default_position": false, "horizontal": h, "vertical": v});
    let items = json!([
        callout_item("{Progress}"),
        own("far_left", "below"),
        own("left_edge", "bottom_edge"),
        own("left", "bottom"),
        own("center", "middle"),
        own("right", "top"),
        own("right", "top"),
        own("right_edge", "top_edge"),
        own("far_right", "above")
    ]);
    let (a, b, g) = group_with_a_graphic(&mut s, "Places", items);
    let drawn: Vec<Shape> = members(&s, g);
    assert!(drawn.len() >= 9, "the nine items");
    assert!(drawn.iter().any(|m| !formulas_naming(m, g).is_empty()), "before, the pins read the group");
    assert!(
        drawn.iter().any(|m| formulas_of(m).iter().any(|f| f.contains("ThePage!User.msvDGCalloutGap"))),
        "before, a pin refers to the page's gap row"
    );
    let ids: Vec<u32> = [a, b].into_iter().chain(drawn.iter().map(|m| m.id)).collect();
    let places = ids.iter().map(|id| centre_on_page(&s, g, *id)).collect();
    let sizes = ids.iter().map(|id| (num(&s, *id, "Width"), num(&s, *id, "Height"))).collect();
    run(&mut s, "shape.ungroup", json!({"ids": [g]}));
    Places { s, g, ids, places, sizes }
}

#[test]
fn no_formula_of_a_graphic_taken_apart_names_the_group_or_a_shape_that_is_not_on_the_page() {
    let t = a_group_with_every_place_taken_apart();
    let on_page = top_level(&t.s);
    let mut wanted = t.ids.clone();
    wanted.sort_unstable();
    assert_eq!(on_page, wanted, "the page holds every shape of the group and every drawing of its graphic");
    let on_page: Vec<u32> = on_page.iter().flat_map(|id| inside(&shape(&t.s, *id)).iter().map(|one| one.id).collect::<Vec<_>>()).collect();
    for id in &t.ids {
        let one = shape(&t.s, *id);
        assert!(formulas_naming(&one, t.g).is_empty(), "shape {id}: {:?}", formulas_naming(&one, t.g));
        let gone: Vec<String> = formulas_of(&one).into_iter().filter(|f| !sheets_named(f).iter().all(|n| on_page.contains(n))).collect();
        assert!(gone.is_empty(), "shape {id} names a shape that is not on the page: {gone:?}");
    }
    check_session(&t.s).unwrap();
}

#[test]
fn each_item_of_a_graphic_taken_apart_is_drawn_where_and_as_big_as_it_was() {
    let t = a_group_with_every_place_taken_apart();
    for ((id, place), size) in t.ids.iter().zip(&t.places).zip(&t.sizes) {
        close(num(&t.s, *id, "PinX"), place.0, &format!("shape {id}: its place across"));
        close(num(&t.s, *id, "PinY"), place.1, &format!("shape {id}: its place up"));
        close(num(&t.s, *id, "Width"), size.0, &format!("shape {id}: its width"));
        close(num(&t.s, *id, "Height"), size.1, &format!("shape {id}: its height"));
    }
}

#[test]
fn a_call_that_names_a_shape_with_only_its_graphics_members_and_a_group_with_a_graphic_handles_each_by_its_own_rule_in_one_step() {
    let mut s = blank_session();
    let only = host(&mut s, 3.0, 8.0);
    define(&mut s, "Gauge", json!([bar_item("{Progress}")]));
    give(&mut s, "Gauge", &[only]);
    let kept = only_member(&s, only);
    let (a, b, g) = group_with_a_graphic(&mut s, "Progress callout", json!([callout_item("{Progress}")]));
    let steps = undo_steps(&s);

    let said = run(&mut s, "shape.ungroup", json!({"ids": [only, g]}));
    assert_eq!(said["ungrouped"], json!(1), "only the group that held shapes of its own is taken apart: {said}");
    assert_eq!(undo_steps(&s), steps + 1, "one undo step");
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Ungroup"));
    assert_eq!(shape(&s, only).kind, ShapeType::Group, "the other shape stays the group it was made");
    assert_eq!(only_member(&s, only), kept, "with its member");
    assert_eq!(hosts_listed(&mut s), [(only, "Gauge".to_owned())], "and its graphic");
    assert!(shape_of(doc(&s), 1, g).is_none(), "the group is taken apart");
    let top = top_level(&s);
    assert!(top.contains(&a) && top.contains(&b) && top.contains(&only), "{top:?}");
    check_session(&s).unwrap();
}

#[test]
fn a_group_that_got_a_data_graphic_is_still_refused_when_a_member_is_on_a_locked_layer() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 2.0, 4.0);
    let b = drop_shape(&mut s, "rectangle", 6.0, 4.0);
    run(&mut s, "layer.add", json!({"name": "Frozen"}));
    run(&mut s, "layer.assign", json!({"ids": [a], "layers": ["Frozen"]}));
    let said = run(&mut s, "shape.group", json!({"ids": [a, b]}));
    let g = u32::try_from(said["id"].as_u64().expect("the group's id")).expect("a small id");
    run(&mut s, "shapedata.define", json!({"id": g, "fields": [{"label": "Progress", "name": "Progress", "type": "number", "value": "50"}]}));
    define(&mut s, "Progress callout", json!([callout_item("{Progress}")]));
    give(&mut s, "Progress callout", &[g]);
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    let before = snapshot(&s);
    let e = s.execute("shape.ungroup", &json!({"ids": [g]})).expect_err("a member of the group is on a locked layer").to_string();
    assert!(e.contains("locked") && e.contains(&format!("shape {a} in group {g}")), "{e}");
    assert_eq!(snapshot(&s), before, "the refusal changes nothing");
}

#[test]
fn a_member_of_a_data_graphic_is_not_taken_out_of_its_shape() {
    let mut s = blank_session();
    let a = host(&mut s, 3.0, 5.0);
    define(&mut s, "Gauge", json!([bar_item("{Progress}")]));
    give(&mut s, "Gauge", &[a]);
    let member = only_member(&s, a);
    let before = snapshot(&s);
    let e = s.execute("shape.remove_from_group", &json!({"ids": [member]})).expect_err("a member stays in its shape").to_string();
    assert!(e.contains("data graphic"), "{e}");
    assert_eq!(snapshot(&s), before, "it changes nothing");
}

// ---- copy and paste ----------------------------------------------------------------------------------------------------------------

#[test]
fn a_copied_host_takes_its_definition_to_another_drawing() {
    let mut source = blank_session();
    let a = host(&mut source, 3.0, 5.0);
    define(&mut source, "Gauge", json!([bar_item("{Progress}")]));
    give(&mut source, "Gauge", &[a]);
    run(&mut source, "edit.copy", json!({"ids": [a]}));
    let fragment = fragment_of(&source);

    let mut dest = blank_session();
    let pasted = paste_from(&mut dest, &fragment)["ids"][0].as_u64().and_then(|n| u32::try_from(n).ok()).unwrap();
    assert_eq!(definition_names(&mut dest), ["Gauge"], "the definition comes with the shape");
    assert_eq!(hosts_listed(&mut dest), [(pasted, "Gauge".to_owned())]);
    assert_eq!(members(&dest, pasted).len(), 1);
    run(&mut dest, "data_graphic.item", json!({"name": "Gauge", "item": tag_item("{Owner}")}));
    assert_eq!(members(&dest, pasted).len(), 2, "an edit here draws the pasted shape");
    check_session(&dest).unwrap();
}

#[test]
fn a_pasted_definition_whose_name_is_taken_by_another_comes_under_a_new_name() {
    let mut source = blank_session();
    let a = host(&mut source, 3.0, 5.0);
    define(&mut source, "Gauge", json!([bar_item("{Progress}")]));
    give(&mut source, "Gauge", &[a]);
    run(&mut source, "edit.copy", json!({"ids": [a]}));
    let fragment = fragment_of(&source);

    let mut dest = blank_session();
    define(&mut dest, "Gauge", json!([bar_item("{Load}"), bar_item("{Score}")]));
    let pasted = paste_from(&mut dest, &fragment)["ids"][0].as_u64().and_then(|n| u32::try_from(n).ok()).unwrap();
    assert_eq!(definition_names(&mut dest), ["Gauge", "Data Graphic"]);
    assert_eq!(hosts_listed(&mut dest), [(pasted, "Data Graphic".to_owned())]);

    // The same one again is the one the drawing has.
    let again = paste_from(&mut dest, &fragment)["ids"][0].as_u64().and_then(|n| u32::try_from(n).ok()).unwrap();
    assert_eq!(definition_names(&mut dest), ["Gauge", "Data Graphic"]);
    assert_eq!(hosts_listed(&mut dest).iter().find(|h| h.0 == again).map(|h| h.1.as_str()), Some("Data Graphic"));
    check_session(&dest).unwrap();
}

#[test]
fn a_duplicate_keeps_its_own_items_and_both_follow_their_definition() {
    let mut s = blank_session();
    let a = host(&mut s, 3.0, 5.0);
    define(&mut s, "Gauge", json!([bar_item("{Progress}")]));
    give(&mut s, "Gauge", &[a]);
    let said = run(&mut s, "shape.duplicate", json!({"ids": [a]}));
    let b = u32::try_from(said["ids"][0].as_u64().unwrap()).unwrap();
    set_field(&mut s, b, "Progress", "90");
    let share = |s: &Session, h: u32| {
        let m = only_member(s, h);
        value(s, 1, m, &CellAddr::in_row("User", None, RowKey::name("DataFraction"), "Value")).and_then(|v| v.number()).unwrap()
    };
    close(share(&s, a), 0.4, "the first reads its own field");
    close(share(&s, b), 0.9, "the copy reads its own");
    run(&mut s, "data_graphic.item", json!({"name": "Gauge", "item": tag_item("{Owner}")}));
    assert_eq!((members(&s, a).len(), members(&s, b).len()), (2, 2));
    check_session(&s).unwrap();
}

// ---- layout -----------------------------------------------------------------------------------------------------------------------

#[test]
fn auto_space_measures_a_shape_with_the_items_of_its_data_graphic() {
    let mut s = blank_session();
    let shapes: Vec<u32> = [1.0, 2.5, 5.0]
        .iter()
        .map(|left| {
            let id = drop_shape(&mut s, "rectangle", left + 0.5, 4.0);
            run(&mut s, "shape.resize", json!({"id": id, "x": left, "y": 3.75, "width": 1.0, "height": 0.5}));
            run(
                &mut s,
                "shapedata.define",
                json!({"id": id, "fields": [{"label": "Progress", "name": "Progress", "type": "number", "value": "40"}]}),
            );
            id
        })
        .collect();
    define(&mut s, "Gauge", json!([bar_item("{Progress}")]));
    give(&mut s, "Gauge", &shapes);
    for pair in shapes.windows(2) {
        run(&mut s, "connector.add", json!({"from": {"id": pair[0]}, "to": {"id": pair[1]}}));
    }
    // The box of a shape taken with its item, on the page: left and right.
    let extent = |s: &Session, id: u32| {
        let member = only_member(s, id);
        let (x, _) = corner(s, id);
        let b = local_box(s, member);
        (x + b.0.min(0.0), x + b.2.max(num(s, id, "Width")))
    };
    let first = extent(&s, shapes[0]).0;
    let said = run(&mut s, "shape.autospace", json!({}));
    assert_eq!(said["shapes"].as_u64(), Some(3), "{said}");
    let e: Vec<_> = shapes.iter().map(|id| extent(&s, *id)).collect();
    close(e[0].0, first, "the first stays");
    close(e[1].0 - e[0].1, 0.375, "the page's spacing between the first with its item and the second");
    close(e[2].0 - e[1].1, 0.375, "and between the second and the third");
}

// ---- Convert to Group ----------------------------------------------------------------------------------------------

/// A drawn rectangle that Convert to Group made a group with no members, with a Number field Progress.
fn converted(s: &mut Session) -> u32 {
    let said = run(s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[6.0, 1.0], [7.0, 2.0]]}));
    let id = u32::try_from(said["id"].as_u64().unwrap()).unwrap();
    run(s, "shape.convert_to_group", json!({"ids": [id]}));
    run(s, "shapedata.define", json!({"id": id, "fields": [{"label": "Progress", "name": "Progress", "type": "number", "value": "50"}]}));
    id
}

#[test]
fn a_graphic_on_a_group_with_no_members_draws_its_items_over_it() {
    let mut s = blank_session();
    let a = converted(&mut s);
    define(&mut s, "Gauge", json!([bar_item("{Progress}")]));
    give(&mut s, "Gauge", &[a]);
    assert_eq!(members(&s, a).len(), 1, "the graphic drew its item");
    assert!(local_cell(&s, a, "DisplayMode").is_some(), "the shape says in which order it is drawn");
    close(num(&s, a, "DisplayMode"), 1.0, "the item is drawn over the shape, not under its fill");
    run(&mut s, "data_graphic.remove", json!({"ids": [a]}));
    assert!(local_cell(&s, a, "DisplayMode").is_none(), "taking the graphic off puts the cell back");
    check_session(&s).unwrap();
}

#[test]
fn ungroup_of_a_data_graphic_beside_a_group_with_no_members_still_makes_its_one_step() {
    let mut s = blank_session();
    let a = host(&mut s, 3.0, 5.0);
    define(&mut s, "Gauge", json!([bar_item("{Progress}")]));
    give(&mut s, "Gauge", &[a]);
    let empty = converted(&mut s);
    let steps = undo_steps(&s);
    let said = run(&mut s, "shape.ungroup", json!({"ids": [a, empty]}));
    assert_eq!(said, json!({"page": 1, "ungrouped": 0, "ids": []}), "nothing is taken apart, and nothing is refused");
    assert_eq!(undo_steps(&s), steps + 1, "one undo step");
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Ungroup"));
    check_session(&s).unwrap();
}
