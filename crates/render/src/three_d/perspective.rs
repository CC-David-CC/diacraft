//! A turned solid seen in perspective (`RotationType` 2 with a `Perspective` above 0: `shape-effects.md`
//!). The looks are DiaCraft's own.
//!
//! The eye is on the view axis through the shape's pin, in front of it, at the distance from which the sphere about the pin that holds the shape's
//! frame and its depth fills the field of view: the sphere's radius over the sine of half the field. A point of the solid, `(u, v, z)` inches from the
//! pin with `z` toward the viewer, is turned about the pin and seen at its turned `x` and `y` times `eye / (eye - z)`. A straight edge stays straight
//! under this, so the solid's outline is flattened and each point projected; its faces are made by DiaCraft, with no help from `craft-effects`, which
//! projects about the middle of the solid's thickness. The front face is a plane, so it moves by a homography, which the shape's paint and text follow.
//!
//! Nothing is drawn nearer the eye than a tenth of its distance: a solid that comes so close is drawn flat, and said.
//!
//! A solid with a bevel (`build_bevelled`) is built by `craft-effects` as triangles, unturned, one part for each bevel as `build_straight` does, and
//! each corner is turned and projected here: the triangles turned away are left out, the rest painted from the farthest, and each part's ends last.

use craft_effects::{Extrude, FillRule, MeshPart, View, extrude_mesh};
use kurbo::{Affine, BezPath, PathEl, Point, Rect};

use super::{End, Face, MAX_REACH_POINTS, MAX_THICKNESS_POINTS, NEAR, POINTS, Placement, Role, Site, Solid, SolidLook, cross, dot, signed_area};
use crate::bevel::Light;
use crate::effects::Silhouette;

/// The most points of an outline a solid in perspective is made of.
const MAX_POINTS: usize = 60_000;

/// The most points a path is flattened to when the projection carries it.
const MAX_WARPED_POINTS: usize = 150_000;

/// The farthest an outline reaches from the page's origin, in paper inches.
const FAR: f64 = 1.0e5;

/// A count of the points that flattening `path` to `tolerance` makes, from the bend of each curve (what kurbo's subdivision comes to), made
/// before anything is flattened. `None` once it passes `limit`, or when a point is not a number: the work of the flattening is bounded by the
/// path, not by the callback that receives its points.
fn flat_points(path: &BezPath, tolerance: f64, limit: usize) -> Option<usize> {
    let mut total = 0usize;
    let mut last = Point::ZERO;
    for el in path.elements() {
        let (next, points) = match *el {
            PathEl::MoveTo(p) | PathEl::LineTo(p) => (p, 1.0),
            PathEl::QuadTo(c, p) => (p, 1.0 + (0.25 * (last.to_vec2() - c.to_vec2() * 2.0 + p.to_vec2()).hypot() / tolerance).sqrt()),
            PathEl::CurveTo(a, b, p) => {
                let bend = (last.to_vec2() - a.to_vec2() * 2.0 + b.to_vec2()).hypot().max((a.to_vec2() - b.to_vec2() * 2.0 + p.to_vec2()).hypot());
                (p, 1.0 + (0.75 * bend / tolerance).sqrt())
            }
            PathEl::ClosePath => (last, 1.0),
        };
        if !(points.is_finite() && next.x.is_finite() && next.y.is_finite()) {
            return None;
        }
        total = total.saturating_add(points.ceil() as usize);
        if total > limit {
            return None;
        }
        last = next;
    }
    Some(total)
}

/// The plane of the shape, as a map of the page: a point of the page is carried to where the face is seen. It works in inches from the pin.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Homography {
    pin: Point,
    /// Takes `(u, v, 1)` to `(x, y, w)`: the point is seen at `(x / w, y / w)` from the pin.
    m: [[f64; 3]; 3],
    /// The smallest `w` that is divided by: a point nearer the eye than this is held at it.
    smallest: f64,
}

impl Homography {
    /// Where the point `p` of the page is seen.
    pub(crate) fn apply(&self, p: Point) -> Point {
        let (u, v) = (p.x - self.pin.x, p.y - self.pin.y);
        let [a, b, c] = self.m;
        let w = (c[0] * u + c[1] * v + c[2]).max(self.smallest);
        Point::new(self.pin.x + (a[0] * u + a[1] * v + a[2]) / w, self.pin.y + (b[0] * u + b[1] * v + b[2]) / w)
    }

    /// The path `path` of the page, carried to where it is seen: flattened, and each point moved. `None` when the flattening would pass
    /// `MAX_WARPED_POINTS` points.
    pub(crate) fn warp(&self, path: &BezPath) -> Option<BezPath> {
        let bounds = path.control_box();
        if ![bounds.x0, bounds.y0, bounds.x1, bounds.y1].iter().all(|c| c.abs() <= FAR) {
            return None;
        }
        // The tolerance goes with the path's own size, and what it comes to is counted before anything is flattened.
        let tolerance = (bounds.width().hypot(bounds.height()) * 5.0e-4).max(1.0e-9);
        flat_points(path, tolerance, MAX_WARPED_POINTS)?;
        let mut out = BezPath::new();
        let mut points = 0usize;
        let mut over = false;
        kurbo::flatten(path.iter(), tolerance, |el| {
            if over {
                return;
            }
            points += 1;
            if points > MAX_WARPED_POINTS {
                over = true;
                return;
            }
            match el {
                PathEl::MoveTo(p) => out.move_to(self.apply(p)),
                PathEl::LineTo(p) => out.line_to(self.apply(p)),
                PathEl::ClosePath => out.close_path(),
                _ => {}
            }
        });
        (!over).then_some(out)
    }
}

/// The eye and the turn: what projects a point of the solid.
struct Camera {
    /// The eye's distance in front of the pin, in inches.
    eye: f64,
    turn: [[f64; 3]; 3],
}

impl Camera {
    /// The camera of a turn whose frame goes `reach` inches from the pin, in a field of view of twice `half` radians; `Err` when the solid cannot be
    /// seen from it.
    fn new(look: &SolidLook, half: f64, reach: f64) -> Result<Camera, String> {
        if !look.turn.iter().flatten().all(|v| v.is_finite()) {
            return Err("its turn is not one DiaCraft can build".to_owned());
        }
        // The deepest the solid goes from the plane it lies in, which the lift does not change: the field of view is the shape's own.
        let deepest = (look.front - look.lift).max(look.lift - look.back).max(0.0);
        let eye = reach.hypot(deepest) / half.sin();
        if !(eye.is_finite() && eye > 1.0e-9 && eye < 1.0e9) {
            return Err("its field of view is not one DiaCraft can build".to_owned());
        }
        let camera = Camera { eye, turn: look.turn };
        // Its front and back planes, out to the farthest the frame goes from the pin, are all in view.
        for z in [look.front, look.back] {
            if camera.highest(reach, z) >= (1.0 - NEAR) * eye {
                return Err("it comes too close to the eye".to_owned());
            }
        }
        Ok(camera)
    }

    /// The highest, toward the viewer, a point of the plane at height `z` within `reach` of the pin is after the turn.
    fn highest(&self, reach: f64, z: f64) -> f64 {
        reach * self.turn[2][0].hypot(self.turn[2][1]) + self.turn[2][2] * z
    }

    /// The point `(u, v, z)` turned about the pin: in view space, x right, y up, z toward the viewer.
    fn view(&self, u: f64, v: f64, z: f64) -> [f64; 3] {
        let t = &self.turn;
        [t[0][0] * u + t[0][1] * v + t[0][2] * z, t[1][0] * u + t[1][1] * v + t[1][2] * z, t[2][0] * u + t[2][1] * v + t[2][2] * z]
    }

    /// Where a point of view space is seen from the pin; `None` when it is too near the eye.
    fn seen(&self, p: [f64; 3]) -> Option<Point> {
        let gap = self.eye - p[2];
        if !(gap >= NEAR * self.eye && gap.is_finite()) {
            return None;
        }
        let scale = self.eye / gap;
        let seen = Point::new(p[0] * scale, p[1] * scale);
        (seen.x.is_finite() && seen.y.is_finite()).then_some(seen)
    }

    /// The map of the plane at height `z` about `pin`.
    fn homography(&self, pin: Point, z: f64) -> Homography {
        let (e, t) = (self.eye, &self.turn);
        Homography {
            pin,
            m: [[e * t[0][0], e * t[0][1], e * t[0][2] * z], [e * t[1][0], e * t[1][1], e * t[1][2] * z], [-t[2][0], -t[2][1], e - t[2][2] * z]],
            smallest: 0.5 * NEAR * e,
        }
    }

    /// Where the front face goes: the homography, and the straight map that fits it best at the middle of the frame.
    fn placement(&self, look: &SolidLook, site: &Site) -> Result<Placement, String> {
        let warp = self.homography(site.pin, look.front);
        let at = site.centre;
        let step = (site.reach * 1.0e-3).max(1.0e-6);
        // The slopes of the map at the middle, by a step either side.
        let slope = |dx: f64, dy: f64| {
            let (a, b) = (warp.apply(Point::new(at.x + dx, at.y + dy)), warp.apply(Point::new(at.x - dx, at.y - dy)));
            ((a.x - b.x) / (2.0 * step), (a.y - b.y) / (2.0 * step))
        };
        let (ax, ay) = slope(step, 0.0);
        let (cx, cy) = slope(0.0, step);
        let middle = warp.apply(at);
        let affine = Affine::new([ax, ay, cx, cy, middle.x - ax * at.x - cx * at.y, middle.y - ay * at.x - cy * at.y]);
        if !affine.as_coeffs().iter().all(|c| c.is_finite()) {
            return Err("its field of view is not one DiaCraft can build".to_owned());
        }
        let thick = look.front - look.back > 0.0;
        // The front face is seen when the eye is on its outer side.
        let faces_us = self.eye * self.turn[2][2] - look.front > 1.0e-9 * self.eye;
        let shown = affine.determinant().abs() > 1.0e-6 && (!thick || faces_us);
        Ok(Placement { affine, warp: Some(warp), shown })
    }
}

/// Where the front face of the solid of `look`, seen with half a field of view of `half` radians, goes.
pub(super) fn place(look: &SolidLook, half: f64, site: &Site) -> Result<Placement, String> {
    Camera::new(look, half, site.reach)?.placement(look, site)
}

/// The pairs of neighbours round a ring, the last with the first.
fn pairs<T>(ring: &[T]) -> impl Iterator<Item = (&T, &T)> {
    ring.iter().zip(ring.iter().cycle().skip(1))
}

/// A closed polygon, added to `path`.
fn push_polygon(path: &mut BezPath, points: &[Point]) {
    let mut each = points.iter();
    if let Some(first) = each.next() {
        path.move_to(*first);
        for p in each {
            path.line_to(*p);
        }
        path.close_path();
    }
}

/// The rings of the outline `path`, flattened to `tolerance`, in inches from `pin`, the material to the left of each: the outer rings turn one way
/// and the holes the other, as the outline's fill rule has them. Each ring has at least three points.
fn rings_of(path: &BezPath, pin: Point, tolerance: f64) -> Result<Vec<Vec<Point>>, String> {
    let mut rings: Vec<Vec<Point>> = Vec::new();
    let mut points = 0usize;
    let mut over = false;
    kurbo::flatten(path.iter(), tolerance, |el| {
        if over {
            return;
        }
        points += 1;
        if points > MAX_POINTS {
            over = true;
            return;
        }
        match el {
            PathEl::MoveTo(p) => rings.push(vec![Point::new(p.x - pin.x, p.y - pin.y)]),
            PathEl::LineTo(p) => {
                if let Some(ring) = rings.last_mut() {
                    ring.push(Point::new(p.x - pin.x, p.y - pin.y));
                }
            }
            _ => {}
        }
    });
    if over {
        return Err(format!("its outline has more than {MAX_POINTS} points"));
    }
    for ring in &mut rings {
        ring.dedup_by(|a, b| (a.x - b.x).abs() + (a.y - b.y).abs() < 1.0e-12);
        if let (Some(first), Some(last)) = (ring.first().copied(), ring.last().copied())
            && ring.len() > 1
            && (first.x - last.x).abs() + (first.y - last.y).abs() < 1.0e-12
        {
            ring.pop();
        }
    }
    rings.retain(|ring| ring.len() >= 3);
    let total: f64 = rings.iter().map(|ring| signed_area(ring)).sum();
    if !(total.abs() > 1.0e-12 && total.is_finite()) {
        return Err("its outline has no area".to_owned());
    }
    if total < 0.0 {
        rings.iter_mut().for_each(|ring| ring.reverse());
    }
    Ok(rings)
}

/// The rings as one path, the outer ones turning the positive way so that together they fill what they cover by the winding rule.
fn cap_of(rings: &[Vec<Point>]) -> BezPath {
    let total: f64 = rings.iter().map(|ring| signed_area(ring)).sum();
    let mut path = BezPath::new();
    for ring in rings {
        if total < 0.0 {
            let reversed: Vec<Point> = ring.iter().rev().copied().collect();
            push_polygon(&mut path, &reversed);
        } else {
            push_polygon(&mut path, ring);
        }
    }
    path
}

/// The solid of `look`, which is seen in perspective with half a field of view of `half` radians, made of the outline `silhouette` (paper inches,
/// filled by the winding rule). `place` is where its front face goes.
pub(super) fn build(look: &SolidLook, half: f64, silhouette: &BezPath, site: &Site, place: &Placement) -> Result<Solid, String> {
    let too_close = || "it comes too close to the eye".to_owned();
    let camera = Camera::new(look, half, site.reach)?;
    let bounds = silhouette.control_box();
    if !(silhouette.is_finite() && [bounds.x0, bounds.y0, bounds.x1, bounds.y1].iter().all(|c| c.abs() <= FAR)) {
        return Err("its outline reaches too far".to_owned());
    }
    // The tolerance goes with the outline's own size, and the points it comes to are counted before anything is flattened.
    let tolerance = (bounds.width().hypot(bounds.height()) * 2.0e-4).max(1.0e-9);
    if flat_points(silhouette, tolerance, MAX_POINTS).is_none() {
        return Err(format!("its outline has more than {MAX_POINTS} points"));
    }
    let rings = rings_of(silhouette, site.pin, tolerance)?;
    let thick = look.front - look.back > 0.0;
    // Each ring on the front face and on the back, as it is seen from the pin.
    let mut near: Vec<Vec<Point>> = Vec::new();
    let mut far: Vec<Vec<Point>> = Vec::new();
    for ring in &rings {
        let project = |z: f64| -> Option<Vec<Point>> {
            ring.iter().map(|p| camera.seen(camera.view(p.x, p.y, z)).map(|s| Point::new(site.pin.x + s.x, site.pin.y + s.y))).collect()
        };
        near.push(project(look.front).ok_or_else(too_close)?);
        if thick {
            far.push(project(look.back).ok_or_else(too_close)?);
        }
    }
    // The walls that are seen, each with how near it is and the light on it.
    let mut walls: Vec<(f64, Light, [Point; 4])> = Vec::new();
    let mut back = None;
    if thick {
        // A wall is seen when the eye is on its outer side: to the right of its edge, the material being to the left.
        let middle = (look.front + look.back) / 2.0;
        for ((ring, near), far) in rings.iter().zip(&near).zip(&far) {
            for (((a, b), (near_a, near_b)), (far_a, far_b)) in pairs(ring).zip(pairs(near)).zip(pairs(far)) {
                let outward = camera.view(b.y - a.y, -(b.x - a.x), 0.0);
                let at = camera.view((a.x + b.x) / 2.0, (a.y + b.y) / 2.0, middle);
                let facing = outward[0] * -at[0] + outward[1] * -at[1] + outward[2] * (camera.eye - at[2]);
                if !(facing > 0.0 && facing.is_finite()) {
                    continue;
                }
                let mut quad = [*near_a, *near_b, *far_b, *far_a];
                let area = signed_area(&quad);
                if !(area.abs() > 1.0e-12 && area.is_finite()) {
                    continue;
                }
                if area < 0.0 {
                    quad.reverse();
                }
                walls.push((at[2], light_on(look, outward, 0.0), quad));
            }
        }
        // The back face is seen when the eye is on its outer side, the other side of the shape's plane from the front's.
        if look.back - camera.eye * camera.turn[2][2] > 1.0e-9 * camera.eye {
            back = Some((cap_of(&far), light_on(look, camera.view(0.0, 0.0, -1.0), 1.0)));
        }
    }
    // The farthest first: a wall can hide another of a shape that is not convex. The back is the nearest end, and goes after them.
    walls.sort_by(|a, b| a.0.total_cmp(&b.0));
    let front = cap_of(&near);
    let mut outline = BezPath::new();
    let mut faces = Vec::new();
    for (_, light, quad) in walls {
        let mut path = BezPath::new();
        push_polygon(&mut path, &quad);
        outline.extend(path.elements().iter().copied());
        faces.push(Face { path, role: Role::Wall(light) });
    }
    if let Some((path, light)) = back {
        outline.extend(path.elements().iter().copied());
        faces.push(Face { path, role: Role::Back(light) });
    }
    if place.shown {
        outline.extend(front.elements().iter().copied());
        // A plane with no depth seen from behind is lit on the side that is seen.
        let mut normal = camera.view(0.0, 0.0, 1.0);
        if normal[2] < 0.0 {
            normal = normal.map(|v| -v);
        }
        faces.push(Face { path: front, role: Role::Cap(look.lit_face.then(|| light_on(look, normal, 1.0))) });
    }
    Ok(Solid {
        faces,
        outline,
        front: place.affine,
        warp: place.warp.clone(),
        foot: place.affine,
        foot_warp: place.warp.clone(),
        color: look.color,
        flat: Silhouette::default(),
        top_bevel: false,
        shading: look.shading,
        contour: None,
        contour_look: look.contour,
    })
}

/// The light on a face whose normal in the camera's view, y up, is `normal`, of any length; `along` is how much of it lies along the solid's depth.
fn light_on(look: &SolidLook, normal: [f64; 3], along: f64) -> Light {
    let size = dot(normal, normal).sqrt();
    // The light is in axes with y down. A normal of no length is no face, and is lit as one that is struck by nothing.
    let unit = if size > 0.0 { [normal[0] / size, -normal[1] / size, normal[2] / size] } else { [0.0, 0.0, -1.0] };
    look.shading.light(unit, along)
}

/// One triangle of a bevelled solid in perspective, as it is seen: its corners from the pin, its depth toward the viewer and what it is.
struct Seen {
    corners: [Point; 3],
    depth: f64,
    role: Role,
}

/// The solid of `look`, which has a bevel and is seen in perspective with half a field of view of `half` radians, made of the outline `silhouette`
/// (paper inches, filled by the winding rule). `place` is where its front face goes.
pub(super) fn build_bevelled(look: &SolidLook, half: f64, silhouette: &BezPath, site: &Site, place: &Placement) -> Result<Solid, String> {
    let camera = Camera::new(look, half, site.reach)?;
    let pin = site.pin;
    // In points about the pin, y down: what `craft-effects` builds in.
    let to_points = Affine::new([POINTS, 0.0, 0.0, -POINTS, -POINTS * pin.x, POINTS * pin.y]);
    let path = to_points * silhouette.clone();
    let bounds = path.control_box();
    let extent = [bounds.x0, bounds.y0, bounds.x1, bounds.y1].into_iter().map(f64::abs).fold(1.0, f64::max);
    if !(path.is_finite() && extent <= MAX_REACH_POINTS) {
        return Err("its outline reaches too far".to_owned());
    }
    let mirrored = Affine::scale_non_uniform(-1.0, 1.0) * path.clone();
    let about = Rect::new(-extent, -extent, extent, extent);
    let unturned = View { rotation_x: 0.0, rotation_y: 0.0, rotation_z: 0.0, perspective: 0.0, shade: false, ..View::default() };
    let mut parts = look.parts();
    // The part nearer the viewer is drawn last.
    if look.turn[2][2] > 0.0 {
        parts.reverse();
    }
    let mut faces = Vec::new();
    let mut outline = BezPath::new();
    for part in &parts {
        let thickness = ((part.from - part.to) * POINTS).clamp(0.0, MAX_THICKNESS_POINTS);
        let options = Extrude { depth: thickness, bevel: part.bevel, ..Extrude::default() };
        let mesh = extrude_mesh(if part.flipped { &mirrored } else { &path }, FillRule::NonZero, about, options, unturned)?;
        let middle = (part.from + part.to) / 2.0;
        // A part built upside down is turned back: half a turn about the vertical axis.
        let sign = if part.flipped { -1.0 } else { 1.0 };
        // The mesh is in points, x right, y up and z toward the viewer, about the middle of the part: in inches from the pin, on the part's place.
        let placed = |p: [f64; 3]| [sign * p[0] / POINTS, p[1] / POINTS, middle + sign * p[2] / POINTS];
        let mut seen: Vec<Seen> = Vec::new();
        let mut ends: Vec<(Role, BezPath)> = Vec::new();
        for (triangle, kind) in mesh.triangles.iter().zip(&mesh.parts) {
            let corners = triangle.map(|i| mesh.positions.get(i as usize).copied().map(placed));
            let [Some(a), Some(b), Some(c)] = corners else { continue };
            let Some(one) = triangle_of(&camera, look, part, (a, b, c), *kind)? else { continue };
            match one.role {
                Role::Cap(_) | Role::Back(_) => {
                    let at = |p: Point| Point::new(pin.x + p.x, pin.y + p.y);
                    let mut poly = BezPath::new();
                    push_polygon(&mut poly, &one.corners.map(at));
                    match ends.iter_mut().find(|(role, _)| std::mem::discriminant(role) == std::mem::discriminant(&one.role)) {
                        Some((_, path)) => path.extend(poly.elements().iter().copied()),
                        None => ends.push((one.role, poly)),
                    }
                }
                _ => seen.push(one),
            }
        }
        seen.sort_by(|x, y| x.depth.total_cmp(&y.depth));
        for Seen { corners, role, .. } in seen {
            let mut poly = BezPath::new();
            push_polygon(&mut poly, &corners.map(|p| Point::new(pin.x + p.x, pin.y + p.y)));
            outline.extend(poly.elements().iter().copied());
            faces.push(Face { path: poly, role });
        }
        for (role, path) in ends {
            outline.extend(path.elements().iter().copied());
            faces.push(Face { path, role });
        }
    }
    Ok(Solid {
        faces,
        outline,
        front: place.affine,
        warp: place.warp.clone(),
        foot: place.affine,
        foot_warp: Some(camera.homography(pin, look.lift)),
        color: look.color,
        flat: Silhouette::default(),
        top_bevel: look.top.is_some(),
        shading: look.shading,
        contour: None,
        contour_look: look.contour,
    })
}

/// The triangle `(a, b, c)` (inches from the pin) of a part of kind `kind`, as it is seen from `camera`: `None` when it is turned away or is where
/// another part joins, `Err` when it comes too near the eye. Its corners turn positively on paper.
fn triangle_of(
    camera: &Camera,
    look: &SolidLook,
    part: &super::Part,
    (a, b, c): ([f64; 3], [f64; 3], [f64; 3]),
    kind: MeshPart,
) -> Result<Option<Seen>, String> {
    let sub = |p: [f64; 3], q: [f64; 3]| [p[0] - q[0], p[1] - q[1], p[2] - q[2]];
    let normal = cross(sub(b, a), sub(c, a));
    let size = dot(normal, normal).sqrt();
    if !(size > 1.0e-18 && size.is_finite()) {
        return Ok(None);
    }
    let mut normal = normal.map(|v| v / size);
    let sign = if part.flipped { -1.0 } else { 1.0 };
    let of = match kind {
        MeshPart::Front | MeshPart::Back => {
            // A part built upside down has its crate's front at its far end.
            let near = (kind == MeshPart::Front) != part.flipped;
            match if near { part.near } else { part.far } {
                End::Joined => return Ok(None),
                End::Cap => Of::Cap,
                End::Back => Of::Back,
            }
        }
        MeshPart::FrontBevel | MeshPart::BackBevel => {
            // A bevel's faces rise toward the part's own front: `craft-effects` turns the normal of a steep descent the other way.
            if sign * normal[2] < 0.0 {
                normal = normal.map(|v| -v);
            }
            Of::Band
        }
        _ => Of::Wall,
    };
    let middle = [(a[0] + b[0] + c[0]) / 3.0, (a[1] + b[1] + c[1]) / 3.0, (a[2] + b[2] + c[2]) / 3.0];
    let at = camera.view(middle[0], middle[1], middle[2]);
    let turned = camera.view(normal[0], normal[1], normal[2]);
    // Seen when the eye is on its outer side.
    let facing = turned[0] * -at[0] + turned[1] * -at[1] + turned[2] * (camera.eye - at[2]);
    if !(facing > 0.0 && facing.is_finite()) {
        return Ok(None);
    }
    let too_close = || "it comes too close to the eye".to_owned();
    let seen = |p: [f64; 3]| camera.seen(camera.view(p[0], p[1], p[2])).ok_or_else(too_close);
    let mut corners = [seen(a)?, seen(b)?, seen(c)?];
    if signed_area(&corners) < 0.0 {
        corners.swap(1, 2);
    }
    let role = match of {
        Of::Cap => Role::Cap(look.lit_face.then(|| light_on(look, turned, 1.0))),
        Of::Back => Role::Back(light_on(look, turned, 1.0)),
        Of::Wall => Role::Wall(light_on(look, turned, 0.0)),
        Of::Band => Role::Band(light_on(look, turned, normal[2])),
    };
    Ok(Some(Seen { corners, depth: at[2], role }))
}

/// What a triangle of a bevelled solid is, before it is lit.
#[derive(Clone, Copy)]
enum Of {
    Cap,
    Back,
    Wall,
    Band,
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use diacraft_color::Rgba;

    use super::*;
    use crate::bevel::Shading;
    use crate::three_d::{rotation, view_of};

    fn look(turn: [[f64; 3]; 3], (front, back, lift): (f64, f64, f64)) -> SolidLook {
        SolidLook {
            m: view_of(&turn, None),
            turn,
            shear: (0.0, 0.0),
            front,
            back,
            lift,
            color: Rgba::WHITE,
            eye: Some(0.5),
            keep_text_flat: false,
            top: None,
            bottom: None,
            shading: Shading::stand_in(),
            lit_face: false,
            contour: None,
            turned: true,
        }
    }

    #[test]
    fn the_homography_of_the_front_plane_is_the_projection_of_its_points() {
        let look = look(rotation(0.4, -0.3, 0.2), (0.1, -0.2, 0.0));
        let camera = Camera::new(&look, 0.5, 1.2).unwrap();
        let pin = Point::new(2.0, 3.0);
        let homography = camera.homography(pin, look.front);
        for (u, v) in [(0.0, 0.0), (0.7, -0.4), (-0.9, 0.8), (1.1, 1.1)] {
            let by_point = camera.seen(camera.view(u, v, look.front)).unwrap();
            let got = homography.apply(Point::new(pin.x + u, pin.y + v));
            assert!((got.x - (pin.x + by_point.x)).abs() < 1.0e-9 && (got.y - (pin.y + by_point.y)).abs() < 1.0e-9, "{u} {v}: {got:?} {by_point:?}");
        }
    }

    #[test]
    fn a_solid_that_comes_near_the_eye_cannot_be_seen_and_one_far_from_it_can() {
        let lifted = look(rotation(0.0, 0.0, 0.0), (100.0, 99.8, 100.0));
        assert!(Camera::new(&lifted, 0.5, 1.0).is_err(), "a lift of 100 inches toward the viewer");
        let fine = look(rotation(0.4, 0.2, 0.0), (0.2, -0.2, 0.0));
        assert!(Camera::new(&fine, 0.5, 1.0).is_ok());
        let mut hostile = look(rotation(0.4, 0.2, 0.0), (0.2, -0.2, 0.0));
        hostile.turn[1][1] = f64::NAN;
        assert!(Camera::new(&hostile, 0.5, 1.0).is_err(), "a turn that is not a number");
        let nothing = look(rotation(0.4, 0.2, 0.0), (0.0, 0.0, 0.0));
        assert!(Camera::new(&nothing, 0.5, 0.0).is_err(), "a frame with no size has no eye");
    }

    #[test]
    fn a_warped_path_has_its_points_where_the_plane_puts_them() {
        let look = look(rotation(0.5, 0.0, 0.0), (0.0, 0.0, 0.0));
        let camera = Camera::new(&look, 0.4, 1.0).unwrap();
        let pin = Point::new(0.0, 0.0);
        let homography = camera.homography(pin, 0.0);
        let mut square = BezPath::new();
        push_polygon(&mut square, &[Point::new(-0.5, -0.5), Point::new(0.5, -0.5), Point::new(0.5, 0.5), Point::new(-0.5, 0.5)]);
        let warped = homography.warp(&square).unwrap();
        let at = |u: f64, v: f64| homography.apply(Point::new(u, v));
        let corners = [at(-0.5, -0.5), at(0.5, -0.5), at(0.5, 0.5), at(-0.5, 0.5)];
        let mut found = Vec::new();
        for el in warped.elements() {
            if let PathEl::MoveTo(p) | PathEl::LineTo(p) = el {
                found.push(*p);
            }
        }
        for corner in corners {
            assert!(found.iter().any(|p| p.distance(corner) < 1.0e-9), "{corner:?} in {found:?}");
        }
    }
}
