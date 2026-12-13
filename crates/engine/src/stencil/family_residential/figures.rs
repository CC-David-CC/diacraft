//! DiaCraft's own front views of the panel parts and its own schematic symbols: plain rectangles and straight strokes, drawn here from the sizes the
//! design gives. Nothing is traced or copied from another application's stencil or from a manufacturer's drawing.
//!
//! **Every place is a share of the figure's box**, so a resize (or a page of another drawing scale) moves every line with it. A figure has **one filled section, its outline**:
//! the renderer fills the sections of a shape as one path, so a second filled one would cut a hole. The rest are strokes with no fill, a pen lifted and put down within a
//! section, so that a shape stays within the eight sections a Shapes window tile draws.
//!
//! **An enclosure's spaces** (the places are one contract with the panel rules). With `sx = Width / 3.4` and `sy = Height / (1.2 + 0.52 * Spaces / 2)`: row `r` counts
//! from 0 at the top; an odd space is in the left column, its middle `1.06 sx` from the left edge, an even one in the right column, `2.34 sx`; the middle of row `r` is
//! `(1.06 + 0.52 r) sy` below the top edge. Each space has a slot of 1.08 by 0.48, the size of a single breaker, and its number outside the column.

use crate::stencil::maths::SameMaths;
use crate::stencil::{Flag, OwnedPath, Seg, fh, fw, kit};

/// The width of an enclosure, the height of a row of two spaces, and the room above the first row and below the last, in inches at the default size.
pub(super) const ENCLOSURE_WIDTH: f64 = 3.4;
const PITCH: f64 = 0.52;
const TOP: f64 = 0.8;
const BOTTOM: f64 = 0.4;
/// The middles of the two columns, from the left edge.
const LEFT_COLUMN: f64 = 1.06;
const RIGHT_COLUMN: f64 = 2.34;
/// Half the width and half the height of a slot: a single breaker's.
const SLOT: (f64, f64) = (0.54, 0.24);
/// A digit of a space's number: its width and height, and the gap between two.
const DIGIT: (f64, f64) = (0.07, 0.13);
const DIGIT_GAP: f64 = 0.03;
/// Where the number of a left space ends and that of a right one begins, from the left edge.
const LEFT_NUMBER_END: f64 = 0.44;
const RIGHT_NUMBER_START: f64 = 2.96;

/// A place in inches from the lower left corner of a figure's box.
type P = (f64, f64);
/// One run of the pen: lines from the first place through the others.
type Run = Vec<P>;

/// The height of an enclosure of `spaces` spaces, at the default size.
pub(super) const fn enclosure_height(spaces: u32) -> f64 {
    BOTTOM + TOP + PITCH * (spaces / 2) as f64
}

/// A figure being drawn in a box of `width` by `height` inches.
struct Figure {
    width: f64,
    height: f64,
    paths: Vec<OwnedPath>,
}

impl Figure {
    fn new(width: f64, height: f64) -> Figure {
        Figure { width, height, paths: Vec::new() }
    }

    /// The segments of `runs`, each a pen put down at its first place.
    fn segments(&self, runs: &[Run]) -> Vec<Seg> {
        let mut out = Vec::new();
        for run in runs {
            for (at, (x, y)) in run.iter().enumerate() {
                let (x, y) = (fw(x / self.width), fh(y / self.height));
                out.push(if at == 0 { Seg::Move(x, y) } else { Seg::Line(x, y) });
            }
        }
        out
    }

    /// The figure's outline: the whole box, filled and stroked. The only filled section.
    fn body(&mut self) {
        let run = rect((0.0, 0.0), (self.width, self.height));
        let segs = self.segments(std::slice::from_ref(&run));
        self.paths.push(OwnedPath { fill: true, segs, no_show: Flag::Off, no_line: Flag::Off });
    }

    /// One section of strokes with no fill; nothing for no runs.
    fn strokes(&mut self, runs: &[Run]) {
        if runs.is_empty() {
            return;
        }
        let segs = self.segments(runs);
        self.paths.push(OwnedPath { fill: false, segs, no_show: Flag::Off, no_line: Flag::Off });
    }
}

/// A closed rectangle from its lower left to its upper right corner.
fn rect((x0, y0): P, (x1, y1): P) -> Run {
    vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1), (x0, y0)]
}

/// A closed octagon about `(cx, cy)`, `r` to a flat.
fn octagon((cx, cy): P, r: f64) -> Run {
    let a = r * 0.414_213_562_373_095;
    vec![
        (cx - a, cy + r),
        (cx + a, cy + r),
        (cx + r, cy + a),
        (cx + r, cy - a),
        (cx + a, cy - r),
        (cx - a, cy - r),
        (cx - r, cy - a),
        (cx - r, cy + a),
        (cx - a, cy + r),
    ]
}

/// A screw: a square with a slot across it.
fn screw((cx, cy): P) -> [Run; 2] {
    [rect((cx - 0.05, cy - 0.05), (cx + 0.05, cy + 0.05)), vec![(cx - 0.035, cy), (cx + 0.035, cy)]]
}

/// A toggle: a handle's rectangle from `x0` to `x1` and `y0` to `y1`, with the line across its middle.
fn toggle((x0, y0): P, (x1, y1): P) -> [Run; 2] {
    let middle = (y0 + y1) / 2.0;
    [rect((x0, y0), (x1, y1)), vec![(x0, middle), (x1, middle)]]
}

/// The strokes of a digit on a grid 4 wide and 6 tall, DiaCraft's own.
fn digit_runs(digit: u32) -> &'static [&'static [P]] {
    match digit {
        0 => &[&[(1.0, 0.0), (0.0, 1.0), (0.0, 5.0), (1.0, 6.0), (3.0, 6.0), (4.0, 5.0), (4.0, 1.0), (3.0, 0.0), (1.0, 0.0)]],
        1 => &[&[(1.0, 5.0), (2.0, 6.0), (2.0, 0.0)], &[(1.0, 0.0), (3.0, 0.0)]],
        2 => &[&[(0.0, 5.0), (1.0, 6.0), (3.0, 6.0), (4.0, 5.0), (4.0, 4.0), (0.0, 0.0), (4.0, 0.0)]],
        3 => &[&[(0.0, 6.0), (4.0, 6.0), (2.0, 3.5), (3.0, 3.5), (4.0, 2.5), (4.0, 1.0), (3.0, 0.0), (1.0, 0.0), (0.0, 1.0)]],
        4 => &[&[(3.0, 0.0), (3.0, 6.0), (0.0, 2.0), (4.0, 2.0)]],
        5 => &[&[(4.0, 6.0), (0.0, 6.0), (0.0, 3.5), (3.0, 3.5), (4.0, 2.5), (4.0, 1.0), (3.0, 0.0), (0.0, 0.0)]],
        6 => &[&[(3.5, 6.0), (1.0, 5.0), (0.0, 3.0), (0.0, 1.0), (1.0, 0.0), (3.0, 0.0), (4.0, 1.0), (4.0, 2.5), (3.0, 3.5), (1.0, 3.5), (0.0, 2.5)]],
        7 => &[&[(0.0, 6.0), (4.0, 6.0), (1.5, 0.0)]],
        8 => &[&[
            (1.0, 3.0),
            (0.0, 4.0),
            (0.0, 5.0),
            (1.0, 6.0),
            (3.0, 6.0),
            (4.0, 5.0),
            (4.0, 4.0),
            (3.0, 3.0),
            (1.0, 3.0),
            (0.0, 2.0),
            (0.0, 1.0),
            (1.0, 0.0),
            (3.0, 0.0),
            (4.0, 1.0),
            (4.0, 2.0),
            (3.0, 3.0),
        ]],
        _ => &[&[(0.5, 0.0), (3.0, 1.0), (4.0, 3.0), (4.0, 5.0), (3.0, 6.0), (1.0, 6.0), (0.0, 5.0), (0.0, 3.5), (1.0, 2.5), (3.0, 2.5), (4.0, 3.5)]],
    }
}

/// How wide the number `n` is.
fn number_width(n: u32) -> f64 {
    let digits = n.checked_ilog10().map_or(1, |d| d + 1);
    f64::from(digits) * DIGIT.0 + f64::from(digits.saturating_sub(1)) * DIGIT_GAP
}

/// The runs of the number `n`, from `left`, its digits centred on `middle`.
fn number_runs(n: u32, left: f64, middle: f64) -> Vec<Run> {
    let mut digits = Vec::new();
    let mut rest = n;
    loop {
        digits.push(rest % 10);
        rest /= 10;
        if rest == 0 {
            break;
        }
    }
    let bottom = middle - DIGIT.1 / 2.0;
    let mut out = Vec::new();
    for (at, digit) in digits.iter().rev().enumerate() {
        let x0 = left + at as f64 * (DIGIT.0 + DIGIT_GAP);
        for run in digit_runs(*digit) {
            out.push(run.iter().map(|(x, y)| (x0 + x * DIGIT.0 / 4.0, bottom + y * DIGIT.1 / 6.0)).collect());
        }
    }
    out
}

/// The middle of space `space` (from 1) of an enclosure of the default size, in inches from its lower left corner.
fn space_middle(space: u32, height: f64) -> P {
    let x = if space % 2 == 1 { LEFT_COLUMN } else { RIGHT_COLUMN };
    let row = space.saturating_sub(1) / 2;
    (x, height - (TOP + PITCH / 2.0 + PITCH * f64::from(row)))
}

/// An enclosure of `spaces` spaces: the cabinet, the dead front's edge, the slots, the numbers of the left and right columns, and the main switch, the bus and the bar.
fn enclosure(spaces: u32) -> Vec<OwnedPath> {
    let (width, height) = (ENCLOSURE_WIDTH, enclosure_height(spaces));
    let mut figure = Figure::new(width, height);
    figure.body();
    figure.strokes(&[rect((0.12, 0.12), (width - 0.12, height - 0.12))]);
    let slots: Vec<Run> = (1..=spaces)
        .map(|space| {
            let (x, y) = space_middle(space, height);
            rect((x - SLOT.0, y - SLOT.1), (x + SLOT.0, y + SLOT.1))
        })
        .collect();
    figure.strokes(&slots);
    for first in [1, 2] {
        let numbers: Vec<Run> = (first..=spaces)
            .step_by(2)
            .flat_map(|space| {
                let (_, y) = space_middle(space, height);
                let left = if space % 2 == 1 { LEFT_NUMBER_END - number_width(space) } else { RIGHT_NUMBER_START };
                number_runs(space, left, y)
            })
            .collect();
        figure.strokes(&numbers);
    }
    // The main switch above the first row, the two bus bars between the columns, and the neutral bar below the last row.
    let top = |from_top: f64| height - from_top;
    let mut fittings = vec![rect((1.2, top(0.66)), (2.2, top(0.22)))];
    fittings.extend(toggle((1.55, top(0.58)), (1.85, top(0.30))));
    for x in [1.66, 1.74] {
        fittings.push(vec![(x, top(0.66)), (x, 0.30)]);
    }
    fittings.push(rect((1.0, 0.20), (2.4, 0.30)));
    figure.strokes(&fittings);
    figure.paths
}

pub(super) fn enclosure_8() -> Vec<OwnedPath> {
    enclosure(8)
}

pub(super) fn enclosure_12() -> Vec<OwnedPath> {
    enclosure(12)
}

pub(super) fn enclosure_24() -> Vec<OwnedPath> {
    enclosure(24)
}

/// A single-pole breaker seen from the front: its body, the toggle at one end, two terminal screws at the other; the circuit's name goes between.
pub(super) fn breaker() -> Vec<OwnedPath> {
    let mut figure = Figure::new(1.08, 0.48);
    figure.body();
    let mut face: Vec<Run> = toggle((0.06, 0.09), (0.20, 0.39)).to_vec();
    face.extend(screw((0.98, 0.14)));
    face.extend(screw((0.98, 0.34)));
    figure.strokes(&face);
    figure.paths
}

/// The breaker with a test button: the toggle, a round button and one terminal screw.
pub(super) fn test_button_breaker() -> Vec<OwnedPath> {
    let mut figure = Figure::new(1.08, 0.48);
    figure.body();
    let mut face: Vec<Run> = toggle((0.06, 0.09), (0.20, 0.39)).to_vec();
    face.push(octagon((0.94, 0.32), 0.09));
    face.push(octagon((0.94, 0.32), 0.04));
    face.extend(screw((0.94, 0.11)));
    figure.strokes(&face);
    figure.paths
}

/// The double-pole breaker: two toggles joined by their tie, and a screw for each pole.
pub(super) fn double_pole_breaker() -> Vec<OwnedPath> {
    let mut figure = Figure::new(1.08, 1.0);
    figure.body();
    let mut face: Vec<Run> = toggle((0.06, 0.62), (0.20, 0.90)).to_vec();
    face.extend(toggle((0.06, 0.10), (0.20, 0.38)));
    face.push(rect((0.09, 0.38), (0.17, 0.62)));
    face.extend(screw((0.98, 0.76)));
    face.extend(screw((0.98, 0.24)));
    figure.strokes(&face);
    figure.paths
}

/// A filler plate: a flat plate with a screw at each end.
pub(super) fn filler_plate() -> Vec<OwnedPath> {
    let mut figure = Figure::new(1.08, 0.48);
    figure.body();
    let mut face: Vec<Run> = screw((0.12, 0.24)).to_vec();
    face.extend(screw((0.96, 0.24)));
    figure.strokes(&face);
    figure.paths
}

/// One pole of a schematic breaker on the line at `y` of a symbol `width` wide: a lead from each side, a terminal at the end of each, and the arc of the break over them.
fn pole(width: f64, y: f64) -> Vec<Run> {
    let (left, right, r) = (0.40, 0.80, 0.05);
    let mut out = vec![vec![(0.0, y), (left - r, y)], octagon((left, y), r), octagon((right, y), r), vec![(right + r, y), (width, y)]];
    // The arc from over one terminal to over the other, 0.14 high, as eight lines.
    let (middle, half) = ((left + right) / 2.0, (right - left) / 2.0);
    let arc = (0..=8)
        .map(|i| {
            let angle = std::f64::consts::PI * f64::from(i) / 8.0;
            (middle - half * angle.same_cos(), y + r + 0.14 * angle.same_sin())
        })
        .collect();
    out.push(arc);
    out
}

/// The schematic symbol of a single-pole breaker, in a thin box.
pub(super) fn single_pole_symbol() -> Vec<OwnedPath> {
    let mut figure = Figure::new(1.2, 0.6);
    figure.body();
    figure.strokes(&pole(1.2, 0.30));
    figure.paths
}

/// The schematic symbol of a double-pole breaker: two poles with a dashed tie between them, in a thin box.
pub(super) fn double_pole_symbol() -> Vec<OwnedPath> {
    let mut figure = Figure::new(1.2, 1.0);
    figure.body();
    let mut lines = pole(1.2, 0.72);
    lines.extend(pole(1.2, 0.24));
    for from in [0.45, 0.54, 0.63] {
        lines.push(vec![(0.6, from), (0.6, from + 0.05)]);
    }
    figure.strokes(&lines);
    figure.paths
}

/// A named load: a rounded box.
pub(super) fn load() -> Vec<OwnedPath> {
    kit::rounded_box(0.12)
}

/// The panel directory: a card with an inner edge, inside the margins of its text, so that its tile is a card and not a bare box.
pub(super) fn directory() -> Vec<OwnedPath> {
    let mut figure = Figure::new(3.0, 5.0);
    figure.body();
    figure.strokes(&[rect((0.05, 0.05), (2.95, 4.95))]);
    figure.paths
}
