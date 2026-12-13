//! Our own figures of the Composite Assemblies masters, written from the words of each look in (M18) and the
//! points it records (`facts.rs`): amplifier triangles, the repeaters' and converters' squares, rectifiers, and the position and fire parts.

use super::super::kit::{Cv, P, polar};
use super::super::parts;
use crate::stencil::maths::SameMaths;

/// An amplifier triangle from `x0` to `x1` at the height `y`, `half` high each way, pointing right (`right`) or left.
fn amp(c: &mut Cv, x0: f64, x1: f64, y: f64, half: f64, right: bool) {
    let (base, tip) = if right { (x0, x1) } else { (x1, x0) };
    c.outline(&[(base, y - half), (tip, y), (base, y + half)]);
}

/// Leads from the left points to `x0` and from `x1` to the right points, at their heights.
fn side_leads(c: &mut Cv, x0: f64, x1: f64) {
    for k in 0..c.ee.facts.points.len() {
        let p = c.pt(k);
        if p.0 <= x0 && (x0 - p.0) > 1e-6 {
            c.line(&[p, (x0, p.1)]);
        } else if p.0 >= x1 && (p.0 - x1) > 1e-6 {
            c.line(&[p, (x1, p.1)]);
        }
    }
}

pub(in crate::stencil) fn amplifier(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    let (x0, x1) = (w * 0.25, w * 0.75);
    side_leads(c, x0, x1);
    amp(c, x0, x1, h / 2.0, h * 0.4, true);
    let two = c.not_is("Subtype", "Two Line");
    c.hidden_when(&two, |c| {
        c.line(&[(0.0, h * 0.35), (x0, h * 0.35)]);
        c.line(&[(x1 - w * 0.05, h * 0.42), (w, h * 0.35)]);
    });
}

pub(in crate::stencil) fn magnetic_amplifier(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    let (x0, x1) = (w * 0.3, w * 0.7);
    side_leads(c, x0, x1);
    c.rect(x0, h * 0.05, x1, h * 0.95);
    amp(c, x0 + w * 0.04, x1 - w * 0.04, h / 2.0, h * 0.32, true);
    c.bumps((x0 + w * 0.05, h * 0.15), (x0 + w * 0.2, h * 0.15), 2, 1.0);
}

pub(in crate::stencil) fn amplifier_with_bypass(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    let (x0, x1) = (w * 0.3, w * 0.7);
    side_leads(c, x0, x1);
    amp(c, x0, x1, h / 2.0, h * 0.32, true);
    c.line(&[(w * 0.15, h / 2.0), (w * 0.15, h * 0.92), (w * 0.85, h * 0.92), (w * 0.85, h / 2.0)]);
}

pub(in crate::stencil) fn amplifier_external_dc_control(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    let (x0, x1) = (w * 0.25, w * 0.75);
    side_leads(c, x0, x1);
    amp(c, x0, x1, h / 2.0, h * 0.4, true);
    let p = c.pt(1);
    c.line(&[p, (p.0, h * 0.5 - h * 0.4 * (1.0 - (p.0 - x0) / (x1 - x0)))]);
}

pub(in crate::stencil) fn negative_impedance_both_way_amp(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    let (x0, x1) = (w * 0.15, w * 0.85);
    side_leads(c, x0, x1);
    c.rect(x0, h * 0.05, x1, h * 0.95);
    amp(c, w * 0.22, w * 0.48, h / 2.0, h * 0.3, true);
    amp(c, w * 0.52, w * 0.78, h / 2.0, h * 0.3, false);
}

/// The repeater square and its leads.
fn square(c: &mut Cv) -> (f64, f64) {
    let (w, h) = (c.w, c.h);
    let side = h * 0.9;
    let (x0, x1) = ((w - side) / 2.0, (w + side) / 2.0);
    side_leads(c, x0, x1);
    c.rect(x0, h * 0.05, x1, h * 0.95);
    (x0, x1)
}

pub(in crate::stencil) fn m_1_way_repeater(c: &mut Cv) {
    let (x0, x1) = square(c);
    let h = c.h;
    amp(c, x0 + (x1 - x0) * 0.15, x1 - (x1 - x0) * 0.15, h / 2.0, h * 0.3, true);
}

pub(in crate::stencil) fn m_2_way_repeater(c: &mut Cv) {
    let (x0, x1) = square(c);
    let (h, s) = (c.h, x1 - x0);
    amp(c, x0 + s * 0.1, x0 + s * 0.48, h * 0.68, h * 0.17, true);
    amp(c, x0 + s * 0.52, x1 - s * 0.1, h * 0.32, h * 0.17, false);
}

pub(in crate::stencil) fn m_2_way_repeater_bypass(c: &mut Cv) {
    m_2_way_repeater(c);
    let (w, h) = (c.w, c.h);
    c.line(&[(w * 0.1, h / 2.0), (w * 0.1, h * 0.99), (w * 0.9, h * 0.99), (w * 0.9, h / 2.0)]);
}

pub(in crate::stencil) fn m_2_way_repeater_4_wire(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    let (x0, x1) = (w * 0.3, w * 0.7);
    for y in [h * 0.75, h * 0.25] {
        c.line(&[(0.0, y), (x0, y)]);
        c.line(&[(x1, y), (w, y)]);
    }
    c.line(&[(0.0, h * 0.5), (w * 0.12, h * 0.5), (w * 0.12, h * 0.75)]);
    c.line(&[(w, h * 0.5), (w * 0.88, h * 0.5), (w * 0.88, h * 0.25)]);
    amp(c, x0, x1, h * 0.75, h * 0.2, true);
    amp(c, x0, x1, h * 0.25, h * 0.2, false);
}

/// The rectifier square with its diagonal and diode mark, led to points 0 and 1; gives the square.
fn rectifier_square(c: &mut Cv) -> (f64, f64, f64, f64) {
    let (x0, x1) = square(c);
    let (y0, y1) = (c.h * 0.05, c.h * 0.95);
    c.line(&[(x0, y0), (x1, y1)]);
    let s = (x1 - x0) * 0.16;
    let (cx, cy) = (x0 + (x1 - x0) * 0.68, y0 + (y1 - y0) * 0.3);
    c.solid(&[(cx - s, cy - s * 0.8), (cx - s, cy + s * 0.8), (cx + s * 0.4, cy)]);
    c.line(&[(cx + s * 0.4, cy - s * 0.8), (cx + s * 0.4, cy + s * 0.8)]);
    (x0, y0, x1, y1)
}

pub(in crate::stencil) fn rectifier(c: &mut Cv) {
    rectifier_square(c);
}

pub(in crate::stencil) fn controlled_rectifier(c: &mut Cv) {
    let (_, y0, _, _) = rectifier_square(c);
    let p = c.pt(2);
    c.line(&[p, (p.0, y0)]);
}

pub(in crate::stencil) fn bridge_rectifier(c: &mut Cv) {
    let corners: Vec<P> = (0..4).map(|k| c.pt(k)).collect();
    let (cx, cy) = c.mid();
    let inset = |p: P| (cx + (p.0 - cx) * 0.8, cy + (p.1 - cy) * 0.8);
    let d: Vec<P> = corners.iter().map(|p| inset(*p)).collect();
    for k in 0..4 {
        c.line(&[corners[k], d[k]]);
    }
    // Each side a diode pointing from the left-and-bottom corners toward the right-and-top ones.
    for (a, b) in [(d[3], d[2]), (d[0], d[1]), (d[3], d[0]), (d[2], d[1])] {
        let (from, to) = if a.1 > b.1 && a.0 < b.0 { (b, a) } else { (a, b) };
        let f = c.line_frame(from, to);
        let s = f.half * 0.35;
        c.fl(&f, &[(-f.half, 0.0), (-s, 0.0)]);
        c.fl(&f, &[(s, 0.0), (f.half, 0.0)]);
        parts::diode(c, &f, -s, s, s * 0.9);
    }
}

pub(in crate::stencil) fn rectifier_bridge(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    side_leads(c, 0.0, w);
    c.rect(0.0, 0.0, w, h);
    let (cx, cy) = c.mid();
    let r = w.min(h) * 0.35;
    c.outline(&[(cx - r, cy), (cx, cy + r), (cx + r, cy), (cx, cy - r)]);
    let s = r * 0.3;
    c.solid(&[(cx - s, cy - s * 0.7), (cx - s, cy + s * 0.7), (cx + s * 0.5, cy)]);
    c.line(&[(cx + s * 0.5, cy - s * 0.7), (cx + s * 0.5, cy + s * 0.7)]);
}

pub(in crate::stencil) fn converter(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    c.rect(0.0, 0.0, w, h);
    c.line(&[(0.0, 0.0), (w, h)]);
    c.wave((w * 0.12, h * 0.75), (w * 0.42, h * 0.75), 1, h * 0.08);
    c.line(&[(w * 0.58, h * 0.25), (w * 0.88, h * 0.25)]);
}

pub(in crate::stencil) fn demodulator(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    let k = w.min(h) * 0.15;
    c.rect(k, k, w - k, h - k);
    for at in 0..4 {
        let p = c.pt(at);
        let to = (p.0.clamp(k, w - k), p.1.clamp(k, h - k));
        c.line(&[p, to]);
    }
    let (cx, cy) = c.mid();
    let r = w.min(h) * 0.22;
    c.wave((cx - r, cy + r * 0.4), (cx + r, cy + r * 0.4), 1, r * 0.3);
    c.chevron((cx + r * 0.2, cy - r * 0.6), (cx - r, cy - r * 0.6), r * 0.35, r * 0.2);
    c.line(&[(cx - r, cy - r * 0.6), (cx + r * 0.2, cy - r * 0.6)]);
}

pub(in crate::stencil) fn phase_shifter(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    let (cx, cy) = c.mid();
    let r = h * 0.4;
    c.line(&[(0.0, cy), (cx - r, cy)]);
    c.line(&[(cx + r, cy), (w, cy)]);
    c.circle(cx, cy, r);
    c.ellipse(cx, cy, r * 0.25, r * 0.35);
    c.line(&[(cx, cy - r * 0.6), (cx, cy + r * 0.6)]);
    c.arrow((cx - r * 0.9, cy - r * 0.9), (cx + r * 0.9, cy + r * 0.9));
}

pub(in crate::stencil) fn chopper(c: &mut Cv) {
    let (x0, x1) = square(c);
    let h = c.h;
    let p = c.pt(0);
    c.line(&[p, (p.0, h * 0.05)]);
    let (cx, s) = ((x0 + x1) / 2.0, (x1 - x0) * 0.25);
    c.line(&[(x0, h / 2.0), (cx - s, h / 2.0), (cx + s * 0.6, h * 0.72)]);
    c.line(&[(cx + s, h / 2.0), (x1, h / 2.0)]);
    c.zigzag((cx - s * 0.2, h * 0.2), (cx + s * 0.8, h * 0.2), 2, h * 0.05);
}

pub(in crate::stencil) fn network_low_voltage(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    let p = c.pt(0);
    c.rect(w * 0.1, h * 0.1, w * 0.9, h * 0.9);
    c.line(&[p, (w * 0.1, p.1)]);
    c.line(&[(w * 0.3, h * 0.5), (w * 0.7, h * 0.5)]);
    c.line(&[(w * 0.45, h * 0.72), (w * 0.5, h * 0.62), (w * 0.55, h * 0.72)]);
}

pub(in crate::stencil) fn gyro(c: &mut Cv) {
    let (cx, cy) = c.mid();
    let r = c.w.min(c.h) * 0.42;
    for k in 0..c.ee.facts.points.len() {
        let p = c.pt(k);
        let a = (p.1 - cy).same_atan2(p.0 - cx);
        c.line(&[p, (cx + r * a.same_cos(), cy + r * a.same_sin())]);
    }
    c.circle(cx, cy, r);
    c.line(&[(cx, cy - r * 0.7), (cx, cy + r * 0.7)]);
    c.arc_deg((cx, cy), r * 0.45, 200.0, 340.0);
    c.chevron(polar((cx, cy), r * 0.45, 340.0), polar((cx, cy), r * 0.45, 300.0), r * 0.18, r * 0.1);
}

pub(in crate::stencil) fn gyro_2(c: &mut Cv) {
    gyro(c);
    let (cx, cy) = c.mid();
    let r = c.w.min(c.h) * 0.42;
    c.ellipse(cx, cy, r * 0.75, r * 0.3);
}

/// A dial: a circle on the upper part of the box with a pointer, led down to the points at its bottom.
fn dial(c: &mut Cv) -> (P, f64) {
    let (w, h) = (c.w, c.h);
    let r = w * 0.42;
    let o = (w / 2.0, h - r - w * 0.04);
    c.circle(o.0, o.1, r);
    c.arrow(polar(o, r * 0.2, 240.0), polar(o, r * 0.75, 60.0));
    for k in 0..c.ee.facts.points.len() {
        let p = c.pt(k);
        if p.1 < 1e-6 {
            let dx = p.0 - o.0;
            let y = o.1 - (r * r - dx * dx).max(0.0).sqrt();
            c.line(&[p, (p.0, y)]);
        }
    }
    (o, r)
}

pub(in crate::stencil) fn position_indicator_synchro(c: &mut Cv) {
    let (o, r) = dial(c);
    c.circle(o.0, o.1, r * 0.15);
}

pub(in crate::stencil) fn position_indicator_inductor(c: &mut Cv) {
    let (o, r) = dial(c);
    c.bumps((o.0 - r * 0.5, o.1 - r * 0.55), (o.0 + r * 0.5, o.1 - r * 0.55), 3, 1.0);
}

pub(in crate::stencil) fn position_transmitter_dc_resistive(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    let r = w * 0.36;
    let o = (w * 0.45, h * 0.55);
    c.circle(o.0, o.1, r);
    c.arrow(polar(o, r * 0.2, 240.0), polar(o, r * 0.75, 60.0));
    c.zigzag(polar(o, r * 0.55, 200.0), polar(o, r * 0.55, 340.0), 3, r * 0.08);
    for k in 0..c.ee.facts.points.len() {
        let p = c.pt(k);
        let a = (p.1 - o.1).same_atan2(p.0 - o.0);
        c.line(&[p, (o.0 + r * a.same_cos(), o.1 + r * a.same_sin())]);
    }
}

pub(in crate::stencil) fn position_transmitter_inductor(c: &mut Cv) {
    let (o, r) = dial(c);
    c.bumps((o.0 - r * 0.5, o.1 - r * 0.6), (o.0 + r * 0.5, o.1 - r * 0.6), 4, 1.0);
}

/// A squib mark at `at` of radius `r`: a circle with a short starburst.
fn squib(c: &mut Cv, at: P, r: f64) {
    c.circle(at.0, at.1, r);
    for deg in [45.0, 90.0, 135.0] {
        c.line(&[polar(at, r * 1.15, deg), polar(at, r * 1.6, deg)]);
    }
}

pub(in crate::stencil) fn fire_extinguisher_actuator(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    c.rect(0.0, 0.0, w, h);
    for k in 0..c.ee.facts.points.len() {
        let p = c.pt(k);
        c.line(&[p, (0.0, p.1)]);
    }
    squib(c, (w * 0.15, h * 0.45), h * 0.22);
}

pub(in crate::stencil) fn fire_extinguisher_double(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    c.rect(0.0, 0.0, w, h);
    for k in 0..c.ee.facts.points.len() {
        let p = c.pt(k);
        let y = p.1.clamp(0.0, h);
        c.line(&[p, (w * 0.05, p.1), (w * 0.05, y)]);
    }
    squib(c, (w * 0.25, h * 0.45), h * 0.22);
    squib(c, (w * 0.75, h * 0.45), h * 0.22);
}

pub(in crate::stencil) fn heat_source(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    let k = w * 0.15;
    c.rect(k, 0.0, w - k, h);
    for at in 0..c.ee.facts.points.len() {
        let p = c.pt(at);
        let x = if p.0 < w / 2.0 { k } else { w - k };
        c.line(&[p, (x, p.1)]);
    }
    for x in [0.35, 0.5, 0.65] {
        c.wave((w * x, h * 0.15), (w * x, h * 0.85), 1, w * 0.04);
    }
}

pub(in crate::stencil) fn proximity_sensor(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    let (cx, cy) = c.mid();
    c.outline(&[(0.0, cy), (cx, h), (w, cy), (cx, 0.0)]);
    let r = w.min(h) * 0.15;
    c.line(&[(cx - r, cy - r * 0.5), (cx + r, cy - r * 0.5)]);
    c.arc((cx - r, cy), (cx, cy + r), (cx + r, cy));
}
