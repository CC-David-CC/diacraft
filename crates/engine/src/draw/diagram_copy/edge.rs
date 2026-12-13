//! A one-dimensional shape as a draw.io cell (M-OUT-EDGE): an edge with its ends, glue, route, line ends and label, or, for a shape that is glued at no end
//! and draws a curve, a vertex of its path's box whose stencil is the path. A one-dimensional group glued at neither end is not written here: it is a group with its members, written as any
//! two-dimensional one (`shape.rs`). An edge's text that is turned on the page is a label cell of its own, since draw.io does not turn an edge's own label.

use diacraft_doc::{CellAddr, Connect, Owner, RowKey, ShapeRef, SheetRef};
use diacraft_geom::kurbo::{Affine, BezPath, PathEl, Point, Rect, Shape as _, Size};
use diacraft_geom::{Bound, GeomRow, build_paths, rules};
use diacraft_mxfile::write::{Cell, Point as Pt, Shape as Kind, number, share};
use diacraft_mxfile::write_file::LabelPlace;
use diacraft_mxfile::{MIDDLE_X, MIDDLE_Y};

use super::outline::{self, Section, Step};
use super::shape::{Mapper, Node, Place, is_boxed_line};
use super::{PX, text};
use crate::draw::style::{RouteStyle, route_style};
use crate::draw::{Problem, line_glue, reading_direction};

/// The most waypoints one connector gives.
const MAX_POINTS: usize = 4_096;

/// How far from level a connector's text may be, degrees, and still be written as the edge's own label.
const LEVEL: f64 = 0.01;

/// The cells of a one-dimensional shape: its own, where an edge's own label sits, and the label cell of a turned text with whether it has placeholders.
pub(super) struct Cells {
    pub cell: Cell,
    pub place: Option<LabelPlace>,
    pub label: Option<(Cell, bool)>,
}

/// The path of a one-dimensional shape's shown `Geometry` sections.
struct Path {
    sections: Vec<Section>,
    /// Whether every row is a straight one.
    straight: bool,
}

fn path_of(mapper: &Mapper<'_, '_>, sheet: &SheetRef) -> (Path, bool) {
    let (sections, cut) = outline::shown(mapper.reader, sheet, mapper.rows);
    let routed = mapper.reader.is_routed(sheet);
    let straight = sections.iter().flat_map(|s| &s.rows).all(|row| match row {
        GeomRow::MoveTo { .. } | GeomRow::LineTo { .. } | GeomRow::RelMoveTo { .. } | GeomRow::RelLineTo { .. } | GeomRow::PolylineTo { .. } => true,
        // The two sides of a line jump of a route DiaCraft keeps are one leg.
        GeomRow::ArcTo { .. } => routed,
        _ => false,
    });
    (Path { sections, straight }, cut)
}

impl Path {
    /// Whether some shown section is a polygon: straight legs, three at the least, that come back to where they began (Q-DRAWIO1DDOUBLE (a)). A path of curves is not.
    fn closes(&self, size: Size) -> bool {
        self.straight && outline::walk_all(&self.sections, size).iter().flatten().any(|steps| has_polygon(steps))
    }
}

/// Whether a section's steps hold a run of two lines or more that is closed.
fn has_polygon(steps: &[Step]) -> bool {
    let mut legs = 0usize;
    for step in steps {
        match step {
            Step::Move(_) => legs = 0,
            Step::Line(_) => legs += 1,
            Step::Close if legs >= 2 => return true,
            _ => {}
        }
    }
    false
}

/// How a one-dimensional group (a one-dimensional shape with members) is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GroupWay {
    /// Glued at neither end: a draw.io group with its members, so that it keeps its look.
    Group,
    /// Glued at an end: an edge, which follows its ends and holds no members.
    Line,
}

/// How the shape of `node` is written when it is a one-dimensional group, `None` for any other shape. The walk of a page (an edge leaves the members out), the cell and the glue to the shape
/// each ask, and have the same answer. An end is glued when a `Connect` row says so or holds it on a line; a glued control handle is no end.
pub(super) fn group_way(mapper: &Mapper<'_, '_>, node: &Node, shape: &diacraft_doc::Shape) -> Option<GroupWay> {
    let sheet = node.sheet();
    if !mapper.reader.is_one_d(&sheet) || mapper.reader.resolver().effective_members(node.at()).is_none_or(|members| members.is_empty()) {
        return None;
    }
    // A master's member that an instance leaves out has no `Connect` rows of its own.
    let rows = if node.left_out.is_empty() { mapper.glue.get(&shape.id).map(Vec::as_slice).unwrap_or_default() } else { &[] };
    let glued = rows.iter().any(of_an_end) || !held_ends(mapper, &sheet, &[]).is_empty();
    Some(if glued { GroupWay::Line } else { GroupWay::Group })
}

/// Whether a `Connect` row is of an end of its shape, and not of a control handle.
fn of_an_end(connect: &Connect) -> bool {
    connect.from_cell.as_deref().is_none_or(|c| c.starts_with("Begin") || c.starts_with("End"))
}

/// Whether neither end of the one-dimensional shape `id` of `sheet` is glued, to a shape or onto a line.
pub(super) fn ends_are_free(mapper: &Mapper<'_, '_>, sheet: &SheetRef, id: u32) -> bool {
    let rows = mapper.glue.get(&id).map(Vec::as_slice).unwrap_or_default();
    !rows.iter().any(of_an_end) && held_ends(mapper, sheet, rows).is_empty()
}

/// The edge or vertex of the one-dimensional shape of `place`.
pub(super) fn cell(mapper: &mut Mapper<'_, '_>, place: Place<'_, '_>, label: text::Label) -> Result<Cells, Problem> {
    let glue: Vec<Connect> = mapper.glue.get(&place.shape.id).cloned().unwrap_or_default();
    let held = held_ends(mapper, &place.sheet, &glue);
    let (path, cut) = path_of(mapper, &place.sheet);
    let size = Size::new(mapper.n(&place.sheet, "Width"), mapper.n(&place.sheet, "Height"));
    if is_a_vertex(!glue.is_empty() || !held.is_empty(), &path, cut, size) {
        return Ok(Cells { cell: as_vertex(mapper, place, label, &path), place: None, label: None });
    }
    Ok(as_edge(mapper, place, label, (&path, cut), (&glue, &held)))
}

/// Whether a `Connect` row is of the begin.
fn of_begin(connect: &Connect) -> bool {
    connect.from_cell.as_deref().is_some_and(|c| c.starts_with("Begin"))
}

/// The cells of an end.
fn end_cells(begin: bool) -> (&'static str, &'static str) {
    if begin { ("BeginX", "BeginY") } else { ("EndX", "EndY") }
}

/// The ends of the one-dimensional shape of `sheet` that holds on a line, which no `Connect` row of `glue` says: whether each is the begin, and the line's `ID`.
fn held_ends(mapper: &Mapper<'_, '_>, sheet: &SheetRef, glue: &[Connect]) -> Vec<(bool, u32)> {
    [true, false]
        .into_iter()
        .filter(|begin| !glue.iter().any(|connect| of_begin(connect) == *begin))
        .filter_map(|begin| {
            let (x, y) = end_cells(begin);
            let (x, y) = (formula_at(mapper, sheet, &CellAddr::direct(x))?, formula_at(mapper, sheet, &CellAddr::direct(y))?);
            Some((begin, line_glue::held_on(&x, &y)?))
        })
        .collect()
}

/// The formula the cell at `addr` of `sheet` holds, its own or the one it inherits.
fn formula_at(mapper: &Mapper<'_, '_>, sheet: &SheetRef, addr: &CellAddr) -> Option<String> {
    mapper.reader.resolver().resolve(sheet, addr)?.formula.cell?.formula.text().map(str::to_owned)
}

/// Whether connection point `index` of `sheet` is the middle of the shape's own path, as the reader's row for a floating end on a connector is.
pub(super) fn is_middle(mapper: &Mapper<'_, '_>, sheet: &SheetRef, index: u32) -> bool {
    let at = |name: &str| formula_at(mapper, sheet, &CellAddr::in_row("Connection", None, RowKey::Ix(index), name));
    at("X").as_deref() == Some(MIDDLE_X) && at("Y").as_deref() == Some(MIDDLE_Y)
}

/// The keys of an end fixed at the shares `x` and `y` of its terminal's box, kept there and not moved to an outline.
fn fixed_keys(begin: bool, x: f64, y: f64) -> impl Iterator<Item = (&'static str, String)> {
    let keys: [&'static str; 5] =
        if begin { ["exitX", "exitY", "exitDx", "exitDy", "exitPerimeter"] } else { ["entryX", "entryY", "entryDx", "entryDy", "entryPerimeter"] };
    keys.into_iter().zip([share(x), share(y), "0".to_owned(), "0".to_owned(), "0".to_owned()])
}

/// The map from the shape's frame to page px (y down), and the box of its path there as the renderer draws it: the box a curve's vertex is.
fn path_box(mapper: &Mapper<'_, '_>, node: &Node, size: Size, path: &Path) -> (Affine, Rect) {
    let at = |p: (f64, f64)| {
        let q = mapper.px(node.to_page(mapper.reader, p), (0.0, 0.0));
        Point::new(q.0, q.1)
    };
    let (o, x, y) = (at((0.0, 0.0)), at((1.0, 0.0)), at((0.0, 1.0)));
    let to_px = Affine::new([x.x - o.x, x.y - o.y, y.x - o.x, y.y - o.y, o.x, o.y]);
    let mut bounds: Option<Rect> = None;
    for section in &path.sections {
        if let Ok(built) = build_paths(&section.rows, size) {
            if built.stroke.is_empty() {
                continue;
            }
            let here = (to_px * built.stroke).bounding_box();
            bounds = Some(bounds.map_or(here, |b| b.union(here)));
        }
    }
    let rect = bounds.filter(|r| r.x0.is_finite() && r.y0.is_finite() && r.x1.is_finite() && r.y1.is_finite());
    let rect = rect.unwrap_or_else(|| {
        let a = to_px * Point::ORIGIN;
        Rect::from_points(a, a)
    });
    (to_px, rect)
}

/// Whether a one-dimensional shape is written as a vertex of its path's box: glued at no end, all of its path read, and a curve or a polygon (Q-DRAWIO1DDOUBLE (a)).
fn is_a_vertex(glued: bool, path: &Path, cut: bool, size: Size) -> bool {
    !glued && !cut && (!path.straight || path.closes(size))
}

/// The box (page px) the cell of the shape `id` at `at` is, when that is not the shape's own frame: glue to its points is a share of it. A one-dimensional shape is a vertex of
/// its path's box, or an edge, whose box is the box of its points (a line of no height has a box of no height, or of no width when it is upright). The second says that it is an edge.
/// A one-dimensional group written as a group is its own frame, as any group is, and so is a line written as a box.
pub(super) fn written_box(mapper: &Mapper<'_, '_>, at: &ShapeRef, id: u32) -> Option<(Rect, bool)> {
    let node = Node::of(at.clone());
    let sheet = node.sheet();
    if !mapper.reader.is_one_d(&sheet) {
        return None;
    }
    let shape = mapper.reader.resolver().shape(at);
    if shape.is_some_and(|shape| is_boxed_line(mapper, &sheet, shape) || group_way(mapper, &node, shape) == Some(GroupWay::Group)) {
        return None;
    }
    let (path, cut) = path_of(mapper, &sheet);
    let glue = mapper.glue.get(&id).map(Vec::as_slice).unwrap_or_default();
    let size = Size::new(mapper.n(&sheet, "Width"), mapper.n(&sheet, "Height"));
    if is_a_vertex(!glue.is_empty() || !held_ends(mapper, &sheet, glue).is_empty(), &path, cut, size) {
        return Some((path_box(mapper, &node, size, &path).1, false));
    }
    let (points, _) = edge_points(mapper, &node, &sheet, &path, (0.0, 0.0));
    let mut points = points.into_iter().map(|p| Point::new(p.0, p.1));
    let first = points.next()?;
    Some((points.fold(Rect::from_points(first, first), |b, p| b.union_pt(p)), true))
}

/// A vertex of the box of the path on the page, its path a stencil.
fn as_vertex(mapper: &mut Mapper<'_, '_>, place: Place<'_, '_>, label: text::Label, path: &Path) -> Cell {
    let Place { node, id, parent, origin, shape, sheet } = place;
    let size = Size::new(mapper.n(&sheet, "Width"), mapper.n(&sheet, "Height"));
    let (to_px, rect) = path_box(mapper, node, size, path);
    let kind = Kind::Vertex { x: rect.x0 - origin.0, y: rect.y0 - origin.1, width: rect.width(), height: rect.height() };
    let (head, tail) = label.style.split_at(usize::from(label.html));
    let mut style: Vec<(&'static str, String)> = head.to_vec();
    let has_line = mapper.n(&sheet, "LinePattern") != 0.0;
    // A polygon is filled as a two-dimensional shape is, with the renderer's rounding of its corners; a curve is not filled.
    let closed = path.closes(size);
    let has_fill = closed && mapper.n(&sheet, "FillPattern") != 0.0;
    let rounding = if closed { mapper.n(&sheet, "Rounding").max(0.0) } else { 0.0 };
    let local = Affine::translate((-rect.x0, -rect.y0)) * to_px;
    let mut parts = Vec::new();
    let mut failed = false;
    for (section, steps) in path.sections.iter().zip(outline::walk_all(&path.sections, size)) {
        match steps {
            Some(steps) => parts.extend(outline::part(section, &outline::rounded(steps, rounding), size, local, has_fill, has_line)),
            None => failed = true,
        }
    }
    let value = (!failed)
        .then(|| outline::stencil(rect.width(), rect.height(), parts))
        .and_then(|stencil| diacraft_mxfile::write_stencil::stencil_value(&stencil).ok());
    match value {
        Some(value) => style.push(("shape", value)),
        None => {
            mapper.count("drawio_write_outline_as_box", shape);
            style.push(("rounded", "0".to_owned()));
        }
    }
    if let Some(points) = mapper.points_in(node, &sheet, shape, rect) {
        style.push(("points", points));
    }
    mapper.locks(&sheet, &mut style);
    if closed {
        mapper.fill(&sheet, shape, &path.sections, &mut style);
    } else {
        style.push(("fillColor", "none".to_owned()));
    }
    let mut effect = mapper.n(&sheet, "BeginArrow") != 0.0 || mapper.n(&sheet, "EndArrow") != 0.0;
    mapper.line(&sheet, false, &mut style, &mut effect);
    mapper.shadow_and_effects(&sheet, shape, &mut style, effect);
    if !tail.iter().any(|(key, _)| *key == "whiteSpace") {
        style.push(("whiteSpace", "wrap".to_owned()));
    }
    style.extend_from_slice(tail);
    Cell { id, parent, label: label.value, style, link: None, shape: kind }
}

/// The points of an edge in px less `origin`: its route's points, the first and last where the begin and end cells say, or the two ends alone; and whether the route was not all
/// written.
fn edge_points(mapper: &Mapper<'_, '_>, node: &Node, sheet: &SheetRef, path: &Path, origin: Pt) -> (Vec<Pt>, bool) {
    let reader = mapper.reader;
    let curved = mapper.n(sheet, "ConLineRouteExt") == 2.0;
    let (mut points, short) = route_points(mapper, node, sheet, path, curved, origin);
    // The ends are where the begin and the end cells say.
    let ends = [("BeginX", "BeginY"), ("EndX", "EndY")]
        .map(|(x, y)| mapper.px(node.parent_to_page(reader, (mapper.n(sheet, x), mapper.n(sheet, y))), origin));
    if points.len() < 2 {
        points = ends.to_vec();
    } else {
        if let Some(first) = points.first_mut() {
            *first = ends[0];
        }
        if let Some(last) = points.last_mut() {
            *last = ends[1];
        }
    }
    (points, short)
}

/// Whether the connector of `sheet` draws at right angles: its own `ShapeRouteStyle` or, where that is 0, the page's `RouteStyle` is neither straight (2)
/// nor centre to centre (16). `ConLineRouteExt` 1 says nothing of it: the Connectors menu writes 1 on a right-angle connector and on a straight one alike (and the draw.io reader on
/// both), and 2 is a curve, which the caller has taken out.
fn draws_right_angles(mapper: &Mapper<'_, '_>, node: &Node, sheet: &SheetRef) -> bool {
    // A shape of a master has no page of its own: the style the page's cell would give is the default, right angle.
    let page = match node.at().owner {
        Owner::Page(page) => page,
        Owner::Master(_) => 0,
    };
    !matches!(route_style(mapper.reader, page, sheet), RouteStyle::Straight | RouteStyle::CentreToCentre)
}

/// Whether a route has a bend: leaving out repeated points, a point of it is more than 1/100 px off the line through the point before it and the one after it, or the route turns back
/// on itself.
fn has_bends(points: &[Pt]) -> bool {
    let mut kept: Vec<Pt> = Vec::with_capacity(points.len());
    for &p in points {
        if kept.last().is_none_or(|q| (q.0 - p.0).abs() >= 0.01 || (q.1 - p.1).abs() >= 0.01) {
            kept.push(p);
        }
    }
    kept.windows(3).any(|w| {
        let (u, v) = ((w[1].0 - w[0].0, w[1].1 - w[0].1), (w[2].0 - w[1].0, w[2].1 - w[1].1));
        let (cross, dot, length) = (u.0 * v.1 - u.1 * v.0, u.0 * v.0 + u.1 * v.1, u.0.hypot(u.1));
        // `length` is not 0: a repeat was left out. A point off the line is `cross / length` px away from it.
        !(cross.abs() / length <= 0.01 && dot >= 0.0)
    })
}

/// The edge of a one-dimensional shape. `cut` says that some of its `Geometry` was past what is read. `glue` are its `Connect` rows, and `held` its ends that
/// holds on lines.
fn as_edge(
    mapper: &mut Mapper<'_, '_>,
    place: Place<'_, '_>,
    label: text::Label,
    (path, cut): (&Path, bool),
    (glue, held): (&[Connect], &[(bool, u32)]),
) -> Cells {
    let reader = mapper.reader;
    let Place { node, id, parent, origin, shape, sheet } = place;
    let curved = mapper.n(&sheet, "ConLineRouteExt") == 2.0;
    let (points, short) = edge_points(mapper, node, &sheet, path, origin);
    if cut || short {
        mapper.count("drawio_write_route_cut", shape);
    }
    let waypoints: Vec<Pt> = points.get(1..points.len().saturating_sub(1)).map(<[Pt]>::to_vec).unwrap_or_default();
    // A quarter turn of a connector's text is its heading, never draw.io's `horizontal`, which would turn the label again.
    let keys: Vec<(&'static str, String)> = label.style.into_iter().filter(|(key, _)| *key != "horizontal").collect();
    let (head, tail) = keys.split_at(usize::from(label.html));
    let mut style: Vec<(&'static str, String)> = head.to_vec();
    let right_angles = reader.is_routed(&sheet) && !curved && draws_right_angles(mapper, node, &sheet);
    style.push(("edgeStyle", if right_angles { "orthogonalEdgeStyle" } else { "none" }.to_owned()));
    if curved {
        style.push(("curved", "1".to_owned()));
    }
    let rounding = mapper.n(&sheet, "Rounding");
    if rounding > 0.0 {
        style.push(("rounded", "1".to_owned()));
        style.push(("arcSize", number(rounding * 2.0 * PX)));
    } else {
        style.push(("rounded", "0".to_owned()));
    }
    line_ends(mapper, &sheet, shape, &mut style);
    let (mut source, mut target) = (None, None);
    for connect in glue {
        let begin = of_begin(connect);
        let Some(to) = mapper.ids.get(&connect.to_sheet).cloned() else {
            mapper.count("drawio_write_glue_dropped", shape);
            continue;
        };
        let part = connect.to_part.unwrap_or(0);
        if let Some(index) = part.checked_sub(100) {
            // An end on the middle of a connector's own path floats on it: no point is written, and draw.io keeps it at the middle.
            if !mapper.floats_on(connect.to_sheet, index) {
                match mapper.point_share(connect.to_sheet, index) {
                    Some((x, y)) => style.extend(fixed_keys(begin, x, y)),
                    None => {
                        mapper.count("drawio_write_glue_dropped", shape);
                        continue;
                    }
                }
            }
        } else if part != 3 {
            // Glue to a guide, or to anything else of the shape that the file does not hold.
            mapper.count("drawio_write_glue_dropped", shape);
            continue;
        } else if right_angles && has_bends(&points) {
            // An end glued to the whole of a shape on a route DiaCraft keeps at right angles, and that has a bend, is saved at its place, kept there and not moved to an outline
            // So that draw.io and DiaCraft read it where DiaCraft drew it and not where a floating end would lie (it would slide along its side and add a
            // bend). A route with no bend is one level or upright leg between shapes whose centres are on its line: its ends reopen where they were, and float as they did.
            let (x, y) = end_cells(begin);
            let at = node.parent_to_page(reader, (mapper.n(&sheet, x), mapper.n(&sheet, y)));
            if let Some((x, y)) = mapper.share_in_frame(connect.to_sheet, at) {
                style.extend(fixed_keys(begin, x, y));
            }
        }
        if begin {
            source = Some(to);
        } else {
            target = Some(to);
        }
    }
    for &(begin, line) in held {
        // An end holds on a line is glue to the line, at the end's shares of the box of the line's points.
        let (x, y) = end_cells(begin);
        let at = mapper.px(node.parent_to_page(reader, (mapper.n(&sheet, x), mapper.n(&sheet, y))), (0.0, 0.0));
        let written = mapper.ids.get(&line).cloned().zip(mapper.share_in_box(line, at));
        let Some((to, (x, y))) = written else {
            mapper.count("drawio_write_glue_dropped", shape);
            continue;
        };
        style.extend(fixed_keys(begin, x, y));
        if begin {
            source = Some(to);
        } else {
            target = Some(to);
        }
    }
    mapper.locks(&sheet, &mut style);
    let mut effect = false;
    mapper.line(&sheet, false, &mut style, &mut effect);
    mapper.shadow_and_effects(&sheet, shape, &mut style, effect);
    style.extend_from_slice(tail);
    let place = (!label.value.is_empty()).then(|| label_place(mapper, node, &sheet, &points, origin)).flatten();
    // `edge_points` gives the two ends at the least.
    let (source_point, target_point) = (points.first().copied().unwrap_or_default(), points.last().copied().unwrap_or_default());
    let kind = Kind::Edge { source, target, source_point, target_point, points: waypoints };
    let turn = (!label.value.is_empty()).then(|| turn_of(mapper, node, &sheet)).flatten();
    let Some(rotation) = turn else {
        return Cells { cell: Cell { id, parent, label: label.value, style, link: None, shape: kind }, place, label: None };
    };
    let mut label_style: Vec<(&'static str, String)> = vec![("edgeLabel", String::new())];
    label_style.extend(keys);
    label_style.push(("rotation", number(rotation)));
    let at = place.unwrap_or_default();
    let text_cell = Cell {
        id: format!("{id}_label"),
        parent: id.clone(),
        label: label.value,
        style: label_style,
        link: None,
        shape: Kind::Label { x: at.x, y: at.y, offset: (at.dx, at.dy), size: (0.0, 0.0) },
    };
    let edge = Cell { id, parent, label: String::new(), style, link: None, shape: kind };
    Cells { cell: edge, place: None, label: Some((text_cell, label.placeholders)) }
}

/// draw.io's `rotation` for the text of the connector of `sheet`, degrees clockwise held to just over -180 up to 180, or `None` for a text that lies level on the page.
fn turn_of(mapper: &Mapper<'_, '_>, node: &Node, sheet: &SheetRef) -> Option<f64> {
    let reader = mapper.reader;
    let (dx, dy) = reading_direction(reader.resolver(), reader.worked(), sheet, node.flips(reader));
    let (from, to) = (node.to_page(reader, (0.0, 0.0)), node.to_page(reader, (dx, dy)));
    let heading = (to.1 - from.1).atan2(to.0 - from.0).to_degrees();
    let level = !heading.is_finite() || heading.abs() <= LEVEL;
    (!level).then(|| clockwise(heading))
}

/// draw.io's `rotation` for the heading `degrees` on the page, which the model takes counterclockwise with y up: clockwise, to a hundredth, held to just over -180 up to 180.
pub(super) fn clockwise(degrees: f64) -> f64 {
    let rotation = ((-degrees * 100.0).round() / 100.0).rem_euclid(360.0);
    if rotation > 180.0 { rotation - 360.0 } else { rotation }
}

/// The points of the path in px: a straight route's own vertices (a line jump's two sides one leg), a curve's control points; and whether some of them were not written, past
/// [`MAX_POINTS`] or past what the path may be built of.
fn route_points(mapper: &Mapper<'_, '_>, node: &Node, sheet: &SheetRef, path: &Path, curved: bool, origin: Pt) -> (Vec<Pt>, bool) {
    let reader = mapper.reader;
    let Some(section) = path.sections.first() else { return (Vec::new(), false) };
    let size = Size::new(mapper.n(sheet, "Width"), mapper.n(sheet, "Height"));
    let to = |p: (f64, f64)| mapper.px(node.to_page(reader, p), origin);
    let mut local: Vec<(f64, f64)> = Vec::new();
    let mut short = false;
    if curved {
        (local, short) = control_points(&section.rows, size);
    } else if path.straight && node.left_out.is_empty() && section.rows.iter().any(|r| matches!(r, GeomRow::ArcTo { .. })) {
        // A route with line jumps: the vertices the route passes through, without the jumps. The section is the shown one, as drawn.
        if let Some(parent_frame) = crate::draw::hand::route_of_section(reader, sheet, &reader.pose(sheet), section.ix) {
            return (parent_frame.into_iter().map(|p| mapper.px(node.parent_to_page(reader, p), origin)).collect(), false);
        }
    }
    if local.is_empty() {
        let bound = Bound { path_elements: MAX_POINTS * 2, ..Bound::default() };
        let built = diacraft_geom::build_paths_bounded(&section.rows, size, rules::FILL_RUN_JOIN, bound);
        // A curve's points are its rows' ends, whether or not its path could be built.
        short |= built.is_err() && path.straight;
        let stroke: BezPath = built.map(|b| b.stroke).unwrap_or_default();
        for el in stroke.elements() {
            match *el {
                PathEl::MoveTo(p) | PathEl::LineTo(p) | PathEl::QuadTo(_, p) | PathEl::CurveTo(_, _, p) => local.push((p.x, p.y)),
                PathEl::ClosePath => {}
            }
        }
        if !path.straight {
            // A curve's rows give its through points.
            local = section.rows.iter().filter_map(end_of_row).collect();
        }
    }
    short |= local.len() > MAX_POINTS;
    local.truncate(MAX_POINTS);
    (local.into_iter().map(to).collect(), short)
}

/// The point a row ends at, for the rows that have one.
fn end_of_row(row: &GeomRow) -> Option<(f64, f64)> {
    match *row {
        GeomRow::MoveTo { x, y }
        | GeomRow::LineTo { x, y }
        | GeomRow::ArcTo { x, y, .. }
        | GeomRow::EllipticalArcTo { x, y, .. }
        | GeomRow::PolylineTo { x, y, .. }
        | GeomRow::NurbsTo { x, y, .. }
        | GeomRow::SplineStart { x, y, .. }
        | GeomRow::SplineKnot { x, y, .. } => Some((x, y)),
        _ => None,
    }
}

/// The control points of a curved route: the first row's point, each `NURBSTo`'s constructor points and its end; at most [`MAX_POINTS`] of them, all rows together; and whether some
/// were left out.
fn control_points(rows: &[GeomRow], size: Size) -> (Vec<(f64, f64)>, bool) {
    let mut out = Vec::new();
    let mut left_out = false;
    for row in rows {
        let room = MAX_POINTS.saturating_sub(out.len());
        if room == 0 {
            left_out |= end_of_row(row).is_some();
            break;
        }
        match row {
            GeomRow::NurbsTo { x, y, nurbs: Some(nurbs), .. } => {
                left_out |= nurbs.points.len() >= room;
                for point in nurbs.points.iter().take(room) {
                    let px = if nurbs.x_is_share { point.x * size.width } else { point.x };
                    let py = if nurbs.y_is_share { point.y * size.height } else { point.y };
                    out.push((px, py));
                }
                if out.len() < MAX_POINTS {
                    out.push((*x, *y));
                }
            }
            other => out.extend(end_of_row(other)),
        }
    }
    (out, left_out)
}

/// The marks of the two ends, their sizes in px.
fn line_ends(mapper: &mut Mapper<'_, '_>, sheet: &SheetRef, shape: &diacraft_doc::Shape, style: &mut Vec<(&'static str, String)>) {
    let weight = mapper.n(sheet, "LineWeight");
    for (cell, size_cell, mark, fill, size_key) in
        [("BeginArrow", "BeginArrowSize", "startArrow", "startFill", "startSize"), ("EndArrow", "EndArrowSize", "endArrow", "endFill", "endSize")]
    {
        let end = mapper.n(sheet, cell);
        let (name, filled) = super::arrow(end);
        if !super::has_mark(end) {
            mapper.count("drawio_write_line_end_approximated", shape);
        }
        style.push((mark, name.to_owned()));
        if !filled {
            style.push((fill, "0".to_owned()));
        }
        if name != "none" {
            let class = if mapper.reader.is_set(sheet, &CellAddr::direct(size_cell)) { mapper.n(sheet, size_cell) } else { 2.0 };
            style.push((size_key, number(mark_size(class, weight))));
        }
    }
}

/// The px of `startSize` or `endSize` that is read back as the size class `class` on a line of `weight` inches (backwards).
pub(super) fn mark_size(class: f64, weight: f64) -> f64 {
    const BASES: [f64; 7] = [0.020, 0.025, 0.035, 0.045, 0.055, 0.125, 0.25];
    let class = if class.is_finite() { class.round().clamp(0.0, 6.0) as usize } else { 2 };
    let base = BASES.get(class).copied().unwrap_or(0.035);
    let weight = if weight.is_finite() { weight.max(0.0) } else { 0.01 };
    200.0 * base + 100.0 * weight
}

/// Where the centre of a connector's label is on its drawn path: the fraction of the path to its nearest point, and how far to the left of the way of travel it stands.
fn label_place(mapper: &Mapper<'_, '_>, node: &Node, sheet: &SheetRef, points: &[Pt], origin: Pt) -> Option<LabelPlace> {
    let reader = mapper.reader;
    let own = |name: &str, size: &str| {
        if reader.is_set(sheet, &CellAddr::direct(name)) { mapper.n(sheet, name) } else { mapper.n(sheet, size) * 0.5 }
    };
    let centre = mapper.px(node.to_page(reader, (own("TxtPinX", "Width"), own("TxtPinY", "Height"))), origin);
    let (f, d, offset) = nearest(points, centre)?;
    let (x, y) = (2.0 * f - 1.0, d);
    let place = LabelPlace { x, y, dx: offset.0, dy: offset.1 };
    let nothing = |v: f64| (v * 100.0).round() == 0.0;
    (!(nothing(place.x) && nothing(place.y) && nothing(place.dx) && nothing(place.dy))).then_some(place)
}

/// The nearest point of the polyline `points` to `at`: the fraction of its length to it (0 to 1), the signed distance of `at` from it, positive to the left of the way of travel
/// (the normal), and the offset left over where the path has no length. `None` for no point at all.
pub(super) fn nearest(points: &[Pt], at: Pt) -> Option<(f64, f64, Pt)> {
    let first = *points.first()?;
    let total: f64 = points.windows(2).filter_map(|w| Some((w.get(1)?.0 - w.first()?.0).hypot(w.get(1)?.1 - w.first()?.1))).sum();
    if !(total.is_finite() && total > 1e-9) {
        return Some((0.5, 0.0, (at.0 - first.0, at.1 - first.1)));
    }
    let mut best: Option<(f64, f64, f64)> = None;
    let mut before = 0.0;
    for pair in points.windows(2) {
        let (Some(a), Some(b)) = (pair.first(), pair.get(1)) else { continue };
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let length = dx.hypot(dy);
        if length.is_nan() || length <= 1e-9 {
            continue;
        }
        let t = (((at.0 - a.0) * dx + (at.1 - a.1) * dy) / (length * length)).clamp(0.0, 1.0);
        let q = (a.0 + dx * t, a.1 + dy * t);
        let away = (at.0 - q.0).hypot(at.1 - q.1);
        if best.is_none_or(|(gap, _, _)| away < gap) {
            // The normal to the left of travel, y down: (dy, -dx) / length.
            let side = ((at.0 - q.0) * dy - (at.1 - q.1) * dx) / length;
            best = Some((away, (before + length * t) / total, side));
        }
        before += length;
    }
    best.map(|(_, f, d)| (f.clamp(0.0, 1.0), d, (0.0, 0.0)))
}

#[cfg(kani)]
mod kani_proofs {
    //! Whether a section of a one-dimensional group is a polygon.
    use super::*;

    /// A step of four kinds: a move, a line, a close and a curve.
    fn step(kind: u8) -> Step {
        match kind {
            0 => Step::Move(Point::ORIGIN),
            1 => Step::Line(Point::ORIGIN),
            2 => Step::Close,
            _ => Step::Quad(Point::ORIGIN, Point::ORIGIN),
        }
    }

    /// Whether some close in `kinds` comes after two lines or more since the last move before it (or the start): the rule, read close by close.
    fn closes_after_two_lines(kinds: &[u8]) -> bool {
        (0..kinds.len()).any(|at| {
            kinds[at] == 2 && {
                let from = (0..at).rev().find(|&i| kinds[i] == 0).map_or(0, |i| i + 1);
                (from..at).filter(|&i| kinds[i] == 1).count() >= 2
            }
        })
    }

    macro_rules! polygon_harnesses {
        ($($name:ident: $n:literal),* $(,)?) => {
            $(
                /// `has_polygon` for **every** section of this many steps, each a move, a line, a close or a curve: true exactly when a close comes after two lines or more
                /// since the last move (a curve between them neither counts nor starts again), so never for a section with no close.
                #[kani::proof]
                #[kani::unwind(7)]
                fn $name() {
                    let kinds: [u8; $n] = kani::any();
                    let steps: [Step; $n] = kinds.map(step);
                    let got = has_polygon(&steps);
                    assert!(got == closes_after_two_lines(&kinds));
                    if !kinds.iter().any(|&k| k == 2) {
                        assert!(!got);
                    }
                    kani::cover!(got, "a polygon");
                    kani::cover!(!got & kinds.iter().any(|&k| k == 2), "a close that is no polygon");
                }
            )*
        };
    }

    polygon_harnesses! {
        a_section_of_four_steps_is_a_polygon_when_a_close_follows_two_lines_since_the_last_move: 4,
        a_section_of_five_steps_is_a_polygon_when_a_close_follows_two_lines_since_the_last_move: 5,
    }
}

#[cfg(test)]
mod tests {
    use diacraft_geom::{Nurbs, NurbsPoint};

    use super::*;

    /// The constructor points of many `NURBSTo` rows together are held to the points one connector gives.
    #[test]
    fn control_points_are_held_to_one_connectors_points() {
        let nurbs = Nurbs {
            last_knot: 1.0,
            degree: 3.0,
            x_is_share: false,
            y_is_share: false,
            points: vec![NurbsPoint { x: 1.0, y: 1.0, knot: 0.0, weight: 1.0 }; MAX_POINTS],
        };
        let row =
            GeomRow::NurbsTo { x: 2.0, y: 2.0, second_last_knot: 0.0, last_weight: 1.0, first_knot: 0.0, first_weight: 1.0, nurbs: Some(nurbs) };
        let rows = vec![GeomRow::MoveTo { x: 0.0, y: 0.0 }, row.clone(), row.clone(), row];
        let (out, left_out) = control_points(&rows, Size::new(1.0, 1.0));
        assert!(out.len() <= MAX_POINTS, "{} points", out.len());
        assert!(left_out, "the points past the cap are said");
        assert_eq!(out.first(), Some(&(0.0, 0.0)));
    }

    #[test]
    fn the_label_is_taken_to_the_nearest_point_with_its_side() {
        let path = [(100.0, 25.0), (200.0, 25.0), (200.0, 225.0), (300.0, 225.0)];
        // Half way along, 10 px to the left of travel (down), which is to the right on the page.
        let (f, d, _) = nearest(&path, (210.0, 125.0)).unwrap();
        assert!((f - 0.5).abs() < 1e-12 && (d - 10.0).abs() < 1e-12, "{f} {d}");
        // Along +x, above the path is to the left.
        let (f, d, _) = nearest(&[(0.0, 0.0), (200.0, 0.0)], (50.0, -10.0)).unwrap();
        assert!((f - 0.25).abs() < 1e-12 && (d - 10.0).abs() < 1e-12, "{f} {d}");
        // A point past the end holds the fraction within 0 to 1.
        assert_eq!(nearest(&path, (900.0, 225.0)).unwrap().0, 1.0);
        assert_eq!(nearest(&[], (0.0, 0.0)), None);
        let (f, d, offset) = nearest(&[(5.0, 5.0), (5.0, 5.0)], (8.0, 9.0)).unwrap();
        assert_eq!((f, d, offset), (0.5, 0.0, (3.0, 4.0)));
    }

    #[test]
    fn has_bends_tells_a_leg_from_a_route_that_turns() {
        assert!(!has_bends(&[]) && !has_bends(&[(0.0, 0.0)]) && !has_bends(&[(0.0, 0.0), (10.0, 0.0)]));
        // Repeats and points on the line are no bend.
        assert!(!has_bends(&[(0.0, 0.0), (0.0, 0.0), (5.0, 0.0), (10.0, 0.0), (10.004, 0.0)]));
        // An L, an L with a repeat at its corner, and a route that goes back on itself are bends.
        assert!(has_bends(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0)]));
        assert!(has_bends(&[(0.0, 0.0), (10.0, 0.0), (10.0, 0.0), (10.0, 10.0)]));
        assert!(has_bends(&[(0.0, 0.0), (10.0, 0.0), (4.0, 0.0)]));
        // A kink of more than 1/100 px is one.
        assert!(has_bends(&[(0.0, 0.0), (10.0, 0.0), (20.0, 0.5)]));
        // A point within 1/100 px of the one before it is a repeat.
        assert!(!has_bends(&[(0.0, 0.0), (10.0, 0.0), (10.009, 0.0), (20.0, 0.0)]));
    }

    #[test]
    fn a_mark_size_reads_back_as_its_class() {
        // The default: 6 px on a 1 px line is size 1.
        assert!((mark_size(1.0, 0.01) - 6.0).abs() < 1e-9);
        assert!((mark_size(2.0, 0.01) - 8.0).abs() < 1e-9);
        assert!((mark_size(f64::NAN, f64::NAN) - 8.0).abs() < 1e-9);
    }
}
