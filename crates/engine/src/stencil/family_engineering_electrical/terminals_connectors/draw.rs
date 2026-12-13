//! Our own figures of the Terminals and Connectors masters, written from the words of each look
//! (M18) and the points it records (`facts.rs`): terminals, jacks and plugs, and the connector shells with their contacts.

use super::super::kit::{Cv, P};
use super::super::parts;
use crate::stencil::maths::SameMaths;

pub(in crate::stencil) fn circuit_terminal(c: &mut Cv) {
    let (o, r) = (c.mid(), c.w.min(c.h) * 0.45);
    c.circle(o.0, o.1, r);
}

pub(in crate::stencil) fn terminal_board(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    c.rect(w * 0.15, 0.0, w * 0.85, h);
    for k in 0..c.ee.facts.points.len() {
        let p = c.pt(k);
        c.circle(p.0, p.1, w * 0.18);
    }
}

pub(in crate::stencil) fn cable_termination(c: &mut Cv) {
    let (a, b) = (c.pt(0), c.pt(1));
    let (w, h) = (c.w, c.h);
    c.line(&[a, (w * 0.4, a.1)]);
    c.outline(&[(w * 0.4, a.1), (w * 0.8, h * 0.9), (w * 0.8, h * 0.1)]);
    c.line(&[(w * 0.8, b.1), b]);
}

/// A male end (an arrowhead) at `at` pointing along +x, `k` long.
fn male(c: &mut Cv, at: P, k: f64) {
    c.outline(&[at, (at.0 - k, at.1 + k * 0.5), (at.0 - k, at.1 - k * 0.5)]);
}

/// A female end (a V opening toward -x) whose point is at `at`.
fn female(c: &mut Cv, at: P, k: f64) {
    c.line(&[(at.0 - k, at.1 + k * 0.6), at, (at.0 - k, at.1 - k * 0.6)]);
}

pub(in crate::stencil) fn m_f_contact(c: &mut Cv) {
    let (a, b) = (c.pt(0), c.pt(1));
    let l = b.0 - a.0;
    let k = l * 0.2;
    c.line(&[a, (a.0 + l * 0.45 - k, a.1)]);
    male(c, (a.0 + l * 0.45, a.1), k);
    female(c, (a.0 + l * 0.65, a.1), k);
    c.line(&[(a.0 + l * 0.65, b.1), b]);
}

pub(in crate::stencil) fn m_f_contact_2(c: &mut Cv) {
    let (a, b) = (c.pt(0), c.pt(1));
    let l = b.0 - a.0;
    let k = l * 0.12;
    c.line(&[a, (a.0 + l * 0.35, a.1)]);
    c.outline(&[(a.0 + l * 0.35, a.1 - k), (a.0 + l * 0.5, a.1 - k), (a.0 + l * 0.5, a.1 + k), (a.0 + l * 0.35, a.1 + k)]);
    c.line(&[(a.0 + l * 0.45, a.1 + k * 1.6), (a.0 + l * 0.6, a.1 + k * 1.6), (a.0 + l * 0.6, a.1 - k * 1.6), (a.0 + l * 0.45, a.1 - k * 1.6)]);
    c.line(&[(a.0 + l * 0.6, b.1), b]);
}

pub(in crate::stencil) fn adapter(c: &mut Cv) {
    let (a, b) = (c.pt(0), c.pt(1));
    let l = b.0 - a.0;
    let k = l * 0.2;
    female(c, (a.0 + k, a.1), k);
    c.line(&[(a.0 + k, a.1), (b.0 - k, b.1)]);
    male(c, b, k);
}

/// The sleeve of a jack: a line along the bottom of the box from its lead, bent up at the far end; gives its far end.
fn sleeve(c: &mut Cv) -> P {
    let (w, h) = (c.w, c.h);
    let p = c.pt(c.ee.facts.points.len() - 1);
    let y = h * 0.2;
    c.line(&[p, (p.0, y), (w * 0.75, y), (w * 0.75, h * 0.35)]);
    (w * 0.75, y)
}

/// A spring from point `at` to the place `tip`, ending in a small hook.
fn spring(c: &mut Cv, at: usize, tip: P) {
    let p = c.pt(at);
    let bend = (c.w * 0.45, p.1);
    c.line(&[p, bend, tip]);
}

pub(in crate::stencil) fn m_2_conductor_jack(c: &mut Cv) {
    sleeve(c);
    let (w, h) = (c.w, c.h);
    spring(c, 0, (w * 0.2, h * 0.35));
}

pub(in crate::stencil) fn m_3_conductor_jack(c: &mut Cv) {
    sleeve(c);
    let (w, h) = (c.w, c.h);
    spring(c, 0, (w * 0.2, h * 0.55));
    spring(c, 1, (w * 0.3, h * 0.3));
}

pub(in crate::stencil) fn m_2_conductor_plug(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    c.rect(w * 0.3, h * 0.2, w * 0.8, h * 0.8);
    c.outline(&[(w * 0.3, h * 0.35), (0.0, h * 0.35), (0.0, h * 0.65), (w * 0.3, h * 0.65)]);
    for k in [0, 1] {
        let p = c.pt(k);
        c.line(&[p, (w * 0.8, p.1.clamp(h * 0.2, h * 0.8))]);
    }
}

pub(in crate::stencil) fn m_3_conductor_plug(c: &mut Cv) {
    m_2_conductor_plug(c);
    let (w, h) = (c.w, c.h);
    c.line(&[(w * 0.15, h * 0.35), (w * 0.15, h * 0.65)]);
}

pub(in crate::stencil) fn normalled_jack(c: &mut Cv) {
    sleeve(c);
    let (w, h) = (c.w, c.h);
    spring(c, 0, (w * 0.2, h * 0.4));
    let n = c.pt(2);
    c.line(&[n, (n.0, h * 0.45), (w * 0.35, h * 0.45)]);
}

pub(in crate::stencil) fn normalled_jacks(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    let (a, b) = (c.pt(0), c.pt(1));
    let (s1, s2) = (c.pt(3), c.pt(2));
    c.line(&[a, (w * 0.3, a.1), (w * 0.42, h * 0.45)]);
    c.line(&[b, (w * 0.7, b.1), (w * 0.58, h * 0.45)]);
    c.line(&[s1, (s1.0, h * 0.1), (w * 0.05, h * 0.1)]);
    c.line(&[s2, (s2.0, h * 0.1), (w * 0.95, h * 0.1)]);
    c.line(&[(w * 0.38, h * 0.5), (w * 0.62, h * 0.5)]);
}

pub(in crate::stencil) fn coaxial_jack_plug(c: &mut Cv) {
    let p = c.pt(0);
    let r = c.h * 0.4;
    c.circle(p.0, p.1, r);
    c.dot(p.0, p.1, r * 0.2);
    c.line(&[(0.0, p.1), (p.0 - r, p.1)]);
}

pub(in crate::stencil) fn shielded_jack_plug(c: &mut Cv) {
    let p = c.pt(0);
    let r = c.h * 0.4;
    let (x0, y0, x1, y1) = (p.0 - r, p.1 - r, p.0 + r, p.1 + r);
    for (a, b) in [((x0, y0), (x1, y0)), ((x1, y0), (x1, y1)), ((x1, y1), (x0, y1)), ((x0, y1), (x0, y0))] {
        parts::dashed(c, a, b, 3);
    }
    c.dot(p.0, p.1, r * 0.2);
    c.line(&[(0.0, p.1), (x0, p.1)]);
}

pub(in crate::stencil) fn coaxial_outside_conductor(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    let (a, b) = (c.pt(0), c.pt(1));
    c.line(&[(w * 0.95, h * 0.1), (w * 0.05, h * 0.1), (w * 0.05, h * 0.65), (w * 0.95, h * 0.65)]);
    c.line(&[a, (w * 0.05, a.1)]);
    c.line(&[(w * 0.95, b.1), b]);
}

pub(in crate::stencil) fn coaxial_center_conductor(c: &mut Cv) {
    let (a, b) = (c.pt(0), c.pt(1));
    let (w, h) = (c.w, c.h);
    c.line(&[a, b]);
    c.line(&[(w * 0.5, a.1), (w * 0.5, h * 0.35)]);
    c.dot(w * 0.5, h * 0.35, h * 0.06);
}

/// A connector shell (a trapezoid with round corners) about the middle, with `rows` rows of `per_row` pin dots.
fn d_shell(c: &mut Cv, per_row: usize) {
    let (w, h) = (c.w, c.h);
    let k = h * 0.12;
    c.outline(&[(w * 0.05, h * 0.9), (w * 0.95, h * 0.9), (w * 0.88, h * 0.1), (w * 0.12, h * 0.1)]);
    for (row, n, y) in [(0, per_row, 0.65), (1, per_row - 1, 0.35)] {
        let _ = row;
        for i in 0..n {
            let x = w * (0.18 + 0.64 * (i as f64 + if n < per_row { 0.5 } else { 0.0 }) / (per_row - 1) as f64);
            c.circle(x, h * y, k * 0.6);
        }
    }
}

pub(in crate::stencil) fn large_d_connector(c: &mut Cv) {
    d_shell(c, 9);
}

pub(in crate::stencil) fn small_d_connector(c: &mut Cv) {
    d_shell(c, 5);
}

pub(in crate::stencil) fn c_header_connector(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    c.rect(w * 0.05, h * 0.15, w * 0.95, h * 0.85);
    for i in 0..8 {
        let x = w * (0.12 + 0.76 * f64::from(i) / 7.0);
        c.circle(x, h * 0.5, h * 0.07);
    }
}

pub(in crate::stencil) fn ac_out(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    c.rect(0.0, 0.0, w, h);
    for k in [0, 2] {
        let p = c.pt(k);
        c.rect(p.0 - w * 0.025, p.1 - h * 0.15, p.0 + w * 0.025, p.1 + h * 0.15);
    }
    let e = c.pt(1);
    c.circle(e.0, e.1, h * 0.1);
}

/// A shell and contact marks between the points: the round shell or the box, and `n` small contacts.
fn shell(c: &mut Cv, round: bool, n: usize) {
    let (w, h) = (c.w, c.h);
    let o = c.mid();
    let r = w.min(h) * 0.4;
    if round {
        c.circle(o.0, o.1, r);
    } else {
        c.rect(o.0 - w * 0.4, o.1 - h * 0.3, o.0 + w * 0.4, o.1 + h * 0.3);
    }
    for k in 0..n {
        let a = 90.0 + 360.0 * k as f64 / n as f64;
        let at = if n == 2 { (o.0 + if k == 0 { -r * 0.4 } else { r * 0.4 }, o.1) } else { super::super::kit::polar(o, r * 0.45, a) };
        c.circle(at.0, at.1, r * 0.12);
    }
    for k in 0..c.ee.facts.points.len() {
        let p = c.pt(k);
        let d = (p.0 - o.0).same_hypot(p.1 - o.1);
        if d > r {
            let to = (o.0 + (p.0 - o.0) / d * r, o.1 + (p.1 - o.1) / d * r);
            c.line(&[p, to]);
        }
    }
}

pub(in crate::stencil) fn f_m_2_conductor_1(c: &mut Cv) {
    shell(c, false, 2);
}

pub(in crate::stencil) fn f_m_2_conductor_2(c: &mut Cv) {
    shell(c, true, 2);
}

pub(in crate::stencil) fn f_m_2_conductor_3(c: &mut Cv) {
    shell(c, false, 2);
}

pub(in crate::stencil) fn f_m_3_conductor_1(c: &mut Cv) {
    shell(c, false, 3);
}

pub(in crate::stencil) fn f_m_3_conductor_2(c: &mut Cv) {
    shell(c, true, 3);
}

pub(in crate::stencil) fn f_m_3_conductor_3(c: &mut Cv) {
    shell(c, true, 3);
    let o = c.mid();
    let r = c.w.min(c.h) * 0.18;
    c.outline(&[super::super::kit::polar(o, r, 90.0), super::super::kit::polar(o, r, 210.0), super::super::kit::polar(o, r, 330.0)]);
}

pub(in crate::stencil) fn f_m_3_conductor_4(c: &mut Cv) {
    shell(c, false, 3);
    let (w, h) = (c.w, c.h);
    c.rect(w * 0.45, h * 0.8, w * 0.55, h * 0.9);
}

pub(in crate::stencil) fn f_m_3_conductor_5(c: &mut Cv) {
    shell(c, false, 3);
}
