//! The sketch drawn in the frame.
//!
//! Most tests record what the walk hands a target, in paper inches: that is the sketch itself, before any rasteriser has touched it. The
//! generator has its own tests (`src/sketch/tests.rs`); these are about what the frame does with it.

use std::sync::Arc;

use diacraft_doc::{Document, RowKey, ShapeType, splitmix64};
use diacraft_render::{Limits, Paint, Parallel, Pixmap, Renderer, SkipKind, Skipped, Target, View};
use diacraft_testkit::build::{MasterBuilder, ShapeBuilder, StyleBuilder};
use kurbo::{Affine, BezPath, ParamCurve, PathEl, Point, Rect, Shape as _, Stroke};

use crate::support::*;

// ---- recording ------------------------------------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
enum Call {
    Fill(BezPath, Paint),
    FillWith(BezPath, Paint, Affine),
    Stroke(BezPath, Stroke, Paint),
    Clip(BezPath),
    Unclip,
}

/// A target that keeps every path the walk hands it, in paper inches.
struct Rec {
    to_px: Affine,
    size: (f64, f64),
    calls: Vec<Call>,
    open: usize,
}

impl Target for Rec {
    fn to_px(&self) -> Affine {
        self.to_px
    }
    fn size(&self) -> (f64, f64) {
        self.size
    }
    fn fill(&mut self, path: &BezPath, paint: &Paint, _: bool) {
        self.calls.push(Call::Fill(path.clone(), paint.clone()));
    }
    fn fill_with_paint_transform(&mut self, path: &BezPath, paint: &Paint, _: bool, transform: Affine) {
        self.calls.push(Call::FillWith(path.clone(), paint.clone(), transform));
    }
    fn stroke(&mut self, path: &BezPath, stroke: &Stroke, paint: &Paint) {
        self.calls.push(Call::Stroke(path.clone(), stroke.clone(), paint.clone()));
    }
    fn blurred<F: FnOnce(&mut Self)>(&mut self, _: f64, draw: F) {
        draw(self);
    }
    fn push_clip(&mut self, path: &BezPath) {
        self.open += 1;
        self.calls.push(Call::Clip(path.clone()));
    }
    fn pop_clip(&mut self) {
        self.open = self.open.saturating_sub(1);
        self.calls.push(Call::Unclip);
    }
    fn image(&mut self, _: &Arc<Pixmap>, _: Affine) {}
    fn mark(&self) -> usize {
        self.open
    }
    fn rewind(&mut self, mark: usize) {
        self.open = mark;
    }
}

/// Page 1 of `doc` walked onto a recording at `ppi` units to the inch, with no paper, and what the walk left out.
fn walked(renderer: &mut Renderer, doc: &Document, ppi: f64) -> (Vec<Call>, Vec<Skipped>) {
    let (w, h) = diacraft_render::page_paper_size(doc, 1).expect("the page has a size");
    let mut target = Rec { to_px: Affine::new([ppi, 0.0, 0.0, -ppi, 0.0, h * ppi]), size: (w * ppi, h * ppi), calls: Vec::new(), open: 0 };
    renderer.set_paper(None);
    let skipped = renderer.draw_onto(doc, 1, &mut target);
    (target.calls, skipped)
}

fn record(doc: &Document) -> (Vec<Call>, Vec<Skipped>) {
    walked(&mut Renderer::new(), doc, 100.0)
}

fn calls_of(doc: &Document) -> Vec<Call> {
    record(doc).0
}

fn strokes(calls: &[Call]) -> Vec<(BezPath, Stroke)> {
    calls.iter().filter_map(|c| if let Call::Stroke(p, s, _) = c { Some((p.clone(), s.clone())) } else { None }).collect()
}

/// The one stroke of a drawing that has one.
#[track_caller]
fn one_stroke(calls: &[Call]) -> (BezPath, Stroke) {
    let mut all = strokes(calls);
    assert_eq!(all.len(), 1, "{calls:?}");
    all.remove(0)
}

/// The paths of the fills, gradient ones included.
fn fills(calls: &[Call]) -> Vec<BezPath> {
    calls.iter().filter_map(|c| if let Call::Fill(p, _) | Call::FillWith(p, _, _) = c { Some(p.clone()) } else { None }).collect()
}

/// The points a path goes through: where it starts and where each element ends.
fn knots(path: &BezPath) -> Vec<Point> {
    path.elements()
        .iter()
        .filter_map(|el| match *el {
            PathEl::MoveTo(p) | PathEl::LineTo(p) | PathEl::QuadTo(_, p) | PathEl::CurveTo(_, _, p) => Some(p),
            PathEl::ClosePath => None,
        })
        .collect()
}

fn curves(path: &BezPath) -> usize {
    path.elements().iter().filter(|el| matches!(el, PathEl::CurveTo(..))).count()
}

fn straight(path: &BezPath) -> usize {
    path.elements().iter().filter(|el| matches!(el, PathEl::LineTo(_))).count()
}

#[track_caller]
fn same_points(a: &[Point], b: &[Point], what: &str) {
    assert_eq!(a.len(), b.len(), "{what}");
    for (p, q) in a.iter().zip(b) {
        assert!(p.distance(*q) < 1.0e-9, "{what}: {p:?} and {q:?}");
    }
}

fn rows(skipped: &[Skipped]) -> Vec<(SkipKind, usize)> {
    skipped.iter().map(|s| (s.kind, s.count)).collect()
}

fn first_of(skipped: &[Skipped], kind: SkipKind) -> &str {
    skipped.iter().find(|s| s.kind == kind).map_or("", |s| s.first.as_str())
}

// ---- documents --------------------------------------------------------------------------------------------------------------

/// Points to inches.
fn pt(v: f64) -> f64 {
    v / 72.0
}

fn in_points(v: f64) -> String {
    pt(v).to_string()
}

/// The sketch cells of a shape with no `SketchSeed` of its own: `amount` points a segment, moved by `change` of their spacing, no extra weight.
fn sketch(sb: ShapeBuilder, amount: &str, change: &str) -> ShapeBuilder {
    sb.cell("SketchEnabled", "1")
        .cell("SketchAmount", amount)
        .cell("SketchLineChange", change)
        .cell("SketchFillChange", change)
        .cell("SketchLineWeight", "0")
}

/// An open line `length` long from `(x, y)` rightwards, with no fill.
fn line(id: u32, x: f64, y: f64, length: f64) -> ShapeBuilder {
    let sb =
        geometry_of(shape_at(id, x, y, length, 0.0), vec![("MoveTo", vec![("X", 0.0), ("Y", 0.0)]), ("LineTo", vec![("X", length), ("Y", 0.0)])]);
    geom_flag(sb, "NoFill", "1").cell("FillPattern", "0")
}

/// A closed outline of `n + 3` segments, each long enough to be sketched: a 1 inch square with its corner at (0.5, 0.5) whose lower side zigzags in `n`
/// pieces (`n` even, so that it ends at the corner (1, 0)).
fn of_many_pieces(n: usize) -> ShapeBuilder {
    let mut rows = vec![("MoveTo", vec![("X", 0.0), ("Y", 0.0)])];
    rows.extend((1..=n).map(|i| ("LineTo", vec![("X", i as f64 / n as f64), ("Y", if i % 2 == 1 { 0.1 } else { 0.0 })])));
    rows.extend([(1.0, 1.0), (0.0, 1.0), (0.0, 0.0)].map(|(x, y)| ("LineTo", vec![("X", x), ("Y", y)])));
    geometry_of(shape_at(1, 0.5, 0.5, 1.0, 1.0), rows)
}

/// A zigzag of `pieces` pieces, each 0.1 inch long, with no fill (the polyline).
fn zigzag(pieces: usize) -> ShapeBuilder {
    let mut rows = vec![("MoveTo", vec![("X", 0.0), ("Y", 0.0)])];
    rows.extend((1..=pieces).map(|i| ("LineTo", vec![("X", if i % 2 == 1 { 0.1 } else { 0.0 }), ("Y", 0.0)])));
    let sb = geometry_of(shape_at(1, 1.0, 1.0, 0.1, 0.0), rows);
    geom_flag(sb, "NoFill", "1").cell("FillPattern", "0")
}

// ----: what a sketch is --------------------------------------------------------------------------------------------

#[test]
fn two_shapes_that_hold_seed_7_draw_apart_one_shape_twice_alike_and_a_sketch_that_is_off_draws_plain() {
    // a seed the shape holds is mixed with its ID.
    let held = |id: u32| sketch(rect(id, 1.0, 1.0, 2.0, 1.0), "5", "0.2").cell("SketchSeed", "7");
    let one = calls_of(&one_page(vec![held(1)]));
    let two = calls_of(&one_page(vec![held(2)]));
    let plain = calls_of(&one_page(vec![rect(1, 1.0, 1.0, 2.0, 1.0)]));
    assert_ne!(one, plain, "the sketch is drawn");
    assert_ne!(one, two, "the same path and seed draw apart when the IDs differ");
    assert_eq!(one, calls_of(&one_page(vec![held(1)])), "one shape drawn twice draws alike");
    let off = record(&one_page(vec![rect(1, 1.0, 1.0, 2.0, 1.0).cell("SketchEnabled", "0").cell("SketchAmount", "9")]));
    assert_eq!(off.0, plain, "with SketchEnabled 0 the other cells count for nothing");
    assert!(off.1.is_empty(), "{:?}", off.1);
}

#[test]
fn a_sketch_stays_within_its_change_of_the_segment_and_widens_the_line_by_its_weight() {
    let length = pt(100.0);
    let shape = sketch(line(1, 1.0, 2.0, length), "1", "0.1").cell("LineWeight", &in_points(1.0));
    let (path, pen) = one_stroke(&calls_of(&one_page(vec![shape])));
    for seg in path.segments() {
        for k in 0..=64 {
            let p = seg.eval(f64::from(k) / 64.0);
            assert!((p.y - 2.0).abs() <= pt(10.0), "{p:?} is more than 10 pt off the segment");
        }
    }
    assert!(knots(&path).iter().any(|p| (p.y - 2.0).abs() > 1.0e-6), "and it does move: {path:?}");
    assert!((pen.width - pt(1.0)).abs() < 1.0e-9);

    let unbroken = calls_of(&one_page(vec![sketch(line(1, 1.0, 2.0, length), "0", "0.1").cell("LineWeight", &in_points(1.0))]));
    let plain = calls_of(&one_page(vec![line(1, 1.0, 2.0, length).cell("LineWeight", &in_points(1.0))]));
    assert_eq!(unbroken, plain, "SketchAmount 0 draws each segment unchanged");

    let wide = sketch(line(1, 1.0, 2.0, length), "1", "0.1").cell("LineWeight", &in_points(1.0)).cell("SketchLineWeight", &in_points(3.0));
    let (_, pen) = one_stroke(&calls_of(&one_page(vec![wide])));
    assert!((pen.width - pt(4.0)).abs() < 1.0e-9, "{}", pen.width);
}

#[test]
fn the_cells_are_drawn_within_their_ranges_and_an_error_value_is_no_move() {
    let heavy = sketch(line(1, 1.0, 2.0, 2.0), "40", "0.2").cell("LineWeight", &in_points(1.0)).cell("SketchLineWeight", "3");
    let (path, pen) = one_stroke(&calls_of(&one_page(vec![heavy])));
    assert!((pen.width - pt(51.0)).abs() < 1.0e-9, "3 inches is held to 50 pt: {}", pen.width);
    assert_eq!(curves(&path), 26, "40 points are held to 25");

    let shape = sketch(rect(1, 1.0, 1.0, 2.0, 1.0), "5", "0.2").cell("SketchFillChange", "#VALUE!");
    let calls = calls_of(&one_page(vec![shape]));
    let plain = calls_of(&one_page(vec![rect(1, 1.0, 1.0, 2.0, 1.0)]));
    assert_eq!(fills(&calls), fills(&plain), "the fill outline is unmoved");
    assert!(curves(&one_stroke(&calls).0) > 0, "and the stroke is sketched");
}

// ----: the seed --------------------------------------------------------------------------------------------

/// A 6 inch line of the shape `id` on an 8 by 4 page, at (1, 1), sketched with 5 points moved by 0.3, under a root style holding `root_seed`
/// for `SketchSeed`; `own` is the seed the shape holds itself.
fn seeded(id: u32, root_seed: &str, own: Option<&str>) -> Document {
    let mut shape = sketch(line(id, 1.0, 1.0, 6.0), "5", "0.3");
    if let Some(seed) = own {
        shape = shape.cell("SketchSeed", seed);
    }
    let root_seed = root_seed.to_owned();
    base().root(move |r| r.cell("SketchSeed", &root_seed)).page(1, page(8.0, 4.0).shape(shape)).build()
}

/// The shares of points 1 to 5 of segment 0, read back from the stroke: each point is 1 inch further along and moved by its share of 0.3 inch.
#[track_caller]
fn shares_of(doc: &Document) -> Vec<f64> {
    let (path, _) = one_stroke(&calls_of(doc));
    let knots = knots(&path);
    assert_eq!(knots.len(), 7, "the start, five moved points and the end: {path:?}");
    knots[1..=5]
        .iter()
        .enumerate()
        .map(|(i, p)| {
            assert!((p.x - (2.0 + i as f64)).abs() < 1.0e-6, "point {i} at {p:?}");
            (p.y - 1.0) / 0.3
        })
        .collect()
}

#[track_caller]
fn assert_shares(got: &[f64], wanted: &[f64], what: &str) {
    for (i, (g, w)) in got.iter().zip(wanted).enumerate() {
        assert!((g - w).abs() < 1.0e-5, "{what}, point {}: {g} wanted {w}", i + 1);
    }
}

/// The share of point `point` of segment 0 of the stroke, for the seed `e`.
fn share_of(e: u32, point: u64) -> f64 {
    2.0 * ((splitmix64((u64::from(e) << 32) + point) >> 11) as f64) / ((1_u64 << 53) as f64) - 1.0
}

#[test]
fn a_seed_is_mixed_with_the_shapes_id_whoever_holds_it() {
    // the seed; the owner's ruling (a), and for a seed the shape holds itself the ruling of 2026-12-09.
    assert_shares(&shares_of(&seeded(1, "0", None)), &[0.447953, 0.187432, 0.534207], "shape 1");
    assert_shares(&shares_of(&seeded(2, "0", None)), &[0.465819, -0.876210, 0.997838], "shape 2");
    // A style holding 7: E is the mix of 7 and the ID.
    let e = u32::try_from(splitmix64((7_u64 << 32) | 1) >> 32).unwrap();
    assert_eq!(e, 440_314_428, "the spec's E");
    let mixed: Vec<f64> = (1..=5).map(|i| share_of(e, i)).collect();
    assert_shares(&shares_of(&seeded(1, "7", None)), &mixed, "a style's 7");
    // A shape holding 7 itself takes the same mix: the cell's holder changes nothing, and the shares are not, which are E = 7's.
    assert_shares(&shares_of(&seeded(1, "0", Some("7"))), &mixed, "its own 7");
    assert_shares(&shares_of(&seeded(1, "9", Some("7"))), &mixed, "its own 7 over a style's 9");
    // Another ID, another wobble, for a seed held alike.
    let other = u32::try_from(splitmix64((7_u64 << 32) | 2) >> 32).unwrap();
    let mixed_2: Vec<f64> = (1..=5).map(|i| share_of(other, i)).collect();
    assert_ne!(mixed, mixed_2);
    assert_shares(&shares_of(&seeded(2, "0", Some("7"))), &mixed_2, "its own 7, shape 2");
}

#[test]
fn a_seed_that_a_masters_shape_holds_or_that_is_marked_inherited_or_that_the_instance_holds_is_mixed_with_the_id() {
    // Whoever holds the cell, the ID is mixed in.
    let instance = |extra: fn(ShapeBuilder) -> ShapeBuilder| {
        let master = MasterBuilder::new().shape(sketch(line(5, 0.0, 0.0, 6.0), "5", "0.3").cell("SketchSeed", "7"));
        let shape = ShapeBuilder::new(1).master(1).cell("PinX", "1").cell("PinY", "1").cell("Width", "6").cell("Height", "0");
        base().master(1, master).page(1, page(8.0, 4.0).shape(extra(shape))).build()
    };
    let mixed: Vec<f64> = (1..=5).map(|i| share_of(440_314_428, i)).collect();
    assert_shares(&shares_of(&instance(|s| s)), &mixed, "the master shape's 7");
    assert_shares(&shares_of(&instance(|s| s.inh("SketchSeed", Some("7")))), &mixed, "F=\"Inh\" is inherited");
    // A cell of its own over the master's is mixed with the ID just the same.
    assert_shares(&shares_of(&instance(|s| s.cell("SketchSeed", "7"))), &mixed, "its own 7");
}

#[test]
fn equal_shapes_of_a_switched_on_drawing_wobble_each_its_own_way_and_so_do_equal_seeds_of_their_own() {
    // the last sentence, the owner's ruling (a), and the ruling of 2026-12-09 for a seed the shape holds.
    let switched = |r: StyleBuilder| {
        r.cell("SketchEnabled", "1")
            .cell("SketchAmount", "5")
            .cell("SketchLineChange", "0.2")
            .cell("SketchFillChange", "0.2")
            .cell("SketchLineWeight", "0")
            .cell("SketchSeed", "0")
    };
    let two = |seed: Option<&str>| {
        let shape = |id: u32, y: f64| {
            let sb = rect(id, 0.5, y, 2.0, 1.0);
            match seed {
                Some(s) => sb.cell("SketchSeed", s),
                None => sb,
            }
        };
        let doc = base().root(switched).page(1, page(4.0, 4.0).shape(shape(1, 0.5)).shape(shape(2, 2.0))).build();
        let all = strokes(&calls_of(&doc));
        assert_eq!(all.len(), 2);
        // Each in its own frame: the second is 1.5 inches higher.
        let first = knots(&all[0].0);
        let second: Vec<Point> = knots(&all[1].0).into_iter().map(|p| Point::new(p.x, p.y - 1.5)).collect();
        (first, second)
    };
    let (first, second) = two(None);
    assert!(first.len() > 5, "sketched");
    assert!(first.iter().zip(&second).any(|(p, q)| p.distance(*q) > 1.0e-3), "two shapes of one style wobble apart");
    let (first, second) = two(Some("7"));
    assert!(first.len() > 5, "sketched");
    assert!(first.iter().zip(&second).any(|(p, q)| p.distance(*q) > 1.0e-3), "two shapes holding one seed of their own wobble apart too");
    // One shape drawn twice draws the same path.
    let again = two(Some("7"));
    same_points(&again.0, &first, "the same shape, the same path");
}

// ----: what else a sketch does ---------------------------------------------------------------------------------

#[test]
fn corners_and_a_connectors_end_stay_on_their_true_points_and_an_arrowhead_keeps_its_shape() {
    // A sketched rectangle and a sketched connector that meets its left side with an arrow.
    let connector = || {
        sketch(line(2, 0.5, 1.5, 1.5).cell("EndArrow", "4").cell("LineWeight", &in_points(1.0)), "5", "0.4").cell("SketchLineWeight", &in_points(3.0))
    };
    let sketched = calls_of(&one_page(vec![connector()]));
    // The 1 pt line and the sketch's 3 pt are drawn 4 pt wide, so the arrowhead is the size a 4 pt line's is.
    let plain = calls_of(&one_page(vec![line(2, 0.5, 1.5, 1.5).cell("EndArrow", "4").cell("LineWeight", &in_points(4.0))]));
    let (shaft, pen) = one_stroke(&sketched);
    assert!(curves(&shaft) > 0, "the shaft is sketched");
    assert!((pen.width - pt(4.0)).abs() < 1.0e-9, "and as wide as its weight and the sketch's");
    assert!(knots(&shaft)[0].distance(Point::new(0.5, 1.5)) < 1.0e-9, "its begin is on its true point");
    assert_eq!(
        fills(&sketched),
        fills(&plain),
        "the arrowhead is the same shape, on the true end, along the true end tangent, and the size of the drawn line's"
    );
    assert_eq!(fills(&sketched).len(), 1);

    let square = sketch(rect(1, 2.0, 1.0, 1.0, 1.0), "5", "0.4");
    let shadowed = square.cell("ShdwPattern", "1").cell("ShapeShdwType", "1").cell("ShapeShdwOffsetX", "0.2").cell("ShapeShdwOffsetY", "-0.2");
    let (calls, skipped) = record(&one_page(vec![shadowed.cell("ShdwForegnd", "#0000FF"), connector()]));
    assert!(skipped.is_empty(), "no shadow and no row: {skipped:?}");
    assert_eq!(fills(&calls).len(), 2, "the rectangle's fill and the arrowhead, no shadow");
    let outline = strokes(&calls).remove(0).0;
    assert!(curves(&outline) > 0);
    for corner in [Point::new(2.0, 1.0), Point::new(3.0, 1.0), Point::new(3.0, 2.0), Point::new(2.0, 2.0)] {
        assert!(knots(&outline).iter().any(|p| p.distance(corner) < 1.0e-9), "{corner:?} is not on the outline");
    }
}

#[test]
fn a_sketched_lines_arrowhead_is_sized_by_the_whole_drawn_width() {
    // The owner's ruling of 2026-12-08: the marks at a line's ends are sized by the drawn width,
    // `LineWeight` plus `SketchLineWeight`, so a sketch's extra weight grows them with the line.
    let arrow_of = |sketched: bool, line_weight: f64, sketch_weight: &str| {
        let sb = line(2, 0.5, 1.5, 1.5).cell("EndArrow", "4").cell("LineWeight", &in_points(line_weight));
        let sb = if sketched { sketch(sb, "5", "0.4").cell("SketchLineWeight", sketch_weight) } else { sb };
        fills(&calls_of(&one_page(vec![sb])))
    };
    let plain = arrow_of(false, 1.0, "0");
    let wider = arrow_of(false, 4.0, "0");
    assert_ne!(wider, plain, "a 4 pt line's arrowhead is larger than a 1 pt line's");
    assert_eq!(arrow_of(true, 1.0, &in_points(3.0)), wider, "the sketch's 3 pt grows the 1 pt line's arrowhead to that of a 4 pt line");
    assert_eq!(arrow_of(true, 1.0, "0"), plain, "with no added weight it keeps the unsketched line's arrowhead");
}

#[test]
fn a_sketch_stands_alone_and_that_is_no_row() {
    // Neither glow nor shadow; and reflection, bevel and a 3-D turn are not skips either.
    let everything = |sketched: &str| {
        rect(1, 1.0, 1.0, 2.0, 1.0)
            .cell("SketchEnabled", sketched)
            .cell("SketchAmount", "5")
            .cell("SketchLineChange", "0.2")
            .cell("SketchFillChange", "0.2")
            .cell("GlowSize", &in_points(5.0))
            .cell("GlowColor", "#FF0000")
            .cell("ShdwPattern", "1")
            .cell("ShapeShdwType", "1")
            .cell("ShapeShdwOffsetX", "0.1")
            .cell("ShapeShdwOffsetY", "-0.1")
            .cell("ReflectionSize", "0.5")
            .cell("SoftEdgesSize", &in_points(4.0))
            .cell("BevelTopType", "1")
            .cell("RotationType", "1")
    };
    let (calls, skipped) = record(&one_page(vec![everything("1")]));
    assert!(skipped.is_empty(), "nothing is left out: {skipped:?}");
    assert_eq!(calls, calls_of(&one_page(vec![sketch(rect(1, 1.0, 1.0, 2.0, 1.0), "5", "0.2")])), "as the sketch with no other effect");
    // With the sketch off the others come back.
    let (calls, skipped) = record(&one_page(vec![everything("0")]));
    assert!(fills(&calls).len() > 1, "the shadow is drawn");
    assert!(rows(&skipped).iter().any(|(kind, _)| *kind == SkipKind::Reflection));
}

#[test]
fn a_guide_is_not_sketched_whatever_its_cells_say() {
    // A guide reads the styles a switch writes, and is drawn plain (the walk draws no guide at all).
    let guide = sketch(rect(1, 1.0, 1.0, 2.0, 1.0), "5", "0.2").kind(ShapeType::Guide);
    let (calls, skipped) = record(&one_page(vec![guide]));
    assert!(calls.is_empty(), "{calls:?}");
    assert_eq!(rows(&skipped), [(SkipKind::Guide, 1)]);
}

// ----: the weight ------------------------------------------------------------------------------------------------------

#[test]
fn the_extra_weight_is_added_on_paper_by_the_pages_scale() {
    let shape = |x: f64, length: f64| {
        line(1, x, 2.0, length)
            .cell("LineWeight", &in_points(1.0))
            .cell("SketchLineWeight", &in_points(3.0))
            .cell("SketchAmount", "0")
            .cell("SketchEnabled", "1")
            .cell("GlowSize", &in_points(5.0))
            .cell("GlowColor", "#FF0000")
    };
    let (calls, skipped) = record(&one_page(vec![shape(1.0, 2.0)]));
    let (path, pen) = one_stroke(&calls);
    assert_eq!(straight(&path), 1, "a straight line: {path:?}");
    assert!((pen.width - pt(4.0)).abs() < 1.0e-9, "{}", pen.width);
    assert_eq!(calls.len(), 1, "no glow");
    assert!(skipped.is_empty(), "{skipped:?}");

    let scaled = base().page(1, page(40.0, 40.0).cell("DrawingScale", "10").shape(shape(10.0, 20.0))).build();
    let (_, pen) = one_stroke(&calls_of(&scaled));
    assert!((pen.width - pt(1.3)).abs() < 1.0e-9, "1 pt and a tenth of 3 pt: {}", pen.width);
}

// ----: caps ----------------------------------------------------------------------------------------------------

#[test]
fn a_polyline_past_the_cap_is_drawn_plain_with_its_own_weight_and_one_row() {
    // The row half.
    let long = |sketched: bool| {
        let sb = zigzag(3_000).cell("LineWeight", &in_points(1.0));
        if sketched { sketch(sb, "5", "0.2").cell("SketchLineWeight", &in_points(3.0)) } else { sb }
    };
    let (calls, skipped) = record(&one_page(vec![long(true)]));
    assert_eq!(calls, calls_of(&one_page(vec![long(false)])), "plain, with LineWeight alone");
    assert_eq!(rows(&skipped), [(SkipKind::Sketch, 1)]);
    assert!(first_of(&skipped, SkipKind::Sketch).contains("points-cap"), "{skipped:?}");
}

#[test]
fn the_cap_is_on_the_stroke_and_the_fill_outline_together() {
    // 223 segments with 5 points are 1,115 points for the stroke and as many for the fill outline.
    let big = || sketch(of_many_pieces(220), "5", "0.2");
    let (calls, skipped) = record(&one_page(vec![big()]));
    assert_eq!(calls, calls_of(&one_page(vec![of_many_pieces(220)])), "both paths are plain");
    assert_eq!(rows(&skipped), [(SkipKind::Sketch, 1)]);
    // With no fill only the stroke counts.
    let (calls, skipped) = record(&one_page(vec![geom_flag(big(), "NoFill", "1")]));
    assert!(curves(&one_stroke(&calls).0) > 0, "sketched");
    assert!(skipped.is_empty(), "{skipped:?}");
}

#[test]
fn a_side_shorter_than_a_twentieth_of_an_inch_stays_straight() {
    let (path, _) = one_stroke(&calls_of(&one_page(vec![sketch(rect(1, 1.0, 1.0, 0.04, 1.0), "5", "0.2")])));
    assert_eq!(straight(&path), 2, "the two short sides: {path:?}");
    assert_eq!(curves(&path), 12, "the two long ones, six pieces each");
}

#[test]
fn three_hundred_shapes_drawn_in_full_give_no_row() {
    let shapes: Vec<ShapeBuilder> =
        (0..300_u32).map(|i| sketch(rect(i + 1, f64::from(i % 20) * 0.2, f64::from(i / 20) * 0.2, 0.15, 0.15), "5", "0.2")).collect();
    let (calls, skipped) = record(&one_page(shapes));
    assert_eq!(strokes(&calls).len(), 300);
    assert!(strokes(&calls).iter().all(|(path, _)| curves(path) > 0));
    assert!(skipped.is_empty(), "{skipped:?}");
}

// ---- work -----------------------------------------------------------------------------------------------------------------------

#[test]
fn the_points_are_charged_as_work_before_they_are_made() {
    // A rectangle's four sides with 5 points are 20 points on the stroke and 20 on the fill outline.
    let work = |shape: ShapeBuilder| {
        let mut renderer = Renderer::new();
        walked(&mut renderer, &one_page(vec![shape]), 100.0);
        renderer.work_done()
    };
    let rectangle = || rect(1, 1.0, 1.0, 2.0, 1.0);
    let plain = work(rectangle());
    assert_eq!(work(sketch(rectangle(), "5", "0.2")) - plain, 40);
    // Only what is painted is sketched: with no line, or no fill, half the points.
    assert_eq!(work(sketch(rectangle().cell("LinePattern", "0"), "5", "0.2")) - work(rectangle().cell("LinePattern", "0")), 20);
    assert_eq!(work(sketch(rectangle().cell("FillPattern", "0"), "5", "0.2")) - work(rectangle().cell("FillPattern", "0")), 20);
}

#[test]
fn a_frame_whose_work_budget_stops_a_sketch_says_budget() {
    let doc = one_page(vec![sketch(rect(1, 1.0, 1.0, 2.0, 1.0), "5", "0.2")]);
    let mut renderer = Renderer::new();
    walked(&mut renderer, &doc, 100.0);
    let whole = renderer.work_done();
    let within = |max_work: u64| {
        let mut renderer = Renderer::new();
        renderer.set_limits(Limits { max_work, ..Limits::unlimited_time() });
        walked(&mut renderer, &doc, 100.0).1
    };
    assert!(within(whole).is_empty(), "all of the work fits");
    let skipped = within(whole - 1);
    assert!(rows(&skipped).contains(&(SkipKind::Sketch, 1)), "{skipped:?}");
    assert!(rows(&skipped).iter().any(|(kind, _)| *kind == SkipKind::WorkLimit), "{skipped:?}");
    assert!(first_of(&skipped, SkipKind::Sketch).contains("budget"), "{skipped:?}");
}

// ----: everywhere the same ---------------------------------------------------------------------------------------------

#[test]
fn the_curves_are_the_same_at_any_zoom() {
    // The wobble is made before zoom and any output's units.
    let doc = one_page(vec![sketch(rect(1, 1.0, 1.0, 2.0, 1.0), "5", "0.2")]);
    let at = |ppi: f64| walked(&mut Renderer::new(), &doc, ppi).0;
    let (small, big) = (at(50.0), at(400.0));
    assert!(curves(&one_stroke(&small).0) > 0, "sketched");
    assert_eq!(small, big);
}

#[test]
fn one_thread_and_thirty_one_give_the_same_bytes() {
    // No thread takes part in the wobble.
    let shapes: Vec<ShapeBuilder> =
        (0..300_u32).map(|i| sketch(rect(i + 1, f64::from(i % 20) * 0.2, f64::from(i / 20) * 0.2, 0.15, 0.15), "5", "0.5")).collect();
    let doc = one_page(shapes);
    let view = View::fit_page(&doc, 1, 100.0).expect("the page has a size");
    let drawn = |threads: usize| {
        let mut renderer = Renderer::new();
        renderer.set_parallel(Parallel::eager(threads));
        let r = renderer.render(&doc, 1, &view);
        (r.rgba_premul, renderer.par_stats())
    };
    let (one, _) = drawn(1);
    let (many, stats) = drawn(31);
    assert_eq!(stats.walks_shared, 1, "the walk was shared out: {stats:?}");
    assert!(one == many, "the bytes differ");
    let plain = {
        let shapes: Vec<ShapeBuilder> = (0..300_u32).map(|i| rect(i + 1, f64::from(i % 20) * 0.2, f64::from(i / 20) * 0.2, 0.15, 0.15)).collect();
        Renderer::new().render(&one_page(shapes), 1, &view).rgba_premul
    };
    assert!(one != plain, "and the page is sketched");
}

// ----: fills and lines -------------------------------------------------------------------------------------------------

/// A two-stop gradient over `sb`: `dir` 0 linear, 10 nested rectangles.
fn gradient(sb: ShapeBuilder, dir: u32, rotates: &str) -> ShapeBuilder {
    let mut sb = sb
        .cell("FillGradientEnabled", "1")
        .cell("FillGradientDir", &dir.to_string())
        .cell("FillGradientAngle", "0.3")
        .cell("RotateGradientWithShape", rotates);
    for (i, (color, pos)) in [("#FF0000", "0"), ("#0000FF", "1")].into_iter().enumerate() {
        let row = RowKey::Ix(i as u32);
        sb = sb
            .row_cell("FillGradient", None, row.clone(), "GradientStopColor", color)
            .row_cell("FillGradient", None, row.clone(), "GradientStopColorTrans", "0")
            .row_cell("FillGradient", None, row, "GradientStopPosition", pos);
    }
    sb
}

#[test]
fn a_gradient_keeps_the_box_of_the_true_path_and_is_clipped_to_the_wobbled_one() {
    // Both frames of a gradient: the shape's own, and the page's.
    for rotates in ["1", "0"] {
        let at = |sketched: bool| {
            let sb = gradient(rect(1, 1.0, 1.0, 2.0, 1.0).cell("LinePattern", "0"), 0, rotates).cell("Angle", "0.2");
            calls_of(&one_page(vec![if sketched { sketch(sb, "3", "0.6") } else { sb }]))
        };
        let (sketched, plain) = (at(true), at(false));
        let (Some(Call::FillWith(path, paint, transform)), Some(Call::FillWith(true_path, true_paint, true_transform))) =
            (sketched.first(), plain.first())
        else {
            panic!("a gradient fill: {sketched:?} {plain:?}");
        };
        assert_ne!(path, true_path, "rotates {rotates}: the outline is wobbled");
        assert_eq!((paint, transform), (true_paint, true_transform), "rotates {rotates}: the gradient is the true box's");
    }
}

#[test]
fn a_gradient_of_nested_rectangles_reaches_past_the_true_box_where_the_wobble_does() {
    // The outermost rectangle is stretched over what the wobbled outline reaches past the true box, so no gap shows there.
    let sb = sketch(gradient(rect(1, 1.0, 1.0, 1.0, 1.0).cell("LinePattern", "0"), 10, "1"), "3", "0.9");
    let calls = calls_of(&one_page(vec![sb]));
    let (Some(Call::Clip(outline)), Some(Call::Fill(outer, _))) = (calls.first(), calls.get(1)) else {
        panic!("a clip and the bands: {calls:?}");
    };
    let truth = Rect::new(1.0, 1.0, 2.0, 2.0);
    let wobbled = outline.bounding_box();
    assert!(wobbled.x0 < truth.x0 || wobbled.y0 < truth.y0 || wobbled.x1 > truth.x1 || wobbled.y1 > truth.y1, "the test needs a bulge: {wobbled:?}");
    let outer = outer.bounding_box();
    assert!(outer.x0 <= wobbled.x0 + 1.0e-9 && outer.y0 <= wobbled.y0 + 1.0e-9, "{outer:?} does not cover {wobbled:?}");
    assert!(outer.x1 >= wobbled.x1 - 1.0e-9 && outer.y1 >= wobbled.y1 - 1.0e-9, "{outer:?} does not cover {wobbled:?}");
}

#[test]
fn dashes_and_compound_bands_are_laid_along_the_wobbled_path() {
    let shape = |extra: &[(&str, &str)]| {
        let mut sb = sketch(line(1, 1.0, 2.0, 2.0).cell("LineWeight", &in_points(4.0)), "5", "0.4").cell("SketchSeed", "7");
        for (name, value) in extra {
            sb = sb.cell(name, value);
        }
        calls_of(&one_page(vec![sb]))
    };
    let (solid, _) = one_stroke(&shape(&[]));
    let (dashed, pen) = one_stroke(&shape(&[("LinePattern", "2")]));
    assert!(!pen.dash_pattern.is_empty(), "dashed");
    assert_eq!(dashed, solid, "along the wobbled path");
    let bands = strokes(&shape(&[("CompoundType", "1")]));
    assert_eq!(bands.len(), 2);
    for (band, _) in &bands {
        assert!(curves(band) > 5, "a band follows the wobble: {band:?}");
    }
}

#[test]
fn a_custom_pattern_covers_the_wobbled_outline_where_it_passes_the_true_box() {
    // The tile is placed by the true box, and enough copies are drawn to reach what bulges past it.
    let tile = MasterBuilder::new()
        .name("Gx1")
        .cell("PageWidth", "0.5")
        .cell("PageHeight", "0.5")
        .cell("PageScale", "1")
        .cell("DrawingScale", "1")
        .shape(rect(5, 0.0, 0.0, 0.5, 0.5).cell("FillForegnd", "#0000FF").cell("LinePattern", "0"));
    let shape = rect(1, 1.0, 1.0, 1.0, 1.0).formula("FillPattern", "USE(\"Gx1\")", "254").cell("LinePattern", "0");
    let mut doc = base().master(1, tile).page(1, page(4.0, 4.0).shape(sketch(shape, "3", "0.9"))).build();
    if let Some(master) = doc.masters.get_mut(0) {
        Arc::make_mut(master).pattern_flags = Some(4);
    }
    let calls = calls_of(&doc);
    let Some(Call::Clip(outline)) = calls.first() else { panic!("the tiles are clipped to the fill: {calls:?}") };
    let wobbled = outline.bounding_box();
    assert!(wobbled.x0 < 1.0 || wobbled.y0 < 1.0 || wobbled.x1 > 2.0 || wobbled.y1 > 2.0, "the test needs a bulge: {wobbled:?}");
    let tiles: Vec<Rect> = fills(&calls).iter().map(|p| p.bounding_box()).collect();
    for tile in &tiles {
        let steps = ((tile.x0 - 1.0) / 0.5, (tile.y0 - 1.0) / 0.5);
        assert!(
            (steps.0 - steps.0.round()).abs() < 1.0e-6 && (steps.1 - steps.1.round()).abs() < 1.0e-6,
            "{tile:?} is not laid from the true corner"
        );
    }
    let covered = tiles.iter().copied().reduce(|a, b| a.union(b)).expect("tiles");
    assert!(covered.x0 <= wobbled.x0 + 1.0e-9 && covered.y0 <= wobbled.y0 + 1.0e-9, "{covered:?} does not cover {wobbled:?}");
    assert!(covered.x1 >= wobbled.x1 - 1.0e-9 && covered.y1 >= wobbled.y1 - 1.0e-9, "{covered:?} does not cover {wobbled:?}");
}
