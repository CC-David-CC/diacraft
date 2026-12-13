//! Our own figures of the Fundamental Items masters, written from the words of each look in (M18) and the points
//! it records (`facts.rs`). Each is drawn about the line between its connection points, so the classic file's smaller masters, whose looks the spec words alike, draw with the
//! same builder in their own boxes.

use super::super::kit::{Cv, F, Step};
use super::super::parts;
use crate::stencil::maths::SameMaths;

/// A body's half length on a line of half length `half`, held to the room across it.
fn body(c: &Cv, f: &F, share: f64, aspect: f64) -> (f64, f64) {
    let room = c.across(f) * 0.85;
    let b = (f.half * share).min(room * aspect);
    (b, (b / aspect).min(room))
}

pub(in crate::stencil) fn resistor(c: &mut Cv) {
    let f = c.between(0, 1);
    let (b, t) = body(c, &f, 0.5, 2.5);
    c.leads(&f, b);
    c.frect(&f, -b, -t, b, t);
}

pub(in crate::stencil) fn capacitor(c: &mut Cv) {
    let f = c.between(0, 1);
    let g = f.half * 0.16;
    let p = (f.half * 0.62).min(c.across(&f) * 0.9);
    c.leads(&f, g);
    c.fl(&f, &[(-g, -p), (-g, p)]);
    c.fl(&f, &[(g, -p), (g, p)]);
}

pub(in crate::stencil) fn inductor(c: &mut Cv) {
    let (a, b) = (c.pt(0), c.pt(1));
    let f = c.line_frame(a, b);
    let r = f.half / 4.0;
    c.bumps(a, b, 4, 1.0);
    let core = r * 1.45;
    let magnetic = c.not_is("Core", "Magnetic");
    c.hidden_when(&magnetic, |c| c.fl(&f, &[(-f.half, core), (f.half, core)]));
    let gap = c.not_is("Core", "Magnetic with Gap");
    c.hidden_when(&gap, |c| {
        c.fl(&f, &[(-f.half, core), (-r * 0.4, core)]);
        c.fl(&f, &[(r * 0.4, core), (f.half, core)]);
    });
    let fixed = format!("STRSAME({},\"Fixed\")", c.prop("Adjustability"));
    c.hidden_when(&fixed, |c| parts::slant_arrow(c, &f, f.half * 0.8, r * 2.2));
    for k in 1..=3 {
        let taps = format!("LOOKUP({},\"0;1;2;3\")<{k}", c.prop("Taps"));
        let s = -f.half + r * (2.0 * f64::from(k));
        c.hidden_when(&taps, |c| c.fl(&f, &[(s, 0.0), (s, r * 2.6)]));
    }
}

pub(in crate::stencil) fn half_inductor(c: &mut Cv) {
    let (a, b) = (c.pt(0), c.pt(1));
    c.bumps(a, b, 2, -1.0);
    let mid = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
    let tap = c.pt(2);
    c.line(&[mid, tap]);
}

pub(in crate::stencil) fn crystal(c: &mut Cv) {
    let f = c.between(0, 1);
    let g = f.half * 0.42;
    let p = (f.half * 0.75).min(c.across(&f) * 0.9);
    c.leads(&f, g);
    c.fl(&f, &[(-g, -p), (-g, p)]);
    c.fl(&f, &[(g, -p), (g, p)]);
    c.frect(&f, -g * 0.55, -p * 0.6, g * 0.55, p * 0.6);
}

pub(in crate::stencil) fn attenuator(c: &mut Cv) {
    let f = c.between(0, 1);
    let b = (f.half * 0.6).min(c.across(&f) * 0.8);
    c.leads(&f, b);
    c.frect(&f, -b, -b, b, b);
    let (rb, rt) = (b * 0.45, b * 0.18);
    c.fl(&f, &[(-b, 0.0), (-rb, 0.0)]);
    c.fl(&f, &[(rb, 0.0), (b, 0.0)]);
    c.frect(&f, -rb, -rt, rb, rt);
}

pub(in crate::stencil) fn delay_element(c: &mut Cv) {
    let f = c.between(0, 1);
    let (b, t) = body(c, &f, 0.55, 1.6);
    c.leads(&f, b);
    c.frect(&f, -b, -t, b, t);
    let bar = b * 0.12;
    c.fl(&f, &[(-bar, -t * 0.6), (-bar, t * 0.6)]);
    c.fl(&f, &[(bar, -t * 0.6), (bar, t * 0.6)]);
}

pub(in crate::stencil) fn generic_component(c: &mut Cv) {
    resistor(c);
}

pub(in crate::stencil) fn ac_source(c: &mut Cv) {
    let f = c.between(0, 1);
    let r = (f.half * 0.6).min(c.across(&f) * 0.9);
    c.leads(&f, r);
    c.fcircle(&f, 0.0, 0.0, r);
    let (x, y) = f.o;
    c.wave((x - r * 0.6, y), (x + r * 0.6, y), 1, r * 0.3);
}

pub(in crate::stencil) fn dc_source(c: &mut Cv) {
    let f = c.between(0, 1);
    let r = (f.half * 0.6).min(c.across(&f) * 0.9);
    c.leads(&f, r);
    c.fcircle(&f, 0.0, 0.0, r);
    parts::plus(c, f.at(-r * 0.5, 0.0), r * 0.18);
    parts::minus(c, f.at(r * 0.5, 0.0), r * 0.18);
}

pub(in crate::stencil) fn ideal_source(c: &mut Cv) {
    let f = c.between(0, 1);
    let r = (f.half * 0.6).min(c.across(&f) * 0.9);
    c.leads(&f, r);
    c.fcircle(&f, 0.0, 0.0, r);
    c.fl(&f, &[(-r, 0.0), (r, 0.0)]);
}

pub(in crate::stencil) fn battery(c: &mut Cv) {
    let f = c.between(0, 1);
    let g = f.half * 0.12;
    let p = (f.half * 0.55).min(c.across(&f) * 0.9);
    c.leads(&f, g);
    parts::cell(c, &f, 0.0, g, p);
    parts::plus(c, f.at(-g * 3.0, p * 0.75), p * 0.18);
    parts::minus(c, f.at(g * 3.0, p * 0.75), p * 0.18);
}

/// How many dashes stand for the cells left out between the two cell pairs.
const DASHES: u32 = 5;

/// Dash `k` of the line between the cell pairs at `-s` and `s`: where it starts and ends along the frame.
fn dash(s: f64, k: u32) -> (f64, f64) {
    let g = s * 0.12;
    let (a, b) = (-s + g, s - g);
    let at = |half_steps: f64| a + (b - a) * (2.0 * f64::from(k) + half_steps) / (2.0 * f64::from(DASHES));
    (at(0.5), at(1.5))
}

/// Two cell pairs with the cells left out between them, from `-s` to `s` along the frame.
fn cells(c: &mut Cv, f: &F, s: f64, p: f64) {
    let g = s * 0.12;
    c.fl(f, &[(-f.half, 0.0), (-s - g, 0.0)]);
    parts::cell(c, f, -s, g, p);
    parts::cell(c, f, s, g, p);
    c.fl(f, &[(s + g, 0.0), (f.half, 0.0)]);
    // The cells left out: a dashed line between the pairs.
    for k in 0..DASHES {
        let (from, to) = dash(s, k);
        c.fl(f, &[(from, 0.0), (to, 0.0)]);
    }
    parts::plus(c, f.at(-s - g * 3.0, p * 0.8), p * 0.16);
    parts::minus(c, f.at(s + g * 3.0, p * 0.8), p * 0.16);
}

pub(in crate::stencil) fn multicell_battery(c: &mut Cv) {
    let f = c.between(0, 1);
    let p = (f.half * 0.45).min(c.across(&f) * 0.8);
    cells(c, &f, f.half * 0.5, p);
}

pub(in crate::stencil) fn multicell_battery_with_taps(c: &mut Cv) {
    let f = c.between(0, 1);
    let p = (f.half * 0.4).min(c.across(&f) * 0.7);
    let s = f.half * 0.5;
    cells(c, &f, s, p);
    // A tap starts in the middle of the second dash and of the fourth, so that each is joined to the line and not to a gap in it.
    for k in [1, 3] {
        let (from, to) = dash(s, k);
        let at = (from + to) * 0.5;
        c.fl(&f, &[(at, 0.0), (at, -p * 1.2)]);
    }
}

pub(in crate::stencil) fn accumulator(c: &mut Cv) {
    let f = c.between(0, 1);
    let g = f.half * 0.12;
    let p = (f.half * 0.45).min(c.across(&f) * 0.7);
    c.leads(&f, g);
    parts::cell(c, &f, 0.0, g, p);
    let b = f.half * 0.55;
    c.frect(&f, -b, -p * 1.3, b, p * 1.3);
}

/// A diamond on the line, `r` from its middle to each corner.
fn diamond(c: &mut Cv, f: &F) -> f64 {
    let r = (f.half * 0.62).min(c.across(f) * 0.9);
    c.leads(f, r);
    c.fo(f, &[(-r, 0.0), (0.0, r), (r, 0.0), (0.0, -r)]);
    r
}

pub(in crate::stencil) fn current_controlled_current_source(c: &mut Cv) {
    let f = c.between(0, 1);
    let r = diamond(c, &f);
    c.farrow(&f, (-r * 0.6, 0.0), (r * 0.6, 0.0));
}

pub(in crate::stencil) fn voltage_controlled_current_source(c: &mut Cv) {
    current_controlled_current_source(c);
    v_mark(c);
}

/// The small v beside a dependent source that tells the voltage-controlled form.
fn v_mark(c: &mut Cv) {
    let f = c.between(0, 1);
    let r = (f.half * 0.62).min(c.across(&f) * 0.9);
    let k = r * 0.22;
    let at = f.at(-r * 0.6, -r * 0.85);
    c.line(&[(at.0 - k, at.1 + k), (at.0, at.1 - k), (at.0 + k, at.1 + k)]);
}

pub(in crate::stencil) fn current_controlled_voltage_source(c: &mut Cv) {
    let f = c.between(0, 1);
    let r = diamond(c, &f);
    parts::plus(c, f.at(-r * 0.42, 0.0), r * 0.16);
    parts::minus(c, f.at(r * 0.42, 0.0), r * 0.16);
}

pub(in crate::stencil) fn voltage_controlled_voltage_source(c: &mut Cv) {
    current_controlled_voltage_source(c);
    v_mark(c);
}

pub(in crate::stencil) fn pulse(c: &mut Cv) {
    let f = c.between(0, 1);
    let up = (f.half * 0.45).min(c.across(&f) * 0.8);
    let b = f.half * 0.35;
    c.fl(&f, &[(-f.half, 0.0), (-b, 0.0), (-b, up), (b, up), (b, 0.0), (f.half, 0.0)]);
}

pub(in crate::stencil) fn alternating_pulse(c: &mut Cv) {
    let f = c.between(0, 1);
    let up = (f.half * 0.4).min(c.across(&f) * 0.8);
    let b = f.half * 0.55;
    c.fl(&f, &[(-f.half, 0.0), (-b, 0.0), (-b, up), (0.0, up), (0.0, -up), (b, -up), (b, 0.0), (f.half, 0.0)]);
}

pub(in crate::stencil) fn saw_tooth(c: &mut Cv) {
    let f = c.between(1, 2);
    let up = (c.h - f.o.1).max(1.0) * 0.75;
    let s = f.half;
    c.fl(&f, &[(-s, 0.0), (-s * 0.15, up), (-s * 0.15, 0.0), (s * 0.7, up), (s * 0.7, 0.0), (s, 0.0)]);
}

pub(in crate::stencil) fn step_function(c: &mut Cv) {
    let (a, b) = (c.pt(2), c.pt(1));
    let x = (a.0 + b.0) / 2.0;
    c.line(&[a, (x, a.1), (x, b.1), b]);
}

pub(in crate::stencil) fn oscillator(c: &mut Cv) {
    let f = c.between(0, 1);
    let r = (f.half * 0.55).min(c.across(&f) * 0.9);
    c.leads(&f, r);
    c.fcircle(&f, 0.0, 0.0, r);
    c.wave(f.at(-r * 0.6, 0.0), f.at(r * 0.6, 0.0), 1, r * 0.3);
}

pub(in crate::stencil) fn ground(c: &mut Cv) {
    let top = c.pt(0);
    parts::earth(c, top, c.h.min(c.w) * 0.5);
}

pub(in crate::stencil) fn chassis(c: &mut Cv) {
    let top = c.pt(0);
    let u = c.h.min(c.w);
    let y = top.1 - u * 0.5;
    let half = u * 0.3;
    c.line(&[top, (top.0, y)]);
    c.line(&[(top.0 - half, y), (top.0 + half, y)]);
    for k in [-1.0, 0.0, 1.0] {
        let x = top.0 + k * half;
        c.line(&[(x, y), (x - u * 0.12, y - u * 0.18)]);
    }
}

pub(in crate::stencil) fn equipotentiality(c: &mut Cv) {
    let top = c.pt(0);
    let u = c.h.min(c.w);
    let y = top.1 - u * 0.45;
    let half = u * 0.28;
    c.line(&[top, (top.0, y)]);
    c.line(&[(top.0 - half, y), (top.0 + half, y)]);
    c.line(&[(top.0 - half * 0.7, y - u * 0.08), (top.0, y - u * 0.35), (top.0 + half * 0.7, y - u * 0.08)]);
}

pub(in crate::stencil) fn autojunction(c: &mut Cv) {
    let (x, y) = c.mid();
    c.dot(x, y, c.w.min(c.h) / 2.0);
}

pub(in crate::stencil) fn permanent_magnet(c: &mut Cv) {
    let f = c.between(0, 1);
    let b = f.half * 0.75;
    let t = (f.half * 0.18).min(c.across(&f) * 0.8);
    c.frect(&f, -b, -t, b, t);
    c.fl(&f, &[(-f.half, 0.0), (-b, 0.0)]);
    c.fl(&f, &[(b, 0.0), (f.half, 0.0)]);
    let size = f.half * 0.3;
    parts::glyph(c, 'N', f.at(-b * 0.55, t + size * 0.9), size);
    parts::glyph(c, 'S', f.at(b * 0.55, t + size * 0.9), size);
}

pub(in crate::stencil) fn magnet_core(c: &mut Cv) {
    let (x, y) = c.mid();
    let half = c.w * 0.4;
    c.line(&[(x - half, y), (x + half, y)]);
}

pub(in crate::stencil) fn ferrite_core(c: &mut Cv) {
    let f = c.between(0, 1);
    let gap = (c.across(&f) * 0.12).max(0.3);
    c.fl(&f, &[(-f.half, gap), (f.half, gap)]);
    c.fl(&f, &[(-f.half, -gap), (f.half, -gap)]);
    let back = f.half * 0.25;
    c.fl(&f, &[(-back, -gap * 3.0), (back, -gap * 3.0)]);
}

pub(in crate::stencil) fn fuse(c: &mut Cv) {
    let f = c.between(0, 1);
    let (b, t) = body(c, &f, 0.55, 2.4);
    c.fl(&f, &[(-f.half, 0.0), (f.half, 0.0)]);
    c.frect(&f, -b, -t, b, t);
}

pub(in crate::stencil) fn circuit_breaker(c: &mut Cv) {
    let f = c.between(0, 1);
    let g = f.half * 0.4;
    let room = c.across(&f);
    c.leads(&f, g);
    c.fl(&f, &[(-g, 0.0), (g * 0.9, (g * 0.9).min(room * 0.8))]);
    let k = g * 0.2;
    c.fl(&f, &[(g - k, -k), (g + k, k)]);
    c.fl(&f, &[(g - k, k), (g + k, -k)]);
}

pub(in crate::stencil) fn surge_protectors(c: &mut Cv) {
    let f = c.between(0, 1);
    let gap = f.half * 0.1;
    let len = f.half * 0.35;
    let half = (len * 0.5).min(c.across(&f) * 0.8);
    c.fl(&f, &[(-f.half, 0.0), (-gap - len, 0.0)]);
    c.fl(&f, &[(gap + len, 0.0), (f.half, 0.0)]);
    c.fs(&f, &[(-gap, 0.0), (-gap - len, half), (-gap - len, -half)]);
    c.fs(&f, &[(gap, 0.0), (gap + len, half), (gap + len, -half)]);
}

pub(in crate::stencil) fn surge_protectors_2(c: &mut Cv) {
    let f = c.between(0, 1);
    let g = f.half * 0.12;
    let p = (f.half * 0.45).min(c.across(&f) * 0.85);
    c.leads(&f, g);
    c.fl(&f, &[(-g, -p), (-g, p)]);
    c.fl(&f, &[(g, -p), (g, p)]);
}

pub(in crate::stencil) fn thermal_element(c: &mut Cv) {
    let f = c.between(0, 1);
    let r = (f.half * 0.28).min(c.across(&f) * 0.45);
    c.fl(&f, &[(-f.half, 0.0), (f.half, 0.0)]);
    c.fcircle(&f, 0.0, r, r);
}

pub(in crate::stencil) fn thermocouple(c: &mut Cv) {
    let (a, b) = (c.pt(0), c.pt(1));
    let tip = ((a.0 + b.0) / 2.0, a.1 - c.h * 0.65);
    c.line(&[a, tip]);
    let k = c.w * 0.02;
    c.solid(&[(b.0 - k, b.1), (b.0 + k, b.1), (tip.0 + k * 0.5, tip.1), (tip.0 - k * 0.5, tip.1)]);
}

pub(in crate::stencil) fn thermopile(c: &mut Cv) {
    let (a, b) = (c.pt(0), c.pt(1));
    let low = a.1 - c.h * 0.6;
    let d = (b.0 - a.0) / 6.0;
    let mut points = Vec::new();
    for k in 0..=6 {
        let x = a.0 + d * f64::from(k);
        points.push((x, if k % 2 == 0 { a.1 } else { low }));
    }
    c.line(&points);
}

pub(in crate::stencil) fn lamp(c: &mut Cv) {
    let (a, b) = (c.pt(0), c.pt(1));
    let r = c.w.min(c.h) * 0.3;
    let (cx, cy) = (c.w / 2.0, c.h * 0.55);
    c.circle(cx, cy, r);
    for p in [a, b] {
        let dx = p.0 - cx;
        let y = cy - (r * r - dx * dx).max(0.0).sqrt();
        c.line(&[p, (p.0, y)]);
    }
    let k = r * std::f64::consts::FRAC_1_SQRT_2;
    c.line(&[(cx - k, cy - k), (cx + k, cy + k)]);
    c.line(&[(cx - k, cy + k), (cx + k, cy - k)]);
}

pub(in crate::stencil) fn lamp_2(c: &mut Cv) {
    let f = c.between(0, 1);
    let r = (f.half * 0.6).min(c.across(&f) * 0.9);
    c.leads(&f, r);
    c.fcircle(&f, 0.0, 0.0, r);
    c.fl(&f, &[(-r, 0.0), (-r * 0.35, 0.0)]);
    c.fl(&f, &[(r * 0.35, 0.0), (r, 0.0)]);
    c.farc(&f, (-r * 0.35, 0.0), (0.0, r * 0.45), (r * 0.35, 0.0));
}

pub(in crate::stencil) fn fluorescent_lamp(c: &mut Cv) {
    let f = c.between(0, 1);
    let (b, t) = body(c, &f, 0.75, 4.0);
    c.leads(&f, b);
    c.frect(&f, -b, -t, b, t);
    let e = b * 0.82;
    c.fl(&f, &[(-e, -t * 0.6), (-e, t * 0.6)]);
    c.fl(&f, &[(e, -t * 0.6), (e, t * 0.6)]);
}

pub(in crate::stencil) fn indicator(c: &mut Cv) {
    let f = c.between(2, 3);
    let r = (f.half * 0.55).min(c.across(&f) * 0.9);
    c.leads(&f, r);
    c.fcircle(&f, 0.0, 0.0, r);
    let v = c.between(0, 1);
    c.leads(&v, r);
    c.wave(f.at(-r * 0.55, 0.0), f.at(r * 0.55, 0.0), 1, r * 0.25);
}

pub(in crate::stencil) fn bell(c: &mut Cv) {
    let p = c.pt(0);
    let u = c.w.min(c.h);
    let (x, r) = (p.0 + u * 0.3, u * 0.32);
    c.line(&[p, (x, p.1)]);
    c.line(&[(x, p.1 - r), (x, p.1 + r)]);
    c.arc((x, p.1 + r), (x + r, p.1), (x, p.1 - r));
}

pub(in crate::stencil) fn buzzer(c: &mut Cv) {
    let p = c.pt(0);
    let u = c.w.min(c.h);
    let (x, r) = (p.0 + u * 0.3, u * 0.32);
    let k = u * 0.025;
    c.solid(&[(x - k, p.1 - r), (x + k, p.1 - r), (x + k, p.1 + r), (x - k, p.1 + r)]);
    c.arc((x, p.1 + r), (x + r, p.1), (x, p.1 - r));
    let j = p.0 + u * 0.15;
    c.line(&[p, (j, p.1)]);
    c.line(&[(j, p.1 - r * 0.5), (j, p.1 + r * 0.5)]);
    c.line(&[(j, p.1 + r * 0.5), (x - k, p.1 + r * 0.5)]);
    c.line(&[(j, p.1 - r * 0.5), (x - k, p.1 - r * 0.5)]);
}

pub(in crate::stencil) fn speaker(c: &mut Cv) {
    let (a, b) = (c.pt(0), c.pt(1));
    let u = c.w.min(c.h);
    let (x0, x1) = (a.0 + u * 0.15, a.0 + u * 0.4);
    let (y0, y1) = (b.1.min(a.1) - u * 0.12, b.1.max(a.1) + u * 0.12);
    c.rect(x0, y0, x1, y1);
    c.line(&[a, (x0, a.1)]);
    c.line(&[b, (x0, b.1)]);
    let flare = u * 0.3;
    c.line(&[(x1, y0), (x1 + u * 0.4, y0 - flare), (x1 + u * 0.4, y1 + flare), (x1, y1)]);
}

pub(in crate::stencil) fn microphone(c: &mut Cv) {
    let (a, b) = (c.pt(1), c.pt(2));
    let x = a.0;
    let r = (a.1 - b.1).abs() / 2.0;
    c.line(&[a, b]);
    c.circle(x + r, (a.1 + b.1) / 2.0, r);
}

pub(in crate::stencil) fn microphone_2(c: &mut Cv) {
    let (a, b) = (c.pt(0), c.pt(1));
    let u = c.w.min(c.h);
    let r = u * 0.32;
    let (cx, cy) = (u * 0.35, (a.1 + b.1) / 2.0);
    c.line(&[(cx, cy + r), (cx, cy - r)]);
    c.arc((cx, cy + r), (cx + r, cy), (cx, cy - r));
    for p in [a, b] {
        let dy = p.1 - cy;
        let x = cx + (r * r - dy * dy).max(0.0).sqrt();
        c.line(&[p, (x, p.1)]);
    }
}

pub(in crate::stencil) fn transducer(c: &mut Cv) {
    let f = c.between(0, 1);
    let b = (f.half * 0.55).min(c.across(&f) * 0.85);
    c.leads(&f, b);
    c.frect(&f, -b, -b, b, b);
    c.fl(&f, &[(-b, -b), (b, b)]);
}

pub(in crate::stencil) fn transducer_2(c: &mut Cv) {
    let (a, b, d) = (c.pt(0), c.pt(1), c.pt(2));
    let u = c.w.min(c.h);
    let r = u * 0.28;
    let (cx, cy) = (c.w / 2.0, c.h * 0.45);
    c.circle(cx, cy, r);
    for p in [a, b] {
        let k = r * std::f64::consts::FRAC_1_SQRT_2;
        c.line(&[p, (p.0, cy + r * 1.5), (cx + (p.0 - cx).signum() * k, cy + k)]);
    }
    c.line(&[d, (cx, cy - r)]);
    c.line(&[(cx - r * 0.5, cy), (cx + r * 0.5, cy)]);
}

pub(in crate::stencil) fn pickup_head(c: &mut Cv) {
    let f = c.between(0, 1);
    let r = (f.half * 0.45).min(c.across(&f) * 0.8);
    c.leads(&f, r);
    let o = f.o;
    let at = |deg: f64| (o.0 + r * deg.to_radians().same_cos(), o.1 + r * deg.to_radians().same_sin());
    c.run(at(-60.0), &[Step::A(at(90.0), at(240.0))]);
    c.line(&[(o.0 - r * 0.3, o.1 - r * 1.25), (o.0 + r * 0.3, o.1 - r * 1.25)]);
}

pub(in crate::stencil) fn material(c: &mut Cv) {
    let f = c.between(0, 1);
    let b = (f.half * 0.42).min(c.across(&f) * 0.85);
    c.leads(&f, b);
    c.frect(&f, -b, -b, b, b);
    let solid = c.not_is("SubType", "Solid");
    c.hidden_when(&solid, |c| {
        for k in [-0.5, 0.0, 0.5] {
            c.fl(&f, &[(b * k - b * 0.4, -b * 0.8), (b * k + b * 0.4, b * 0.8)]);
        }
    });
    let liquid = c.not_is("SubType", "Liquid");
    c.hidden_when(&liquid, |c| {
        for k in [-0.4, 0.4] {
            c.wave(f.at(-b * 0.7, b * k), f.at(b * 0.7, b * k), 1, b * 0.15);
        }
    });
    let gas = c.not_is("SubType", "Gas");
    c.hidden_when(&gas, |c| {
        for (s, t) in [(-0.45, -0.45), (0.45, -0.45), (0.0, 0.0), (-0.45, 0.45), (0.45, 0.45)] {
            c.fcircle(&f, b * s, b * t, b * 0.08);
        }
    });
}

pub(in crate::stencil) fn antenna(c: &mut Cv) {
    let p = c.pt(0);
    let u = c.w.min(c.h);
    let fork = p.1 + u * 0.45;
    let top = p.1 + u * 0.95;
    c.line(&[p, (p.0, top)]);
    c.line(&[(p.0 - u * 0.35, top), (p.0, fork), (p.0 + u * 0.35, top)]);
}

pub(in crate::stencil) fn loop_antenna(c: &mut Cv) {
    let (a, b) = (c.pt(0), c.pt(1));
    let u = c.w.min(c.h);
    let (x0, x1) = (a.0 + (b.0 - a.0) * 0.22, a.0 + (b.0 - a.0) * 0.78);
    let (l0, l1) = (a.0 + (b.0 - a.0) * 0.38, a.0 + (b.0 - a.0) * 0.62);
    let (y0, y1) = (a.1 + u * 0.3, a.1 + u * 0.85);
    c.line(&[a, (l0, a.1), (l0, y0), (x0, y0), (x0, y1), (x1, y1), (x1, y0), (l1, y0), (l1, b.1), b]);
}

/// The squib's circle on the line, its radius.
fn squib(c: &mut Cv, f: &F) -> f64 {
    let r = (f.half * 0.42).min(c.across(f) * 0.85);
    c.leads(f, r);
    c.fcircle(f, 0.0, 0.0, r);
    r
}

pub(in crate::stencil) fn explosive_squib(c: &mut Cv) {
    let f = c.between(0, 1);
    let r = squib(c, &f);
    let o = f.at(0.0, r);
    for deg in [30.0_f64, 60.0, 90.0, 120.0, 150.0] {
        let a = deg.to_radians();
        let (i, j) = (r * 0.25, r * 0.75);
        c.line(&[(o.0 + i * a.same_cos(), o.1 + i * a.same_sin()), (o.0 + j * a.same_cos(), o.1 + j * a.same_sin())]);
    }
}

pub(in crate::stencil) fn squib_ignitor(c: &mut Cv) {
    let f = c.between(0, 1);
    let r = squib(c, &f);
    c.zigzag(f.at(-r, 0.0), f.at(r, 0.0), 2, r * 0.3);
}

pub(in crate::stencil) fn sensing_link_squib(c: &mut Cv) {
    let f = c.between(0, 1);
    let r = squib(c, &f);
    c.fl(&f, &[(-r, 0.0), (-r * 0.3, 0.0)]);
    c.fl(&f, &[(r * 0.3, 0.0), (r, 0.0)]);
    c.fl(&f, &[(-r * 0.3, -r * 0.5), (-r * 0.3, r * 0.5)]);
    c.fl(&f, &[(r * 0.3, -r * 0.5), (r * 0.3, r * 0.5)]);
    c.fl(&f, &[(-r * 0.3, r * 0.5), (r * 0.3, r * 0.5)]);
}

pub(in crate::stencil) fn igniter_plug(c: &mut Cv) {
    let p = c.pt(0);
    let f = c.frame_at(p, 0.0, c.w);
    let u = c.w.min(c.h);
    let (a, gap, len) = (u * 0.35, u * 0.12, u * 0.14);
    c.fl(&f, &[(0.0, 0.0), (a, 0.0)]);
    c.fs(&f, &[(a + len, 0.0), (a, len * 0.6), (a, -len * 0.6)]);
    let b = a + len + gap;
    c.fs(&f, &[(b, 0.0), (b + len, len * 0.6), (b + len, -len * 0.6)]);
    c.fl(&f, &[(b + len, 0.0), (b + len + u * 0.2, 0.0)]);
}
