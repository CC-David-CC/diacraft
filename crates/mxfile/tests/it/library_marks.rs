//! Public issue #32: what the reader marks of a library shape that DiaCraft draws as one of its own masters (S-R50, S-R54, S-R56).
//! The reader makes the shape as S-R13's stand-in and marks it for the engine's step after the read: the
//! master's id, how many connection rows the style gave it, and whether its label is in its box. A shape that has no row, or a cell the rule keeps back, is the stand-in it was.

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_doc::Shape;
use diacraft_mxfile::{Limits, Read, read};

fn model(cells: &str) -> String {
    format!(
        "<mxfile><diagram id=\"p\" name=\"P\"><mxGraphModel pageWidth=\"850\" pageHeight=\"1100\" pageScale=\"1\"><root><mxCell id=\"0\"/><mxCell id=\"1\" parent=\"0\"/>{cells}</root></mxGraphModel></diagram></mxfile>"
    )
}

fn vtx(id: &str, parent: &str, style: &str, x: f64, y: f64) -> String {
    format!(
        "<mxCell id=\"{id}\" value=\"\" style=\"{style}\" vertex=\"1\" parent=\"{parent}\"><mxGeometry x=\"{x}\" y=\"{y}\" width=\"50\" height=\"100\" as=\"geometry\"/></mxCell>"
    )
}

fn read_cells(cells: &str) -> Read {
    read(model(cells).as_bytes(), &Limits::default()).unwrap_or_else(|e| panic!("refused: {e:?}"))
}

fn top(read: &Read) -> Vec<Arc<Shape>> {
    read.doc.pages.get(0).map(|p| p.shapes.iter().cloned().collect()).unwrap_or_default()
}

/// The rows of a shape's `User` section, by name.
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

fn count(read: &Read, class: &str) -> (u64, Vec<String>) {
    read.report.warnings.get(class).map_or((0, Vec::new()), |n| (n.count, n.cases.clone()))
}

const MASTER: &str = "library_master";
const POINTS: &str = "library_master_points";
const TEXT: &str = "library_master_text";

#[test]
fn a_library_shape_with_a_row_is_marked_for_its_master_and_counted_as_drawn_not_as_a_stand_in() {
    let read = read_cells(&vtx("a", "1", "shape=mxgraph.flowchart.annotation_1;align=left;", 0.0, 0.0));
    let shape = &top(&read)[0];
    let user = user(shape);
    assert_eq!(user.get("drawio_shape").map(String::as_str), Some("mxgraph.flowchart.annotation_1"), "the name is kept as a stand-in keeps it");
    assert_eq!(user.get(MASTER).map(String::as_str), Some("bpmn.text-annotation"));
    assert_eq!(user.get(POINTS).map(String::as_str), Some("standard"), "no `points`: the four standard rows");
    assert_eq!(user.get(TEXT).map(String::as_str), Some("inside"), "a label in its box");
    // It is still the box until the engine's step makes it the master's instance.
    assert!(shape.master.is_none());
    assert!(shape.sheet.sections.iter().any(|s| s.name.as_str() == "Geometry"));
    assert_eq!(count(&read, "drawio_library_shape_drawn"), (1, vec!["mxgraph.flowchart.annotation_1 1".to_owned()]));
    assert_eq!(count(&read, "drawio_shape_approximated"), (0, Vec::new()));
}

#[test]
fn the_marks_say_how_many_rows_the_style_gave_the_shape_and_where_its_label_is() {
    for (style, points, text) in [
        ("shape=mxgraph.flowchart.annotation_1;points=[[0,0.5],[1,0.5]];", "2", "inside"),
        ("shape=mxgraph.flowchart.annotation_1;points=[];", "0", "inside"),
        ("shape=mxgraph.flowchart.annotation_1;connectable=0;", "0", "inside"),
        ("shape=mxgraph.flowchart.annotation_2;labelPosition=right;", "standard", "own"),
        ("shape=mxgraph.flowchart.annotation_2;verticalLabelPosition=bottom;", "standard", "own"),
        ("shape=mxgraph.flowchart.annotation_1;horizontal=0;", "standard", "own"),
        ("shape=mxgraph.flowchart.annotation_1;labelPosition=center;verticalLabelPosition=middle;", "standard", "inside"),
    ] {
        let read = read_cells(&vtx("a", "1", style, 0.0, 0.0));
        let user = user(&top(&read)[0]);
        assert_eq!(user.get(POINTS).map(String::as_str), Some(points), "{style}");
        assert_eq!(user.get(TEXT).map(String::as_str), Some(text), "{style}");
    }
}

#[test]
fn a_name_that_is_no_row_exactly_a_cell_with_members_a_turn_by_direction_and_a_picture_are_stand_ins() {
    let member = vtx("m", "g", "", 5.0, 5.0);
    let cells = [
        vtx("a", "1", "shape=mxgraph.Flowchart.annotation_1;", 0.0, 0.0),
        vtx("b", "1", "shape=mxgraph.flowchart.loop_limit;", 100.0, 0.0),
        vtx("g", "1", "shape=mxgraph.flowchart.annotation_1;container=1;", 200.0, 0.0),
        member,
        vtx("d", "1", "shape=mxgraph.flowchart.decision;direction=north;", 300.0, 0.0),
        vtx("e", "1", "shape=mxgraph.basic.rect;direction=west;", 400.0, 0.0),
        vtx("p", "1", "shape=mxgraph.flowchart.annotation_1;image=data:image/png,AAAA;", 500.0, 0.0),
        vtx("w", "1", "shape=mxgraph.flowchart.annotation_1;direction=east;", 600.0, 0.0),
    ]
    .concat();
    let read = read_cells(&cells);
    let shapes = top(&read);
    let marked: Vec<bool> = shapes.iter().map(|s| user(s).contains_key(MASTER)).collect();
    // Only the last, which `direction=east` leaves as it is, is marked.
    assert_eq!(marked, [false, false, false, false, false, false, true], "{marked:?}");
    let (drawn, _) = count(&read, "drawio_library_shape_drawn");
    let (approximated, _) = count(&read, "drawio_shape_approximated");
    assert_eq!(drawn, 1);
    assert!(approximated >= 5, "each of the others is a stand-in and is counted so: {approximated}");
}

#[test]
fn the_stand_ins_are_counted_by_library_and_the_three_with_the_most_are_kept() {
    let mut cells = String::new();
    for (library, n) in [("cisco19", 7), ("office", 3), ("mockup", 1), ("signs", 1)] {
        for i in 0..n {
            cells.push_str(&vtx(&format!("{library}{i}"), "1", &format!("shape=mxgraph.{library}.thing{i};"), f64::from(i) * 60.0, 0.0));
        }
    }
    cells.push_str(&vtx("plain", "1", "shape=something_odd;", 0.0, 300.0));
    cells.push_str(&vtx("short", "1", "shape=mxgraph.aws4;", 100.0, 300.0));
    let read = read_cells(&cells);
    let noted = read.report.warnings.get("drawio_shape_approximated").expect("stand-ins");
    assert_eq!(noted.count, 14);
    assert_eq!(noted.parts, [("mxgraph.cisco19".to_owned(), 7), ("mxgraph.office".to_owned(), 3), ("mxgraph.mockup".to_owned(), 1)]);
    // The names of the stand-ins are in the cases as they were, a name with no library among them.
    assert!(noted.cases.iter().any(|c| c == "something_odd 1"), "{:?}", noted.cases);
    assert_eq!(count(&read, "drawio_library_shape_drawn"), (0, Vec::new()));
}

#[test]
fn a_file_with_no_stand_in_has_neither_class() {
    let read = read_cells(&vtx("a", "1", "shape=ellipse;", 0.0, 0.0));
    assert!(!read.report.warnings.contains_key("drawio_shape_approximated"));
    assert!(!read.report.warnings.contains_key("drawio_library_shape_drawn"));
}

// ------------------------------------------------------------------------------------------------------------------------------------------------: the rest of the flowchart library

/// The `Geometry` sections of a shape, each as the types of its rows.
fn rows_of(shape: &Shape) -> Vec<Vec<String>> {
    shape
        .sheet
        .sections
        .iter()
        .filter(|s| s.name.as_str() == "Geometry")
        .map(|s| s.rows.iter().map(|r| r.row_type.as_deref().unwrap_or("").to_owned()).collect())
        .collect()
}

#[test]
fn a_flowchart_name_with_a_master_row_is_marked_for_that_master() {
    for (name, master) in [("decision", "decision"), ("or_2", "or"), ("direct_data", "database"), ("database", "flowchart-misc.database")] {
        let read = read_cells(&vtx("a", "1", &format!("shape=mxgraph.flowchart.{name};"), 0.0, 0.0));
        assert_eq!(user(&top(&read)[0]).get(MASTER).map(String::as_str), Some(master), "{name}");
        assert_eq!(count(&read, "drawio_shape_approximated"), (0, Vec::new()), "{name}");
    }
}

#[test]
fn a_figure_row_draws_the_ellipse_as_the_shapes_own_outline_and_counts_it_as_drawn() {
    let read = read_cells(&vtx("a", "1", "shape=mxgraph.flowchart.start_1;", 0.0, 0.0));
    let shape = &top(&read)[0];
    assert_eq!(rows_of(shape), [["Ellipse".to_owned()]], "one outline of one Ellipse row");
    let user = user(shape);
    assert_eq!(user.get("drawio_shape").map(String::as_str), Some("mxgraph.flowchart.start_1"), "the name is kept");
    assert!(!user.contains_key(MASTER) && !user.contains_key(POINTS) && !user.contains_key(TEXT), "no master to bring in: {user:?}");
    assert_eq!(count(&read, "drawio_library_shape_drawn"), (1, vec!["mxgraph.flowchart.start_1 1".to_owned()]));
    assert_eq!(count(&read, "drawio_shape_approximated"), (0, Vec::new()));
    // The same outline as the ellipse of draw.io's own shapes, cell for cell.
    let ellipse = read_cells(&vtx("a", "1", "shape=ellipse;", 0.0, 0.0));
    let geometry = |s: &Shape| s.sheet.sections.iter().filter(|x| x.name.as_str() == "Geometry").cloned().collect::<Vec<_>>();
    assert_eq!(geometry(shape), geometry(&top(&ellipse)[0]));
}

#[test]
fn a_figure_row_of_a_cell_the_rule_keeps_back_stays_a_stand_in() {
    let cells = [
        vtx("g", "1", "shape=mxgraph.flowchart.start_1;container=1;", 0.0, 0.0),
        vtx("m", "g", "", 5.0, 5.0),
        vtx("d", "1", "shape=mxgraph.flowchart.start_1;direction=north;", 100.0, 0.0),
        vtx("p", "1", "shape=mxgraph.flowchart.start_2;image=data:image/png,AAAA;", 200.0, 0.0),
    ]
    .concat();
    let read = read_cells(&cells);
    assert_eq!(count(&read, "drawio_library_shape_drawn"), (0, Vec::new()));
    assert!(count(&read, "drawio_shape_approximated").0 >= 2);
    for shape in top(&read) {
        assert!(rows_of(&shape).iter().all(|rows| rows.iter().all(|r| r != "Ellipse")), "no ellipse");
    }
}

/// A connector's end on a figure lies on the ellipse, as on draw.io's own ellipse: the figure is not a stand-in's box.
#[test]
fn a_connector_end_on_a_figure_lies_on_the_ellipse() {
    let ends = |style: &str| {
        let cells = format!(
            "{}{}<mxCell id=\"e\" style=\"\" edge=\"1\" parent=\"1\" source=\"a\" target=\"b\"><mxGeometry relative=\"1\" as=\"geometry\"/></mxCell>",
            vtx("a", "1", style, 0.0, 0.0),
            vtx("b", "1", "", 300.0, 250.0)
        );
        let read = read_cells(&cells);
        let line = top(&read).into_iter().find(|s| s.sheet.cells.contains_key("BeginX")).expect("the connector");
        let at = |name: &str| line.sheet.cells.get(name).and_then(|c| c.value.as_ref()).and_then(|v| v.number()).expect("a number");
        (at("BeginX"), at("BeginY"))
    };
    let figure = ends("shape=mxgraph.flowchart.start_1;");
    assert_eq!(figure, ends("shape=ellipse;"), "on the ellipse");
    assert_ne!(figure, ends("shape=mxgraph.flowchart.loop_limit;"), "not on the box");
}

/// A block arrow is marked for the master that its `direction`, notch and shaft choose, and one that no row's condition meets is the stand-in it was. A basic shape with a row
/// is marked, and one with none, or one turned by `direction`, is not.
#[test]
fn dlib_v11_the_reader_marks_a_block_arrow_for_the_master_its_values_choose() {
    let cases: [(&str, Option<&str>); 16] = [
        ("shape=mxgraph.arrows2.arrow;dy=0.6;dx=40;notch=0;direction=north;", Some("arrows.up")),
        ("shape=mxgraph.arrows2.arrow;dy=0.6;dx=40;notch=0;flipH=1;", Some("arrows.right")),
        ("shape=mxgraph.arrows2.arrow;dy=0.6;dx=40;notch=0;direction=west;", Some("arrows.left")),
        ("shape=mxgraph.arrows2.arrow;dy=0.6;dx=40;notch=15;direction=south;", None),
        ("shape=mxgraph.arrows2.arrow;dy=0;dx=30;notch=30;", Some("chevron")),
        ("shape=mxgraph.arrows2.arrow;dy=0;dx=10;notch=0;", None),
        ("shape=mxgraph.arrows2.calloutArrow;", None),
        ("shape=mxgraph.arrows2.arrow;", Some("arrows.right")),
        // A value written twice is the last one, and `none` takes it away, so that draw.io's own applies.
        ("shape=mxgraph.arrows2.arrow;notch=30;notch=0;", Some("arrows.right")),
        ("shape=mxgraph.arrows2.arrow;dy=0;notch=30;dy=none;", Some("arrows.notched")),
        ("shape=mxgraph.arrows2.twoWayArrow;direction=south;", Some("arrows.up-down")),
        ("shape=mxgraph.arrows2.quadArrow;direction=west;", Some("arrows.four-way")),
        ("shape=mxgraph.arrows2.stripedArrow;direction=north;", None),
        ("shape=mxgraph.basic.star;", Some("decorative.star-5")),
        ("shape=mxgraph.basic.document;", None),
        ("shape=mxgraph.basic.rect;direction=south;", None),
    ];
    let cells: String =
        cases.iter().enumerate().map(|(i, (style, _))| vtx(&format!("c{i}"), "1", style, f64::from(u32::try_from(i).unwrap()) * 60.0, 0.0)).collect();
    let read = read_cells(&cells);
    let shapes = top(&read);
    assert_eq!(shapes.len(), cases.len());
    for (shape, (style, master)) in shapes.iter().zip(cases) {
        assert_eq!(user(shape).get(MASTER).map(String::as_str), master, "{style}");
    }
    let drawn = cases.iter().filter(|(_, m)| m.is_some()).count();
    assert_eq!(count(&read, "drawio_library_shape_drawn").0, u64::try_from(drawn).unwrap());
    assert_eq!(count(&read, "drawio_shape_approximated").0, u64::try_from(cases.len() - drawn).unwrap());
    // The values that choose a row are still counted among the keys the importer does not read (S-R51).
    let ignored = count(&read, "drawio_style_keys_ignored").1;
    assert!(ignored.iter().any(|c| c.starts_with("notch ")) && ignored.iter().any(|c| c.starts_with("dy ")), "{ignored:?}");
}

/// Draw.io's notched and striped arrows are marked for the two masters that are lines.
#[test]
fn dlib_r22_the_notched_and_the_striped_arrow_are_marked_for_the_line_masters() {
    let cells = format!(
        "{}{}",
        vtx("a", "1", "shape=mxgraph.arrows2.arrow;dy=0.6;dx=40;notch=15;", 0.0, 0.0),
        vtx("b", "1", "shape=mxgraph.arrows2.stripedArrow;", 200.0, 0.0)
    );
    let read = read_cells(&cells);
    let marked: Vec<Option<String>> = top(&read).iter().map(|shape| user(shape).get(MASTER).cloned()).collect();
    assert_eq!(marked, [Some("arrows.notched".to_owned()), Some("arrows.striped".to_owned())]);
}

/// M-KEEP, as the owner ruled on 2026-12-11: a block arrow that stays a box keeps what its style gave `direction`, `dy` and `notch`, in that order, when a save can write it. No other
/// shape does, and neither does an arrow that has a master.
#[test]
fn a_block_arrow_that_stays_a_box_keeps_its_direction_shaft_and_notch() {
    let cases: [(&str, Option<&str>); 7] = [
        ("shape=mxgraph.arrows2.arrow;dy=0;dx=10;notch=0;", Some("dy=0;notch=0")),
        ("shape=mxgraph.arrows2.arrow;notch=15;dy=0.6;direction=south;", Some("direction=south;dy=0.6;notch=15")),
        ("shape=mxgraph.arrows2.calloutArrow;direction=west;", Some("direction=west")),
        ("shape=mxgraph.arrows2.calloutArrow;", None),
        ("shape=mxgraph.arrows2.arrow;dy=deep;notch=1e999;direction=up;", None),
        ("shape=mxgraph.arrows2.arrow;direction=north;", None),
        ("shape=mxgraph.basic.document;direction=south;dy=3;", None),
    ];
    let cells: String = cases
        .iter()
        .enumerate()
        .map(|(i, (style, _))| vtx(&format!("c{i}"), "1", style, f64::from(u32::try_from(i).unwrap()) * 120.0, 0.0))
        .collect();
    let read = read_cells(&cells);
    let shapes = top(&read);
    assert_eq!(shapes.len(), cases.len());
    for (shape, (style, kept)) in shapes.iter().zip(cases) {
        assert_eq!(user(shape).get("drawio_arrow_values").map(String::as_str), kept, "{style}");
    }
}

// ------------------------------------------------------------------------------------------------------------------------------------------------: draw.io's BPMN and C4 libraries

/// The `User` row of a BPMN or C4 shape that keeps values of its style for the save.
const KEPT: &str = "drawio_library_values";

/// The reader marks a BPMN or C4 cell for the master its values choose, counts it as drawn, and keeps beside it only the values the save could not say
/// without them. `outline=none` is a value, not a key taken away.
#[test]
fn dlib_v12_the_reader_marks_bpmn_and_c4_cells_for_their_masters() {
    let cases: [(&str, &str, Option<&str>); 9] = [
        ("shape=mxgraph.bpmn.event;outline=end;symbol=terminate2;", "bpmn.end-event", None),
        ("shape=mxgraph.bpmn.event;outline=catching;symbol=timer;", "bpmn.intermediate-event", Some("outline=catching")),
        ("shape=mxgraph.bpmn.gateway2;outline=none;symbol=none;gwType=exclusive;", "bpmn.gateway", None),
        ("shape=mxgraph.bpmn.shape;outline=none;symbol=parallelGw;", "bpmn.gateway", Some("symbol=parallelGw")),
        ("shape=mxgraph.bpmn.task2;", "bpmn.task", None),
        ("shape=mxgraph.bpmn.task;bpmnShapeType=none;", "bpmn.task", None),
        ("shape=mxgraph.bpmn.task;bpmnShapeType=subprocess;", "bpmn.sub-process", None),
        ("shape=mxgraph.bpmn.data2;", "bpmn.data-object", None),
        ("shape=mxgraph.c4.person2;", "c4.person", None),
    ];
    let cells: String = cases
        .iter()
        .enumerate()
        .map(|(i, (style, ..))| vtx(&format!("c{i}"), "1", style, f64::from(u32::try_from(i).unwrap()) * 60.0, 0.0))
        .collect();
    let read = read_cells(&cells);
    let shapes = top(&read);
    assert_eq!(shapes.len(), cases.len());
    for (shape, (style, master, kept)) in shapes.iter().zip(cases) {
        assert_eq!(user(shape).get(MASTER).map(String::as_str), Some(master), "{style}");
        assert_eq!(user(shape).get(KEPT).map(String::as_str), kept, "{style}");
    }
    assert_eq!(count(&read, "drawio_library_shape_drawn").0, u64::try_from(cases.len()).unwrap());
    assert_eq!(count(&read, "drawio_shape_approximated").0, 0);
}

/// The owner's ruling (b): a BPMN or C4 cell that stays a box keeps the values that drew it, in the order a save writes them; no other library's box does.
#[test]
fn a_bpmn_or_c4_box_keeps_the_values_that_drew_it() {
    let cases: [(&str, Option<&str>); 7] = [
        ("shape=mxgraph.bpmn.task;bpmnShapeType=transaction;taskMarker=user;", Some("bpmnShapeType=transaction;taskMarker=user")),
        ("shape=mxgraph.bpmn.shape;symbol=message;outline=none;", Some("outline=none;symbol=message")),
        ("shape=mxgraph.bpmn.gateway2;gwType=parallel;direction=south;", Some("direction=south;gwType=parallel")),
        ("shape=mxgraph.c4.person2;direction=north;", Some("direction=north")),
        ("shape=mxgraph.bpmn.conversation2;", None),
        ("shape=mxgraph.bpmn.event;outline=a b;direction=up;", None),
        ("shape=mxgraph.office.thing;outline=end;direction=north;", None),
    ];
    let cells: String = cases
        .iter()
        .enumerate()
        .map(|(i, (style, _))| vtx(&format!("c{i}"), "1", style, f64::from(u32::try_from(i).unwrap()) * 120.0, 0.0))
        .collect();
    let read = read_cells(&cells);
    let shapes = top(&read);
    assert_eq!(shapes.len(), cases.len());
    for (shape, (style, kept)) in shapes.iter().zip(cases) {
        assert_eq!(user(shape).get(MASTER), None, "{style}: a box");
        assert_eq!(user(shape).get(KEPT).map(String::as_str), kept, "{style}");
    }
}
