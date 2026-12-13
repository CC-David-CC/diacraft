//! The shapes the words of a Text style stand on, each the whole box of its item.

use super::super::build::Part;
use crate::draw::decor::Ink;

/// How far the middle of a round corner of radius 1 is from each of its sides: 1 less the cosine of 45 degrees.
const CORNER: f64 = 0.292_893_218_813_452_4;

/// A bubble `(width, height)` units: a box with round corners, and a tail `tail` units high under its left half.
pub(super) fn bubble((width, height): (f64, f64), tail: f64) -> Part {
    let foot = height - tail;
    let r = 5.0_f64.min(foot * 0.5).min(width * 0.125);
    let c = r * CORNER;
    Part::new("shape", (0.0, 0.0, width, height))
        .start((r, 0.0))
        .to((width - r, 0.0))
        .arc((width, r), (width - c, c))
        .to((width, foot - r))
        .arc((width - r, foot), (width - c, foot - c))
        .to((width * 0.34, foot))
        .to((width * 0.16, height))
        .to((width * 0.22, foot))
        .to((r, foot))
        .arc((0.0, foot - r), (c, foot - c))
        .to((0.0, r))
        .arc((r, 0.0), (c, c))
}

/// A pill: a box whose two ends are half circles.
pub(super) fn pill((width, height): (f64, f64)) -> Part {
    let r = (height * 0.5).min(width * 0.5);
    Part::new("shape", (0.0, 0.0, width, height))
        .start((r, 0.0))
        .to((width - r, 0.0))
        .arc((width - r, height), (width, height * 0.5))
        .to((r, height))
        .arc((r, 0.0), (0.0, height * 0.5))
}

/// The ellipse that fills the box: a circle where it is as wide as high.
pub(super) fn oval((width, height): (f64, f64)) -> Part {
    Part::new("shape", (0.0, 0.0, width, height)).circle()
}

/// A triangle that stands on the foot of the box, its point at the top.
pub(super) fn triangle((width, height): (f64, f64)) -> Part {
    Part::new("shape", (0.0, 0.0, width, height)).closed(&[(width * 0.5, 0.0), (width, height), (0.0, height)])
}

/// `shape` with the fill and the line its settings ask for.
pub(super) fn painted(shape: Part, filled: bool, outlined: bool) -> Part {
    let shape = if filled { shape.fill(Ink::Mist) } else { shape };
    if outlined { shape.stroke(Ink::Teal, 1.2) } else { shape }
}
