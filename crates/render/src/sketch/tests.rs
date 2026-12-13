//! The vectors of for the generator, the cap half, the
//! clamps of the seeds, and the edge cases.

use kurbo::{BezPath, CubicBez, ParamCurve, ParamCurveArclen, ParamCurveDeriv, PathEl, Point, Vec2};

use super::{Cells, Channel, MAX_POINTS, Sketched, Sketcher, TooManyPoints, seed_for, share};

fn cells(amount: u8, line_change: f64, fill_change: f64) -> Cells {
    Cells { amount, line_change, fill_change, line_weight: 0.0, seed: 7 }
}

/// A sketcher for a page with no scale, with the seed.
fn sketcher(amount: u8, line_change: f64, fill_change: f64) -> Sketcher {
    Sketcher { cells: cells(amount, line_change, fill_change), seed: 7, paper_per_unit: 1.0 }
}

fn draw(sketcher: &Sketcher, path: &BezPath, channel: Channel) -> Sketched {
    sketcher.sketch(path, channel, MAX_POINTS).expect("within the cap")
}

fn polyline(points: &[(f64, f64)], closed: bool) -> BezPath {
    let mut path = BezPath::new();
    for (i, &(x, y)) in points.iter().enumerate() {
        if i == 0 {
            path.move_to((x, y));
        } else {
            path.line_to((x, y));
        }
    }
    if closed {
        path.close_path();
    }
    path
}

fn line(to: (f64, f64)) -> BezPath {
    polyline(&[(0.0, 0.0), to], false)
}

/// Where each element that draws ends.
fn ends(path: &BezPath) -> Vec<Point> {
    path.elements()
        .iter()
        .filter_map(|el| match *el {
            PathEl::LineTo(p) | PathEl::QuadTo(_, p) | PathEl::CurveTo(_, _, p) => Some(p),
            PathEl::MoveTo(_) | PathEl::ClosePath => None,
        })
        .collect()
}

/// The cubics of a path, each with the point it starts at.
fn cubics(path: &BezPath) -> Vec<CubicBez> {
    let (mut start, mut last, mut out) = (Point::ZERO, Point::ZERO, Vec::new());
    for el in path.elements() {
        match *el {
            PathEl::MoveTo(p) => {
                start = p;
                last = p;
            }
            PathEl::LineTo(p) => last = p,
            PathEl::QuadTo(_, p) => last = p,
            PathEl::CurveTo(c1, c2, p) => {
                out.push(CubicBez::new(last, c1, c2, p));
                last = p;
            }
            PathEl::ClosePath => last = start,
        }
    }
    out
}

fn near(a: Point, b: Point, tolerance: f64) -> bool {
    a.distance(b) <= tolerance
}

fn assert_points(got: &[Point], want: &[(f64, f64)], tolerance: f64) {
    assert_eq!(got.len(), want.len(), "{got:?}");
    for (i, (g, &(x, y))) in got.iter().zip(want).enumerate() {
        assert!(near(*g, Point::new(x, y), tolerance), "point {i}: {g:?}, expected ({x}, {y})");
    }
}

#[test]
fn v3_the_shares_of_a_seed() {
    let first_five = |seed: u32, channel: Channel| (1..=5).map(|i| share(seed, channel, 0, i)).collect::<Vec<_>>();
    let close = |got: &[f64], want: [f64; 5]| got.iter().zip(want).all(|(g, w)| (g - w).abs() <= 1.0e-6);
    let stroke = first_five(7, Channel::Stroke);
    assert!(close(&stroke, [-0.794963, 0.305140, 0.978095, 0.777238, 0.945502]), "{stroke:?}");
    let fill = first_five(7, Channel::Fill);
    assert!(close(&fill, [0.904705, 0.479099, 0.538292, -0.433008, -0.750045]), "{fill:?}");
    assert!((share(8, Channel::Stroke, 0, 1) - 0.240177).abs() <= 1.0e-6);
}

#[test]
fn v4_the_points_of_a_six_inch_segment() {
    let out = draw(&sketcher(5, 0.3, 0.3), &line((6.0, 0.0)), Channel::Stroke);
    assert_eq!(out.points, 5);
    assert_eq!(out.path.elements().first(), Some(&PathEl::MoveTo(Point::ZERO)), "the start does not move");
    let want = [(1.0, -0.238489), (2.0, 0.091542), (3.0, 0.293428), (4.0, 0.233172), (5.0, 0.283651), (6.0, 0.0)];
    assert_points(&ends(&out.path), &want, 1.0e-6);
    assert_eq!(ends(&out.path).last(), Some(&Point::new(6.0, 0.0)), "the end is the true end, not near it");
    let pieces = cubics(&out.path);
    assert_eq!(pieces.len(), 6, "a cubic from each point to the next");
    let (first, last) = (pieces.first().expect("pieces"), pieces.last().expect("pieces"));
    // The end tangents are the true segment's, a third of the spacing in from each end.
    assert!(near(first.p1, Point::new(1.0 / 3.0, 0.0), 1.0e-9), "{:?}", first.p1);
    assert!(near(last.p2, Point::new(6.0 - 1.0 / 3.0, 0.0), 1.0e-9), "{:?}", last.p2);
    // The tangent of an inner point is half the chord of its two neighbours.
    let tangent = (pieces[1].p3 - pieces[0].p0) * 0.5;
    assert!(near(pieces[0].p2, pieces[0].p3 - tangent / 3.0, 1.0e-9), "{pieces:?}");
    assert!(near(pieces[1].p1, pieces[1].p0 + tangent / 3.0, 1.0e-9), "{pieces:?}");
}

#[test]
fn v5_fewer_points_wobble_more_and_none_strays_past_the_spacing() {
    let furthest = |amount: u8| {
        let out = draw(&sketcher(amount, 0.5, 0.5), &line((26.0, 0.0)), Channel::Stroke);
        assert_eq!(out.points, usize::from(amount));
        ends(&out.path).iter().map(|p| p.y.abs()).fold(0.0, f64::max)
    };
    let (one, many) = (furthest(1), furthest(25));
    assert!(one <= 6.5 && many <= 0.5, "{one} {many}");
    assert!(one > 0.5, "1 wobbles most: {one} against {many}");
}

#[test]
fn v2_a_ten_percent_change_moves_no_point_past_ten_percent_of_the_segment_and_an_amount_of_nought_leaves_it_unbroken() {
    let path = line((100.0 / 72.0, 0.0));
    for amount in 1..=25 {
        let out = draw(&sketcher(amount, 0.1, 0.1), &path, Channel::Stroke);
        assert_eq!(out.points, usize::from(amount), "amount {amount}");
        assert!(ends(&out.path).iter().all(|p| p.y.abs() <= 10.0 / 72.0), "amount {amount}: {:?}", ends(&out.path));
    }
    let none = draw(&sketcher(0, 0.1, 0.1), &path, Channel::Stroke);
    assert_eq!((none.path, none.points), (path, 0));
}

#[test]
fn a_change_of_nought_leaves_that_path_as_it_is() {
    let path = polyline(&[(0.0, 0.0), (2.0, 0.0), (2.0, 1.0)], true);
    let sketcher = sketcher(5, 0.14, 0.0);
    let fill = draw(&sketcher, &path, Channel::Fill);
    assert_eq!((fill.path, fill.points), (path.clone(), 0));
    assert_eq!(sketcher.count_points(&path, Channel::Fill, MAX_POINTS), Ok(0));
    assert!(draw(&sketcher, &path, Channel::Stroke).points > 0);
}

#[test]
fn v8_a_polyline_of_three_thousand_short_pieces_is_refused() {
    let pieces: Vec<(f64, f64)> = (0..=3_000).map(|i| (f64::from(i) * 0.1, 0.0)).collect();
    let path = polyline(&pieces, false);
    let sketcher = sketcher(5, 0.2, 0.2);
    assert_eq!(sketcher.sketch(&path, Channel::Stroke, MAX_POINTS), Err(TooManyPoints));
    assert_eq!(sketcher.count_points(&path, Channel::Stroke, MAX_POINTS), Err(TooManyPoints));
}

#[test]
fn v8_the_short_sides_of_a_rectangle_under_five_hundredths_wide_stay_straight() {
    let path = polyline(&[(0.0, 0.0), (0.04, 0.0), (0.04, 1.0), (0.0, 1.0)], true);
    let out = draw(&sketcher(5, 0.3, 0.3), &path, Channel::Stroke);
    assert_eq!(out.points, 10, "the two long sides only");
    let straight: Vec<_> = out.path.elements().iter().filter(|el| matches!(el, PathEl::LineTo(_))).collect();
    // The bottom and the top are the 0.04 in sides; the left one is the closing line, which is sketched.
    assert_eq!(straight, [&PathEl::LineTo(Point::new(0.04, 0.0)), &PathEl::LineTo(Point::new(0.0, 1.0))]);
}

#[test]
fn the_shortest_segment_is_judged_on_paper() {
    let path = line((1.0, 0.0));
    let mut s = sketcher(5, 0.2, 0.2);
    for (paper_per_unit, points) in [(1.0, 5), (0.05, 5), (0.049, 0), (10.0, 5)] {
        s.paper_per_unit = paper_per_unit;
        assert_eq!(draw(&s, &path, Channel::Stroke).points, points, "{paper_per_unit}");
    }
    // The scale only says which segments are short: the curve in the shape's frame is the same.
    s.paper_per_unit = 1.0;
    let one = draw(&s, &path, Channel::Stroke);
    s.paper_per_unit = 400.0;
    assert_eq!(draw(&s, &path, Channel::Stroke), one);
}

#[test]
fn the_cap_is_two_thousand_points_and_what_is_left_of_it_counts() {
    let zigzag = |segments: u32| polyline(&(0..=segments).map(|i| (f64::from(i), f64::from(i % 2))).collect::<Vec<_>>(), false);
    let s = sketcher(25, 0.2, 0.2);
    assert_eq!(draw(&s, &zigzag(80), Channel::Stroke).points, MAX_POINTS);
    assert_eq!(s.sketch(&zigzag(81), Channel::Stroke, MAX_POINTS), Err(TooManyPoints));
    assert_eq!(s.count_points(&zigzag(80), Channel::Stroke, MAX_POINTS), Ok(MAX_POINTS));
    // The fill outline gets what the stroke left.
    assert_eq!(s.sketch(&zigzag(2), Channel::Fill, 50).map(|o| o.points), Ok(50));
    assert_eq!(s.sketch(&zigzag(2), Channel::Fill, 49), Err(TooManyPoints));
    assert_eq!(s.count_points(&zigzag(2), Channel::Fill, 49), Err(TooManyPoints));
}

#[test]
fn v10_the_cells_are_clamped() {
    let c = Cells::clamped(40.0, 2.0, -0.5, 3.0, 7.0);
    assert_eq!((c.amount, c.line_change, c.fill_change, c.seed), (25, 1.0, 0.0, 7));
    assert!((c.line_weight - 50.0 / 72.0).abs() < 1.0e-12, "a stored 3 is 216 pt and draws 50 pt: {}", c.line_weight);
    assert_eq!(Cells::clamped(-3.0, 0.14, 0.1, -1.0, 0.0).amount, 0);
    assert_eq!(Cells::clamped(2.5, 0.14, 0.1, 0.0, 0.0).amount, 3, "rounded to a whole number");
    assert_eq!(Cells::clamped(2.4, 0.14, 0.1, 0.0, 0.0).amount, 2);
    assert!((Cells::clamped(5.0, 0.14, 0.1, 3.0 / 72.0, 0.0).line_weight - 3.0 / 72.0).abs() < 1.0e-12);
    for (seed, want) in [(65_535.0, 65_535), (65_536.0, 0), (65_537.9, 1), (-1.0, 65_535), (-65_536.0, 0), (1.0e300, 0)] {
        assert_eq!(Cells::clamped(5.0, 0.2, 0.2, 0.0, seed).seed, want, "seed {seed}");
    }
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let c = Cells::clamped(bad, bad, bad, bad, bad);
        assert_eq!(c, Cells { amount: 5, line_change: 0.0, fill_change: 0.0, line_weight: 0.0, seed: 0 }, "{bad}");
    }
}

#[test]
fn v10_a_fill_change_that_is_no_number_leaves_the_fill_unmoved_and_the_stroke_sketched() {
    let s = Sketcher { cells: Cells::clamped(5.0, 0.2, f64::NAN, 0.0, 7.0), seed: 7, paper_per_unit: 1.0 };
    let path = line((6.0, 0.0));
    assert_eq!(draw(&s, &path, Channel::Fill).path, path);
    assert_ne!(draw(&s, &path, Channel::Stroke).path, path);
}

#[test]
fn e3_the_ends_of_every_segment_stay_on_their_true_points() {
    let corners = [(0.0, 0.0), (3.0, 0.0), (3.0, 2.0), (5.0, 2.0)];
    let out = draw(&sketcher(5, 0.5, 0.5), &polyline(&corners, false), Channel::Stroke);
    let got = ends(&out.path);
    assert_eq!(got.len(), 18);
    // Every sixth point is the end of a segment, exactly.
    for (i, &(x, y)) in corners.iter().enumerate().skip(1) {
        assert_eq!(got[i * 6 - 1], Point::new(x, y));
    }
    assert!(!out.path.elements().iter().any(|el| matches!(el, PathEl::ClosePath)), "an open path stays open");
}

#[test]
fn e3_each_corner_keeps_its_angle() {
    let out = draw(&sketcher(5, 0.5, 0.5), &polyline(&[(0.0, 0.0), (3.0, 0.0), (3.0, 2.0)], false), Channel::Stroke);
    let pieces = cubics(&out.path);
    let into = pieces[5].p3 - pieces[5].p2;
    let out_of = pieces[6].p1 - pieces[6].p0;
    assert!(into.x > 0.0 && into.y.abs() < 1.0e-9, "{into:?}");
    assert!(out_of.y > 0.0 && out_of.x.abs() < 1.0e-9, "{out_of:?}");
}

#[test]
fn a_closing_line_is_a_segment_and_the_subpath_stays_closed() {
    let square = polyline(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)], true);
    let out = draw(&sketcher(5, 0.2, 0.2), &square, Channel::Stroke);
    assert_eq!(out.points, 20);
    assert_eq!(out.path.elements().last(), Some(&PathEl::ClosePath));
    assert_eq!(ends(&out.path).last(), Some(&Point::ZERO), "the closing line's points end on the start");
    // A path that already came back to its start has no closing line to sketch.
    let back = polyline(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)], true);
    let same = draw(&sketcher(5, 0.2, 0.2), &back, Channel::Stroke);
    assert_eq!(same.points, 20);
    assert_eq!(same.path, out.path, "the same four segments");
}

#[test]
fn segments_are_numbered_in_path_order_across_subpaths_short_ones_too() {
    let mut path = line((0.01, 0.0));
    path.move_to((0.0, 10.0));
    path.line_to((6.0, 10.0));
    let out = draw(&sketcher(5, 0.3, 0.3), &path, Channel::Stroke);
    assert_eq!(out.points, 5);
    // The long line is segment 1: its first point takes segment 1's share, not segment 0's.
    let moved = ends(&out.path)[1];
    assert!(near(moved, Point::new(1.0, 10.0 + 0.3 * share(7, Channel::Stroke, 1, 1)), 1.0e-9), "{moved:?}");
    assert!((share(7, Channel::Stroke, 1, 1) - 0.728775).abs() <= 1.0e-6);
}

#[test]
fn e4_a_segment_of_no_length_or_no_number_is_drawn_as_it_is() {
    let s = sketcher(5, 0.2, 0.2);
    let mut zero = BezPath::new();
    zero.move_to((1.0, 1.0));
    zero.line_to((1.0, 1.0));
    zero.curve_to((1.0, 1.0), (1.0, 1.0), (1.0, 1.0));
    zero.quad_to((1.0, 1.0), (1.0, 1.0));
    let out = draw(&s, &zero, Channel::Stroke);
    assert_eq!((out.path, out.points), (zero, 0));
    // A curve whose length overflows has no finite length either.
    for bad in [f64::NAN, f64::INFINITY, 1.0e308] {
        let mut path = BezPath::new();
        path.move_to((0.0, 0.0));
        path.curve_to((bad, 0.0), (-bad, 1.0), (1.0, 1.0));
        let out = draw(&s, &path, Channel::Stroke);
        assert_eq!(out.points, 0, "{bad}");
        assert_eq!(out.path.elements().len(), path.elements().len(), "{bad}");
        assert!(matches!(out.path.elements()[1], PathEl::CurveTo(..)), "{bad}");
    }
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(draw(&s, &line((bad, 1.0)), Channel::Stroke).points, 0, "{bad}");
    }
    let mut scale = s;
    for bad in [f64::NAN, 0.0, -1.0] {
        scale.paper_per_unit = bad;
        assert_eq!(draw(&scale, &line((6.0, 0.0)), Channel::Stroke).points, 0, "{bad}");
    }
}

#[test]
fn v12_the_seed_of_a_shape_that_holds_none_takes_its_id() {
    assert_eq!(seed_for(0, 1), 2_433_363_436);
    assert_eq!(seed_for(0, 2), 2_539_140_574);
    assert_eq!(seed_for(7, 1), 440_314_428, "a seed the shape holds is mixed with its ID, as one a style holds is");
    assert_ne!(seed_for(7, 1), seed_for(7, 2), "equal seeds, other IDs, other wobbles");
    let close = |seed: u32, want: [f64; 3]| (1..=3).zip(want).all(|(i, w)| (share(seed, Channel::Stroke, 0, i) - w).abs() <= 1.0e-6);
    assert!(close(seed_for(0, 1), [0.447953, 0.187432, 0.534207]));
    assert!(close(seed_for(0, 2), [0.465819, -0.876210, 0.997838]));
}

/// A quarter of the circle of radius 6 about the origin, counterclockwise from (6, 0), as one cubic.
fn quarter_circle() -> (CubicBez, BezPath) {
    let k = 6.0 * 0.552_284_749_830_793_4;
    let cubic = CubicBez::new((6.0, 0.0), (6.0, k), (k, 6.0), (0.0, 6.0));
    let mut path = BezPath::new();
    path.move_to(cubic.p0);
    path.curve_to(cubic.p1, cubic.p2, cubic.p3);
    (cubic, path)
}

#[test]
fn the_points_of_a_curve_sit_at_even_arc_lengths_and_move_along_its_left_normal() {
    let (cubic, path) = quarter_circle();
    let out = draw(&sketcher(5, 0.3, 0.3), &path, Channel::Stroke);
    assert_eq!(out.points, 5);
    let length = cubic.arclen(1.0e-9);
    let spacing = length / 6.0;
    for (i, moved) in (1_u32..).zip(ends(&out.path).iter().take(5)) {
        let t = cubic.inv_arclen(spacing * f64::from(i), 1.0e-9);
        let tangent = cubic.deriv().eval(t).to_vec2().normalize();
        let left = Vec2::new(-tangent.y, tangent.x);
        let want = cubic.eval(t) + left * (share(7, Channel::Stroke, 0, u64::from(i)) * 0.3 * spacing);
        assert!(near(*moved, want, 1.0e-6), "point {i}: {moved:?}, expected {want:?}");
    }
    // The curve leaves its ends the way the true one does.
    let pieces = cubics(&out.path);
    assert!(near(pieces[0].p1, Point::new(6.0, spacing / 3.0), 1.0e-6), "{:?}", pieces[0].p1);
    assert!(near(pieces[5].p2, Point::new(spacing / 3.0, 6.0), 1.0e-6), "{:?}", pieces[5].p2);
    assert_eq!(pieces[5].p3, Point::new(0.0, 6.0));
}

#[test]
fn an_end_whose_control_point_sits_on_it_takes_the_direction_of_the_next() {
    let mut path = BezPath::new();
    path.move_to((0.0, 0.0));
    path.curve_to((0.0, 0.0), (3.0, 3.0), (3.0, 3.0));
    let out = draw(&sketcher(5, 0.2, 0.2), &path, Channel::Stroke);
    let pieces = cubics(&out.path);
    assert_eq!(pieces.len(), 6);
    let (start, end) = (pieces[0].p1 - pieces[0].p0, pieces[5].p3 - pieces[5].p2);
    assert!(start.x > 0.0 && (start.x - start.y).abs() < 1.0e-9, "{start:?}");
    assert!(end.x > 0.0 && (end.x - end.y).abs() < 1.0e-9, "{end:?}");
}

#[test]
fn a_quadratic_segment_is_sketched_too() {
    let mut path = BezPath::new();
    path.move_to((0.0, 0.0));
    path.quad_to((3.0, 3.0), (6.0, 0.0));
    let out = draw(&sketcher(5, 0.2, 0.2), &path, Channel::Stroke);
    assert_eq!(out.points, 5);
    assert_eq!(ends(&out.path).last(), Some(&Point::new(6.0, 0.0)));
}

#[test]
fn a_wobble_is_the_same_every_time_and_differs_by_seed_and_channel() {
    let path = polyline(&[(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)], true);
    let s = sketcher(5, 0.2, 0.2);
    assert_eq!(draw(&s, &path, Channel::Stroke), draw(&s, &path, Channel::Stroke));
    assert_ne!(draw(&s, &path, Channel::Stroke).path, draw(&s, &path, Channel::Fill).path);
    let mut other = s;
    other.seed = 8;
    assert_ne!(draw(&s, &path, Channel::Stroke).path, draw(&other, &path, Channel::Stroke).path);
}

#[test]
fn huge_and_tiny_paths_end_within_the_cap_with_finite_points() {
    let s = sketcher(25, 1.0, 1.0);
    for size in [1.0e-300, 1.0e-3, 1.0, 1.0e9, 1.0e15] {
        let mut path = BezPath::new();
        path.move_to((size, size));
        path.curve_to((2.0 * size, size), (size, 2.0 * size), (size, size));
        path.curve_to((-size, size), (size, -size), (2.0 * size, 2.0 * size));
        path.close_path();
        let out = draw(&s, &path, Channel::Stroke);
        // Three segments of 25 points, but for the sizes too small to see.
        assert_eq!(out.points, if size < 0.05 { 0 } else { 75 }, "{size}");
        assert!(out.path.elements().len() <= path.elements().len() + out.points + 3, "{size}");
        assert!(out.path.elements().iter().all(|el| match *el {
            PathEl::CurveTo(a, b, c) => [a, b, c].iter().all(|p| p.is_finite()),
            PathEl::MoveTo(p) | PathEl::LineTo(p) => p.is_finite(),
            PathEl::QuadTo(a, b) => a.is_finite() && b.is_finite(),
            PathEl::ClosePath => true,
        }));
    }
}

/// A path of very many short pieces is counted without measuring past the cap: the count stops at the first segment over it.
#[test]
fn a_long_path_is_refused_as_soon_as_the_cap_is_passed() {
    let pieces: Vec<(f64, f64)> = (0..200_000).map(|i| (f64::from(i), 0.0)).collect();
    let s = sketcher(1, 0.2, 0.2);
    assert_eq!(s.count_points(&polyline(&pieces, false), Channel::Stroke, MAX_POINTS), Err(TooManyPoints));
}
