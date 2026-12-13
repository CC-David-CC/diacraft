//! DiaCraft's drawings of the Progress circle, the Speedometer and the Thermometer:
//!
//! * **Progress circle**: a pale ring filled in teal clockwise from the top.
//! * **Speedometer**: a half dial, pale and filled in rust from its left, with a needle at the value.
//! * **Thermometer**: a tube that a rust column fills from its bulb; one for each value, side by side.

use std::f64::consts::PI;

use super::super::build::{Part, Share};
use super::{Body, Grows, Pieces, Together};
use crate::draw::decor::Ink;
use crate::stencil::number_text;

/// The radii of the ring of the Progress circle, as shares of its box.
const RING: (f64, f64) = (0.5, 0.36);
/// The Speedometer's box, its hub from the left and the top, and the radii of its dial and the length of its needle, in units.
const DIAL: (f64, f64) = (64.0, 48.0);
const HUB: (f64, f64) = (32.0, 30.0);
const DIAL_OUT: f64 = 30.0;
const DIAL_IN: f64 = 21.0;
const NEEDLE: f64 = 26.0;

pub(super) const CIRCLE: Pieces = Pieces {
    together: Together::One,
    body: |_| Body { size: (44.0, 44.0), interior: Some((6.0, 14.0, 32.0, 16.0)) },
    taller: false,
    parts: circle,
    sized_by: "Callout Height",
    grows: Grows::Both,
};
pub(super) const SPEEDOMETER: Pieces = Pieces {
    together: Together::One,
    body: |_| Body { size: DIAL, interior: Some((14.0, 34.0, 36.0, 14.0)) },
    taller: false,
    parts: speedometer,
    sized_by: "Callout Width",
    grows: Grows::Both,
};
pub(super) const THERMOMETER: Pieces = Pieces {
    together: Together::Columns,
    // Words inside stand under the bulb.
    body: |inside| if inside { Body { size: (24.0, 70.0), interior: Some((0.0, 56.0, 24.0, 14.0)) } } else { Body::whole(24.0, 56.0) },
    taller: false,
    parts: thermometer,
    sized_by: "Callout Height",
    grows: Grows::Both,
};

/// A share that is whole, which draws the track behind the share of a value.
fn whole() -> Share {
    Share { reference: "1".to_owned(), value: 1.0, words: false }
}

fn circle(frame: (f64, f64, f64, f64), share: &Share, _: usize) -> Vec<Part> {
    vec![
        Part::new("track", frame).ring_arc(&whole(), RING.0, RING.1).fill(Ink::Mist),
        Part::new("bar", frame).ring_arc(share, RING.0, RING.1).fill(Ink::Teal),
    ]
}

fn speedometer(frame: (f64, f64, f64, f64), share: &Share, _: usize) -> Vec<Part> {
    let (x, y, _, _) = frame;
    // Shares of the box from its left and its foot.
    let centre = (HUB.0 / DIAL.0, 1.0 - HUB.1 / DIAL.1);
    let radius = |units: f64| (units / DIAL.0, units / DIAL.1);
    let (rx, ry) = radius(NEEDLE);
    // The needle turns from the left, at nothing, over the top to the right, at the whole.
    let angle = format!("PI()*(1-{})", share.reference);
    let now = PI * (1.0 - share.value);
    let tip = (
        (format!("{}+{}*COS({angle})", number_text(centre.0), number_text(rx)), centre.0 + rx * now.cos()),
        (format!("{}+{}*SIN({angle})", number_text(centre.1), number_text(ry)), centre.1 + ry * now.sin()),
    );
    let band = |name: &str, of: &Share| Part::new(name, frame).arc_band(of, centre, radius(DIAL_OUT), radius(DIAL_IN), (PI, PI));
    vec![
        band("track", &whole()).fill(Ink::Mist),
        band("bar", share).fill(Ink::Rust),
        Part::new("needle", frame).segment(centre, tip).stroke(Ink::Black, 1.5),
        Part::new("hub", (x + HUB.0 - 3.0, y + HUB.1 - 3.0, 6.0, 6.0)).circle().fill(Ink::Black),
    ]
}

fn thermometer((x, y, _, _): (f64, f64, f64, f64), share: &Share, n: usize) -> Vec<Part> {
    vec![
        Part::new(format!("tube{n}"), (x + 9.0, y, 6.0, 46.0)).rectangle().fill(Ink::Paper).stroke(Ink::Black, 1.0),
        Part::new(format!("fill{n}"), (x + 10.5, y + 3.0, 3.0, 42.0)).fill(Ink::Rust).bar_from_foot(share, 0.0),
        Part::new(format!("bulb{n}"), (x + 5.0, y + 42.0, 14.0, 14.0)).circle().fill(Ink::Rust).stroke(Ink::Black, 1.0),
    ]
}
