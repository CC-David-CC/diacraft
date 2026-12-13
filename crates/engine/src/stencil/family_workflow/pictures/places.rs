//! The pictograms of buildings and of the departments whose subject is a place or the equipment of a place.

use super::super::pen::{Ink, Pen};
use super::motifs::{arrow, arrow_bar, block, carton, coin, coin_stack, gear, monitor};
use crate::stencil::maths::SameMaths;

/// A building with a triangular pediment over four columns and a coin sign in the pediment.
pub(super) fn bank(p: &mut Pen) {
    p.poly(Ink::Teal, &[(4.0, 62.0), (96.0, 62.0), (50.0, 97.0)]);
    coin(p, (50.0, 73.0), 8.5);
    p.rect(Ink::Slate, 6.0, 55.0, 88.0, 7.0);
    for n in 0..4u8 {
        p.rect(Ink::Paper, 13.0 + 21.0 * f64::from(n), 16.0, 11.0, 39.0);
    }
    p.rect(Ink::Slate, 8.0, 10.0, 84.0, 6.0);
    p.rect(Ink::Slate, 3.0, 3.0, 94.0, 7.0);
}

/// A strongbox with a round dial on its door.
pub(super) fn treasurer(p: &mut Pen) {
    p.canvas(100.0, 84.0);
    p.rect(Ink::Slate, 6.0, 8.0, 88.0, 74.0);
    p.rect(Ink::Sky, 14.0, 16.0, 62.0, 58.0);
    p.circle(Ink::Paper, (45.0, 45.0), 16.0);
    p.line(&[(45.0, 45.0), (45.0, 59.0)]);
    p.dot(Ink::Line, (45.0, 45.0), 3.5);
    p.rect(Ink::Gold, 82.0, 36.0, 6.0, 20.0);
    p.rect(Ink::Line, 12.0, 2.0, 12.0, 6.0);
    p.rect(Ink::Line, 76.0, 2.0, 12.0, 6.0);
}

/// A long table seen from the front with three chairs behind it.
pub(super) fn board(p: &mut Pen) {
    for n in 0..3u8 {
        let x = 8.0 + 32.0 * f64::from(n);
        p.round(Ink::Rust, x, 40.0, 20.0, 46.0, 8.0);
    }
    p.rect(Ink::Gold, 2.0, 36.0, 96.0, 16.0);
    p.rect(Ink::Slate, 12.0, 6.0, 8.0, 30.0);
    p.rect(Ink::Slate, 80.0, 6.0, 8.0, 30.0);
    p.stroke(Ink::Line, Some(0.5), &[(20.0, 26.0), (80.0, 26.0)]);
}

/// A tall office building with a flag on its roof.
pub(super) fn headquarters(p: &mut Pen) {
    block(p, Ink::Teal, (24.0, 2.0, 52.0, 72.0), (3, 5));
    p.line(&[(50.0, 74.0), (50.0, 96.0)]);
    p.poly(Ink::Rust, &[(50.0, 96.0), (80.0, 89.0), (50.0, 82.0)]);
}

/// A globe with lines of latitude and longitude on a stand.
pub(super) fn international(p: &mut Pen) {
    p.circle(Ink::Sky, (50.0, 60.0), 36.0);
    p.ring(Ink::Slate, None, (50.0, 60.0), 16.0, 36.0);
    p.strokes(
        Ink::Slate,
        None,
        &[&[(14.0, 60.0), (86.0, 60.0)], &[(20.0, 80.0), (80.0, 80.0)], &[(20.0, 40.0), (80.0, 40.0)], &[(50.0, 24.0), (50.0, 96.0)]],
    );
    p.rect(Ink::Slate, 46.0, 10.0, 8.0, 14.0);
    p.poly(Ink::Rust, &[(26.0, 2.0), (74.0, 2.0), (64.0, 12.0), (36.0, 12.0)]);
}

/// A small building joined by a line to a larger one.
pub(super) fn subsidiary(p: &mut Pen) {
    block(p, Ink::Teal, (46.0, 36.0, 50.0, 60.0), (3, 4));
    block(p, Ink::Rust, (4.0, 4.0, 32.0, 36.0), (2, 2));
    p.line(&[(36.0, 22.0), (71.0, 22.0), (71.0, 36.0)]);
}

/// A desk bell on a counter.
pub(super) fn reception(p: &mut Pen) {
    p.canvas(100.0, 68.0);
    p.dome(Ink::Gold, 22.0, 26.0, 56.0, 30.0, 4.0);
    p.circle(Ink::Slate, (50.0, 60.0), 5.5);
    p.rect(Ink::Slate, 16.0, 22.0, 68.0, 5.0);
    p.rect(Ink::Rust, 3.0, 4.0, 94.0, 18.0);
    p.bar(Ink::Paper, 3.0, 17.0, 94.0, 3.0);
}

/// A shield with a padlock on it.
pub(super) fn security(p: &mut Pen) {
    p.canvas(72.0, 100.0);
    p.poly(Ink::Teal, &[(3.0, 88.0), (36.0, 98.0), (69.0, 88.0), (66.0, 44.0), (52.0, 18.0), (36.0, 2.0), (20.0, 18.0), (6.0, 44.0)]);
    p.curve(Ink::Paper, Some(3.0), (23.0, 54.0), (36.0, 74.0), (49.0, 54.0));
    p.round(Ink::Gold, 18.0, 30.0, 36.0, 27.0, 4.0);
    p.dot(Ink::Line, (36.0, 46.0), 4.0);
    p.stroke(Ink::Line, Some(2.0), &[(36.0, 44.0), (36.0, 36.0)]);
}

/// A cup and saucer beside a plate with a fork.
pub(super) fn cafeteria(p: &mut Pen) {
    p.canvas(100.0, 84.0);
    p.ellipse(Ink::Paper, (28.0, 18.0), 25.0, 8.0);
    p.poly(Ink::Rust, &[(14.0, 54.0), (42.0, 54.0), (37.0, 22.0), (19.0, 22.0)]);
    p.curve(Ink::Line, Some(2.0), (41.0, 46.0), (52.0, 40.0), (39.0, 32.0));
    p.circle(Ink::Sky, (74.0, 42.0), 22.0);
    p.circle(Ink::Paper, (74.0, 42.0), 13.0);
    p.strokes(
        Ink::Line,
        Some(1.25),
        &[&[(96.0, 12.0), (96.0, 52.0)], &[(91.0, 74.0), (91.0, 58.0), (99.0, 58.0), (99.0, 74.0)], &[(96.0, 74.0), (96.0, 52.0)]],
    );
}

/// An envelope in front of a mailbox with its flag up.
pub(super) fn mail_service(p: &mut Pen) {
    p.canvas(100.0, 90.0);
    p.dome(Ink::Teal, 28.0, 30.0, 66.0, 46.0, 24.0);
    p.rect(Ink::Slate, 58.0, 2.0, 8.0, 28.0);
    p.line(&[(82.0, 48.0), (82.0, 86.0)]);
    p.poly(Ink::Rust, &[(82.0, 86.0), (98.0, 82.0), (82.0, 74.0)]);
    p.rect(Ink::Paper, 3.0, 6.0, 52.0, 34.0);
    p.line(&[(3.0, 40.0), (29.0, 20.0), (55.0, 40.0)]);
}

/// A copier: a box with a lid and a sheet coming out of its side.
pub(super) fn copy_center(p: &mut Pen) {
    p.rect(Ink::Paper, 66.0, 40.0, 30.0, 9.0);
    p.rect(Ink::Slate, 8.0, 6.0, 62.0, 52.0);
    p.poly(Ink::Sky, &[(10.0, 58.0), (68.0, 58.0), (62.0, 74.0), (16.0, 74.0)]);
    p.rect(Ink::Teal, 16.0, 74.0, 46.0, 8.0);
    p.bar(Ink::Paper, 16.0, 42.0, 34.0, 10.0);
    p.dot(Ink::Gold, (58.0, 47.0), 3.5);
    p.strokes(Ink::Line, Some(0.5), &[&[(18.0, 28.0), (60.0, 28.0)], &[(18.0, 18.0), (60.0, 18.0)]]);
}

/// A small building with a spanner in front of it.
pub(super) fn facilities(p: &mut Pen) {
    p.canvas(100.0, 84.0);
    block(p, Ink::Teal, (30.0, 6.0, 64.0, 54.0), (3, 2));
    p.poly(Ink::Rust, &[(24.0, 60.0), (100.0, 60.0), (62.0, 82.0)]);
    arrow_bar(p, Ink::Gold, (10.0, 12.0), (42.0, 46.0), 9.0);
    p.poly(Ink::Gold, &[(36.0, 44.0), (42.0, 54.0), (50.0, 56.0), (46.0, 49.0), (50.0, 45.0), (56.0, 48.0), (53.0, 39.0), (43.0, 38.0)]);
}

/// Two meshing gears.
pub(super) fn operations(p: &mut Pen) {
    gear(p, (34.0, 38.0), 32.0, 9, Ink::Teal);
    gear(p, (72.0, 70.0), 26.0, 8, Ink::Gold);
}

/// A factory with a saw-tooth roof and a chimney.
pub(super) fn manufacturing(p: &mut Pen) {
    p.rect(Ink::Slate, 76.0, 40.0, 14.0, 52.0);
    p.bar(Ink::Rust, 76.0, 84.0, 14.0, 6.0);
    p.poly(
        Ink::Teal,
        &[(4.0, 4.0), (96.0, 4.0), (96.0, 48.0), (74.0, 66.0), (74.0, 48.0), (50.0, 66.0), (50.0, 48.0), (26.0, 66.0), (26.0, 48.0), (4.0, 66.0)],
    );
    for n in 0..3u8 {
        p.bar(Ink::Paper, 14.0 + 26.0 * f64::from(n), 24.0, 14.0, 12.0);
    }
    p.rect(Ink::Gold, 44.0, 4.0, 14.0, 16.0);
}

/// A rosette with a tick in its middle.
pub(super) fn quality_assurance(p: &mut Pen) {
    p.poly(Ink::Rust, &[(30.0, 36.0), (18.0, 4.0), (32.0, 12.0), (40.0, 2.0), (46.0, 30.0)]);
    p.poly(Ink::Rust, &[(70.0, 36.0), (82.0, 4.0), (68.0, 12.0), (60.0, 2.0), (54.0, 30.0)]);
    let ring: Vec<(f64, f64)> = (0..24)
        .map(|n| {
            let a = std::f64::consts::TAU * f64::from(n) / 24.0;
            let r = if n % 2 == 0 { 32.0 } else { 27.0 };
            (50.0 + r * a.same_cos(), 62.0 + r * a.same_sin())
        })
        .collect();
    p.poly(Ink::Gold, &ring);
    p.circle(Ink::Paper, (50.0, 62.0), 19.0);
    super::motifs::tick(p, Ink::Leaf, (50.0, 62.0), 20.0, 3.0);
}

/// A shopping cart, wide and low.
pub(super) fn purchasing(p: &mut Pen) {
    p.canvas(100.0, 40.0);
    p.poly(Ink::Teal, &[(20.0, 32.0), (96.0, 32.0), (84.0, 11.0), (32.0, 11.0)]);
    p.line(&[(4.0, 36.0), (18.0, 36.0), (34.0, 8.0), (82.0, 8.0)]);
    p.strokes(Ink::Paper, Some(0.75), &[&[(44.0, 32.0), (48.0, 11.0)], &[(62.0, 32.0), (63.0, 11.0)], &[(80.0, 32.0), (76.0, 11.0)]]);
    p.circle(Ink::Slate, (42.0, 5.0), 3.8);
    p.circle(Ink::Slate, (76.0, 5.0), 3.8);
}

/// A van with boxes behind it.
pub(super) fn suppliers(p: &mut Pen) {
    carton(p, 4.0, 44.0, 34.0, 30.0, 8.0);
    carton(p, 20.0, 66.0, 28.0, 24.0, 7.0);
    p.poly(Ink::Teal, &[(30.0, 18.0), (96.0, 18.0), (96.0, 38.0), (84.0, 56.0), (66.0, 56.0), (66.0, 64.0), (30.0, 64.0)]);
    p.poly(Ink::Sky, &[(70.0, 52.0), (82.0, 52.0), (90.0, 40.0), (70.0, 40.0)]);
    p.circle(Ink::Slate, (44.0, 18.0), 11.0);
    p.circle(Ink::Slate, (82.0, 18.0), 11.0);
    p.dot(Ink::Paper, (44.0, 18.0), 3.5);
    p.dot(Ink::Paper, (82.0, 18.0), 3.5);
}

/// A box with an arrow pointing into a doorway.
pub(super) fn receiving(p: &mut Pen) {
    p.canvas(100.0, 72.0);
    p.rect(Ink::Slate, 62.0, 4.0, 34.0, 64.0);
    p.rect(Ink::Sky, 68.0, 4.0, 22.0, 56.0);
    carton(p, 4.0, 6.0, 30.0, 28.0, 7.0);
    arrow(p, Ink::Rust, (36.0, 26.0), (74.0, 26.0), 9.0);
}

/// Stacked boxes with a clipboard list in front.
pub(super) fn inventory(p: &mut Pen) {
    carton(p, 34.0, 4.0, 40.0, 36.0, 10.0);
    carton(p, 56.0, 38.0, 36.0, 30.0, 8.0);
    carton(p, 40.0, 66.0, 30.0, 26.0, 7.0);
    p.round(Ink::Gold, 4.0, 4.0, 36.0, 50.0, 3.0);
    p.bar(Ink::Paper, 8.0, 8.0, 28.0, 40.0);
    p.rect(Ink::Slate, 15.0, 50.0, 14.0, 7.0);
    p.strokes(
        Ink::Slate,
        None,
        &[&[(12.0, 39.0), (32.0, 39.0)], &[(12.0, 30.0), (32.0, 30.0)], &[(12.0, 21.0), (32.0, 21.0)], &[(12.0, 13.0), (25.0, 13.0)]],
    );
}

/// A wide building with a large roll-up door.
pub(super) fn warehouse(p: &mut Pen) {
    p.poly(Ink::Teal, &[(3.0, 4.0), (97.0, 4.0), (97.0, 64.0), (50.0, 86.0), (3.0, 64.0)]);
    p.rect(Ink::Slate, 20.0, 4.0, 60.0, 46.0);
    for n in 0..5u8 {
        let y = 10.0 + 9.0 * f64::from(n);
        p.stroke(Ink::Paper, Some(1.0), &[(22.0, y), (78.0, y)]);
    }
    p.circle(Ink::Gold, (50.0, 66.0), 7.0);
}

/// An open carton with tape across its flaps.
pub(super) fn packaging(p: &mut Pen) {
    p.canvas(70.0, 100.0);
    p.rect(Ink::Gold, 12.0, 6.0, 46.0, 48.0);
    p.poly(Ink::Rust, &[(12.0, 54.0), (2.0, 76.0), (22.0, 82.0), (35.0, 60.0)]);
    p.poly(Ink::Rust, &[(58.0, 54.0), (68.0, 76.0), (48.0, 82.0), (35.0, 60.0)]);
    p.rect(Ink::Sky, 31.0, 6.0, 8.0, 54.0);
    p.stroke(Ink::Line, Some(0.75), &[(12.0, 54.0), (58.0, 54.0)]);
    p.strokes(Ink::Line, Some(0.5), &[&[(19.0, 20.0), (27.0, 20.0)], &[(19.0, 28.0), (27.0, 28.0)]]);
}

/// A delivery lorry seen from the side.
pub(super) fn shipping(p: &mut Pen) {
    p.canvas(100.0, 72.0);
    p.rect(Ink::Teal, 3.0, 20.0, 60.0, 44.0);
    p.poly(Ink::Rust, &[(66.0, 20.0), (97.0, 20.0), (97.0, 38.0), (86.0, 52.0), (66.0, 52.0)]);
    p.poly(Ink::Sky, &[(72.0, 46.0), (83.0, 46.0), (90.0, 36.0), (72.0, 36.0)]);
    p.rect(Ink::Slate, 3.0, 14.0, 94.0, 6.0);
    for x in [18.0, 46.0, 80.0] {
        p.circle(Ink::Slate, (x, 14.0), 11.0);
        p.dot(Ink::Paper, (x, 14.0), 3.5);
    }
}

/// A car seen from the side, wide and low.
pub(super) fn motor_pool(p: &mut Pen) {
    p.canvas(100.0, 36.0);
    p.poly(Ink::Teal, &[(2.0, 9.0), (98.0, 9.0), (98.0, 19.0), (78.0, 21.0), (66.0, 34.0), (34.0, 34.0), (22.0, 21.0), (2.0, 19.0)]);
    p.poly(Ink::Sky, &[(30.0, 22.0), (38.0, 30.0), (48.0, 30.0), (48.0, 22.0)]);
    p.poly(Ink::Sky, &[(53.0, 22.0), (53.0, 30.0), (63.0, 30.0), (71.0, 22.0)]);
    p.circle(Ink::Slate, (24.0, 9.0), 8.0);
    p.circle(Ink::Slate, (76.0, 9.0), 8.0);
    p.dot(Ink::Paper, (24.0, 9.0), 2.6);
    p.dot(Ink::Paper, (76.0, 9.0), 2.6);
}

/// A monitor showing a lower-case i in a circle.
pub(super) fn information_services(p: &mut Pen) {
    p.canvas(100.0, 96.0);
    monitor(p, 3.0, 2.0, 94.0, 92.0, Ink::Sky);
    p.circle(Ink::Teal, (50.0, 55.0), 26.0);
    p.dot(Ink::Paper, (50.0, 68.0), 4.5);
    p.bar(Ink::Paper, 46.0, 38.0, 8.0, 22.0);
    p.bar(Ink::Paper, 41.0, 36.0, 18.0, 4.5);
}

/// Two tall server racks side by side with rows of small lights.
pub(super) fn data_center(p: &mut Pen) {
    p.canvas(100.0, 72.0);
    for left in [8.0, 54.0] {
        p.rect(Ink::Slate, left, 3.0, 38.0, 66.0);
        for n in 0..5u8 {
            let y = 10.0 + 12.0 * f64::from(n);
            p.bar(Ink::Sky, left + 4.0, y, 30.0, 8.0);
            p.dot(Ink::Leaf, (left + 9.0, y + 4.0), 2.2);
            p.dot(Ink::Gold, (left + 16.0, y + 4.0), 2.2);
        }
    }
}

/// A radio mast sending out arcs.
pub(super) fn telecommunications(p: &mut Pen) {
    p.canvas(100.0, 84.0);
    p.poly(Ink::Slate, &[(40.0, 2.0), (50.0, 58.0), (60.0, 2.0), (55.0, 2.0), (50.0, 34.0), (45.0, 2.0)]);
    p.strokes(Ink::Line, Some(0.75), &[&[(43.0, 18.0), (57.0, 18.0)], &[(46.0, 34.0), (54.0, 34.0)]]);
    p.circle(Ink::Rust, (50.0, 62.0), 5.5);
    for (r, pt) in [(14.0, 1.75), (26.0, 1.25)] {
        p.curve(Ink::Teal, Some(pt), (50.0 + r * 0.55, 62.0 + r * 0.83), (50.0 + r, 62.0), (50.0 + r * 0.55, 62.0 - r * 0.83));
        p.curve(Ink::Teal, Some(pt), (50.0 - r * 0.55, 62.0 + r * 0.83), (50.0 - r, 62.0), (50.0 - r * 0.55, 62.0 - r * 0.83));
    }
}

/// A gear with a spanner laid across it.
pub(super) fn engineering(p: &mut Pen) {
    gear(p, (50.0, 50.0), 38.0, 10, Ink::Teal);
    arrow_bar(p, Ink::Gold, (16.0, 16.0), (72.0, 72.0), 11.0);
    p.poly(Ink::Gold, &[(66.0, 66.0), (68.0, 82.0), (80.0, 90.0), (78.0, 78.0), (86.0, 74.0), (92.0, 84.0), (94.0, 68.0), (80.0, 62.0)]);
}

/// A laboratory flask with a bubble rising from it.
pub(super) fn research(p: &mut Pen) {
    p.poly(Ink::Sky, &[(38.0, 74.0), (38.0, 54.0), (12.0, 10.0), (20.0, 3.0), (80.0, 3.0), (88.0, 10.0), (62.0, 54.0), (62.0, 74.0)]);
    p.poly(Ink::Plum, &[(23.0, 28.0), (77.0, 28.0), (88.0, 10.0), (80.0, 3.0), (20.0, 3.0), (12.0, 10.0)]);
    p.rect(Ink::Slate, 34.0, 72.0, 32.0, 7.0);
    p.circle(Ink::Paper, (42.0, 18.0), 4.5);
    p.circle(Ink::Paper, (58.0, 38.0), 3.5);
    p.circle(Ink::Sky, (60.0, 90.0), 7.0);
}

/// A pencil crossed over a set square.
pub(super) fn design(p: &mut Pen) {
    p.canvas(84.0, 100.0);
    p.poly(Ink::Sky, &[(6.0, 6.0), (78.0, 6.0), (6.0, 90.0)]);
    p.poly(Ink::Paper, &[(18.0, 18.0), (44.0, 18.0), (18.0, 50.0)]);
    p.poly(Ink::Gold, &[(26.0, 24.0), (70.0, 80.0), (80.0, 72.0), (36.0, 16.0)]);
    p.poly(Ink::Rust, &[(70.0, 80.0), (80.0, 72.0), (82.0, 90.0)]);
    p.poly(Ink::Slate, &[(26.0, 24.0), (36.0, 16.0), (20.0, 10.0)]);
}

/// A megaphone with three short lines of sound.
pub(super) fn marketing(p: &mut Pen) {
    p.canvas(100.0, 84.0);
    p.poly(Ink::Rust, &[(14.0, 34.0), (14.0, 52.0), (70.0, 76.0), (70.0, 10.0)]);
    p.rect(Ink::Slate, 4.0, 32.0, 10.0, 22.0);
    p.poly(Ink::Slate, &[(24.0, 36.0), (34.0, 34.0), (30.0, 8.0), (22.0, 10.0)]);
    p.strokes(Ink::Teal, Some(1.75), &[&[(78.0, 62.0), (92.0, 72.0)], &[(80.0, 43.0), (97.0, 43.0)], &[(78.0, 24.0), (92.0, 14.0)]]);
}

/// A plain building block with a door and two windows.
pub(super) fn department(p: &mut Pen) {
    p.canvas(100.0, 72.0);
    p.rect(Ink::Teal, 8.0, 4.0, 84.0, 56.0);
    p.rect(Ink::Slate, 4.0, 60.0, 92.0, 9.0);
    p.rect(Ink::Paper, 18.0, 28.0, 18.0, 18.0);
    p.rect(Ink::Paper, 64.0, 28.0, 18.0, 18.0);
    p.rect(Ink::Gold, 43.0, 4.0, 14.0, 28.0);
}

/// A building beside a stack of coins.
pub(super) fn assets(p: &mut Pen) {
    block(p, Ink::Teal, (6.0, 4.0, 52.0, 76.0), (3, 5));
    p.rect(Ink::Slate, 3.0, 80.0, 58.0, 8.0);
    coin_stack(p, 80.0, 4.0, 17.0, 9.0, 5);
}

/// A cylinder of stacked discs.
pub(super) fn data(p: &mut Pen) {
    p.canvas(84.0, 100.0);
    for n in 0..4u8 {
        let y = 3.0 + 22.0 * f64::from(n);
        p.drum(Ink::Teal, 6.0, y + 9.0, 72.0, 16.0, 7.0);
        p.ellipse(Ink::Sky, (42.0, y + 25.0), 36.0, 7.0);
    }
}
