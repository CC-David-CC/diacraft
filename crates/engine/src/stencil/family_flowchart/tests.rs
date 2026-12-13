//! The core Flowchart families against their specifications, through the commands a person's program runs: each master's place in its stencil and its name, and on a drop on a
//! metric page its size, connection points, Shape Data, menu, text and layers. The expected values are the specifications' own test vectors (`vectors.rs`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use diacraft_doc::{CellAddr, Owner, Resolver, RowKey, SheetRef};
use serde_json::{Value, json};

use crate::Session;
use crate::stencil::flowchart::b01_tests::{blank, layers, menu, metric, number, run};

mod vectors;

/// What the vectors of one master expect.
pub(super) struct Vector {
    pub id: &'static str,
    pub name: &'static str,
    pub stencil: &'static str,
    pub size_mm: Option<(f64, f64)>,
    pub length_mm: Option<f64>,
    pub points: Option<(usize, &'static [(f64, f64)])>,
    pub data: Option<&'static [&'static str]>,
    pub menu: Option<&'static [&'static str]>,
    pub layers: Option<&'static [&'static str]>,
    /// Point size, horizontal alignment (0 left, 1 centre, 2 right) and vertical alignment (0 top, 1 middle, 2 bottom).
    pub text: Option<(f64, u8, u8)>,
}

/// What DiaCraft does not do as a vector says, each by name: the master and the thing that differs. A gap that closes fails the test until it is taken off.
const GAPS: [(&str, &str); 11] = [
    // A lane's Insert Before and Insert After are the window's (the Swimlane rows of a lane's right-click menu, "Insert Swimlane Before" and "Insert Swimlane After"): the reference's lane
    // holds no Actions row for them either (M11), so  lists none.
    ("xfunc.swimlane", "menu"),
    ("xfunc.swimlane-vertical", "menu"),
    // A Separator splits a phase of DiaCraft's flowchart, whose phase is the band between two separators and not a line of no width (M5).
    ("xfunc.separator", "size mm"),
    ("xfunc.separator-vertical", "size mm"),
    // Right-Angle, Straight and Curved Connector and Reset Connector are the window's connector rows, and Insert 'Pool / Lane' Before and After its lane rows: no Actions row holds them.
    ("bpmn.sequence-flow", "menu"),
    ("bpmn.message-flow", "menu"),
    ("bpmn.association", "menu"),
    ("bpmn.pool", "menu"),
    // DiaCraft shows a menu in the order of its rows; the reference showed Activity Type after Call and after Boundary, whose rows come later.
    ("bpmn.task", "menu"),
    ("bpmn.sub-process", "menu"),
    // A data object keeps DiaCraft's own Data Role row (its input and output arrows) after the spec's ten.
    ("bpmn.data-object", "shape data"),
];

/// The stencils this task adds: nothing is listed in them but the specification's masters.
const NEW: [&str; 5] = ["flowchart-misc", "idef0", "sdl", "pin-marking", "process-steps"];

fn stencil_listing(s: &mut Session, stencil: &str) -> Vec<(String, String)> {
    run(s, "stencil.open", json!({"id": stencil}));
    let answer = run(s, "stencil.list", json!({}));
    let found = answer["stencils"].as_array().unwrap().iter().find(|e| e["id"] == stencil).unwrap_or_else(|| panic!("{stencil} is not listed"));
    found["masters"].as_array().unwrap().iter().map(|m| (m["id"].as_str().unwrap().to_owned(), m["name"].as_str().unwrap().to_owned())).collect()
}

#[test]
fn each_specified_master_is_listed_by_its_stencil_in_the_specifications_order_and_by_its_name() {
    let mut expected: BTreeMap<&str, Vec<(String, String)>> = BTreeMap::new();
    for v in vectors::VECTORS.iter() {
        expected.entry(v.stencil).or_default().push((v.id.to_owned(), v.name.to_owned()));
    }
    // The stencil's own eight come first, and Bent Arrow, one of them, serves the reference's Bent Arrow from there.
    if let Some(arrows) = expected.get_mut("arrows") {
        arrows.sort_by_key(|(id, _)| id != "arrows.bent");
    }
    let mut wrong = Vec::new();
    for (stencil, want) in &expected {
        let mut s = blank();
        let listed = stencil_listing(&mut s, stencil);
        let kept: Vec<(String, String)> = listed.iter().filter(|(id, _)| want.iter().any(|(w, _)| w == id)).cloned().collect();
        if kept != *want {
            wrong.push(format!("{stencil}: listed {kept:?}\nexpected {want:?}"));
        }
        if NEW.contains(stencil) && listed.len() != want.len() {
            wrong.push(format!("{stencil}: lists {} masters and the specification {}", listed.len(), want.len()));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The cell of a shape on page 1 as a number, if the shape holds it or takes it from its master or styles.
fn held(s: &mut Session, id: u32, cell: &CellAddr) -> Option<f64> {
    let doc = s.document()?;
    let at = doc.find_shape(Owner::Page(1), id)?;
    let res = Resolver::new(doc);
    let found = res.resolve(&SheetRef::Shape(at), cell)?;
    found.value.cell.and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number)
}

/// Connection points as shares of the width and height from the lower left corner of the box, to a thousandth. A shape of no height has no share of it: a point on its line is given as no
/// number, and one off the line as 999.
fn shares(s: &mut Session, id: u32) -> Vec<(f64, f64)> {
    let (w, h) = (number(s, id, "Width"), number(s, id, "Height"));
    let (x0, y0) = (number(s, id, "PinX") - number(s, id, "LocPinX"), number(s, id, "PinY") - number(s, id, "LocPinY"));
    let round = |v: f64| (v * 1000.0).round() / 1000.0;
    let up = |y: f64| {
        if h.abs() > 1e-9 {
            round((y - y0) / h)
        } else if (y - y0).abs() < 1e-6 {
            f64::NAN
        } else {
            999.0
        }
    };
    crate::draw::connection_points(s.document().unwrap(), 1, id).iter().map(|p| (round((p.x - x0) / w), up(p.y))).collect()
}

/// The name of the menu row whose item shows `label`.
fn row_of(s: &mut Session, id: u32, label: &str) -> String {
    let items = run(s, "shape.actions", json!({"id": id}));
    items["items"].as_array().unwrap().iter().find(|i| i["label"] == label).map_or_else(String::new, |i| i["row"].as_str().unwrap().to_owned())
}

/// What differs between a drop and its vectors, in words.
fn differences(v: &Vector) -> Vec<String> {
    let mut s = blank();
    metric(&mut s);
    // A Separator on a bare page is refused: it is dropped onto the flowchart a Swimlane of its direction makes, where it splits the phase.
    let lane = match v.id {
        "xfunc.separator" => Some("xfunc.swimlane"),
        "xfunc.separator-vertical" => Some("xfunc.swimlane-vertical"),
        _ => None,
    };
    if let Some(lane) = lane {
        run(&mut s, "shape.drop", json!({"master": lane, "page": 1, "x": 4.0, "y": 4.0}));
    }
    let answer = match s.execute("shape.drop", &json!({"master": v.id, "page": 1, "x": 4.0, "y": 4.0})) {
        Ok(answer) => answer,
        Err(why) => return vec![format!("{}: not dropped: {why}", v.id)],
    };
    let mut id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    // A pool's drop makes the structure and answers its frame. Pool / Lane's size is the frame's, and its other vectors are of its lane (M19).
    let frame = id;
    if v.id == "bpmn.pool" {
        let info = run(&mut s, "swimlane.info", json!({"page": 1}));
        id = u32::try_from(info["structures"][0]["lanes"][0]["id"].as_u64().unwrap()).unwrap();
    }
    let mut wrong = Vec::new();
    let mut say = |what: &str, got: Value, want: Value| wrong.push(format!("{} {what}: {got} expected {want}", v.id));
    if let Some((w, h)) = v.size_mm {
        let sized = if v.id == "bpmn.pool" { frame } else { id };
        let got = (number(&mut s, sized, "Width") * 25.4, number(&mut s, sized, "Height") * 25.4);
        if (got.0 - w).abs() > 0.005 || (got.1 - h).abs() > 0.005 {
            say("size mm", json!(got), json!((w, h)));
        }
    }
    if let Some(length) = v.length_mm {
        let (dx, dy) = (number(&mut s, id, "EndX") - number(&mut s, id, "BeginX"), number(&mut s, id, "EndY") - number(&mut s, id, "BeginY"));
        let got = dx.hypot(dy) * 25.4;
        if (got - length).abs() > 0.005 {
            say("length mm", json!(got), json!(length));
        }
    }
    if let Some((count, at)) = v.points {
        let got = shares(&mut s, id);
        // On a line of no height the specification's share is of its axis: the bottom edge or the middle, which are one.
        let near = |a: &(f64, f64), b: &(f64, f64)| {
            (a.0 - b.0).abs() <= 0.0015 && if b.1.is_nan() { a.1 == 0.0 || a.1 == 0.5 } else { (a.1 - b.1).abs() <= 0.0015 }
        };
        if got.len() != count || !at.iter().zip(&got).all(|(a, b)| near(a, b)) {
            say("connection points", json!(got), json!((count, at)));
        }
    }
    if let Some(labels) = v.data {
        // A vector names every row, the hidden ones too (BPMN's `Id`, `Name` and `ElementType`).
        let fields = run(&mut s, "shapedata.list", json!({"id": id, "page": 1, "hidden": true}));
        let got: Vec<String> = fields["fields"].as_array().unwrap().iter().map(|f| f["label"].as_str().unwrap().to_owned()).collect();
        if got != labels {
            say("shape data", json!(got), json!(labels));
        }
    }
    if let Some(items) = v.menu {
        // A vector names the menu's own items: a row in a flyout is under one of them (M11).
        let got: Vec<String> = menu(&mut s, id)
            .into_iter()
            .filter(|label| {
                let row = row_of(&mut s, id, label);
                held(&mut s, id, &CellAddr::in_row("Actions", None, RowKey::name(&row), "FlyoutChild")).is_none_or(|n| n == 0.0)
            })
            .collect();
        if got != items {
            say("menu", json!(got), json!(items));
        }
    }
    if let Some(names) = v.layers {
        let mut want: Vec<&str> = names.to_vec();
        want.sort_unstable();
        let got = layers(&mut s, id);
        if got != want {
            say("layers", json!(got), json!(want));
        }
    }
    if let Some((pt, across, down)) = v.text {
        let size = held(&mut s, id, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Size")).map(|inches| inches * 72.0);
        if size.is_none_or(|got| (got - pt).abs() > 0.01) {
            say("text size pt", json!(size), json!(pt));
        }
        let horizontal = held(&mut s, id, &CellAddr::in_row("Paragraph", None, RowKey::Ix(0), "HorzAlign")).unwrap_or(1.0);
        let vertical = held(&mut s, id, &CellAddr::direct("VerticalAlign")).unwrap_or(1.0);
        if (horizontal - f64::from(across)).abs() > 0.5 || (vertical - f64::from(down)).abs() > 0.5 {
            say("alignment", json!((horizontal, vertical)), json!((across, down)));
        }
    }
    wrong
}

#[test]
fn each_specified_master_drops_as_the_specifications_vectors_say() {
    let mut wrong = Vec::new();
    let mut tested: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    let mut named = Vec::new();
    for v in vectors::VECTORS.iter() {
        let (gaps, found): (Vec<String>, Vec<String>) =
            differences(v).into_iter().partition(|line| GAPS.iter().any(|(id, what)| line.starts_with(&format!("{id} {what}:"))));
        let count = tested.entry(v.stencil).or_default();
        count.0 += 1;
        count.1 += usize::from(found.is_empty() && gaps.is_empty());
        named.extend(gaps);
        wrong.extend(found);
    }
    println!("vectors per stencil (masters, masters that agree): {tested:?}");
    for (id, what) in GAPS {
        assert!(named.iter().any(|line| line.starts_with(&format!("{id} {what}:"))), "{id}: its {what} now agree; take the gap off the list");
    }
    assert!(wrong.is_empty(), "{} differences\n{}", wrong.len(), wrong.join("\n"));
}
