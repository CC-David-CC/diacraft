//! What a writer needs that has soft masks and pictures and no blur of its own (a PDF): the box recorded steps can ink, and their
//! blur as pixels.
//!
//! The writer records what is drawn inside a blur ([`crate::Recorder`]), asks where it can ink ([`ink_bounds`]), makes the part of that it
//! wants as pixels ([`blurred_pixels`], at its own density) and places them. The pixels are the ones the canvas would make: the same
//! rasteriser and the same Gaussian.

use std::f64::consts::SQRT_2;

use kurbo::{Affine, Cap, Join, Rect, Stroke};
use vello_cpu::Pixmap;

use crate::canvas::Canvas;
use crate::record::{Node, Op, replay};
use crate::target::Target as _;

/// How far a stroke reaches from its path, in the units of its width: half of it, and more at a mitre (up to its limit) or a square cap.
fn reach_of(stroke: &Stroke) -> f64 {
    let mitre = if stroke.join == Join::Miter { stroke.miter_limit.max(1.0) } else { 1.0 };
    let cap = if stroke.start_cap == Cap::Square || stroke.end_cap == Cap::Square { SQRT_2 } else { 1.0 };
    stroke.width.abs() / 2.0 * mitre.max(cap)
}

/// The box of what `nodes` can ink, seen through `to_px` (paper inches to whatever units are wanted): the paths, strokes and pictures
/// themselves, a clip's no farther than the clip, a blur's with its three deviations, a layer's content within the layer. It has none of the
/// slop of anti-aliasing the boxes of the steps have. `None` when nothing is inked, or no part of it is a number.
pub fn ink_bounds(nodes: &[Node], to_px: Affine) -> Option<Rect> {
    let boxes = nodes.iter().filter_map(|node| match &node.op {
        Op::Fill { path, .. } | Op::FillWithPaintTransform { path, .. } => Some(to_px.transform_rect_bbox(path.control_box())),
        Op::Stroke { path, stroke, .. } => {
            let reach = reach_of(stroke);
            Some(to_px.transform_rect_bbox(path.control_box().inflate(reach, reach)))
        }
        Op::Image { image, place } => {
            let pixels = Rect::new(0.0, 0.0, f64::from(image.width()), f64::from(image.height()));
            Some((to_px * *place).transform_rect_bbox(pixels))
        }
        Op::Transform { transform, inner } => ink_bounds(inner, to_px * *transform),
        Op::Clip { path, inner } => ink_bounds(inner, to_px).map(|r| r.intersect(to_px.transform_rect_bbox(path.control_box()))),
        Op::Blur { sigma, inner } => {
            let [a, b, c, d, ..] = to_px.as_coeffs();
            let reach = 3.0 * sigma.abs() * a.hypot(b).max(c.hypot(d));
            ink_bounds(inner, to_px).map(|r| r.inflate(reach, reach))
        }
        Op::Masked { layer, content, .. } => ink_bounds(content, to_px).map(|r| r.intersect(to_px.transform_rect_bbox(layer.area))),
    });
    boxes.filter(|r| r.x0.is_finite() && r.y0.is_finite() && r.x1.is_finite() && r.y1.is_finite()).reduce(|a, b| a.union(b))
}

/// `nodes` blurred by `sigma` paper inches and drawn as `width` by `height` pixels, seen through `to_px` (paper inches to those pixels):
/// premultiplied RGBA, y down. What lies past the pixels still blurs into them.
pub fn blurred_pixels(nodes: &[Node], sigma: f64, to_px: Affine, width: u16, height: u16) -> Pixmap {
    let mut canvas = Canvas::new(width, height, to_px);
    canvas.blurred(sigma, |c| replay(nodes, c));
    canvas.finish_rows(height)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use diacraft_color::Rgba;
    use kurbo::Shape as _;

    use super::*;
    use crate::record::Recorder;
    use crate::target::Paint;

    fn black() -> Paint {
        Paint::Solid(Rgba::BLACK)
    }

    #[test]
    fn the_ink_of_a_fill_and_a_round_stroke_is_their_box_and_half_the_width() {
        let mut recorder = Recorder::new(1, 1, Affine::IDENTITY);
        let square = Rect::new(10.0, 10.0, 20.0, 20.0).to_path(0.1);
        recorder.fill(&square, &black(), false);
        assert_eq!(ink_bounds(&recorder.finish().nodes, Affine::scale(2.0)), Some(Rect::new(20.0, 20.0, 40.0, 40.0)));
        let mut recorder = Recorder::new(1, 1, Affine::IDENTITY);
        recorder.stroke(&square, &Stroke::new(4.0).with_join(Join::Round).with_caps(Cap::Round), &black());
        assert_eq!(ink_bounds(&recorder.finish().nodes, Affine::IDENTITY), Some(Rect::new(8.0, 8.0, 22.0, 22.0)));
        assert_eq!(ink_bounds(&[], Affine::IDENTITY), None);
    }

    #[test]
    fn a_blur_as_pixels_is_half_covered_at_the_edge_and_blurs_in_what_lies_past_the_pixels() {
        // A square from -10 to 10 each way, blurred by 2, seen in 10 by 1 pixels from x = 5: pixel 5 is at the right edge.
        let mut recorder = Recorder::new(1, 1, Affine::IDENTITY);
        recorder.fill(&Rect::new(-10.0, -10.0, 10.0, 10.0).to_path(0.1), &black(), false);
        let nodes = recorder.finish().nodes;
        let pixels = blurred_pixels(&nodes, 2.0, Affine::translate((-5.0, 0.0)), 10, 1);
        let alpha: Vec<u8> = pixels.data_as_u8_slice().chunks(4).map(|p| p[3]).collect();
        assert!(alpha[0] > 240, "5 inside the edge, with what is left of the pixels blurred in: {alpha:?}");
        assert!((i32::from(alpha[4]) + i32::from(alpha[5]) - 255).abs() < 16, "half covered at the edge: {alpha:?}");
        assert!(alpha[9] < 16, "{alpha:?}");
    }
}
