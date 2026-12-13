//! Our own figures of the Rotating Equipment and Mechanical Functions masters, written from the words of each look in
//! (M18) and the points it records (`facts.rs`).

use super::super::kit::{Cv, P, polar};
use super::super::parts;
use crate::stencil::maths::SameMaths;

/// The circle filling the box, each point outside it led to it; gives its middle and radius.
fn machine(c: &mut Cv, share: f64) -> (P, f64) {
    let o = c.mid();
    let r = c.w.min(c.h) * share;
    c.circle(o.0, o.1, r);
    let mut seen: Vec<P> = Vec::new();
    for k in 0..c.ee.facts.points.len() {
        let p = c.pt(k);
        if seen.iter().any(|q| (q.0 - p.0).abs() + (q.1 - p.1).abs() < 1e-6) {
            continue;
        }
        seen.push(p);
        let d = (p.0 - o.0).same_hypot(p.1 - o.1);
        if d > r + 1e-6 {
            let a = (p.1 - o.1).same_atan2(p.0 - o.0);
            c.line(&[p, (o.0 + r * a.same_cos(), o.1 + r * a.same_sin())]);
        }
    }
    (o, r)
}

pub(in crate::stencil) fn rotating_machine(c: &mut Cv) {
    let (o, r) = machine(c, 0.48);
    let kind = c.prop("SubType");
    let size = r * 0.7;
    let not = |v: &str| format!("NOT(STRSAME({kind},\"{v}\"))");
    let motor = not("Motor");
    c.hidden_when(&motor, |c| parts::glyph(c, 'M', o, size));
    let generator = not("Generator");
    c.hidden_when(&generator, |c| parts::glyph(c, 'G', o, size));
}

pub(in crate::stencil) fn armature(c: &mut Cv) {
    let (o, r) = (c.mid(), c.w.min(c.h) * 0.32);
    c.circle(o.0, o.1, r);
    for k in [0, 1] {
        let p = c.pt(k);
        let a = (p.1 - o.1).same_atan2(p.0 - o.0);
        let near = (o.0 + r * a.same_cos(), o.1 + r * a.same_sin());
        let far = (o.0 + r * 1.35 * a.same_cos(), o.1 + r * 1.35 * a.same_sin());
        let k2 = r * 0.25;
        let (nx, ny) = (-a.same_sin() * k2, a.same_cos() * k2);
        c.solid(&[(near.0 + nx, near.1 + ny), (far.0 + nx, far.1 + ny), (far.0 - nx, far.1 - ny), (near.0 - nx, near.1 - ny)]);
        c.line(&[far, p]);
    }
}

pub(in crate::stencil) fn brush(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    c.solid(&[(w * 0.1, h * 0.3), (w * 0.9, h * 0.3), (w * 0.9, h * 0.7), (w * 0.1, h * 0.7)]);
}

pub(in crate::stencil) fn field(c: &mut Cv) {
    let (a, b) = (c.pt(0), c.pt(1));
    c.bumps(a, b, 4, 1.0);
}

pub(in crate::stencil) fn permanent_magnet(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    let (a, b) = (c.pt(0), c.pt(1));
    let (x0, x1) = (w * 0.2, w * 0.95);
    c.rect(x0, h * 0.15, x1, h * 0.85);
    c.line(&[a, (x0, a.1)]);
    c.line(&[b, (x0, b.1)]);
    let size = (x1 - x0) * 0.6;
    parts::glyph(c, 'N', ((x0 + x1) / 2.0, h * 0.68), size);
    parts::glyph(c, 'S', ((x0 + x1) / 2.0, h * 0.32), size);
}

pub(in crate::stencil) fn winding_connection(c: &mut Cv) {
    let (o, r) = machine(c, 0.45);
    let kind = c.prop("WType");
    let not = |v: &str| format!("NOT(STRSAME({kind},\"{v}\"))");
    let delta = not("3-phase delta");
    c.hidden_when(&delta, |c| c.outline(&[polar(o, r * 0.55, 90.0), polar(o, r * 0.55, 210.0), polar(o, r * 0.55, 330.0)]));
    let star = format!("NOT({delta})");
    c.hidden_when(&star, |c| {
        for a in [90.0, 210.0, 330.0] {
            c.line(&[o, polar(o, r * 0.55, a)]);
        }
    });
}

pub(in crate::stencil) fn synchro(c: &mut Cv) {
    let (o, r) = machine(c, 0.45);
    parts::letters(c, "TX", o, r * 0.55);
}

pub(in crate::stencil) fn rotation(c: &mut Cv) {
    let o = c.mid();
    let r = c.w.min(c.h) * 0.35;
    c.arc_deg(o, r, 210.0, 330.0 + 180.0 - 180.0 + 0.0);
    c.chevron(polar(o, r, 330.0), polar(o, r, 290.0), r * 0.45, r * 0.25);
}

pub(in crate::stencil) fn gearing(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    let (a, b) = (c.pt(0), c.pt(1));
    let r1 = h * 0.28;
    let c1 = (w * 0.35, a.1 + r1 * 0.2);
    let r2 = (w * 0.65 - c1.0).same_hypot(0.0) - r1;
    let c2 = (c1.0 + r1 + r2.max(h * 0.15), b.1 - r2.max(h * 0.15) * 0.2);
    c.circle(c1.0, c1.1, r1);
    c.circle(c2.0, c2.1, r2.max(h * 0.15));
    c.line(&[a, (c1.0, a.1)]);
    c.line(&[(c2.0, b.1), b]);
}

pub(in crate::stencil) fn brake(c: &mut Cv) {
    let (a, b) = (c.pt(0), c.pt(1));
    let (w, h) = (c.w, c.h.max(1.0));
    c.line(&[a, b]);
    c.rect(w * 0.35, a.1 + h * 0.1, w * 0.65, a.1 + h * 0.7);
}

pub(in crate::stencil) fn clutch(c: &mut Cv) {
    let (a, b) = (c.pt(0), c.pt(1));
    let (w, h) = (c.w, c.h.max(1.0));
    c.line(&[a, (w * 0.45, a.1)]);
    c.line(&[(w * 0.55, b.1), b]);
    c.line(&[(w * 0.45, a.1 - h * 0.8), (w * 0.45, a.1 + h * 0.8)]);
    c.line(&[(w * 0.55, b.1 - h * 0.8), (w * 0.55, b.1 + h * 0.8)]);
}

pub(in crate::stencil) fn clutch_2(c: &mut Cv) {
    let (a, b) = (c.pt(1), c.pt(0));
    let (w, h) = (c.w, c.h);
    c.line(&[a, (w * 0.3, a.1)]);
    c.line(&[(w * 0.7, b.1), b]);
    c.outline(&[(w * 0.3, a.1), (w * 0.47, a.1 + h * 0.35), (w * 0.47, a.1 - h * 0.35)]);
    c.outline(&[(w * 0.7, b.1), (w * 0.53, b.1 + h * 0.35), (w * 0.53, b.1 - h * 0.35)]);
}

pub(in crate::stencil) fn delayed_action(c: &mut Cv) {
    let (a, b) = (c.pt(0), c.pt(1));
    let (w, h) = (c.w, c.h);
    let y = (a.1 + b.1) / 2.0;
    c.line(&[(w * 0.1, y), (w, y)]);
    c.arc((w * 0.45, h * 0.85), (w * 0.15, h * 0.5), (w * 0.45, h * 0.15));
}

pub(in crate::stencil) fn manual_control(c: &mut Cv) {
    let p = c.pt(0);
    let (w, h) = (c.w, c.h);
    c.line(&[p, (w * 0.25, p.1)]);
    c.line(&[(w * 0.25, h * 0.2), (w * 0.25, h * 0.8)]);
}

pub(in crate::stencil) fn blocking_device(c: &mut Cv) {
    let (a, b) = (c.pt(1), c.pt(0));
    let (w, h) = (c.w, c.h);
    c.line(&[a, b]);
    c.line(&[(w * 0.5, a.1 - h * 0.8), (w * 0.5, a.1 + h * 0.8)]);
    c.outline(&[(w * 0.55, a.1 + h * 0.8), (w * 0.62, a.1 + h * 0.8), (w * 0.55, a.1 + h * 0.2)]);
}

pub(in crate::stencil) fn latching_device(c: &mut Cv) {
    let (a, b) = (c.pt(0), c.pt(1));
    let (w, h) = (c.w, c.h);
    c.line(&[a, b]);
    c.line(&[(w * 0.45, a.1), (w * 0.45, a.1 + h * 0.9), (w * 0.55, a.1 + h * 0.9), (w * 0.55, a.1 + h * 0.5)]);
}

pub(in crate::stencil) fn mechanical_interlock(c: &mut Cv) {
    let (a, b) = (c.pt(1), c.pt(0));
    let (w, h) = (c.w, c.h);
    c.line(&[a, b]);
    c.outline(&[(w * 0.4, h * 0.95), (w * 0.5, h * 0.55), (w * 0.6, h * 0.95)]);
    c.line(&[(w * 0.45, h * 0.05), (w * 0.55, h * 0.05)]);
}

pub(in crate::stencil) fn automatic_return(c: &mut Cv) {
    let (a, b) = (c.pt(1), c.pt(0));
    let (w, h) = (c.w, c.h);
    c.line(&[a, b]);
    c.outline(&[(w * 0.55, h * 0.95), (w * 0.45, h * 0.5), (w * 0.55, h * 0.05)]);
}

pub(in crate::stencil) fn detent(c: &mut Cv) {
    let (a, b) = (c.pt(1), c.pt(0));
    let (w, h) = (c.w, c.h);
    c.line(&[a, (w * 0.45, a.1), (w * 0.5, a.1 - h * 0.6), (w * 0.55, a.1), b]);
    c.outline(&[(w * 0.45, a.1 - h * 0.1), (w * 0.55, a.1 - h * 0.1), (w * 0.5, a.1 - h * 0.6)]);
}
