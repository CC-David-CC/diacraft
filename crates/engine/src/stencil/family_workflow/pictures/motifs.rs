//! The small figures the pictograms share: a person, a sheet of paper, a coin, a block arrow, a gear, a lens and the like. Each is drawn at a place and a size of the canvas.

use super::super::pen::{At, Ink, Pen};
use crate::stencil::maths::SameMaths;

/// A head and shoulders: `height` tall, standing on `base` with its middle at `cx`; the shoulders are 0.75 of the height wide.
pub(super) fn figure(p: &mut Pen, cx: f64, base: f64, height: f64, ink: Ink) {
    let w = height * 0.72;
    p.dome(ink, cx - w / 2.0, base, w, height * 0.55, height * 0.28);
    p.circle(ink, (cx, base + height * 0.78), height * 0.2);
}

/// A sheet of paper with its top right corner folded down.
pub(super) fn sheet(p: &mut Pen, x: f64, y: f64, w: f64, h: f64) {
    let fold = w.min(h) * 0.24;
    let (r, t) = (x + w, y + h);
    p.poly(Ink::Paper, &[(x, y), (r, y), (r, t - fold), (r - fold, t), (x, t)]);
    p.poly(Ink::Sky, &[(r - fold, t), (r, t - fold), (r - fold, t - fold)]);
}

/// `count` level lines of text from (`x`, `top`) downwards, `gap` apart, `w` long; the last one is shorter.
pub(super) fn text_lines(p: &mut Pen, x: f64, top: f64, w: f64, gap: f64, count: u8) {
    for n in 0..count {
        let y = top - gap * f64::from(n);
        let length = if n + 1 == count { w * 0.62 } else { w };
        p.stroke(Ink::Slate, None, &[(x, y), (x + length, y)]);
    }
}

/// A coin: a gold disc with an inner ring and a short mark.
pub(super) fn coin(p: &mut Pen, (cx, cy): At, r: f64) {
    p.circle(Ink::Gold, (cx, cy), r);
    p.ring(Ink::Line, Some(0.5), (cx, cy), r * 0.62, r * 0.62);
    p.stroke(Ink::Line, Some(0.75), &[(cx, cy - r * 0.34), (cx, cy + r * 0.34)]);
}

/// A stack of `count` coins seen at a slant, standing on `base`.
pub(super) fn coin_stack(p: &mut Pen, cx: f64, base: f64, rx: f64, thick: f64, count: u8) {
    for n in 0..count {
        let y = base + thick * f64::from(n) + thick / 2.0;
        p.ellipse(Ink::Gold, (cx, y), rx, thick * 0.9);
    }
    p.ring(Ink::Line, Some(0.4), (cx, base + thick * f64::from(count) - thick / 2.0), rx * 0.55, thick * 0.4);
}

/// A block arrow from `tail` to `tip` with a shaft `shaft` wide and a head twice and a half as wide.
pub(super) fn arrow(p: &mut Pen, ink: Ink, (x0, y0): At, (x1, y1): At, shaft: f64) {
    let (dx, dy) = (x1 - x0, y1 - y0);
    let length = dx.same_hypot(dy);
    if length <= 0.0 {
        return;
    }
    let (ux, uy) = (dx / length, dy / length);
    let (nx, ny) = (-uy, ux);
    let head = (shaft * 2.4).min(length);
    let neck = (x1 - ux * head * 0.8, y1 - uy * head * 0.8);
    let at = |(x, y): At, s: f64| (x + nx * s, y + ny * s);
    p.poly(
        ink,
        &[
            at((x0, y0), shaft / 2.0),
            at(neck, shaft / 2.0),
            at(neck, head / 2.0),
            (x1, y1),
            at(neck, -head / 2.0),
            at(neck, -shaft / 2.0),
            at((x0, y0), -shaft / 2.0),
        ],
    );
}

/// A gear of `teeth` teeth round (`cx`, `cy`) of outer radius `r`, with its hub.
pub(super) fn gear(p: &mut Pen, centre: At, r: f64, teeth: u8, ink: Ink) {
    hubbed_gear(p, centre, r, teeth, ink, Ink::Paper);
}

/// [`gear`] with the ink of its hub.
pub(super) fn hubbed_gear(p: &mut Pen, (cx, cy): At, r: f64, teeth: u8, ink: Ink, hub: Ink) {
    let teeth = teeth.clamp(5, 12);
    let step = std::f64::consts::TAU / f64::from(teeth);
    let inner = r * 0.76;
    let mut ring = Vec::with_capacity(usize::from(teeth) * 4);
    for n in 0..teeth {
        let a = step * f64::from(n);
        for (turn, radius) in [(-0.30, inner), (-0.17, r), (0.17, r), (0.30, inner)] {
            let angle = a + step * turn;
            ring.push((cx + radius * angle.same_cos(), cy + radius * angle.same_sin()));
        }
    }
    p.poly(ink, &ring);
    p.circle(hub, (cx, cy), r * 0.27);
}

/// A magnifying glass: a lens round (`cx`, `cy`) of radius `r` and a handle down to the right.
pub(super) fn lens(p: &mut Pen, (cx, cy): At, r: f64) {
    let (a, b) = ((cx + r * 0.66, cy - r * 0.76), (cx + r * 1.7, cy - r * 1.78));
    arrow_bar(p, Ink::Slate, a, b, r * 0.34);
    p.circle(Ink::Sky, (cx, cy), r);
    p.ring(Ink::Line, Some(1.5), (cx, cy), r, r);
    p.curve(Ink::Paper, Some(1.0), (cx - r * 0.62, cy + r * 0.1), (cx - r * 0.42, cy + r * 0.46), (cx - r * 0.05, cy + r * 0.62));
}

/// A straight bar from `from` to `to`, `w` wide.
pub(super) fn arrow_bar(p: &mut Pen, ink: Ink, (x0, y0): At, (x1, y1): At, w: f64) {
    let (dx, dy) = (x1 - x0, y1 - y0);
    let length = dx.same_hypot(dy);
    if length <= 0.0 {
        return;
    }
    let (nx, ny) = (-dy / length * w / 2.0, dx / length * w / 2.0);
    p.poly(ink, &[(x0 + nx, y0 + ny), (x1 + nx, y1 + ny), (x1 - nx, y1 - ny), (x0 - nx, y0 - ny)]);
}

/// A tick of strokes in the middle of a box of side `s` round (`cx`, `cy`).
pub(super) fn tick(p: &mut Pen, ink: Ink, (cx, cy): At, s: f64, pt: f64) {
    p.stroke(ink, Some(pt), &[(cx - s * 0.5, cy), (cx - s * 0.12, cy - s * 0.38), (cx + s * 0.55, cy + s * 0.4)]);
}

/// A saltire cross of strokes round (`cx`, `cy`) with arms of `s`.
pub(super) fn cross(p: &mut Pen, ink: Ink, (cx, cy): At, s: f64, pt: f64) {
    p.strokes(ink, Some(pt), &[&[(cx - s, cy - s), (cx + s, cy + s)], &[(cx - s, cy + s), (cx + s, cy - s)]]);
}

/// A monitor on its stand, with a screen of `ink`.
pub(super) fn monitor(p: &mut Pen, x: f64, y: f64, w: f64, h: f64, screen: Ink) {
    let foot = h * 0.18;
    p.poly(Ink::Slate, &[(x + w * 0.4, y + foot), (x + w * 0.6, y + foot), (x + w * 0.68, y), (x + w * 0.32, y)]);
    p.round(Ink::Slate, x, y + foot, w, h - foot, w.min(h) * 0.06);
    p.bar(screen, x + w * 0.07, y + foot + (h - foot) * 0.11, w * 0.86, (h - foot) * 0.78);
}

/// A closed carton seen from above and the front: the front, the top and the side as three faces.
pub(super) fn carton(p: &mut Pen, x: f64, y: f64, w: f64, h: f64, d: f64) {
    let (r, t) = (x + w - d, y + h - d);
    p.poly(Ink::Gold, &[(x, y), (r, y), (r, t), (x, t)]);
    p.poly(Ink::Paper, &[(x, t), (r, t), (x + w, y + h), (x + d, y + h)]);
    p.poly(Ink::Rust, &[(r, y), (x + w, y + d), (x + w, y + h), (r, t)]);
    p.stroke(Ink::Line, Some(0.75), &[(x + (w - d) * 0.5, t), (x + (w - d) * 0.5, t - (h - d) * 0.28)]);
}

/// An envelope.
pub(super) fn envelope(p: &mut Pen, x: f64, y: f64, w: f64, h: f64) {
    p.rect(Ink::Paper, x, y, w, h);
    p.line(&[(x, y + h), (x + w / 2.0, y + h * 0.42), (x + w, y + h)]);
    p.strokes(Ink::Line, Some(0.5), &[&[(x, y), (x + w * 0.36, y + h * 0.52)], &[(x + w, y), (x + w * 0.64, y + h * 0.52)]]);
}

/// A bar chart: `heights` as shares of `h`, standing on (`x`, `y`) over a width of `w`.
pub(super) fn bars(p: &mut Pen, x: f64, y: f64, w: f64, h: f64, heights: &[f64]) {
    let inks = [Ink::Teal, Ink::Rust, Ink::Leaf, Ink::Plum];
    let slot = w / f64::from(u8::try_from(heights.len().max(1)).unwrap_or(1));
    for ((n, share), ink) in heights.iter().enumerate().zip(inks.iter().cycle()) {
        let left = x + slot * f64::from(u8::try_from(n).unwrap_or(0));
        p.rect(*ink, left + slot * 0.15, y, slot * 0.7, h * share);
    }
    p.line(&[(x, y), (x + w, y)]);
}

/// An easel that holds a board with a bar chart: three legs, the board between `y + legs` and the top.
pub(super) fn easel(p: &mut Pen, x: f64, y: f64, w: f64, h: f64) {
    let board = y + h * 0.36;
    p.strokes(
        Ink::Line,
        Some(1.5),
        &[
            &[(x + w * 0.5, board), (x + w * 0.5, y + h * 0.05)],
            &[(x + w * 0.22, board), (x + w * 0.08, y)],
            &[(x + w * 0.78, board), (x + w * 0.92, y)],
        ],
    );
    p.rect(Ink::Paper, x, board, w, h * 0.62);
    bars(p, x + w * 0.14, board + h * 0.1, w * 0.72, h * 0.42, &[0.45, 0.72, 0.95]);
    p.bar(Ink::Slate, x, board + h * 0.62 - h * 0.035, w, h * 0.035);
}

/// A building of `cols` by `rows` windows with its foot on `y`.
pub(super) fn block(p: &mut Pen, ink: Ink, (x, y, w, h): (f64, f64, f64, f64), (cols, rows): (u8, u8)) {
    p.rect(ink, x, y, w, h);
    let (cw, rh) = (w / f64::from(cols.max(1)), h / (f64::from(rows) + 0.5));
    for col in 0..cols {
        for row in 0..rows {
            p.bar(Ink::Paper, x + cw * f64::from(col) + cw * 0.25, y + rh * (f64::from(row) + 0.65), cw * 0.5, rh * 0.5);
        }
    }
}
