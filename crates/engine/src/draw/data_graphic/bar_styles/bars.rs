//! DiaCraft's drawings of Data bar 1 to Data bar 4:
//!
//! * **Data bar 1**: an ochre bar from the left, on a pale track.
//! * **Data bar 2**: a slim rust bar, with its value in big letters beside it.
//! * **Data bar 3**: ten blocks, filled from the left to the value, rounded to the nearest block.
//! * **Data bar 4**: a thin line with a marker that runs from its left end to its right.

use super::super::build::{Part, Share, mark};
use super::{Body, Grows, Pieces, Together};
use crate::draw::decor::Ink;

/// The blocks of Data bar 3.
const BLOCKS: u8 = 10;

pub(super) const ONE: Pieces =
    Pieces { together: Together::One, body: |_| Body::whole(96.0, 14.0), taller: true, parts: one, sized_by: "Callout Width", grows: Grows::Wide };
pub(super) const TWO: Pieces =
    Pieces { together: Together::One, body: |_| Body::whole(72.0, 8.0), taller: false, parts: two, sized_by: "Callout Width", grows: Grows::Wide };
pub(super) const THREE: Pieces =
    Pieces { together: Together::One, body: |_| Body::whole(96.0, 12.0), taller: true, parts: three, sized_by: "Callout Width", grows: Grows::Wide };
pub(super) const FOUR: Pieces =
    Pieces { together: Together::One, body: |_| Body::whole(96.0, 10.0), taller: false, parts: four, sized_by: "Callout Width", grows: Grows::Wide };

fn one(frame: (f64, f64, f64, f64), share: &Share, _: usize) -> Vec<Part> {
    vec![Part::new("track", frame).rectangle().fill(Ink::Mist), Part::new("bar", frame).fill(Ink::Ochre).bar_from_left(share)]
}

fn two(frame: (f64, f64, f64, f64), share: &Share, _: usize) -> Vec<Part> {
    vec![Part::new("track", frame).rectangle().fill(Ink::Fibre), Part::new("bar", frame).fill(Ink::Rust).bar_from_left(share)]
}

fn three((x, y, width, height): (f64, f64, f64, f64), share: &Share, _: usize) -> Vec<Part> {
    let gap = width / 48.0;
    let block = (width - gap * f64::from(BLOCKS - 1)) / f64::from(BLOCKS);
    (1..=BLOCKS)
        .flat_map(|n| {
            let frame = (x + f64::from(n - 1) * (block + gap), y, block, height);
            let piece = |name: String| Part::new(name, frame).rectangle().stroke(Ink::Teal, 0.75);
            // Filled where the value reaches the middle of the block.
            let from = (f64::from(n) - 0.5) / f64::from(BLOCKS);
            [piece(format!("empty1-{n}")).fill(Ink::Paper), piece(format!("fill1-{n}")).fill(Ink::Mist).shown_from(share, from)]
        })
        .collect()
}

fn four(frame: (f64, f64, f64, f64), share: &Share, _: usize) -> Vec<Part> {
    let (_, _, width, height) = frame;
    // The marker is a tenth of the line wide and stays on it from end to end.
    let across = |from: f64| (format!("{}+{}*0.9", mark(from).0, share.reference), from + share.value * 0.9);
    let (left, middle, right) = (across(0.0), across(0.05), across(0.1));
    let diamond = [(left.clone(), mark(0.5)), (middle.clone(), mark(1.0)), (right, mark(0.5)), (middle, mark(0.0)), (left, mark(0.5))];
    vec![
        Part::new("line", frame).line((0.0, height * 0.5), (width, height * 0.5)).stroke(Ink::Black, 1.0),
        Part::new("marker", frame).through(&diamond).fill(Ink::Teal),
    ]
}
