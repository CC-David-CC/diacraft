//! The thirteen Data Bar styles of a data graphic item: the Details each lists, as a measurement read them,
//! and what each draws. Through `Session::execute` as the control channel, the CLI and MCP call the commands.

use diacraft_doc::{CellAddr, RowKey, Shape};
use diacraft_engine::Session;
use diacraft_engine::draw::data_graphic::definition;
use serde_json::{Value as Json, json};

use super::{doc, num, shape, shown_text, user_of, value};
use crate::edit::drop_shape;
use crate::{blank_session, check_session, run, snapshot};

/// The row a member of a data graphic says it is one by.
const ITEM_ROW: &str = "visDGCalloutItem";
/// The row that says which part of an item a shape is.
const PART_ROW: &str = "DiaCraftPart";

/// The thirteen styles of the reference, in the order the Style list offers them.
const STYLES: [&str; 13] = [
    "Data bar 1",
    "Data bar 2",
    "Data bar 3",
    "Data bar 4",
    "Multi-bar graph",
    "People rating",
    "Progress bar",
    "Progress circle",
    "Speedometer",
    "Stacked bar 1",
    "Stacked bar 2",
    "Star rating",
    "Thermometer",
];

/// The styles that draw more than one value.
const SEVERAL: [&str; 5] = ["Multi-bar graph", "People rating", "Stacked bar 1", "Stacked bar 2", "Thermometer"];

/// The styles whose size is a Callout Height; the others have a Callout Width.
const BY_HEIGHT: [&str; 4] = ["Progress circle", "Thermometer", "Multi-bar graph", "Stacked bar 2"];

type Rows = &'static [(&'static str, &'static str)];

/// The Details of each style, in the order listed, as the model holds them. The measurement read `[Default]` where the model says `Default` and `8pt` where it says `8 pt`.
fn reading(style: &str) -> Rows {
    const PROGRESS: Rows = &[
        ("Minimum Value", "0"),
        ("Maximum Value", "100"),
        ("Value Position", "Interior"),
        ("Value Format", ""),
        ("Value Font Size", "8 pt"),
        ("Label Position", "Top"),
        ("Label", "Default"),
        ("Label Font Size", "8 pt"),
        ("Callout Offset", "None"),
        ("Callout Width", "0"),
    ];
    const BAR_1: Rows = &[
        ("Minimum Value", "0"),
        ("Maximum Value", "100"),
        ("Value Format", ""),
        ("Value Font Size", "8 pt"),
        ("Label", "Default"),
        ("Label Font Size", "8 pt"),
        ("Callout Offset", "None"),
        ("Callout Width", "0"),
        ("Value Position", "Interior"),
        ("Label Position", "Top"),
    ];
    const BAR_2: Rows = &[
        ("Minimum Value", "0"),
        ("Maximum Value", "100"),
        ("Value Format", ""),
        ("Value Font Size", "14 pt"),
        ("Label", "Default"),
        ("Label Font Size", "6 pt"),
        ("Value Position", "Left"),
        ("Label Position", "Left"),
        ("Callout Offset", "None"),
        ("Callout Width", "0"),
    ];
    const BAR_3: Rows = &[
        ("Minimum Value", "0"),
        ("Maximum Value", "100"),
        ("Value Format", ""),
        ("Value Font Size", "6 pt"),
        ("Label", "Default"),
        ("Label Font Size", "6 pt"),
        ("Callout Offset", "None"),
        ("Callout Width", "0"),
        ("Value Position", "Interior"),
        ("Label Position", "Left"),
    ];
    const BAR_4: Rows = &[
        ("Minimum Value", "0"),
        ("Maximum Value", "100"),
        ("Value Format", ""),
        ("Value Font Size", "8 pt"),
        ("Label", "Default"),
        ("Label Font Size", "8 pt"),
        ("Callout Offset", "None"),
        ("Callout Width", "0"),
        ("Label Position", "Top"),
        ("Value Position", "Not Shown"),
    ];
    const CIRCLE: Rows = &[
        ("Minimum Value", "0"),
        ("Maximum Value", "100"),
        ("Value Format", ""),
        ("Value Font Size", "8 pt"),
        ("Label", "Default"),
        ("Label Font Size", "8 pt"),
        ("Label Position", "Bottom"),
        ("Value Position", "Right"),
        ("Callout Offset", "None"),
        ("Callout Height", "0"),
    ];
    const PEOPLE: Rows = &[
        ("Value Format", ""),
        ("Value Font Size", "8 pt"),
        ("Label Font Size", "8 pt"),
        ("Callout Offset", "None"),
        ("Label 1", "Default"),
        ("Field 2", "[Not used]"),
        ("Label 2", "Default"),
        ("Field 3", "[Not used]"),
        ("Label 3", "Default"),
        ("Field 4", "[Not used]"),
        ("Label 4", "Default"),
        ("Field 5", "[Not used]"),
        ("Label 5", "Default"),
        ("Value Position", "Interior"),
        ("Label Position", "Not Shown"),
        ("Callout Width", "0"),
    ];
    const THERMOMETER: Rows = &[
        ("Value Format", ""),
        ("Value Font Size", "8 pt"),
        ("Label Font Size", "8 pt"),
        ("Label 1", "Default"),
        ("Field 2", "[Not used]"),
        ("Label 2", "Default"),
        ("Field 3", "[Not used]"),
        ("Label 3", "Default"),
        ("Field 4", "[Not used]"),
        ("Label 4", "Default"),
        ("Field 5", "[Not used]"),
        ("Label 5", "Default"),
        ("Value Position", "Interior"),
        ("Label Position", "Not Shown"),
        ("Callout Offset", "None"),
        ("Callout Height", "0"),
    ];
    const STARS: Rows = &[
        ("Minimum Value", "0"),
        ("Maximum Value", "100"),
        ("Value Format", ""),
        ("Value Font Size", "8 pt"),
        ("Label", "Default"),
        ("Label Font Size", "8 pt"),
        ("Callout Offset", "None"),
        ("Callout Width", "0"),
        ("Value Position", "Not Shown"),
        ("Label Position", "Top"),
    ];
    const GRAPH: Rows = &[
        ("Minimum Value", "0"),
        ("Maximum Value", "100"),
        ("Value Format", ""),
        ("Value Font Size", "8 pt"),
        ("Label Font Size", "8 pt"),
        ("Callout Height", "0"),
        ("Value Position", "Interior"),
        ("Label Position", "Not Shown"),
        ("Callout Offset", "None"),
        ("Label 1", "Default"),
        ("Field 2", "[Not used]"),
        ("Label 2", "Default"),
        ("Field 3", "[Not used]"),
        ("Label 3", "Default"),
        ("Field 4", "[Not used]"),
        ("Label 4", "Default"),
        ("Field 5", "[Not used]"),
        ("Label 5", "Default"),
    ];
    match style {
        "Progress bar" => PROGRESS,
        "Data bar 1" | "Speedometer" => BAR_1,
        "Data bar 2" => BAR_2,
        "Data bar 3" => BAR_3,
        "Data bar 4" => BAR_4,
        "Progress circle" => CIRCLE,
        "Star rating" => STARS,
        "Multi-bar graph" => GRAPH,
        "People rating" | "Stacked bar 1" => PEOPLE,
        "Thermometer" | "Stacked bar 2" => THERMOMETER,
        other => panic!("no reading of {other}"),
    }
}

/// A rectangle with the number fields Progress, Cost and Load, 21, 42 and 63.
fn host(s: &mut Session) -> u32 {
    let id = drop_shape(s, "rectangle", 3.0, 5.0);
    run(
        s,
        "shapedata.define",
        json!({"id": id, "fields": [
            {"label": "Progress", "name": "Progress", "type": "number", "value": "21", "sort_key": "1"},
            {"label": "Cost", "name": "Cost", "type": "number", "value": "42", "sort_key": "2"},
            {"label": "Load", "name": "Load", "type": "number", "value": "63", "sort_key": "3"}
        ]}),
    );
    id
}

/// An item of a data bar of `style` on Progress, with `details`.
fn bar(style: &str, details: Json) -> Json {
    json!({"type": "data_bar", "field": "{Progress}", "style": style, "details": details})
}

/// A data graphic called Bars of the one item, given to the shape.
fn give(s: &mut Session, id: u32, item: Json) {
    run(s, "data_graphic.define", json!({"name": "Bars", "items": [item]}));
    run(s, "data_graphic.apply", json!({"graphic": "Bars", "ids": [id]}));
}

/// The one shape that draws the data graphic of shape `host`.
#[track_caller]
fn member(s: &Session, host: u32) -> Shape {
    let found: Vec<Shape> = shape(s, host).children.iter().filter(|c| user_of(c, ITEM_ROW).is_some()).map(|c| (**c).clone()).collect();
    assert_eq!(found.len(), 1, "one member of shape {host}");
    found.into_iter().next().unwrap()
}

fn part_named(member: &Shape, name: &str) -> Option<Shape> {
    member.children.iter().find(|c| user_of(c, PART_ROW).as_deref() == Some(name)).map(|c| (**c).clone())
}

#[track_caller]
fn the_part(member: &Shape, name: &str) -> Shape {
    part_named(member, name).unwrap_or_else(|| {
        let names: Vec<_> = member.children.iter().filter_map(|c| user_of(c, PART_ROW)).collect();
        panic!("member {} has no part {name}: {names:?}", member.id)
    })
}

/// A `User` cell of a shape as a number.
#[track_caller]
fn user_number(s: &Session, id: u32, row: &str) -> f64 {
    value(s, 1, id, &CellAddr::in_row("User", None, RowKey::name(row), "Value"))
        .and_then(|v| v.number())
        .unwrap_or_else(|| panic!("no User.{row} on {id}"))
}

#[track_caller]
fn close(got: f64, want: f64, what: &str) {
    assert!((got - want).abs() < 1.0e-6, "{what}: {got}, wanted {want}");
}

/// Left, bottom, right and top of a shape in the frame of its parent.
fn boxed(s: &Session, id: u32) -> (f64, f64, f64, f64) {
    let (x, y, w, h) = (num(s, id, "PinX"), num(s, id, "PinY"), num(s, id, "Width"), num(s, id, "Height"));
    let (lx, ly) = (num(s, id, "LocPinX"), num(s, id, "LocPinY"));
    (x - lx, y - ly, x - lx + w, y - ly + h)
}

/// Whether the geometry of a shape is not drawn.
fn hidden(s: &Session, id: u32) -> bool {
    let part = shape(s, id);
    let geometry = part.sheet.sections.iter().find(|sec| sec.name.as_str() == "Geometry").unwrap_or_else(|| panic!("{id} has no geometry"));
    geometry.cells.get("NoShow").and_then(|c| c.value.as_ref()).and_then(|v| v.number()).is_some_and(|n| n != 0.0)
}

/// How many of the pieces `fill<value>-<n>` of a member are drawn.
fn filled_pieces(s: &Session, member: &Shape, value: usize) -> usize {
    let head = format!("fill{value}-");
    let pieces: Vec<u32> = member.children.iter().filter(|c| user_of(c, PART_ROW).is_some_and(|p| p.starts_with(&head))).map(|c| c.id).collect();
    assert!(!pieces.is_empty(), "no pieces {head}");
    pieces.into_iter().filter(|id| !hidden(s, *id)).count()
}

/// Checks that every part of `member` lies in the member's box and every corner of a part in the part's box.
#[track_caller]
fn inside_its_box(s: &Session, member: &Shape, style: &str) {
    let (width, height) = (num(s, member.id, "Width"), num(s, member.id, "Height"));
    assert!(width > 0.05 && height > 0.05, "{style}: a box of {width} by {height}");
    assert!(member.children.len() >= 2, "{style} draws something");
    let tolerance = 1.0e-6;
    for child in member.children.iter().filter(|c| !c.del) {
        let name = user_of(child, PART_ROW).unwrap_or_default();
        let (left, bottom, right, top) = boxed(s, child.id);
        assert!(
            left >= -tolerance && bottom >= -tolerance && right <= width + tolerance && top <= height + tolerance,
            "{style}: part {name} ({left} {bottom} {right} {top}) is not in {width} by {height}"
        );
        let (w, h) = (right - left, top - bottom);
        let Some(geometry) = child.sheet.sections.iter().find(|sec| sec.name.as_str() == "Geometry") else { continue };
        for row in &geometry.rows {
            let cell = |n: &str| row.cells.get(n).and_then(|c| c.value.as_ref()).and_then(|v| v.number());
            // The points of a row: where it goes, and the point an arc passes through or the ends of an ellipse's axes.
            let points: &[(&str, &str)] = match row.row_type.as_deref() {
                Some("EllipticalArcTo") => &[("X", "Y"), ("A", "B")],
                Some("Ellipse") => &[("X", "Y"), ("A", "B"), ("C", "D")],
                _ => &[("X", "Y")],
            };
            for (x, y) in points {
                let (x, y) = (cell(x).unwrap(), cell(y).unwrap());
                assert!(
                    x >= -tolerance && x <= w + tolerance && y >= -tolerance && y <= h + tolerance,
                    "{style}: part {name} has a corner at ({x}, {y}) outside its box of {w} by {h}"
                );
            }
        }
    }
}

// ---- the Details of each style ------------------------------------------------------------------------------------------------

#[test]
fn each_data_bar_style_lists_the_details_read_of_it_in_order() {
    let mut s = blank_session();
    host(&mut s);
    run(&mut s, "data_graphic.define", json!({"name": "Bars", "items": []}));
    for style in STYLES {
        run(&mut s, "data_graphic.item", json!({"name": "Bars", "item": {"type": "data_bar", "field": "{Progress}", "style": style}}));
        let held = definition::find(doc(&s), "Bars").unwrap();
        let item = held.items.last().unwrap();
        assert_eq!(item.style, style);
        let got: Vec<(&str, &str)> = item.details.iter().map(|(n, v)| (n.as_str(), v.as_str())).collect();
        assert_eq!(got, reading(style), "{style}");
    }
}

// ---- what each style draws ------------------------------------------------------------------------------------------------

#[test]
fn each_data_bar_style_draws_inside_its_item_box_at_the_places() {
    for style in STYLES {
        let mut s = blank_session();
        let a = host(&mut s);
        // Every value of a style that draws several, so that the biggest drawing is checked.
        let several = SEVERAL.contains(&style);
        let details = if several { json!({"Field 2": "{Cost}", "Field 3": "{Load}", "Field 4": "{Cost}", "Field 5": "{Load}"}) } else { json!({}) };
        give(&mut s, a, bar(style, details.clone()));
        let item = member(&s, a);
        inside_its_box(&s, &item, style);
        // Far Right and Middle: the item's left edge the page's gap from the shape's right edge, its middle on the shape's.
        let (left, bottom, _, top) = boxed(&s, item.id);
        close(left, num(&s, a, "Width") + 0.0625, &format!("{style}: Far Right"));
        close((bottom + top) / 2.0, num(&s, a, "Height") / 2.0, &format!("{style}: Middle"));
        // Left, above the shape.
        let mut placed = bar(style, details);
        placed["horizontal"] = json!("left");
        placed["vertical"] = json!("above");
        give(&mut s, a, placed);
        let item = member(&s, a);
        let (left, bottom, _, _) = boxed(&s, item.id);
        close(left, 0.0, &format!("{style}: Left"));
        close(bottom, num(&s, a, "Height") + 0.0625, &format!("{style}: Above Shape"));
        inside_its_box(&s, &item, style);
        check_session(&s).unwrap();
    }
}

#[test]
fn each_data_bar_style_follows_its_value_and_holds_it_between_the_ends() {
    for style in STYLES {
        let mut s = blank_session();
        let a = host(&mut s);
        give(&mut s, a, bar(style, json!({"Label Position": "Top", "Value Position": "Right"})));
        let item = member(&s, a);
        close(user_number(&s, item.id, "DataFraction"), 0.21, style);
        assert_eq!(shown_text(&the_part(&item, "tag")), "21", "{style}: the value in words");
        assert_eq!(shown_text(&the_part(&item, "label")), "Progress", "{style}: the label is the field's name");
        for (typed, share) in [("120", 1.0), ("-5", 0.0), ("50", 0.5)] {
            let steps = snapshot(&s).undo_steps;
            run(&mut s, "shapedata.set", json!({"id": a, "row": "Progress", "value": typed}));
            assert_eq!(snapshot(&s).undo_steps, steps + 1, "{style}: one undo step");
            let item = member(&s, a);
            close(user_number(&s, item.id, "DataFraction"), share, &format!("{style} at {typed}"));
            assert_eq!(shown_text(&the_part(&item, "tag")), typed, "{style}: the words follow");
        }
        check_session(&s).unwrap();
    }
}

#[test]
fn a_data_bar_draws_its_value_in_its_own_way() {
    // The five ratings of a value of 21, 63, 100 and 0: the whole pieces it fills, rounded to the nearest. Data bar 3 has ten.
    for (style, of_ten) in [("People rating", false), ("Star rating", false), ("Data bar 3", true)] {
        let mut s = blank_session();
        let a = host(&mut s);
        give(&mut s, a, bar(style, json!({})));
        for (typed, five, ten) in [("21", 1, 2), ("63", 3, 6), ("100", 5, 10), ("0", 0, 0), ("-5", 0, 0)] {
            run(&mut s, "shapedata.set", json!({"id": a, "row": "Progress", "value": typed}));
            let item = member(&s, a);
            assert_eq!(filled_pieces(&s, &item, 1), if of_ten { ten } else { five }, "{style} at {typed}");
        }
        check_session(&s).unwrap();
    }
    // A bar from the left: as long as the share of the box.
    for style in ["Data bar 1", "Data bar 2"] {
        let mut s = blank_session();
        let a = host(&mut s);
        give(&mut s, a, bar(style, json!({})));
        for (typed, share) in [("21", 0.21), ("120", 1.0)] {
            run(&mut s, "shapedata.set", json!({"id": a, "row": "Progress", "value": typed}));
            let item = member(&s, a);
            let filled = the_part(&item, "bar");
            close(super::rows(&filled)[1].1 / num(&s, filled.id, "Width"), share, &format!("{style} at {typed}"));
        }
    }
    // A marker that runs from end to end.
    let mut s = blank_session();
    let a = host(&mut s);
    give(&mut s, a, bar("Data bar 4", json!({})));
    let tip = |s: &Session| {
        let marker = the_part(&member(s, a), "marker");
        super::rows(&marker)[0].1 / num(s, marker.id, "Width")
    };
    close(tip(&s), 0.21 * 0.9, "the marker's left point at 21");
    run(&mut s, "shapedata.set", json!({"id": a, "row": "Progress", "value": "100"}));
    close(tip(&s), 0.9, "and at the end");
    // A ring and a dial draw nothing of their own at the minimum and something above it.
    for style in ["Progress circle", "Speedometer"] {
        let mut s = blank_session();
        let a = host(&mut s);
        give(&mut s, a, bar(style, json!({})));
        assert!(!hidden(&s, the_part(&member(&s, a), "bar").id), "{style} at 21");
        run(&mut s, "shapedata.set", json!({"id": a, "row": "Progress", "value": "0"}));
        assert!(hidden(&s, the_part(&member(&s, a), "bar").id), "{style} at 0");
        check_session(&s).unwrap();
    }
}

#[test]
fn a_data_bar_whose_ends_are_not_a_range_is_refused_for_every_style() {
    let mut s = blank_session();
    host(&mut s);
    run(&mut s, "data_graphic.define", json!({"name": "Bars", "items": []}));
    let before = snapshot(&s);
    let with_ends: Vec<&str> = STYLES.into_iter().filter(|st| reading(st).iter().any(|(name, _)| *name == "Minimum Value")).collect();
    assert_eq!(with_ends.len(), 9, "every style with one value, and Multi-bar graph: {with_ends:?}");
    for style in with_ends {
        let item = bar(style, json!({"Minimum Value": "50", "Maximum Value": "50"}));
        let e = s.execute("data_graphic.item", &json!({"name": "Bars", "item": item})).expect_err(style).to_string();
        assert!(e.contains("Value"), "{style}: {e}");
        assert_eq!(snapshot(&s), before, "{style}: a refusal changes nothing");
    }
}

// ---- several values -------------------------------------------------------------------------------------------------------------

#[test]
fn a_style_of_several_values_draws_one_for_each_field_set() {
    for style in SEVERAL {
        let mut s = blank_session();
        let a = host(&mut s);
        let shown = |item: &Shape, name: &str| part_named(item, name).map(|p| shown_text(&p));
        // The item's own field alone.
        give(&mut s, a, bar(style, json!({"Label Position": "Top"})));
        let item = member(&s, a);
        assert_eq!(shown(&item, "tag"), Some("21".into()), "{style}");
        assert_eq!(shown(&item, "tag2"), None, "{style}: no second value without Field 2");
        // Field 2 draws a second value, and its label is the field's name.
        give(&mut s, a, bar(style, json!({"Field 2": "{Cost}", "Label Position": "Top"})));
        let item = member(&s, a);
        assert_eq!((shown(&item, "tag"), shown(&item, "tag2")), (Some("21".into()), Some("42".into())), "{style}");
        assert_eq!((shown(&item, "label"), shown(&item, "label2")), (Some("Progress".into()), Some("Cost".into())), "{style}");
        assert_eq!(shown(&item, "tag3"), None, "{style}");
        close(user_number(&s, item.id, "DataFraction"), 0.21, style);
        close(user_number(&s, item.id, "DataFraction2"), 0.42, style);
        // A field the shape lacks draws nothing, and an expression is worked out in the shape's sheet.
        give(
            &mut s,
            a,
            bar(style, json!({"Field 3": "{Nothing}", "Field 4": "{Load}", "Field 5": "Prop.Load+1", "Label 4": "Done", "Label Position": "Top"})),
        );
        let item = member(&s, a);
        assert_eq!(shown(&item, "tag2"), None, "{style}");
        assert_eq!(shown(&item, "tag3"), None, "{style}: a field the shape does not have");
        assert_eq!((shown(&item, "tag4"), shown(&item, "label4")), (Some("63".into()), Some("Done".into())), "{style}");
        assert_eq!(shown(&item, "tag5"), Some("64".into()), "{style}");
        inside_its_box(&s, &item, style);
        // A change of the second field is drawn in the same undo step.
        give(&mut s, a, bar(style, json!({"Field 2": "{Cost}"})));
        let steps = snapshot(&s).undo_steps;
        run(&mut s, "shapedata.set", json!({"id": a, "row": "Cost", "value": "88"}));
        assert_eq!(snapshot(&s).undo_steps, steps + 1, "{style}: one undo step");
        let item = member(&s, a);
        assert_eq!(shown(&item, "tag2"), Some("88".into()), "{style}");
        close(user_number(&s, item.id, "DataFraction2"), 0.88, style);
        check_session(&s).unwrap();
    }
}

#[test]
fn field_2_to_5_take_a_data_field_or_not_used_and_each_change_is_one_undo_step() {
    let mut s = blank_session();
    let a = host(&mut s);
    give(&mut s, a, bar("People rating", json!({})));
    let held = |s: &Session| {
        let d = definition::find(doc(s), "Bars").unwrap();
        d.items[0].details.iter().find(|(n, _)| n == "Field 2").map(|(_, v)| v.clone()).unwrap()
    };
    let steps = snapshot(&s).undo_steps;
    run(&mut s, "data_graphic.item", json!({"name": "Bars", "index": 1, "item": bar("People rating", json!({"Field 2": "{Cost}"}))}));
    assert_eq!(snapshot(&s).undo_steps, steps + 1, "one undo step");
    assert_eq!(held(&s), "{Cost}");
    assert!(part_named(&member(&s, a), "tag2").is_some(), "the shape is drawn again");
    // In any letter case, and a blank, are Not used.
    for blank in ["[not used]", "[NOT USED]", ""] {
        run(&mut s, "data_graphic.item", json!({"name": "Bars", "index": 1, "item": bar("People rating", json!({"Field 2": blank}))}));
        assert_eq!(held(&s), "[Not used]", "{blank:?}");
    }
    assert!(part_named(&member(&s, a), "tag2").is_none());
    // What is no field is refused in words.
    let before = snapshot(&s);
    for wrong in ["{", "{ }", "{a}{b}", "1 +"] {
        let item = bar("People rating", json!({"Field 2": wrong}));
        let e = s.execute("data_graphic.item", &json!({"name": "Bars", "index": 1, "item": item})).expect_err(wrong).to_string();
        assert!(e.contains("Field 2"), "{wrong:?}: {e}");
        assert_eq!(snapshot(&s), before, "{wrong:?}: a refusal changes nothing");
    }
}

#[test]
fn a_stacked_bar_lays_its_values_end_to_end_and_a_graph_stands_them_side_by_side() {
    let mut s = blank_session();
    let a = host(&mut s);
    let both = json!({"Field 2": "{Cost}"});
    give(&mut s, a, bar("Stacked bar 1", both.clone()));
    let item = member(&s, a);
    let (first, second) = (the_part(&item, "segment1"), the_part(&item, "segment2"));
    // Of two values, each part is half the bar for its whole range: 21 is 0.105 of the bar and 42 is 0.21, after it.
    let ends = |s: &Session, p: &Shape| {
        let w = num(s, p.id, "Width");
        let rows = super::rows(p);
        (rows[0].1 / w, rows[1].1 / w)
    };
    let (from, to) = ends(&s, &first);
    close(from, 0.0, "first from");
    close(to, 0.105, "first to");
    let (from, to) = ends(&s, &second);
    close(from, 0.105, "second from");
    close(to, 0.315, "second to");
    // Stacked bar 2 stands its values one on another.
    give(&mut s, a, bar("Stacked bar 2", both.clone()));
    let item = member(&s, a);
    let tops = |name: &str| {
        let p = the_part(&item, name);
        let h = num(&s, p.id, "Height");
        let rows = super::rows(&p);
        (rows[0].2 / h, rows[2].2 / h)
    };
    let ((from, to), (next, above)) = (tops("segment1"), tops("segment2"));
    close(from, 0.0, "from");
    close(to, 0.105, "to");
    close(next, 0.105, "next from");
    close(above, 0.315, "next to");
    // The thermometers and the columns of a graph stand side by side.
    for (style, name) in [("Thermometer", "tube"), ("Multi-bar graph", "column")] {
        give(&mut s, a, bar(style, both.clone()));
        let item = member(&s, a);
        let first = boxed(&s, the_part(&item, &format!("{name}1")).id);
        let second = boxed(&s, the_part(&item, &format!("{name}2")).id);
        assert!(second.0 >= first.2 - 1.0e-9, "{style}: side by side: {first:?} {second:?}");
    }
    // The rows of people stand one under the other.
    give(&mut s, a, bar("People rating", both));
    let item = member(&s, a);
    let first = boxed(&s, the_part(&item, "empty1-1").id);
    let second = boxed(&s, the_part(&item, "empty2-1").id);
    assert!(second.3 <= first.1 + 1.0e-9, "one under the other: {first:?} {second:?}");
    check_session(&s).unwrap();
}

#[test]
fn the_values_of_a_multi_bar_graph_lie_between_its_ends() {
    let mut s = blank_session();
    let a = host(&mut s);
    give(&mut s, a, bar("Multi-bar graph", json!({"Field 2": "{Cost}", "Minimum Value": "20", "Maximum Value": "70"})));
    let item = member(&s, a);
    // 21 and 42 of 20 to 70.
    close(user_number(&s, item.id, "DataFraction"), 0.02, "the first value");
    close(user_number(&s, item.id, "DataFraction2"), 0.44, "the second");
    check_session(&s).unwrap();
}

#[test]
fn a_callout_width_or_height_sizes_the_item() {
    for style in STYLES {
        let mut s = blank_session();
        let a = host(&mut s);
        let key = if BY_HEIGHT.contains(&style) { "Callout Height" } else { "Callout Width" };
        let size = |s: &Session| {
            let item = member(s, a);
            if key == "Callout Width" { num(s, item.id, "Width") } else { num(s, item.id, "Height") }
        };
        give(&mut s, a, bar(style, json!({})));
        let own = size(&s);
        give(&mut s, a, bar(style, json!({key: "2 in"})));
        close(size(&s), 2.0, &format!("{style}: {key} of 2 in"));
        inside_its_box(&s, &member(&s, a), style);
        give(&mut s, a, bar(style, json!({key: "0"})));
        close(size(&s), own, &format!("{style}: 0 is the style's own size"));
    }
}
