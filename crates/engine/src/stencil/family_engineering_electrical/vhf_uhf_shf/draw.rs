//! Our own figures of the VHF-UHF-SHF masters, written from the words of each look in (M18) and the points it
//! records (`facts.rs`): the reactance squares on a line, tuners and couplers, circles of the ferrite parts, filters, resonators and lasers.

use super::super::kit::{Cv, P, polar};
use super::super::parts;
use crate::stencil::maths::SameMaths;

/// The square on the line between points 0 and 1, its leads; gives its corners.
fn square(c: &mut Cv) -> (f64, f64, f64, f64) {
    let (a, b) = (c.pt(0), c.pt(1));
    let s = (b.0 - a.0) / 2.0 * 0.62;
    let o = ((a.0 + b.0) / 2.0, a.1);
    let q = (o.0 - s, o.1 - s, o.0 + s, o.1 + s);
    c.rect(q.0, q.1, q.2, q.3);
    c.line(&[a, (q.0, a.1)]);
    c.line(&[(q.2, b.1), b]);
    q
}

/// The middle and the half side of a square.
fn centre((x0, y0, x1, y1): (f64, f64, f64, f64)) -> (P, f64) {
    (((x0 + x1) / 2.0, (y0 + y1) / 2.0), (x1 - x0) / 2.0)
}

/// A square across the line: the line runs past it and a stem joins them.
fn shunt(c: &mut Cv) -> (f64, f64, f64, f64) {
    let (a, b) = (c.pt(0), c.pt(1));
    c.line(&[a, b]);
    let s = (b.0 - a.0) / 2.0 * 0.45;
    let o = ((a.0 + b.0) / 2.0, a.1 - s * 1.5);
    c.line(&[(o.0, a.1), (o.0, o.1 + s)]);
    let q = (o.0 - s, o.1 - s, o.0 + s, o.1 + s);
    c.rect(q.0, q.1, q.2, q.3);
    q
}

/// Plates of a capacitor inside a square.
fn plates(c: &mut Cv, (o, s): (P, f64)) {
    c.line(&[(o.0 - s * 0.6, o.1), (o.0 - s * 0.15, o.1)]);
    c.line(&[(o.0 + s * 0.15, o.1), (o.0 + s * 0.6, o.1)]);
    c.line(&[(o.0 - s * 0.15, o.1 - s * 0.5), (o.0 - s * 0.15, o.1 + s * 0.5)]);
    c.line(&[(o.0 + s * 0.15, o.1 - s * 0.5), (o.0 + s * 0.15, o.1 + s * 0.5)]);
}

/// A winding inside a square.
fn coil(c: &mut Cv, (o, s): (P, f64)) {
    c.bumps((o.0 - s * 0.6, o.1 - s * 0.15), (o.0 + s * 0.6, o.1 - s * 0.15), 3, 1.0);
}

/// A resistor mark inside a square.
fn resistor(c: &mut Cv, (o, s): (P, f64)) {
    c.rect(o.0 - s * 0.55, o.1 - s * 0.22, o.0 + s * 0.55, o.1 + s * 0.22);
}

pub(in crate::stencil) fn discontinuity(c: &mut Cv) {
    let q = square(c);
    c.line(&[(q.0, q.1), (q.2, q.3)]);
}

pub(in crate::stencil) fn equivalent_series(c: &mut Cv) {
    let q = square(c);
    let (o, s) = centre(q);
    c.line(&[(o.0 - s * 0.6, o.1), (o.0 + s * 0.6, o.1)]);
    c.line(&[(o.0 - s * 0.3, o.1 + s * 0.3), (o.0 + s * 0.3, o.1 + s * 0.3)]);
}

pub(in crate::stencil) fn capacitive_reactance(c: &mut Cv) {
    let q = square(c);
    plates(c, centre(q));
}

pub(in crate::stencil) fn inductive_reactance(c: &mut Cv) {
    let q = square(c);
    coil(c, centre(q));
}

pub(in crate::stencil) fn resistance(c: &mut Cv) {
    let q = square(c);
    resistor(c, centre(q));
}

pub(in crate::stencil) fn inductance_capacitance(c: &mut Cv) {
    let q = square(c);
    let (o, s) = centre(q);
    coil(c, ((o.0, o.1 + s * 0.4), s * 0.8));
    plates(c, ((o.0, o.1 - s * 0.35), s * 0.8));
}

pub(in crate::stencil) fn equivalent_shunt(c: &mut Cv) {
    let q = shunt(c);
    let (o, s) = centre(q);
    c.line(&[(o.0, o.1 - s * 0.6), (o.0, o.1 + s * 0.6)]);
}

pub(in crate::stencil) fn capacitive_susceptance(c: &mut Cv) {
    let q = shunt(c);
    plates(c, centre(q));
}

pub(in crate::stencil) fn inductive_susceptance(c: &mut Cv) {
    let q = shunt(c);
    coil(c, centre(q));
}

pub(in crate::stencil) fn conductance(c: &mut Cv) {
    let q = shunt(c);
    resistor(c, centre(q));
}

/// A waveguide section between points 0 and 1: two parallel lines; gives its middle and half height.
fn guide(c: &mut Cv) -> (P, f64) {
    let (a, b) = (c.pt(0), c.pt(1));
    let k = (b.0 - a.0) * 0.12;
    c.line(&[(a.0, a.1 + k), (b.0, b.1 + k)]);
    c.line(&[(a.0, a.1 - k), (b.0, b.1 - k)]);
    (((a.0 + b.0) / 2.0, a.1), k)
}

pub(in crate::stencil) fn slide_screw_tuner(c: &mut Cv) {
    let (o, k) = guide(c);
    c.line(&[(o.0, o.1 + k * 3.0), (o.0, o.1)]);
    c.arrow((o.0 - k * 2.0, o.1 + k * 2.2), (o.0 + k * 2.0, o.1 + k * 2.2));
}

pub(in crate::stencil) fn e_h_tuner(c: &mut Cv) {
    let (o, k) = guide(c);
    c.line(&[(o.0 - k, o.1 + k), (o.0 - k, o.1 + k * 3.5)]);
    c.line(&[(o.0 + k, o.1 + k), (o.0 + k, o.1 + k * 3.5)]);
    c.line(&[(o.0 - k * 1.5, o.1 + k * 3.0), (o.0 + k * 1.5, o.1 + k * 3.0)]);
    c.line(&[(o.0 - k, o.1 - k), (o.0 - k, o.1 - k * 3.5)]);
    c.line(&[(o.0 + k, o.1 - k), (o.0 + k, o.1 - k * 3.5)]);
    c.line(&[(o.0 - k * 1.5, o.1 - k * 3.0), (o.0 + k * 1.5, o.1 - k * 3.0)]);
}

pub(in crate::stencil) fn multistub_tuner(c: &mut Cv) {
    let (a, b) = (c.pt(0), c.pt(1));
    c.line(&[a, b]);
    let l = b.0 - a.0;
    for k in [0.25, 0.5, 0.75] {
        let x = a.0 + l * k;
        c.line(&[(x, a.1), (x, a.1 + l * 0.3)]);
        c.line(&[(x - l * 0.05, a.1 + l * 0.3), (x + l * 0.05, a.1 + l * 0.3)]);
    }
}

pub(in crate::stencil) fn directional_coupler(c: &mut Cv) {
    let (a, b, d, e) = (c.pt(0), c.pt(1), c.pt(2), c.pt(3));
    let (w, h) = (c.w, c.h);
    c.line(&[a, b]);
    c.line(&[d, e]);
    c.line(&[(w * 0.35, h), (w * 0.4, h * 0.55), (w * 0.6, h * 0.55), (w * 0.65, h)]);
    c.arrow((w * 0.42, h * 0.3), (w * 0.62, h * 0.3));
}

pub(in crate::stencil) fn balun(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    let (a, b, d) = (c.pt(0), c.pt(1), c.pt(2));
    c.rect(w * 0.25, h * 0.1, w * 0.75, h * 0.9);
    c.line(&[a, (w * 0.25, a.1.min(h * 0.9))]);
    c.circle(w * 0.15, a.1 - h * 0.15, h * 0.1);
    c.line(&[(w * 0.75, b.1.max(h * 0.1)), b]);
    c.line(&[(w * 0.75, d.1.min(h * 0.9)), d]);
}

pub(in crate::stencil) fn line_stretcher(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    let (a, b, d, e) = (c.pt(0), c.pt(1), c.pt(2), c.pt(3));
    c.line(&[a, e]);
    c.line(&[b, d]);
    c.rect(w * 0.35, h * 0.15, w * 0.65, h * 0.85);
    c.arrow((w * 0.4, h * 0.5), (w * 0.6, h * 0.5));
}

/// A circle on the line between points 0 and 1; gives its middle and radius.
fn ring(c: &mut Cv, share: f64) -> (P, f64) {
    let (a, b) = (c.pt(0), c.pt(1));
    let o = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
    let r = c.w.min(c.h) * share;
    c.circle(o.0, o.1, r);
    c.line(&[a, (o.0 - r, a.1)]);
    c.line(&[(o.0 + r, b.1), b]);
    (o, r)
}

pub(in crate::stencil) fn isolator(c: &mut Cv) {
    let (o, r) = ring(c, 0.35);
    c.arrow((o.0 - r * 0.6, o.1), (o.0 + r * 0.6, o.1));
}

pub(in crate::stencil) fn gyrator(c: &mut Cv) {
    let (o, r) = ring(c, 0.35);
    c.arc_deg(o, r * 0.6, 0.0, 180.0);
    c.chevron(polar(o, r * 0.6, 180.0), polar(o, r * 0.6, 140.0), r * 0.25, r * 0.12);
    c.line(&[(o.0 - r * 0.35, o.1 - r * 0.2), (o.0 + r * 0.35, o.1 - r * 0.2)]);
    c.line(&[(o.0 - r * 0.2, o.1 - r * 0.2), (o.0 - r * 0.2, o.1 - r * 0.6)]);
    c.line(&[(o.0 + r * 0.2, o.1 - r * 0.2), (o.0 + r * 0.2, o.1 - r * 0.6)]);
}

/// A circle in the box with each point led to it; gives its middle and radius.
fn ported(c: &mut Cv) -> (P, f64) {
    let o = c.mid();
    let r = c.w.min(c.h) * 0.35;
    c.circle(o.0, o.1, r);
    for k in 0..c.ee.facts.points.len() {
        let p = c.pt(k);
        let d = (p.0 - o.0).same_hypot(p.1 - o.1);
        if d > r + 1e-6 {
            c.line(&[p, (o.0 + (p.0 - o.0) / d * r, o.1 + (p.1 - o.1) / d * r)]);
        }
    }
    (o, r)
}

pub(in crate::stencil) fn circulator_fixed(c: &mut Cv) {
    let (o, r) = ported(c);
    c.arc_deg(o, r * 0.55, 120.0, 400.0 - 40.0);
    c.chevron(polar(o, r * 0.55, 0.0), polar(o, r * 0.55, 320.0), r * 0.25, r * 0.12);
}

pub(in crate::stencil) fn circulator_reversible(c: &mut Cv) {
    let (o, r) = ported(c);
    c.arc_deg(o, r * 0.55, 200.0, 340.0);
    c.chevron(polar(o, r * 0.55, 340.0), polar(o, r * 0.55, 300.0), r * 0.25, r * 0.12);
    c.chevron(polar(o, r * 0.55, 200.0), polar(o, r * 0.55, 240.0), r * 0.25, r * 0.12);
}

/// A phi drawn in strokes about `o`, `s` high.
fn phi(c: &mut Cv, o: P, s: f64) {
    c.ellipse(o.0, o.1, s * 0.3, s * 0.25);
    c.line(&[(o.0, o.1 - s * 0.5), (o.0, o.1 + s * 0.5)]);
}

pub(in crate::stencil) fn phase_shifter(c: &mut Cv) {
    let (o, r) = ring(c, 0.35);
    phi(c, o, r * 1.2);
}

pub(in crate::stencil) fn phase_shifter_matched(c: &mut Cv) {
    let (o, r) = ring(c, 0.35);
    phi(c, o, r * 1.2);
    c.line(&[(o.0 + r * 0.7, o.1 - r * 0.8), (o.0 + r * 0.7, o.1 - r * 1.2)]);
}

pub(in crate::stencil) fn field_polarization_rotator(c: &mut Cv) {
    let (o, r) = ported(c);
    c.arc_deg(o, r * 0.6, 30.0, 150.0);
    c.chevron(polar(o, r * 0.6, 150.0), polar(o, r * 0.6, 110.0), r * 0.25, r * 0.12);
    c.line(&[polar(o, r * 0.5, 225.0), polar(o, r * 0.5, 45.0)]);
}

pub(in crate::stencil) fn field_polarization_amplitude_modulator(c: &mut Cv) {
    let (a, b) = (c.pt(0), c.pt(1));
    let (w, h) = (c.w, c.h);
    c.rect(w * 0.15, h * 0.1, w * 0.85, h * 0.9);
    c.line(&[a, (w * 0.15, a.1)]);
    c.line(&[(w * 0.85, b.1), b]);
    c.line(&[(w * 0.25, h * 0.25), (w * 0.45, h * 0.75)]);
    c.wave((w * 0.55, h * 0.5), (w * 0.78, h * 0.5), 1, h * 0.15);
}

pub(in crate::stencil) fn rotary_joint(c: &mut Cv) {
    let (a, b) = (c.pt(1), c.pt(0));
    let (w, h) = (c.w, c.h);
    let o = (w / 2.0, h / 2.0);
    let r = h * 0.25;
    c.circle(o.0, o.1, r);
    c.line(&[a, (o.0 - r, a.1)]);
    c.line(&[(o.0 + r, b.1), b]);
    c.line(&[(0.0, a.1 + r * 0.6), (o.0 - r, a.1 + r * 0.6)]);
    c.line(&[(o.0 + r, b.1 + r * 0.6), (w, b.1 + r * 0.6)]);
}

pub(in crate::stencil) fn mode_suppressor(c: &mut Cv) {
    let (a, b) = (c.pt(0), c.pt(1));
    let (w, h) = (c.w, c.h);
    c.line(&[a, b]);
    c.line(&[(0.0, h * 0.2), (w, h * 0.2)]);
    c.line(&[(w * 0.45, h * 0.05), (w * 0.55, h * 0.95)]);
    c.line(&[(w * 0.55, h * 0.05), (w * 0.45, h * 0.95)]);
}

/// A square on the line between points 0 and 1 filling most of the box; gives its middle and half side.
fn boxed(c: &mut Cv) -> (P, f64) {
    let (a, b) = (c.pt(0), c.pt(1));
    let s = c.w.min(c.h) * 0.35;
    let o = ((a.0 + b.0) / 2.0, a.1);
    c.rect(o.0 - s, o.1 - s, o.0 + s, o.1 + s);
    c.line(&[a, (o.0 - s, a.1)]);
    c.line(&[(o.0 + s, b.1), b]);
    (o, s)
}

pub(in crate::stencil) fn mode_filter(c: &mut Cv) {
    let (o, s) = boxed(c);
    c.line(&[(o.0 - s * 0.6, o.1 - s * 0.4), (o.0 + s * 0.6, o.1 - s * 0.4)]);
    c.arc((o.0 - s * 0.6, o.1 + s * 0.1), (o.0, o.1 + s * 0.6), (o.0 + s * 0.6, o.1 + s * 0.1));
}

pub(in crate::stencil) fn frequency_filter(c: &mut Cv) {
    let (o, s) = boxed(c);
    for k in [0.45, 0.0, -0.45] {
        c.wave((o.0 - s * 0.6, o.1 + s * k), (o.0 + s * 0.6, o.1 + s * k), 1, s * 0.12);
    }
    c.line(&[(o.0 - s * 0.15, o.1 - s * 0.6), (o.0 + s * 0.15, o.1 - s * 0.3)]);
}

pub(in crate::stencil) fn resonator(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    c.rect(w * 0.2, h * 0.2, w * 0.8, h * 0.8);
    for k in 0..c.ee.facts.points.len() {
        let p = c.pt(k);
        let to = (p.0.clamp(w * 0.2, w * 0.8), p.1.clamp(h * 0.2, h * 0.8));
        if (to.0 - p.0).abs() + (to.1 - p.1).abs() > 1e-6 {
            c.line(&[p, to]);
        } else {
            c.circle(p.0 - w * 0.06, p.1, w * 0.05);
        }
    }
}

pub(in crate::stencil) fn ferrite_bead_ring(c: &mut Cv) {
    let (a, b) = (c.pt(0), c.pt(1));
    c.line(&[a, b]);
    let o = ((a.0 + b.0) / 2.0, a.1);
    c.ellipse(o.0, o.1, (b.0 - a.0) * 0.18, c.h * 0.32);
}

/// A laser's rod (a rectangle) with a light arrow out of its right end; gives the rod's box.
fn rod(c: &mut Cv, x0: f64, y0: f64, x1: f64, y1: f64) {
    c.rect(x0, y0, x1, y1);
    let w = c.w;
    let y = (y0 + y1) / 2.0;
    parts::light(c, (x1, y), (x1 + (w - x1) * 0.8, y), (y1 - y0) * 0.4);
}

pub(in crate::stencil) fn laser_maser(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    for k in 0..4 {
        let p = c.pt(k);
        let to = (p.0.clamp(w * 0.1, w * 0.6), p.1.clamp(h * 0.3, h * 0.7));
        c.line(&[p, (to.0, p.1), to]);
    }
    rod(c, w * 0.1, h * 0.3, w * 0.6, h * 0.7);
}

pub(in crate::stencil) fn ruby_laser(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    rod(c, w * 0.1, h * 0.4, w * 0.55, h * 0.6);
    c.bumps((w * 0.1, h * 0.3), (w * 0.55, h * 0.3), 5, -1.0);
    c.bumps((w * 0.1, h * 0.7), (w * 0.55, h * 0.7), 5, 1.0);
    for k in 0..4 {
        let p = c.pt(k);
        let y = if p.1 > h / 2.0 { h * 0.7 } else { h * 0.3 };
        let x = if p.0 < w / 2.0 { w * 0.1 } else { w * 0.55 };
        c.line(&[p, (x, p.1), (x, y)]);
    }
}
