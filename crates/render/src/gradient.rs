//! Gradients.
//!
//! A gradient is laid over a **box**: the extents of the shape's fillable paths in the gradient's frame. The frame is the shape's
//! own when the gradient turns with it (`RotateGradientWithShape` 1) and the page's when not.
//!
//! * Linear (direction 0): laid out in the box's unit square and stretched with it: `t = 0.5 + (u - 0.5) cos a + SIGN (v - 0.5) sin a`,
//!   `u` and `v` the shares of the box's width and height from its lower left, so the bands lean with a box that is not square. A box with no extent
//!   one way (a straight line's stroke) has no unit square: the stops run along the other way, over its length. The sign is
//!   [`GRADIENT_ANGLE_SIGN`](crate::style::GRADIENT_ANGLE_SIGN). Another program's gradient from an `.odg` keeps its bands square to the angle
//!   (`odf_gradient.rs`): `t = 0.5 + (p - centre) . d / (W|cos a| + H|sin a|)`, opposite corners at 0 and 1.
//! * Radial (1 to 7): the distance in shares of the box from the origin of the table, over the distance to the farthest corner, so the
//!   bands are ellipses on a box that is not square.
//! * Rectangular (8 to 12) is stepped in nested rectangles: the rasteriser has no such gradient.
//! * Along the path (13) paints as direction 10 (the fallback).
//!
//! Colours blend as the straight RGB bytes and alpha, not premultiplied.

use diacraft_color::Rgba;
use kurbo::{Affine, Point, Rect, Vec2};

use crate::limits::RECT_GRADIENT_BANDS;
use crate::style::{GRADIENT_ANGLE_SIGN, GradientSpec, Stop};
use crate::target::{Gradient, GradientKind, GradientStop, Paint};

/// What a gradient fill is drawn with.
pub(crate) enum GradFill {
    /// A paint, with the transform that takes its geometry to paper inches.
    Paint { paint: Paint, paint_transform: Affine },
    /// Nested rectangles in a unit square, outermost first, each with its colour, and the transform from that square to paper inches.
    Bands { rects: Vec<(Rect, Rgba)>, unit_to_paper: Affine },
    /// One colour: a gradient with a single stop, or a box with no extent.
    Flat(Rgba),
}

/// The origin of a radial or rectangular gradient as shares of the box from its lower left.
fn origin(dir: u8) -> (f64, f64) {
    match dir {
        1 | 8 => (1.0, 0.0),
        2 | 9 => (0.0, 0.0),
        4 => (0.5, 0.0),
        5 => (0.5, 1.0),
        6 | 11 => (1.0, 1.0),
        7 | 12 => (0.0, 1.0),
        // 3 and 10 are the centre, and 13 paints as 10.
        _ => (0.5, 0.5),
    }
}

/// The colour at `t` in 0 to 1: stops hold their colour beyond the ends, and the blend is straight.
pub(crate) fn colour_at(stops: &[Stop], t: f64) -> Rgba {
    let (Some(first), Some(last)) = (stops.first(), stops.last()) else {
        return Rgba::TRANSPARENT;
    };
    if t <= first.pos {
        return first.color;
    }
    if t >= last.pos {
        return last.color;
    }
    for pair in stops.windows(2) {
        if let [a, b] = pair
            && t >= a.pos
            && t <= b.pos
        {
            let span = b.pos - a.pos;
            return if span <= 0.0 { b.color } else { a.color.lerp(b.color, (t - a.pos) / span) };
        }
    }
    last.color
}

/// A gradient over `kind` with these stops. A target holds it beyond the ends and blends the straight bytes, not the premultiplied
/// ones.
fn with_stops(kind: GradientKind, stops: &[Stop]) -> Gradient {
    Gradient { kind, stops: stops.iter().map(|s| GradientStop { offset: s.pos, color: s.color }).collect() }
}

/// The side of a box, as a share of the other, under which it has no unit square to lay a linear gradient out in: a straight line's box, whose height is
/// 0 or only rounding noise.
const NO_EXTENT: f64 = 1.0e-9;

/// How `t` of a linear gradient at `angle` grows along x and y of a box `w` by `h`, per unit of the frame (x right, y up)
/// `t = 0.5 + (u - 0.5) cos a + SIGN (v - 0.5) sin a`, with `u` and `v` shares of the box, or, when `square_bands`, bands square to the angle that reach
/// from corner to corner. `None` for a box with no extent either way, and where the numbers do not make a gradient.
fn linear_rate(angle: f64, w: f64, h: f64, square_bands: bool) -> Option<Vec2> {
    let (cos, sin) = (angle.cos(), GRADIENT_ANGLE_SIGN * angle.sin());
    let rate = if !square_bands && w.min(h) > w.max(h) * NO_EXTENT {
        Vec2::new(cos / w, sin / h)
    } else {
        // Square bands, and a box with no unit square: the stops run over the box's extent along the direction.
        let length = w * cos.abs() + h * sin.abs();
        Vec2::new(cos / length, sin / length)
    };
    let steep = rate.hypot2();
    (steep.is_finite() && steep > 0.0).then_some(rate)
}

/// The fill for `spec` over the box `frame_box` of a frame that `frame_to_paper` takes to paper inches.
pub(crate) fn build(spec: &GradientSpec, frame_box: Rect, frame_to_paper: Affine) -> GradFill {
    let Some(only) = spec.stops.first() else {
        return GradFill::Flat(Rgba::TRANSPARENT);
    };
    let (w, h) = (frame_box.width(), frame_box.height());
    if spec.stops.len() == 1 || !(w.is_finite() && h.is_finite()) || (spec.dir != 0 && (w <= 0.0 || h <= 0.0)) {
        return GradFill::Flat(only.color);
    }
    match spec.dir {
        0 => {
            let Some(rate) = linear_rate(spec.angle, w, h, spec.square_bands) else {
                return GradFill::Flat(only.color);
            };
            // A linear gradient from `c - half` to `c + half` is 0.5 at the box's centre and grows by `rate` for each unit of the frame.
            let half = rate / (2.0 * rate.hypot2());
            let c = frame_box.center();
            let g = with_stops(GradientKind::Linear { start: c - half, end: c + half }, &spec.stops);
            GradFill::Paint { paint: Paint::Gradient(g), paint_transform: frame_to_paper }
        }
        1..=7 => {
            let (ou, ov) = origin(spec.dir);
            let reach = (ou.max(1.0 - ou)).hypot(ov.max(1.0 - ov));
            let unit_to_frame = Affine::translate((frame_box.x0, frame_box.y0)) * Affine::scale_non_uniform(w, h);
            let g = with_stops(GradientKind::Radial { center: Point::new(ou, ov), radius: reach }, &spec.stops);
            GradFill::Paint { paint: Paint::Gradient(g), paint_transform: frame_to_paper * unit_to_frame }
        }
        _ => {
            let (ou, ov) = origin(spec.dir);
            let (ru, rv) = (ou.max(1.0 - ou), ov.max(1.0 - ov));
            let n = RECT_GRADIENT_BANDS;
            let rects = (0..n)
                .rev()
                .map(|k| {
                    let t_hi = (k + 1) as f64 / n as f64;
                    let t_mid = (k as f64 + 0.5) / n as f64;
                    let rect = Rect::new(ou - t_hi * ru, ov - t_hi * rv, ou + t_hi * ru, ov + t_hi * rv);
                    (rect, colour_at(&spec.stops, t_mid))
                })
                .collect();
            let unit_to_frame = Affine::translate((frame_box.x0, frame_box.y0)) * Affine::scale_non_uniform(w, h);
            GradFill::Bands { rects, unit_to_paper: frame_to_paper * unit_to_frame }
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    /// A linear gradient at `degrees` from black to `#C80064`, which turns with its shape.
    fn linear(degrees: f64) -> GradientSpec {
        let stop = |pos: f64, r: u8, b: u8| Stop { pos, color: Rgba { r, g: 0, b, a: 255 } };
        let stops = vec![stop(0.0, 0, 0), stop(1.0, 200, 100)];
        GradientSpec { dir: 0, angle: degrees.to_radians(), stops, rotate_with_shape: true, square_bands: false }
    }

    /// `t` at the share (`u`, `v`) of `frame_box`, from its lower left, of a linear gradient at `degrees`.
    fn t_at(degrees: f64, frame_box: Rect, u: f64, v: f64) -> f64 {
        t_of(&linear(degrees), frame_box, u, v)
    }

    /// The same for `spec`, read from the paint `build` made (through its transform, as a target does).
    fn t_of(spec: &GradientSpec, frame_box: Rect, u: f64, v: f64) -> f64 {
        let GradFill::Paint { paint: Paint::Gradient(g), paint_transform } = build(spec, frame_box, Affine::IDENTITY) else {
            panic!("a linear gradient is a gradient paint")
        };
        let GradientKind::Linear { start, end } = g.kind else { panic!("{:?}", g.kind) };
        let p = Point::new(frame_box.x0 + u * frame_box.width(), frame_box.y0 + v * frame_box.height());
        let q = paint_transform.inverse() * p;
        (q - start).dot(end - start) / (end - start).hypot2()
    }

    fn near(got: f64, want: f64, what: &str) {
        assert!((got - want).abs() < 1.0e-9, "{what}: t {got}, expected {want}");
    }

    /// A box `w` by `h` away from the origin, so that a layout which forgot the box's place would show.
    fn boxed(w: f64, h: f64) -> Rect {
        Rect::new(3.0, 5.0, 3.0 + w, 5.0 + h)
    }

    #[test]
    fn grad_v5_a_linear_gradient_is_laid_out_in_the_unit_box() {
        // As the owner ruled it: 2 by 1, 45 degrees.
        let b = boxed(2.0, 1.0);
        near(t_at(45.0, b, 0.5, 0.5), 0.5, "the centre");
        near(t_at(45.0, b, 0.5, 1.0), 0.146_446_609_406_726_24, "the middle of the top edge");
        near(t_at(45.0, b, 0.5, 0.0), 0.853_553_390_593_273_8, "the middle of the bottom edge");
        near(t_at(45.0, b, 0.0, 1.0), -0.207_106_781_186_547_5, "the top-left corner, which takes the first stop");
    }

    #[test]
    fn grad_v14_at_sixty_degrees_on_a_box_four_times_as_wide_as_high() {
        // The page metric gave 0.151084744 and 0.348915256 at the two places.
        let b = boxed(4.0, 1.0);
        near(t_at(60.0, b, 0.5, 0.5), 0.5, "the centre");
        near(t_at(60.0, b, 0.0, 0.5), 0.25, "the middle of the left edge");
        near(t_at(60.0, b, 0.5, 1.0), 0.066_987_298_107_780_68, "the middle of the top edge");
        // At 0 and 90 degrees the two layouts agree.
        near(t_at(0.0, b, 0.0, 0.2), 0.0, "0 degrees, the left edge");
        near(t_at(0.0, b, 1.0, 0.8), 1.0, "0 degrees, the right edge");
        near(t_at(90.0, b, 0.2, 1.0), 0.0, "90 degrees, the top edge");
        near(t_at(90.0, b, 0.8, 0.0), 1.0, "90 degrees, the bottom edge");
    }

    #[test]
    fn square_bands_reach_from_corner_to_corner_square_to_the_angle() {
        // Another program's gradient: on a 2 by 1 box at 45 degrees the top-left corner is 0 and the bottom-right 1, and the middle of
        // the top edge a third, as the bands are square to the angle on the page.
        let b = boxed(2.0, 1.0);
        let mut spec = linear(45.0);
        spec.square_bands = true;
        near(t_of(&spec, b, 0.0, 1.0), 0.0, "the top-left corner");
        near(t_of(&spec, b, 1.0, 0.0), 1.0, "the bottom-right corner");
        near(t_of(&spec, b, 0.5, 1.0), 1.0 / 3.0, "the middle of the top edge");
    }

    #[test]
    fn a_box_with_no_extent_one_way_runs_its_stops_over_its_length() {
        // A straight line's stroke box has no height (or only rounding noise): there is no unit square, so the stops run from end to end as before.
        for height in [0.0, 1.0e-13] {
            let b = boxed(2.0, height);
            near(t_at(45.0, b, 0.0, 0.0), 0.0, "the left end");
            near(t_at(45.0, b, 1.0, 0.0), 1.0, "the right end");
        }
    }
}
