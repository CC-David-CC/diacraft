//! The solid of a 3-D turn (`shape-effects.md`).
//!
//! The shape's silhouette is the front face. `BevelDepthSize` extrudes it backward, and until the bevel profiles are drawn the heights of
//! an active top and bottom bevel count in that depth with flat edges. The solid is turned by `RotationXAngle` about the vertical axis,
//! then `RotationYAngle` about the horizontal and `RotationZAngle` about the view axis, about the shape's pin, and seen in a parallel view
//! (`RotationType` 1) or an oblique one (3 to 6: the depth sheared toward the top left, top right, bottom left or bottom right corner at 45
//! degrees and half length). The sense of each angle is DiaCraft's own reading of "counterclockwise": a right-handed turn with x right, y up
//! and z toward the viewer.
//!
//! `craft-effects` builds the solid, leaves out the faces turned away and orders the rest back to front. It turns about three axes in an
//! order of its own and projects straight along the view, so DiaCraft composes the turn the specification gives, with the oblique shear
//! after it, into a pure turn followed by a map of the picture plane: every straight projection is one such pair, and it is exact.
//!
//! A turned shape keeps its 2-D frame for selection, handles, snapping and glue, which are worked from the cells.
//!
//! `RotationType` 2 with a `Perspective` above 0 is seen in perspective (`perspective.rs`): the eye on the view axis through the pin, the solid's
//! outline flattened and each point projected, its front face moved by a homography. `DistanceFromGround` lifts the solid off the ground plane that
//! the pin is on, before it is turned about the pin. Text goes with the front face, or, with `KeepTextFlat`, stays unturned at the place its block's
//! middle is seen.
//!
//! A **bevel** (`bevel.rs`) slopes the front face's edge up to a smaller flat face standing the bevel's height above the shape's plane, and the bottom
//! bevel slopes the back face's edge in; the heights count in the depth. A bevel is drawn as a solid whether or not the shape is turned (`RotationType`
//! 0 is a parallel view with no turn). `craft-effects` gives one bevel to a solid, so a solid with two is built as two stacked ones, the bottom one
//! built upside down. Seen in perspective, a bevelled solid is built by `craft-effects` as triangles, unturned, which `perspective.rs` turns and projects.
//!
//! Every face is **lit** by where it faces (`bevel.rs`): the walls and the back in the depth colour, a bevel's faces in the shape's colour, and the
//! front face in its own paint where a top bevel is drawn or the shape is turned. Seen face on with no top bevel, the front face is the flat shape's,
//! as it is with no solid at all.

use std::borrow::Cow;
use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_3, TAU};

use craft_effects::{Bevel, BevelShape, Extrude, Facet, FillRule, PlanarFace, View, extrude};
use diacraft_color::Rgba;
use diacraft_doc::{ShapeType, SheetRef};
use kurbo::{Affine, BezPath, Join, Point, Rect, Stroke};

use crate::bevel::{self, Light, Shading};
use crate::effects::{Mirrored, Silhouette, Wanted};
use crate::frame::{Frame, ShapeCtx};
use crate::geometry::ShapeGeometry;
use crate::limits::{MAX_SILHOUETTE_ELEMENTS, WORK_PER_SILHOUETTE_ELEMENT};
use crate::read::Cx;
use crate::skips::SkipKind;
use crate::style::{FillLook, GlowLook, LineLook, ReflectionLook, ShadowLook};
use crate::target::{Paint, Refused, Target};
use crate::text::TextBlock;

mod perspective;

pub(crate) use perspective::Homography;

/// The points of an inch: the solid is built in points.
const POINTS: f64 = 72.0;

/// The deepest extrusion and the highest bevel read, 1584 points in inches (the range of `BevelDepthSize`).
const MAX_LENGTH: f64 = 1584.0 / 72.0;

/// The thickest solid `craft-effects` builds, in points.
const MAX_THICKNESS_POINTS: f64 = 2000.0;

/// The farthest a solid's coordinates reach from its pin, in points: well inside what `craft-effects` takes.
const MAX_REACH_POINTS: f64 = 1.0e7;

/// Closer than this to no turn at all, a turn is none.
const NO_TURN: f64 = 1.0e-9;

/// A margin in pixels past which nothing of an outline is left off the view: a part far off it can turn into it.
const EVERYWHERE: f64 = 1.0e12;

/// The most a shape is lifted off or sunk below the ground plane, in paper inches (`DistanceFromGround`: plus or minus 4000 points).
const MAX_LIFT: f64 = 4000.0 / 72.0;

/// The widest field of view that is drawn, in radians: 120 degrees. A wider one is drawn as this, and said.
const MAX_FIELD: f64 = 2.0 * FRAC_PI_3;

/// A field of view narrower than this, in radians, is no perspective at all.
const MIN_FIELD: f64 = 1.0e-4;

/// Nearer the eye than this share of the eye's distance, nothing of a solid is drawn.
const NEAR: f64 = 0.1;

/// A facet whose normal has no more than this along the solid's depth is a wall, whatever its profile: a bevel's upright piece is one.
const UPRIGHT: f64 = 1.0e-6;

/// A face turned away from the viewer by more than this (the cosine of the angle to the view) is hidden, and not drawn, as `craft-effects` leaves it out of a closed solid.
const HIDDEN: f64 = 0.02;

/// What the cells of a turn or a bevel draw.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SolidLook {
    /// The turn, then the view: a point (x, y, z) of the solid (paper inches, from the pin, y up and z toward the viewer) is seen at
    /// `m * (x, y, z)` in a parallel or oblique view.
    m: [[f64; 3]; 2],
    /// The turn alone, and how far an oblique view moves a point across and up for each inch it stands toward the viewer (0 and 0 in a parallel
    /// view).
    turn: [[f64; 3]; 3],
    shear: (f64, f64),
    /// The heights of the front and back faces above the ground plane that the pin is on, in paper inches, the lift (`DistanceFromGround`)
    /// included: `front` is at least `back`.
    front: f64,
    back: f64,
    /// The lift, which is in `front` and `back`.
    lift: f64,
    /// The colour of the walls and the back (`BevelDepthColor`).
    pub color: Rgba,
    /// Half the field of view, in radians, of a view in perspective; `None` for a parallel or oblique one.
    eye: Option<f64>,
    /// `KeepTextFlat`: the text is not turned.
    pub keep_text_flat: bool,
    /// The bevels to draw on the front and the back face.
    top: Option<Bevel>,
    bottom: Option<Bevel>,
    /// How the faces are lit.
    shading: Shading,
    /// Whether the front face is lit: where a top bevel is drawn or the shape is turned. Seen face on with neither, it is the flat shape's.
    lit_face: bool,
    /// The colour and size, in paper inches, of the band round the outline (`BevelContourColor`, `BevelContourSize`).
    contour: Option<(Rgba, f64)>,
    /// A 3-D turn, as against a bevel on a shape with none.
    pub turned: bool,
}

/// A turn read from a shape's cells.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Turn {
    /// The solid to draw; `None` for a shape drawn flat.
    pub solid: Option<SolidLook>,
    /// What of the turn is not drawn as its cells say, in words (`rotation-3d`).
    pub left_out: Option<&'static str>,
    /// What of a bevel or a contour is not drawn as its cells say, in words (`bevel`).
    pub bevel_left_out: Option<&'static str>,
}

/// A number that is not one is 0.
fn finite_or_zero(v: f64) -> f64 {
    if v.is_finite() { v } else { 0.0 }
}

/// The kind of view a `RotationType` stands for: 1 to 6 as they are, and -1 for a value that is no kind of view.
fn kind_of(kind: f64) -> i8 {
    if kind.fract() == 0.0 && kind.abs() <= 6.0 { kind as i8 } else { -1 }
}

/// The field of view of a view of kind `kind`, in radians, 0 for one that is not in perspective, and whether the cell asked for more than is
/// drawn. `Perspective` takes effect only with `RotationType` 2.
fn field_of_view(cx: &Cx<'_, '_>, at: &SheetRef, kind: i8) -> (f64, bool) {
    if kind != 2 {
        return (0.0, false);
    }
    let asked = cx.num(at, "Perspective");
    if !asked.is_finite() || asked < MIN_FIELD {
        return (0.0, false);
    }
    (asked.min(MAX_FIELD), asked > MAX_FIELD)
}

/// How far an oblique view moves a point across and up for each inch it stands toward the viewer, for a view toward `corner`.
fn shear_of(corner: Option<(f64, f64)>) -> (f64, f64) {
    corner.map_or((0.0, 0.0), |(x, y)| (x * FRAC_1_SQRT_2 / 2.0, y * FRAC_1_SQRT_2 / 2.0))
}

/// The turn of the shape at `at`, whose `RotationType` is `kind` (0 for a bevel with no turn), and whose bevel or turn is active.
pub(crate) fn read(cx: &Cx<'_, '_>, at: &SheetRef, kind: f64) -> Turn {
    let top = bevel::edge(cx, at, ("BevelTopType", "BevelTopWidth", "BevelTopHeight"));
    let bottom = bevel::edge(cx, at, ("BevelBottomType", "BevelBottomWidth", "BevelBottomHeight"));
    let length = |name: &str| cx.num(at, name).clamp(0.0, MAX_LENGTH);
    let contour_size = length("BevelContourSize");
    let contour = (contour_size > 0.0).then(|| (cx.colour(at, "BevelContourColor").unwrap_or(Rgba::BLACK), contour_size));
    let drawn_bevel = top.is_some_and(|edge| edge.bevel.is_some()) || bottom.is_some_and(|edge| edge.bevel.is_some());
    let not_drawn = |why: &'static str| {
        let bevel_left_out = if top.is_some() || bottom.is_some() {
            Some("a bevel, which is not drawn on this 3-D turn")
        } else {
            contour.map(|_| "a contour, which is not drawn on this 3-D turn")
        };
        Turn { solid: None, left_out: Some(why), bevel_left_out }
    };
    // A whole number of a few; anything else is a kind there is none of.
    let kind = kind_of(kind);
    let corner = match kind {
        0..=2 => None,
        3 => Some((-1.0, 1.0)),
        4 => Some((1.0, 1.0)),
        5 => Some((-1.0, -1.0)),
        6 => Some((1.0, -1.0)),
        _ => return not_drawn("a 3-D turn of a kind that is not drawn"),
    };
    let turned = kind != 0;
    let (field, wide) = field_of_view(cx, at, kind);
    let eye = (field > 0.0).then_some(field / 2.0);
    let turn = if turned {
        let angle = |name: &str| cx.num(at, name).rem_euclid(TAU);
        rotation(angle("RotationXAngle"), angle("RotationYAngle"), angle("RotationZAngle"))
    } else {
        identity()
    };
    let depth = length("BevelDepthSize");
    let (top_height, bottom_height) = (top.map_or(0.0, |edge| edge.height), bottom.map_or(0.0, |edge| edge.height));
    let lift = if turned { finite_or_zero(cx.num(at, "DistanceFromGround")).clamp(-MAX_LIFT, MAX_LIFT) } else { 0.0 };
    let straight_on = turn.iter().flatten().zip(identity().iter().flatten()).all(|(a, b)| (a - b).abs() <= NO_TURN);
    let thickness = top_height + depth + bottom_height;
    // Face on in a parallel view, neither the depth nor a lift is seen. In an oblique view or in perspective a shape with no depth and no lift is
    // where it was. A bevel or a contour is seen either way.
    let seen = drawn_bevel || contour.is_some();
    let unseen = straight_on && corner.is_none() && eye.is_none();
    if !seen && (unseen || (straight_on && thickness == 0.0 && lift == 0.0)) {
        return Turn { solid: None, left_out: None, bevel_left_out: None };
    }
    let shallower = (thickness * POINTS > MAX_THICKNESS_POINTS).then_some("a 3-D depth past 2000 points, drawn shallower");
    let narrowed = wide.then_some("a field of view past 120 degrees, drawn as 120");
    let color = cx.colour(at, "BevelDepthColor").unwrap_or(Rgba::WHITE);
    // The light, the material and the angle count with a bevel type or a 3-D turn.
    let typed = top.is_some() || bottom.is_some() || turned;
    let shading = if typed { Shading::read(cx, at) } else { Shading::stand_in() };
    let top = top.and_then(|edge| edge.bevel);
    let solid = SolidLook {
        m: view_of(&turn, corner),
        turn,
        shear: shear_of(corner),
        front: top_height + lift,
        back: -(depth + bottom_height) + lift,
        lift,
        color,
        eye,
        keep_text_flat: cx.flag(at, "KeepTextFlat", false),
        top,
        bottom: bottom.and_then(|edge| edge.bevel),
        shading,
        lit_face: top.is_some() || !straight_on,
        contour,
        turned,
    };
    let bevel_left_out = if typed && (drawn_bevel || turned) { bevel::left_out(cx, at) } else { None };
    Turn { solid: Some(solid), left_out: narrowed.or(shallower), bevel_left_out }
}

/// How far past its frame a turned or bevelled shape can reach, in paper inches: 0 for a shape with neither. `frame` is the box of the shape's frame
/// in its own units, which `to_paper` takes to paper inches.
pub(crate) fn reach(cx: &Cx<'_, '_>, at: &SheetRef, to_paper: Affine, frame: Rect) -> f64 {
    let asked = cx.num(at, "RotationType");
    let bevelled = cx.num(at, "BevelTopType") != 0.0 || cx.num(at, "BevelBottomType") != 0.0;
    if asked == 0.0 && !bevelled {
        return 0.0;
    }
    let length = |name: &str| cx.num(at, name).clamp(0.0, MAX_LENGTH);
    // The contour band round the outline.
    let contour = finite_or_zero(length("BevelContourSize"));
    if asked == 0.0 {
        return contour;
    }
    let pin = to_paper * Point::new(cx.num(at, "LocPinX"), cx.num(at, "LocPinY"));
    let corners = [(frame.x0, frame.y0), (frame.x1, frame.y0), (frame.x1, frame.y1), (frame.x0, frame.y1)];
    let farthest = corners.into_iter().map(|c| (to_paper * Point::from(c)).distance(pin)).fold(0.0, f64::max);
    let thickness = length("BevelDepthSize") + length("BevelTopHeight") + length("BevelBottomHeight");
    let lift = finite_or_zero(cx.num(at, "DistanceFromGround")).abs().min(MAX_LIFT);
    // A turn moves a point at most twice as far from the pin as it was, and the oblique shear adds at most half the thickness.
    let straight = 2.0 * farthest + 1.5 * (thickness + lift);
    // In perspective a point is seen at most as far out as its distance from the pin over its distance from the eye comes to; a solid that comes
    // too near the eye is drawn flat.
    let (field, _) = field_of_view(cx, at, kind_of(asked));
    let in_perspective = if field > 0.0 {
        let deepest = length("BevelTopHeight").max(length("BevelDepthSize") + length("BevelBottomHeight"));
        let eye = farthest.hypot(deepest) / (field / 2.0).sin();
        let far = farthest.hypot(deepest + lift);
        if far < (1.0 - NEAR) * eye { far * eye / (eye - far) } else { 0.0 }
    } else {
        0.0
    };
    let reach = straight.max(in_perspective) + contour;
    if reach.is_finite() { reach } else { 0.0 }
}

/// Where a turned shape is on paper, in paper inches.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Site {
    pub pin: Point,
    /// The farthest the shape's frame goes from the pin.
    pub reach: f64,
    /// The middle of the frame.
    pub centre: Point,
}

/// Where the front face of a solid goes: the page's paint, and the text, go with it.
#[derive(Clone, Debug)]
pub(crate) struct Placement {
    /// Takes a point of the flat shape, on paper, to its place on the front face: exact in a parallel or oblique view, and in perspective the
    /// straight map that fits the face best at the middle of the shape's frame.
    pub affine: Affine,
    /// In perspective, the exact map of the page.
    pub warp: Option<Homography>,
    /// Whether the front face is seen, and not edge on.
    pub shown: bool,
}

impl Placement {
    /// Where the point `p` of the page goes.
    pub(crate) fn point(&self, p: Point) -> Point {
        match &self.warp {
            Some(warp) => warp.apply(p),
            None => self.affine * p,
        }
    }

    /// Whether the face is where the flat shape is.
    pub(crate) fn is_unmoved(&self) -> bool {
        self.warp.is_none() && self.affine.as_coeffs().iter().zip(Affine::IDENTITY.as_coeffs()).all(|(a, b)| (a - b).abs() <= NO_TURN)
    }
}

/// How the text of a turned shape goes: with its face, or kept flat at the place its block's middle is seen.
#[derive(Clone, Debug)]
pub(crate) struct TextMove {
    pub place: Placement,
    pub keep_flat: bool,
}

impl TextMove {
    /// The block `block` as the turn places it: `None` when it is not seen (its face is edge on or turned away, and it is not kept flat).
    pub(crate) fn of<'a>(&self, block: &'a TextBlock) -> Option<Cow<'a, TextBlock>> {
        if self.place.is_unmoved() {
            return Some(Cow::Borrowed(block));
        }
        if self.keep_flat {
            let middle = block.middle();
            let by = self.place.point(middle) - middle;
            return (by.x.is_finite() && by.y.is_finite()).then(|| Cow::Owned(block.shifted(by)));
        }
        if !self.place.shown {
            return None;
        }
        Some(Cow::Owned(block.carried(self.place.affine, self.place.warp.clone())))
    }
}

impl SolidLook {
    /// Where the front face of this solid goes, for a shape at `site`; `Err` with why when it cannot be seen.
    pub(crate) fn place(&self, site: &Site) -> Result<Placement, String> {
        match self.eye {
            Some(half) => perspective::place(self, half, site),
            None => self.place_straight(site.pin),
        }
    }

    /// The face in a parallel or oblique view: one straight map, exact.
    fn place_straight(&self, pin: Point) -> Result<Placement, String> {
        let seen = |z: f64| (self.m[0][2] * z, self.m[1][2] * z);
        let (fx, fy) = seen(self.front);
        let linear = Affine::new([self.m[0][0], self.m[1][0], self.m[0][1], self.m[1][1], 0.0, 0.0]);
        let affine = Affine::translate((pin.x + fx, pin.y + fy)) * linear * Affine::translate((-pin.x, -pin.y));
        if !affine.as_coeffs().iter().all(|c| c.is_finite()) {
            return Err("its turn is not one DiaCraft can build".to_owned());
        }
        // The front face is seen when the viewer is on its outer side: the viewer's direction, in the shape's own axes, has a positive z.
        let facing = self.shear.0 * self.turn[0][2] + self.shear.1 * self.turn[1][2] + self.turn[2][2];
        let thick = self.front - self.back > 0.0;
        let shown = affine.determinant().abs() > 1.0e-6 && (!thick || facing > 1.0e-9);
        Ok(Placement { affine, warp: None, shown })
    }
}

fn identity() -> [[f64; 3]; 3] {
    [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]
}

/// The turn of half a turn about the vertical axis: what puts a solid built with its bevel in front upside down, the bevel behind.
const FLIP: [[f64; 3]; 3] = [[-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, -1.0]];

fn product(a: &[[f64; 3]; 3], b: &[[f64; 3]; 3]) -> [[f64; 3]; 3] {
    let column = |j: usize| [b[0][j], b[1][j], b[2][j]];
    a.map(|row| [dot(row, column(0)), dot(row, column(1)), dot(row, column(2))])
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// The rows of `m` as columns: the way back of a turn.
fn transposed(m: &[[f64; 3]; 3]) -> [[f64; 3]; 3] {
    [0, 1, 2].map(|i| [0, 1, 2].map(|j| m[j][i]))
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// The turn, radians: `x` about the vertical axis, then `y` about the horizontal, then `z` about the view.
fn rotation(x: f64, y: f64, z: f64) -> [[f64; 3]; 3] {
    let ((sx, cx), (sy, cy), (sz, cz)) = (x.sin_cos(), y.sin_cos(), z.sin_cos());
    let about_vertical = [[cx, 0.0, sx], [0.0, 1.0, 0.0], [-sx, 0.0, cx]];
    let about_horizontal = [[1.0, 0.0, 0.0], [0.0, cy, -sy], [0.0, sy, cy]];
    let about_view = [[cz, -sz, 0.0], [sz, cz, 0.0], [0.0, 0.0, 1.0]];
    product(&about_view, &product(&about_horizontal, &about_vertical))
}

/// The turn and then the view: straight along the view, or oblique with the depth shown toward `corner` at half length along the diagonal.
fn view_of(turn: &[[f64; 3]; 3], corner: Option<(f64, f64)>) -> [[f64; 3]; 2] {
    let (across, up) = shear_of(corner);
    // A point `z` in front of the shape's plane is seen `z` times these the other way: what is behind goes toward the corner.
    let view = [[1.0, 0.0, -across], [0.0, 1.0, -up]];
    view.map(|row| [0, 1, 2].map(|j| dot(row, [turn[0][j], turn[1][j], turn[2][j]])))
}

/// A view as a pure turn and a map of the picture plane: `m = map * the first two rows of turn`, the map lower triangular as
/// `[[map[0], 0], [map[1], map[2]]]` and the turn's third row toward the viewer.
fn split(m: &[[f64; 3]; 2]) -> Option<([f64; 3], [[f64; 3]; 3])> {
    let [first, second] = *m;
    let a = dot(first, first).sqrt();
    if a.is_nan() || a <= NO_TURN {
        return None;
    }
    let one = first.map(|v| v / a);
    let b = dot(second, one);
    let rest = [0, 1, 2].map(|j| second[j] - b * one[j]);
    let c = dot(rest, rest).sqrt();
    if c.is_nan() || c <= NO_TURN {
        return None;
    }
    let two = rest.map(|v| v / c);
    Some(([a, b, c], [one, two, cross(one, two)]))
}

/// The three angles, in degrees, that `craft-effects` turns by to make `turn`: it works with y down, and turns about its horizontal axis,
/// then its vertical, then the view.
fn crate_angles(turn: &[[f64; 3]; 3]) -> [f64; 3] {
    // The turn with the y axis the other way.
    let sign = [1.0, -1.0, 1.0];
    let r = [0, 1, 2].map(|i| [0, 1, 2].map(|j| sign[i] * sign[j] * turn[i][j]));
    // The turn is Rz(c) Ry(b) Rx(a). The last angle is taken first, and the other two from what is left when it is undone: that holds at a
    // right angle of `b` too, where `c` may be any angle and `a` follows it.
    let c = r[1][0].atan2(r[0][0]);
    let (sin, cos) = c.sin_cos();
    let b = (-r[2][0]).atan2(cos * r[0][0] + sin * r[1][0]);
    let a = (sin * r[0][2] - cos * r[1][2]).atan2(cos * r[1][1] - sin * r[0][1]);
    [a, b, c].map(f64::to_degrees)
}

/// What a face of a solid is, and the light on it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Role {
    /// The front face, which takes the shape's own paint, lit; `None` where it is the flat shape's, not lit.
    Cap(Option<Light>),
    /// The back face, in the depth colour.
    Back(Light),
    /// A wall, in the depth colour.
    Wall(Light),
    /// A piece of a bevel, in the shape's colour.
    Band(Light),
}

/// One face of a solid, on paper.
#[derive(Clone, Debug)]
pub(crate) struct Face {
    pub path: BezPath,
    pub role: Role,
}

/// A solid made ready to draw.
pub(crate) struct Solid {
    /// Back to front.
    pub faces: Vec<Face>,
    /// Everything the solid covers: its faces together, to be filled by the winding rule.
    pub outline: BezPath,
    /// Takes the shape's own drawing, on paper, to the front face: exact in a parallel or oblique view, and in perspective the straight map that
    /// fits best at the middle of the shape.
    pub front: Affine,
    /// In perspective, the exact map of the page to the front face.
    pub warp: Option<Homography>,
    /// The same two for the shape's plane, where the outline stands at the foot of a top bevel and the line is drawn.
    pub foot: Affine,
    pub foot_warp: Option<Homography>,
    pub color: Rgba,
    /// The silhouette of the flat shape, on paper.
    pub flat: Silhouette,
    /// A top bevel is drawn: the front face is smaller than the shape and the line stands at the foot of the bevel.
    pub top_bevel: bool,
    /// How its faces are lit.
    pub shading: Shading,
    /// The colour and size of the band round the outline, and its path (the solid's outline made one): drawn behind the faces.
    pub contour: Option<(Rgba, f64, BezPath)>,
    /// The colour and size asked for, until the outline is made one.
    contour_look: Option<(Rgba, f64)>,
}

impl Solid {
    /// Whether the front face is seen, and not edge on.
    pub(crate) fn shows_front(&self) -> bool {
        self.faces.iter().any(|f| matches!(f.role, Role::Cap(_))) && self.front.determinant().abs() > 1.0e-6
    }
}

/// Where a part of a solid ends: the face a viewer takes it for.
#[derive(Clone, Copy, Debug, PartialEq)]
enum End {
    /// The shape's front face.
    Cap,
    /// The back face.
    Back,
    /// Where another part joins it: no face.
    Joined,
}

/// One solid `craft-effects` builds: the whole of the shape, or the top or the bottom part of one with two bevels.
struct Part {
    bevel: Option<Bevel>,
    /// Built with its bevel in front and turned upside down, so that the bevel is behind.
    flipped: bool,
    /// The heights of its near and far ends above the shape's plane, in paper inches.
    from: f64,
    to: f64,
    near: End,
    far: End,
}

impl SolidLook {
    /// The solids to build, the nearer end's first. A shape with a bevel behind and none in front is built upside down.
    fn parts(&self) -> Vec<Part> {
        match (self.top, self.bottom) {
            (top, None) => vec![Part { bevel: top, flipped: false, from: self.front, to: self.back, near: End::Cap, far: End::Back }],
            (None, Some(bottom)) => {
                vec![Part { bevel: Some(bottom), flipped: true, from: self.front, to: self.back, near: End::Cap, far: End::Back }]
            }
            (Some(top), Some(bottom)) => {
                // Where the walls end and the bottom bevel begins.
                let seam = self.back + bottom.height / POINTS;
                vec![
                    Part { bevel: Some(top), flipped: false, from: self.front, to: seam, near: End::Cap, far: End::Joined },
                    Part { bevel: Some(bottom), flipped: true, from: seam, to: self.back, near: End::Joined, far: End::Back },
                ]
            }
        }
    }
}

/// The solid of the shape whose silhouette is `silhouette` (paper inches, filled by the winding rule) and whose pin is at `site.pin`, or why it
/// cannot be built. `place` is where its front face goes.
pub(crate) fn build(look: &SolidLook, silhouette: &BezPath, site: &Site, place: &Placement) -> Result<Solid, String> {
    match look.eye {
        Some(half) if look.top.is_some() || look.bottom.is_some() => perspective::build_bevelled(look, half, silhouette, site, place),
        Some(half) => perspective::build(look, half, silhouette, site, place),
        None => build_straight(look, silhouette, site.pin, place),
    }
}

/// The solid of a parallel or oblique view, by `craft-effects`: one solid, or two stacked for a shape with a bevel on each face.
fn build_straight(look: &SolidLook, silhouette: &BezPath, pin: Point, place: &Placement) -> Result<Solid, String> {
    // In points about the pin, y down: what the solid is built in.
    let to_points = Affine::new([POINTS, 0.0, 0.0, -POINTS, -POINTS * pin.x, POINTS * pin.y]);
    let path = to_points * silhouette.clone();
    let bounds = path.control_box();
    let half = [bounds.x0, bounds.y0, bounds.x1, bounds.y1].into_iter().map(f64::abs).fold(1.0, f64::max);
    if !(path.is_finite() && half <= MAX_REACH_POINTS) {
        return Err("its outline reaches too far".to_owned());
    }
    let (map, turn) = split(&look.m).ok_or("its turn is not one DiaCraft can build")?;
    let mirrored = Affine::scale_non_uniform(-1.0, 1.0) * path.clone();
    let mut parts = look.parts();
    // The part nearer the viewer is drawn last.
    if turn[2][2] > 0.0 {
        parts.reverse();
    }
    let seen = |z: f64| (look.m[0][2] * z, look.m[1][2] * z);
    let [a, b, c] = map;
    // The light is on the turn the cells give. An oblique view's shear is in `turn` too, as `split` makes it, and is taken out.
    let relight = product(&look.turn, &transposed(&turn));
    let mut outline = BezPath::new();
    let mut faces = Vec::new();
    for part in &parts {
        let used = if part.flipped { product(&turn, &FLIP) } else { turn };
        let [rotation_x, rotation_y, rotation_z] = crate_angles(&used);
        let thickness = ((part.from - part.to) * POINTS).clamp(0.0, MAX_THICKNESS_POINTS);
        // The solid turns about the middle of the box it is given, which is the pin.
        let about = Rect::new(-half, -half, half, half);
        // A groove in a profile (a piece that descends toward the face) is steep enough to have its normal turned the wrong way by `craft-effects`, which then leaves the
        // face out: the hidden faces are asked for too, and `role_of` sets such a face right and drops those that are hidden.
        let hidden = part.bevel.is_some_and(has_groove);
        let options = Extrude { depth: thickness, bevel: part.bevel, hidden, ..Extrude::default() };
        let view = View { rotation_x, rotation_y, rotation_z, perspective: 0.0, shade: false, ..View::default() };
        let facets = extrude(if part.flipped { &mirrored } else { &path }, FillRule::NonZero, about, options, view)?;
        // `craft-effects` has the part's middle in the shape's plane: it is moved so that its ends stand where the cells say.
        let (mx, my) = seen((part.from + part.to) / 2.0);
        let to_paper = Affine::new([a / POINTS, b / POINTS, 0.0, -c / POINTS, pin.x + mx, pin.y + my]);
        for facet in facets {
            let Some(role) = role_of(&facet, part, &used, (look, &relight)) else { continue };
            let mut path = facet.path();
            // One way round for all, so that together they fill what they cover.
            let area: f64 = facet.contours.iter().map(|ring| signed_area(ring)).sum();
            if area < 0.0 {
                path = path.reverse_subpaths();
            }
            let path = to_paper * path;
            outline.extend(path.elements().iter().copied());
            faces.push(Face { path, role });
        }
    }
    // The shape's plane, where the outline stands: the lift above the ground plane.
    let (fx, fy) = seen(look.lift);
    let linear = Affine::new([look.m[0][0], look.m[1][0], look.m[0][1], look.m[1][1], 0.0, 0.0]);
    let foot = Affine::translate((pin.x + fx, pin.y + fy)) * linear * Affine::translate((-pin.x, -pin.y));
    Ok(Solid {
        faces,
        outline,
        front: place.affine,
        warp: None,
        foot,
        foot_warp: None,
        color: look.color,
        flat: Silhouette::default(),
        top_bevel: look.top.is_some(),
        shading: look.shading,
        contour: None,
        contour_look: look.contour,
    })
}
/// Whether a bevel's profile has a piece that descends toward the face: its height share, which `craft-effects` counts from the face outward, rises again somewhere.
fn has_groove(bevel: Bevel) -> bool {
    match bevel.shape {
        BevelShape::Custom(profile) => {
            let heights: Vec<f64> = profile.points().map(|(_, height)| height).collect();
            heights.windows(2).any(|pair| pair[1] < pair[0] - 1.0e-9)
        }
        _ => false,
    }
}

/// What a facet of `part` is, turned by `turn` to the view, and the light on it; `None` for one that is not drawn. A bevel's faces are the shape's own colour; its upright pieces are
/// walls. The front face is not lit where the shape is seen face on with no top bevel, so that a bottom bevel, which lies behind it, changes nothing of how it looks face on
/// `relight` takes a normal of `craft-effects`' view to the one the light is in.
fn role_of(facet: &Facet, part: &Part, turn: &[[f64; 3]; 3], (look, relight): (&SolidLook, &[[f64; 3]; 3])) -> Option<Role> {
    let lit = |normal: [f64; 3], along: f64| look.shading.light(to_light(relight, normal), along);
    // A face the crate keeps turned away from the viewer (hidden faces were asked for) is not drawn, but for a bevel's own, which are set right below.
    let hidden = |normal: [f64; 3]| facet.away && normal[2] <= -HIDDEN;
    match facet.end {
        Some(PlanarFace::Front | PlanarFace::Back) if hidden(facet.normal) => None,
        Some(end @ (PlanarFace::Front | PlanarFace::Back)) => {
            // A part built upside down has its crate's front at its far end.
            let near = (end == PlanarFace::Front) != part.flipped;
            // A face seen from behind, as a plane with no depth is when turned past a right angle, is lit on the side that is seen.
            let normal = if facet.normal[2] < 0.0 { facet.normal.map(|v| -v) } else { facet.normal };
            match if near { part.near } else { part.far } {
                End::Cap => Some(Role::Cap(look.lit_face.then(|| lit(normal, 1.0)))),
                End::Back => Some(Role::Back(lit(normal, 1.0))),
                End::Joined => None,
            }
        }
        Some(PlanarFace::Side) => None,
        None => {
            // The facet's normal along the part's depth: the normal in the view, taken back through the turn (`craft-effects` works with y down).
            let along = facet.normal[0] * turn[0][2] - facet.normal[1] * turn[1][2] + facet.normal[2] * turn[2][2];
            if !(facet.side && along.abs() > UPRIGHT && part.bevel.is_some()) {
                return (!hidden(facet.normal)).then(|| Role::Wall(lit(facet.normal, 0.0)));
            }
            // A bevel's faces rise toward the front, so their normals lie along the front: the crate turns that of a steep descent the other way.
            let normal = if along < 0.0 { facet.normal.map(|v| -v) } else { facet.normal };
            (normal[2] > -HIDDEN).then(|| Role::Band(lit(normal, along)))
        }
    }
}

/// A normal of `craft-effects`' view, y down, turned by `relight` (whose axes have y up) into the axes the light is in, y down.
fn to_light(relight: &[[f64; 3]; 3], normal: [f64; 3]) -> [f64; 3] {
    let up = [normal[0], -normal[1], normal[2]];
    let turned = relight.map(|row| dot(row, up));
    [turned[0], -turned[1], turned[2]]
}

/// Twice the area a closed ring of points goes round, with its sense.
fn signed_area(ring: &[Point]) -> f64 {
    ring.iter().zip(ring.iter().cycle().skip(1)).take(ring.len()).map(|(a, b)| a.x * b.y - b.x * a.y).sum()
}
/// What a solid's front face is painted from: the shape as it is drawn flat.
pub(crate) struct FrontArt<'a, 'p> {
    pub sc: &'a ShapeCtx<'p>,
    pub geom: &'a ShapeGeometry,
    pub fill: &'a FillLook,
    /// The fill's path and the line's, in the shape's frame.
    pub fill_local: &'a BezPath,
    pub stroke_local: &'a BezPath,
    pub line: Option<&'a LineLook>,
}

/// The effects drawn with a solid, as far as each is active, and the text its reflection copies.
pub(crate) struct Around<'a> {
    pub shadow: Option<&'a ShadowLook>,
    pub inner: Option<&'a ShadowLook>,
    pub glow: Option<&'a GlowLook>,
    pub reflection: Option<&'a ReflectionLook>,
    pub text: Option<&'a TextBlock>,
}

/// What came of drawing a turned shape.
pub(crate) struct Turned {
    /// The shape was drawn as a solid: nothing more is drawn of it flat.
    pub drawn: bool,
    /// How its text goes, for a shape whose face is seen somewhere else than flat; `None` when the shape is drawn flat.
    pub text: Option<TextMove>,
}
impl<T: Target> Frame<'_, '_, '_, T> {
    /// Draws a turned or bevelled shape as its solid, with its effects, from the back, and says what of the turn is left out (`left_out`).
    /// Not `drawn` when the shape is to be drawn flat instead: it has nothing to make a solid of, or one cannot be built, which is said. A shape with
    /// no outline has no solid, and its text still goes with the turn.
    pub(crate) fn draw_turned(
        &mut self,
        (look, left_out): (&SolidLook, Option<&'static str>),
        art: &FrontArt<'_, '_>,
        around: &Around<'_>,
        who: &dyn Fn() -> String,
    ) -> Turned {
        let cx = self.cx;
        // A bevel with no turn is a bevel's to say.
        let kind = if look.turned { SkipKind::Rotation3d } else { SkipKind::Bevel };
        let say = |what: &str| cx.note(kind, || format!("{}: {what}", who()));
        let flat = Turned { drawn: false, text: None };
        let Some(site) = self.site_of(art.sc) else {
            say("a 3-D turn drawn flat: its frame is not a number");
            return flat;
        };
        let place = match look.place(&site) {
            Ok(place) => place,
            Err(why) => {
                say(&format!("a 3-D turn drawn flat: {why}"));
                return flat;
            }
        };
        let moved = TextMove { place, keep_flat: look.keep_text_flat };
        let solid = match self.solid_of(look, art, &site, &moved.place, who) {
            Ok(solid) => solid,
            Err(Some(why)) => {
                say(&format!("a 3-D turn drawn flat: {why}"));
                return flat;
            }
            Err(None) => {
                left_out.into_iter().for_each(say);
                return Turned { drawn: false, text: Some(moved) };
            }
        };
        left_out.into_iter().for_each(say);
        if solid.warp.is_some() && self.picture_box(art.sc, art.geom).is_some() {
            say("a picture on a face seen in perspective, placed by the straight map of the face's middle");
        }
        let mut outline = Silhouette::default();
        outline.add_fill(solid.outline.clone(), false);
        let wanted = Wanted { glow: around.glow.is_some(), soft: false, reflection: around.reflection.is_some(), inner: around.inner.is_some() };
        let takes = wanted.any() && self.takes_effects(wanted, outline.elements(), who);
        if takes && let Some(reflection) = around.reflection {
            // The reflection copies the text as it is turned.
            let words = around.text.and_then(|block| moved.of(block));
            let copy = Mirrored {
                sc: art.sc,
                geom: art.geom,
                fill: art.fill,
                fill_local: art.fill_local,
                line: None,
                place: (art.sc.to_paper, art.sc.page_scale()),
                silhouette: &outline,
                soft: None,
                text: words.as_deref(),
                solid: Some((&solid, art)),
            };
            self.draw_reflection(reflection, &copy, who);
        }
        if let Some(shadow) = around.shadow {
            self.draw_solid_shadow(art.sc, shadow, &solid.outline, who);
        }
        if takes && let Some(glow) = around.glow {
            self.draw_glow(glow, &outline, who);
        }
        self.paint_solid(&solid, art, around.inner.filter(|_| takes), who);
        Turned { drawn: true, text: Some(moved) }
    }

    /// Where the shape drawn by `sc` is on paper; `None` for a frame that is not a number.
    fn site_of(&self, sc: &ShapeCtx<'_>) -> Option<Site> {
        let cx = self.cx;
        let frame = Rect::new(0.0, 0.0, cx.num(&sc.sheet, "Width"), cx.num(&sc.sheet, "Height")).abs();
        let pin = sc.to_paper * Point::new(cx.num(&sc.sheet, "LocPinX"), cx.num(&sc.sheet, "LocPinY"));
        let corners = [(frame.x0, frame.y0), (frame.x1, frame.y0), (frame.x1, frame.y1), (frame.x0, frame.y1)];
        let reach = corners.into_iter().map(|c| (sc.to_paper * Point::from(c)).distance(pin)).fold(0.0, f64::max);
        let centre = sc.to_paper * frame.center();
        [pin.x, pin.y, centre.x, centre.y, reach].iter().all(|c| c.is_finite()).then_some(Site { pin, reach, centre })
    }

    /// The solid of the shape: its silhouette taken whole, made one outline, and built. `Err` when the shape is to be drawn flat:
    /// with why, or `None` when it has nothing a solid is made of and there is nothing to say of that.
    fn solid_of(
        &mut self,
        look: &SolidLook,
        art: &FrontArt<'_, '_>,
        site: &Site,
        place: &Placement,
        who: &dyn Fn() -> String,
    ) -> Result<Solid, Option<String>> {
        let cx = self.cx;
        let sc = art.sc;
        let picture = self.picture_box(sc, art.geom);
        let filled = !matches!(art.fill, FillLook::None) && !art.fill_local.is_empty();
        let lined = art.line.is_some() && !art.stroke_local.is_empty();
        if !(filled || lined || picture.is_some()) {
            // A group made with Group has no geometry of its own, and its members' outline is not taken for it.
            let group = !art.geom.has_geometry && cx.res.shape(&sc.at).is_some_and(|shape| shape.kind == ShapeType::Group);
            return Err(group.then(|| "a group has no outline of its own".to_owned()));
        }
        let too_many = |pieces: usize| Err(Some(format!("the outline has {pieces} pieces")));
        let pieces = [filled.then_some(art.fill_local), lined.then_some(art.stroke_local), picture.as_ref().map(|(clip, _)| clip)]
            .into_iter()
            .flatten()
            .fold(0usize, |sum, path| sum.saturating_add(path.elements().len()));
        if pieces > MAX_SILHOUETTE_ELEMENTS {
            return too_many(pieces);
        }
        // Charged before the work is done; a frame with no room for it stops, and says so.
        if !self.charge((pieces as u64).saturating_mul(WORK_PER_SILHOUETTE_ELEMENT), who) {
            return Err(None);
        }
        // What the line has to say is said where the face is painted.
        let ready = {
            let _quiet = cx.quietly();
            art.line.and_then(|line| self.prepare_line(line, art.stroke_local, (sc.to_paper, sc.page_scale()), (EVERYWHERE, 0.0), who))
        };
        let flat = self.silhouette(sc, picture, (art.fill, art.fill_local), art.line.zip(ready.as_ref()), EVERYWHERE);
        if flat.elements() > MAX_SILHOUETTE_ELEMENTS {
            return too_many(flat.elements());
        }
        let outline = flat.united().ok_or_else(|| Some("its outline could not be made one".to_owned()))?;
        if outline.is_empty() {
            return Err(None);
        }
        let solid = build(look, &outline, site, place).map_err(Some)?;
        if !self.charge((solid.outline.elements().len() as u64).saturating_mul(WORK_PER_SILHOUETTE_ELEMENT), who) {
            return Err(None);
        }
        let contour = self.contour_of(&solid, who);
        Ok(Solid { flat, contour, ..solid })
    }

    /// The band round the solid's outline: its colour, its size and the outline made one. `None` where there is no contour, or its outline cannot be
    /// made one, which is said.
    fn contour_of(&mut self, solid: &Solid, who: &dyn Fn() -> String) -> Option<(Rgba, f64, BezPath)> {
        let (colour, size) = solid.contour_look?;
        // The union of the faces is a second pass over them.
        if !self.charge((solid.outline.elements().len() as u64).saturating_mul(WORK_PER_SILHOUETTE_ELEMENT), who) {
            return None;
        }
        let mut faces = Silhouette::default();
        faces.add_fill(solid.outline.clone(), false);
        let outline = faces.united().filter(|path| !path.is_empty());
        if outline.is_none() {
            self.cx.note(SkipKind::Bevel, || format!("{}: a contour, left out: its outline could not be made one", who()));
        }
        outline.map(|path| (colour, size, path))
    }

    /// The faces of a solid, back to front: the band round it, the walls and the back in the depth colour, a bevel's faces in the shape's colour, each
    /// lit, and the front painted as the shape is. `inner` is an inner shadow, which lies on the front face. A wireframe material draws the edges of
    /// the faces and the shape's line, and fills nothing.
    pub(crate) fn paint_solid(&mut self, solid: &Solid, art: &FrontArt<'_, '_>, inner: Option<&ShadowLook>, who: &dyn Fn() -> String) {
        let base = bevel::base_colour(art.fill);
        let shading = &solid.shading;
        self.paint_contour(solid, who);
        if shading.wireframe() {
            self.paint_wires(solid, base, who);
            if solid.shows_front() {
                self.paint_face_line(solid, art, who);
            }
            return;
        }
        if let Some((under, colour)) = under_of(solid, base) {
            self.fill_flat(under, colour, who);
        }
        // Faces in a row of one colour are one fill, so that no seam shows between them.
        let mut run: Option<(Rgba, BezPath)> = None;
        for face in &solid.faces {
            let colour = match face.role {
                Role::Wall(light) => shading.wall(solid.color, light),
                Role::Back(light) => shading.colour(solid.color, light),
                Role::Band(light) => match base {
                    Some(base) => shading.colour(base, light),
                    None => continue,
                },
                Role::Cap(light) => {
                    self.fill_run(run.take(), who);
                    if solid.shows_front() {
                        self.paint_front(solid, art, (&face.path, light), inner, who);
                    }
                    continue;
                }
            };
            let continues = run.as_ref().is_some_and(|(same, _)| *same == colour);
            if continues {
                if let Some((_, together)) = run.as_mut() {
                    together.extend(face.path.elements().iter().copied());
                }
            } else {
                self.fill_run(run.take(), who);
                run = Some((colour, face.path.clone()));
            }
        }
        self.fill_run(run, who);
    }

    /// The edges of every face, stroked in the shape's colour, or black for a shape with no fill.
    fn paint_wires(&mut self, solid: &Solid, base: Option<Rgba>, who: &dyn Fn() -> String) {
        let mut edges = BezPath::new();
        for face in &solid.faces {
            edges.extend(face.path.elements().iter().copied());
        }
        if edges.is_empty() {
            return;
        }
        match self.canvas.bring_in(edges, true, 0.0) {
            Ok(Some((paper, _))) => self.canvas.stroke(&paper, &Stroke::new(bevel::WIRE_PEN), &Paint::Solid(base.unwrap_or(Rgba::BLACK))),
            Ok(None) => {}
            Err(Refused::OutOfRange) => self.cx.note(SkipKind::OutOfRange, || format!("{}: the edges of a 3-D solid", who())),
        }
    }

    fn fill_run(&mut self, run: Option<(Rgba, BezPath)>, who: &dyn Fn() -> String) {
        if let Some((colour, path)) = run {
            self.fill_flat(path, colour, who);
        }
    }

    /// `path`, on paper, filled by the winding rule in `colour`.
    fn fill_flat(&mut self, path: BezPath, colour: Rgba, who: &dyn Fn() -> String) {
        if path.is_empty() {
            return;
        }
        match self.canvas.bring_in(path, false, 0.0) {
            Ok(Some((paper, _))) => self.canvas.fill(&paper, &Paint::Solid(colour), false),
            Ok(None) => {}
            Err(Refused::OutOfRange) => self.cx.note(SkipKind::OutOfRange, || format!("{}: the faces of a 3-D solid", who())),
        }
    }

    /// The contour: a band of its colour round the solid's outline, as wide as its size, behind the faces.
    fn paint_contour(&mut self, solid: &Solid, who: &dyn Fn() -> String) {
        let Some((colour, size, outline)) = &solid.contour else { return };
        let pen = Stroke::new(2.0 * size).with_join(Join::Round);
        match self.canvas.bring_in(outline.clone(), true, 0.0) {
            Ok(Some((paper, _))) => self.canvas.stroke(&paper, &pen, &Paint::Solid(*colour)),
            Ok(None) => {}
            Err(Refused::OutOfRange) => self.cx.note(SkipKind::OutOfRange, || format!("{}: the contour of a 3-D solid", who())),
        }
    }

    /// The shape's fill, picture, inner shadow and line, carried to the front face, which is `face` on paper and is lit by `light`, or not at all. A
    /// line keeps its weight on paper, and stands where the shape's outline does: at the foot of a top bevel. In perspective the face is a plane seen
    /// at an angle: the fill's outline and the line's path are carried by the projection itself, and the gradient, the picture and the inner shadow by
    /// the straight map that fits the face best at its middle.
    fn paint_front(
        &mut self,
        solid: &Solid,
        art: &FrontArt<'_, '_>,
        (face, light): (&BezPath, Option<Light>),
        inner: Option<&ShadowLook>,
        who: &dyn Fn() -> String,
    ) {
        let front = art.sc.placed(solid.front * art.sc.to_paper);
        let carried = solid.warp.as_ref().and_then(|warp| Carried::of(warp, art.sc.to_paper, front.to_paper, art));
        // A bevel makes the face smaller than the shape: the paint is cut to it.
        let clipped = solid.top_bevel;
        if clipped {
            match self.canvas.bring_in(face.clone(), false, 0.0) {
                Ok(Some((paper, _))) => self.canvas.push_clip(&paper),
                Ok(None) => return,
                Err(Refused::OutOfRange) => {
                    self.cx.note(SkipKind::OutOfRange, || format!("{}: the front face of a bevel", who()));
                    return;
                }
            }
        }
        let lit = light.map(|light| solid.shading.fill(art.fill, light));
        self.draw_fill(lit.as_ref().unwrap_or(art.fill), (art.fill_local, carried.as_ref().map(|c| &c.fill)), front.to_paper, who);
        self.draw_picture(&front, art.geom, who);
        // A picture's own colours cannot be lit one by one, so the light lies over it.
        if let Some(veil) = light.and_then(bevel::veil)
            && let Some((picture, _)) = self.picture_box(art.sc, art.geom)
        {
            self.fill_flat(front.to_paper * picture, veil, who);
        }
        if let Some(shadow) = inner {
            let lit = if clipped {
                let mut part = Silhouette::default();
                part.add_fill(face.clone(), false);
                part
            } else {
                solid.flat.moved(solid.front)
            };
            self.draw_inner_shadow(shadow, &lit, who);
        }
        if clipped {
            self.canvas.pop_clip();
        }
        self.paint_face_line(solid, art, who);
    }

    /// The shape's line, on its front face: where the outline stands, at the foot of a top bevel.
    fn paint_face_line(&mut self, solid: &Solid, art: &FrontArt<'_, '_>, who: &dyn Fn() -> String) {
        let Some(line) = art.line else { return };
        let (plane, warp) = if solid.top_bevel { (solid.foot, solid.foot_warp.as_ref()) } else { (solid.front, solid.warp.as_ref()) };
        let at = art.sc.placed(plane * art.sc.to_paper);
        let along = warp.and_then(|warp| Carried::of(warp, art.sc.to_paper, at.to_paper, art));
        let stroke = along.as_ref().map_or(art.stroke_local, |c| &c.stroke);
        self.draw_line(line, stroke, (at.to_paper, at.page_scale()), art.fill, 0.0, who);
    }
}

/// The paths of the faces `wanted` takes, together.
fn paths_of(solid: &Solid, wanted: fn(Role) -> bool) -> BezPath {
    let mut together = BezPath::new();
    for face in solid.faces.iter().filter(|face| wanted(face.role)) {
        together.extend(face.path.elements().iter().copied());
    }
    together
}

/// What is laid under the faces, so that no seam between two of them lets the page show, and its colour: with a bevel's band seen, the colour of the front face under all the solid; else,
/// where two walls are lit differently, their mean under the walls. `None` where the faces let the page through, which would show it twice.
fn under_of(solid: &Solid, base: Option<Rgba>) -> Option<(BezPath, Rgba)> {
    let shading = &solid.shading;
    if !shading.opaque() {
        return None;
    }
    if solid.faces.iter().any(|face| matches!(face.role, Role::Band(_))) {
        let base = base?;
        let light = solid.faces.iter().find_map(|face| if let Role::Cap(light) = face.role { light } else { None });
        let colour = light.map_or(base, |light| shading.colour(base, light));
        // Nothing under walls that fade: they let the page through.
        let under = if shading.soft_walls() { paths_of(solid, |role| matches!(role, Role::Band(_) | Role::Cap(_))) } else { solid.outline.clone() };
        return Some((under, colour));
    }
    let walls: Vec<Light> =
        solid.faces.iter().filter_map(|face| if let Role::Wall(light) | Role::Back(light) = face.role { Some(light) } else { None }).collect();
    let first = shading.colour(solid.color, *walls.first()?);
    let differ = walls.iter().any(|light| shading.colour(solid.color, *light) != first);
    (differ && !shading.soft_walls())
        .then(|| (paths_of(solid, |role| matches!(role, Role::Wall(_) | Role::Back(_))), shading.colour(solid.color, Light::mean(&walls))))
}

/// The fill's outline and the line's path of a shape, carried by the projection of its front face, in the frame the straight map of that face
/// makes: drawn through that map, they are where the face is seen.
struct Carried {
    fill: BezPath,
    stroke: BezPath,
}

impl Carried {
    fn of(warp: &Homography, to_paper: Affine, to_face: Affine, art: &FrontArt<'_, '_>) -> Option<Carried> {
        let back = to_face.inverse();
        if !back.as_coeffs().iter().all(|c| c.is_finite()) {
            return None;
        }
        let carry = |local: &BezPath| warp.warp(&(to_paper * local.clone())).map(|path| back * path);
        Some(Carried { fill: carry(art.fill_local)?, stroke: carry(art.stroke_local)? })
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    fn close(a: [[f64; 3]; 3], b: [[f64; 3]; 3]) -> bool {
        a.iter().flatten().zip(b.iter().flatten()).all(|(x, y)| (x - y).abs() < 1.0e-9)
    }

    /// The turn `craft-effects` makes of three angles, in its own space (y down): about x, then y, then z.
    fn as_the_crate_turns(angles: [f64; 3]) -> [[f64; 3]; 3] {
        let [(sa, ca), (sb, cb), (sc, cc)] = angles.map(|d| d.to_radians().sin_cos());
        let x = [[1.0, 0.0, 0.0], [0.0, ca, -sa], [0.0, sa, ca]];
        let y = [[cb, 0.0, sb], [0.0, 1.0, 0.0], [-sb, 0.0, cb]];
        let z = [[cc, -sc, 0.0], [sc, cc, 0.0], [0.0, 0.0, 1.0]];
        product(&z, &product(&y, &x))
    }

    fn flipped(turn: [[f64; 3]; 3]) -> [[f64; 3]; 3] {
        let sign = [1.0, -1.0, 1.0];
        [0, 1, 2].map(|i| [0, 1, 2].map(|j| sign[i] * sign[j] * turn[i][j]))
    }

    #[test]
    fn the_crates_angles_make_the_turn_asked_for_at_every_corner() {
        // Steps of 30 degrees include the places where the middle angle is a right angle and the other two are one.
        for x in 0..12 {
            for y in 0..12 {
                for z in 0..12 {
                    let step = |n: u32| f64::from(n) * std::f64::consts::PI / 6.0;
                    let turn = rotation(step(x), step(y), step(z));
                    let made = as_the_crate_turns(crate_angles(&turn));
                    assert!(close(made, flipped(turn)), "{x} {y} {z}: {made:?} for {turn:?}");
                }
            }
        }
    }

    #[test]
    fn an_oblique_view_splits_into_a_turn_and_a_map_that_make_it_again() {
        for corner in [(-1.0, 1.0), (1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
            for turn in [identity(), rotation(0.4, 1.9, 3.0), rotation(std::f64::consts::PI, 0.0, 0.0)] {
                let m = view_of(&turn, Some(corner));
                let ([a, b, c], q) = split(&m).unwrap();
                let made: [[f64; 3]; 2] = [q[0].map(|v| a * v), [0, 1, 2].map(|j| b * q[0][j] + c * q[1][j])];
                assert!(made.iter().flatten().zip(m.iter().flatten()).all(|(x, y)| (x - y).abs() < 1.0e-12), "{made:?} {m:?}");
                // A proper turn, not a mirror, and the third row on the viewer's side of the view.
                assert!((dot(cross(q[0], q[1]), q[2]) - 1.0).abs() < 1.0e-12);
                // Turned, the direction the view loses points at the viewer, and away from the corner the depth goes toward.
                let lost: [f64; 3] = [0, 1, 2].map(|i| dot(turn[i], q[2]));
                assert!(lost[2] > 0.0 && lost[0] * corner.0 > 0.0 && lost[1] * corner.1 > 0.0, "{lost:?} for {corner:?}");
            }
        }
    }

    #[test]
    fn the_view_straight_on_is_the_turn_itself() {
        let turn = rotation(0.7, 0.2, 0.1);
        let ([a, b, c], q) = split(&view_of(&turn, None)).unwrap();
        assert!((a - 1.0).abs() < 1.0e-12 && b.abs() < 1.0e-12 && (c - 1.0).abs() < 1.0e-12);
        assert!(close(q, turn));
    }
}
