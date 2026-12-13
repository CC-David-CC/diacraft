//! Our own figures of the Switches and Relays masters, written from the words of each look in (M18) and the
//! points it records (`facts.rs`): contacts are a blade hinged at one fixed contact, and an operator is a dashed line from the blade to its mark.

use super::super::kit::{Cv, F, P};
use super::super::parts::{self, brk, contact_sizes, dashed, make, operator};
use crate::stencil::maths::SameMaths;

/// A rectangle with a lead from the middle of each long side to points 0 and 1; gives its box.
fn coil(c: &mut Cv) -> (f64, f64, f64, f64) {
    let f = c.between(0, 1);
    let t = f.half * 0.42;
    let b = (f.half * 0.9).min(c.across(&f) * 0.95);
    c.leads(&f, t);
    c.frect(&f, -t, -b, t, b);
    let (a, z) = (f.at(-t, -b), f.at(t, b));
    (a.0.min(z.0), a.1.min(z.1), a.0.max(z.0), a.1.max(z.1))
}

pub(in crate::stencil) fn relay(c: &mut Cv) {
    let (x0, y0, x1, y1) = coil(c);
    let ac = c.not_is("SubType", "Alternating-current");
    let w = (x1 - x0) * 0.22;
    c.hidden_when(&ac, |c| c.wave((x0 + w * 0.3, (y0 + y1) / 2.0), (x0 + w * 1.6, (y0 + y1) / 2.0), 1, (y1 - y0) * 0.15));
    let slow = c.not_is("SubType", "Slow-release");
    c.solid_when(&slow, &[(x0, y0), (x0 + w * 0.5, y0), (x0 + w * 0.5, y1), (x0, y1)]);
}

pub(in crate::stencil) fn relay_coil(c: &mut Cv) {
    let f = c.between(0, 1);
    let t = (f.half * 0.42).min(c.across(&f) * 0.9);
    let b = f.half * 0.45;
    c.leads(&f, b);
    c.frect(&f, -b, -t, b, t);
}

pub(in crate::stencil) fn relay_contacts(c: &mut Cv) {
    let f = c.between(0, 1);
    let g = f.half * 0.15;
    let p = (f.half * 0.45).min(c.across(&f) * 0.85);
    c.leads(&f, g);
    c.fl(&f, &[(-g, -p), (-g, p)]);
    c.fl(&f, &[(g, -p), (g, p)]);
}

pub(in crate::stencil) fn make_contact(c: &mut Cv) {
    let f = c.between(0, 1);
    make(c, &f);
}

pub(in crate::stencil) fn break_contact(c: &mut Cv) {
    let f = c.between(0, 1);
    brk(c, &f);
}

pub(in crate::stencil) fn two_way_contact(c: &mut Cv) {
    let (common, a, b) = (c.pt(0), c.pt(1), c.pt(2));
    let hinge = (common.0, c.h * 0.3);
    c.line(&[common, hinge]);
    let (ta, tb) = ((a.0, c.h * 0.72), (b.0, c.h * 0.72));
    c.line(&[a, ta]);
    c.line(&[b, tb]);
    c.line(&[hinge, ((ta.0 + tb.0) / 2.0, c.h * 0.68)]);
}

pub(in crate::stencil) fn change_over_contact(c: &mut Cv) {
    let (common, a, b) = (c.pt(0), c.pt(1), c.pt(2));
    let hinge = (common.0, c.h * 0.3);
    c.line(&[common, hinge]);
    let ta = (a.0, c.h * 0.7);
    let tb = (b.0, c.h * 0.7);
    c.line(&[a, ta]);
    c.line(&[b, tb, (tb.0 + c.w * 0.08, tb.1)]);
    c.line(&[hinge, (tb.0 + c.w * 0.04, tb.1 - c.h * 0.03)]);
}

pub(in crate::stencil) fn passing_make_contact(c: &mut Cv) {
    let f = c.between(0, 1);
    let mid = make(c, &f);
    let (g, _) = contact_sizes(c, &f);
    let tip = (mid.0 + f.n.0 * g * 0.5, mid.1 + f.n.1 * g * 0.5);
    c.chevron(tip, mid, g * 0.25, g * 0.12);
    c.line(&[mid, tip]);
}

pub(in crate::stencil) fn spst(c: &mut Cv) {
    let f = c.between(0, 1);
    make(c, &f);
}

pub(in crate::stencil) fn spdt(c: &mut Cv) {
    let (a, common, b) = (c.pt(0), c.pt(1), c.pt(2));
    let hinge = (c.w * 0.35, common.1);
    c.line(&[common, hinge]);
    let (ta, tb) = ((c.w * 0.72, a.1), (c.w * 0.72, b.1));
    c.line(&[a, ta]);
    c.line(&[b, tb]);
    c.line(&[hinge, (ta.0, (ta.1 + tb.1) / 2.0 + c.h * 0.08)]);
}

/// A make contact between two places, its blade's middle.
fn make_between(c: &mut Cv, a: P, b: P) -> P {
    let f = c.line_frame(a, b);
    make(c, &f)
}

pub(in crate::stencil) fn dpst(c: &mut Cv) {
    let (a1, a0, b0, b1) = (c.pt(0), c.pt(1), c.pt(2), c.pt(3));
    let m1 = make_between(c, a0, a1);
    let m2 = make_between(c, b0, b1);
    dashed(c, m1, m2, 4);
}

pub(in crate::stencil) fn dpdt(c: &mut Cv) {
    let (l1, r1, l2, r2) = (c.pt(0), c.pt(1), c.pt(2), c.pt(3));
    let mut mids = Vec::new();
    for (l, r) in [(l1, r1), (l2, r2)] {
        let hinge = (c.w * 0.3, l.1);
        c.line(&[l, hinge]);
        let top = (c.w * 0.75, l.1 + c.h * 0.13);
        let bottom = (c.w * 0.75, l.1 - c.h * 0.13);
        c.line(&[top, (r.0.min(c.w), top.1)]);
        c.line(&[bottom, (r.0.min(c.w), bottom.1), r]);
        c.line(&[hinge, (c.w * 0.72, l.1 + c.h * 0.05)]);
        mids.push((c.w * 0.5, l.1 + c.h * 0.025));
    }
    dashed(c, mids[0], mids[1], 4);
}

pub(in crate::stencil) fn manual_switch(c: &mut Cv) {
    let f = c.between(0, 1);
    let mid = make(c, &f);
    let (g, _) = contact_sizes(c, &f);
    let end = operator(c, &f, mid, g * 1.2);
    let t = g * 0.4;
    c.line(&[(end.0 - f.u.0 * t, end.1 - f.u.1 * t), (end.0 + f.u.0 * t, end.1 + f.u.1 * t)]);
}

pub(in crate::stencil) fn selector_switch(c: &mut Cv) {
    let hinge_p = c.pt(0);
    let hinge = (c.w * 0.1, hinge_p.1);
    c.line(&[hinge_p, hinge]);
    let mut tips = Vec::new();
    for k in 1..=4 {
        let p = c.pt(k);
        let t = (c.w * 0.82, p.1);
        c.line(&[p, t]);
        c.circle(t.0 - c.w * 0.03, t.1, c.w * 0.03);
        tips.push(t);
    }
    c.line(&[hinge, (tips[0].0 - c.w * 0.08, tips[0].1)]);
}

pub(in crate::stencil) fn shorting_selector(c: &mut Cv) {
    let hinge_p = c.pt(0);
    let hinge = (c.w * 0.15, hinge_p.1);
    c.line(&[hinge_p, hinge]);
    let mut tips = Vec::new();
    for k in 1..=4 {
        let p = c.pt(k);
        let t = (p.0 - c.w * 0.1, p.1);
        c.line(&[p, t]);
        tips.push(t);
    }
    let a = (tips[0].0 - c.w * 0.05, tips[0].1);
    c.line(&[hinge, a]);
    c.line(&[(a.0, a.1 - c.h * 0.03), (tips[1].0 - c.w * 0.04, tips[1].1 + c.h * 0.03)]);
}

pub(in crate::stencil) fn m_2_position_switch(c: &mut Cv) {
    let (a, b, d) = (c.pt(0), c.pt(1), c.pt(2));
    let hinge = (c.w * 0.5, c.h * 0.15);
    c.line(&[b, hinge]);
    let (ta, td) = ((c.w * 0.12, c.h * 0.5), (c.w * 0.88, c.h * 0.5));
    c.line(&[a, ta]);
    c.line(&[d, td]);
    let top = c.pt(3);
    c.line(&[top, (top.0, c.h * 0.85)]);
    c.line(&[hinge, (ta.0 + c.w * 0.05, ta.1 + c.h * 0.03)]);
}

/// A pivoting blade from the middle to the first of `points`, each point led to a contact on the circle about the middle.
fn rotary(c: &mut Cv, points: &[usize]) {
    let (cx, cy) = c.mid();
    let r = c.w.min(c.h) * 0.36;
    c.dot(cx, cy, r * 0.1);
    for (n, at) in points.iter().enumerate() {
        let p = c.pt(*at);
        let a = (p.1 - cy).same_atan2(p.0 - cx);
        let on = (cx + r * a.same_cos(), cy + r * a.same_sin());
        c.line(&[p, on]);
        c.circle(on.0 - r * 0.1 * a.same_cos(), on.1 - r * 0.1 * a.same_sin(), r * 0.1);
        if n == 0 {
            c.line(&[(cx, cy), (cx + r * 0.78 * a.same_cos(), cy + r * 0.78 * a.same_sin())]);
        }
    }
}

pub(in crate::stencil) fn m_3_position_switch(c: &mut Cv) {
    rotary(c, &[2, 0, 1]);
}

pub(in crate::stencil) fn m_4_position_switch(c: &mut Cv) {
    rotary(c, &[2, 3, 0, 1]);
}

/// A break contact with its operator line and a mark the closure draws at the line's end.
fn break_with(c: &mut Cv, mark: impl FnOnce(&mut Cv, &F, P, f64)) {
    let f = c.between(0, 1);
    let mid = brk(c, &f);
    let (g, _) = contact_sizes(c, &f);
    let flip = F { n: (-f.n.0, -f.n.1), ..f };
    let end = operator(c, &flip, mid, g * 1.0);
    mark(c, &flip, end, g);
}

/// A make contact with its operator line and a mark the closure draws at the line's end.
fn make_with(c: &mut Cv, a: usize, b: usize, mark: impl FnOnce(&mut Cv, &F, P, f64)) {
    let f = c.between(a, b);
    let mid = make(c, &f);
    let (g, _) = contact_sizes(c, &f);
    let end = operator(c, &f, mid, g * 1.0);
    mark(c, &f, end, g);
}

/// A short bar across the operator line's end.
fn t_bar(c: &mut Cv, f: &F, end: P, g: f64) {
    let t = g * 0.4;
    c.line(&[(end.0 - f.u.0 * t, end.1 - f.u.1 * t), (end.0 + f.u.0 * t, end.1 + f.u.1 * t)]);
}

/// The spring return: a small triangle at the operator line's end.
fn spring(c: &mut Cv, f: &F, end: P, g: f64) {
    let t = g * 0.3;
    let tip = (end.0 + f.n.0 * t, end.1 + f.n.1 * t);
    c.outline(&[(end.0 - f.u.0 * t, end.1 - f.u.1 * t), (end.0 + f.u.0 * t, end.1 + f.u.1 * t), tip]);
}

pub(in crate::stencil) fn stay_put(c: &mut Cv) {
    break_with(c, |c, f, end, g| {
        let t = g * 0.25;
        c.line(&[(end.0 - f.u.0 * t, end.1 - f.u.1 * t), (end.0 + f.n.0 * t, end.1 + f.n.1 * t), (end.0 + f.u.0 * t, end.1 + f.u.1 * t)]);
    });
}

pub(in crate::stencil) fn spring_return(c: &mut Cv) {
    break_with(c, spring);
}

pub(in crate::stencil) fn spring_return_2(c: &mut Cv) {
    make_with(c, 0, 1, spring);
}

pub(in crate::stencil) fn spring_return_3(c: &mut Cv) {
    let f = c.between(0, 1);
    let mid = make(c, &f);
    let (g, _) = contact_sizes(c, &f);
    let flip = F { n: (-f.n.0, -f.n.1), ..f };
    let end = operator(c, &flip, mid, g * 1.0);
    spring(c, &flip, end, g);
}

/// A push-button head: the T-bar, or a mushroom head while the SubType row reads so.
fn push_head(c: &mut Cv, f: &F, end: P, g: f64) {
    t_bar(c, f, end, g);
    let mushroom = c.not_is("SubType", "Mushroom Head");
    c.hidden_when(&mushroom, |c| {
        let r = g * 0.4;
        let a = (end.0 - f.u.0 * r, end.1 - f.u.1 * r);
        let b = (end.0 + f.u.0 * r, end.1 + f.u.1 * r);
        c.arc(a, (end.0 + f.n.0 * r, end.1 + f.n.1 * r), b);
    });
}

pub(in crate::stencil) fn pushbutton_make(c: &mut Cv) {
    make_with(c, 0, 1, push_head);
}

pub(in crate::stencil) fn pushbutton_break(c: &mut Cv) {
    break_with(c, push_head);
}

pub(in crate::stencil) fn pushbutton_2_circuit(c: &mut Cv) {
    let (top_l, low_l, low_r, top_r) = (c.pt(0), c.pt(1), c.pt(2), c.pt(3));
    let f1 = c.line_frame(top_l, top_r);
    let m1 = brk(c, &f1);
    let f2 = c.line_frame(low_l, low_r);
    let m2 = make(c, &f2);
    let (g, _) = contact_sizes(c, &f1);
    dashed(c, m2, m1, 3);
    let end = operator(c, &f1, m1, g * 0.9);
    t_bar(c, &f1, end, g);
}

/// The limit switch's bent foot under the blade.
fn foot(c: &mut Cv, f: &F, end: P, g: f64) {
    let t = g * 0.35;
    c.line(&[(end.0 - f.u.0 * t, end.1 - f.u.1 * t), end, (end.0 + f.u.0 * t + f.n.0 * t, end.1 + f.u.1 * t + f.n.1 * t)]);
}

pub(in crate::stencil) fn limit_switch(c: &mut Cv) {
    let f = c.between(0, 1);
    let mid = make(c, &f);
    let (g, k) = contact_sizes(c, &f);
    let _ = mid;
    let at = f.at(g * 0.3, k * 0.5);
    let below = f.at(g * 0.3, k * 0.5 + g * 0.3);
    c.line(&[at, below, f.at(g * 0.6, k * 0.5 + g * 0.45)]);
}

pub(in crate::stencil) fn limit_switch_n_o(c: &mut Cv) {
    limit_switch(c);
}

pub(in crate::stencil) fn limit_switch_n_c(c: &mut Cv) {
    break_with(c, foot);
}

pub(in crate::stencil) fn proximity_limit_switch(c: &mut Cv) {
    make_with(c, 0, 1, |c, f, end, g| {
        let t = g * 0.3;
        let at = |s: f64, n: f64| (end.0 + f.u.0 * s + f.n.0 * n, end.1 + f.u.1 * s + f.n.1 * n);
        c.outline(&[at(0.0, 0.0), at(t, t), at(0.0, 2.0 * t), at(-t, t)]);
    });
}

pub(in crate::stencil) fn inertia_switch(c: &mut Cv) {
    make_with(c, 0, 1, |c, f, end, g| {
        let r = g * 0.22;
        c.dot(end.0 + f.n.0 * r, end.1 + f.n.1 * r, r);
    });
}

/// A small oval tube with the drop of mercury, its contacts led through the wall to the points.
fn mercury(c: &mut Cv, tilt: f64) {
    let (cx, cy) = c.mid();
    let (rx, ry) = (c.w * 0.36, c.h * 0.2);
    c.ellipse(cx, cy + tilt, rx, ry);
    c.dot(cx - rx * 0.45, cy + tilt - ry * 0.35, ry * 0.4);
    for k in 0..c.ee.facts.points.len() {
        let p = c.pt(k);
        let x = p.0.clamp(cx - rx * 0.7, cx + rx * 0.7);
        let y = if p.1 > cy { cy + tilt + ry * 0.4 } else { cy + tilt - ry * 0.4 };
        c.line(&[p, (x, p.1.clamp(y.min(p.1), y.max(p.1))), (x, y)]);
    }
}

pub(in crate::stencil) fn mercury_switch(c: &mut Cv) {
    mercury(c, 0.0);
}

pub(in crate::stencil) fn mercury_switch_2(c: &mut Cv) {
    mercury(c, 0.0);
}

/// The diaphragm: a small half circle at the operator line's end.
fn diaphragm(c: &mut Cv, f: &F, end: P, g: f64) {
    let r = g * 0.3;
    let a = (end.0 - f.u.0 * r, end.1 - f.u.1 * r);
    let b = (end.0 + f.u.0 * r, end.1 + f.u.1 * r);
    c.line(&[a, b]);
    c.arc(a, (end.0 + f.n.0 * r, end.1 + f.n.1 * r), b);
}

pub(in crate::stencil) fn pressure_actuated(c: &mut Cv) {
    make_with(c, 0, 1, diaphragm);
}

pub(in crate::stencil) fn temperature_actuated(c: &mut Cv) {
    make_with(c, 0, 1, |c, f, end, g| {
        let far = (end.0 + f.n.0 * g * 0.6, end.1 + f.n.1 * g * 0.6);
        c.zigzag(end, far, 2, g * 0.12);
    });
}

pub(in crate::stencil) fn temperature_switch(c: &mut Cv) {
    make_with(c, 0, 1, |c, f, end, g| {
        let r = g * 0.14;
        let bulb = (end.0 + f.n.0 * g * 0.6, end.1 + f.n.1 * g * 0.6);
        c.line(&[end, (bulb.0 - f.n.0 * r, bulb.1 - f.n.1 * r)]);
        c.circle(bulb.0, bulb.1, r);
    });
}

pub(in crate::stencil) fn thermostat(c: &mut Cv) {
    let f = c.between(0, 1);
    let (g, k) = contact_sizes(c, &f);
    c.leads(&f, g);
    c.fl(&f, &[(g, 0.0), (g, -k * 0.7)]);
    c.fl(&f, &[(-g, 0.0), (g * 1.12, -k * 0.55)]);
    c.fl(&f, &[(-g, k * 0.12), (g * 1.12, -k * 0.43)]);
}

/// A vane in a pipe at the operator line's end.
fn vane(c: &mut Cv, f: &F, end: P, g: f64) -> P {
    let t = g * 0.35;
    let at = |s: f64, n: f64| (end.0 + f.u.0 * s + f.n.0 * n, end.1 + f.u.1 * s + f.n.1 * n);
    c.line(&[at(-t, t * 0.4), at(t, t * 0.4)]);
    c.line(&[at(-t, t * 1.6), at(t, t * 1.6)]);
    c.line(&[at(0.0, 0.0), at(t * 0.4, t * 1.2)]);
    at(0.0, t)
}

pub(in crate::stencil) fn flow_actuated(c: &mut Cv) {
    make_with(c, 0, 1, |c, f, end, g| {
        vane(c, f, end, g);
    });
}

pub(in crate::stencil) fn gas_flow_actuated(c: &mut Cv) {
    make_with(c, 0, 1, |c, f, end, g| {
        let mid = vane(c, f, end, g);
        c.circle(mid.0 - f.u.0 * g * 0.2, mid.1 - f.u.1 * g * 0.2, g * 0.09);
    });
}

/// A float on a level line at the operator line's end.
fn float(c: &mut Cv, f: &F, end: P, g: f64) {
    let r = g * 0.18;
    let at = |s: f64, n: f64| (end.0 + f.u.0 * s + f.n.0 * n, end.1 + f.u.1 * s + f.n.1 * n);
    let o = at(0.0, r);
    c.circle(o.0, o.1, r);
    c.line(&[at(-g * 0.4, r), at(-r * 1.1, r)]);
    c.line(&[at(r * 1.1, r), at(g * 0.4, r)]);
}

pub(in crate::stencil) fn liquid_level_actuated(c: &mut Cv) {
    make_with(c, 0, 1, float);
}

pub(in crate::stencil) fn liquid_level_actuated_2(c: &mut Cv) {
    make_with(c, 0, 1, float);
}

pub(in crate::stencil) fn safety_interlock(c: &mut Cv) {
    break_with(c, |c, f, end, g| {
        let r = g * 0.2;
        let at = |s: f64, n: f64| (end.0 + f.u.0 * s + f.n.0 * n, end.1 + f.u.1 * s + f.n.1 * n);
        c.arc(at(-r, 0.0), at(0.0, r * 1.6), at(r, 0.0));
        c.outline(&[at(-r * 1.4, 0.0), at(r * 1.4, 0.0), at(r * 1.4, -r * 1.6), at(-r * 1.4, -r * 1.6)]);
    });
}

/// The dashpot: a half circle at the operator line's end, open toward the blade or away.
fn dashpot(c: &mut Cv, f: &F, end: P, g: f64, away: bool) {
    let r = g * 0.32;
    let k = if away { 1.0 } else { -1.0 };
    let at = |s: f64, n: f64| (end.0 + f.u.0 * s + f.n.0 * n, end.1 + f.u.1 * s + f.n.1 * n);
    c.arc(at(-r, 0.0), at(0.0, r * k), at(r, 0.0));
}

pub(in crate::stencil) fn time_delay_make(c: &mut Cv) {
    make_with(c, 0, 1, |c, f, end, g| dashpot(c, f, end, g, true));
}

pub(in crate::stencil) fn time_delay_break(c: &mut Cv) {
    break_with(c, |c, f, end, g| dashpot(c, f, end, g, true));
}

pub(in crate::stencil) fn time_delay_make_2(c: &mut Cv) {
    make_with(c, 0, 1, |c, f, end, g| {
        let closing = c.not_is("Delay", "Delayed when closing");
        c.hidden_when(&closing, |c| dashpot(c, f, end, g, true));
        let opening = c.is("Delay", "Delayed when closing");
        c.hidden_when(&opening, |c| dashpot(c, f, end, g, false));
    });
}

pub(in crate::stencil) fn time_delay_break_2(c: &mut Cv) {
    break_with(c, |c, f, end, g| {
        let closing = c.not_is("Delay", "Delayed when closing");
        c.hidden_when(&closing, |c| dashpot(c, f, end, g, true));
        let opening = c.is("Delay", "Delayed when closing");
        c.hidden_when(&opening, |c| dashpot(c, f, end, g, false));
    });
}

pub(in crate::stencil) fn fuse(c: &mut Cv) {
    let f = c.between(0, 1);
    let b = f.half * 0.5;
    let t = (b / 2.4).min(c.across(&f) * 0.8);
    c.fl(&f, &[(-f.half, 0.0), (f.half, 0.0)]);
    c.frect(&f, -b, -t, b, t);
}

/// A make contact with a mark at its fixed contact (`at_hinge` false) or across its hinge.
fn contact_mark(c: &mut Cv, at_hinge: bool, mark: impl FnOnce(&mut Cv, &F, P, f64)) {
    let f = c.between(0, 1);
    make(c, &f);
    let (g, _) = contact_sizes(c, &f);
    let at = if at_hinge { f.at(-g, 0.0) } else { f.at(g, 0.0) };
    mark(c, &f, at, g);
}

pub(in crate::stencil) fn circuit_breaker(c: &mut Cv) {
    contact_mark(c, false, |c, _, at, g| {
        let k = g * 0.2;
        c.line(&[(at.0 - k, at.1 - k), (at.0 + k, at.1 + k)]);
        c.line(&[(at.0 - k, at.1 + k), (at.0 + k, at.1 - k)]);
    });
}

pub(in crate::stencil) fn switch_disconnector(c: &mut Cv) {
    contact_mark(c, false, |c, f, at, g| {
        let k = g * 0.25;
        c.line(&[(at.0 - f.n.0 * k, at.1 - f.n.1 * k), (at.0 + f.n.0 * k, at.1 + f.n.1 * k)]);
    });
}

pub(in crate::stencil) fn isolator(c: &mut Cv) {
    contact_mark(c, true, |c, f, at, g| {
        let k = g * 0.25;
        c.line(&[(at.0 - f.n.0 * k, at.1 - f.n.1 * k), (at.0 + f.n.0 * k, at.1 + f.n.1 * k)]);
    });
}

pub(in crate::stencil) fn pilot_light(c: &mut Cv) {
    let (cx, cy) = c.mid();
    let r = c.w.min(c.h) * 0.22;
    c.circle(cx, cy, r);
    for k in 0..8 {
        let a = f64::from(k) * std::f64::consts::FRAC_PI_4;
        c.line(&[(cx + r * 1.2 * a.same_cos(), cy + r * 1.2 * a.same_sin()), (cx + r * 1.6 * a.same_cos(), cy + r * 1.6 * a.same_sin())]);
    }
    let _ = parts::minus;
}
