//! Our own figures of the Transmission Paths masters, written from the words of each look in (M18) and the
//! points it records (`facts.rs`). The same builders draw the classic file's masters, several of which are lines (one-dimensional): a figure is drawn about the middle of its
//! box, which on a line is the line itself.

use super::super::kit::{Cv, P};
use super::super::parts;
use crate::stencil::maths::SameMaths;

/// The middle line of the box: from its left side to its right at half its height.
fn middle(c: &Cv) -> (P, P) {
    let y = c.h / 2.0;
    ((0.0, y), (c.w, y))
}

pub(in crate::stencil) fn transmission_path(c: &mut Cv) {
    let (a, b) = middle(c);
    c.line(&[a, b]);
}

/// The size of a mark on a path: a share of the box's smaller side, or of a line's length.
fn mark(c: &Cv) -> f64 {
    if c.ee.one_d() || c.h == 0.0 { c.w * 0.12 } else { c.w.min(c.h) * 0.14 }
}

pub(in crate::stencil) fn line_cable(c: &mut Cv) {
    let (a, b) = middle(c);
    c.line(&[a, b]);
    let (x, y) = ((a.0 + b.0) / 2.0, a.1);
    let k = mark(c);
    let over = c.not_is("SubType", "Overhead");
    c.hidden_when(&over, |c| {
        c.line(&[(x, y - k), (x, y + k)]);
        c.line(&[(x - k * 0.6, y + k), (x + k * 0.6, y + k)]);
    });
    let under = c.not_is("SubType", "Underground");
    c.hidden_when(&under, |c| {
        c.line(&[(x - k, y + k * 0.6), (x - k * 0.2, y + k * 0.6)]);
        c.line(&[(x + k * 0.2, y + k * 0.6), (x + k, y + k * 0.6)]);
    });
    let sea = c.not_is("SubType", "Submarine");
    c.hidden_when(&sea, |c| c.wave((x - k * 1.2, y + k * 0.8), (x + k * 1.2, y + k * 0.8), 1, k * 0.35));
    let loaded = c.not_is("SubType", "Loaded");
    c.hidden_when(&loaded, |c| c.bumps((x - k, y), (x + k, y), 2, 1.0));
    let coax = c.not_is("SubType", "Coaxial");
    c.hidden_when(&coax, |c| c.circle(x, y, k * 0.8));
}

pub(in crate::stencil) fn optical_fiber(c: &mut Cv) {
    let (a, b) = if c.ee.facts.points.len() >= 2 { (c.pt(0), c.pt(1)) } else { middle(c) };
    c.line(&[a, b]);
    let (x, y) = ((a.0 + b.0) / 2.0, a.1);
    let r = mark(c) * 0.6;
    c.circle(x, y + r, r);
    c.line(&[(x - r * 2.0, y + r * 2.0), (x + r * 1.2, y + r * 2.0)]);
}

pub(in crate::stencil) fn cable_group(c: &mut Cv) {
    let n = c.ee.facts.points.len() / 2;
    let mut ys = Vec::new();
    for k in 0..n {
        let (a, b) = (c.pt(k), c.pt(2 * n - 1 - k));
        c.line(&[a, b]);
        ys.push(a.1);
    }
    let (lo, hi) = ys.iter().fold((f64::MAX, f64::MIN), |(l, h), y| (l.min(*y), h.max(*y)));
    let (cx, cy) = (c.w / 2.0, (lo + hi) / 2.0);
    c.ellipse(cx, cy, c.w * 0.1, (hi - lo) / 2.0 + c.h * 0.08);
}

pub(in crate::stencil) fn lead_group(c: &mut Cv) {
    let from = (c.w * 0.25, c.h * 0.5);
    c.line(&[(0.0, from.1), from]);
    for k in 0..c.ee.facts.points.len() {
        let p = c.pt(k);
        c.line(&[from, p]);
    }
}

pub(in crate::stencil) fn line_concentrator(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    c.outline(&[(w * 0.3, h * 0.15), (w * 0.7, h * 0.32), (w * 0.7, h * 0.68), (w * 0.3, h * 0.85)]);
    for k in [0.25, 0.42, 0.58, 0.75] {
        c.line(&[(0.0, h * k), (w * 0.3, h * k)]);
    }
    for k in [0.42, 0.58] {
        c.line(&[(w * 0.7, h * k), (w, h * k)]);
    }
}

/// The broad band of a bus along the line from `a` to `b`, `half` to each side, and its open arrow end at `b`.
fn band(c: &mut Cv, a: P, b: P, half: f64) {
    let f = c.line_frame(a, b);
    let head = half * 1.6;
    let s = f.half - head;
    c.fo(&f, &[(-f.half, -half), (s, -half), (s, -half * 1.8), (f.half, 0.0), (s, half * 1.8), (s, half), (-f.half, half)]);
}

pub(in crate::stencil) fn straight_bus(c: &mut Cv) {
    if c.ee.one_d() {
        let half = (c.w * 0.08).max(0.8);
        band(c, (0.0, 0.0), (c.w, 0.0), half);
    } else {
        band(c, (0.0, c.h / 2.0), (c.w, c.h / 2.0), c.h * 0.22);
    }
}

/// A bus band turning one right angle, from `a` to the corner to `b`, with the arrow end at `b`.
fn elbow(c: &mut Cv, a: P, corner: P, b: P, half: f64) {
    let f1 = c.line_frame(a, corner);
    let f2 = c.line_frame(corner, b);
    let head = half * 1.6;
    let turn = if (f1.u.0 * f2.u.1 - f1.u.1 * f2.u.0) > 0.0 { 1.0 } else { -1.0 };
    let inner = turn;
    let p = |f: &super::super::kit::F, s: f64, t: f64| f.at(s, t);
    let mut out = vec![p(&f1, -f1.half, half * inner), p(&f1, f1.half - half, half * inner)];
    out.push(p(&f2, -f2.half + half, half * inner));
    out.push(p(&f2, f2.half - head, half * inner));
    out.push(p(&f2, f2.half - head, half * 1.8 * inner));
    out.push(p(&f2, f2.half, 0.0));
    out.push(p(&f2, f2.half - head, -half * 1.8 * inner));
    out.push(p(&f2, f2.half - head, -half * inner));
    out.push(p(&f2, -f2.half - half, -half * inner));
    out.push(p(&f1, f1.half + half, -half * inner));
    out.push(p(&f1, -f1.half, -half * inner));
    c.outline(&out);
}

/// An elbow bus of a master that drops in the box of its run: from the begin to the end by way of the box's corner (`corner`).
fn run_elbow(c: &mut Cv, corner: P) {
    let half = (c.unit() * 0.05).max(0.8);
    elbow(c, (0.0, 0.0), corner, (c.w, c.h), half);
}

pub(in crate::stencil) fn elbow_bus_1(c: &mut Cv) {
    if c.of_run {
        run_elbow(c, (c.w, 0.0));
    } else if c.ee.one_d() {
        let (l, y) = (c.w, c.h / 2.0);
        let half = (l * 0.05).max(0.8);
        elbow(c, (0.0, y), (l / 2.0, y + l / 2.0), (l, y), half);
    } else {
        let half = c.h * 0.1;
        elbow(c, (0.0, c.h * 0.65), (c.w * 0.62, c.h * 0.65), (c.w * 0.62, 0.0), half);
    }
}

pub(in crate::stencil) fn elbow_bus_2(c: &mut Cv) {
    if c.of_run {
        run_elbow(c, (0.0, c.h));
    } else if c.ee.one_d() {
        let (l, y) = (c.w, c.h / 2.0);
        let half = (l * 0.05).max(0.8);
        elbow(c, (0.0, y), (l / 2.0, y - l / 2.0), (l, y), half);
    } else {
        let half = c.h * 0.1;
        elbow(c, (0.0, c.h * 0.35), (c.w * 0.62, c.h * 0.35), (c.w * 0.62, c.h), half);
    }
}

pub(in crate::stencil) fn bus_width(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    c.line(&[(0.0, h * 0.5), (w, h * 0.5)]);
    c.line(&[(w * 0.38, h * 0.3), (w * 0.52, h * 0.7)]);
}

/// The lines of a bus: from each of the first half of the points to its partner in the second half (two places alike are one line).
fn bus_lines(c: &mut Cv, turn: bool) {
    let n = c.ee.facts.points.len() / 2;
    let mut drawn: Vec<(P, P)> = Vec::new();
    let r = c.unit() * 0.12;
    for k in 0..n {
        let (a, b) = (c.pt(k), c.pt(k + n));
        if drawn.iter().any(|(p, q)| (p.0 - a.0).abs() + (p.1 - a.1).abs() + (q.0 - b.0).abs() + (q.1 - b.1).abs() < 1e-6) {
            continue;
        }
        drawn.push((a, b));
        if turn {
            let corner = (b.0, a.1);
            let rr = r.min((corner.0 - a.0).abs() * 0.9).min((b.1 - corner.1).abs() * 0.9);
            let sy = if b.1 > a.1 { 1.0 } else { -1.0 };
            let sx = if b.0 > a.0 { 1.0 } else { -1.0 };
            c.line(&[a, (corner.0 - sx * rr, a.1)]);
            c.arc((corner.0 - sx * rr, a.1), (corner.0 - sx * rr * 0.2929, a.1 + sy * rr * 0.2929), (corner.0, a.1 + sy * rr));
            c.line(&[(corner.0, a.1 + sy * rr), b]);
        } else {
            c.line(&[a, b]);
        }
    }
}

pub(in crate::stencil) fn m_2_line_bus(c: &mut Cv) {
    bus_lines(c, false);
}

pub(in crate::stencil) fn m_3_line_bus(c: &mut Cv) {
    bus_lines(c, false);
}

pub(in crate::stencil) fn m_4_line_bus(c: &mut Cv) {
    bus_lines(c, false);
}

pub(in crate::stencil) fn m_8_line_bus(c: &mut Cv) {
    bus_lines(c, false);
}

pub(in crate::stencil) fn m_2_line_bus_elbow(c: &mut Cv) {
    bus_lines(c, true);
}

pub(in crate::stencil) fn m_3_line_bus_elbow(c: &mut Cv) {
    bus_lines(c, true);
}

pub(in crate::stencil) fn m_4_line_bus_elbow(c: &mut Cv) {
    bus_lines(c, true);
}

pub(in crate::stencil) fn m_8_line_bus_elbow(c: &mut Cv) {
    bus_lines(c, true);
}

pub(in crate::stencil) fn terminal(c: &mut Cv) {
    let (cx, cy) = c.mid();
    let p = c.pt(2);
    let r = ((p.0 - cx).same_hypot(p.1 - cy)).max(c.w.min(c.h) * 0.1);
    c.circle(cx, cy, r);
}

pub(in crate::stencil) fn terminal_3_phase(c: &mut Cv) {
    let cy = c.h / 2.0;
    let r = (c.pt(0).1 - cy).abs().max(c.h * 0.1).min(c.w / 7.0);
    for k in 0..3 {
        let x = c.pt(k).0;
        c.circle(x, cy, r);
    }
}

pub(in crate::stencil) fn test_point(c: &mut Cv) {
    let p = c.pt(0);
    let (w, h) = (c.w, c.h);
    let r = if c.ee.one_d() { w * 0.25 } else { h.min(w) * 0.3 };
    let cx = r * 1.1;
    let cy = p.1;
    c.line(&[p, (cx + r, cy)]);
    c.circle(cx, cy, r);
    c.dot(cx, cy, r * 0.25);
}

pub(in crate::stencil) fn label(c: &mut Cv) {
    let p = c.pt(0);
    c.line(&[p, (p.0 - 1.0, p.1 - 1.0)]);
}

pub(in crate::stencil) fn direction_of_flow(c: &mut Cv) {
    let y = c.h / 2.0;
    let x = c.w / 2.0;
    let k = mark(c) * 0.8;
    let right = c.not_is("SubType", "Right");
    c.hidden_when(&right, |c| c.chevron((x + k * 0.5, y), (x - k, y), k, k * 0.6));
    let left = c.not_is("SubType", "Left");
    c.hidden_when(&left, |c| c.chevron((x - k * 0.5, y), (x + k, y), k, k * 0.6));
    let out = c.not_is("SubType", "Outward");
    c.hidden_when(&out, |c| {
        c.chevron((x + k * 1.5, y), (x, y), k, k * 0.6);
        c.chevron((x - k * 1.5, y), (x, y), k, k * 0.6);
    });
    let inward = c.not_is("SubType", "Inward");
    c.hidden_when(&inward, |c| {
        c.chevron((x + k * 0.3, y), (x + k * 2.0, y), k, k * 0.6);
        c.chevron((x - k * 0.3, y), (x - k * 2.0, y), k, k * 0.6);
    });
}

pub(in crate::stencil) fn anticreepage_device(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    c.line(&[(w * 0.15, h * 0.55), (w * 0.85, h * 0.55)]);
    c.line(&[(w * 0.38, h * 0.85), (w * 0.5, h * 0.25), (w * 0.62, h * 0.85)]);
}

pub(in crate::stencil) fn overground_enclosure(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    c.line(&[(w * 0.1, h * 0.72), (w * 0.9, h * 0.72)]);
    c.line(&[(w * 0.1, h * 0.28), (w * 0.9, h * 0.28)]);
    let _ = parts::dashed;
}
