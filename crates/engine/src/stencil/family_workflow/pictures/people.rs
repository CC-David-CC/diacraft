//! The pictograms whose subject is a person or a group of people (the written looks of and the people).

use super::super::pen::{Ink, Pen};
use super::motifs::{arrow_bar, coin, easel, figure, gear, monitor};
use crate::stencil::maths::SameMaths;

/// A head-and-shoulders figure.
pub(super) fn person(p: &mut Pen) {
    p.canvas(60.0, 100.0);
    figure(p, 30.0, 2.0, 96.0, Ink::Teal);
}

/// A figure from the waist up: a head, a torso with arms and a belt.
pub(super) fn torso(p: &mut Pen) {
    p.canvas(60.0, 100.0);
    p.dome(Ink::Teal, 8.0, 22.0, 44.0, 44.0, 24.0);
    p.rect(Ink::Teal, 2.0, 24.0, 9.0, 30.0);
    p.rect(Ink::Teal, 49.0, 24.0, 9.0, 30.0);
    p.rect(Ink::Slate, 14.0, 8.0, 32.0, 14.0);
    p.bar(Ink::Gold, 14.0, 19.0, 32.0, 3.5);
    p.circle(Ink::Rust, (30.0, 80.0), 17.0);
}

/// A figure holding a shopping bag.
pub(super) fn customer(p: &mut Pen) {
    figure(p, 34.0, 2.0, 96.0, Ink::Teal);
    p.poly(Ink::Rust, &[(56.0, 4.0), (96.0, 4.0), (91.0, 44.0), (61.0, 44.0)]);
    p.curve(Ink::Line, Some(1.5), (66.0, 44.0), (76.0, 58.0), (86.0, 44.0));
}

/// Three figures in a row, the middle one in front.
pub(super) fn customer_segment(p: &mut Pen) {
    figure(p, 24.0, 12.0, 68.0, Ink::Sky);
    figure(p, 76.0, 12.0, 68.0, Ink::Sky);
    figure(p, 50.0, 2.0, 86.0, Ink::Teal);
}

/// A figure seated at a small monitor.
pub(super) fn user(p: &mut Pen) {
    p.canvas(100.0, 74.0);
    figure(p, 28.0, 8.0, 60.0, Ink::Teal);
    monitor(p, 52.0, 18.0, 44.0, 36.0, Ink::Sky);
    p.rect(Ink::Rust, 4.0, 2.0, 92.0, 7.0);
}

/// A figure with an ID badge.
pub(super) fn employee(p: &mut Pen) {
    p.canvas(100.0, 84.0);
    figure(p, 38.0, 2.0, 80.0, Ink::Teal);
    p.round(Ink::Paper, 58.0, 8.0, 36.0, 28.0, 3.0);
    p.circle(Ink::Rust, (68.0, 25.0), 5.0);
    p.strokes(Ink::Slate, None, &[&[(77.0, 27.0), (89.0, 27.0)], &[(77.0, 20.0), (89.0, 20.0)], &[(63.0, 13.0), (89.0, 13.0)]]);
}

/// A figure with a clipboard.
pub(super) fn manager(p: &mut Pen) {
    p.canvas(100.0, 84.0);
    figure(p, 38.0, 2.0, 80.0, Ink::Teal);
    p.round(Ink::Gold, 58.0, 4.0, 34.0, 46.0, 3.0);
    p.bar(Ink::Paper, 62.0, 8.0, 26.0, 36.0);
    p.rect(Ink::Slate, 68.0, 46.0, 14.0, 7.0);
    p.strokes(Ink::Slate, None, &[&[(66.0, 36.0), (84.0, 36.0)], &[(66.0, 27.0), (84.0, 27.0)], &[(66.0, 18.0), (79.0, 18.0)]]);
}

/// The figure in a jacket and tie that the leaders are, with a badge at the shoulder drawn by `badge`.
fn leader(p: &mut Pen, badge: Option<fn(&mut Pen)>) {
    p.canvas(100.0, 100.0);
    p.dome(Ink::Slate, 14.0, 2.0, 72.0, 56.0, 30.0);
    p.poly(Ink::Paper, &[(38.0, 55.0), (62.0, 55.0), (50.0, 24.0)]);
    p.poly(Ink::Rust, &[(46.0, 52.0), (54.0, 52.0), (57.0, 30.0), (50.0, 20.0), (43.0, 30.0)]);
    p.circle(Ink::Teal, (50.0, 77.0), 20.0);
    if let Some(badge) = badge {
        badge(p);
    }
}

pub(super) fn executive(p: &mut Pen) {
    leader(p, None);
}

pub(super) fn chief_executive(p: &mut Pen) {
    leader(
        p,
        Some(|p| {
            p.circle(Ink::Paper, (78.0, 24.0), 15.0);
            let ring: Vec<(f64, f64)> = (0..10)
                .map(|n| {
                    let a = std::f64::consts::FRAC_PI_2 + std::f64::consts::PI * f64::from(n) / 5.0;
                    let r = if n % 2 == 0 { 11.0 } else { 4.6 };
                    (78.0 + r * a.same_cos(), 24.0 + r * a.same_sin())
                })
                .collect();
            p.poly(Ink::Gold, &ring);
        }),
    );
}

pub(super) fn chief_finance(p: &mut Pen) {
    leader(p, Some(|p| coin(p, (78.0, 24.0), 15.0)));
}

pub(super) fn chief_information(p: &mut Pen) {
    leader(
        p,
        Some(|p| {
            p.circle(Ink::Paper, (78.0, 24.0), 16.0);
            monitor(p, 66.0, 14.0, 24.0, 20.0, Ink::Sky);
        }),
    );
}

pub(super) fn chief_operation(p: &mut Pen) {
    leader(
        p,
        Some(|p| {
            p.circle(Ink::Paper, (78.0, 24.0), 16.0);
            gear(p, (78.0, 24.0), 13.0, 8, Ink::Gold);
        }),
    );
}

/// Three figures side by side.
pub(super) fn team(p: &mut Pen) {
    p.canvas(88.0, 100.0);
    figure(p, 16.0, 4.0, 62.0, Ink::Rust);
    figure(p, 72.0, 4.0, 62.0, Ink::Leaf);
    figure(p, 44.0, 22.0, 76.0, Ink::Teal);
}

/// A figure with a small flag of a different colour.
pub(super) fn competitor(p: &mut Pen) {
    p.canvas(100.0, 76.0);
    figure(p, 34.0, 2.0, 72.0, Ink::Slate);
    p.line(&[(62.0, 6.0), (62.0, 68.0)]);
    p.poly(Ink::Rust, &[(62.0, 68.0), (94.0, 60.0), (62.0, 50.0)]);
}

/// A figure behind a small stall counter with an awning.
pub(super) fn vendor(p: &mut Pen) {
    p.canvas(100.0, 68.0);
    figure(p, 50.0, 22.0, 36.0, Ink::Teal);
    p.rect(Ink::Rust, 8.0, 2.0, 84.0, 24.0);
    p.bar(Ink::Gold, 8.0, 21.0, 84.0, 5.0);
    p.strokes(Ink::Line, Some(1.25), &[&[(14.0, 26.0), (14.0, 54.0)], &[(86.0, 26.0), (86.0, 54.0)]]);
    p.poly(Ink::Gold, &[(6.0, 54.0), (94.0, 54.0), (84.0, 66.0), (16.0, 66.0)]);
}

/// A figure behind a desk with a nameplate.
pub(super) fn management(p: &mut Pen) {
    figure(p, 50.0, 40.0, 56.0, Ink::Teal);
    p.rect(Ink::Rust, 4.0, 4.0, 92.0, 38.0);
    p.bar(Ink::Slate, 4.0, 36.0, 92.0, 6.0);
    p.rect(Ink::Gold, 34.0, 14.0, 32.0, 12.0);
    p.stroke(Ink::Line, Some(0.5), &[(40.0, 20.0), (60.0, 20.0)]);
}

/// Two figures side by side with an ID card in front of them.
pub(super) fn human_resources(p: &mut Pen) {
    p.canvas(100.0, 76.0);
    figure(p, 26.0, 6.0, 66.0, Ink::Teal);
    figure(p, 74.0, 6.0, 66.0, Ink::Rust);
    p.round(Ink::Paper, 30.0, 2.0, 40.0, 28.0, 3.0);
    p.circle(Ink::Sky, (40.0, 19.0), 5.5);
    p.strokes(Ink::Slate, None, &[&[(50.0, 21.0), (63.0, 21.0)], &[(50.0, 14.0), (63.0, 14.0)], &[(36.0, 8.0), (63.0, 8.0)]]);
}

/// A head-and-shoulders figure wearing a headset.
pub(super) fn customer_service(p: &mut Pen) {
    figure(p, 50.0, 2.0, 92.0, Ink::Teal);
    p.curve(Ink::Line, Some(2.25), (29.0, 74.0), (50.0, 95.0), (71.0, 74.0));
    p.round(Ink::Rust, 22.0, 62.0, 11.0, 18.0, 4.0);
    p.round(Ink::Rust, 67.0, 62.0, 11.0, 18.0, 4.0);
    p.curve(Ink::Line, Some(1.5), (27.0, 62.0), (30.0, 52.0), (44.0, 56.0));
    p.circle(Ink::Slate, (45.0, 56.0), 3.5);
}

/// Two figures facing each other across a small table.
pub(super) fn interview(p: &mut Pen) {
    p.canvas(84.0, 100.0);
    figure(p, 17.0, 18.0, 66.0, Ink::Teal);
    figure(p, 67.0, 18.0, 66.0, Ink::Rust);
    p.rect(Ink::Gold, 24.0, 34.0, 36.0, 7.0);
    p.strokes(Ink::Line, Some(2.0), &[&[(30.0, 34.0), (30.0, 4.0)], &[(54.0, 34.0), (54.0, 4.0)]]);
}

/// A round table with three figures round it.
pub(super) fn meeting(p: &mut Pen) {
    p.canvas(100.0, 72.0);
    figure(p, 20.0, 18.0, 40.0, Ink::Teal);
    figure(p, 50.0, 30.0, 40.0, Ink::Leaf);
    figure(p, 80.0, 18.0, 40.0, Ink::Rust);
    p.ellipse(Ink::Gold, (50.0, 18.0), 42.0, 13.0);
    p.rect(Ink::Slate, 45.0, 2.0, 10.0, 4.0);
}

/// A monitor showing two small figures.
pub(super) fn virtual_meeting(p: &mut Pen) {
    p.canvas(100.0, 72.0);
    monitor(p, 6.0, 2.0, 88.0, 68.0, Ink::Sky);
    figure(p, 34.0, 22.0, 34.0, Ink::Teal);
    figure(p, 66.0, 22.0, 34.0, Ink::Rust);
}

/// A figure beside an easel with a chart.
pub(super) fn present(p: &mut Pen) {
    figure(p, 22.0, 2.0, 80.0, Ink::Teal);
    arrow_bar(p, Ink::Teal, (32.0, 38.0), (52.0, 55.0), 6.0);
    easel(p, 46.0, 2.0, 52.0, 94.0);
}
