//! Where the words of the UML masters stand, and the stick man (the owner's rulings (a) and (a) of 2026-12-09): an actor's name is one line under the
//! figure, a heading, a name compartment, a tab and a tag hold the words their spec rows name, and the stick figure is a round head over a torso, arms and legs that meet. Every test reads a real
//! drop through the commands a person uses.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, SheetRef, TextPart};
use serde_json::{Value, json};

use crate::Session;

fn session() -> Session {
    let mut s = Session::new();
    s.execute("file.new", &json!({"units": "metric"})).unwrap();
    s
}

fn run(s: &mut Session, command: &str, params: Value) -> Value {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
}

/// Drops `master` of `stencil` on page 1 and answers its ID.
fn drop_on(s: &mut Session, stencil: &str, master: &str) -> u32 {
    let made = run(s, "shape.drop", json!({"stencil": stencil, "master": master, "x": 5.0, "y": 5.0, "page": 1}));
    u32::try_from(made["id"].as_u64().unwrap()).unwrap()
}

/// What the formula `condition` says of the shape `id`: whether it holds (`IF(condition,1,0)`).
fn holds(s: &mut Session, id: u32, condition: &str) -> bool {
    let answer = run(s, "sheet.evaluate", json!({"id": id, "page": 1, "formula": format!("IF({condition},1,0)")}));
    answer["value"].as_f64().is_some_and(|v| v > 0.5)
}

/// A number a cell of the shape reads, through its master.
fn number(doc: &Document, id: u32, name: &str) -> f64 {
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    Resolver::new(doc)
        .resolve(&SheetRef::Shape(at), &CellAddr::direct(name))
        .and_then(|r| r.value.cell?.value.as_ref()?.number())
        .unwrap_or_else(|| panic!("no number in {name} of shape {id}"))
}

/// The characters the shape shows: its own text, or its master's.
fn words(doc: &Document, id: u32) -> String {
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let res = Resolver::new(doc);
    let text = doc
        .shape(&at)
        .unwrap()
        .text
        .clone()
        .or_else(|| res.master_step(&at).ok().flatten().and_then(|step| res.shape(&step.shape).and_then(|master| master.text.clone())));
    text.iter()
        .flat_map(|t| t.parts.iter())
        .filter_map(|part| match part {
            TextPart::Chars(c) => Some(c.to_string()),
            _ => None,
        })
        .collect()
}

fn members(doc: &Document, id: u32) -> Vec<u32> {
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    doc.shape(&at).unwrap().children.iter().map(|m| m.id).collect()
}

// ---- the actors' names ------------------------------------------------------------------------------------------------------------------

#[test]
fn an_actors_typed_name_is_one_line_in_a_block_hanging_under_the_figure() {
    let mut wrong = Vec::new();
    for (stencil, master) in [("uml-usecase", "uml-usecase.actor"), ("uml-communication", "uml-communication.actor")] {
        let mut s = session();
        let id = drop_on(&mut s, stencil, master);
        run(&mut s, "shape.set_text", json!({"id": id, "text": "Customer"}));
        for (what, condition) in [
            ("the words are one line in the block (no letter by letter break)", "TEXTHEIGHT(TheText,TxtWidth)<=TxtHeight+0.001"),
            ("the block is as wide as its words", "TxtWidth>=TEXTWIDTH(TheText)-0.001"),
            ("the block's top is the figure's bottom edge or lower", "TxtPinY-TxtLocPinY+TxtHeight<=0.001"),
            ("the block is centred under the figure", "ABS(TxtPinX-Width*0.5)<0.001"),
        ] {
            if !holds(&mut s, id, condition) {
                wrong.push(format!("{master}: {what}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{} of the actors' name rules fail:\n{}", wrong.len(), wrong.join("\n"));
}

// ---- the stick man ----------------------------------------------------------------------------------------------------------------------

/// What the shape's `Geometry` sections draw: the circles (centre, x radius, y radius) and the open strokes, each as its points. A closed outline (the unseen box of a figure) is left out, and so is
/// a stroke that goes below the box (a lifeline's stem).
/// A circle: its centre, its x radius and its y radius.
type Circle = ((f64, f64), f64, f64);

/// An open stroke: its points.
type Stroke = Vec<(f64, f64)>;

fn figure(doc: &Document, id: u32) -> (Vec<Circle>, Vec<Stroke>) {
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let sheet = SheetRef::Shape(at);
    let res = Resolver::new(doc);
    let (mut circles, mut lines) = (Vec::new(), Vec::new());
    for key in res.effective_sections(&sheet, "Geometry").unwrap_or_default() {
        let rows = res.effective_rows(&sheet, &key).unwrap_or_default();
        let value = |row: &RowKey, name: &str| -> f64 {
            res.resolve(&sheet, &CellAddr::in_row("Geometry", key.ix, row.clone(), name))
                .and_then(|r| r.value.cell?.value.as_ref()?.number())
                .unwrap_or(f64::NAN)
        };
        if let [row] = rows.as_slice()
            && row.row_type.as_deref() == Some("Ellipse")
        {
            let (x, y) = (value(&row.key, "X"), value(&row.key, "Y"));
            circles.push(((x, y), value(&row.key, "A") - x, value(&row.key, "D") - y));
            continue;
        }
        let points: Vec<(f64, f64)> = rows.iter().map(|row| (value(&row.key, "X"), value(&row.key, "Y"))).collect();
        let closed = points.len() > 2 && points.first() == points.last();
        if !closed && points.iter().all(|p| p.1 >= -1e-9) {
            lines.push(points);
        }
    }
    (circles, lines)
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

/// Whether the figure is a man: one round head, and four strokes of one straight segment each (a torso under the head, arms across it, two legs that start at the torso's foot).
fn is_a_joined_man(circles: &[Circle], lines: &[Stroke]) -> Result<(), String> {
    let [(centre, rx, ry)] = circles else { return Err(format!("{} heads", circles.len())) };
    if !(near(*rx, *ry) && *rx > 0.0) {
        return Err(format!("the head is an oval of {rx} by {ry}"));
    }
    if lines.len() != 4 || lines.iter().any(|l| l.len() != 2) {
        return Err(format!(
            "the strokes are {:?} points each, not four of two (a corner is rounded open by a theme)",
            lines.iter().map(Vec::len).collect::<Vec<_>>()
        ));
    }
    let vertical: Vec<&Stroke> = lines.iter().filter(|l| near(l[0].0, l[1].0)).collect();
    let [torso] = vertical.as_slice() else { return Err(format!("{} vertical strokes", vertical.len())) };
    let (top, foot) = if torso[0].1 > torso[1].1 { (torso[0], torso[1]) } else { (torso[1], torso[0]) };
    if !(near(top.0, centre.0) && near(top.1, centre.1 - ry)) {
        return Err(format!("the torso's top {top:?} is not the head's foot ({}, {})", centre.0, centre.1 - ry));
    }
    let arms: Vec<&Stroke> = lines.iter().filter(|l| near(l[0].1, l[1].1)).collect();
    let [arms] = arms.as_slice() else { return Err(format!("{} level strokes", arms.len())) };
    let (left, right) = (arms[0].0.min(arms[1].0), arms[0].0.max(arms[1].0));
    if !(arms[0].1 < top.1 && arms[0].1 > foot.1 && left < top.0 && right > top.0) {
        return Err(format!("the arms {arms:?} do not cross the torso {torso:?}"));
    }
    let legs: Vec<&Stroke> = lines.iter().filter(|l| !near(l[0].0, l[1].0) && !near(l[0].1, l[1].1)).collect();
    if legs.len() != 2 {
        return Err(format!("{} legs", legs.len()));
    }
    let mut sides = Vec::new();
    for leg in legs {
        let (start, end) = if near(leg[0].0, foot.0) && near(leg[0].1, foot.1) { (leg[0], leg[1]) } else { (leg[1], leg[0]) };
        if !(near(start.0, foot.0) && near(start.1, foot.1) && end.1 < foot.1) {
            return Err(format!("a leg {leg:?} does not start at the torso's foot {foot:?} and go down"));
        }
        sides.push(end.0 < foot.0);
    }
    if sides[0] == sides[1] {
        return Err("both legs go to one side".to_owned());
    }
    Ok(())
}

#[test]
fn an_actors_figure_is_a_round_head_over_a_torso_with_arms_across_and_two_legs_from_its_foot() {
    let mut wrong = Vec::new();
    for (stencil, master) in
        [("uml-usecase", "uml-usecase.actor"), ("uml-communication", "uml-communication.actor"), ("uml-sequence", "uml-sequence.actor-lifeline")]
    {
        let mut s = session();
        let id = drop_on(&mut s, stencil, master);
        let (circles, lines) = figure(s.document().unwrap(), id);
        if let Err(why) = is_a_joined_man(&circles, &lines) {
            wrong.push(format!("{master}: {why}"));
        }
    }
    assert!(wrong.is_empty(), "{} figures are not a man whose limbs meet:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn an_actor_lifelines_figure_stands_on_the_box_where_its_name_is_not() {
    let mut s = session();
    let id = drop_on(&mut s, "uml-sequence", "uml-sequence.actor-lifeline");
    let doc = s.document().unwrap();
    let height = number(doc, id, "Height");
    let (circles, lines) = figure(doc, id);
    let lowest = lines.iter().flatten().map(|p| p.1).chain(circles.iter().map(|(c, _, ry)| c.1 - ry)).fold(f64::INFINITY, f64::min);
    assert!(lowest >= height - 1e-6, "the figure reaches down to {lowest} in the box, which is {height} tall and holds the name");
    assert!(lines.iter().flatten().any(|p| p.1 > height * 1.5), "the figure stands taller than the box");
    run(&mut s, "shape.set_text", json!({"id": id, "text": "Customer"}));
    assert!(holds(&mut s, id, "TEXTHEIGHT(TheText,TxtWidth)<=TxtHeight+0.001"), "the name is one line in its block");
}

// ---- the words of the masters with a tab, a heading or a compartment -------------------------------------------------------------------

/// The block's edges as formulas of the shape: its left, bottom, right and top.
const LEFT: &str = "TxtPinX-TxtLocPinX";
const BOTTOM: &str = "TxtPinY-TxtLocPinY";
const RIGHT: &str = "TxtPinX-TxtLocPinX+TxtWidth";
const TOP: &str = "TxtPinY-TxtLocPinY+TxtHeight";

#[test]
fn the_words_of_a_heading_a_name_compartment_a_tab_and_a_front_face_stand_in_that_part_of_the_figure() {
    // A strip across the top of the box, no more than 0.45 in tall.
    let strip = format!("AND({TOP}>=Height-0.001,{BOTTOM}>=Height-0.45,{RIGHT}<=Width+0.001,{LEFT}>=-0.001)");
    // The tab of a package: the top of the box, as tall as the tab (7.5 mm) and no wider than the tab (0.4 of the box).
    let tab = format!("AND({TOP}>=Height-0.001,{BOTTOM}>=Height-0.3,{RIGHT}<=Width*0.4+0.001,{LEFT}>=-0.001)");
    // The body of a state under its name compartment (7.9 mm, 0.311 in).
    let body = format!("AND({BOTTOM}>=-0.001,{TOP}<=Height-0.3,{RIGHT}<=Width+0.001)");
    // The top of a node's front face: under the top face (0.125 in) and the keyword line (0.278 in), a strip, left of the side face.
    let face = format!("AND({TOP}<=Height-0.39,{TOP}>=Height-0.42,{BOTTOM}>=Height-0.75,{RIGHT}<=Width-0.1,{LEFT}>=-0.001)");
    let cases: [(&str, &str, &str, &str); 14] = [
        ("uml-usecase", "uml-usecase.subject", "the heading strip", &strip),
        ("uml-state", "uml-state.state", "the name compartment", &strip),
        ("uml-state", "uml-state.submachine-state", "the name compartment", &strip),
        ("uml-state", "uml-state.composite-state", "the name strip", &strip),
        ("uml-state", "uml-state.state-with-internal-behavior", "the body under the compartment", &body),
        ("uml-class", "uml-class.package", "the tab", &tab),
        ("uml-component", "uml-component.package", "the tab", &tab),
        ("uml-deployment", "uml-deployment.package", "the tab", &tab),
        ("uml-deployment", "uml-deployment.node", "the top of the front face", &face),
        ("uml-deployment", "uml-deployment.node-instance", "the top of the front face", &face),
        // The alternative fragment's operator stands in its tag (20 by 8 mm, at the top left).
        (
            "uml-sequence",
            "uml-sequence.alternative-fragment",
            "the tag",
            &format!("AND({TOP}>=Height-0.001,{BOTTOM}>=Height-0.32,{RIGHT}<=0.8,{LEFT}>=-0.001)"),
        ),
        // A fragment's guard: beside the tag (right of 0.8 in), at the top.
        (
            "uml-sequence",
            "uml-sequence.loop-fragment",
            "the strip beside the tag",
            &format!("AND({TOP}>=Height-0.001,{BOTTOM}>=Height-0.32,{LEFT}>=0.8,{RIGHT}<=Width+0.001)"),
        ),
        (
            "uml-sequence",
            "uml-sequence.optional-fragment",
            "the strip beside the tag",
            &format!("AND({TOP}>=Height-0.001,{BOTTOM}>=Height-0.32,{LEFT}>=0.8,{RIGHT}<=Width+0.001)"),
        ),
        (
            "uml-sequence",
            "uml-sequence.other-fragment",
            "the strip beside the tag",
            &format!("AND({TOP}>=Height-0.001,{BOTTOM}>=Height-0.32,{LEFT}>=0.8,{RIGHT}<=Width+0.001)"),
        ),
    ];
    let mut wrong = Vec::new();
    for (stencil, master, part, condition) in cases {
        let mut s = session();
        let id = drop_on(&mut s, stencil, master);
        // A group may send the words to a member, or refuse them: the block is the master's either way.
        drop(s.execute("shape.set_text", &json!({"id": id, "text": "Name"})));
        if !holds(&mut s, id, condition) {
            wrong.push(format!("{master}: the block does not lie in {part}"));
        }
    }
    assert!(wrong.is_empty(), "{} of {} masters keep their words off the part the spec names:\n{}", wrong.len(), cases.len(), wrong.join("\n"));
}

#[test]
fn a_loop_an_optional_and_an_other_fragment_hold_their_operator_in_the_tag_and_their_guard_as_the_shapes_own_words() {
    let mut wrong = Vec::new();
    for (master, operator) in
        [("uml-sequence.loop-fragment", "loop"), ("uml-sequence.optional-fragment", "opt"), ("uml-sequence.other-fragment", "title")]
    {
        let mut s = session();
        let id = drop_on(&mut s, "uml-sequence", master);
        let doc = s.document().unwrap();
        let parts = members(doc, id);
        let [_frame, tag] = parts.as_slice() else {
            wrong.push(format!("{master}: {} members, wanted the frame and the tag", parts.len()));
            continue;
        };
        if words(doc, *tag) != operator {
            wrong.push(format!("{master}: the tag holds {:?}, wanted {operator:?}", words(doc, *tag)));
        }
        if words(doc, id) != "[parameters]" {
            wrong.push(format!("{master}: the shape's own words are {:?}, wanted the guard", words(doc, id)));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
