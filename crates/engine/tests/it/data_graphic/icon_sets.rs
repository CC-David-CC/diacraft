//! The icon sets of a data graphic as a measurement of 2026-12-11 read them: all eighteen sets, whose 81 rules each start as
//! `equals` with an empty value. Icon set 1 has three rules, Icon set 2 and 4 two, Lights four and every other set five. The tests hold the colour of each icon, and the kind of mark it is,
//! where the reading gave them; where it did not, the drawing is DiaCraft's own and no test holds it.

use diacraft_doc::{CellAddr, RowKey, Shape};
use diacraft_engine::Session;
use diacraft_engine::draw::data_graphic::definition::{self, Item, ItemType, Operator, Rule};
use serde_json::{Value as Json, json};

use super::{close, doc, num, shape, txt, user_of, value};
use crate::edit::drop_shape;
use crate::{blank_session, check_session, run, snapshot};

const GREEN: &str = "#009944";
const YELLOW: &str = "#f0c400";
const ORANGE: &str = "#f07300";
const RED: &str = "#cc2027";
const BLUE: &str = "#0066cc";

/// Every icon set with the rules the reference shows for it.
const SETS: [(&str, usize); 18] = [
    ("Boxes", 5),
    ("Colored shapes", 5),
    ("Directions", 5),
    ("Faces", 5),
    ("Filled circles", 5),
    ("Flags", 5),
    ("Icon set 1", 3),
    ("Icon set 2", 2),
    ("Icon set 3", 5),
    ("Icon set 4", 2),
    ("Lights", 4),
    ("Ratings", 5),
    ("Status icons", 5),
    ("Traffic signal 1", 5),
    ("Traffic signal 2", 5),
    ("Traffic signal 3", 5),
    ("Trend arrows 1", 5),
    ("Trend arrows 2", 5),
];

/// The four sets that are not in the Icon Sets stencil, each with the rule rows the reference shows for it.
const FOUR: [(&str, usize); 4] = [("Icon set 1", 3), ("Icon set 2", 2), ("Icon set 3", 5), ("Icon set 4", 2)];

/// A rectangle with a number field Progress of `value`.
fn host(s: &mut Session, value: &str) -> u32 {
    let id = drop_shape(s, "rectangle", 3.0, 5.0);
    run(s, "shapedata.define", json!({"id": id, "fields": [{"label": "Progress", "name": "Progress", "type": "number", "value": value}]}));
    id
}

/// Rules of which rule N holds for a value of N.
fn rule_n_for_n() -> Json {
    Json::Array((1..=5).map(|n| json!({"operator": "equals", "operands": [n]})).collect())
}

/// A data graphic of one item of the set `style` on Progress, by rules where rule N holds for N, given to the shape.
fn give(s: &mut Session, id: u32, style: &str) {
    let item = json!({"type": "icon_set", "field": "{Progress}", "style": style, "rules": rule_n_for_n()});
    run(s, "data_graphic.define", json!({"name": "Set", "items": [item]}));
    run(s, "data_graphic.apply", json!({"graphic": "Set", "ids": [id]}));
}

/// The one shape that draws the data graphic of shape `host`.
#[track_caller]
fn member(s: &Session, host: u32) -> Shape {
    let found: Vec<Shape> = shape(s, host).children.iter().filter(|c| user_of(c, "visDGCalloutItem").is_some()).map(|c| (**c).clone()).collect();
    assert_eq!(found.len(), 1, "one member of shape {host}");
    found.into_iter().next().unwrap()
}

/// The shape inside an icon set member that holds the set's drawing and its Display Icon row.
#[track_caller]
fn holder(member: &Shape) -> Shape {
    member.children.iter().find(|c| !c.del).map(|c| (**c).clone()).unwrap_or_else(|| panic!("member {} holds no drawing", member.id))
}

/// The icon a member shows, 0 for none.
#[track_caller]
fn icon_shown(s: &Session, member: &Shape) -> usize {
    let inside = holder(member);
    let held = value(s, 1, inside.id, &CellAddr::in_row("User", None, RowKey::name("Icon"), "Value"));
    held.and_then(|v| v.number()).unwrap_or_else(|| panic!("member {} says no icon", member.id)) as usize
}

/// The parts of a member that are drawn: the shapes of its drawing that are not hidden.
fn drawn_parts(member: &Shape) -> Vec<u32> {
    let hidden = |part: &Shape| {
        let geometry = part.sheet.sections.iter().find(|sec| sec.name.as_str() == "Geometry");
        geometry.and_then(|g| g.cells.get("NoShow")).and_then(|c| c.value.as_ref()).and_then(|v| v.number()).is_some_and(|n| n != 0.0)
    };
    holder(member).children.iter().filter(|c| !c.del && !hidden(c)).map(|c| c.id).collect()
}

#[test]
fn a_new_flags_item_starts_with_five_rules_that_equal_an_empty_value() {
    let mut s = blank_session();
    // As the dialog offers it, and as `data_graphic.item` takes it when it is given no rules: each rule equals with no value.
    assert_eq!(Item::new(ItemType::IconSet, "{Progress}").rules, vec![Rule { operator: Operator::Equals, first: None, second: None }; 5]);
    // A rule with no value is saved as [Not Used], so that is what the drawing holds.
    run(&mut s, "data_graphic.define", json!({"name": "Flags", "items": [{"type": "icon_set", "field": "{Progress}", "style": "Flags"}]}));
    assert_eq!(definition::find(doc(&s), "Flags").unwrap().items[0].rules, vec![Rule::default(); 5]);
    // What a call gives is what the item holds.
    let given: Vec<_> = (0..5).map(|_| json!({"operator": "not_used"})).collect();
    run(
        &mut s,
        "data_graphic.item",
        json!({"name": "Flags", "index": 1, "item": {"type": "icon_set", "field": "{Progress}", "style": "Flags", "rules": given}}),
    );
    assert_eq!(definition::find(doc(&s), "Flags").unwrap().items[0].rules, vec![Rule::default(); 5]);
}

#[test]
fn the_five_flags_are_red_orange_yellow_green_and_blue() {
    let mut s = blank_session();
    let flag = drop_shape(&mut s, "icon-sets.flags", 3.0, 5.0);
    let colours: Vec<String> = (1..=5)
        .map(|n| {
            run(&mut s, "shapedata.set", json!({"id": flag, "row": "DisplayIcon", "value": n.to_string()}));
            txt(&s, flag, "FillForegnd")
        })
        .collect();
    assert_eq!(colours, ["#cc2027", "#f07300", "#f0c400", "#009944", "#0066cc"]);
}

#[test]
fn every_icon_set_starts_with_the_rules_read_each_set_to_equals_and_no_value() {
    let mut s = blank_session();
    let mut read = 0;
    for (style, rows) in SETS {
        let want: Vec<Rule> =
            (0..5).map(|n| Rule { operator: if n < rows { Operator::Equals } else { Operator::NotUsed }, first: None, second: None }).collect();
        assert_eq!(definition::initial_rules(style), want, "{style}");
        // A call with no rules gives the item the rules its set starts with, and the drawing holds them as [Not Used], having no value.
        run(&mut s, "data_graphic.define", json!({"name": style, "items": [{"type": "icon_set", "field": "{Progress}", "style": style}]}));
        assert_eq!(definition::find(doc(&s), style).unwrap().items[0].rules, vec![Rule::default(); 5], "{style}");
        assert_eq!(definition::rule_rows(style), rows, "{style}");
        read += rows;
    }
    assert_eq!(read, 81);
}

#[test]
fn lights_has_four_rules_and_a_fifth_shows_nothing() {
    let mut s = blank_session();
    let a = host(&mut s, "4");
    give(&mut s, a, "Lights");
    assert_eq!(icon_shown(&s, &member(&s, a)), 4);
    run(&mut s, "shapedata.set", json!({"id": a, "row": "Progress", "value": "5"}));
    assert_eq!(icon_shown(&s, &member(&s, a)), 0);
    check_session(&s).unwrap();
}

#[test]
fn icon_sets_1_to_4_show_the_icon_of_the_first_rule_that_holds_among_their_rows() {
    for (style, rows) in FOUR {
        let mut s = blank_session();
        // No rule holds for 0.
        let a = host(&mut s, "0");
        give(&mut s, a, style);
        let item = member(&s, a);
        assert_eq!(icon_shown(&s, &item), 0, "{style}");
        assert!(drawn_parts(&item).is_empty(), "{style}");
        // The size of the icons of the other sets: 6 mm square, right of the shape.
        close(num(&s, item.id, "Width"), 6.0 / 25.4, style);
        close(num(&s, item.id, "Height"), 6.0 / 25.4, style);
        close(num(&s, item.id, "PinX") - num(&s, item.id, "LocPinX"), num(&s, a, "Width") + 0.0625, style);
        let mut pictures = Vec::new();
        for n in 1..=5 {
            let steps = snapshot(&s).undo_steps;
            run(&mut s, "shapedata.set", json!({"id": a, "row": "Progress", "value": n.to_string()}));
            assert_eq!(snapshot(&s).undo_steps, steps + 1, "{style} at {n}: one undo step");
            let item = member(&s, a);
            // A rule past the set's rows shows nothing.
            let want = if n <= rows { n } else { 0 };
            assert_eq!(icon_shown(&s, &item), want, "{style} at {n}");
            assert_eq!(drawn_parts(&item).is_empty(), want == 0, "{style} at {n}");
            if want > 0 {
                pictures.push(drawn_parts(&item));
            }
        }
        pictures.sort();
        pictures.dedup();
        assert_eq!(pictures.len(), rows, "{style}: each icon is a drawing of its own");
        check_session(&s).unwrap();
    }
}

#[test]
fn the_five_icons_of_icon_set_3_are_green() {
    let mut s = blank_session();
    let a = host(&mut s, "0");
    give(&mut s, a, "Icon set 3");
    for n in 1..=5 {
        run(&mut s, "shapedata.set", json!({"id": a, "row": "Progress", "value": n.to_string()}));
        let parts = drawn_parts(&member(&s, a));
        assert!(!parts.is_empty(), "icon {n}");
        for part in parts {
            assert_eq!(txt(&s, part, "FillForegnd"), "#009944", "icon {n}");
        }
    }
}

/// Shows icon `n` of the set's shape `id`, a copy of the stencil's master `master`.
fn show(s: &mut Session, master: &str, id: u32, n: usize) {
    let row = if master == "icon-sets.filled-circles" { "DataIcon" } else { "DisplayIcon" };
    run(s, "shapedata.set", json!({"id": id, "row": row, "value": n.to_string()}));
}

#[test]
fn each_icon_of_a_stencil_set_has_the_colour_read() {
    // `""` where the colour was not read. The flags have a test of their own.
    let sets: [(&str, [&str; 5]); 10] = [
        ("icon-sets.boxes", [BLUE, BLUE, BLUE, BLUE, ""]),
        ("icon-sets.colored-shapes", [GREEN, YELLOW, RED, YELLOW, RED]),
        ("icon-sets.directions", [BLUE; 5]),
        ("icon-sets.faces", [ORANGE; 5]),
        ("icon-sets.filled-circles", [BLUE, BLUE, BLUE, BLUE, ""]),
        ("icon-sets.lights", [GREEN, YELLOW, RED, "", ""]),
        ("icon-sets.ratings", [BLUE; 5]),
        ("icon-sets.status-icons", [GREEN, ORANGE, "", RED, BLUE]),
        ("icon-sets.trend-arrows-1", [GREEN, "", RED, ORANGE, BLUE]),
        ("icon-sets.trend-arrows-2", [RED, "", GREEN, ORANGE, BLUE]),
    ];
    for (master, colours) in sets {
        let mut s = blank_session();
        let id = drop_shape(&mut s, master, 3.0, 5.0);
        // An icon drawn in lines takes its colour on the line.
        let cells: &[&str] = match master {
            "icon-sets.trend-arrows-2" | "icon-sets.filled-circles" => &["LineColor"],
            "icon-sets.boxes" => &["FillForegnd", "LineColor"],
            _ => &["FillForegnd"],
        };
        for (want, n) in colours.into_iter().zip(1..) {
            if want.is_empty() {
                continue;
            }
            show(&mut s, master, id, n);
            for cell in cells {
                assert_eq!(txt(&s, id, cell), want, "{master}, icon {n}, {cell}");
            }
        }
    }
}

#[test]
fn the_icons_of_icon_set_1_2_and_4_have_the_colours_read() {
    // Icon set 2's second colour was not read.
    for (style, colours) in [("Icon set 1", &[RED, GREEN, YELLOW][..]), ("Icon set 2", &[BLUE][..]), ("Icon set 4", &[RED, GREEN][..])] {
        let mut s = blank_session();
        let a = host(&mut s, "0");
        give(&mut s, a, style);
        for (want, n) in colours.iter().zip(1..) {
            run(&mut s, "shapedata.set", json!({"id": a, "row": "Progress", "value": n.to_string()}));
            let parts = drawn_parts(&member(&s, a));
            assert_eq!(parts.len(), 1, "{style}, icon {n}");
            assert_eq!(txt(&s, parts[0], "FillForegnd"), *want, "{style}, icon {n}");
        }
    }
}

/// Whether the flag `name` of the Geometry section `ix` of shape `id` is on.
fn flag(s: &Session, id: u32, ix: Option<u32>, name: &str) -> bool {
    value(s, 1, id, &CellAddr::in_section("Geometry", ix, name)).and_then(|v| v.number()).is_some_and(|n| n != 0.0)
}

/// The rows of the first path that shape `id` draws, from the geometry of `drawn`: each row's type and place.
fn first_path(s: &Session, id: u32, drawn: &Shape) -> Vec<(String, f64, f64)> {
    for section in drawn.sheet.sections.iter().filter(|sec| sec.name.as_str() == "Geometry") {
        // A hidden path, or one with neither fill nor line, draws nothing.
        if flag(s, id, section.ix, "NoShow") || (flag(s, id, section.ix, "NoFill") && flag(s, id, section.ix, "NoLine")) {
            continue;
        }
        return section
            .rows
            .iter()
            .map(|row| {
                let at = |cell: &str| {
                    let addr = CellAddr::in_row("Geometry", section.ix, RowKey::Ix(row.ix.unwrap_or(0)), cell);
                    value(s, 1, id, &addr).and_then(|v| v.number()).unwrap_or(f64::NAN)
                };
                (row.row_type.as_deref().unwrap_or("").to_owned(), at("X"), at("Y"))
            })
            .collect();
    }
    Vec::new()
}

/// What kind of mark a path is: a circle, a square or another rectangle, a diamond, or a triangle or an arrow with the way it points.
fn mark(path: &[(String, f64, f64)]) -> &'static str {
    if path.first().is_some_and(|row| row.0 == "Ellipse") {
        return "circle";
    }
    // The last point of a closed outline is its first, so the rows after the first hold each corner once.
    let corners: Vec<(f64, f64)> = path.iter().skip(1).map(|row| (row.1, row.2)).collect();
    let (left, right) = corners.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), c| (a.min(c.0), b.max(c.0)));
    let (foot, top) = corners.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), c| (a.min(c.1), b.max(c.1)));
    let near = |a: f64, b: f64| (a - b).abs() < 1.0e-6;
    // How many corners stand on an edge of the box round them, upright or level.
    let on_x = |edge: f64| corners.iter().filter(|c| near(c.0, edge)).count();
    let on_y = |edge: f64| corners.iter().filter(|c| near(c.1, edge)).count();
    match corners.len() {
        3 if on_y(top) == 1 && on_y(foot) == 2 => "up triangle",
        3 if on_y(foot) == 1 && on_y(top) == 2 => "down triangle",
        3 if on_x(left) == 1 && on_x(right) == 2 => "left triangle",
        3 if on_x(right) == 1 && on_x(left) == 2 => "right triangle",
        4 if corners.iter().all(|c| (near(c.0, left) || near(c.0, right)) && (near(c.1, foot) || near(c.1, top))) => {
            if near(right - left, top - foot) { "square" } else { "rectangle" }
        }
        4 if corners.iter().all(|c| near(c.0, (left + right) * 0.5) || near(c.1, (foot + top) * 0.5)) => "diamond",
        // An arrow's outline starts at its tip.
        7 => {
            let tip = path.first().map_or((0.0, 0.0), |row| (row.1 - (left + right) * 0.5, row.2 - (foot + top) * 0.5));
            match (tip.0.abs() > tip.1.abs(), tip.0 > 0.0, tip.1 > 0.0) {
                (true, true, _) => "right arrow",
                (true, false, _) => "left arrow",
                (false, _, true) => "up arrow",
                (false, _, false) => "down arrow",
            }
        }
        _ => "other",
    }
}

#[test]
fn each_icon_of_a_stencil_set_is_the_kind_of_mark_read() {
    // `""` where the mark was not read.
    let sets: [(&str, [&str; 5]); 8] = [
        ("icon-sets.boxes", ["square"; 5]),
        ("icon-sets.colored-shapes", ["circle", "circle", "circle", "up triangle", "diamond"]),
        ("icon-sets.directions", ["up triangle", "square", "down triangle", "left triangle", "right triangle"]),
        ("icon-sets.faces", ["circle", "circle", "circle", "", ""]),
        ("icon-sets.lights", ["square", "square", "square", "square", ""]),
        ("icon-sets.status-icons", ["circle", "", "circle", "", "circle"]),
        ("icon-sets.trend-arrows-1", ["up arrow", "", "", "left arrow", "right arrow"]),
        ("icon-sets.trend-arrows-2", ["", "", "down arrow", "left arrow", "right arrow"]),
    ];
    for (master, marks) in sets {
        let mut s = blank_session();
        let id = drop_shape(&mut s, master, 3.0, 5.0);
        let held = shape(&s, id).master.expect("a copy of a master");
        let drawn = doc(&s).master(held).and_then(|m| m.shapes.iter().find(|c| !c.del)).map(|c| (**c).clone()).unwrap();
        for (want, n) in marks.into_iter().zip(1..) {
            if want.is_empty() {
                continue;
            }
            show(&mut s, master, id, n);
            assert_eq!(mark(&first_path(&s, id, &drawn)), want, "{master}, icon {n}");
        }
    }
}

#[test]
fn the_third_icon_of_icon_set_1_is_a_rectangle() {
    let mut s = blank_session();
    let a = host(&mut s, "3");
    give(&mut s, a, "Icon set 1");
    let item = member(&s, a);
    let parts = drawn_parts(&item);
    assert_eq!(parts.len(), 1);
    let inside = holder(&item);
    let drawn = inside.children.iter().find(|c| c.id == parts[0]).unwrap();
    assert_eq!(mark(&first_path(&s, parts[0], drawn)), "rectangle");
}

/// The lamps of the traffic signal `id` that are lit: where each lamp's middle is, as shares of the box from its left and its foot, and its colour.
fn lit_lamps(s: &Session, id: u32, signal: &Shape) -> Vec<((f64, f64), String)> {
    let (width, height) = (num(s, id, "Width"), num(s, id, "Height"));
    let mut lit = Vec::new();
    for lamp in signal.children.iter().filter(|c| !c.del) {
        let path = first_path(s, lamp.id, lamp);
        if let Some((_, x, y)) = path.first().filter(|row| row.0 == "Ellipse") {
            lit.push(((x / width, y / height), txt(s, lamp.id, "FillForegnd")));
        }
    }
    lit
}

/// The colours of `lamps` in the order they stand: from the top of an upright signal, from the left of a level one.
fn in_order(mut lamps: Vec<((f64, f64), String)>, upright: bool) -> Vec<String> {
    lamps.sort_by(|a, b| if upright { b.0.1.total_cmp(&a.0.1) } else { a.0.0.total_cmp(&b.0.0) });
    lamps.into_iter().map(|(_, colour)| colour).collect()
}

#[test]
fn a_traffic_signal_lights_the_lamp_of_its_colour_and_all_three_for_its_fourth_icon() {
    // The lamps of each signal, from the top of the upright one and from the left of the level ones.
    for (master, lamps) in [
        ("icon-sets.traffic-signal-1", [GREEN, YELLOW, RED]),
        ("icon-sets.traffic-signal-2", [RED, GREEN, YELLOW]),
        ("icon-sets.traffic-signal-3", [GREEN, RED, YELLOW]),
    ] {
        let upright = master == "icon-sets.traffic-signal-1";
        let mut s = blank_session();
        let id = drop_shape(&mut s, master, 3.0, 5.0);
        for (n, want) in [(1, vec![RED]), (2, vec![YELLOW]), (3, vec![GREEN]), (4, lamps.to_vec()), (5, vec![])] {
            show(&mut s, master, id, n);
            let lit = lit_lamps(&s, id, &shape(&s, id));
            // A lamp lit alone stands where it stands among the three.
            if let [(at, colour)] = lit.as_slice() {
                let place = lamps.iter().position(|c| *c == colour.as_str()).unwrap();
                let along = if upright { 1.0 - at.1 } else { at.0 };
                close(along, [0.2, 0.5, 0.8][place], &format!("{master}, icon {n}"));
            }
            assert_eq!(in_order(lit, upright), want, "{master}, icon {n}");
        }
        check_session(&s).unwrap();
    }
}

#[test]
fn a_data_graphic_of_a_traffic_signal_draws_its_lamps() {
    let mut s = blank_session();
    let a = host(&mut s, "4");
    give(&mut s, a, "Traffic signal 2");
    let signal = holder(&member(&s, a));
    assert_eq!(in_order(lit_lamps(&s, signal.id, &signal), false), [RED, GREEN, YELLOW]);
    let steps = snapshot(&s).undo_steps;
    run(&mut s, "shapedata.set", json!({"id": a, "row": "Progress", "value": "2"}));
    assert_eq!(snapshot(&s).undo_steps, steps + 1);
    let signal = holder(&member(&s, a));
    assert_eq!(in_order(lit_lamps(&s, signal.id, &signal), false), [YELLOW]);
    check_session(&s).unwrap();
}
