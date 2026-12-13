//! What the reader makes of a draw.io annotation turned by `direction` and of a label on a flipped shape.
//! The reader makes the shape as S-R13's stand-in and marks it for the engine's step after the read, so the cells
//! here are the stand-in's: the frame of the turned annotation, its text block in that frame, and the pins of a label that a flip does not move.

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_doc::{Shape, Value};
use diacraft_mxfile::{Limits, Read, library, read};

fn model(cells: &str) -> String {
    format!(
        "<mxfile><diagram id=\"p\" name=\"P\"><mxGraphModel pageWidth=\"850\" pageHeight=\"1100\" pageScale=\"1\"><root><mxCell id=\"0\"/><mxCell id=\"1\" parent=\"0\"/>{cells}</root></mxGraphModel></diagram></mxfile>"
    )
}

/// A vertex `id` with `style` and the label `label`, its box x 100, y 100, `w` by `h` px.
fn vtx(id: &str, parent: &str, style: &str, label: &str, w: f64, h: f64) -> String {
    format!(
        "<mxCell id=\"{id}\" value=\"{label}\" style=\"{style}\" vertex=\"1\" parent=\"{parent}\"><mxGeometry x=\"100\" y=\"100\" width=\"{w}\" height=\"{h}\" as=\"geometry\"/></mxCell>"
    )
}

fn read_cells(cells: &str) -> Read {
    read(model(cells).as_bytes(), &Limits::default()).unwrap_or_else(|e| panic!("refused: {e:?}"))
}

/// The one shape of the page of a file of one vertex.
fn only(style: &str, label: &str, w: f64, h: f64) -> Arc<Shape> {
    let read = read_cells(&vtx("a", "1", style, label, w, h));
    read.doc.pages.get(0).and_then(|p| p.shapes.iter().next().cloned()).expect("a shape")
}

fn num(shape: &Shape, cell: &str) -> Option<f64> {
    shape.sheet.cells.get(cell).and_then(|c| c.value.as_ref()).and_then(Value::number)
}

/// A cell's value in degrees, 0 where it holds none.
fn deg(shape: &Shape, cell: &str) -> f64 {
    num(shape, cell).unwrap_or(0.0).to_degrees()
}

fn formula(shape: &Shape, cell: &str) -> Option<String> {
    shape.sheet.cells.get(cell).and_then(|c| c.formula.text()).map(str::to_owned)
}

fn user(shape: &Shape) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for section in shape.sheet.sections.iter().filter(|s| s.name.as_str() == "User") {
        for row in &section.rows {
            let value = row.cells.get("Value").and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned()).unwrap_or_default();
            out.insert(row.name.as_deref().unwrap_or("").to_owned(), value);
        }
    }
    out
}

fn close(a: f64, b: f64, what: &str) {
    assert!((a - b).abs() < 1e-6, "{what}: {a} is not {b}");
}

const ANNOTATION_1: &str = "shape=mxgraph.flowchart.annotation_1;align=left;html=1;whiteSpace=wrap;";
const ANNOTATION_2: &str = "shape=mxgraph.flowchart.annotation_2;align=left;html=1;whiteSpace=wrap;";

/// One way a file may turn an annotation, and the frame the reader makes of it: the keys, the frame's size in inches, `Angle` and `TxtAngle` in degrees, and whether `FlipX` and
/// `FlipY` are set.
type Frame = (&'static str, (f64, f64), f64, f64, (bool, bool));

const FRAMES: [Frame; 14] = [
    // A box 100 by 60 px, each direction.
    ("", (1.0, 0.6), 0.0, 0.0, (false, false)),
    ("direction=south;", (0.6, 1.0), -90.0, 90.0, (false, false)),
    ("direction=west;", (1.0, 0.6), 180.0, 180.0, (false, false)),
    ("direction=north;", (0.6, 1.0), 90.0, -90.0, (false, false)),
    // With `rotation`, which adds to the direction's turn.
    ("direction=west;rotation=30;", (1.0, 0.6), 150.0, 180.0, (false, false)),
    ("direction=south;rotation=30;", (0.6, 1.0), -120.0, 90.0, (false, false)),
    ("direction=north;rotation=30;", (0.6, 1.0), 60.0, -90.0, (false, false)),
    // The two flips change places for `south` and `north`, and a label's turn counts the other way round under one flip.
    ("direction=south;flipV=1;", (0.6, 1.0), -90.0, -90.0, (true, false)),
    ("direction=south;flipH=1;", (0.6, 1.0), -90.0, -90.0, (false, true)),
    ("direction=west;flipH=1;", (1.0, 0.6), 180.0, 180.0, (true, false)),
    ("direction=north;flipH=1;", (0.6, 1.0), 90.0, 90.0, (false, true)),
    ("direction=south;flipH=1;flipV=1;", (0.6, 1.0), -90.0, 90.0, (true, true)),
    ("direction=west;flipV=1;flipH=1;", (1.0, 0.6), 180.0, 180.0, (true, true)),
    ("direction=north;flipV=1;", (0.6, 1.0), 90.0, 90.0, (true, false)),
];

/// An annotation turned by `direction` gets a frame turned by it, with its sides swapped for `south` and `north`, `Angle` the turn and the file's
/// `rotation`, the flips changed about for those two, and `TxtAngle` that takes the direction's turn back (its sign the other way under one flip). It is the shape of the same box on
/// the page: its middle is the cell's.
#[test]
fn dlib_v23_a_turned_annotation_has_the_turned_frame() {
    for (keys, (w, h), angle, text_angle, (flip_x, flip_y)) in FRAMES {
        let shape = only(&format!("{ANNOTATION_1}{keys}"), "Check the totals", 100.0, 60.0);
        close(num(&shape, "Width").unwrap_or(f64::NAN), w, &format!("{keys} Width"));
        close(num(&shape, "Height").unwrap_or(f64::NAN), h, &format!("{keys} Height"));
        close(num(&shape, "PinX").unwrap_or(f64::NAN), 1.5, &format!("{keys} PinX"));
        close(deg(&shape, "Angle"), angle, &format!("{keys} Angle"));
        close(deg(&shape, "TxtAngle"), text_angle, &format!("{keys} TxtAngle"));
        assert_eq!(num(&shape, "FlipX").unwrap_or(0.0) != 0.0, flip_x, "{keys} FlipX");
        assert_eq!(num(&shape, "FlipY").unwrap_or(0.0) != 0.0, flip_y, "{keys} FlipY");
        let user = user(&shape);
        assert_eq!(user.get("drawio_shape").map(String::as_str), Some("mxgraph.flowchart.annotation_1"), "{keys}");
        assert_eq!(user.get("library_master").map(String::as_str), Some("bpmn.text-annotation"), "{keys} is marked for the master");
        let named = ["south", "west", "north"].into_iter().find(|name| keys.contains(&format!("direction={name}")));
        assert_eq!(user.get("drawio_turned").map(String::as_str), named, "{keys}");
        assert_eq!(user.get("drawio_library_values"), None, "{keys}: one of the two rows, never both");
    }
}

/// A label in the box of a turned annotation reads level in the stand-in too: for `south` and `north` the block is as wide as the shape is high.
#[test]
fn dlib_r29_the_stand_ins_block_in_the_turned_frame_is_the_cells_box() {
    for (keys, swapped) in [("", false), ("direction=south;", true), ("direction=west;", false), ("direction=north;", true)] {
        let shape = only(&format!("{ANNOTATION_1}{keys}"), "Check the totals", 100.0, 60.0);
        let (across, down) = if swapped { (Some("Height"), Some("Width")) } else { (None, None) };
        assert_eq!(formula(&shape, "TxtWidth").as_deref(), across, "{keys} TxtWidth");
        assert_eq!(formula(&shape, "TxtHeight").as_deref(), down, "{keys} TxtHeight");
    }
}

/// One label place of and the pins the reader gives it for each of `east`, `south`, `west` and `north`.
type Place = (&'static str, [(&'static str, &'static str); 4]);

const PLACES: [Place; 4] = [
    ("labelPosition=right;", [("Width*1.5", "Height*0.5"), ("Width*0.5", "Height*1.5"), ("-Width*0.5", "Height*0.5"), ("Width*0.5", "-Height*0.5")]),
    ("labelPosition=left;", [("-Width*0.5", "Height*0.5"), ("Width*0.5", "-Height*0.5"), ("Width*1.5", "Height*0.5"), ("Width*0.5", "Height*1.5")]),
    (
        "verticalLabelPosition=top;",
        [("Width*0.5", "Height*1.5"), ("-Width*0.5", "Height*0.5"), ("Width*0.5", "-Height*0.5"), ("Width*1.5", "Height*0.5")],
    ),
    (
        "verticalLabelPosition=bottom;",
        [("Width*0.5", "-Height*0.5"), ("Width*1.5", "Height*0.5"), ("Width*0.5", "Height*1.5"), ("-Width*0.5", "Height*0.5")],
    ),
];

/// The table: a label beside the box of a turned annotation keeps the side of the cell's box the file names, so its pin is that side's in the turned frame, and the
/// block's size changes `Width` and `Height` about for `south` and `north`.
#[test]
fn dlib_v27_a_label_beside_a_turned_annotation_has_the_pin_of_its_side_in_the_frame() {
    for (keys, pins) in PLACES {
        for (way, (pin_x, pin_y)) in ["", "direction=south;", "direction=west;", "direction=north;"].into_iter().zip(pins) {
            let shape = only(&format!("{ANNOTATION_2}{keys}{way}"), "Note", 50.0, 100.0);
            assert_eq!(formula(&shape, "TxtPinX").as_deref(), Some(pin_x), "{keys}{way} TxtPinX");
            assert_eq!(formula(&shape, "TxtPinY").as_deref(), Some(pin_y), "{keys}{way} TxtPinY");
            let quarter = way.contains("south") || way.contains("north");
            let (width, height) = if quarter { ("Height", "Width") } else { ("Width", "Height") };
            assert_eq!(formula(&shape, "TxtWidth").as_deref(), Some(width), "{keys}{way} TxtWidth");
            assert_eq!(formula(&shape, "TxtHeight").as_deref(), Some(height), "{keys}{way} TxtHeight");
            assert_eq!(formula(&shape, "TxtLocPinX").as_deref(), Some("TxtWidth*0.5"), "{keys}{way}");
            assert_eq!(formula(&shape, "TxtLocPinY").as_deref(), Some("TxtHeight*0.5"), "{keys}{way}");
        }
    }
    // A label with both keys takes from each the pin that is not the middle.
    let shape = only(&format!("{ANNOTATION_2}labelPosition=right;verticalLabelPosition=top;direction=south;"), "Note", 50.0, 100.0);
    assert_eq!(formula(&shape, "TxtPinX").as_deref(), Some("-Width*0.5"));
    assert_eq!(formula(&shape, "TxtPinY").as_deref(), Some("Height*1.5"));
    // A flip mirrors the pin's coordinate in the frame, so that the label stays on the side the file names.
    let shape = only(&format!("{ANNOTATION_2}labelPosition=right;direction=south;flipH=1;"), "Note", 50.0, 100.0);
    assert_eq!(formula(&shape, "TxtPinX").as_deref(), Some("Width*0.5"));
    assert_eq!(formula(&shape, "TxtPinY").as_deref(), Some("-Height*0.5"), "flipH is the frame's FlipY for `south` and mirrors y");
    let shape = only(&format!("{ANNOTATION_2}labelPosition=right;direction=south;flipV=1;"), "Note", 50.0, 100.0);
    assert_eq!(formula(&shape, "TxtPinX").as_deref(), Some("Width*0.5"));
    assert_eq!(
        formula(&shape, "TxtPinY").as_deref(),
        Some("Height*1.5"),
        "flipV is the frame's FlipX for `south` and mirrors x, which this pin has in the middle"
    );
}

/// A word that is none of the four is a bad value and reads as `east`, `direction=east` turns nothing, and a cell with members keeps the direction beside its stand-in's
/// frame.
#[test]
fn dlib_v30_a_bad_direction_turns_nothing_and_a_group_keeps_the_word() {
    for keys in ["direction=East;", "direction=up;", "direction=east;", ""] {
        let shape = only(&format!("{ANNOTATION_1}{keys}"), "Check the totals", 100.0, 60.0);
        close(num(&shape, "Width").unwrap_or(f64::NAN), 1.0, keys);
        assert_eq!(num(&shape, "Angle"), None, "{keys}");
        let user = user(&shape);
        assert_eq!(user.get("drawio_turned"), None, "{keys}");
        assert_eq!(user.get("drawio_library_values"), None, "{keys}");
        assert_eq!(user.get("library_master").map(String::as_str), Some("bpmn.text-annotation"), "{keys}");
    }
    let cells = [vtx("g", "1", &format!("{ANNOTATION_1}direction=west;container=1;"), "", 100.0, 60.0), vtx("m", "g", "", "in", 10.0, 10.0)].concat();
    let read = read_cells(&cells);
    let group = read.doc.pages.get(0).and_then(|p| p.shapes.iter().next().cloned()).expect("a group");
    let user = user(&group);
    assert_eq!(user.get("drawio_library_values").map(String::as_str), Some("direction=west"));
    assert_eq!(user.get("drawio_turned"), None);
    assert_eq!(user.get("library_master"), None, "a group is the stand-in's frame");
    assert_eq!(num(&group, "Angle"), None);
    let (approximated, _) = read.report.warnings.get("drawio_shape_approximated").map_or((0, Vec::new()), |n| (n.count, n.cases.clone()));
    assert_eq!(approximated, 1);
}

/// Exactly two rows of the key table have the condition `turns`, the two annotations.
#[test]
fn dlib_v31_two_rows_of_the_key_table_turn() {
    let turning: Vec<&str> = library::rows().iter().filter(|row| row.when == Some("turns")).map(|row| row.key).collect();
    assert_eq!(turning, ["mxgraph.flowchart.annotation_1", "mxgraph.flowchart.annotation_2"]);
    // A row of such a name is found whatever `direction` is.
    for way in ["east", "south", "west", "north", "up"] {
        let found = library::choose("mxgraph.flowchart.annotation_1", None, |name| (name == "direction").then_some(way));
        assert_eq!(found.map(|row| row.target), Some("bpmn.text-annotation"), "{way}");
        assert!(
            found.is_some_and(|row| row.written().is_empty()),
            "{way}: the row writes no key of its own, `direction` comes from the shape's kept row"
        );
    }
}

/// The owner's ruling (a): draw.io's older `or` is DiaCraft's Summing Junction (a circle with two diagonals) and its `summing_function` is DiaCraft's Or
/// (a circle with an upright cross); the newer `or_2` and `summing_junction` are as before.
#[test]
fn dlib_v33_or_and_summing_function_are_the_masters_with_their_own_pictures() {
    for (name, master) in [("or", "summing_junction"), ("summing_function", "or"), ("or_2", "or"), ("summing_junction", "summing_junction")] {
        let shape = only(&format!("shape=mxgraph.flowchart.{name};"), "", 70.0, 70.0);
        assert_eq!(user(&shape).get("library_master").map(String::as_str), Some(master), "{name}");
        let found = library::find(&format!("mxgraph.flowchart.{name}"), None).map(|row| row.target);
        assert_eq!(found, Some(master), "{name}");
    }
}

/// The pins and the turn of a label on a shape with the keys `keys`: `TxtPinX`, `TxtPinY` as formulas and `TxtAngle` in degrees.
fn label_pins(keys: &str, w: f64, h: f64) -> (Option<String>, Option<String>, f64) {
    let shape = only(&format!("html=1;whiteSpace=wrap;{keys}"), "Side", w, h);
    (formula(&shape, "TxtPinX"), formula(&shape, "TxtPinY"), deg(&shape, "TxtAngle"))
}

/// The owner's ruling (a): a flip does not move a label, so a flipped shape's pins are mirrored back.
#[test]
fn v65_a_flip_does_not_move_a_label_beside_its_shape() {
    for (keys, pin_x, pin_y) in [
        ("labelPosition=right;align=left;", "Width*1.5", "Height*0.5"),
        ("labelPosition=right;align=left;flipH=1;", "-Width*0.5", "Height*0.5"),
        ("labelPosition=right;align=left;flipV=1;", "Width*1.5", "Height*0.5"),
        ("labelPosition=right;align=left;flipH=1;flipV=1;", "-Width*0.5", "Height*0.5"),
        ("labelPosition=left;align=right;flipH=1;", "Width*1.5", "Height*0.5"),
        ("verticalLabelPosition=bottom;verticalAlign=top;", "Width*0.5", "-Height*0.5"),
        ("verticalLabelPosition=bottom;verticalAlign=top;flipV=1;", "Width*0.5", "Height*1.5"),
        ("verticalLabelPosition=top;verticalAlign=bottom;flipV=1;", "Width*0.5", "-Height*0.5"),
        ("verticalLabelPosition=bottom;verticalAlign=top;flipH=1;", "Width*0.5", "-Height*0.5"),
    ] {
        let (x, y, _) = label_pins(keys, 100.0, 60.0);
        assert_eq!((x.as_deref(), y.as_deref()), (Some(pin_x), Some(pin_y)), "{keys}");
    }
}

/// Vertical text reads from bottom to top whatever the flips (under one flip the text's turn counts the other way round), and a swimlane's header stays on the side it was.
#[test]
fn v66_a_flip_does_not_turn_vertical_text_over() {
    for (keys, angle) in
        [("horizontal=0;", 90.0), ("horizontal=0;flipH=1;", -90.0), ("horizontal=0;flipV=1;", -90.0), ("horizontal=0;flipH=1;flipV=1;", 90.0)]
    {
        let (_, _, turn) = label_pins(keys, 50.0, 100.0);
        close(turn, angle, keys);
    }
    let shape = only("swimlane;startSize=20;horizontal=0;flipH=1;html=1;", "Header", 100.0, 60.0);
    close(deg(&shape, "TxtAngle"), -90.0, "the header's text");
    close(num(&shape, "TxtPinX").unwrap_or(f64::NAN), 0.1, "the header is as it was: on the flipped shape's left, which is the page's right");
    assert_eq!(num(&shape, "FlipX"), Some(1.0));
}

/// A label that does not wrap and is aligned to a side starts at that side of the box on the page, so on a shape with `flipH` the pin is the other side of
/// the shape's own frame; `TxtLocPinX` is the block's own and stays.
#[test]
fn v67_a_flip_does_not_move_a_label_that_does_not_wrap() {
    let pins = |keys: &str| {
        let shape = only(&format!("html=1;{keys}"), "Label wider than its box is", 100.0, 60.0);
        (formula(&shape, "TxtPinX"), num(&shape, "TxtPinX"), formula(&shape, "TxtLocPinX"), num(&shape, "TxtLocPinX"))
    };
    assert_eq!(pins("align=left;flipH=1;"), (Some("Width".to_owned()), Some(1.0), None, Some(0.0)));
    assert_eq!(pins("align=right;flipH=1;"), (None, Some(0.0), Some("TxtWidth".to_owned()), Some(1.0)));
    for keys in ["align=left;", "align=left;flipV=1;"] {
        assert_eq!(pins(keys), (None, Some(0.0), None, Some(0.0)), "{keys}");
    }
    for keys in ["align=right;", "align=right;flipV=1;"] {
        assert_eq!(pins(keys), (Some("Width".to_owned()), Some(1.0), Some("TxtWidth".to_owned()), Some(1.0)), "{keys}");
    }
}
