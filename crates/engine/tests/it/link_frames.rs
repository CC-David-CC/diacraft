//! The one-dimensional masters whose drop reads other size cells than a line the connector tool makes (and the vectors): the
//! `Width` and `Height` hold the run of the ends, or a thickness of their own. The cells are read, never the sizes the drop answers.
//!
//! Beside the sizes, the behaviour a routed line keeps in that frame: its route reaches its ends, a label moved on it keeps its place, and Reverse Ends keeps the frame.

use diacraft_doc::{CellAddr, Owner, Resolver, RowKey, SheetRef};
use diacraft_engine::Session;
use serde_json::json;

use crate::edit::{doc, drop_shape, id_of, num, route};
use crate::{check_session, run};

const MM: f64 = 25.4;

type P = (f64, f64);

fn blank() -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "metric"}));
    s
}

fn drop_from(s: &mut Session, stencil: &str, master: &str) -> u32 {
    id_of(&run(s, "shape.drop", json!({"master": master, "stencil": stencil, "page": 1, "x": 4.0, "y": 5.5})))
}

/// Whether two lengths in millimetres are the same: within 0.05 mm.
fn near_mm(got: f64, want: f64) -> bool {
    (got - want).abs() < 0.05
}

fn mm(s: &Session, id: u32, cell: &str) -> f64 {
    num(doc(s), id, cell) * MM
}

/// The formula the cell `cell` of the shape has, its own or its master's.
fn formula_of(s: &Session, id: u32, cell: &str) -> Option<String> {
    let doc = doc(s);
    let at = doc.find_shape(Owner::Page(1), id)?;
    let found = Resolver::new(doc).resolve(&SheetRef::Shape(at), &CellAddr::direct(cell))?;
    found.formula.cell.and_then(|c| c.formula.text()).map(str::to_owned)
}

/// The run of the ends, across and up, in millimetres.
fn run_mm(s: &Session, id: u32) -> P {
    (mm(s, id, "EndX") - mm(s, id, "BeginX"), mm(s, id, "EndY") - mm(s, id, "BeginY"))
}

/// `Width`, `Height`, the ends' run across and up, all in millimetres.
fn assert_cells(s: &Session, id: u32, what: &str, size: P, ends: P) {
    let got = (mm(s, id, "Width"), mm(s, id, "Height"), run_mm(s, id));
    assert!(near_mm(got.0, size.0) && near_mm(got.1, size.1), "{what}: size {:?}, want {size:?}", (got.0, got.1));
    assert!(near_mm((got.2).0, ends.0) && near_mm((got.2).1, ends.1), "{what}: ends run {:?}, want {ends:?}", got.2);
}

/// The route drawn starts at the begin and ends at the end.
fn assert_route(s: &Session, id: u32, what: &str) {
    let at = |x: &str, y: &str| (num(doc(s), id, x), num(doc(s), id, y));
    let (begin, end) = (at("BeginX", "BeginY"), at("EndX", "EndY"));
    let path = route(doc(s), id);
    let (first, last) = (path[0], path[path.len() - 1]);
    assert!((first.0 - begin.0).abs() < 1.0e-6 && (first.1 - begin.1).abs() < 1.0e-6, "{what}: the route starts at the begin {begin:?}: {path:?}");
    assert!((last.0 - end.0).abs() < 1.0e-6 && (last.1 - end.1).abs() < 1.0e-6, "{what}: the route ends at the end {end:?}: {path:?}");
}

#[test]
fn a_signal_line_holds_the_run_of_its_ends() {
    let mut s = blank();
    let id = drop_from(&mut s, "pe-instruments", "pe-instruments.signal");
    assert_cells(&s, id, "signal", (30.0, -30.0), (30.0, -30.0));
    assert_route(&s, id, "signal as dropped");
}

#[test]
fn a_slanted_routed_line_drops_with_right_angle_legs_between_its_ends() {
    // The ends are not level and the master routes as any connector, so the path is not one straight slanted line.
    let mut s = blank();
    let id = drop_from(&mut s, "pe-pipelines", "pe-pipelines.major-pipeline");
    assert_cells(&s, id, "major pipeline", (30.0, -30.0), (30.0, -30.0));
    assert_route(&s, id, "major pipeline as dropped");
    let path = route(doc(&s), id);
    assert!(path.len() > 2, "the path bends: {path:?}");
    let square = |leg: &[(f64, f64)]| (leg[0].0 - leg[1].0).abs() < 1.0e-6 || (leg[0].1 - leg[1].1).abs() < 1.0e-6;
    assert!(path.windows(2).all(square), "every leg is level or upright: {path:?}");
}

#[test]
fn a_valve_on_an_upright_leg_of_a_slanted_pipeline_is_cut_in_and_not_turned() {
    // Turns a valve to a straight pipeline only. The ordinary split of a connector still cuts a bent one.
    let mut s = blank();
    let pipe = drop_from(&mut s, "pe-pipelines", "pe-pipelines.major-pipeline");
    let path = route(doc(&s), pipe);
    let upright =
        path.windows(2).filter(|leg| (leg[0].0 - leg[1].0).abs() < 1.0e-6).max_by(|a, b| (a[0].1 - a[1].1).abs().total_cmp(&(b[0].1 - b[1].1).abs()));
    let leg = upright.unwrap_or_else(|| panic!("an upright leg: {path:?}"));
    let (x, y) = (leg[0].0, (leg[0].1 + leg[1].1) / 2.0);
    let answer =
        run(&mut s, "shape.drop", json!({"master": "pe-valves-fittings.gate-valve", "stencil": "pe-valves-fittings", "page": 1, "x": x, "y": y}));
    assert_eq!(answer["split"]["cut"], pipe, "{answer}");
    assert!(num(doc(&s), id_of(&answer), "Angle").abs() < 1.0e-9, "the valve keeps its own direction");
}

#[test]
fn the_idef0_connector_holds_the_run_of_its_ends() {
    let mut s = blank();
    let id = drop_from(&mut s, "idef0", "idef0.idef0-connector");
    assert_cells(&s, id, "idef0 connector", (30.0, -20.0), (30.0, -20.0));
}

#[test]
fn a_bpmn_flow_holds_its_length_and_a_height_of_five_millimetres() {
    let mut s = blank();
    for master in ["bpmn.sequence-flow", "bpmn.message-flow", "bpmn.association"] {
        let id = drop_from(&mut s, "bpmn", master);
        assert_cells(&s, id, master, (25.4, 5.0), (25.4, 0.0));
        assert_route(&s, id, master);
        run(&mut s, "edit.undo", json!({}));
    }
}

#[test]
fn a_routed_line_in_the_frame_of_its_run_is_routed_between_its_glued_ends() {
    let mut s = blank();
    let a = drop_shape(&mut s, "rectangle", 2.0, 8.0);
    let b = drop_shape(&mut s, "rectangle", 6.0, 3.0);
    let line = drop_from(&mut s, "workflow-objects-3d", "workflow-objects-3d.dynamic-connector");
    assert_cells(&s, line, "3-D dynamic connector", (30.0, -30.0), (30.0, -30.0));
    assert_route(&s, line, "3-D dynamic connector as dropped");
    run(&mut s, "connector.reconnect", json!({"id": line, "end": "begin", "target": {"id": a}}));
    run(&mut s, "connector.reconnect", json!({"id": line, "end": "end", "target": {"id": b}}));
    let check = |s: &Session| {
        let (w, h) = (num(doc(s), line, "Width"), num(doc(s), line, "Height"));
        let begin = (num(doc(s), line, "BeginX"), num(doc(s), line, "BeginY"));
        let end = (num(doc(s), line, "EndX"), num(doc(s), line, "EndY"));
        assert!(
            (w - (end.0 - begin.0)).abs() < 1.0e-6 && (h - (end.1 - begin.1)).abs() < 1.0e-6,
            "the size is the run: {w} {h} for {begin:?} {end:?}"
        );
        assert!(num(doc(s), line, "Angle").abs() < 1.0e-9, "the frame does not turn");
        assert_eq!(formula_of(s, line, "Width").as_deref(), Some("GUARD(EndX-BeginX)"), "the size still follows the ends");
        assert_eq!(formula_of(s, line, "Height").as_deref(), Some("GUARD(EndY-BeginY)"), "the size still follows the ends");
        assert_route(s, line, "glued and routed");
    };
    check(&s);
    run(&mut s, "shape.move", json!({"ids": [b], "dx": 1.0, "dy": 0.5}));
    check(&s);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_label_moved_on_a_line_in_the_frame_of_its_run_keeps_its_place_when_it_is_routed_again() {
    let mut s = blank();
    let a = drop_shape(&mut s, "rectangle", 2.0, 8.0);
    let b = drop_shape(&mut s, "rectangle", 6.0, 3.0);
    let line = drop_from(&mut s, "workflow-objects-3d", "workflow-objects-3d.dynamic-connector");
    run(&mut s, "connector.reconnect", json!({"id": line, "end": "begin", "target": {"id": a}}));
    run(&mut s, "connector.reconnect", json!({"id": line, "end": "end", "target": {"id": b}}));
    run(&mut s, "shape.set_text", json!({"id": line, "text": "label"}));
    run(&mut s, "text.block_move", json!({"id": line, "dx": 0.3, "dy": 0.3}));
    // The label's place on the page, and its distance from the route.
    let off_route = |s: &Session| {
        let pin = (num(doc(s), line, "PinX"), num(doc(s), line, "PinY"));
        let loc = (num(doc(s), line, "LocPinX"), num(doc(s), line, "LocPinY"));
        let at = (pin.0 - loc.0 + num(doc(s), line, "TxtPinX"), pin.1 - loc.1 + num(doc(s), line, "TxtPinY"));
        route(doc(s), line)
            .windows(2)
            .map(|leg| {
                let (from, to) = (leg[0], leg[1]);
                let (dx, dy) = (to.0 - from.0, to.1 - from.1);
                let t = (((at.0 - from.0) * dx + (at.1 - from.1) * dy) / (dx * dx + dy * dy).max(1.0e-12)).clamp(0.0, 1.0);
                (at.0 - from.0 - t * dx).hypot(at.1 - from.1 - t * dy)
            })
            .fold(f64::INFINITY, f64::min)
    };
    let moved = off_route(&s);
    assert!(moved > 0.05, "the label stands off the route after the move: {moved}");
    run(&mut s, "shape.move", json!({"ids": [b], "dx": 0.5, "dy": 0.0}));
    let after = off_route(&s);
    assert!((after - moved).abs() < 0.05, "a routing keeps the label where it was put on the route: {moved} then {after}");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn reverse_ends_keeps_a_line_in_the_frame_of_its_run() {
    let mut s = blank();
    let line = drop_from(&mut s, "workflow-objects-3d", "workflow-objects-3d.dynamic-connector");
    run(&mut s, "connector.reverse_ends", json!({"ids": [line]}));
    assert_cells(&s, line, "reversed", (-30.0, 30.0), (-30.0, 30.0));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_reply_message_is_level_with_its_width_the_run_leftwards() {
    let mut s = blank();
    let id = drop_from(&mut s, "uml-sequence", "uml-sequence.reply-message");
    assert_cells(&s, id, "reply message", (-12.0, 5.0), (-12.0, 0.0));
    assert!(num(doc(&s), id, "Angle").abs() < 1.0e-9, "the frame does not turn");
    assert_route(&s, id, "reply message");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_use_case_association_and_a_relationship_of_a_run_hold_their_sizes_and_their_route() {
    let mut s = blank();
    let id = drop_from(&mut s, "uml-usecase", "uml-usecase.association");
    assert_cells(&s, id, "association", (40.0, 5.0), (40.0, 0.0));
    assert_route(&s, id, "association");
    let id = drop_from(&mut s, "chen", "chen.link");
    assert_cells(&s, id, "link", (26.0, -26.0), (26.0, -26.0));
    assert_route(&s, id, "link");
}

#[test]
fn a_raised_dimension_has_its_height_and_keeps_its_pin_on_the_line_of_its_ends() {
    let mut s = blank();
    let id = drop_from(&mut s, "dimensioning-engineering", "dimensioning-engineering.vertical");
    assert_cells(&s, id, "vertical dimension", (25.0, 7.0), (0.0, 25.0));
    assert!(num(doc(&s), id, "LocPinY").abs() < 1.0e-9, "the pin is on the line of the ends");
    let middle = (num(doc(&s), id, "BeginY") + num(doc(&s), id, "EndY")) / 2.0;
    assert!((num(doc(&s), id, "PinY") - middle).abs() < 1.0e-9, "the pin is midway along them");
    assert!((num(doc(&s), id, "Angle") - std::f64::consts::FRAC_PI_2).abs() < 1.0e-9, "turned along them");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_figure_with_turned_ends_drops_along_them_at_the_length_it_had() {
    let mut s = blank();
    let id = drop_from(&mut s, "irrigation", "irrigation.drip-line");
    assert_cells(&s, id, "drip line", (30.0, 0.0), (-30.0, 0.0));
    let id = drop_from(&mut s, "hvac-controls", "hvac-controls.actuator");
    assert_cells(&s, id, "actuator", (5.0, 5.0), (0.0, -5.0));
    assert_eq!(check_session(&s), Ok(()));
}

/// Every vertex of the shape's `Geometry` sections, its own or its master's, in millimetres from the shape's local origin.
fn vertices(s: &Session, id: u32) -> Vec<P> {
    let doc = doc(s);
    let Some(at) = doc.find_shape(Owner::Page(1), id) else { return Vec::new() };
    let reader = Resolver::new(doc);
    let sheet = SheetRef::Shape(at);
    let read = |section: u32, row: u32, cell: &str| {
        let addr = CellAddr::in_row("Geometry", Some(section), RowKey::Ix(row), cell);
        reader.resolve(&sheet, &addr).and_then(|found| found.value.cell?.value.as_ref()?.number()).map(|inches| inches * MM)
    };
    (0..16)
        .flat_map(|section| (1..40).map(move |row| (section, row)))
        .filter_map(|(section, row)| Some((read(section, row, "X")?, read(section, row, "Y")?)))
        .collect()
}

fn assert_vertices(s: &Session, id: u32, what: &str, want: &[P]) {
    let got = vertices(s, id);
    for &(x, y) in want {
        assert!(got.iter().any(|&(gx, gy)| near_mm(gx, x) && near_mm(gy, y)), "{what}: no vertex at ({x}, {y}) in {got:?}");
    }
}

/// The number the `User` row `name` of the shape holds.
fn user_number(s: &Session, id: u32, name: &str) -> f64 {
    let doc = doc(s);
    let at = doc.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"));
    let addr = CellAddr::in_row("User", None, RowKey::name(name), "Value");
    Resolver::new(doc)
        .resolve(&SheetRef::Shape(at), &addr)
        .and_then(|found| found.value.cell?.value.as_ref()?.number())
        .unwrap_or_else(|| panic!("shape {id} has no User.{name}"))
}

/// Drops a figure that draws itself in the box of its run, and holds its frame to the run: `Width` and `Height` the two sides, the shape not turned.
fn drop_drawn(s: &mut Session, stencil: &str, master: &str, run: P) -> u32 {
    let id = drop_from(s, stencil, master);
    assert_cells(s, id, master, run, run);
    assert!(num(doc(s), id, "Angle").abs() < 1.0e-9, "{master}: not turned");
    id
}

#[test]
fn a_rectangle_and_the_corner_arrows_are_drawn_in_the_box_of_their_run() {
    let mut s = blank();
    let id = drop_drawn(&mut s, "drawing-tools", "drawing-tools.diagonal-rectangle", (20.0, 25.0));
    assert_vertices(&s, id, "diagonal rectangle", &[(0.0, 0.0), (20.0, 0.0), (20.0, 25.0), (0.0, 25.0)]);
    let id = drop_drawn(&mut s, "value-stream", "value-stream.pull-arrow-2", (25.0, 25.0));
    assert_vertices(&s, id, "pull arrow 2", &[(0.0, 0.0), (25.0, 0.0), (25.0, 25.0)]);
    let id = drop_drawn(&mut s, "value-stream", "value-stream.pull-arrow-3", (-12.5, 0.0));
    assert_vertices(&s, id, "pull arrow 3", &[(0.0, 0.0), (0.0, -25.0), (-12.5, -25.0), (-12.5, 0.0)]);
    let id = drop_drawn(&mut s, "value-stream", "value-stream.pull-arrow-4", (12.5, -12.5));
    assert_vertices(&s, id, "pull arrow 4", &[(0.0, 0.0), (12.5, 0.0), (12.5, -12.5)]);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn the_radius_and_diameter_dimensions_measure_the_line_between_their_ends() {
    let mut s = blank();
    for short in ["arc-radius", "diameter", "diameter-outside", "radius", "radius-outside"] {
        let master = format!("dimensioning-engineering.{short}");
        let id = drop_drawn(&mut s, "dimensioning-engineering", &master, (20.0, 20.0));
        assert_vertices(&s, id, &master, &[(0.0, 0.0), (20.0, 20.0)]);
        let long = user_number(&s, id, "Length") * MM;
        assert!(near_mm(long, 800.0_f64.sqrt()), "{master}: measures {long}");
    }
}

#[test]
fn the_upright_callouts_lead_from_their_circle_to_their_end() {
    let mut s = blank();
    let id = drop_drawn(&mut s, "annotations", "annotations.circle-callout", (0.0, -10.0));
    assert_vertices(&s, id, "circle callout", &[(0.0, -3.0), (0.0, -10.0)]);
    assert!(near_mm(mm(&s, id, "TxtWidth"), 10.0), "its words keep along the leader");
    let id = drop_drawn(&mut s, "annotations", "annotations.reference-callout-1", (0.0, -15.0));
    assert_vertices(&s, id, "reference callout 1", &[(0.0, 5.0), (0.0, -5.0), (0.0, -15.0)]);
    assert!(near_mm(mm(&s, id, "TxtWidth"), 15.0), "its words keep along the leader");
}

#[test]
fn the_datum_target_leads_from_its_symbol_at_the_begin_to_its_end() {
    let mut s = blank();
    let id = drop_drawn(&mut s, "me-gdt", "me-gdt.datum-targets", (26.0, -12.0));
    assert_vertices(&s, id, "datum targets", &[(6.0, 0.0), (-6.0, 0.0), (26.0, -12.0)]);
}

#[test]
fn the_classic_bus_elbows_turn_at_a_corner_of_the_box_of_their_run() {
    let mut s = blank();
    let near_corner = |got: &[P], (x, y): P| got.iter().any(|&(gx, gy)| (gx - x).abs() < 1.6 && (gy - y).abs() < 1.6);
    for (short, corner) in [("elbow-bus-1", (20.0, 0.0)), ("elbow-bus-2", (0.0, -20.0))] {
        let master = format!("ee-transmission-paths-classic.{short}");
        let id = drop_drawn(&mut s, "ee-transmission-paths-classic", &master, (20.0, -20.0));
        assert_vertices(&s, id, &master, &[(20.0, -20.0)]);
        let got = vertices(&s, id);
        assert!(near_corner(&got, corner), "{master}: turns at {corner:?}: {got:?}");
    }
    for short in ["2-line-bus-elbow", "4-line-bus-elbow"] {
        let master = format!("ee-transmission-paths-classic.{short}");
        let id = drop_drawn(&mut s, "ee-transmission-paths-classic", &master, (20.0, 20.0));
        assert_vertices(&s, id, &master, &[(0.0, 0.0), (20.0, 20.0), (0.0, 2.5), (17.5, 20.0)]);
    }
}

#[test]
fn the_rack_dimension_lines_drop_at_their_own_size_and_twenty_times_it_on_the_rack_diagram() {
    for (short, along) in [("dimensioning-horizontal", (25.0, 0.0)), ("dimensioning-vertical", (0.0, 25.0))] {
        let master = format!("rack-equipment.{short}");
        for (drawing, factor) in [(1.0, 1.0), (20.0, 20.0)] {
            let mut s = blank();
            run(&mut s, "page.scale", json!({"paper": 1.0, "paper_unit": "mm", "drawing": drawing, "drawing_unit": "mm"}));
            let id = drop_from(&mut s, "rack-equipment", &master);
            let got = (mm(&s, id, "Width"), mm(&s, id, "Height"), run_mm(&s, id));
            assert!(near_mm(got.0, 25.0 * factor) && near_mm(got.1, 7.0 * factor), "{master} at 1:{drawing}: {got:?}");
            assert!(near_mm((got.2).0, along.0 * factor) && near_mm((got.2).1, along.1 * factor), "{master} at 1:{drawing}: {got:?}");
        }
    }
}
