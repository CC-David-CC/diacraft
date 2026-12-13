//! The one-dimensional masters whose `Width` and `Height` are neither the run of their ends nor a fixed thickness (M5 and M6 of
//! each master's own spec). `drop_sizes.rs` holds what each drops at; this holds how its size follows its ends afterwards, and that the redrawn figure stays on them.

use diacraft_engine::Session;
use serde_json::json;

use crate::edit::{drop_shape, route};
use crate::shapeops::{built, doc, num, pose_map};
use crate::{check_session, run};

const MM: f64 = 25.4;

/// How a master's `Width` and `Height`, in millimetres, follow the run `(dx, dy)` of its ends.
#[derive(Clone, Copy, Debug)]
enum Size {
    /// Neither follows the ends.
    Fixed(f64, f64),
    /// The width is the run across, the height fixed.
    Across(f64),
    /// The width is the run up (the shape stands upright), the height fixed.
    Up(f64),
    /// 5 mm wide, as tall as the run up.
    FiveByUp,
    /// As wide as the line is long, as tall as the run up.
    LongByUp,
    /// As wide as the run across and as tall as the run up, both counted positive.
    Box,
    /// As wide as the run across, as tall as the run up counted positive.
    AcrossByUp,
    /// As wide as the line is long, the height fixed.
    Long(f64),
    /// As wide as the run back across, as tall as the run up.
    Back,
    /// As wide as the run across, as tall as the fall.
    Falling,
}

impl Size {
    fn of(self, dx: f64, dy: f64) -> (f64, f64) {
        match self {
            Size::Fixed(w, h) => (w, h),
            Size::Across(h) => (dx, h),
            Size::Up(h) => (dy, h),
            Size::FiveByUp => (5.0, dy),
            Size::LongByUp => (dx.hypot(dy), dy),
            Size::Box => (dx.abs(), dy.abs()),
            Size::AcrossByUp => (dx, dy.abs()),
            Size::Long(h) => (dx.hypot(dy), h),
            Size::Back => (-dx, dy),
            Size::Falling => (dx, -dy),
        }
    }
}

/// The inches `n` as millimetres.
fn inches(n: f64) -> f64 {
    n * MM
}

/// A master, the stencil it drops from, the rule its size follows and the ends its figure reaches (`b` the begin, `e` the end).
fn masters() -> Vec<(&'static str, &'static str, Size, &'static str)> {
    use Size::{Across, AcrossByUp, Back, Box, Falling, FiveByUp, Fixed, Long, LongByUp, Up};
    let level = |w: f64, h: f64| Fixed(inches(w), inches(h));
    vec![
        ("annotations", "callout-curved", level(0.7334, 0.9843), "be"),
        ("annotations", "callout-bent", level(0.7334, 0.9843), "be"),
        ("annotations", "callout-straight", level(0.7334, 0.9843), "be"),
        ("charting", "1-d-word-balloon", level(0.6112, 1.9685), "e"),
        ("charting", "horizontal-callout", level(0.9445, 0.9843), "be"),
        ("charting", "annotation", level(1.2778, 1.5748), "be"),
        ("gantt", "horizontal-callout", level(0.6445, 0.9843), "be"),
        ("gantt", "right-angle-horizontal", level(0.6445, 0.9843), "be"),
        ("pert", "horizontal-callout", level(0.4, 1.1811), "be"),
        ("pert", "right-angle-horizontal", level(0.4, 1.1811), "be"),
        ("process-steps", "simple-horizontal-caption", level(0.7112, 1.6732), "be"),
        ("process-steps", "simple-vertical-caption", level(0.9112, 1.514), "be"),
        ("annotations", "box-callout", Fixed(0.0, 0.0), "e"),
        ("annotations", "oval-callout", Fixed(0.0, 0.0), "e"),
        ("annotations", "reference-callout-2", Back, "e"),
        ("me-gdt", "callout", Falling, "e"),
        ("me-gdt", "box-callout", Falling, "e"),
        ("me-gdt", "all-around-callout", Falling, "e"),
        ("drawing-tools", "horizontal-measure", Across(7.9), "be"),
        ("drawing-tools", "vertical-measure", Up(7.9), "be"),
        ("tqm", "result", FiveByUp, "be"),
        ("uml-sequence", "self-message", FiveByUp, "be"),
        ("ee-telecom", "marking-stage", Fixed(1.0, 1.0), ""),
        ("ee-telecom", "switching-stage", Fixed(1.0, 1.0), ""),
        ("me-fluid-power-valve-assembly", "junction-dot", Fixed(2.0, 2.0), ""),
        ("hvac-equipment", "fan-blades", Long(2.0), ""),
        ("transportation-shapes", "junction-number", Long(10.0), ""),
        ("ee-transmission-paths-classic", "3-line-bus-elbow", Across(2.5), "be"),
        ("gantt", "link-lines", AcrossByUp, "be"),
        ("hvac-controls", "power-connection", LongByUp, "be"),
        ("idef0", "arrow-label", Box, ""),
        ("walls-shell-structure", "grid-line", LongByUp, "be"),
    ]
}

/// A blank metric drawing with the master `id` of `stencil` dropped on the middle of its page; the shape's `ID`.
fn dropped(stencil: &str, id: &str) -> (Session, u32) {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "metric"}));
    let master = format!("{stencil}.{id}");
    let made = run(&mut s, "shape.drop", json!({"master": master, "stencil": stencil, "page": 1, "x": 4.0, "y": 5.5}));
    let shape = made["id"].as_u64().and_then(|n| u32::try_from(n).ok()).unwrap_or_else(|| panic!("{master}: {made}"));
    (s, shape)
}

/// The ends, in the page's inches: begin and end.
fn ends(s: &Session, id: u32) -> ((f64, f64), (f64, f64)) {
    let d = doc(s);
    ((num(d, id, "BeginX"), num(d, id, "BeginY")), (num(d, id, "EndX"), num(d, id, "EndY")))
}

fn move_end(s: &mut Session, id: u32, (x, y): (f64, f64)) {
    for (cell, value) in [("EndX", x), ("EndY", y)] {
        run(s, "sheet.set_cell", json!({"page": 1, "id": id, "cell": cell, "formula": format!("{value} in")}));
    }
}

/// Every vertex of every shown section of the shape, on the page.
fn vertices(s: &Session, id: u32) -> Vec<(f64, f64)> {
    let d = doc(s);
    let map = pose_map(d, id);
    let mut out = Vec::new();
    for (flags, stroke, _) in built(d, id) {
        if flags.no_show {
            continue;
        }
        for element in stroke.elements() {
            use kurbo::PathEl::{CurveTo, LineTo, MoveTo, QuadTo};
            if let MoveTo(p) | LineTo(p) | QuadTo(_, p) | CurveTo(_, _, p) = element {
                let q = map * *p;
                out.push((q.x, q.y));
            }
        }
    }
    out
}

/// Whether the figure has a vertex within 0.2 mm of `p`.
fn reaches(s: &Session, id: u32, p: (f64, f64)) -> bool {
    vertices(s, id).iter().any(|v| (v.0 - p.0).hypot(v.1 - p.1) < 0.2 / MM)
}

fn close(got: f64, want: f64) -> bool {
    (got - want).abs() <= 0.06
}

/// The size of the dropped shape in millimetres.
fn size(s: &Session, id: u32) -> (f64, f64) {
    let d = doc(s);
    (num(d, id, "Width") * MM, num(d, id, "Height") * MM)
}

/// The drop, then the end moved: the size follows the master's own rule, and the figure still stands on the ends it reaches.
#[test]
fn the_size_follows_the_rule_of_each_master_and_the_figure_stays_on_its_ends() {
    let mut wrong = Vec::new();
    for (stencil, id, rule, touched) in masters() {
        let (mut s, shape) = dropped(stencil, id);
        for step in ["dropped", "moved"] {
            if step == "moved" {
                let (_, end) = ends(&s, shape);
                move_end(&mut s, shape, (end.0 + 0.75, end.1 + 0.4));
            }
            let (begin, end) = ends(&s, shape);
            let (dx, dy) = ((end.0 - begin.0) * MM, (end.1 - begin.1) * MM);
            let want = rule.of(dx, dy);
            let got = size(&s, shape);
            if !(close(got.0, want.0) && close(got.1, want.1)) {
                wrong.push(format!("{stencil}.{id} {step}: size {got:?}, want {want:?}"));
            }
            for (mark, p) in [('b', begin), ('e', end)] {
                if touched.contains(mark) && !reaches(&s, shape, p) {
                    wrong.push(format!("{stencil}.{id} {step}: the figure does not reach its {mark} {p:?}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} failures:\n{}", wrong.len(), wrong.join("\n"));
}

/// The twelve callouts and captions whose box stays level on the page (each spec's M6 and M8): turned 90 degrees, with the text turned back, so the words read level.
#[test]
fn a_level_callout_reads_level_and_its_text_block_is_its_box() {
    let mut wrong = Vec::new();
    for (stencil, id, _, _) in masters().into_iter().take(12) {
        let (s, shape) = dropped(stencil, id);
        let d = doc(&s);
        let (angle, back) = (num(d, shape, "Angle"), num(d, shape, "TxtAngle"));
        if !close(angle.to_degrees(), 90.0) || !close(back.to_degrees(), -90.0) {
            wrong.push(format!("{stencil}.{id}: turned {} with the text turned {}", angle.to_degrees(), back.to_degrees()));
        }
        let (width, height) = size(&s, shape);
        let block = (num(d, shape, "TxtWidth") * MM, num(d, shape, "TxtHeight") * MM);
        if !close(block.0, height) || !close(block.1, width) {
            wrong.push(format!("{stencil}.{id}: text block {block:?} for a box {width} x {height}"));
        }
    }
    assert!(wrong.is_empty(), "{} failures:\n{}", wrong.len(), wrong.join("\n"));
}

/// The two uneven dimensions of `dimensioning-engineering` (M5, M8): the first handle sets the measured width and the second how far off the line stands, and moving an end turns them only.
#[test]
fn an_uneven_dimension_is_sized_by_its_handles() {
    for (id, width) in [("aligned-uneven", 25.0), ("aligned-out-uneven", 10.0)] {
        let (mut s, shape) = dropped("dimensioning-engineering", id);
        assert!(close(size(&s, shape).0, width) && close(size(&s, shape).1, 7.0), "{id}: {:?}", size(&s, shape));
        let (_, end) = ends(&s, shape);
        move_end(&mut s, shape, (end.0 + 0.5, end.1 - 0.25));
        assert!(close(size(&s, shape).0, width) && close(size(&s, shape).1, 7.0), "{id} turned: {:?}", size(&s, shape));
        run(&mut s, "sheet.set_cell", json!({"page": 1, "id": shape, "cell": "Controls.Row_1", "formula": "40 mm"}));
        run(&mut s, "sheet.set_cell", json!({"page": 1, "id": shape, "cell": "Controls.Row_2.Y", "formula": "12 mm"}));
        assert!(close(size(&s, shape).0, 40.0) && close(size(&s, shape).1, 12.0), "{id} by the handles: {:?}", size(&s, shape));
        let begin = ends(&s, shape).0;
        assert!(reaches(&s, shape, begin), "{id}: the first extension line starts at the begin");
        let measured = run(&mut s, "sheet.cell", json!({"page": 1, "id": shape, "cell": "User.LengthText"}));
        assert!(measured.to_string().contains("40.00"), "{id}: the measured text follows the width: {measured}");
    }
}

/// A label never breaks inside its number: the text block of a measure and of an uneven dimension is at least as wide as its words on one line, as dropped and with a longer number.
/// The width the master's M6 gives is its least; the uneven dimensions have no margins, as their M6 says.
#[test]
fn the_block_of_a_measure_or_an_uneven_dimension_holds_its_label_on_one_line() {
    let cases = [
        ("drawing-tools", "horizontal-measure", 0.6465),
        ("drawing-tools", "vertical-measure", 0.6465),
        ("dimensioning-engineering", "aligned-uneven", 0.2934),
        ("dimensioning-engineering", "aligned-out-uneven", 0.2934),
    ];
    let mut wrong = Vec::new();
    for (stencil, id, least) in cases {
        let (mut s, shape) = dropped(stencil, id);
        let uneven = stencil == "dimensioning-engineering";
        if uneven {
            let margins = ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"].map(|m| num(doc(&s), shape, m));
            if margins != [0.0; 4] {
                wrong.push(format!("{id}: margins {margins:?}"));
            }
            // The least, read with a word too short to reach it. The dropped number does not show it in every face: with the space the end of a text measures as it is
            // 0.2785 in in Calibri's metric twin, under the least as the reference's drop is, and 0.3034 in in the bundled face that stands in for Calibri here.
            run(&mut s, "shape.set_text", json!({"id": shape, "text": "1"}));
            let block = num(doc(&s), shape, "TxtWidth");
            run(&mut s, "edit.undo", json!({}));
            if (block - least).abs() > 1e-4 {
                wrong.push(format!("{id}: a short word leaves the block {block} in, not the least {least} in"));
            }
        }
        for step in ["dropped", "longer"] {
            if step == "longer" {
                if uneven {
                    run(&mut s, "sheet.set_cell", json!({"page": 1, "id": shape, "cell": "Controls.Row_1", "formula": "1234 mm"}));
                } else {
                    let (_, end) = ends(&s, shape);
                    let by = if id == "horizontal-measure" { (40.0, 0.0) } else { (0.0, 40.0) };
                    move_end(&mut s, shape, (end.0 + by.0, end.1 + by.1));
                }
            }
            let block = num(doc(&s), shape, "TxtWidth");
            // The width of the words on one line, margins and all, read through the shape's own block and taken back.
            run(&mut s, "sheet.set_cell", json!({"page": 1, "id": shape, "cell": "TxtWidth", "formula": "TEXTWIDTH(TheText)"}));
            let words = num(doc(&s), shape, "TxtWidth");
            run(&mut s, "edit.undo", json!({}));
            if block < words - 1e-6 || block < least - 1e-4 {
                wrong.push(format!("{stencil}.{id} {step}: block {block} in, words {words} in, least {least} in"));
            }
        }
    }
    assert!(wrong.is_empty(), "{} failures:\n{}", wrong.len(), wrong.join("\n"));
}

/// Where a master's own block is narrower than a word (its M6 gives the size of the block with no text or a short one), the block grows with its words: they never stack a letter a line.
#[test]
fn words_typed_on_a_block_narrower_than_a_word_stay_on_one_line() {
    let mut wrong = Vec::new();
    for (stencil, id, least) in [
        ("ee-telecom", "switching-stage", 0.0278),
        ("ee-transmission-paths-classic", "3-line-bus-elbow", 0.0278),
        ("hvac-controls", "power-connection", 0.1151),
    ] {
        let (mut s, shape) = dropped(stencil, id);
        let empty = num(doc(&s), shape, "TxtWidth");
        if (empty - least).abs() > 1e-4 {
            wrong.push(format!("{stencil}.{id} dropped: block {empty} in, want {least}"));
        }
        run(&mut s, "shape.set_text", json!({"id": shape, "text": "Signal path"}));
        let block = num(doc(&s), shape, "TxtWidth");
        run(&mut s, "sheet.set_cell", json!({"page": 1, "id": shape, "cell": "TxtWidth", "formula": "TEXTWIDTH(TheText)"}));
        let words = num(doc(&s), shape, "TxtWidth");
        if block < words - 1e-6 {
            wrong.push(format!("{stencil}.{id}: block {block} in, words {words} in"));
        }
    }
    assert!(wrong.is_empty(), "{} failures:\n{}", wrong.len(), wrong.join("\n"));
}

/// The route drawn starts at the begin and ends at the end.
fn route_is_on_its_ends(s: &Session, id: u32) -> bool {
    let (begin, end) = ends(s, id);
    let path = route(doc(s), id);
    let near = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).abs() < 1.0e-6 && (a.1 - b.1).abs() < 1.0e-6;
    matches!((path.first(), path.last()), (Some(&first), Some(&last)) if near(first, begin) && near(last, end))
}

/// The five routed lines of a constant width (the category lines of `entity-relationship` and `object-relational`, and the directory connector of `ldap`; each spec's M5): 5 mm wide and as
/// tall as the signed rise of their ends, not turned, as dropped and after they are glued and routed again. The label's block is as long as the line.
#[test]
fn a_routed_line_of_a_constant_width_takes_the_signed_rise_of_its_ends() {
    let mut wrong = Vec::new();
    for (stencil, id, across, up) in [
        ("entity-relationship", "parent-to-category", 0.0, -26.9875),
        ("entity-relationship", "category-to-child", 0.0, -26.9875),
        ("object-relational", "parent-to-category", 0.0, -26.9875),
        ("object-relational", "category-to-child", 0.0, -26.9875),
        ("ldap", "directory-connector", 4.0064, -8.9984),
    ] {
        let (mut s, line) = dropped(stencil, id);
        let (begin, end) = ends(&s, line);
        let got = ((end.0 - begin.0) * MM, (end.1 - begin.1) * MM);
        if !(close(got.0, across) && close(got.1, up)) {
            wrong.push(format!("{stencil}.{id}: the ends run {got:?}, want ({across}, {up})"));
        }
        let a = drop_shape(&mut s, "rectangle", 2.0, 8.0);
        let b = drop_shape(&mut s, "rectangle", 6.0, 3.0);
        for step in ["dropped", "glued", "moved"] {
            match step {
                "glued" => {
                    run(&mut s, "connector.reconnect", json!({"id": line, "end": "begin", "target": {"id": a}}));
                    run(&mut s, "connector.reconnect", json!({"id": line, "end": "end", "target": {"id": b}}));
                }
                "moved" => {
                    run(&mut s, "shape.move", json!({"ids": [b], "dx": 1.0, "dy": 0.5}));
                }
                _ => {}
            }
            let (begin, end) = ends(&s, line);
            let rise = (end.1 - begin.1) * MM;
            let got = size(&s, line);
            if !(close(got.0, 5.0) && close(got.1, rise)) {
                wrong.push(format!("{stencil}.{id} {step}: size {got:?}, want (5, {rise})"));
            }
            if num(doc(&s), line, "Angle").abs() > 1.0e-9 {
                wrong.push(format!("{stencil}.{id} {step}: the frame turns"));
            }
            let (long, block) = ((end.0 - begin.0).hypot(end.1 - begin.1), num(doc(&s), line, "TxtWidth"));
            if (long - block).abs() > 1.0e-6 {
                wrong.push(format!("{stencil}.{id} {step}: text block {block} in on a line {long} in long"));
            }
            if !route_is_on_its_ends(&s, line) {
                wrong.push(format!("{stencil}.{id} {step}: the route leaves its ends: {:?}", route(doc(&s), line)));
            }
        }
        assert_eq!(check_session(&s), Ok(()), "{stencil}.{id}");
    }
    assert!(wrong.is_empty(), "{} failures:\n{}", wrong.len(), wrong.join("\n"));
}
