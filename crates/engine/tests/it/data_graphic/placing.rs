//! Where the items of a data graphic stand against a shape, and how wide a Text callout is,
//! through `Session::execute` as the control channel, the CLI and MCP call the commands. The reference's forms the vectors name are
//! built in the tests: no file of the reference application is used.

use std::collections::BTreeSet;
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, FormulaSlot, RowKey, SectionKey, Shape, Value};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use super::saved_form::{all_row_names, named, top};
use super::{doc, host, num, shape, user_of};
use crate::clip_shapes::{fragment_of, paste_from};
use crate::{blank_session, check_session, run};

/// The row of the page sheet that holds the room between a shape and an item outside it.
const GAP_ROW: &str = "msvDGCalloutGap";
/// The row of a member that says it is one.
const ITEM_ROW: &str = "visDGCalloutItem";

#[track_caller]
fn close(got: f64, want: f64, what: &str) {
    assert!((got - want).abs() < 1.0e-4, "{what}: {got}, wanted {want}");
}

/// A 1 by 1 inch square with the Shape Data fields of the tests, its lower left corner at (3.5, 3.5).
fn square(s: &mut Session) -> u32 {
    let id = host(s, 4.0, 4.0);
    run(s, "shape.resize", json!({"id": id, "x": 3.5, "y": 3.5, "width": 1.0, "height": 1.0}));
    id
}

/// A Text callout of `field` at the default position.
fn callout(field: &str) -> Json {
    json!({"type": "text", "field": field})
}

/// A Text callout of `field` at its own position.
fn callout_at(field: &str, horizontal: &str, vertical: &str) -> Json {
    json!({"type": "text", "field": field, "use_default_position": false, "horizontal": horizontal, "vertical": vertical})
}

/// The seven places, item 1 to 7: the horizontal and the vertical word of each.
const SEVEN: [(&str, &str); 7] = [
    ("far_left", "below"),
    ("left_edge", "bottom_edge"),
    ("left", "bottom"),
    ("center", "middle"),
    ("right", "top"),
    ("right_edge", "top_edge"),
    ("far_right", "above"),
];

/// The definition: seven Name Text callouts, Callout Width 0, at their own positions, made in this order.
fn seven() -> Json {
    Json::Array(SEVEN.iter().map(|(h, v)| callout_at("{Owner}", h, v)).collect())
}

fn define(s: &mut Session, name: &str, items: Json) {
    run(s, "data_graphic.define", json!({"name": name, "items": items}));
}

fn give(s: &mut Session, name: &str, ids: &[u32]) {
    run(s, "data_graphic.apply", json!({"graphic": name, "ids": ids}));
}

/// The members of shape `host` that draw its data graphic, in the order of the list: the shape holds them the other way round.
fn items(s: &Session, host: u32) -> Vec<Shape> {
    shape(s, host).children.iter().rev().filter(|c| user_of(c, ITEM_ROW).is_some()).map(|c| (**c).clone()).collect()
}

/// The box of a member in the frame of its host: left, bottom, right, top (neither is turned).
fn local_box(s: &Session, member: u32) -> (f64, f64, f64, f64) {
    let (x, y, w, h) = (num(s, member, "PinX"), num(s, member, "PinY"), num(s, member, "Width"), num(s, member, "Height"));
    (x - w * 0.5, y - h * 0.5, x + w * 0.5, y + h * 0.5)
}

/// The text of the formula a cell of a shape holds.
fn formula_of(shape: &Shape, cell: &str) -> String {
    match shape.sheet.cell(cell).map(|c| &c.formula) {
        Some(FormulaSlot::Local(f)) => f.source.to_string(),
        _ => String::new(),
    }
}

/// The value of the row `User.msvDGCalloutGap` of the page sheet of page 1.
fn page_gap(s: &Session) -> Option<String> {
    let sheet = &doc(s).page(1)?.sheet;
    sheet.section(&SectionKey::new("User", None))?.row(&RowKey::name(GAP_ROW))?.cells.get("Value")?.value.as_ref().map(|v| v.text().to_owned())
}

/// The value of the `User` row `row` of the page sheet of the master called `name`.
fn master_row(s: &Session, name: &str, row: &str) -> Option<String> {
    let master = named(doc(s), name);
    master.sheet.section(&SectionKey::new("User", None))?.row(&RowKey::name(row))?.cells.get("Value")?.value.as_ref().map(|v| v.text().to_owned())
}

/// Sizes the square `id` to `width` by 1 inch, its lower left corner staying where it is.
fn size_to(s: &mut Session, id: u32, width: f64) {
    run(s, "shape.resize", json!({"id": id, "x": 3.5, "y": 3.5, "width": width, "height": 1.0}));
}

// ----: the room between the shape and its items, and a stack of two -------------------------------------------------------

#[test]
fn two_text_callouts_at_the_default_stand_a_gap_from_the_square_one_under_the_other() {
    let mut s = blank_session();
    let a = square(&mut s);
    assert_eq!(page_gap(&s), None, "the page has no row until a member needs it");
    define(&mut s, "Pair", json!([callout("{Owner}"), callout("{Progress}")]));
    give(&mut s, "Pair", &[a]);
    let pair = items(&s, a);
    assert_eq!(pair.len(), 2);
    let (name, progress) = (pair[0].id, pair[1].id);
    let (n, p) = (local_box(&s, name), local_box(&s, progress));
    close(num(&s, name, "PinX"), 1.6875, "PinX of Name");
    close(num(&s, progress, "PinX"), 1.6875, "PinX of Progress");
    for (b, who) in [(n, "Name"), (p, "Progress")] {
        close(b.2 - b.0, 1.25, &format!("{who} is 1.25 wide at Far Right"));
        close(b.0, 1.0625, &format!("the left edge of {who} a gap from the square"));
    }
    assert!(n.1 > p.1, "Name stands above Progress");
    close(n.1, p.3, "the two touch");
    close((n.3 + p.1) * 0.5, 0.5, "the pair is centred on the square's middle");
    // The page holds the row the pins refer to, and each pin refers to it.
    assert_eq!(page_gap(&s).as_deref(), Some("0.0625"));
    for id in [name, progress] {
        assert!(formula_of(&shape(&s, id), "PinX").contains("ThePage!User.msvDGCalloutGap"), "{}", formula_of(&shape(&s, id), "PinX"));
    }

    // One Move Up of Progress: Progress above Name, the same shapes and sizes.
    run(&mut s, "data_graphic.item_move", json!({"name": "Pair", "index": 2, "to": 1}));
    let now = items(&s, a);
    assert_eq!(now.iter().map(|m| m.id).collect::<Vec<_>>(), [progress, name]);
    let (p2, n2) = (local_box(&s, progress), local_box(&s, name));
    assert!(p2.1 > n2.1, "Progress stands above Name");
    close(p2.1, n2.3, "the two touch");
    close(p2.2 - p2.0, 1.25, "the same width");
    close(n2.0, 1.0625, "the same gap");
    check_session(&s).unwrap();
}

#[test]
fn the_page_row_is_written_with_the_first_member_in_its_undo_step_and_a_row_that_is_there_is_used() {
    let mut s = blank_session();
    let a = square(&mut s);
    define(&mut s, "One", json!([callout("{Owner}")]));
    // No item draws on a shape that lacks its field: no member, and no row.
    let bare = crate::edit::drop_shape(&mut s, "rectangle", 7.0, 7.0);
    give(&mut s, "One", &[bare]);
    assert_eq!(page_gap(&s), None);
    give(&mut s, "One", &[a]);
    assert_eq!(page_gap(&s).as_deref(), Some("0.0625"));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(page_gap(&s), None, "the member and the row are one step");
    assert!(items(&s, a).is_empty());

    // A row the page holds is used as it is.
    s.edit("Test edit", |d| {
        let at = d.pages.iter().position(|p| p.id == 1).unwrap();
        let page = Arc::make_mut(d.pages.get_mut(at).unwrap());
        let addr = CellAddr::in_row("User", None, RowKey::name(GAP_ROW), "Value");
        Arc::make_mut(&mut page.sheet).set_cell(&addr, Cell::constant(Value::from_text("0.125"))).unwrap();
        Ok(())
    })
    .unwrap();
    give(&mut s, "One", &[a]);
    assert_eq!(page_gap(&s).as_deref(), Some("0.125"), "the row stays as it was");
    let member = items(&s, a)[0].id;
    close(local_box(&s, member).0, 1.125, "the left edge a gap of 0.125 from the square");
    check_session(&s).unwrap();
}

#[test]
fn a_copied_host_takes_the_gap_row_to_the_page_it_is_pasted_on() {
    let mut source = blank_session();
    let a = square(&mut source);
    define(&mut source, "One", json!([callout("{Owner}")]));
    give(&mut source, "One", &[a]);
    run(&mut source, "edit.copy", json!({"ids": [a]}));
    let fragment = fragment_of(&source);
    let mut dest = blank_session();
    assert_eq!(page_gap(&dest), None);
    let pasted = paste_from(&mut dest, &fragment)["ids"][0].as_u64().and_then(|n| u32::try_from(n).ok()).unwrap();
    assert_eq!(page_gap(&dest).as_deref(), Some("0.0625"), "the pins of the members refer to it");
    let member = items(&dest, pasted)[0].id;
    close(local_box(&dest, member).0, 1.0625, "the member stands its gap from the shape");
    check_session(&dest).unwrap();
}

// ----, the page's part: the gap and the width --------------------------------------------------------------------------

#[test]
fn seven_text_callouts_stand_their_gap_from_the_square_and_are_as_wide_as_the_places_say() {
    let mut s = blank_session();
    let a = square(&mut s);
    define(&mut s, "Seven", seven());
    give(&mut s, "Seven", &[a]);
    let found = items(&s, a);
    assert_eq!(found.len(), 7);
    let boxes: Vec<(f64, f64, f64, f64)> = found.iter().map(|m| local_box(&s, m.id)).collect();
    // The widths: the shape's at Left, Center and Right, the larger of that and 1.25 in at the other four.
    for (k, want) in [1.25, 1.25, 1.0, 1.0, 1.0, 1.25, 1.25].into_iter().enumerate() {
        close(boxes[k].2 - boxes[k].0, want, &format!("the width of item {}", k + 1));
    }
    // The edges: a gap of 0.0625 in at the four outside places, on the shape's edge at the other three.
    close(boxes[0].2, -0.0625, "Far Left: the right edge left of the square");
    close(boxes[0].3, -0.0625, "Below Shape: the top edge below the square");
    close((boxes[1].0 + boxes[1].2) * 0.5, 0.0, "Left Edge: the centre line on the left edge");
    close((boxes[1].1 + boxes[1].3) * 0.5, 0.0, "Bottom Edge: the centre line on the bottom edge");
    close(boxes[2].0, 0.0, "Left");
    close(boxes[2].1, 0.0, "Bottom");
    close((boxes[3].0 + boxes[3].2) * 0.5, 0.5, "Center");
    close((boxes[3].1 + boxes[3].3) * 0.5, 0.5, "Middle");
    close(boxes[4].2, 1.0, "Right");
    close(boxes[4].3, 1.0, "Top");
    close((boxes[5].0 + boxes[5].2) * 0.5, 1.0, "Right Edge");
    close((boxes[5].1 + boxes[5].3) * 0.5, 1.0, "Top Edge");
    close(boxes[6].0, 1.0625, "Far Right: the left edge right of the square");
    close(boxes[6].1, 1.0625, "Above Shape: the bottom edge above the square");
    assert_eq!(page_gap(&s).as_deref(), Some("0.0625"));
    // The pins at an outside place refer to the page's row, and no other pin does.
    for (k, outside) in [true, false, false, false, false, false, true].into_iter().enumerate() {
        let (x, y) = (formula_of(&found[k], "PinX"), formula_of(&found[k], "PinY"));
        let refers = x.contains("msvDGCalloutGap") || y.contains("msvDGCalloutGap");
        assert_eq!(refers, outside, "item {}: {x} | {y}", k + 1);
    }
    check_session(&s).unwrap();
}

#[test]
fn a_text_callout_as_wide_as_its_shape_follows_the_shape_when_it_is_sized() {
    let mut s = blank_session();
    let a = square(&mut s);
    define(&mut s, "Seven", seven());
    give(&mut s, "Seven", &[a]);
    let ids: Vec<u32> = items(&s, a).iter().map(|m| m.id).collect();
    let (far_right, left) = (ids[6], ids[2]);
    // Far Right on a shape 2 in wide is 2 in, as census (b) read (X 3.0625 in on a shape 2 in wide at 1.0): the shape's width, since it is the larger. Left on such a shape
    // is DiaCraft's rule until step 2(c) reads a 3 in shape.
    size_to(&mut s, a, 2.0);
    close(num(&s, far_right, "Width"), 2.0, "Far Right on a square 2 in wide");
    close(num(&s, left, "Width"), 2.0, "Left on a square 2 in wide");
    close(local_box(&s, far_right).0, 2.0625, "the left edge follows the right edge");
    size_to(&mut s, a, 0.5);
    close(num(&s, far_right, "Width"), 1.25, "Far Right on a square 0.5 in wide");
    close(num(&s, left, "Width"), 0.5, "Left on a square 0.5 in wide");
    // The parts of the callout are laid out to the width: the border runs the member's width.
    for id in [far_right, left] {
        let member = shape(&s, id);
        let width = num(&s, id, "Width");
        let widest = member.children.iter().filter(|c| !c.del).map(|c| num(&s, c.id, "Width")).fold(0.0_f64, f64::max);
        close(widest, width, "the widest part is as wide as the member");
    }
    check_session(&s).unwrap();
}

/// Census (b) and (c): a Name Text callout at the default place on a shape 2 by 1 in is 2 in wide, and after the shape is sized to 3 by 1 in, with no new apply, it is 3 in wide
/// and its left edge is the page's gap right of the shape's right edge. The width is a formula over the shape's, not a number written once.
#[test]
fn a_text_callout_at_the_default_place_follows_a_resize_of_its_shape_without_being_applied_again() {
    let mut s = blank_session();
    let a = square(&mut s);
    size_to(&mut s, a, 2.0);
    define(&mut s, "One", json!([callout("{Owner}")]));
    give(&mut s, "One", &[a]);
    let member = items(&s, a)[0].id;
    close(num(&s, member, "Width"), 2.0, "on a shape 2 in wide");
    close(local_box(&s, member).0, 2.0625, "the left edge a gap right of the shape");
    assert!(formula_of(&shape(&s, member), "Width").contains(&format!("Sheet.{a}!Width")), "{}", formula_of(&shape(&s, member), "Width"));
    let steps = s.history().map_or(0, |h| h.undo_len());
    size_to(&mut s, a, 3.0);
    close(num(&s, member, "Width"), 3.0, "on a shape 3 in wide");
    close(local_box(&s, member).0, 3.0625, "the left edge a gap right of the shape's new right edge");
    close(local_box(&s, member).2 - local_box(&s, member).0, 3.0, "its box is 3 in wide");
    assert_eq!(s.history().map_or(0, |h| h.undo_len()), steps + 1, "the resize is one step and applies nothing again");
    check_session(&s).unwrap();
}

/// Census (a) (2026-12-12): at Left and Above Shape a Text callout with Callout Width 0 was 1.25 in wide on a shape 1 in wide, so the vertical place decides too: the shape's
/// width where both places are inside the shape (Left, Center or Right across; Bottom, Middle or Top up), else at least 1.25 in. Read: Left with Above Shape. DiaCraft's rule until read:
/// Below Shape, Top Edge and Bottom Edge, as the far places across.
#[test]
fn a_text_callout_is_as_wide_as_its_shape_only_where_both_its_places_are_inside_it() {
    let mut s = blank_session();
    let a = square(&mut s);
    let cases = [
        ("left", "above", 1.25),
        ("left", "below", 1.25),
        ("left", "top_edge", 1.25),
        ("left", "bottom_edge", 1.25),
        ("center", "above", 1.25),
        ("left", "bottom", 1.0),
        ("left", "middle", 1.0),
        ("left", "top", 1.0),
        ("center", "middle", 1.0),
        ("right", "top", 1.0),
        ("far_right", "middle", 1.25),
        ("left_edge", "middle", 1.25),
    ];
    for (h, v, want) in cases {
        define(&mut s, "Wide", json!([callout_at("{Owner}", h, v)]));
        give(&mut s, "Wide", &[a]);
        let member = items(&s, a)[0].id;
        close(num(&s, member, "Width"), want, &format!("{h} with {v} on a shape 1 in wide"));
    }
    // The width is a formula over the shape's: the outside vertical place makes it a MAX with 1.25 in, and sizing the shape follows.
    define(&mut s, "Wide", json!([callout_at("{Owner}", "left", "above")]));
    give(&mut s, "Wide", &[a]);
    let member = items(&s, a)[0].id;
    assert!(formula_of(&shape(&s, member), "Width").contains("MAX("), "{}", formula_of(&shape(&s, member), "Width"));
    size_to(&mut s, a, 2.0);
    close(num(&s, member, "Width"), 2.0, "Left with Above Shape on a shape 2 in wide");
    // The same on the definition: members as wide as the top group, the formula over its width.
    let mut t = blank_session();
    define(&mut t, "Data Graphic", json!([callout_at("{Owner}", "left", "above"), callout_at("{Owner}", "left", "middle")]));
    let group = top(named(doc(&t), "Data Graphic"));
    let found: Vec<&Shape> = group.children.iter().rev().map(|c| &**c).collect();
    assert!(formula_of(found[0], "Width").contains("MAX("), "Left with Above Shape: {}", formula_of(found[0], "Width"));
    assert!(!formula_of(found[1], "Width").contains("MAX("), "Left with Middle: {}", formula_of(found[1], "Width"));
    check_session(&s).unwrap();
}

#[test]
fn only_a_text_callout_whose_callout_width_is_0_follows_the_shape() {
    let mut s = blank_session();
    let a = square(&mut s);
    let said = |style: &str, width: &str| json!({"type": "text", "style": style, "field": "{Owner}", "details": {"Callout Width": width}});
    define(&mut s, "Widths", json!([said("Text callout", "2"), said("Text callout 2", "0"), said("Text callout", "0")]));
    give(&mut s, "Widths", &[a]);
    let found = items(&s, a);
    close(num(&s, found[0].id, "Width"), 2.0, "a Callout Width other than 0 is the width");
    close(num(&s, found[1].id, "Width"), 1.25, "another style keeps 1.25 in where its Callout Width is 0");
    close(num(&s, found[2].id, "Width"), 1.25, "Text callout at Far Right is at least 1.25 in");
    size_to(&mut s, a, 2.0);
    close(num(&s, found[0].id, "Width"), 2.0, "kept");
    close(num(&s, found[1].id, "Width"), 1.25, "kept");
    close(num(&s, found[2].id, "Width"), 2.0, "follows");
    assert!(!formula_of(&shape(&s, found[0].id), "Width").contains("Sheet."), "a number said is no formula over the shape");
    check_session(&s).unwrap();
}

// ----, the definition's part: the width ----------------------------------------------------------------------------------

#[test]
fn the_definitions_members_are_as_wide_as_the_top_group_and_stand_the_gap_from_it() {
    let mut s = blank_session();
    define(&mut s, "Data Graphic", seven());
    let master = named(doc(&s), "Data Graphic");
    let group = top(master);
    close(num_of(group, "Width"), 1.3333, "the top group's width");
    let members: Vec<&Shape> = group.children.iter().map(|c| &**c).collect();
    assert_eq!(members.len(), 7);
    // The members stand in the reverse of the list: item 7 first.
    for member in &members {
        close(num_of(member, "Width"), 1.3333, "a member as wide as the top group");
        let formula = formula_of(member, "Width");
        assert!(formula.contains(&format!("Sheet.{}!Width", group.id)), "its Width is a formula over the top group's: {formula}");
        // The parts of the callout hold the values of that width.
        let widest = member.children.iter().map(|c| num_of(c, "Width")).fold(0.0_f64, f64::max);
        close(widest, 1.3333, "the widest part is as wide as the member");
    }
    let (far_right, far_left) = (members[0], members[6]);
    close(num_of(far_right, "PinX") - num_of(far_right, "Width") * 0.5, 1.3333 + 0.0625, "Far Right: the left edge a gap right of the group");
    close(num_of(far_left, "PinX") + num_of(far_left, "Width") * 0.5, -0.0625, "Far Left: the right edge a gap left of the group");
    check_session(&s).unwrap();
}

/// The value of a cell of a shape that holds it itself, as a number.
fn num_of(shape: &Shape, cell: &str) -> f64 {
    shape
        .sheet
        .cell(cell)
        .and_then(|c| c.value.as_ref())
        .and_then(|v| v.number())
        .unwrap_or_else(|| panic!("shape {} has no number in {cell}", shape.id))
}

// ----, the pins: each refers only to the cells its place needs ------------------------------------------------------------

/// The room between a shape and an item outside it, in inches (`msvDGCalloutGap`).
const GAP: f64 = 0.0625;

/// What a pin refers to, by the words `own` (the member's own `Width` or `Height`, whichever the pin runs along), `shape` (the width or height of the shape `shape_id`, which `Sheet.N!` names), `gap`
/// (the page's row) and any other cell by its text. Numbers, functions and the unit `in` are no cells.
fn cells_of(formula: &str, shape_id: u32, cell: &str) -> Vec<String> {
    let mut found = BTreeSet::new();
    let mut word = String::new();
    let chars: Vec<char> = formula.chars().chain(std::iter::once(' ')).collect();
    for (at, c) in chars.iter().enumerate() {
        if c.is_alphanumeric() || matches!(c, '_' | '.' | '!') {
            word.push(*c);
            continue;
        }
        let said = std::mem::take(&mut word);
        let call = chars[at..].iter().find(|c| !c.is_whitespace()) == Some(&'(');
        if said.is_empty() || said.starts_with(|d: char| d.is_ascii_digit() || d == '.') || call || said == "in" {
            continue;
        }
        found.insert(if said.eq_ignore_ascii_case(cell) {
            "own".to_owned()
        } else if said.eq_ignore_ascii_case(&format!("Sheet.{shape_id}!{cell}")) {
            "shape".to_owned()
        } else if said == "ThePage!User.msvDGCalloutGap" {
            "gap".to_owned()
        } else {
            said
        });
    }
    found.into_iter().collect()
}

/// The cells the seven places refer to, across and up, by the words of [`cells_of`], in the order of [`SEVEN`].
const ACROSS: [&[&str]; 7] = [&["gap", "own"], &[], &["own"], &["shape"], &["own", "shape"], &["shape"], &["gap", "own", "shape"]];

/// What a member's pins give for the seven places, across and up: for a shape `shape` wide and high, a member `own` wide and high.
fn seven_values(shape: (f64, f64), own: (f64, f64)) -> ([f64; 7], [f64; 7]) {
    (
        [-own.0 * 0.5 - GAP, 0.0, own.0 * 0.5, shape.0 * 0.5, shape.0 - own.0 * 0.5, shape.0, shape.0 + own.0 * 0.5 + GAP],
        [-own.1 * 0.5 - GAP, 0.0, own.1 * 0.5, shape.1 * 0.5, shape.1 - own.1 * 0.5, shape.1, shape.1 + own.1 * 0.5 + GAP],
    )
}

#[track_caller]
fn check_pins(member: &Shape, shape_id: u32, k: usize, want: (f64, f64), what: &str) {
    let (across, up) = (formula_of(member, "PinX"), formula_of(member, "PinY"));
    assert_eq!(cells_of(&across, shape_id, "Width"), ACROSS[k], "{what}, item {}: PinX `{across}`", k + 1);
    assert_eq!(cells_of(&up, shape_id, "Height"), ACROSS[k], "{what}, item {}: PinY `{up}`", k + 1);
    let (x, y) = (num_of(member, "PinX"), num_of(member, "PinY"));
    close(x, want.0, &format!("{what}: PinX of item {}", k + 1));
    close(y, want.1, &format!("{what}: PinY of item {}", k + 1));
    // Left Edge and Bottom Edge are the number 0, with no formula, as the reference writes them.
    assert_eq!((across.is_empty(), up.is_empty()), (k == 1, k == 1), "{what}, item {}: a number only at Left Edge and Bottom Edge", k + 1);
}

#[test]
fn on_the_definition_each_pin_refers_only_to_the_cells_its_place_needs_and_no_row_of_diacraft_says_the_place() {
    let mut s = blank_session();
    define(&mut s, "Data Graphic", seven());
    let master = named(doc(&s), "Data Graphic");
    assert!(all_row_names(master).iter().all(|n| n != "DiaCraftHorizontal" && n != "DiaCraftVertical"), "no row names the place");
    let group = top(master);
    let size = (num_of(group, "Width"), num_of(group, "Height"));
    // The members stand in the reverse of the list: item 7 first.
    let members: Vec<&Shape> = group.children.iter().rev().map(|c| &**c).collect();
    assert_eq!(members.len(), 7);
    for (k, member) in members.iter().enumerate() {
        let (across, up) = seven_values(size, (num_of(member, "Width"), num_of(member, "Height")));
        // Each `PinX` has the values the census read (-0.7292, 0, 0.6667, 0.6667, 0.6667, 1.3333, 2.0625); the heights are DiaCraft's own.
        check_pins(member, group.id, k, (across[k], up[k]), "the definition");
        close(num_of(member, "Width"), 1.3333, "a member as wide as the top group");
    }
    close(num_of(members[0], "PinX"), -0.7292, "Far Left");
    close(num_of(members[6], "PinX"), 2.0625, "Far Right");
    check_session(&s).unwrap();
}

#[test]
fn on_the_page_each_pin_refers_only_to_the_cells_its_place_needs_with_the_host_as_the_shape() {
    let mut s = blank_session();
    let a = square(&mut s);
    define(&mut s, "Seven", seven());
    give(&mut s, "Seven", &[a]);
    for (k, member) in items(&s, a).iter().enumerate() {
        let (across, up) = seven_values((1.0, 1.0), (num(&s, member.id, "Width"), num(&s, member.id, "Height")));
        check_pins(member, a, k, (across[k], up[k]), "the page");
    }
    check_session(&s).unwrap();
}

#[test]
fn items_stacked_at_one_own_place_keep_the_stack_up_and_the_pin_across_refers_to_the_cells_of_its_place() {
    let mut s = blank_session();
    let a = square(&mut s);
    define(&mut s, "Pair", json!([callout_at("{Owner}", "left", "top"), callout_at("{Progress}", "left", "top")]));
    give(&mut s, "Pair", &[a]);
    let pair = items(&s, a);
    for member in &pair {
        assert_eq!(cells_of(&formula_of(member, "PinX"), a, "Width"), ["own"], "Left refers to the item's own width alone");
    }
    // The second stands right under the first, the pair against the top of the square.
    let (first, second) = (local_box(&s, pair[0].id), local_box(&s, pair[1].id));
    close(first.3, 1.0, "the stack's top is the square's top");
    close(first.1, second.3, "the second touches the first");
    assert!(formula_of(&pair[1], "PinY").contains("Sheet."), "{}", formula_of(&pair[1], "PinY"));
    check_session(&s).unwrap();
}

#[test]
fn a_callout_offset_moves_an_own_place_in_the_formula_and_a_left_edge_is_then_a_number() {
    let mut s = blank_session();
    let a = square(&mut s);
    let moved = |h: &str, v: &str, offset: &str| {
        let mut item = callout_at("{Owner}", h, v);
        item["details"] = json!({"Callout Offset": offset});
        item
    };
    define(&mut s, "Off", json!([moved("far_right", "middle", "Right"), moved("left_edge", "bottom_edge", "Left")]));
    give(&mut s, "Off", &[a]);
    let found = items(&s, a);
    close(local_box(&s, found[0].id).0, 1.0 + GAP + 0.125, "Far Right, moved right");
    assert_eq!(cells_of(&formula_of(&found[0], "PinX"), a, "Width"), ACROSS[6], "{}", formula_of(&found[0], "PinX"));
    assert_eq!(formula_of(&found[1], "PinX"), "", "Left Edge, moved left, is a number");
    close(num(&s, found[1].id, "PinX"), -0.125, "its value");
    check_session(&s).unwrap();
}

#[test]
fn the_pin_of_an_item_moved_by_a_callout_offset_holds_the_amount_of_the_drawings_units_and_is_still_our_own_after_a_redraw() {
    // 1/8 in on a US page and 3 mm on a metric one, in the formula and in the number a Left Edge pin holds; a redraw (a resize of the shape) keeps the item where its pins say, as it does for a pin of ours.
    for (metric, amount, said) in [(false, 0.125, "0.125 in"), (true, 3.0 / 25.4, "0.118110236 in")] {
        let mut s = blank_session();
        if metric {
            run(&mut s, "page.scale", json!({"page": 1, "paper": 1, "paper_unit": "mm", "drawing": 1, "drawing_unit": "mm"}));
        }
        let a = square(&mut s);
        let moved = |h: &str, v: &str, offset: &str| {
            let mut item = callout_at("{Owner}", h, v);
            item["details"] = json!({"Callout Offset": offset});
            item
        };
        define(&mut s, "Off", json!([moved("far_right", "middle", "Right"), moved("left_edge", "bottom_edge", "Left")]));
        give(&mut s, "Off", &[a]);
        let found = items(&s, a);
        assert!(formula_of(&found[0], "PinX").ends_with(&format!("+{said}")), "{metric}: {}", formula_of(&found[0], "PinX"));
        close(num(&s, found[1].id, "PinX"), -amount, &format!("{metric}: a Left Edge pin holds the number"));
        // Its item is changed to move the other way: both members, which stand where DiaCraft put them, are moved by the new amount.
        run(
            &mut s,
            "data_graphic.edit",
            json!({"name": "Off", "items": [moved("far_right", "middle", "Left"), moved("left_edge", "bottom_edge", "Right")]}),
        );
        let now = items(&s, a);
        close(local_box(&s, now[0].id).0, 1.0 + GAP - amount, &format!("{metric}: Far Right, moved left"));
        close(num(&s, now[1].id, "PinX"), amount, &format!("{metric}: Left Edge, moved right"));
        check_session(&s).unwrap();
    }
}

// ----: a member at Left Edge and Bottom Edge is DiaCraft's, not one moved by hand -------------------------------------

#[test]
fn a_member_with_pins_of_no_formula_at_left_edge_and_bottom_edge_is_drawn_again_where_its_item_goes() {
    let mut s = blank_session();
    let a = square(&mut s);
    define(&mut s, "Edge", json!([callout_at("{Owner}", "left_edge", "bottom_edge")]));
    give(&mut s, "Edge", &[a]);
    let member = items(&s, a)[0].id;
    assert_eq!((formula_of(&shape(&s, member), "PinX"), formula_of(&shape(&s, member), "PinY")), (String::new(), String::new()));
    // The item moves to Far Right and Above Shape: the member goes there, with its ID.
    run(&mut s, "data_graphic.item", json!({"name": "Edge", "index": 1, "item": callout_at("{Owner}", "far_right", "above")}));
    let now = items(&s, a);
    assert_eq!(now.iter().map(|m| m.id).collect::<Vec<_>>(), [member], "the same member");
    let b = local_box(&s, member);
    close(b.0, 1.0 + GAP, "the left edge a gap from the square");
    close(b.1, 1.0 + GAP, "the bottom edge a gap above it");

    // A member a person moved by hand keeps its place: the pins hold a number that is no Left Edge's.
    run(&mut s, "data_graphic.item", json!({"name": "Edge", "index": 1, "item": callout_at("{Owner}", "left_edge", "bottom_edge")}));
    run(&mut s, "shape.move", json!({"ids": [member], "dx": 0.5, "dy": 0.75}));
    let held = (num(&s, member, "PinX"), num(&s, member, "PinY"));
    run(&mut s, "data_graphic.edit", json!({"name": "Edge", "default_position": {"horizontal": "far_left"}}));
    assert_eq!((num(&s, member, "PinX"), num(&s, member, "PinY")), held, "the hand's place wins");
    check_session(&s).unwrap();
}

// ----: a Color by Value item first --------------------------------------------------------------------------------------

#[test]
fn a_color_by_value_item_is_first_in_the_list_after_it_is_written_and_a_move_of_it_changes_nothing() {
    let mut s = blank_session();
    define(&mut s, "Data Graphic", seven());
    let added = run(&mut s, "data_graphic.item", json!({"name": "Data Graphic", "item": {"type": "color_by_value", "field": "{Status}"}}));
    assert_eq!(added["index"], 1, "it stands first once the definition is written");
    let listed = |s: &mut Session| -> Vec<String> {
        let said = run(s, "data_graphic.list", json!({}));
        said["definitions"][0]["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|i| format!("{}:{}", i["type"].as_str().unwrap(), i["field"].as_str().unwrap()))
            .collect()
    };
    let mut want = vec!["color_by_value:{Status}".to_owned()];
    want.extend(std::iter::repeat_n("text:{Owner}".to_owned(), 7));
    assert_eq!(listed(&mut s), want);
    assert_eq!(master_row(&s, "Data Graphic", "visDGNextItemID").as_deref(), Some("9"));

    // A move of it, and one past it, changes nothing: no step.
    let steps = s.history().map_or(0, |h| h.undo_len());
    for (index, to) in [(1, 2), (1, 8), (2, 1), (8, 1)] {
        let moved = run(&mut s, "data_graphic.item_move", json!({"name": "Data Graphic", "index": index, "to": to}));
        assert_eq!(moved["changed"], false, "{index} to {to}");
    }
    // The list given again as it is listed is no change.
    let again = run(&mut s, "data_graphic.list", json!({}))["definitions"][0]["items"].clone();
    assert_eq!(run(&mut s, "data_graphic.edit", json!({"name": "Data Graphic", "items": again}))["changed"], false);
    assert_eq!(s.history().map_or(0, |h| h.undo_len()), steps);

    // A save and a reopen list it in the same order.
    let dir = crate::native_common::Dir::new();
    let path = dir.path("first.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut opened = blank_session();
    run(&mut opened, "file.open", json!({"path": path}));
    assert_eq!(listed(&mut opened), want);
    check_session(&s).unwrap();
}

#[test]
fn the_seven_places_survive_a_save_and_a_reopen_by_the_cells_their_pins_refer_to() {
    let mut s = blank_session();
    define(&mut s, "Data Graphic", seven());
    let dir = crate::native_common::Dir::new();
    let path = dir.path("seven.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut opened = blank_session();
    run(&mut opened, "file.open", json!({"path": path}));
    let listed = run(&mut opened, "data_graphic.list", json!({}))["definitions"][0]["items"].clone();
    for (k, item) in listed.as_array().unwrap().iter().enumerate() {
        assert_eq!((&item["horizontal"], &item["vertical"], &item["use_default_position"]), (&json!(k), &json!(k), &json!(false)), "item {}", k + 1);
    }
    check_session(&opened).unwrap();
}
