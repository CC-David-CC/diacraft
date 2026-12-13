//! A shape's outline as a draw.io cell holds it (M-OUT-GEO): a named outline where one fits, else an inline stencil.
//!
//! **A stencil is the path the renderer draws.** The walk of each shown `Geometry` section is `diacraft_geom::build_row_draws`, the renderer's own, with an `ArcTo` and an elliptical arc written
//! as one SVG arc from the same arithmetic (`circular_arc`, `elliptical_arc`), and the renderer's rounding of corners (`diacraft_render::round_corners`) on every run of straight lines.
//! A run that ends where it began is closed, the last line back to the start being the close itself.

use std::cell::Cell;
use std::f64::consts::PI;

use diacraft_doc::{CellAddr, SheetRef};
use diacraft_geom::kurbo::{Affine, BezPath, PathEl, Point, Rect, Shape as _, Size, Vec2};
use diacraft_geom::{Bound, DrawStep, GeomRow, build_paths, build_row_draws, circular_arc, elliptical_arc, is_closed};
use diacraft_mxfile::write::number;
use diacraft_mxfile::write_stencil::{Figure, Paint, Part, Segment, Stencil};

use super::PX;
use crate::draw::read::Reader;

/// The most `Geometry` sections of a shape that are read, and the most rows of all of them together, its master's with its own: an outline of that many steps is past
/// [`MAX_STEPS`] anyway.
const MAX_SECTIONS: usize = 1_024;
const MAX_ROWS: usize = 100_000;

/// The most `Geometry` rows read for all the shapes of one write together. Instances of one master each read its rows, as the renderer does (formulas work out per instance), so a
/// bound for one shape does not bound a drawing of many of them. A shape past what is left is written as a box (counted), and a connector's route as straight (counted). Real files
/// hold at most 31,273 rows.
pub(super) const DRAWING_ROWS: usize = 4_000_000;

/// The most `Connection` rows read for the shapes of one write together, as [`DRAWING_ROWS`] for `Geometry` rows: each instance of a master reads its rows, so one shape's bound does
/// not bound many instances of it. A shape whose rows would pass what is left is written with no `points` key (counted).
pub(super) const DRAWING_POINT_ROWS: usize = 4_000_000;

/// The most `Prop` rows read for the shapes and pages of one write together, beside the 320,000 of one shape or page. A write whose next shape or page would pass it is refused in
/// words, since no shape data is left out with no word.
pub(super) const DRAWING_DATA_ROWS: usize = 4_000_000;

/// The rows left to read in one write.
pub(super) struct RowBudget(Cell<usize>);

impl RowBudget {
    pub(super) fn new(rows: usize) -> RowBudget {
        RowBudget(Cell::new(rows))
    }

    pub(super) fn left(&self) -> usize {
        self.0.get()
    }

    pub(super) fn take(&self, rows: usize) {
        self.0.set(self.0.get().saturating_sub(rows));
    }
}

/// How thick the line of `sheet` is drawn: the height of the box, with the line along its middle (`Height*0.5` of the shape's own frame), that holds every shown path of it. `None` for a
/// shape that draws nothing beside its line. The open of a draw.io arrow gives it to the instance of a master that is a line, whose own height is 0, so that the instance has a box.
pub(crate) fn line_thickness(reader: &Reader<'_>, sheet: &SheetRef) -> Option<f64> {
    let (sections, _) = shown(reader, sheet, &RowBudget::new(MAX_ROWS));
    let (width, height) = (reader.number(sheet, "Width"), reader.number(sheet, "Height"));
    let middle = height / 2.0;
    let reach = sections
        .iter()
        .filter_map(|section| build_paths(&section.rows, Size::new(width, height)).ok())
        .filter(|built| !built.stroke.is_empty())
        .map(|built| built.stroke.bounding_box())
        .fold(0.0_f64, |reach, held| reach.max((held.y0 - middle).abs()).max((held.y1 - middle).abs()));
    (reach.is_finite() && reach > 0.0).then_some(reach * 2.0)
}

/// The most steps the outline of one shape holds, all its sections together: past the stencil's own budget (S-R16) it is written as its box.
const MAX_STEPS: usize = 100_000;

/// Shares of a box this far apart are the same.
const SHARE_EPS: f64 = 5.0e-5;

/// A shown `Geometry` section.
pub(super) struct Section {
    /// Its `IX`.
    pub ix: Option<u32>,
    pub rows: Vec<GeomRow>,
    pub no_fill: bool,
    pub no_line: bool,
}

/// The shown `Geometry` sections of a sheet, and whether some of them were past what is read. A section that would pass what is left of [`MAX_ROWS`] for the shape, or of `drawing`
/// for the write, is not merged.
pub(super) fn shown(reader: &Reader<'_>, sheet: &SheetRef, drawing: &RowBudget) -> (Vec<Section>, bool) {
    let res = reader.resolver();
    let Some(keys) = res.effective_sections_within(sheet, "Geometry", MAX_SECTIONS) else { return (Vec::new(), false) };
    let Ok(keys) = keys else { return (Vec::new(), true) };
    let mut out = Vec::new();
    let mut cut = false;
    let mut left = MAX_ROWS.min(drawing.left());
    for key in keys {
        let flag = |name: &str| reader.addr_number(sheet, &CellAddr::in_section("Geometry", key.ix, name)) != 0.0;
        if flag("NoShow") {
            continue;
        }
        let rows = match res.effective_rows_within(sheet, &key, left) {
            Some(Ok(rows)) => rows,
            Some(Err(_)) => {
                cut = true;
                continue;
            }
            None => continue,
        };
        // What the merge walked: the rows of every layer, which may be more than are left merged.
        let held = res.rows_held(sheet, &key).unwrap_or(rows.len());
        left = left.saturating_sub(held);
        drawing.take(held);
        let (geom, _) = reader.worked().geom_rows(sheet, &key, &rows);
        if !geom.is_empty() {
            out.push(Section { ix: key.ix, rows: geom, no_fill: flag("NoFill"), no_line: flag("NoLine") });
        }
    }
    (out, cut)
}

/// One step of a path in the shape's own frame (drawing units, y up).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Step {
    Move(Point),
    Line(Point),
    Quad(Point, Point),
    Cubic(Point, Point, Point),
    /// An elliptical arc: its radii, the angle of the axis `radii.x` lies along and its signed sweep (both in radians, counterclockwise), and where it ends.
    Arc {
        to: Point,
        radii: Vec2,
        rotation: f64,
        sweep: f64,
    },
    Close,
}

fn end_of(step: &DrawStep) -> Point {
    match *step {
        DrawStep::Jump(p) | DrawStep::Line(p) | DrawStep::Quad(_, p) | DrawStep::Cubic(_, _, p) => p,
    }
}

fn step_of(step: &DrawStep) -> Step {
    match *step {
        DrawStep::Jump(p) => Step::Move(p),
        DrawStep::Line(p) => Step::Line(p),
        DrawStep::Quad(c, p) => Step::Quad(c, p),
        DrawStep::Cubic(a, b, p) => Step::Cubic(a, b, p),
    }
}

/// The steps of each section, as [`walk`] gives them, within [`MAX_STEPS`] for the shape: a section past it gives none, as one the renderer gives no path for.
pub(super) fn walk_all(sections: &[Section], size: Size) -> Vec<Option<Vec<Step>>> {
    let mut left = MAX_STEPS;
    sections
        .iter()
        .map(|section| {
            if left == 0 {
                return None;
            }
            let steps = walk(&section.rows, size)?;
            left = left.checked_sub(steps.len())?;
            Some(steps)
        })
        .collect()
}

/// The steps of a section's rows, runs closed where they end where they began and infinite lines clipped to the box. `None` where the renderer gives no path.
pub(super) fn walk(rows: &[GeomRow], size: Size) -> Option<Vec<Step>> {
    let draws = build_row_draws(rows, size, Bound::default()).ok()?;
    let mut out = Vec::new();
    let mut pen: Option<Point> = None;
    for drawn in &draws.rows {
        let Some(end) = drawn.steps.last().map(end_of) else { continue };
        let row = rows.get(drawn.first);
        match pen.zip(row).and_then(|(from, row)| arc_of(row, from, end, size)) {
            Some(arcs) => out.extend(arcs),
            None => out.extend(drawn.steps.iter().map(step_of)),
        }
        // An `Ellipse` leaves no pen.
        pen = (!matches!(row, Some(GeomRow::Ellipse { .. }))).then_some(end);
        if out.len() > MAX_STEPS {
            return None;
        }
    }
    if rows.iter().any(|r| matches!(r, GeomRow::InfiniteLine { .. })) {
        let built = build_paths(rows, size).ok()?;
        let window = Rect::new(0.0, 0.0, size.width, size.height);
        for line in built.infinite_lines {
            if let Some(line) = line.clip(window) {
                out.extend([Step::Move(line.p0), Step::Line(line.p1)]);
            }
        }
    }
    Some(close_runs(out))
}

/// The arcs of a row that is an arc, from the pen `from` to `to`, by the renderer's arithmetic; `None` for a row the renderer draws as lines or curves.
fn arc_of(row: &GeomRow, from: Point, to: Point, size: Size) -> Option<Vec<Step>> {
    let elliptic = |mid: Point, angle: f64, ratio: f64| {
        let arc = elliptical_arc(from, mid, to, angle, ratio).ok()?;
        Some(arcs(arc.center, arc.radii, arc.rotation, arc.start_angle, arc.sweep, to))
    };
    match row {
        GeomRow::ArcTo { bow, .. } => {
            let arc = circular_arc(from, to, *bow, size).ok()?;
            Some(arcs(arc.center, Vec2::new(arc.radius, arc.radius), 0.0, arc.start_angle, arc.sweep, to))
        }
        GeomRow::EllipticalArcTo { mid_x, mid_y, angle, ratio, .. } => elliptic(Point::new(*mid_x, *mid_y), *angle, *ratio),
        GeomRow::RelEllipticalArcTo { mid_x, mid_y, angle, ratio, .. } => {
            elliptic(Point::new(*mid_x * size.width, *mid_y * size.height), *angle, *ratio)
        }
        _ => None,
    }
}

/// An arc as steps. One that goes nearly all the way round ends where it began, which SVG's form draws as nothing, so it is written in two halves.
fn arcs(center: Point, radii: Vec2, rotation: f64, start: f64, sweep: f64, to: Point) -> Vec<Step> {
    if sweep.abs() <= 1.9 * PI {
        return vec![Step::Arc { to, radii, rotation, sweep }];
    }
    let half = sweep / 2.0;
    let t = start + half;
    let (sin, cos) = rotation.sin_cos();
    let (u, v) = (Vec2::new(cos, sin) * radii.x, Vec2::new(-sin, cos) * radii.y);
    let middle = center + u * t.cos() + v * t.sin();
    vec![Step::Arc { to: middle, radii, rotation, sweep: half }, Step::Arc { to, radii, rotation, sweep: half }]
}

fn end_point(step: &Step) -> Option<Point> {
    match *step {
        Step::Move(p) | Step::Line(p) | Step::Quad(_, p) | Step::Cubic(_, _, p) | Step::Arc { to: p, .. } => Some(p),
        Step::Close => None,
    }
}

/// Closes each run that ends where it began: its last line back to the start becomes the close.
fn close_runs(steps: Vec<Step>) -> Vec<Step> {
    let mut out: Vec<Step> = Vec::with_capacity(steps.len());
    let mut start: Option<(Point, usize)> = None;
    let close = |out: &mut Vec<Step>, start: Option<(Point, usize)>| {
        let Some((from, at)) = start else { return };
        let Some(end) = out.last().and_then(end_point) else { return };
        if out.len() > at + 1 && is_closed(from, end) {
            if matches!(out.last(), Some(Step::Line(_))) {
                out.pop();
            }
            out.push(Step::Close);
        }
    };
    for step in steps {
        if let Step::Move(p) = step {
            close(&mut out, start);
            start = Some((p, out.len()));
        }
        out.push(step);
    }
    close(&mut out, start);
    out
}

/// The renderer's rounding of corners (`Rounding`), on every run that is only straight lines; a run with a curve is left as it is.
pub(super) fn rounded(steps: Vec<Step>, radius: f64) -> Vec<Step> {
    if !(radius.is_finite() && radius > 0.0) {
        return steps;
    }
    let mut out = Vec::with_capacity(steps.len());
    let mut run: Vec<Step> = Vec::new();
    let flush = |run: &mut Vec<Step>, out: &mut Vec<Step>| {
        let straight = run.iter().all(|s| matches!(s, Step::Move(_) | Step::Line(_) | Step::Close));
        if !straight {
            out.append(run);
            return;
        }
        let mut path = BezPath::new();
        for step in run.drain(..) {
            match step {
                Step::Move(p) => path.move_to(p),
                Step::Line(p) => path.line_to(p),
                Step::Close => path.close_path(),
                _ => {}
            }
        }
        out.extend(diacraft_render::round_corners(&path, radius).elements().iter().map(|el| match *el {
            PathEl::MoveTo(p) => Step::Move(p),
            PathEl::LineTo(p) => Step::Line(p),
            PathEl::QuadTo(c, p) => Step::Quad(c, p),
            PathEl::CurveTo(a, b, p) => Step::Cubic(a, b, p),
            PathEl::ClosePath => Step::Close,
        }));
    };
    for step in steps {
        if matches!(step, Step::Move(_)) && !run.is_empty() {
            flush(&mut run, &mut out);
        }
        run.push(step);
    }
    if !run.is_empty() {
        flush(&mut run, &mut out);
    }
    out
}

/// The steps as a stencil's segments, through `to_px`: a frame of rotations, mirrors and one scale.
pub(super) fn segments(steps: &[Step], to_px: Affine) -> Vec<Segment> {
    let [a, b, c, d, _, _] = to_px.as_coeffs();
    let det = a * d - b * c;
    let scale = det.abs().sqrt();
    let at = |p: Point| to_px * p;
    steps
        .iter()
        .map(|step| match *step {
            Step::Move(p) => {
                let p = at(p);
                Segment::Move { x: p.x, y: p.y }
            }
            Step::Line(p) => {
                let p = at(p);
                Segment::Line { x: p.x, y: p.y }
            }
            Step::Quad(q, p) => {
                let (q, p) = (at(q), at(p));
                Segment::Quad { x1: q.x, y1: q.y, x2: p.x, y2: p.y }
            }
            Step::Cubic(first, second, p) => {
                let (first, second, p) = (at(first), at(second), at(p));
                Segment::Curve { x1: first.x, y1: first.y, x2: second.x, y2: second.y, x3: p.x, y3: p.y }
            }
            Step::Arc { to, radii, rotation, sweep } => {
                let (sin, cos) = rotation.sin_cos();
                let axis = Vec2::new(a * cos + c * sin, b * cos + d * sin);
                let p = at(to);
                Segment::Arc {
                    rx: radii.x * scale,
                    ry: radii.y * scale,
                    rotation: axis.atan2().to_degrees(),
                    large: sweep.abs() > PI,
                    // SVG's sweep flag is the way of growing angle in the stencil's own space.
                    sweep: sweep * det > 0.0,
                    x: p.x,
                    y: p.y,
                }
            }
            Step::Close => Segment::Close,
        })
        .collect()
}

/// Whether the section is one `Ellipse` row that fills the box.
fn fills_box_as_ellipse(rows: &[GeomRow], size: Size) -> bool {
    let [GeomRow::Ellipse { x, y, first_x, first_y, second_x, second_y }] = rows else { return false };
    let (w, h) = (size.width, size.height);
    let near = |a: f64, b: f64| (a - b).abs() <= 1.0e-6 * (1.0 + w.abs() + h.abs());
    if !(near(*x, w / 2.0) && near(*y, h / 2.0)) {
        return false;
    }
    let (u, v) = ((first_x - x, first_y - y), (second_x - x, second_y - y));
    let along_x = |p: (f64, f64)| near(p.0.abs(), w.abs() / 2.0) && near(p.1, 0.0);
    let along_y = |p: (f64, f64)| near(p.0, 0.0) && near(p.1.abs(), h.abs() / 2.0);
    (along_x(u) && along_y(v)) || (along_y(u) && along_x(v))
}

/// The corners of a section that is one closed run of straight lines, as shares of the box from its top left.
fn polygon(steps: &[Step], size: Size) -> Option<Vec<(f64, f64)>> {
    if !(size.width.abs() > 1.0e-9 && size.height.abs() > 1.0e-9) {
        return None;
    }
    let (Some(Step::Move(first)), Some(Step::Close)) = (steps.first(), steps.last()) else { return None };
    let share = |p: Point| (p.x / size.width, 1.0 - p.y / size.height);
    let mut out = vec![share(*first)];
    for step in steps.get(1..steps.len().saturating_sub(1))? {
        let Step::Line(p) = step else { return None };
        out.push(share(*p));
        if out.len() > 4 {
            return None;
        }
    }
    Some(out)
}

/// Whether `points` are exactly `want`, in any order.
fn same_set(points: &[(f64, f64)], want: &[(f64, f64)]) -> bool {
    let near = |a: &(f64, f64), b: &(f64, f64)| (a.0 - b.0).abs() <= SHARE_EPS && (a.1 - b.1).abs() <= SHARE_EPS;
    points.len() == want.len() && want.iter().all(|w| points.iter().filter(|p| near(p, w)).count() == 1)
}

/// Whether every step round the polygon changes `x` and `y` as `both` says (a rectangle changes one of them, a rhombus both).
fn goes_round(points: &[(f64, f64)], both: bool) -> bool {
    let changed = |a: f64, b: f64| (a - b).abs() > SHARE_EPS;
    (0..points.len()).all(|i| {
        let (Some(a), Some(b)) = (points.get(i), points.get((i + 1) % points.len())) else { return false };
        let (x, y) = (changed(a.0, b.0), changed(a.1, b.1));
        if both { x && y } else { x != y }
    })
}

/// The keys of the named outline the one shown section is, or `None` for a stencil.
pub(super) fn named(section: &Section, steps: &[Step], size: Size, rounding: f64) -> Option<Vec<(&'static str, String)>> {
    if fills_box_as_ellipse(&section.rows, size) {
        return Some(vec![("ellipse", String::new())]);
    }
    let points = polygon(steps, size)?;
    if same_set(&points, &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]) && goes_round(&points, false) {
        return Some(if rounding > 0.0 {
            vec![("rounded", "1".to_owned()), ("absoluteArcSize", "1".to_owned()), ("arcSize", number(rounding * 2.0 * PX))]
        } else {
            vec![("rounded", "0".to_owned())]
        });
    }
    if rounding > 0.0 {
        return None;
    }
    if same_set(&points, &[(0.5, 0.0), (1.0, 0.5), (0.5, 1.0), (0.0, 0.5)]) && goes_round(&points, true) {
        return Some(vec![("rhombus", String::new())]);
    }
    if same_set(&points, &[(0.0, 0.0), (1.0, 0.5), (0.0, 1.0)]) {
        return Some(vec![("triangle", String::new())]);
    }
    None
}

/// Whether `to_px` keeps the axes on the axes (a turn by quarters, a mirror, one scale): only then is the box of a turned ellipse the box of two of its corners.
fn keeps_axes(to_px: Affine) -> bool {
    let [a, b, c, d, _, _] = to_px.as_coeffs();
    let near = 1.0e-6 * (a.abs() + b.abs() + c.abs() + d.abs());
    (b.abs() <= near && c.abs() <= near) || (a.abs() <= near && d.abs() <= near)
}

/// A section's part of a stencil: its figure and paint, in the px of a box `to_px` makes. `None` for a part that draws nothing.
pub(super) fn part(section: &Section, steps: &[Step], size: Size, to_px: Affine, fill: bool, line: bool) -> Option<Part> {
    let paint = match (fill && !section.no_fill, line && !section.no_line) {
        (true, true) => Paint::FillStroke,
        (true, false) => Paint::Fill,
        (false, true) => Paint::Stroke,
        (false, false) => return None,
    };
    if steps.iter().all(|s| matches!(s, Step::Move(_) | Step::Close)) {
        return None;
    }
    if fills_box_as_ellipse(&section.rows, size) && keeps_axes(to_px) {
        let corners = [to_px * Point::ORIGIN, to_px * Point::new(size.width, size.height)];
        let rect = Rect::from_points(corners[0], corners[1]);
        let figure = Figure::Ellipse { x: rect.x0, y: rect.y0, w: rect.width(), h: rect.height() };
        return Some(Part { figure, paint });
    }
    Some(Part { figure: Figure::Path(segments(steps, to_px)), paint })
}

/// A stencil of `parts` in a box of `width` by `height` px (at least 1 px each way: a stencil's own space is never empty).
pub(super) fn stencil(width: f64, height: f64, parts: Vec<Part>) -> Stencil {
    Stencil { width: width.max(1.0), height: height.max(1.0), parts }
}

/// The map from the shape's own frame to a stencil's px: x as it is, y down from the box's top.
pub(super) fn own_px(height: f64) -> Affine {
    Affine::new([PX, 0.0, 0.0, -PX, 0.0, height * PX])
}
