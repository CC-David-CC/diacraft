//! What the Text callout, Progress bar and icon set items of a data graphic definition draw,
//! through `Session::execute` as the control channel, the CLI and MCP call the commands.

use diacraft_doc::{CellAddr, RowKey, Shape, ShapeType};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use super::{doc, num, rows, shape, shown_text, txt, user_of, value};
use crate::edit::drop_shape;
use crate::native_common::Dir;
use crate::{blank_session, check_session, run, snapshot};

/// The row a member of a data graphic says it is one by.
const ITEM_ROW: &str = "visDGCalloutItem";
/// The row that says which part of an item a shape is.
const PART_ROW: &str = "DiaCraftPart";

/// The 14 icon sets that are built, by the name an item's style has.
const SETS: [&str; 14] = [
    "Trend arrows 1",
    "Trend arrows 2",
    "Directions",
    "Flags",
    "Status icons",
    "Colored shapes",
    "Lights",
    "Traffic signal 1",
    "Traffic signal 2",
    "Traffic signal 3",
    "Ratings",
    "Faces",
    "Filled circles",
    "Boxes",
];

fn undo_steps(s: &Session) -> usize {
    snapshot(s).undo_steps
}

/// A rectangle with the Shape Data fields `fields`.
fn with_fields(s: &mut Session, fields: Json) -> u32 {
    let id = drop_shape(s, "rectangle", 3.0, 5.0);
    run(s, "shapedata.define", json!({"id": id, "fields": fields}));
    id
}

/// A rectangle with a number field Progress of `value`.
fn progress_host(s: &mut Session, value: &str) -> u32 {
    with_fields(s, json!([{"label": "Progress", "name": "Progress", "type": "number", "value": value}]))
}

fn define(s: &mut Session, name: &str, items: Json) {
    run(s, "data_graphic.define", json!({"name": name, "items": items}));
}

fn give(s: &mut Session, name: &str, ids: &[u32]) -> Json {
    run(s, "data_graphic.apply", json!({"graphic": name, "ids": ids}))
}

fn set(s: &mut Session, id: u32, row: &str, v: &str) {
    run(s, "shapedata.set", json!({"id": id, "row": row, "value": v}));
}

/// The members of shape `host` that draw an item of its data graphic, in the order of the list: the shape holds them the other way round.
fn members(s: &Session, host: u32) -> Vec<Shape> {
    shape(s, host).children.iter().rev().filter(|c| user_of(c, ITEM_ROW).is_some()).map(|c| (**c).clone()).collect()
}

/// The shape inside an icon set member that holds the set's drawing and its Display Icon row.
fn icon_shape(member: &Shape) -> u32 {
    member.children.iter().find(|c| !c.del).unwrap_or_else(|| panic!("member {} holds no drawing", member.id)).id
}

fn only_member(s: &Session, host: u32) -> Shape {
    let all = members(s, host);
    assert_eq!(all.len(), 1, "one member of shape {host}");
    all.into_iter().next().unwrap()
}

/// The part of a member called `name`, if it has one.
fn part(member: &Shape, name: &str) -> Option<Shape> {
    member.children.iter().find(|c| user_of(c, PART_ROW).as_deref() == Some(name)).map(|c| (**c).clone())
}

#[track_caller]
fn the_part(member: &Shape, name: &str) -> Shape {
    part(member, name).unwrap_or_else(|| {
        let names: Vec<_> = member.children.iter().filter_map(|c| user_of(c, PART_ROW)).collect();
        panic!("member {} has no part {name}: {names:?}", member.id)
    })
}

/// The box of a shape in the frame of its parent: left, bottom, right, top.
fn boxed(s: &Session, id: u32) -> (f64, f64, f64, f64) {
    let (x, y, w, h) = (num(s, id, "PinX"), num(s, id, "PinY"), num(s, id, "Width"), num(s, id, "Height"));
    let (lx, ly) = (num(s, id, "LocPinX"), num(s, id, "LocPinY"));
    (x - lx, y - ly, x - lx + w, y - ly + h)
}

/// The size of the letters of a shape's first text row, in points.
fn points(s: &Session, id: u32) -> f64 {
    value(s, 1, id, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Size")).and_then(|v| v.number()).unwrap_or_else(|| panic!("no size on {id}"))
        * 72.0
}

#[track_caller]
fn close(got: f64, want: f64, what: &str) {
    assert!((got - want).abs() < 1.0e-6, "{what}: {got}, wanted {want}");
}

/// A cell of a row of Shape Data of a shape, as text.
fn prop(s: &Session, id: u32, row: &str) -> String {
    value(s, 1, id, &CellAddr::in_row("Property", None, RowKey::name(row), "Value"))
        .map(|v| v.text().to_owned())
        .unwrap_or_else(|| panic!("shape {id} has no Prop.{row}"))
}

/// A `User` cell of a shape as a number.
fn user_number(s: &Session, id: u32, row: &str) -> f64 {
    value(s, 1, id, &CellAddr::in_row("User", None, RowKey::name(row), "Value"))
        .and_then(|v| v.number())
        .unwrap_or_else(|| panic!("no User.{row} on {id}"))
}

/// The icon an icon set member shows (0 to 5), by its Display Icon row (Data Icon on Filled circles), as the master worked it out.
fn icon_of(s: &Session, host: u32) -> u32 {
    let member = only_member(s, host);
    let row = if doc(s).master(member.master.unwrap()).unwrap().name.as_deref() == Some("Filled circles") { "DataIcon" } else { "DisplayIcon" };
    let drawing = icon_shape(&member);
    let shown: u32 = prop(s, drawing, row).parse().unwrap_or_else(|_| panic!("{row} holds no number"));
    assert_eq!(user_number(s, drawing, "Icon") as u32, shown, "the master's drawing reads the row");
    shown
}

// ----: Progress bar ------------------------------------------------------------------------------------------------

/// The share of the bar of the only member of `host` that is filled: how far its right end is along its box.
fn filled(s: &Session, host: u32) -> f64 {
    let member = only_member(s, host);
    let bar = the_part(&member, "bar");
    rows(&bar)[1].1 / num(s, bar.id, "Width")
}

#[test]
fn a_progress_bar_is_as_full_as_the_value_is_between_its_ends() {
    let mut s = blank_session();
    let a = progress_host(&mut s, "21");
    define(&mut s, "Bar", json!([{"type": "data_bar", "field": "{Progress}"}]));
    give(&mut s, "Bar", &[a]);
    close(filled(&s, a), 0.21, "21 of 0 to 100");
    for (value, full) in [("120", 1.0), ("-5", 0.0), ("50", 0.5), ("100", 1.0), ("0", 0.0)] {
        set(&mut s, a, "Progress", value);
        close(filled(&s, a), full, value);
    }
    check_session(&s).unwrap();
}

#[test]
fn a_progress_bar_whose_ends_are_not_a_range_is_refused_in_words() {
    let mut s = blank_session();
    progress_host(&mut s, "21");
    define(&mut s, "Bar", json!([{"type": "data_bar", "field": "{Progress}"}]));
    let before = snapshot(&s);
    let bar = |min: &str, max: &str| json!({"type": "data_bar", "field": "{Progress}", "details": {"Minimum Value": min, "Maximum Value": max}});
    for (min, max) in [("50", "50"), ("60", "10"), ("low", "100"), ("0", "")] {
        for (command, params) in [
            ("data_graphic.define", json!({"name": "Flat", "items": [bar(min, max)]})),
            ("data_graphic.edit", json!({"name": "Bar", "items": [bar(min, max)]})),
            ("data_graphic.item", json!({"name": "Bar", "item": bar(min, max)})),
        ] {
            let e = s.execute(command, &params).expect_err(&format!("{command} {min} to {max} is refused")).to_string();
            assert!(e.contains("Value"), "{command} {min} to {max}: {e}");
            assert_eq!(snapshot(&s), before, "{command} {min} to {max}: a refusal changes nothing");
        }
    }
}

#[test]
fn a_ticked_progress_field_shows_its_bar_with_its_label_on_top_and_its_value_inside() {
    let mut s = blank_session();
    let a = progress_host(&mut s, "40");
    // What a tick in the Data Graphic Fields pane makes for a number field: a Data Bar item of the type's default style.
    define(&mut s, "Data Graphic 1", json!([{"type": "data_bar", "field": "{Progress}"}]));
    let steps = undo_steps(&s);
    give(&mut s, "Data Graphic 1", &[a]);
    assert_eq!(undo_steps(&s), steps + 1, "one undo step");
    assert_eq!(shape(&s, a).kind, ShapeType::Group);
    let member = only_member(&s, a);
    let (track, label, shown) = (the_part(&member, "track"), the_part(&member, "label"), the_part(&member, "tag"));
    assert_eq!(shown_text(&label), "Progress", "the label is the field's name");
    assert_eq!(shown_text(&shown), "40");
    close(points(&s, label.id), 8.0, "label size");
    close(points(&s, shown.id), 8.0, "value size");
    let (t, l, v) = (boxed(&s, track.id), boxed(&s, label.id), boxed(&s, shown.id));
    assert!(l.1 >= t.3 - 1.0e-9, "the label is on top of the bar: {l:?} over {t:?}");
    assert!(v.0 >= t.0 - 1.0e-9 && v.2 <= t.2 + 1.0e-9 && v.1 >= t.1 - 1.0e-9 && v.3 <= t.3 + 1.0e-9, "the value is inside the bar: {v:?} in {t:?}");
    close(filled(&s, a), 0.4, "40 of 0 to 100");
    // Far Right and Middle: the item stands right of the shape.
    close(boxed(&s, member.id).0, num(&s, a, "Width") + 0.0625, "the item's left edge a gap from the shape's right edge");
    check_session(&s).unwrap();
}

#[test]
fn a_progress_bars_label_and_value_go_where_its_details_say() {
    let mut s = blank_session();
    let a = progress_host(&mut s, "40");
    let bar = |details: Json| json!([{"type": "data_bar", "field": "{Progress}", "details": details}]);
    let boxes = |s: &mut Session, details: Json| {
        define(s, "Bar", bar(details));
        give(s, "Bar", &[a]);
        let member = only_member(s, a);
        let track = boxed(s, the_part(&member, "track").id);
        let label = part(&member, "label").map(|p| boxed(s, p.id));
        let shown = part(&member, "tag").map(|p| boxed(s, p.id));
        (track, label, shown)
    };
    // Whether a box is on that side of the bar: each box is left, bottom, right, top.
    type Side = fn((f64, f64, f64, f64), (f64, f64, f64, f64)) -> bool;
    let sides: [(&str, Side); 4] = [
        ("Top", |l, t| l.1 >= t.3 - 1.0e-9),
        ("Bottom", |l, t| l.3 <= t.1 + 1.0e-9),
        ("Left", |l, t| l.2 <= t.0 + 1.0e-9),
        ("Right", |l, t| l.0 >= t.2 - 1.0e-9),
    ];
    for (position, check) in sides {
        let (track, label, _) = boxes(&mut s, json!({"Label Position": position, "Value Position": "Interior"}));
        assert!(check(label.unwrap(), track), "label {position}: {label:?} {track:?}");
        let (track, _, shown) = boxes(&mut s, json!({"Label Position": "Not Shown", "Value Position": position}));
        assert!(check(shown.unwrap(), track), "value {position}: {shown:?} {track:?}");
    }
    // A label on the bar, alone in the middle of it, or sharing it with the value, the label at the left.
    let inside =
        |b: (f64, f64, f64, f64), t: (f64, f64, f64, f64)| b.0 >= t.0 - 1.0e-9 && b.2 <= t.2 + 1.0e-9 && b.1 >= t.1 - 1.0e-9 && b.3 <= t.3 + 1.0e-9;
    let (track, label, shown) = boxes(&mut s, json!({"Label Position": "Interior", "Value Position": "Not Shown"}));
    assert!(inside(label.unwrap(), track) && shown.is_none(), "label Interior: {label:?} {track:?}");
    let (track, label, shown) = boxes(&mut s, json!({"Label Position": "Interior", "Value Position": "Interior"}));
    let (label, shown) = (label.unwrap(), shown.unwrap());
    assert!(inside(label, track) && inside(shown, track) && label.2 <= shown.0 + 1.0e-9, "both Interior: {label:?} {shown:?} {track:?}");
    let (_, label, shown) = boxes(&mut s, json!({"Label Position": "Not Shown", "Value Position": "Not Shown"}));
    assert_eq!((label, shown), (None, None));
    // The label a person types, and a format for the value.
    define(&mut s, "Bar", bar(json!({"Label": "Done so far", "Value Format": "0.0", "Label Font Size": "12 pt", "Value Font Size": "10pt"})));
    give(&mut s, "Bar", &[a]);
    let member = only_member(&s, a);
    let (label, shown) = (the_part(&member, "label"), the_part(&member, "tag"));
    assert_eq!((shown_text(&label), shown_text(&shown)), ("Done so far".to_owned(), "40.0".to_owned()));
    close(points(&s, label.id), 12.0, "label size");
    close(points(&s, shown.id), 10.0, "value size");
    check_session(&s).unwrap();
}

// ----: Text callout -------------------------------------------------------------------------------------------------------

#[test]
fn a_text_callout_shows_the_value_with_its_label_left_of_it_at_8_points() {
    let mut s = blank_session();
    let a = with_fields(&mut s, json!([{"label": "Status", "name": "Status", "type": "string", "value": "On"}]));
    define(&mut s, "Callout", json!([{"type": "text", "field": "{Status}"}]));
    give(&mut s, "Callout", &[a]);
    let member = only_member(&s, a);
    let (label, shown) = (the_part(&member, "label"), the_part(&member, "tag"));
    assert_eq!(shown_text(&label), "Status", "the label is the field's name");
    assert_eq!(shown_text(&shown), "On");
    let (l, v) = (boxed(&s, label.id), boxed(&s, shown.id));
    assert!(l.2 <= v.0 + 1.0e-9, "the label is left of the value: {l:?} {v:?}");
    close(points(&s, label.id), 8.0, "label size");
    close(points(&s, shown.id), 8.0, "value size");
    // The defaults: a line along the bottom, and no fill.
    let border = the_part(&member, "border");
    assert_eq!(rows(&border).len(), 2, "one line");
    assert!(part(&member, "fill").is_none());
    check_session(&s).unwrap();
}

#[test]
fn a_value_change_redraws_the_items_in_the_same_undo_step() {
    let mut s = blank_session();
    let a = with_fields(
        &mut s,
        json!([
            {"label": "Status", "name": "Status", "type": "string", "value": "On"},
            {"label": "Progress", "name": "Progress", "type": "number", "value": "40"}
        ]),
    );
    define(
        &mut s,
        "All",
        json!([
            {"type": "text", "field": "{Status}"},
            {"type": "data_bar", "field": "{Progress}"},
            {"type": "icon_set", "style": "Colored shapes", "field": "{Status}", "rules": [
                {"operator": "equals", "operands": ["On"]}, {"operator": "equals", "operands": ["Off"]},
                {"operator": "not_used"}, {"operator": "not_used"}, {"operator": "not_used"}]}
        ]),
    );
    give(&mut s, "All", &[a]);
    let shown = |s: &Session| {
        let all = members(s, a);
        let callout = the_part(&all[0], "tag");
        let bar = the_part(&all[1], "tag");
        let icon = prop(s, icon_shape(&all[2]), "DisplayIcon");
        (shown_text(&callout), shown_text(&bar), icon)
    };
    assert_eq!(shown(&s), ("On".into(), "40".into(), "1".into()));
    let steps = undo_steps(&s);
    set(&mut s, a, "Status", "Off");
    assert_eq!(undo_steps(&s), steps + 1, "one undo step");
    assert_eq!(shown(&s), ("Off".into(), "40".into(), "2".into()));
    set(&mut s, a, "Progress", "90");
    assert_eq!(shown(&s), ("Off".into(), "90".into(), "2".into()));
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(shown(&s), ("On".into(), "40".into(), "1".into()), "undo puts the value and its pictures back together");
    check_session(&s).unwrap();
}

#[test]
fn a_text_callouts_details_say_where_its_label_goes_and_what_it_shows() {
    let mut s = blank_session();
    let a = with_fields(&mut s, json!([{"label": "Status", "name": "Status", "type": "string", "value": "On"}]));
    let drawn = |s: &mut Session, details: Json| {
        define(s, "Callout", json!([{"type": "text", "field": "{Status}", "details": details}]));
        give(s, "Callout", &[a]);
        only_member(s, a)
    };
    for (position, above) in [("Above Value", true), ("Below Value", false)] {
        let member = drawn(&mut s, json!({"Label Position": position}));
        let (l, v) = (boxed(&s, the_part(&member, "label").id), boxed(&s, the_part(&member, "tag").id));
        let ok = if above { l.1 >= v.3 - 1.0e-9 } else { l.3 <= v.1 + 1.0e-9 };
        assert!(ok, "{position}: {l:?} {v:?}");
    }
    // The five Label Positions the reference saves, Right of Value among them: the value left of the label.
    let member = drawn(&mut s, json!({"Label Position": "Right of Value"}));
    let (l, v) = (boxed(&s, the_part(&member, "label").id), boxed(&s, the_part(&member, "tag").id));
    assert!(v.2 <= l.0 + 1.0e-9, "Right of Value: the label is right of the value: {l:?} {v:?}");
    let member = drawn(&mut s, json!({"Label Position": "Not Shown"}));
    assert!(part(&member, "label").is_none() && part(&member, "tag").is_some());
    let member = drawn(&mut s, json!({"Show Value": "No"}));
    assert!(part(&member, "tag").is_none() && part(&member, "label").is_some());
    let member = drawn(&mut s, json!({"Label": "State", "Label Font Size": "11 pt", "Value Font Size": "14 pt"}));
    let (label, shown) = (the_part(&member, "label"), the_part(&member, "tag"));
    assert_eq!(shown_text(&label), "State");
    close(points(&s, label.id), 11.0, "label size");
    close(points(&s, shown.id), 14.0, "value size");
}

#[test]
fn a_text_callouts_border_fill_and_width_follow_its_details() {
    let mut s = blank_session();
    let a = with_fields(&mut s, json!([{"label": "Status", "name": "Status", "type": "string", "value": "On"}]));
    let drawn = |s: &mut Session, details: Json| {
        define(s, "Callout", json!([{"type": "text", "field": "{Status}", "details": details}]));
        give(s, "Callout", &[a]);
        only_member(s, a)
    };
    let member = drawn(&mut s, json!({"Border Type": "Outline", "Fill Type": "Filled"}));
    assert_eq!(rows(&the_part(&member, "border")).len(), 5, "a rectangle");
    let fill = the_part(&member, "fill");
    assert_eq!((num(&s, fill.id, "FillPattern"), txt(&s, fill.id, "FillForegnd")), (1.0, "#ffffff".to_owned()));
    let member = drawn(&mut s, json!({"Border Type": "None", "Fill Type": "None"}));
    assert!(part(&member, "border").is_none() && part(&member, "fill").is_none());
    // The default width is 1.25 inches, and a width is in inches, or in points where it says so.
    let wide = |s: &mut Session, width: Option<&str>| {
        let member = drawn(s, width.map_or_else(|| json!({}), |w| json!({"Callout Width": w})));
        num(s, member.id, "Width")
    };
    // A Text callout whose width is 0 is as wide as its shape and at least 1.25 in at Far Right.
    let least = num(&s, a, "Width").max(1.25);
    close(wide(&mut s, None), least, "default");
    close(wide(&mut s, Some("0")), least, "the default the reference saves");
    close(wide(&mut s, Some("2")), 2.0, "inches");
    close(wide(&mut s, Some("144 pt")), 2.0, "points");
    close(wide(&mut s, Some("3 in")), 3.0, "inches, said");
    check_session(&s).unwrap();
}

/// How far a Callout Offset moves its item on a drawing in US units, in inches: 1/8 in.
const OFFSET_US: f64 = 0.125;
/// How far a Callout Offset moves its item on a metric drawing, in inches: 3 mm.
const OFFSET_METRIC: f64 = 3.0 / 25.4;

/// A drawing whose page is metric: its scale is 1 mm to 1 mm.
fn metric_session() -> Session {
    let mut s = blank_session();
    run(&mut s, "page.scale", json!({"page": 1, "paper": 1, "paper_unit": "mm", "drawing": 1, "drawing_unit": "mm"}));
    s
}

/// What a Callout Offset of Left and Right does to a Text callout and a Progress bar at four places, on the drawing `s`: the item moves `step` inches that way.
#[track_caller]
fn a_callout_offset_moves_its_item(s: &mut Session, step: f64) {
    let a = with_fields(s, json!([{"label": "Status", "name": "Status", "type": "string", "value": "On"}]));
    let item = |horizontal: &str, offset: Option<&str>, kind: &str| {
        let details = offset.map_or_else(|| json!({}), |o| json!({"Callout Offset": o}));
        json!([{"type": kind, "field": "{Status}", "use_default_position": false, "horizontal": horizontal, "vertical": "middle", "details": details}])
    };
    let left_edge = |s: &mut Session, horizontal: &str, offset: Option<&str>, kind: &str| {
        define(s, "Off", item(horizontal, offset, kind));
        give(s, "Off", &[a]);
        boxed(s, only_member(s, a).id).0
    };
    // The way is the word's, on whichever side of the shape the item stands.
    for kind in ["text", "data_bar"] {
        for horizontal in ["far_left", "left", "center", "far_right"] {
            let unmoved = left_edge(s, horizontal, None, kind);
            for (offset, by) in [("None", 0.0), ("Left", -step), ("Right", step)] {
                close(left_edge(s, horizontal, Some(offset), kind), unmoved + by, &format!("{kind} {horizontal} {offset}"));
            }
        }
    }
    // An offset changed moves the item: it is not taken for a place a person chose.
    let right = left_edge(s, "far_right", Some("Right"), "text");
    run(s, "data_graphic.edit", json!({"name": "Off", "items": item("far_right", Some("Left"), "text")}));
    close(boxed(s, only_member(s, a).id).0, right - 2.0 * step, "the new offset");
    check_session(s).unwrap();
}

#[test]
fn a_callout_offset_of_left_or_right_moves_the_item_an_eighth_of_an_inch_that_way_on_a_us_drawing() {
    let mut s = blank_session();
    a_callout_offset_moves_its_item(&mut s, OFFSET_US);
}

#[test]
fn a_callout_offset_of_left_or_right_moves_the_item_3_mm_that_way_on_a_metric_drawing() {
    let mut s = metric_session();
    a_callout_offset_moves_its_item(&mut s, OFFSET_METRIC);
}

#[test]
fn the_amount_of_a_callout_offset_follows_the_units_of_the_page_it_is_drawn_on() {
    // The units are those of the page's scale (US unless its drawing scale, or else its page scale, shows a metric length): the same item moves 1/8 in on one page and 3 mm on the other.
    let mut s = blank_session();
    let a = with_fields(&mut s, json!([{"label": "Status", "name": "Status", "type": "string", "value": "On"}]));
    let item = |offset: &str| json!([{"type": "text", "field": "{Status}", "use_default_position": false, "horizontal": "far_right", "vertical": "middle", "details": {"Callout Offset": offset}}]);
    let left = |s: &mut Session, offset: &str| {
        define(s, "Off", item(offset));
        give(s, "Off", &[a]);
        boxed(s, only_member(s, a).id).0
    };
    let none = left(&mut s, "None");
    close(left(&mut s, "Right") - none, OFFSET_US, "a US page");
    // The page changes its units: a data graphic drawn again is moved by the new amount.
    run(&mut s, "page.scale", json!({"page": 1, "paper": 1, "paper_unit": "mm", "drawing": 1, "drawing_unit": "mm"}));
    define(&mut s, "Off", item("None"));
    give(&mut s, "Off", &[a]);
    let none = boxed(&s, only_member(&s, a).id).0;
    run(&mut s, "data_graphic.edit", json!({"name": "Off", "items": item("Right")}));
    close(boxed(&s, only_member(&s, a).id).0 - none, OFFSET_METRIC, "a metric page");
    check_session(&s).unwrap();
}

// ----: icon sets ---------------------------------------------------------------------------------------------------

/// Rules of the vector: red at 0, yellow between 1 and `top`, green at 100 or more, and two unused.
fn vector_rules(top: u32) -> Json {
    json!([
        {"operator": "equals", "operands": [0]},
        {"operator": "between", "operands": [1, top]},
        {"operator": "greater_than_or_equal_to", "operands": [100]},
        {"operator": "not_used"},
        {"operator": "not_used"}
    ])
}

fn icon_item(style: &str, field: &str, rules: Json) -> Json {
    json!({"type": "icon_set", "style": style, "field": field, "rules": rules})
}

#[test]
fn an_icon_set_shows_the_icon_of_the_first_rule_that_holds_and_none_when_none_does() {
    let mut s = blank_session();
    let a = progress_host(&mut s, "0");
    define(&mut s, "Signal", json!([icon_item("Colored shapes", "{Progress}", vector_rules(99))]));
    give(&mut s, "Signal", &[a]);
    for (value, icon) in [("0", 1), ("50", 2), ("100", 3), ("-5", 0), ("1", 2), ("99", 2), ("200", 3)] {
        set(&mut s, a, "Progress", value);
        assert_eq!(icon_of(&s, a), icon, "{value}");
    }
    set(&mut s, a, "Progress", "100");
    // The first rule that holds wins: 100 is now inside the second.
    define(&mut s, "Signal", json!([icon_item("Colored shapes", "{Progress}", vector_rules(100))]));
    assert_eq!(icon_of(&s, a), 2);
    check_session(&s).unwrap();
}

#[test]
fn each_of_the_14_built_sets_draws_its_own_master_and_the_set_not_built_draws_nothing() {
    for style in SETS {
        let mut s = blank_session();
        let a = progress_host(&mut s, "0");
        define(&mut s, "Set", json!([icon_item(style, "{Progress}", vector_rules(99))]));
        give(&mut s, "Set", &[a]);
        let member = only_member(&s, a);
        let master = member.master.unwrap_or_else(|| panic!("{style}: the icon is not made from a master"));
        let master = doc(&s).master(master).unwrap();
        assert_eq!(master.name.as_deref(), Some(style));
        // The icon keeps its paper size and stands right of the shape.
        let made = &master.shapes.get(0).unwrap().sheet;
        let wide = made.cell("Width").and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap();
        close(num(&s, member.id, "Width"), wide, style);
        close(boxed(&s, member.id).0, num(&s, a, "Width") + 0.0625, style);
        assert_eq!(icon_of(&s, a), 1, "{style}");
        set(&mut s, a, "Progress", "50");
        assert_eq!(icon_of(&s, a), 2, "{style}");
        check_session(&s).unwrap();
    }
}

/// The icon shown for a value of `field` against one rule: 1 where the rule holds, else 0.
fn holds(s: &mut Session, a: u32, field: &str, operator: &str, operands: Json) -> bool {
    let rules = json!([{"operator": operator, "operands": operands}, {"operator": "not_used"}, {"operator": "not_used"}, {"operator": "not_used"}, {"operator": "not_used"}]);
    define(s, "One", json!([icon_item("Flags", field, rules)]));
    give(s, "One", &[a]);
    icon_of(s, a) == 1
}

#[test]
fn the_eleven_operators_compare_numbers_as_numbers() {
    let mut s = blank_session();
    let a = progress_host(&mut s, "40");
    for (operator, operands, want) in [
        ("equals", json!([40]), true),
        ("equals", json!([41]), false),
        ("does_not_equal", json!([41]), true),
        ("does_not_equal", json!([40]), false),
        ("greater_than", json!([39]), true),
        ("greater_than", json!([40]), false),
        ("greater_than_or_equal_to", json!([40]), true),
        ("greater_than_or_equal_to", json!([41]), false),
        ("less_than", json!([41]), true),
        ("less_than", json!([40]), false),
        ("less_than_or_equal_to", json!([40]), true),
        ("less_than_or_equal_to", json!([39]), false),
        ("between", json!([40, 50]), true),
        ("between", json!([41, 50]), false),
        ("between", json!([50, 40]), false),
        ("not_between", json!([41, 50]), true),
        ("not_between", json!([40, 50]), false),
        ("contains", json!([4]), true),
        ("does_not_contain", json!([4]), false),
        ("does_not_contain", json!([7]), true),
    ] {
        assert_eq!(holds(&mut s, a, "{Progress}", operator, operands.clone()), want, "40 {operator} {operands}");
    }
    assert!(!holds(&mut s, a, "{Progress}", "not_used", json!([])));
}

#[test]
fn a_text_value_meets_only_the_equality_and_contains_operators() {
    let mut s = blank_session();
    let a = with_fields(&mut s, json!([{"label": "Owner", "name": "Owner", "type": "string", "value": "Ann"}]));
    for (operator, operands, want) in [
        ("equals", json!(["Ann"]), true),
        ("equals", json!(["ann"]), false),
        ("does_not_equal", json!(["Bo"]), true),
        ("does_not_equal", json!(["Ann"]), false),
        ("contains", json!(["nn"]), true),
        ("contains", json!(["zz"]), false),
        ("does_not_contain", json!(["zz"]), true),
        ("does_not_contain", json!(["nn"]), false),
        ("greater_than", json!([5]), false),
        ("greater_than_or_equal_to", json!([5]), false),
        ("less_than", json!([5]), false),
        ("less_than_or_equal_to", json!([5]), false),
        ("between", json!([1, 5]), false),
        ("not_between", json!([1, 5]), false),
    ] {
        assert_eq!(holds(&mut s, a, "{Owner}", operator, operands.clone()), want, "Ann {operator} {operands}");
    }
    // A number against a word is compared as text too.
    let b = progress_host(&mut s, "40");
    assert!(!holds(&mut s, b, "{Progress}", "greater_than", json!(["many"])));
    assert!(holds(&mut s, b, "{Progress}", "does_not_equal", json!(["many"])));
}

#[test]
fn an_operand_may_be_a_date_an_expression_or_another_field() {
    let mut s = blank_session();
    let a = with_fields(
        &mut s,
        json!([
            {"label": "Progress", "name": "Progress", "type": "number", "value": "40"},
            {"label": "Target", "name": "Target", "type": "number", "value": "40"},
            {"label": "Due", "name": "Due", "type": "date", "value": "2026-12-11"},
            {"label": "Blank", "name": "Blank", "type": "date"}
        ]),
    );
    let date = |text: &str| json!([{"kind": "date", "value": text}]);
    assert!(holds(&mut s, a, "{Due}", "equals", date("2026-12-11")));
    assert!(!holds(&mut s, a, "{Due}", "equals", date("2026-12-12")));
    assert!(holds(&mut s, a, "{Due}", "less_than", date("2026-12-12")));
    assert!(holds(&mut s, a, "{Due}", "between", json!([{"kind": "date", "value": "2026-12-01"}, {"kind": "date", "value": "2026-12-31"}])));
    assert!(!holds(&mut s, a, "{Blank}", "less_than", date("2026-12-12")), "a date never set is no day");
    let expression = |text: &str| json!([{"kind": "expression", "value": text}]);
    assert!(holds(&mut s, a, "{Progress}", "equals", expression("20+20")));
    assert!(!holds(&mut s, a, "{Progress}", "equals", expression("20+21")));
    // An expression that is none holds nothing.
    assert!(!holds(&mut s, a, "{Progress}", "equals", expression("(((")));
    // Another field, and a change of it is a change of the icon, in the same undo step.
    let field = json!([{"kind": "field", "value": "{Target}"}]);
    assert!(holds(&mut s, a, "{Progress}", "greater_than_or_equal_to", field));
    let steps = undo_steps(&s);
    set(&mut s, a, "Target", "60");
    assert_eq!(undo_steps(&s), steps + 1);
    assert_eq!(icon_of(&s, a), 0, "40 is now below the target");
    set(&mut s, a, "Progress", "70");
    assert_eq!(icon_of(&s, a), 1);
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(icon_of(&s, a), 1, "back to the target of 40");
    // A field the shape lacks holds nothing.
    assert!(!holds(&mut s, a, "{Progress}", "does_not_equal", json!([{"kind": "field", "value": "{Nothing}"}])));
    check_session(&s).unwrap();
}

#[test]
fn items_of_all_three_types_stand_one_under_another_and_come_off_together() {
    let mut s = blank_session();
    let a = with_fields(
        &mut s,
        json!([
            {"label": "Status", "name": "Status", "type": "string", "value": "On"},
            {"label": "Progress", "name": "Progress", "type": "number", "value": "40"}
        ]),
    );
    let before = shape(&s, a);
    define(
        &mut s,
        "All",
        json!([{"type": "text", "field": "{Status}"}, {"type": "data_bar", "field": "{Progress}"}, icon_item("Boxes", "{Progress}", vector_rules(99))]),
    );
    give(&mut s, "All", &[a]);
    let boxes: Vec<_> = members(&s, a).iter().map(|m| boxed(&s, m.id)).collect();
    assert_eq!(boxes.len(), 3);
    for pair in boxes.windows(2) {
        close(pair[0].1, pair[1].3, "each stands right under the one before it");
    }
    check_session(&s).unwrap();
    run(&mut s, "data_graphic.remove", json!({"ids": [a]}));
    assert!(shape(&s, a).children.is_empty());
    let left: Vec<_> = shape(&s, a)
        .sheet
        .sections
        .iter()
        .filter(|sec| sec.name.as_str() == "User")
        .flat_map(|sec| sec.rows.iter())
        .filter_map(|r| r.name.as_deref().map(str::to_owned))
        .filter(|n| n.starts_with("DiaCraft"))
        .collect();
    assert!(left.is_empty(), "no row of the data graphic stays: {left:?}");
    assert_eq!(shape(&s, a).sheet.sections.len(), before.sheet.sections.len());
    check_session(&s).unwrap();
}

#[test]
fn a_reopened_drawing_still_redraws_its_items() {
    let mut s = blank_session();
    let a = progress_host(&mut s, "0");
    define(&mut s, "Both", json!([{"type": "data_bar", "field": "{Progress}"}, icon_item("Faces", "{Progress}", vector_rules(99))]));
    give(&mut s, "Both", &[a]);
    let dir = Dir::new();
    let path = dir.path("types.diacraft");
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut again = blank_session();
    run(&mut again, "file.open", json!({"path": path}));
    set(&mut again, a, "Progress", "50");
    let all = members(&again, a);
    let bar = the_part(&all[0], "bar");
    close(rows(&bar)[1].1 / num(&again, bar.id, "Width"), 0.5, "the bar follows");
    assert_eq!(prop(&again, icon_shape(&all[1]), "DisplayIcon"), "2", "the icon follows");
    assert_eq!(shown_text(&the_part(&all[0], "tag")), "50");
    check_session(&again).unwrap();
}
