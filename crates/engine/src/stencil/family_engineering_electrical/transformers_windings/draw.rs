//! Our own figures of the Transformers and Windings masters, written from the words of each look
//! (M18) and the points it records (`facts.rs`): windings are rows of half-loops between their points, cores straight lines beside them.

use super::super::kit::{Cv, P, polar};
use super::super::parts;
use crate::stencil::maths::SameMaths;

/// A winding of `n` half-loops from `a` to `b`, bulging to `side` (1 left of the way, -1 right).
fn winding(c: &mut Cv, a: P, b: P, n: usize, side: f64) {
    c.bumps(a, b, n, side);
}

pub(in crate::stencil) fn transformer(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    let (l0, l1) = (c.pt(3), c.pt(2));
    let (r0, r1) = (c.pt(1), c.pt(0));
    let (xl, xr) = (w * 0.3, w * 0.7);
    c.line(&[l0, (xl, l0.1), (xl, h * 0.15)]);
    c.line(&[l1, (xl, l1.1), (xl, h * 0.85)]);
    winding(c, (xl, h * 0.15), (xl, h * 0.85), 4, -1.0);
    c.line(&[r0, (xr, r0.1), (xr, h * 0.15)]);
    c.line(&[r1, (xr, r1.1), (xr, h * 0.85)]);
    winding(c, (xr, h * 0.15), (xr, h * 0.85), 4, 1.0);
    let core = c.is("SubType", "Air-core");
    c.hidden_when(&core, |c| {
        c.line(&[(w * 0.47, h * 0.1), (w * 0.47, h * 0.9)]);
        c.line(&[(w * 0.53, h * 0.1), (w * 0.53, h * 0.9)]);
    });
}

/// Two overlapping circles between points `a` and `b`; gives their middles and radius.
fn two_circles(c: &mut Cv, a: P, b: P) -> (P, P, f64) {
    let f = c.line_frame(a, b);
    let r = (f.half * 0.42).min(c.across(&f) * 0.8);
    let (c1, c2) = (f.at(-r * 0.6, 0.0), f.at(r * 0.6, 0.0));
    c.circle(c1.0, c1.1, r);
    c.circle(c2.0, c2.1, r);
    c.line(&[a, f.at(-r * 1.6, 0.0)]);
    c.line(&[f.at(r * 1.6, 0.0), b]);
    (c1, c2, r)
}

pub(in crate::stencil) fn transformer_2(c: &mut Cv) {
    let (a, b) = (c.pt(0), c.pt(1));
    two_circles(c, a, b);
}

pub(in crate::stencil) fn adjustable_transformer(c: &mut Cv) {
    let (a, b) = (c.pt(0), c.pt(1));
    let (c1, c2, r) = two_circles(c, a, b);
    let mid = ((c1.0 + c2.0) / 2.0, (c1.1 + c2.1) / 2.0);
    c.arrow(polar(mid, r * 1.6, 225.0), polar(mid, r * 1.6, 45.0));
}

pub(in crate::stencil) fn saturating_transformer(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    for k in [0, 2, 3] {
        let a = c.pt(k);
        c.line(&[a, (w * 0.3, a.1)]);
    }
    winding(c, (w * 0.3, h * 0.17), (w * 0.3, h * 0.83), 4, -1.0);
    for k in [1, 4, 5] {
        let p = c.pt(k);
        c.line(&[p, (w * 0.7, p.1)]);
    }
    winding(c, (w * 0.7, h * 0.17), (w * 0.7, h * 0.83), 4, 1.0);
    c.line(&[(w * 0.47, h * 0.05), (w * 0.47, h * 0.4), (w * 0.53, h * 0.6), (w * 0.53, h * 0.95)]);
    c.line(&[(w * 0.53, h * 0.05), (w * 0.53, h * 0.4)]);
    c.line(&[(w * 0.47, h * 0.6), (w * 0.47, h * 0.95)]);
}

pub(in crate::stencil) fn current_transformer_1(c: &mut Cv) {
    let (a, b) = (c.pt(0), c.pt(1));
    c.line(&[a, b]);
    let m = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
    c.circle(m.0, m.1, c.h * 0.4);
}

pub(in crate::stencil) fn current_transformer_2(c: &mut Cv) {
    let (a, b, s) = (c.pt(0), c.pt(1), c.pt(2));
    let (w, h) = (c.w, c.h);
    c.line(&[a, b]);
    let r = w.min(h) * 0.35;
    let o = (w / 2.0, h / 2.0);
    c.circle(o.0, o.1, r);
    winding(c, (o.0 + r, o.1 - r * 0.6), (o.0 + r, o.1 + r * 0.6), 2, -1.0);
    c.line(&[(o.0 + r, o.1), s]);
}

pub(in crate::stencil) fn current_transformer_3(c: &mut Cv) {
    let (a, b, s) = (c.pt(0), c.pt(1), c.pt(2));
    c.line(&[a, b]);
    let m = ((a.0 + b.0) / 2.0, a.1);
    let r = c.h * 0.3;
    c.circle(m.0, m.1, r);
    c.line(&[(m.0 + r, m.1), (s.0, m.1), s]);
}

pub(in crate::stencil) fn potential_transformer(c: &mut Cv) {
    let (a, b) = (c.pt(0), c.pt(1));
    let (w, h) = (c.w, c.h);
    c.line(&[a, (w * 0.3, a.1)]);
    c.line(&[(w * 0.7, b.1), b]);
    winding(c, (w * 0.3, h * 0.15), (w * 0.3, h * 0.85), 2, -1.0);
    c.line(&[(w * 0.3, a.1), (w * 0.3, h * 0.15)]);
    winding(c, (w * 0.7, h * 0.15), (w * 0.7, h * 0.85), 2, 1.0);
    c.line(&[(w * 0.7, b.1), (w * 0.7, h * 0.15)]);
}

pub(in crate::stencil) fn potential_transformer_2(c: &mut Cv) {
    let (a, b) = (c.pt(1), c.pt(0));
    two_circles(c, a, b);
}

pub(in crate::stencil) fn potential_transformer_3_windings(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    let r = w.min(h) * 0.26;
    let o = (w / 2.0, h / 2.0);
    let centres = [polar(o, r * 0.6, 90.0), polar(o, r * 0.6, 210.0), polar(o, r * 0.6, 330.0)];
    for (k, cc) in centres.iter().enumerate() {
        c.circle(cc.0, cc.1, r);
        let p = c.pt(k);
        let d = (p.0 - cc.0).same_hypot(p.1 - cc.1);
        c.line(&[p, (cc.0 + (p.0 - cc.0) / d * r, cc.1 + (p.1 - cc.1) / d * r)]);
    }
}

pub(in crate::stencil) fn outdoor_metering_device(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    c.rect(w * 0.1, h * 0.1, w * 0.9, h * 0.9);
    c.circle(w * 0.65, h * 0.3, w * 0.12);
    c.circle(w * 0.65, h * 0.68, w * 0.08);
    c.circle(w * 0.65, h * 0.82, w * 0.08);
    for k in 0..4 {
        let p = c.pt(k);
        let to = (p.0.clamp(w * 0.1, w * 0.9), p.1.clamp(h * 0.1, h * 0.9));
        c.line(&[p, to]);
    }
}

pub(in crate::stencil) fn linear_coupler(c: &mut Cv) {
    let (a, b, d) = (c.pt(0), c.pt(1), c.pt(2));
    let (w, h) = (c.w, c.h);
    c.line(&[a, b]);
    winding(c, (w * 0.25, a.1 + h * 0.15), (w * 0.75, a.1 + h * 0.15), 3, 1.0);
    c.line(&[d, (d.0, a.1 + h * 0.15), (w * 0.25, a.1 + h * 0.15)]);
}

pub(in crate::stencil) fn inductor(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    let a = (0.0, 0.0);
    let b = (w, 0.0);
    winding(c, a, b, 4, 1.0);
    c.line(&[c.pt(0), a]);
    c.line(&[c.pt(4), b]);
    let r = w / 8.0;
    let magnetic = c.not_is("Core", "Magnetic");
    c.hidden_when(&magnetic, |c| c.line(&[(0.0, r * 1.5), (w, r * 1.5)]));
    let _ = h;
}

pub(in crate::stencil) fn choke(c: &mut Cv) {
    let (a, b) = (c.pt(0), c.pt(1));
    let (w, h) = (c.w, c.h);
    c.line(&[a, (a.0, h * 0.1)]);
    c.line(&[b, (b.0, h * 0.9)]);
    winding(c, (a.0, h * 0.1), (a.0, h * 0.9), 5, 1.0);
    c.line(&[(w * 0.15, h * 0.1), (w * 0.15, h * 0.9)]);
    c.line(&[(w * 0.08, h * 0.1), (w * 0.08, h * 0.9)]);
}

pub(in crate::stencil) fn coaxial_choke(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    let (l, r) = (c.pt(1), c.pt(4));
    c.line(&[l, r]);
    for (a, b) in [(c.pt(0), c.pt(3)), (c.pt(2), c.pt(5))] {
        let y = (a.1 + h * 0.5) / 2.0;
        let _ = y;
        c.line(&[a, (a.0, h * 0.5)]);
        c.line(&[b, (b.0, h * 0.5)]);
    }
    winding(c, (w * 0.333, h * 0.6), (w * 0.667, h * 0.6), 5, 1.0);
}

pub(in crate::stencil) fn magnetic_core(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    c.line(&[(w * 0.1, h * 0.05), (w * 0.1, h * 0.95)]);
    c.line(&[(w * 0.9, h * 0.05), (w * 0.9, h * 0.95)]);
}

pub(in crate::stencil) fn variometer(c: &mut Cv) {
    let (a, b) = (c.pt(0), c.pt(1));
    let (w, h) = (c.w, c.h);
    winding(c, (w * 0.15, a.1 + h * 0.15), (w * 0.85, a.1 + h * 0.15), 4, 1.0);
    winding(c, (w * 0.15, b.1 - h * 0.15), (w * 0.85, b.1 - h * 0.15), 4, -1.0);
    c.line(&[a, (w * 0.15, a.1), (w * 0.15, a.1 + h * 0.15)]);
    c.line(&[b, (w * 0.15, b.1), (w * 0.15, b.1 - h * 0.15)]);
    c.arrow((w * 0.25, h * 0.1), (w * 0.75, h * 0.9));
}

pub(in crate::stencil) fn transductor(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    let (a, b, d, e) = (c.pt(0), c.pt(1), c.pt(2), c.pt(3));
    winding(c, (w * 0.25, a.1), (w * 0.45, a.1), 2, -1.0);
    winding(c, (w * 0.55, e.1), (w * 0.75, e.1), 2, -1.0);
    c.line(&[a, (w * 0.25, a.1)]);
    c.line(&[(w * 0.75, e.1), e]);
    c.line(&[(w * 0.45, a.1), (w * 0.55, e.1)]);
    c.line(&[(w * 0.1, h * 0.5), (w * 0.9, h * 0.5)]);
    winding(c, (w * 0.35, b.1), (w * 0.65, b.1), 3, 1.0);
    c.line(&[b, (w * 0.35, b.1)]);
    c.line(&[(w * 0.65, d.1), d]);
}

/// A regulator: a circle, two windings inside and an arrow; `turning` draws the arrow round.
fn regulator(c: &mut Cv, windings: usize, turning: bool) {
    let o = c.mid();
    let r = c.w.min(c.h) * 0.42;
    c.circle(o.0, o.1, r);
    for k in 0..c.ee.facts.points.len() {
        let p = c.pt(k);
        let d = (p.0 - o.0).same_hypot(p.1 - o.1);
        if d > r + 1e-6 {
            c.line(&[p, (o.0 + (p.0 - o.0) / d * r, o.1 + (p.1 - o.1) / d * r)]);
        }
    }
    let span = r * 0.5;
    for k in 0..windings {
        let x = o.0 - r * 0.45 + r * 0.9 * k as f64 / (windings.max(2) - 1) as f64;
        winding(c, (x, o.1 - span), (x, o.1 + span), 2, 1.0);
    }
    if turning {
        c.arc_deg(o, r * 0.75, 30.0, 150.0);
        c.chevron(polar(o, r * 0.75, 150.0), polar(o, r * 0.75, 110.0), r * 0.25, r * 0.12);
    } else {
        c.arrow(polar(o, r * 0.85, 225.0), polar(o, r * 0.85, 45.0));
    }
    let _ = parts::dashed;
}

pub(in crate::stencil) fn m_1_phase_induction_voltage_regulator(c: &mut Cv) {
    regulator(c, 2, false);
}

pub(in crate::stencil) fn triplex_induction_voltage_regulator(c: &mut Cv) {
    regulator(c, 3, false);
}

pub(in crate::stencil) fn induction_voltage_regulator(c: &mut Cv) {
    regulator(c, 2, true);
}
