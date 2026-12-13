//! **Parts the electrical figures share**: a plus and a minus, a battery cell, the earth's bars, the slanting arrow of an adjustable part, a contact's blade and a
//! few stroke letters, each drawn with the words of `kit.rs` in millimetres of the master's box. They are DiaCraft's own figures.

use super::kit::{Cv, F, P};
use crate::stencil::maths::SameMaths;

/// A plus mark about `at`, `k` from its middle to each end.
pub(in crate::stencil) fn plus(c: &mut Cv, at: P, k: f64) {
    c.line(&[(at.0 - k, at.1), (at.0 + k, at.1)]);
    c.line(&[(at.0, at.1 - k), (at.0, at.1 + k)]);
}

/// A minus mark about `at`.
pub(in crate::stencil) fn minus(c: &mut Cv, at: P, k: f64) {
    c.line(&[(at.0 - k, at.1), (at.0 + k, at.1)]);
}

/// A battery cell across the line at `s` along it: the long thin plate `g` before, the short thick one `g` after, `p` to each side.
pub(in crate::stencil) fn cell(c: &mut Cv, f: &F, s: f64, g: f64, p: f64) {
    c.fl(f, &[(s - g, -p), (s - g, p)]);
    let k = (g * 0.35).max(0.05);
    c.fs(f, &[(s + g - k, -p * 0.5), (s + g + k, -p * 0.5), (s + g + k, p * 0.5), (s + g - k, p * 0.5)]);
}

/// The earth: a stem down from `top` of `len`, ending in three bars, each shorter than the one above.
pub(in crate::stencil) fn earth(c: &mut Cv, top: P, len: f64) {
    let y = top.1 - len;
    c.line(&[top, (top.0, y)]);
    let half = len * 0.6;
    for k in 0..3 {
        let kf = f64::from(k);
        let w = half * (1.0 - kf * 0.33);
        let yy = y - len * 0.22 * kf;
        c.line(&[(top.0 - w, yy), (top.0 + w, yy)]);
    }
}

/// The arrow of an adjustable part, slanting up across the body from below its left end: `along` long on the frame and `rise` high.
pub(in crate::stencil) fn slant_arrow(c: &mut Cv, f: &F, along: f64, rise: f64) {
    let a = f.at(-along / 2.0, -rise * 0.35);
    let b = f.at(along / 2.0, rise * 0.65);
    c.line(&[a, b]);
    let len = (along.same_hypot(rise) * 0.18).max(0.4);
    c.chevron(b, a, len, len * 0.45);
}

/// The strokes of a letter, in a box one unit high and 0.6 wide from its bottom-left corner: lines through the places of each run.
fn strokes(ch: char) -> &'static [&'static [(f64, f64)]] {
    match ch {
        'N' => &[&[(0.0, 0.0), (0.0, 1.0), (0.6, 0.0), (0.6, 1.0)]],
        'S' => &[&[
            (0.6, 0.85),
            (0.45, 1.0),
            (0.15, 1.0),
            (0.0, 0.85),
            (0.0, 0.62),
            (0.15, 0.5),
            (0.45, 0.5),
            (0.6, 0.38),
            (0.6, 0.15),
            (0.45, 0.0),
            (0.15, 0.0),
            (0.0, 0.15),
        ]],
        'G' => {
            &[&[(0.6, 0.85), (0.45, 1.0), (0.15, 1.0), (0.0, 0.85), (0.0, 0.15), (0.15, 0.0), (0.45, 0.0), (0.6, 0.15), (0.6, 0.45), (0.35, 0.45)]]
        }
        'M' => &[&[(0.0, 0.0), (0.0, 1.0), (0.3, 0.45), (0.6, 1.0), (0.6, 0.0)]],
        'V' => &[&[(0.0, 1.0), (0.3, 0.0), (0.6, 1.0)]],
        'A' => &[&[(0.0, 0.0), (0.3, 1.0), (0.6, 0.0)], &[(0.12, 0.4), (0.48, 0.4)]],
        'T' => &[&[(0.0, 1.0), (0.6, 1.0)], &[(0.3, 1.0), (0.3, 0.0)]],
        'H' => &[&[(0.0, 0.0), (0.0, 1.0)], &[(0.6, 0.0), (0.6, 1.0)], &[(0.0, 0.5), (0.6, 0.5)]],
        'C' => &[&[(0.6, 0.85), (0.45, 1.0), (0.15, 1.0), (0.0, 0.85), (0.0, 0.15), (0.15, 0.0), (0.45, 0.0), (0.6, 0.15)]],
        'D' => &[&[(0.0, 0.0), (0.0, 1.0), (0.4, 1.0), (0.6, 0.8), (0.6, 0.2), (0.4, 0.0), (0.0, 0.0)]],
        'P' => &[&[(0.0, 0.0), (0.0, 1.0), (0.45, 1.0), (0.6, 0.88), (0.6, 0.62), (0.45, 0.5), (0.0, 0.5)]],
        'R' => &[&[(0.0, 0.0), (0.0, 1.0), (0.45, 1.0), (0.6, 0.88), (0.6, 0.62), (0.45, 0.5), (0.0, 0.5)], &[(0.25, 0.5), (0.6, 0.0)]],
        'X' => &[&[(0.0, 0.0), (0.6, 1.0)], &[(0.0, 1.0), (0.6, 0.0)]],
        'E' => &[&[(0.6, 1.0), (0.0, 1.0), (0.0, 0.0), (0.6, 0.0)], &[(0.0, 0.5), (0.45, 0.5)]],
        'F' => &[&[(0.6, 1.0), (0.0, 1.0), (0.0, 0.0)], &[(0.0, 0.5), (0.45, 0.5)]],
        'L' => &[&[(0.0, 1.0), (0.0, 0.0), (0.6, 0.0)]],
        'I' => &[&[(0.3, 0.0), (0.3, 1.0)]],
        'W' => &[&[(0.0, 1.0), (0.15, 0.0), (0.3, 0.6), (0.45, 0.0), (0.6, 1.0)]],
        'Z' => &[&[(0.0, 1.0), (0.6, 1.0), (0.0, 0.0), (0.6, 0.0)]],
        '+' => &[&[(0.0, 0.5), (0.6, 0.5)], &[(0.3, 0.2), (0.3, 0.8)]],
        '-' => &[&[(0.05, 0.5), (0.55, 0.5)]],
        '1' => &[&[(0.15, 0.8), (0.35, 1.0), (0.35, 0.0)]],
        '2' => &[&[(0.0, 0.85), (0.15, 1.0), (0.45, 1.0), (0.6, 0.85), (0.6, 0.6), (0.0, 0.0), (0.6, 0.0)]],
        '3' => &[
            &[(0.0, 0.85), (0.15, 1.0), (0.45, 1.0), (0.6, 0.85), (0.6, 0.6), (0.45, 0.5), (0.2, 0.5)],
            &[(0.45, 0.5), (0.6, 0.4), (0.6, 0.15), (0.45, 0.0), (0.15, 0.0), (0.0, 0.15)],
        ],
        _ => &[],
    }
}

/// A letter drawn in strokes, centred on `at`, `size` millimetres high.
pub(in crate::stencil) fn glyph(c: &mut Cv, ch: char, at: P, size: f64) {
    let (x0, y0) = (at.0 - 0.3 * size, at.1 - 0.5 * size);
    for run in strokes(ch) {
        let points: Vec<P> = run.iter().map(|(x, y)| (x0 + x * size, y0 + y * size)).collect();
        c.line(&points);
    }
}

/// Letters drawn in strokes, centred on `at`, `size` millimetres high.
pub(in crate::stencil) fn letters(c: &mut Cv, text: &str, at: P, size: f64) {
    let n = text.chars().count();
    let pitch = size * 0.85;
    let start = at.0 - pitch * (n as f64 - 1.0) / 2.0;
    for (k, ch) in text.chars().enumerate() {
        glyph(c, ch, (start + pitch * k as f64, at.1), size);
    }
}

/// A diode on the frame: a solid triangle from its base at `s0` to its tip at `s1`, `h` to each side, and the bar across the line at the tip.
pub(in crate::stencil) fn diode(c: &mut Cv, f: &F, s0: f64, s1: f64, h: f64) {
    c.fs(f, &[(s0, -h), (s0, h), (s1, 0.0)]);
    c.fl(f, &[(s1, -h), (s1, h)]);
}

/// The case circle of a semiconductor about `at`, of radius `r`, shown while the Envelope row reads Visible.
pub(in crate::stencil) fn envelope(c: &mut Cv, at: P, r: f64) {
    let hidden = c.not_is("Envelope", "Visible");
    c.hidden_when(&hidden, |c| c.circle(at.0, at.1, r));
}

/// Two short parallel arrows beside a part, from `from` toward `to` (and the second beside it): the light a part gives or takes.
pub(in crate::stencil) fn light(c: &mut Cv, from: P, to: P, apart: f64) {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let l = dx.same_hypot(dy).max(1e-9);
    let (nx, ny) = (-dy / l * apart, dx / l * apart);
    for k in [-0.5, 0.5] {
        let a = (from.0 + nx * k, from.1 + ny * k);
        let b = (to.0 + nx * k, to.1 + ny * k);
        c.line(&[a, b]);
        c.chevron(b, a, l * 0.3, l * 0.15);
    }
}

/// A dashed line from `a` to `b` in `n` dashes.
pub(in crate::stencil) fn dashed(c: &mut Cv, a: P, b: P, n: usize) {
    let n = n.max(1);
    let parts = 2 * n - 1;
    for k in 0..n {
        let t0 = (2 * k) as f64 / parts as f64;
        let t1 = (2 * k + 1) as f64 / parts as f64;
        c.line(&[(a.0 + (b.0 - a.0) * t0, a.1 + (b.1 - a.1) * t0), (a.0 + (b.0 - a.0) * t1, a.1 + (b.1 - a.1) * t1)]);
    }
}

/// The sizes of a contact on its line: the half gap between its fixed contacts and the blade's lift.
pub(in crate::stencil) fn contact_sizes(c: &Cv, f: &F) -> (f64, f64) {
    let g = f.half * 0.42;
    (g, (g * 0.6).min(c.across(f) * 0.8))
}

/// A make contact: leads to the fixed contacts at `-g` and `g`, the blade hinged at `-g` and lifted clear of the other by `k`. Gives the blade's middle.
pub(in crate::stencil) fn make(c: &mut Cv, f: &F) -> P {
    let (g, k) = contact_sizes(c, f);
    c.leads(f, g);
    c.fl(f, &[(-g, 0.0), (g * 1.05, k)]);
    f.at(0.0, k * 0.5)
}

/// A break contact: the blade hinged at `-g` resting against the other contact, past a short stop line there. Gives the blade's middle.
pub(in crate::stencil) fn brk(c: &mut Cv, f: &F) -> P {
    let (g, k) = contact_sizes(c, f);
    c.leads(f, g);
    c.fl(f, &[(g, 0.0), (g, -k * 0.7)]);
    c.fl(f, &[(-g, 0.0), (g * 1.12, -k * 0.55)]);
    f.at(0.0, -k * 0.25)
}

/// The operator line of a switch: dashed from the blade's middle `from` out across the line by `len`, ending at the place it gives.
pub(in crate::stencil) fn operator(c: &mut Cv, f: &F, from: P, len: f64) -> P {
    let to = (from.0 + f.n.0 * len, from.1 + f.n.1 * len);
    dashed(c, from, to, 3);
    to
}
