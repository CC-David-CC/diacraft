//! **DiaCraft's own drawings** of the family: the masters no Tabler icon serves, and the marks two masters add to one,
//! each drawn from its M18 words on the Icons family's 24 by 24 grid (x right, y down) with the set's stroke and round ends. A fingertip is a small
//! circle, as the set's swipe icons draw it. None traces any other drawing.

use crate::stencil::family_icons::art::Pen;
use crate::stencil::maths::SameMaths;

/// The length of an arrowhead's two strokes, and the angle each makes with the shaft, in degrees.
const HEAD: f64 = 3.0;
const HEAD_ANGLE: f64 = 40.0;

/// The point `length` from (x, y) at `deg` degrees (0 to the right, 90 down).
fn toward(x: f64, y: f64, deg: f64, length: f64) -> (f64, f64) {
    let r = deg.to_radians();
    (x + length * r.same_cos(), y + length * r.same_sin())
}

/// An arrowhead with its tip at (x, y), pointing at `deg` degrees: two strokes back from the tip, a run of its own.
fn head(pen: &mut Pen, x: f64, y: f64, deg: f64) {
    let back = deg + 180.0;
    let a = toward(x, y, back - HEAD_ANGLE, HEAD);
    let b = toward(x, y, back + HEAD_ANGLE, HEAD);
    pen.poly(&[a, (x, y), b]);
}

/// An arc of a circle about (cx, cy) from the angle `from` to `to` (degrees, 0 to the right, 90 down), a run of its own: the pen is lifted first, so
/// that the arc is not joined to the run before it.
fn arc(pen: &mut Pen, cx: f64, cy: f64, r: f64, from: f64, to: f64) {
    pen.m(cx, cy);
    pen.arc(cx, cy, r, r, from, to);
}

/// A straight arrow from (x1, y1) to its tip at (x2, y2).
fn arrow(pen: &mut Pen, x1: f64, y1: f64, x2: f64, y2: f64) {
    pen.line(x1, y1, x2, y2);
    head(pen, x2, y2, (y2 - y1).same_atan2(x2 - x1).to_degrees());
}

/// Tooltip: "a small rectangle of text under a pointer" — a pointer above a small box with two lines of text.
pub(super) fn tooltip(pen: &mut Pen) {
    pen.polygon(&[(8.0, 1.0), (8.0, 11.0), (10.2, 9.2), (11.8, 12.6), (13.4, 11.8), (11.8, 8.4), (14.6, 8.2)]);
    pen.rounded(6.0, 14.0, 18.0, 22.5, 1.5);
    pen.line(8.5, 17.0, 15.5, 17.0);
    pen.line(8.5, 19.8, 13.5, 19.8);
}

/// Hard drive: "a flat drive box with a light" — a flat box with a slot and a light at its right.
pub(super) fn hard_drive(pen: &mut Pen) {
    pen.rounded(3.0, 6.0, 21.0, 18.0, 2.0);
    pen.line(6.5, 12.0, 12.0, 12.0);
    pen.dot(17.5, 12.0);
}

/// Sort: "two arrows, one up and one down, beside lines" — three shortening lines, an arrow up and an arrow down.
pub(super) fn sort(pen: &mut Pen) {
    pen.line(2.0, 5.0, 9.0, 5.0);
    pen.line(2.0, 12.0, 7.0, 12.0);
    pen.line(2.0, 19.0, 5.0, 19.0);
    arrow(pen, 13.0, 22.0, 13.0, 2.0);
    arrow(pen, 19.0, 2.0, 19.0, 22.0);
}

/// Wireless: "three arcs above a dot (the wireless sign)".
pub(super) fn wireless(pen: &mut Pen) {
    for r in [4.5, 9.0, 13.5] {
        arc(pen, 12.0, 19.0, r, 225.0, 315.0);
    }
    pen.dot(12.0, 19.0);
}

/// Double tap: "a fingertip with two rings" — a fingertip under two ripples.
pub(super) fn double_tap(pen: &mut Pen) {
    pen.circle(12.0, 15.0, 3.0);
    arc(pen, 12.0, 15.0, 6.5, 160.0, 380.0);
    arc(pen, 12.0, 15.0, 10.0, 160.0, 380.0);
}

/// Touch and hold: "a fingertip with a filled ring" — a pressed fingertip in a ring of two lines.
pub(super) fn touch_and_hold(pen: &mut Pen) {
    pen.circle(12.0, 12.0, 3.0);
    pen.dot(12.0, 12.0);
    pen.circle(12.0, 12.0, 7.0);
    pen.circle(12.0, 12.0, 9.0);
}

/// Vertical scroll: "a fingertip with up and down arrows".
pub(super) fn vertical_scroll(pen: &mut Pen) {
    pen.circle(12.0, 12.0, 3.0);
    arrow(pen, 12.0, 7.0, 12.0, 2.0);
    arrow(pen, 12.0, 17.0, 12.0, 22.0);
}

/// Horizontal scroll: "a fingertip with left and right arrows".
pub(super) fn horizontal_scroll(pen: &mut Pen) {
    pen.circle(12.0, 12.0, 3.0);
    arrow(pen, 7.0, 12.0, 2.0, 12.0);
    arrow(pen, 17.0, 12.0, 22.0, 12.0);
}

/// Flick up: "a fingertip with a short fast arrow up" — a fingertip, an arrow up from it and two speed lines beside the arrow.
pub(super) fn flick_up(pen: &mut Pen) {
    pen.circle(12.0, 18.0, 3.0);
    arrow(pen, 12.0, 13.0, 12.0, 3.0);
    pen.line(7.0, 12.0, 7.0, 7.0);
    pen.line(17.0, 12.0, 17.0, 7.0);
}

/// Flick down: "a fingertip with a short fast arrow down" — a fingertip, an arrow down from it and two speed lines beside the arrow.
pub(super) fn flick_down(pen: &mut Pen) {
    pen.circle(12.0, 6.0, 3.0);
    arrow(pen, 12.0, 11.0, 12.0, 21.0);
    pen.line(7.0, 12.0, 7.0, 17.0);
    pen.line(17.0, 12.0, 17.0, 17.0);
}

/// Rotate: "two fingertips with a curved arrow" — two fingertips under an arrow turning over them.
pub(super) fn two_finger_rotate(pen: &mut Pen) {
    pen.circle(7.0, 16.0, 2.5);
    pen.circle(17.0, 16.0, 2.5);
    let (from, to, r) = (195.0, 345.0, 9.0);
    arc(pen, 12.0, 16.0, r, from, to);
    let (x, y) = toward(12.0, 16.0, to, r);
    // The tangent of the arc at its end, the way it turns (the angle grows clockwise on the grid).
    head(pen, x, y, to + 90.0);
}

/// Pinch and Zoom: "two fingertips with arrows pointing together".
pub(super) fn pinch(pen: &mut Pen) {
    pen.circle(5.0, 5.0, 2.5);
    pen.circle(19.0, 19.0, 2.5);
    arrow(pen, 7.5, 7.5, 11.0, 11.0);
    arrow(pen, 16.5, 16.5, 13.0, 13.0);
}

/// Spread: "two fingertips with arrows pointing apart".
pub(super) fn spread(pen: &mut Pen) {
    pen.circle(9.5, 9.5, 2.5);
    pen.circle(14.5, 14.5, 2.5);
    arrow(pen, 7.5, 7.5, 3.0, 3.0);
    arrow(pen, 16.5, 16.5, 21.0, 21.0);
}

/// Date, over the set's calendar: "a calendar page with a number" — the figure 1 under the calendar's top line.
pub(super) fn date_number(pen: &mut Pen) {
    pen.poly(&[(10.5, 14.5), (12.0, 13.5), (12.0, 18.5)]);
    pen.line(10.5, 18.5, 13.5, 18.5);
}

/// Unread message, over the set's envelope: "a closed envelope with a dot" — a dot at its upper right corner.
pub(super) fn unread_dot(pen: &mut Pen) {
    pen.circle(20.0, 5.0, 2.5);
}
