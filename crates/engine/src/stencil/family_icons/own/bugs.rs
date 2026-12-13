//! DiaCraft's own drawings of Bugs (M18: "none fits"), on the 24 by 24 grid of [`Pen`], y down, in the Tabler stroke
//! style. Each is drawn new from the subject the spec names; nothing is traced.

use crate::stencil::family_icons::art::Pen;
use crate::stencil::maths::SameMaths;

/// Six legs, three on each side of the middle line x = 12: each a bent line from the body, given for the left side and mirrored.
fn legs(p: &mut Pen, left: &[[(f64, f64); 3]; 3]) {
    for leg in left {
        p.poly(leg);
        let mirrored = leg.map(|(x, y)| (24.0 - x, y));
        p.poly(&mirrored);
    }
}

/// An ant from above: head, thorax and abdomen, six legs and two feelers.
pub(in crate::stencil::family_icons) fn ant(p: &mut Pen) {
    p.circle(12.0, 5.0, 2.0);
    p.ellipse(12.0, 10.0, 1.6, 2.2);
    p.ellipse(12.0, 17.0, 3.0, 4.2);
    p.poly(&[(11.0, 3.3), (9.0, 1.5), (7.5, 2.0)]);
    p.poly(&[(13.0, 3.3), (15.0, 1.5), (16.5, 2.0)]);
    legs(p, &[[(10.5, 9.0), (7.0, 7.0), (5.0, 8.0)], [(10.5, 10.5), (6.0, 11.0), (4.0, 13.0)], [(10.7, 12.0), (7.5, 15.0), (6.5, 19.0)]]);
}

/// A bee from the side: the striped body, the head with its feeler, two wings and the sting.
pub(in crate::stencil::family_icons) fn bee(p: &mut Pen) {
    p.ellipse(13.0, 14.0, 7.0, 4.5);
    p.circle(5.0, 12.5, 2.5);
    p.line(11.0, 9.7, 11.0, 18.3);
    p.line(14.5, 9.6, 14.5, 18.4);
    p.line(17.5, 10.6, 17.5, 17.4);
    p.line(20.0, 14.0, 22.0, 14.0);
    p.m(10.0, 9.8).c(7.0, 4.0, 11.0, 2.0, 12.5, 5.5).c(13.0, 7.0, 12.5, 9.0, 12.0, 9.6);
    p.m(13.0, 9.5).c(13.0, 4.0, 18.0, 2.5, 18.5, 6.0).c(18.8, 8.0, 16.5, 9.6, 15.5, 10.0);
    p.poly(&[(4.0, 10.3), (3.0, 7.5), (1.5, 7.0)]);
}

/// A beehive of the woven kind: its dome in bands, the door and the ground it stands on.
pub(in crate::stencil::family_icons) fn beehive(p: &mut Pen) {
    p.m(4.0, 20.0)
        .c(3.0, 17.0, 3.5, 14.0, 5.0, 12.0)
        .c(5.5, 6.0, 8.5, 3.0, 12.0, 3.0)
        .c(15.5, 3.0, 18.5, 6.0, 19.0, 12.0)
        .c(20.5, 14.0, 21.0, 17.0, 20.0, 20.0)
        .close();
    p.line(7.0, 7.5, 17.0, 7.5);
    p.line(5.0, 12.0, 19.0, 12.0);
    p.line(4.0, 15.5, 8.5, 15.5);
    p.line(15.5, 15.5, 20.0, 15.5);
    p.m(10.0, 20.0).l(10.0, 18.0).c(10.0, 16.6, 14.0, 16.6, 14.0, 18.0).l(14.0, 20.0);
    p.line(2.0, 22.0, 22.0, 22.0);
}

/// A beetle from above: the round back split by its wing cases, the head with two pincers, and six legs.
pub(in crate::stencil::family_icons) fn beetle(p: &mut Pen) {
    p.ellipse(12.0, 14.0, 5.5, 7.0);
    p.line(12.0, 8.5, 12.0, 21.0);
    p.ellipse(12.0, 6.0, 3.0, 2.0);
    p.poly(&[(10.5, 4.3), (9.5, 2.0), (8.0, 1.5)]);
    p.poly(&[(13.5, 4.3), (14.5, 2.0), (16.0, 1.5)]);
    legs(p, &[[(7.0, 11.0), (4.0, 9.5), (3.0, 7.0)], [(6.5, 14.5), (3.5, 15.0), (2.5, 17.0)], [(7.5, 18.5), (5.0, 20.5), (4.5, 22.5)]]);
}

/// A caterpillar: four round segments in a hump, the head with two feelers, and a leg under each segment.
pub(in crate::stencil::family_icons) fn caterpillar(p: &mut Pen) {
    for (x, y) in [(4.0, 16.0), (8.0, 13.0), (12.0, 12.0), (16.0, 13.5)] {
        p.circle(x, y, 2.6);
        p.line(x, y + 2.6, x, y + 4.0);
    }
    p.circle(20.0, 10.0, 3.2);
    p.dot(21.0, 9.5);
    p.poly(&[(19.0, 7.0), (18.5, 4.5), (17.5, 3.5)]);
    p.poly(&[(21.5, 7.2), (22.5, 4.8), (23.0, 3.5)]);
}

/// A grasshopper from the side: the long body with its eye, the folded hind leg, two front legs and the long feeler.
pub(in crate::stencil::family_icons) fn grasshopper(p: &mut Pen) {
    p.m(5.0, 9.0)
        .c(5.0, 7.0, 7.0, 6.5, 9.0, 7.5)
        .l(19.0, 11.0)
        .c(21.5, 12.0, 21.5, 14.0, 19.0, 14.0)
        .l(8.0, 13.0)
        .c(5.5, 12.5, 5.0, 11.0, 5.0, 9.0)
        .close();
    p.dot(7.0, 9.0);
    p.m(6.0, 7.5).c(5.0, 4.0, 3.0, 2.5, 1.5, 2.0);
    p.poly(&[(13.0, 11.0), (17.5, 5.5), (21.0, 17.0), (23.0, 17.5)]);
    p.poly(&[(9.0, 13.0), (8.0, 16.5), (6.5, 18.0)]);
    p.poly(&[(12.0, 13.5), (12.0, 17.0), (11.0, 19.0)]);
}

/// A ladybird from above: the round back split down the middle, four spots, the head and its feelers.
pub(in crate::stencil::family_icons) fn ladybug(p: &mut Pen) {
    p.circle(12.0, 14.0, 8.0);
    p.line(12.0, 6.0, 12.0, 22.0);
    p.m(8.0, 7.2).c(8.0, 3.5, 16.0, 3.5, 16.0, 7.2);
    for (x, y) in [(8.5, 11.5), (15.5, 11.5), (8.5, 17.0), (15.5, 17.0)] {
        p.dot(x, y);
    }
    p.line(10.0, 4.5, 8.5, 2.0);
    p.line(14.0, 4.5, 15.5, 2.0);
}

/// A mosquito from the side: the slim body, the head with its long beak, a wing and three long legs.
pub(in crate::stencil::family_icons) fn mosquito(p: &mut Pen) {
    p.ellipse(14.0, 11.0, 5.0, 1.6);
    p.circle(8.0, 10.0, 2.0);
    p.circle(4.8, 9.0, 1.2);
    p.line(3.8, 9.7, 1.0, 14.0);
    p.m(9.0, 8.3).c(10.0, 4.0, 15.0, 2.0, 17.0, 3.0).c(16.0, 5.5, 12.0, 8.0, 9.5, 8.5);
    p.poly(&[(7.0, 11.5), (4.0, 16.0), (3.0, 21.0)]);
    p.poly(&[(8.5, 12.0), (9.0, 17.0), (8.0, 22.0)]);
    p.poly(&[(10.0, 11.5), (14.0, 16.0), (16.0, 21.0)]);
}

/// A whole spider web: eight spokes from the middle and two rings of threads between them.
pub(in crate::stencil::family_icons) fn spider_web(p: &mut Pen) {
    let at = |r: f64, k: usize| {
        let a = (k as f64 * 45.0).to_radians();
        (12.0 + r * a.same_cos(), 12.0 + r * a.same_sin())
    };
    for k in 0..4 {
        let ((x0, y0), (x1, y1)) = (at(10.0, k), at(10.0, k + 4));
        p.line(x0, y0, x1, y1);
    }
    for r in [4.5, 8.0] {
        let ring: Vec<(f64, f64)> = (0..8).map(|k| at(r, k)).collect();
        p.polygon(&ring);
    }
}

/// A worm: its winding body, round at the head, with an eye and the rings of its body.
pub(in crate::stencil::family_icons) fn worm(p: &mut Pen) {
    p.m(2.0, 12.0)
        .c(5.0, 7.0, 9.0, 7.0, 12.0, 10.0)
        .c(15.0, 13.0, 18.0, 13.0, 20.0, 9.5)
        .c(21.0, 7.8, 23.5, 9.5, 22.0, 12.0)
        .c(19.0, 16.0, 15.0, 16.0, 12.0, 13.0)
        .c(9.0, 10.0, 6.0, 10.5, 3.5, 14.5)
        .c(2.5, 15.5, 1.0, 14.0, 2.0, 12.0)
        .close();
    p.dot(20.8, 10.6);
    p.line(6.5, 8.6, 6.5, 10.8);
    p.line(15.5, 12.6, 15.5, 14.8);
}
