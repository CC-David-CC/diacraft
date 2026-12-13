//! The 24 Text styles of a data graphic item, through `Session::execute` as the control channel, the CLI and MCP
//! call the commands. The Details of each style, in their order, are those a measurement of the reference application read; the looks are DiaCraft's own, so what is checked of a
//! drawing is where it stands, that it stays inside its box, and that it shows what the Details say.

use diacraft_doc::{Shape, TextPart};
use diacraft_engine::Session;
use diacraft_engine::draw::data_graphic::definition;
use serde_json::{Value as Json, json};

use super::{doc, num, rows, shape, shown_text, user_of};
use crate::edit::drop_shape;
use crate::native_common::Dir;
use crate::{blank_session, check_session, run, snapshot};

/// A Details list: each row's caption and the value a new item has.
type List = &'static [(&'static str, &'static str)];

const SHOW: (&str, &str) = ("Show Value", "Yes");
const FORMAT: (&str, &str) = ("Value Format", "");
const SIZE: (&str, &str) = ("Value Font Size", "8 pt");
const LABEL: (&str, &str) = ("Label", "Default");
const LABEL_SIZE: (&str, &str) = ("Label Font Size", "8 pt");
const SMALL_LABEL: (&str, &str) = ("Label Font Size", "6 pt");
const OFFSET: (&str, &str) = ("Callout Offset", "None");
const WIDTH: (&str, &str) = ("Callout Width", "0");
const LENGTH: (&str, &str) = ("Value Length", "1");
const BESIDE: (&str, &str) = ("Label Position", "Left of Value");
const NO_LABEL: (&str, &str) = ("Label Position", "Not Shown");
const LINE: (&str, &str) = ("Border Type", "Bottom");
const NO_LINE: (&str, &str) = ("Border Type", "None");
const FILLED: (&str, &str) = ("Fill Type", "Filled");
const NOT_FILLED: (&str, &str) = ("Fill Type", "None");

const CALLOUT: List = &[SHOW, FORMAT, SIZE, BESIDE, LABEL, LABEL_SIZE, LINE, NOT_FILLED, OFFSET, WIDTH];
const CALLOUT_2: List = &[SHOW, FORMAT, SIZE, LABEL, LABEL_SIZE, OFFSET, WIDTH, BESIDE];
const CALLOUT_3: List = &[SHOW, FORMAT, SIZE, BESIDE, LABEL, LABEL_SIZE, NO_LINE, FILLED, OFFSET, WIDTH];
/// Mobile, Email, Phone, Location, Dollar, Euro, Date and Currency callout and Icon callout 1 to 4.
const PICTURE: List = &[SHOW, FORMAT, SIZE, LABEL, SMALL_LABEL, LINE, NOT_FILLED, OFFSET, WIDTH, NO_LABEL];
const TIME: List = &[SHOW, FORMAT, ("Value Font Size", "6"), LABEL, SMALL_LABEL, LINE, NOT_FILLED, OFFSET, WIDTH, NO_LABEL];
const VALUE_LABEL: List = &[SHOW, FORMAT, SIZE, LABEL, LABEL_SIZE, OFFSET, WIDTH, NO_LABEL];
const BUBBLE: List = &[SHOW, FORMAT, SIZE, LABEL, LABEL_SIZE, OFFSET, WIDTH, BESIDE, NO_LINE, FILLED];
/// Circle callout and Triangle callout.
const ROUND: List = &[FORMAT, SIZE, OFFSET, NO_LINE, FILLED, LENGTH];
const OVAL: List = &[FORMAT, SIZE, OFFSET, NO_LINE, FILLED, SHOW, BESIDE, LABEL, LABEL_SIZE, WIDTH];
const HEADING_1: List = &[FORMAT, SIZE, ("Horizontal Offset", "Left"), NO_LINE, FILLED, WIDTH, ("Vertical Offset", "Up")];
const HEADING_2: List = &[FORMAT, SIZE, ("Horizontal Offset", "None"), LINE, NOT_FILLED, WIDTH, ("Vertical Offset", "None")];
const HEADING_3: List = &[FORMAT, SIZE, ("Horizontal Offset", "None"), NO_LINE, FILLED, WIDTH, ("Vertical Offset", "None")];

/// The 24 styles of the reference, each with its Details.
const STYLES: [(&str, List); 24] = [
    ("Bubble callout", BUBBLE),
    ("Circle callout", ROUND),
    ("Currency callout", PICTURE),
    ("Date callout", PICTURE),
    ("Dollar callout", PICTURE),
    ("Email callout", PICTURE),
    ("Euro callout", PICTURE),
    ("Heading 1", HEADING_1),
    ("Heading 2", HEADING_2),
    ("Heading 3", HEADING_3),
    ("Icon callout 1", PICTURE),
    ("Icon callout 2", PICTURE),
    ("Icon callout 3", PICTURE),
    ("Icon callout 4", PICTURE),
    ("Location callout", PICTURE),
    ("Mobile callout", PICTURE),
    ("Oval callout", OVAL),
    ("Phone callout", PICTURE),
    ("Text callout", CALLOUT),
    ("Text callout 2", CALLOUT_2),
    ("Text callout 3", CALLOUT_3),
    ("Time callout", TIME),
    ("Triangle callout", ROUND),
    ("Value label", VALUE_LABEL),
];

/// How far an offset moves its item on a drawing in US units, in inches: 1/8 in.
const STEP: f64 = 0.125;
/// How far an offset moves its item on a metric drawing, in inches: 3 mm.
const STEP_METRIC: f64 = 3.0 / 25.4;

fn undo_steps(s: &Session) -> usize {
    snapshot(s).undo_steps
}

/// A rectangle with a text field Status of `On`.
fn host(s: &mut Session) -> u32 {
    let id = drop_shape(s, "rectangle", 3.0, 5.0);
    run(s, "shapedata.define", json!({"id": id, "fields": [{"label": "Status", "name": "Status", "type": "string", "value": "On"}]}));
    id
}

fn item(style: &str, details: Json) -> Json {
    json!({"type": "text", "field": "{Status}", "style": style, "details": details})
}

/// Defines the data graphic `Look` with one item of `style` and the `details`, and gives it to the shape.
fn give(s: &mut Session, id: u32, style: &str, details: Json) {
    run(s, "data_graphic.define", json!({"name": "Look", "items": [item(style, details)]}));
    run(s, "data_graphic.apply", json!({"graphic": "Look", "ids": [id]}));
}

/// The members of shape `host` that draw an item of its data graphic.
fn members(s: &Session, host: u32) -> Vec<Shape> {
    shape(s, host).children.iter().filter(|c| !c.del && user_of(c, "visDGCalloutItem").is_some()).map(|c| (**c).clone()).collect()
}

#[track_caller]
fn only_member(s: &Session, host: u32) -> Shape {
    let all = members(s, host);
    assert_eq!(all.len(), 1, "one member of shape {host}");
    all.into_iter().next().unwrap()
}

/// The shapes a member draws with.
fn parts_of(member: &Shape) -> Vec<Shape> {
    member.children.iter().filter(|c| !c.del).map(|c| (**c).clone()).collect()
}

fn part_name(part: &Shape) -> String {
    user_of(part, "DiaCraftPart").unwrap_or_default()
}

fn part(member: &Shape, name: &str) -> Option<Shape> {
    parts_of(member).into_iter().find(|p| part_name(p) == name)
}

/// The box of a shape in the frame of its parent: left, bottom, right, top.
fn boxed(s: &Session, id: u32) -> (f64, f64, f64, f64) {
    let (x, y, w, h) = (num(s, id, "PinX"), num(s, id, "PinY"), num(s, id, "Width"), num(s, id, "Height"));
    let (lx, ly) = (num(s, id, "LocPinX"), num(s, id, "LocPinY"));
    (x - lx, y - ly, x - lx + w, y - ly + h)
}

#[track_caller]
fn close(got: f64, want: f64, what: &str) {
    assert!((got - want).abs() < 1.0e-6, "{what}: {got}, wanted {want}");
}

/// The Details of the first item of the data graphic `Look`, in their order.
fn details(s: &Session) -> Vec<(String, String)> {
    definition::find(doc(s), "Look").expect("the data graphic").items[0].details.clone()
}

fn owned(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter().map(|(n, v)| ((*n).to_owned(), (*v).to_owned())).collect()
}

fn has(list: &[(&str, &str)], caption: &str) -> bool {
    list.iter().any(|(n, _)| *n == caption)
}

#[test]
fn every_text_style_starts_with_the_details_read_for_it_in_their_order() {
    assert_eq!(STYLES.iter().map(|(_, list)| list.len()).sum::<usize>(), 219, "the rows that were read");
    for (style, list) in STYLES {
        let mut s = blank_session();
        run(&mut s, "data_graphic.define", json!({"name": "Look", "items": []}));
        let steps = undo_steps(&s);
        run(&mut s, "data_graphic.item", json!({"name": "Look", "item": {"type": "text", "field": "{Status}", "style": style}}));
        assert_eq!(undo_steps(&s), steps + 1, "{style}: one undo step");
        assert_eq!(details(&s), owned(list), "{style}");
    }
}

/// Every shape a member draws with, and every corner of its outline, is inside the member's box.
fn check_inside(s: &Session, member: &Shape, style: &str) {
    let (wide, high) = (num(s, member.id, "Width"), num(s, member.id, "Height"));
    assert!(wide > 0.05 && wide < 20.0 && high > 0.05 && high < 20.0, "{style}: {wide} by {high}");
    for drawn in parts_of(member) {
        let (left, bottom, right, top) = boxed(s, drawn.id);
        let name = part_name(&drawn);
        let room = 1.0e-6;
        assert!(
            left >= -room && bottom >= -room && right <= wide + room && top <= high + room,
            "{style}: part {name} from {left},{bottom} to {right},{top} leaves the box {wide} by {high}"
        );
        for (kind, x, y) in rows(&drawn) {
            // An ellipse row holds its centre first, which is inside too.
            assert!(
                x >= -room && y >= -room && x <= right - left + room && y <= top - bottom + room,
                "{style}: a {kind} of part {name} at {x},{y} leaves it"
            );
        }
    }
}

/// The styles that show the field's name beside the value as they start.
const NAMED: [&str; 5] = ["Bubble callout", "Oval callout", "Text callout", "Text callout 2", "Text callout 3"];

#[test]
fn every_text_style_draws_its_value_inside_its_box_at_the_items_place() {
    for (style, _) in STYLES {
        let mut s = blank_session();
        let a = host(&mut s);
        run(&mut s, "data_graphic.define", json!({"name": "Look", "items": [{"type": "text", "field": "{Status}", "style": style}]}));
        let steps = undo_steps(&s);
        run(&mut s, "data_graphic.apply", json!({"graphic": "Look", "ids": [a]}));
        assert_eq!(undo_steps(&s), steps + 1, "{style}: one undo step");
        let member = only_member(&s, a);
        check_inside(&s, &member, style);
        let value = part(&member, "tag").unwrap_or_else(|| panic!("{style} shows no value"));
        assert_eq!(shown_text(&value), "On", "{style}");
        assert!(value.text.as_ref().is_some_and(|t| t.parts.iter().any(|p| matches!(p, TextPart::Fld { .. }))), "{style}: the value is a field");
        let label = part(&member, "label").map(|l| shown_text(&l));
        assert_eq!(label.as_deref(), NAMED.contains(&style).then_some("Status"), "{style}");
        // Far Right and Middle. Heading 1 starts moved 3 mm left and 3 mm up.
        let (across, up) = if style == "Heading 1" { (-STEP, STEP) } else { (0.0, 0.0) };
        let (left, bottom, _, top) = boxed(&s, member.id);
        close(left, num(&s, a, "Width") + 0.0625 + across, style);
        close((bottom + top) * 0.5, num(&s, a, "Height") * 0.5 + up, style);
        check_session(&s).unwrap();
    }
}

/// What a member draws, without its numbers of shapes: each part's name, box, outline, fill and line.
fn signature(s: &Session, member: &Shape) -> Vec<String> {
    let round = |n: f64| (n * 10_000.0).round() / 10_000.0;
    parts_of(member)
        .iter()
        .map(|p| {
            let (left, bottom, right, top) = boxed(s, p.id);
            let outline: Vec<String> = rows(p).iter().map(|(k, x, y)| format!("{k} {} {}", round(*x), round(*y))).collect();
            let fill = (num(s, p.id, "FillPattern") != 0.0).then(|| super::txt(s, p.id, "FillForegnd"));
            let line = (num(s, p.id, "LinePattern") != 0.0).then(|| (super::txt(s, p.id, "LineColor"), round(num(s, p.id, "LineWeight"))));
            format!("{} {} {} {} {} {outline:?} {fill:?} {line:?}", part_name(p), round(left), round(bottom), round(right), round(top))
        })
        .collect()
}

#[test]
fn no_two_text_styles_draw_the_same() {
    let mut seen: Vec<(&str, Vec<String>)> = Vec::new();
    for (style, _) in STYLES {
        let mut s = blank_session();
        let a = host(&mut s);
        // The same settings for all, so that what differs is the drawing.
        give(&mut s, a, style, json!({"Value Font Size": "8 pt", "Border Type": "Bottom", "Fill Type": "Filled"}));
        let drawn = signature(&s, &only_member(&s, a));
        if let Some((other, _)) = seen.iter().find(|(_, held)| *held == drawn) {
            panic!("{style} draws what {other} draws");
        }
        seen.push((style, drawn));
    }
}

#[test]
fn the_label_and_value_settings_of_a_text_style_do_what_its_rows_say() {
    for (style, list) in STYLES.into_iter().filter(|(_, list)| has(list, "Show Value")) {
        let mut s = blank_session();
        let a = host(&mut s);
        give(&mut s, a, style, json!({"Label Position": "Above Value", "Label": "State"}));
        let member = only_member(&s, a);
        check_inside(&s, &member, style);
        let (label, value) = (part(&member, "label").unwrap_or_else(|| panic!("{style}: no label")), part(&member, "tag").unwrap());
        assert_eq!(shown_text(&label), "State", "{style}");
        assert!(boxed(&s, label.id).1 >= boxed(&s, value.id).3 - 1.0e-6, "{style}: the label is above the value");
        give(&mut s, a, style, json!({"Show Value": "No", "Label Position": "Left of Value"}));
        let member = only_member(&s, a);
        assert!(part(&member, "tag").is_none(), "{style}: the value is not shown");
        assert_eq!(part(&member, "label").map(|l| shown_text(&l)).as_deref(), Some("Status"), "{style}");
        assert!(has(list, "Label"), "{style}");
    }
}

#[test]
fn a_callout_width_and_a_callout_offset_size_and_move_a_style_that_lists_them() {
    for (style, list) in STYLES {
        let mut s = blank_session();
        let a = host(&mut s);
        if has(list, "Callout Width") {
            give(&mut s, a, style, json!({}));
            // A Text callout is as wide as its shape, and at least 1.25 in at Far Right; every other style keeps 1.25 in.
            let want = if style == "Text callout" { num(&s, a, "Width").max(1.25) } else { 1.25 };
            close(num(&s, only_member(&s, a).id, "Width"), want, &format!("{style} with a width of 0"));
            give(&mut s, a, style, json!({"Callout Width": "2"}));
            let member = only_member(&s, a);
            close(num(&s, member.id, "Width"), 2.0, style);
            check_inside(&s, &member, style);
        }
        if has(list, "Callout Offset") {
            for (word, across) in [("Left", -STEP), ("Right", STEP), ("None", 0.0)] {
                give(&mut s, a, style, json!({"Callout Offset": word}));
                close(boxed(&s, only_member(&s, a).id).0, num(&s, a, "Width") + 0.0625 + across, &format!("{style} {word}"));
            }
        }
        check_session(&s).unwrap();
    }
}

#[test]
fn every_offset_of_a_text_style_is_3_mm_on_a_metric_drawing() {
    for (style, list) in STYLES {
        let mut s = blank_session();
        run(&mut s, "page.scale", json!({"page": 1, "paper": 1, "paper_unit": "mm", "drawing": 1, "drawing_unit": "mm"}));
        let a = host(&mut s);
        if has(list, "Callout Offset") {
            for (word, across) in [("Left", -STEP_METRIC), ("Right", STEP_METRIC), ("None", 0.0)] {
                give(&mut s, a, style, json!({"Callout Offset": word}));
                close(boxed(&s, only_member(&s, a).id).0, num(&s, a, "Width") + 0.0625 + across, &format!("{style} {word}"));
            }
        }
        if has(list, "Horizontal Offset") {
            for (across, up, x, y) in
                [("Right", "Down", STEP_METRIC, -STEP_METRIC), ("Left", "Up", -STEP_METRIC, STEP_METRIC), ("None", "None", 0.0, 0.0)]
            {
                give(&mut s, a, style, json!({"Horizontal Offset": across, "Vertical Offset": up}));
                let (left, bottom, _, top) = boxed(&s, only_member(&s, a).id);
                close(left, num(&s, a, "Width") + 0.0625 + x, &format!("{style} {across}"));
                close((bottom + top) * 0.5, num(&s, a, "Height") * 0.5 + y, &format!("{style} {up}"));
            }
        }
        check_session(&s).unwrap();
    }
}

#[test]
fn a_heading_moves_by_its_horizontal_and_vertical_offsets_each_change_one_undo_step() {
    for style in ["Heading 1", "Heading 2", "Heading 3"] {
        let mut s = blank_session();
        let a = host(&mut s);
        give(&mut s, a, style, json!({"Horizontal Offset": "None", "Vertical Offset": "None"}));
        let place = |s: &Session| {
            let (left, bottom, _, top) = boxed(s, only_member(s, a).id);
            (left - num(s, a, "Width") - 0.0625, (bottom + top) * 0.5 - num(s, a, "Height") * 0.5)
        };
        close(place(&s).0, 0.0, style);
        close(place(&s).1, 0.0, style);
        for (across, up, x, y) in [("Right", "Down", STEP, -STEP), ("Left", "Up", -STEP, STEP), ("None", "None", 0.0, 0.0)] {
            let steps = undo_steps(&s);
            let changed = item(style, json!({"Horizontal Offset": across, "Vertical Offset": up}));
            run(&mut s, "data_graphic.item", json!({"name": "Look", "index": 1, "item": changed}));
            assert_eq!(undo_steps(&s), steps + 1, "{style} {across} {up}");
            close(place(&s).0, x, &format!("{style} {across}"));
            close(place(&s).1, y, &format!("{style} {up}"));
        }
        // The item follows its shape with its offsets: a wider and higher shape takes it along.
        run(&mut s, "data_graphic.item", json!({"name": "Look", "index": 1, "item": item(style, json!({"Vertical Offset": "Up"}))}));
        run(&mut s, "shape.resize", json!({"id": a, "x": 2.0, "y": 4.0, "width": 3.0, "height": 2.0}));
        close(place(&s).1, STEP, &format!("{style} after a resize"));
        check_session(&s).unwrap();
    }
}

#[test]
fn a_value_length_makes_a_circle_or_a_triangle_that_many_times_as_wide() {
    for style in ["Circle callout", "Triangle callout"] {
        let mut s = blank_session();
        let a = host(&mut s);
        let sized = |s: &mut Session, length: &str| {
            give(s, a, style, json!({"Value Length": length}));
            let member = only_member(s, a);
            check_inside(s, &member, style);
            (num(s, member.id, "Width"), num(s, member.id, "Height"))
        };
        let one = sized(&mut s, "1");
        let three = sized(&mut s, "3");
        close(three.0, one.0 * 3.0, style);
        close(three.1, one.1, style);
        // A length that is no number, or one below 1, is 1; one above 10 is 10.
        for (length, times) in [("long", 1.0), ("0", 1.0), ("-4", 1.0), ("400", 10.0)] {
            close(sized(&mut s, length).0, one.0 * times, length);
        }
    }
}

#[test]
fn the_border_and_the_fill_of_a_text_style_are_drawn_as_its_details_say() {
    for (style, _) in STYLES.into_iter().filter(|(_, list)| has(list, "Border Type")) {
        let mut s = blank_session();
        let a = host(&mut s);
        let painted = |s: &mut Session, border: &str, fill: &str| {
            give(s, a, style, json!({"Border Type": border, "Fill Type": fill}));
            let member = only_member(s, a);
            check_inside(s, &member, style);
            signature(s, &member)
        };
        let bare = painted(&mut s, "None", "None");
        for (border, fill) in [("Bottom", "None"), ("Outline", "None"), ("None", "Filled")] {
            assert_ne!(painted(&mut s, border, fill), bare, "{style}: {border} {fill} shows");
        }
        assert_ne!(painted(&mut s, "Bottom", "None"), painted(&mut s, "Outline", "None"), "{style}");
    }
}

#[test]
fn choosing_another_text_style_redraws_in_one_undo_step_and_undo_brings_the_first_back() {
    let mut s = blank_session();
    let a = host(&mut s);
    give(&mut s, a, "Text callout", json!({}));
    let first = signature(&s, &only_member(&s, a));
    let steps = undo_steps(&s);
    run(&mut s, "data_graphic.item", json!({"name": "Look", "index": 1, "item": {"type": "text", "field": "{Status}", "style": "bubble callout"}}));
    assert_eq!(undo_steps(&s), steps + 1);
    let member = only_member(&s, a);
    let master = member.master.and_then(|id| doc(&s).master(id)).and_then(|m| m.name_u.clone());
    assert_eq!(master.as_deref(), Some("Bubble callout"));
    assert_ne!(signature(&s, &member), first);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(signature(&s, &only_member(&s, a)), first);
    check_session(&s).unwrap();
}

#[test]
fn a_heading_style_is_a_heading_in_the_drawing_and_the_others_are_text_callouts() {
    let mut s = blank_session();
    let items: Vec<Json> = STYLES.iter().map(|(style, _)| json!({"type": "text", "field": "{Status}", "style": style})).collect();
    run(&mut s, "data_graphic.define", json!({"name": "Look", "items": items}));
    let found = definition::find(doc(&s), "Look").unwrap();
    for ((style, _), held) in STYLES.iter().zip(&found.items) {
        assert_eq!(held.type_number(), if style.starts_with("Heading ") { 6 } else { 3 }, "{style}");
        let master = doc(&s).masters.iter().find(|m| m.name_u.as_deref() == Some(*style)).unwrap_or_else(|| panic!("no master {style}"));
        let top = master.shapes.get(0).unwrap();
        let kind = if style.starts_with("Heading ") { "Heading" } else { "Text Callout" };
        assert_eq!(user_of(top, "msvCalloutType").as_deref(), Some(kind), "{style}");
        assert!(!top.children.is_empty(), "{style}: its master holds the drawing");
    }
}

/// Three styles with a setting of their own changed, the rest as they start: what a drawing of every Text style is made from.
const CHANGED: [(&str, &str, &str); 3] =
    [("Bubble callout", "Fill Type", "None"), ("Circle callout", "Value Length", "3"), ("Heading 1", "Vertical Offset", "Down")];

/// The list of a style as it starts, with the one change of `CHANGED` for it.
fn expected(style: &str, list: &[(&str, &str)]) -> Vec<(String, String)> {
    let mut got = owned(list);
    for (name, caption, value) in CHANGED {
        if name == style {
            got.iter_mut().filter(|(c, _)| c == caption).for_each(|(_, v)| *v = value.to_owned());
        }
    }
    got
}

#[test]
fn every_text_style_comes_back_from_a_diacraft_and_from_a_vsdx_file_with_its_details_and_its_drawing() {
    let dir = Dir::new();
    for name in ["styles.diacraft", "styles.vsdx"] {
        let mut s = blank_session();
        let a = host(&mut s);
        let items: Vec<Json> = STYLES
            .iter()
            .map(|(style, _)| {
                let changed: serde_json::Map<String, Json> =
                    CHANGED.iter().filter(|(n, _, _)| n == style).map(|(_, caption, value)| ((*caption).to_owned(), json!(value))).collect();
                item(style, Json::Object(changed))
            })
            .collect();
        run(&mut s, "data_graphic.define", json!({"name": "Look", "items": items}));
        run(&mut s, "data_graphic.apply", json!({"graphic": "Look", "ids": [a]}));
        let before = members(&s, a);
        assert_eq!(before.len(), 24, "{name}");
        let drawn: Vec<Vec<String>> = before.iter().map(|m| signature(&s, m)).collect();
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut opened = blank_session();
        run(&mut opened, "file.open", json!({"path": path}));
        check_session(&opened).unwrap();
        let found = definition::find(doc(&opened), "Look").expect("the data graphic");
        assert_eq!(found.items.len(), 24, "{name}");
        for ((style, list), held) in STYLES.iter().zip(&found.items) {
            assert_eq!(held.style, *style, "{name}");
            assert_eq!(held.details, expected(style, list), "{name}: {style}");
        }
        let after = members(&opened, a);
        assert_eq!(after.len(), 24, "{name}");
        let again: Vec<Vec<String>> = after.iter().map(|m| signature(&opened, m)).collect();
        assert_eq!(again, drawn, "{name}: each style draws as it did");
    }
}
