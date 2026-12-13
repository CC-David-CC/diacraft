//! Our own figures of the Semiconductors and Electron Tubes masters, written from the words of each look in
//! (M18) and the points it records (`facts.rs`). A case circle shows while the master's Envelope row reads
//! Visible, and a transistor's arrow follows its Type or Channel row where it has one.

use super::super::kit::{Cv, F, P};
use super::super::parts;
use crate::stencil::maths::SameMaths;

/// The diode's sizes on its line: its half length along and its half height across.
fn sizes(c: &Cv, f: &F) -> (f64, f64) {
    let a = (f.half * 0.3).min(c.across(f) * 0.6);
    (a, a)
}

/// A diode between connection points 0 and 1, with its case; gives the frame and its sizes.
fn diode_between(c: &mut Cv, a: usize, b: usize) -> (F, f64, f64) {
    let f = c.between(a, b);
    let (s, h) = sizes(c, &f);
    c.leads(&f, s);
    parts::diode(c, &f, -s, s, h);
    let r = (f.half * 0.72).min(c.across(&f));
    parts::envelope(c, f.o, r);
    (f, s, h)
}

pub(in crate::stencil) fn diode(c: &mut Cv) {
    diode_between(c, 0, 1);
}

pub(in crate::stencil) fn photodiode(c: &mut Cv) {
    let (f, s, h) = diode_between(c, 0, 1);
    let out = c.not_is("SubType", "Light emitting");
    let k = h * 1.1;
    c.hidden_when(&out, |c| parts::light(c, f.at(0.0, h * 1.3), f.at(s * 1.2, h * 1.3 + k * 1.4), k * 0.55));
    let toward = c.is("SubType", "Light emitting");
    c.hidden_when(&toward, |c| parts::light(c, f.at(s * 1.2, h * 1.3 + k * 1.4), f.at(0.0, h * 1.3), k * 0.55));
}

pub(in crate::stencil) fn breakdown_diode(c: &mut Cv) {
    let (f, s, h) = diode_between(c, 0, 1);
    c.fl(&f, &[(s - h * 0.35, h * 1.15), (s, h)]);
    c.fl(&f, &[(s, -h), (s + h * 0.35, -h * 1.15)]);
}

pub(in crate::stencil) fn tunnel_diode(c: &mut Cv) {
    let (f, s, h) = diode_between(c, 0, 1);
    c.fl(&f, &[(s - h * 0.4, h), (s, h)]);
    c.fl(&f, &[(s - h * 0.4, -h), (s, -h)]);
}

pub(in crate::stencil) fn backward_diode(c: &mut Cv) {
    let (f, s, h) = diode_between(c, 0, 1);
    c.fl(&f, &[(s - h * 0.4, h), (s, h)]);
}

pub(in crate::stencil) fn varactor(c: &mut Cv) {
    let (f, s, h) = diode_between(c, 0, 1);
    let g = h * 0.35;
    c.fl(&f, &[(s + g, -h), (s + g, h)]);
}

pub(in crate::stencil) fn schottky_diode(c: &mut Cv) {
    let (f, s, h) = diode_between(c, 0, 1);
    let k = h * 0.3;
    c.fl(&f, &[(s, h), (s + k, h), (s + k, h - k)]);
    c.fl(&f, &[(s, -h), (s - k, -h), (s - k, -h + k)]);
}

pub(in crate::stencil) fn constant_current_diode(c: &mut Cv) {
    let (f, s, h) = diode_between(c, 0, 1);
    c.fl(&f, &[(-s - h * 0.3, -h), (-s - h * 0.3, h)]);
}

pub(in crate::stencil) fn step_recovery_diode(c: &mut Cv) {
    let (f, s, h) = diode_between(c, 0, 1);
    let k = h * 0.35;
    c.fl(&f, &[(s + k, -h * 0.9), (s + k, -h * 0.3), (s + k * 2.2, -h * 0.3), (s + k * 2.2, h * 0.3)]);
}

pub(in crate::stencil) fn pin_diode(c: &mut Cv) {
    let (f, s, h) = diode_between(c, 0, 1);
    let _ = s;
    c.fl(&f, &[(0.0, -h * 1.2), (0.0, h * 1.2)]);
}

pub(in crate::stencil) fn four_layer_diode(c: &mut Cv) {
    let (f, s, h) = diode_between(c, 0, 1);
    c.fl(&f, &[(-s, -h), (-s, h)]);
}

pub(in crate::stencil) fn diac(c: &mut Cv) {
    let f = c.between(0, 1);
    let (s, h) = sizes(c, &f);
    c.leads(&f, s);
    c.fl(&f, &[(-s, -h * 1.9), (-s, h * 1.9)]);
    c.fl(&f, &[(s, -h * 1.9), (s, h * 1.9)]);
    c.fs(&f, &[(-s, h * 0.1), (-s, h * 1.8), (s, h * 0.95)]);
    c.fs(&f, &[(s, -h * 0.1), (s, -h * 1.8), (-s, -h * 0.95)]);
    let r = (f.half * 0.72).min(c.across(&f));
    parts::envelope(c, f.o, r);
}

/// A bipolar transistor: the base bar at `x`, the base lead from point `base`, the collector from point `col` and the emitter from point `emi`, whose arrow points out for NPN.
fn bipolar_at(c: &mut Cv, base: usize, col: usize, emi: usize, x: f64) -> (P, P) {
    let (b, k, e) = (c.pt(base), c.pt(col), c.pt(emi));
    let mid = (k.1 + e.1) / 2.0;
    let half = (k.1 - e.1).abs() * 0.18;
    let bar = c.w * 0.02;
    c.solid(&[(x - bar, mid - half), (x + bar, mid - half), (x + bar, mid + half), (x - bar, mid + half)]);
    c.line(&[b, (x - bar, b.1.clamp(mid - half, mid + half))]);
    let kc = (k.0, mid + (k.1 - mid) * 0.45);
    let ec = (e.0, mid + (e.1 - mid) * 0.45);
    c.line(&[(x + bar, mid + half * 0.5), kc, k]);
    c.line(&[(x + bar, mid - half * 0.5), ec, e]);
    ((x + bar, mid - half * 0.5), ec)
}

/// The emitter's arrow on the line from the bar to the emitter's bend: out (NPN) or in (PNP), each shown while the Type row reads it.
fn emitter_arrow(c: &mut Cv, from: P, to: P, row: &str, npn: &str, pnp: &str) {
    let l = (to.0 - from.0).same_hypot(to.1 - from.1);
    let len = l * 0.35;
    let f = c.line_frame(from, to);
    let half = len * 0.45;
    let out = c.not_is(row, npn);
    c.fs_when(&out, &f, &[(f.half, 0.0), (f.half - len, half), (f.half - len, -half)]);
    let inward = c.not_is(row, pnp);
    c.fs_when(&inward, &f, &[(-f.half * 0.1, 0.0), (-f.half * 0.1 + len, half), (-f.half * 0.1 + len, -half)]);
}

pub(in crate::stencil) fn bipolar(c: &mut Cv) {
    let x = c.w * 0.45;
    let (from, to) = bipolar_at(c, 1, 0, 2, x);
    emitter_arrow(c, from, to, "Type", "NPN", "PNP");
    let (cx, cy) = (c.w * 0.55, c.h * 0.5);
    parts::envelope(c, (cx, cy), c.w.min(c.h) * 0.4);
}

pub(in crate::stencil) fn darlington(c: &mut Cv) {
    let (b, k, e) = (c.pt(1), c.pt(0), c.pt(2));
    let (x1, x2) = (c.w * 0.28, c.w * 0.55);
    let bar = c.w * 0.02;
    let (h1, h2) = (c.h * 0.12, c.h * 0.16);
    let (y1, y2) = (c.h * 0.6, c.h * 0.4);
    c.solid(&[(x1 - bar, y1 - h1), (x1 + bar, y1 - h1), (x1 + bar, y1 + h1), (x1 - bar, y1 + h1)]);
    c.solid(&[(x2 - bar, y2 - h2), (x2 + bar, y2 - h2), (x2 + bar, y2 + h2), (x2 - bar, y2 + h2)]);
    c.line(&[b, (x1 - bar, b.1.clamp(y1 - h1, y1 + h1))]);
    c.line(&[(x1 + bar, y1 + h1 * 0.5), (k.0, y1 + h1 * 1.6), k]);
    c.line(&[(x1 + bar, y1 - h1 * 0.5), (x2 - bar, y2)]);
    c.line(&[(x2 + bar, y2 + h2 * 0.5), (k.0, y1 + h1 * 1.6)]);
    let bend = (e.0, y2 - h2 * 1.6);
    c.line(&[(x2 + bar, y2 - h2 * 0.5), bend, e]);
    emitter_arrow(c, (x2 + bar, y2 - h2 * 0.5), bend, "Type", "NPN", "PNP");
    parts::envelope(c, (c.w * 0.5, c.h * 0.5), c.w.min(c.h) * 0.44);
}

pub(in crate::stencil) fn dual_emitter_transistor(c: &mut Cv) {
    let (k, b, e1, e2) = (c.pt(3), c.pt(1), c.pt(2), c.pt(0));
    let x = c.w * 0.3;
    let (mid, half) = (c.h * 0.5, c.h * 0.2);
    let bar = c.w * 0.02;
    c.solid(&[(x - bar, mid - half), (x + bar, mid - half), (x + bar, mid + half), (x - bar, mid + half)]);
    c.line(&[b, (0.0, mid), (x - bar, mid)]);
    c.line(&[(x + bar, mid + half * 0.5), (k.0, mid + half * 1.6), k]);
    let bend1 = (x + c.w * 0.2, mid - half * 1.5);
    c.line(&[(x + bar, mid - half * 0.3), bend1, (bend1.0, e1.1), e1]);
    let bend2 = (x + c.w * 0.45, mid - half * 0.9);
    c.line(&[(x + bar, mid - half * 0.7), bend2, (e2.0, bend2.1.min(e2.1 + c.h * 0.05)), e2]);
    emitter_arrow(c, (x + bar, mid - half * 0.3), bend1, "Type", "NPN", "PNP");
    emitter_arrow(c, (x + bar, mid - half * 0.7), bend2, "Type", "NPN", "PNP");
    parts::envelope(c, (c.w * 0.5, c.h * 0.5), c.w.min(c.h) * 0.45);
}

pub(in crate::stencil) fn transverse(c: &mut Cv) {
    let x = c.w * 0.45;
    let (from, to) = bipolar_at(c, 1, 0, 3, x);
    emitter_arrow(c, from, to, "Type", "NPN", "PNP");
    let b2 = c.pt(2);
    let bar = c.w * 0.02;
    c.line(&[b2, (c.w * 0.25, b2.1), (c.w * 0.25, c.h * 0.3), (x - bar, c.h * 0.42)]);
    parts::envelope(c, (c.w * 0.55, c.h * 0.5), c.w.min(c.h) * 0.4);
}

pub(in crate::stencil) fn ohmic(c: &mut Cv) {
    let x = c.w * 0.45;
    let (from, to) = bipolar_at(c, 1, 0, 3, x);
    emitter_arrow(c, from, to, "SubType", "NPIN", "PNIP");
    let b2 = c.pt(2);
    c.line(&[b2, (x - c.w * 0.02, b2.1)]);
    parts::envelope(c, (c.w * 0.55, c.h * 0.5), c.w.min(c.h) * 0.4);
}

pub(in crate::stencil) fn unijunction(c: &mut Cv) {
    let (b1, e, b2) = (c.pt(0), c.pt(1), c.pt(2));
    let x = c.w * 0.55;
    let (lo, hi) = (c.h * 0.3, c.h * 0.7);
    let bar = c.w * 0.025;
    c.solid(&[(x - bar, lo), (x + bar, lo), (x + bar, hi), (x - bar, hi)]);
    c.line(&[(x + bar, hi * 0.95), (b1.0, hi * 0.95), b1]);
    c.line(&[(x + bar, lo * 1.15), (b2.0, lo * 1.15), b2]);
    let meet = (x - bar, c.h * 0.48);
    c.line(&[e, (c.w * 0.25, e.1), meet]);
    let f = c.line_frame((c.w * 0.25, e.1), meet);
    let len = f.half * 0.55;
    c.fs(&f, &[(f.half, 0.0), (f.half - len, len * 0.45), (f.half - len, -len * 0.45)]);
    parts::envelope(c, (c.w * 0.55, c.h * 0.5), c.w.min(c.h) * 0.4);
}

pub(in crate::stencil) fn junction(c: &mut Cv) {
    let (d, g, s) = (c.pt(0), c.pt(1), c.pt(2));
    let x = c.w * 0.45;
    let (lo, hi) = (c.h * 0.28, c.h * 0.72);
    let bar = c.w * 0.025;
    c.solid(&[(x - bar, lo), (x + bar, lo), (x + bar, hi), (x - bar, hi)]);
    c.line(&[(x + bar, hi * 0.92), (d.0, hi * 0.92), d]);
    c.line(&[(x + bar, lo * 1.15), (s.0, lo * 1.15), s]);
    let f = c.line_frame(g, (x - bar, g.1));
    c.line(&[g, (x - bar, g.1)]);
    let len = f.half * 0.4;
    let half = len * 0.45;
    let inward = c.not_is("Channel", "N-Type");
    c.fs_when(&inward, &f, &[(f.half, 0.0), (f.half - len, half), (f.half - len, -half)]);
    let out = c.not_is("Channel", "P-Type");
    c.fs_when(&out, &f, &[(f.half - len, 0.0), (f.half, half), (f.half, -half)]);
    parts::envelope(c, (c.w * 0.52, c.h * 0.5), c.w.min(c.h) * 0.4);
}

/// Which way a field-effect transistor's substrate arrow points: in, out, or as a Shape Data row reads (in for its first value).
#[derive(Clone, Copy)]
pub(in crate::stencil) enum Arrow {
    In,
    Out,
    Row(&'static str, &'static str, &'static str),
}

/// A field-effect transistor with an insulated gate: the gate lead from `gate` to the gate line, the channel (broken for enhancement, solid for depletion, as the Type row
/// reads), the drain and source leads to `drain` and `source`, and the substrate lead to `sub` with its arrow.
pub(in crate::stencil) fn fet(c: &mut Cv, gate: P, drain: P, source: P, sub: P, arrow: Arrow, kind_row: &str) {
    let (xg, xc) = (c.w * 0.3, c.w * 0.4);
    let (lo, hi) = (c.h * 0.22, c.h * 0.78);
    c.line(&[gate, (xg, gate.1.clamp(lo, hi)), (xg, if gate.1 > c.h * 0.5 { lo } else { hi })]);
    let enhancement = c.not_is(kind_row, "Enhancement");
    c.hidden_when(&enhancement, |c| {
        for (a, b) in [(0.22, 0.36), (0.43, 0.57), (0.64, 0.78)] {
            c.line(&[(xc, c.h * a), (xc, c.h * b)]);
        }
    });
    let depletion = c.not_is(kind_row, "Depletion");
    c.hidden_when(&depletion, |c| c.line(&[(xc, lo), (xc, hi)]));
    c.line(&[(xc, c.h * 0.71), (drain.0.max(xc + c.w * 0.2), c.h * 0.71), (drain.0.max(xc + c.w * 0.2), drain.1), drain]);
    c.line(&[(xc, c.h * 0.29), (source.0.max(xc + c.w * 0.2), c.h * 0.29), (source.0.max(xc + c.w * 0.2), source.1), source]);
    let at = (xc, c.h * 0.5);
    let end = (sub.0.max(xc + c.w * 0.25), at.1);
    c.line(&[at, end, sub]);
    let f = c.line_frame(at, end);
    let len = (f.half * 0.45).min(c.h * 0.15);
    let half = len * 0.5;
    let inward = [(-f.half, 0.0), (-f.half + len, half), (-f.half + len, -half)];
    let outward = [(-f.half + len, 0.0), (-f.half, half), (-f.half, -half)];
    match arrow {
        Arrow::In => c.fs(&f, &inward),
        Arrow::Out => c.fs(&f, &outward),
        Arrow::Row(row, first, second) => {
            let a = c.not_is(row, first);
            c.fs_when(&a, &f, &inward);
            let b = c.not_is(row, second);
            c.fs_when(&b, &f, &outward);
        }
    }
    parts::envelope(c, (c.w * 0.5, c.h * 0.5), c.w.min(c.h) * 0.42);
}

/// The MOSFET of the current file: points substrate, source, gate, gate, drain.
fn mosfet(c: &mut Cv, inward: bool) {
    let (sub, source, gate, drain) = (c.pt(0), c.pt(1), c.pt(2), c.pt(4));
    fet(c, gate, drain, source, sub, if inward { Arrow::In } else { Arrow::Out }, "Type");
}

pub(in crate::stencil) fn mosfet_n_type(c: &mut Cv) {
    mosfet(c, true);
}

pub(in crate::stencil) fn mosfet_p_type(c: &mut Cv) {
    mosfet(c, false);
}

pub(in crate::stencil) fn igbt(c: &mut Cv) {
    let (gate, emitter, collector) = (c.pt(0), c.pt(1), c.pt(2));
    let (xg, xb) = (c.w * 0.3, c.w * 0.4);
    let (lo, hi) = (c.h * 0.28, c.h * 0.72);
    c.line(&[gate, (xg, gate.1), (xg, hi)]);
    let bar = c.w * 0.02;
    c.solid(&[(xb - bar, lo), (xb + bar, lo), (xb + bar, hi), (xb - bar, hi)]);
    let kc = (collector.0, c.h * 0.8);
    c.line(&[(xb + bar, c.h * 0.62), kc, collector]);
    let ec = (c.w * 0.75, c.h * 0.2);
    c.line(&[(xb + bar, c.h * 0.38), ec, (emitter.0, ec.1.min(c.h * 0.12)), emitter]);
    let f = c.line_frame((xb + bar, c.h * 0.38), ec);
    let len = f.half * 0.5;
    c.fs(&f, &[(f.half, 0.0), (f.half - len, len * 0.45), (f.half - len, -len * 0.45)]);
    parts::envelope(c, (c.w * 0.5, c.h * 0.5), c.w.min(c.h) * 0.42);
}

/// A controlled rectifier between points `a` and `b`, with its gate lead from the cathode end to point `gate`.
fn thyristor(c: &mut Cv, a: usize, b: usize, gate: usize) -> (F, f64, f64) {
    let (f, s, h) = diode_between(c, a, b);
    let g = c.pt(gate);
    let from = f.at(s, -h * 0.4);
    c.line(&[from, (g.0, from.1.min(g.1.max(from.1 - c.h * 0.2))), g]);
    (f, s, h)
}

pub(in crate::stencil) fn controlled_rectifier(c: &mut Cv) {
    thyristor(c, 0, 2, 1);
}

pub(in crate::stencil) fn light_activated_controlled_rectifier(c: &mut Cv) {
    let (f, s, h) = thyristor(c, 0, 2, 1);
    let k = h * 1.1;
    parts::light(c, f.at(-s * 1.4, h * 1.3 + k * 1.4), f.at(-s * 0.2, h * 1.3), k * 0.55);
}

pub(in crate::stencil) fn turn_off_rectifier(c: &mut Cv) {
    let (f, s, h) = thyristor(c, 0, 1, 2);
    let at = f.at(s, h * 1.4);
    c.line(&[(at.0 - h * 0.4, at.1), (at.0 + h * 0.4, at.1)]);
}

pub(in crate::stencil) fn turn_off_triode(c: &mut Cv) {
    let (f, s, h) = thyristor(c, 0, 1, 2);
    for k in [1.1, 1.5] {
        let at = f.at(s * 0.8, -h * k);
        c.line(&[(at.0 - h * 0.3, at.1), (at.0 + h * 0.3, at.1)]);
    }
}

pub(in crate::stencil) fn controlled_switch(c: &mut Cv) {
    let (f, s, h) = diode_between(c, 0, 1);
    c.fl(&f, &[(-s, -h), (-s, h)]);
    let (g1, g2) = (c.pt(2), c.pt(3));
    let top = f.at(s, h);
    c.line(&[top, (g1.0, top.1), g1]);
    let low = f.at(-s, -h);
    c.line(&[low, (g2.0, low.1), g2]);
}

pub(in crate::stencil) fn latch(c: &mut Cv) {
    let (f, s, h) = diode_between(c, 1, 0);
    c.fl(&f, &[(-s, -h), (-s, h)]);
    let g = c.pt(2);
    let from = f.at(s * 0.6, -h * 0.6);
    c.line(&[from, (g.0.min(from.0.max(g.0)), g.1), g]);
}

/// Two diode triangles nose to tail between two bars, with a gate lead from one end to point 2.
fn triac_figure(c: &mut Cv) -> (F, f64, f64) {
    let f = c.between(0, 1);
    let (s, h) = sizes(c, &f);
    c.leads(&f, s);
    c.fl(&f, &[(-s, -h * 1.9), (-s, h * 1.9)]);
    c.fl(&f, &[(s, -h * 1.9), (s, h * 1.9)]);
    c.fs(&f, &[(-s, h * 0.1), (-s, h * 1.8), (s, h * 0.95)]);
    c.fs(&f, &[(s, -h * 0.1), (s, -h * 1.8), (-s, -h * 0.95)]);
    let g = c.pt(2);
    let from = f.at(s, h * 1.9);
    c.line(&[from, (g.0, from.1), g]);
    let r = (f.half * 0.72).min(c.across(&f));
    parts::envelope(c, f.o, r);
    (f, s, h)
}

pub(in crate::stencil) fn triac(c: &mut Cv) {
    triac_figure(c);
}

pub(in crate::stencil) fn opto_triac(c: &mut Cv) {
    let (f, s, h) = triac_figure(c);
    parts::light(c, f.at(-s * 2.2, -h * 3.0), f.at(-s * 1.1, -h * 1.9), h * 0.6);
}
