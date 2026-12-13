//! DiaCraft's own drawings of Holidays (M18: "none fits"), on the 24 by 24 grid of [`Pen`], y down, in the Tabler
//! stroke style. Each is drawn new from the subject the spec names; nothing is traced.

use crate::stencil::family_icons::art::Pen;
use crate::stencil::maths::SameMaths;

/// A point at `r` from (cx, cy) at `deg` degrees (0 to the right, 90 down).
fn polar(cx: f64, cy: f64, r: f64, deg: f64) -> (f64, f64) {
    let a = deg.to_radians();
    (cx + r * a.same_cos(), cy + r * a.same_sin())
}

/// Rays about (cx, cy) from `r0` to `r1`, `n` of them, the first at `from` degrees.
fn rays(p: &mut Pen, (cx, cy): (f64, f64), (r0, r1): (f64, f64), n: usize, from: f64) {
    for k in 0..n {
        let deg = from + 360.0 * k as f64 / n as f64;
        let ((x0, y0), (x1, y1)) = (polar(cx, cy, r0, deg), polar(cx, cy, r1, deg));
        p.line(x0, y0, x1, y1);
    }
}

/// A ribbon bow, as on a present: the knot, two loops and two tails.
pub(in crate::stencil::family_icons) fn bow(p: &mut Pen) {
    p.rounded(10.5, 8.0, 13.5, 11.5, 1.0);
    p.m(10.5, 9.0).c(6.0, 4.0, 2.0, 5.0, 2.5, 9.0).c(3.0, 12.5, 7.0, 12.5, 10.5, 10.5);
    p.m(13.5, 9.0).c(18.0, 4.0, 22.0, 5.0, 21.5, 9.0).c(21.0, 12.5, 17.0, 12.5, 13.5, 10.5);
    p.poly(&[(11.0, 11.5), (8.0, 19.5), (10.0, 18.5)]);
    p.poly(&[(13.0, 11.5), (16.0, 19.5), (14.0, 18.5)]);
}

/// A seated Buddha in silhouette: the head with its topknot, the shoulders and arms, the crossed legs of the lap and the hands resting in it.
pub(in crate::stencil::family_icons) fn buddha_silhouette(p: &mut Pen) {
    p.circle(12.0, 6.0, 2.5);
    p.dot(12.0, 2.6);
    p.m(10.0, 9.0)
        .c(8.0, 9.5, 6.5, 10.5, 6.5, 13.0)
        .l(6.5, 16.0)
        .c(4.5, 17.0, 3.5, 18.5, 3.5, 20.0)
        .c(3.5, 21.5, 5.0, 22.0, 12.0, 22.0)
        .c(19.0, 22.0, 20.5, 21.5, 20.5, 20.0)
        .c(20.5, 18.5, 19.5, 17.0, 17.5, 16.0)
        .l(17.5, 13.0)
        .c(17.5, 10.5, 16.0, 9.5, 14.0, 9.0)
        .close();
    p.m(9.0, 17.5).c(10.0, 19.0, 14.0, 19.0, 15.0, 17.5);
}

/// A rabbit's face: the round face, two long ears, the eyes, the nose and the mouth.
pub(in crate::stencil::family_icons) fn bunny_face(p: &mut Pen) {
    p.ellipse(12.0, 16.0, 6.0, 5.5);
    p.m(9.5, 11.0).c(7.5, 7.0, 7.5, 1.5, 9.5, 1.5).c(11.5, 1.5, 11.5, 7.0, 11.0, 10.6);
    p.m(14.5, 11.0).c(16.5, 7.0, 16.5, 1.5, 14.5, 1.5).c(12.5, 1.5, 12.5, 7.0, 13.0, 10.6);
    p.dot(9.8, 15.0);
    p.dot(14.2, 15.0);
    p.dot(12.0, 17.6);
    p.m(12.0, 18.4).c(11.5, 19.5, 10.5, 19.5, 10.0, 19.0);
    p.m(12.0, 18.4).c(12.5, 19.5, 13.5, 19.5, 14.0, 19.0);
}

/// A candy cane: the hooked stick as one outline, with its stripes across.
pub(in crate::stencil::family_icons) fn candy_cane(p: &mut Pen) {
    p.m(5.5, 22.0)
        .l(5.5, 9.5)
        .arc(13.0, 9.5, 7.5, 7.5, 180.0, 360.0)
        .l(20.5, 12.0)
        .arc(19.0, 12.0, 1.5, 1.5, 0.0, 180.0)
        .l(17.5, 9.5)
        .arc(13.0, 9.5, 4.5, 4.5, 0.0, -180.0)
        .l(8.5, 22.0)
        .arc(7.0, 22.0, 1.5, 1.5, 0.0, 180.0)
        .close();
    for y in [13.0, 17.0, 21.0] {
        p.line(5.5, y, 8.5, y - 2.0);
    }
    let ((ax, ay), (bx, by)) = (polar(13.0, 9.5, 7.5, 225.0), polar(13.0, 9.5, 4.5, 225.0));
    p.line(ax, ay, bx, by);
    let ((ax, ay), (bx, by)) = (polar(13.0, 9.5, 7.5, 315.0), polar(13.0, 9.5, 4.5, 315.0));
    p.line(ax, ay, bx, by);
}

/// A carp streamer: the pole with its ball, a large carp flying from it with an eye and scales, and a small one under it.
pub(in crate::stencil::family_icons) fn carp_streamer(p: &mut Pen) {
    p.line(3.0, 2.5, 3.0, 23.0);
    p.dot(3.0, 1.5);
    p.m(3.0, 4.0).c(9.0, 3.0, 15.0, 4.0, 18.0, 7.0).l(22.0, 5.0).l(20.5, 9.5).l(22.0, 14.0).l(18.0, 12.0).c(15.0, 15.0, 9.0, 16.0, 3.0, 15.0).close();
    p.circle(6.5, 7.5, 1.2);
    p.m(10.0, 7.0).q(11.5, 9.5, 10.0, 12.5);
    p.m(13.5, 7.5).q(15.0, 9.5, 13.5, 12.0);
    p.m(3.0, 17.0).c(7.0, 16.3, 11.0, 17.0, 13.0, 18.5).l(16.0, 17.0).l(15.0, 19.5).l(16.0, 22.0).l(13.0, 20.5).c(11.0, 22.0, 7.0, 22.5, 3.0, 22.0);
}

/// A chick: the round body with a wing, the head with its eye and beak, and two feet.
pub(in crate::stencil::family_icons) fn chick(p: &mut Pen) {
    p.ellipse(12.0, 15.0, 7.0, 5.5);
    p.circle(12.0, 6.0, 3.5);
    p.polygon(&[(15.3, 5.2), (18.3, 6.3), (15.3, 7.4)]);
    p.dot(13.0, 5.0);
    p.m(8.0, 14.0).c(10.0, 12.8, 12.0, 14.0, 12.5, 16.5);
    p.poly(&[(10.0, 20.5), (10.0, 22.5), (8.5, 23.0)]);
    p.poly(&[(14.0, 20.5), (14.0, 22.5), (15.5, 23.0)]);
}

/// A cobweb in a corner, for Halloween: spokes fanning from the corner, three threads sagging between them, and a spider hanging from its line.
pub(in crate::stencil::family_icons) fn cobweb(p: &mut Pen) {
    let corner = (2.0, 2.0);
    let angles = [0.0, 22.5, 45.0, 67.5, 90.0];
    for deg in angles {
        let (x, y) = polar(corner.0, corner.1, 19.0, deg);
        p.line(corner.0, corner.1, x, y);
    }
    for r in [6.0, 11.0, 16.0] {
        let (x, y) = polar(corner.0, corner.1, r, angles[0]);
        p.m(x, y);
        for pair in angles.windows(2) {
            let (to, mid) = (polar(corner.0, corner.1, r, pair[1]), polar(corner.0, corner.1, r * 0.82, (pair[0] + pair[1]) / 2.0));
            p.q(mid.0, mid.1, to.0, to.1);
        }
    }
    p.line(18.5, 13.0, 18.5, 17.5);
    p.circle(18.5, 19.5, 2.0);
    for (dx, dy) in [(-1.8, -1.0), (1.8, -1.0), (-1.8, 1.0), (1.8, 1.0)] {
        p.line(18.5 + dx, 19.5 + dy, 18.5 + dx * 2.0, 19.5 + dy * 2.2);
    }
}

/// A roast turkey on a dish: the dish, the round roasted body with its shine, and the two legs, each a plump drumstick ending in a bone.
pub(in crate::stencil::family_icons) fn cooked_turkey(p: &mut Pen) {
    p.m(1.0, 19.0).l(23.0, 19.0).c(23.0, 22.0, 1.0, 22.0, 1.0, 19.0).close();
    p.m(3.0, 19.0).c(2.0, 13.0, 6.0, 9.5, 11.0, 9.5).c(16.0, 9.5, 20.0, 13.0, 19.0, 19.0);
    p.m(11.0, 14.0).c(8.0, 14.0, 5.5, 12.0, 5.5, 9.5).c(5.5, 8.0, 7.0, 7.0, 8.5, 7.5).c(10.5, 8.5, 12.0, 11.0, 11.0, 14.0);
    p.line(6.5, 8.0, 4.5, 5.0);
    p.circle(4.0, 4.0, 1.2);
    p.m(15.0, 14.0).c(18.0, 14.0, 20.5, 12.0, 20.5, 9.5).c(20.5, 8.0, 19.0, 7.0, 17.5, 7.5).c(15.5, 8.5, 14.0, 11.0, 15.0, 14.0);
    p.line(19.5, 8.0, 21.5, 5.0);
    p.circle(22.0, 4.0, 1.2);
}

/// An ear of corn, for harvest: the cob with its rows of kernels, and the husk's two leaves.
pub(in crate::stencil::family_icons) fn corn(p: &mut Pen) {
    p.m(12.0, 2.0)
        .c(15.5, 2.0, 16.0, 8.0, 15.5, 14.0)
        .c(15.0, 17.0, 13.5, 18.0, 12.0, 18.0)
        .c(10.5, 18.0, 9.0, 17.0, 8.5, 14.0)
        .c(8.0, 8.0, 8.5, 2.0, 12.0, 2.0)
        .close();
    p.line(12.0, 3.0, 12.0, 17.0);
    for (y, half) in [(6.0, 3.3), (10.0, 3.6), (14.0, 3.4)] {
        p.line(12.0 - half, y, 12.0 + half, y);
    }
    p.m(12.0, 22.0).c(9.0, 20.0, 4.0, 17.0, 3.0, 10.0).c(6.0, 13.0, 8.0, 15.0, 9.5, 17.0);
    p.m(12.0, 22.0).c(15.0, 20.0, 20.0, 17.0, 21.0, 10.0).c(18.0, 13.0, 16.0, 15.0, 14.5, 17.0);
}

/// A folding hand fan, open: its outline from the pivot, the ribs, the pivot and a tassel.
pub(in crate::stencil::family_icons) fn fan(p: &mut Pen) {
    let pivot = (12.0, 19.0);
    let (sx, sy) = polar(pivot.0, pivot.1, 10.0, 200.0);
    p.m(pivot.0, pivot.1).l(sx, sy).arc(pivot.0, pivot.1, 10.0, 10.0, 200.0, 340.0).close();
    for deg in [220.0, 240.0, 260.0, 280.0, 300.0, 320.0] {
        let ((x0, y0), (x1, y1)) = (polar(pivot.0, pivot.1, 3.0, deg), polar(pivot.0, pivot.1, 10.0, deg));
        p.line(x0, y0, x1, y1);
    }
    p.m(pivot.0, pivot.1);
    p.arc(pivot.0, pivot.1, 6.5, 6.5, 205.0, 335.0);
    p.poly(&[(12.0, 19.0), (12.0, 21.5), (11.0, 23.0)]);
}

/// A fanous, the lantern of Ramadan: the ring it hangs from, the pointed cap, the panelled body with its windows, the base and its tip.
pub(in crate::stencil::family_icons) fn fanous(p: &mut Pen) {
    p.circle(12.0, 2.5, 1.5);
    p.polygon(&[(9.0, 7.0), (12.0, 4.0), (15.0, 7.0)]);
    p.polygon(&[(8.0, 7.0), (16.0, 7.0), (17.0, 11.0), (16.0, 17.0), (8.0, 17.0), (7.0, 11.0)]);
    p.line(12.0, 7.0, 12.0, 17.0);
    p.line(7.0, 11.0, 17.0, 11.0);
    p.polygon(&[(9.0, 17.0), (15.0, 17.0), (13.5, 20.0), (10.5, 20.0)]);
    p.line(12.0, 20.0, 12.0, 22.0);
}

/// A festive paper lantern: the round body with its ribs, the bands at its top and foot, the cord and the tassel.
pub(in crate::stencil::family_icons) fn festive_lantern(p: &mut Pen) {
    p.ellipse(12.0, 12.0, 8.0, 6.5);
    p.line(12.0, 5.5, 12.0, 18.5);
    p.m(9.0, 5.9).c(6.0, 9.0, 6.0, 15.0, 9.0, 18.1);
    p.m(15.0, 5.9).c(18.0, 9.0, 18.0, 15.0, 15.0, 18.1);
    p.rounded(9.0, 3.8, 15.0, 5.6, 0.6);
    p.rounded(9.0, 18.4, 15.0, 20.2, 0.6);
    p.line(12.0, 1.0, 12.0, 3.8);
    p.line(12.0, 20.2, 12.0, 23.5);
    p.line(10.8, 21.0, 10.8, 23.0);
    p.line(13.2, 21.0, 13.2, 23.0);
}

/// A firecracker: the tube aslant with a band about its middle, the fuse and the sparks at its end.
pub(in crate::stencil::family_icons) fn firecracker(p: &mut Pen) {
    p.polygon(&[(3.2, 17.2), (13.2, 7.2), (16.8, 10.8), (6.8, 20.8)]);
    p.line(8.2, 12.2, 11.8, 15.8);
    p.m(15.0, 9.0).c(16.5, 7.5, 16.0, 5.5, 18.0, 4.5);
    rays(p, (20.0, 3.5), (1.0, 2.2), 6, 0.0);
}

/// Fireworks bursting: a large burst with sparks about it, and two smaller ones.
pub(in crate::stencil::family_icons) fn fireworks(p: &mut Pen) {
    rays(p, (8.0, 9.0), (2.5, 6.5), 8, 0.0);
    for k in 0..8 {
        let (x, y) = polar(8.0, 9.0, 8.0, 22.5 + 45.0 * k as f64);
        p.dot(x, y);
    }
    rays(p, (18.0, 6.5), (1.5, 4.0), 6, 30.0);
    rays(p, (18.0, 15.5), (1.0, 2.5), 6, 0.0);
}

/// A fortune cookie: the folded cookie with its crease, and the slip of paper coming out of it.
pub(in crate::stencil::family_icons) fn fortune_cookie(p: &mut Pen) {
    p.m(3.0, 14.0)
        .c(3.0, 7.0, 9.0, 4.0, 13.0, 6.0)
        .c(16.0, 7.5, 19.0, 8.0, 21.0, 12.0)
        .c(18.0, 12.0, 15.5, 13.5, 14.0, 16.0)
        .c(10.0, 17.5, 6.0, 17.0, 3.0, 14.0)
        .close();
    p.m(13.0, 6.0).c(12.0, 9.0, 12.5, 12.5, 14.0, 16.0);
    p.polygon(&[(15.0, 14.6), (21.5, 17.6), (20.7, 19.6), (14.2, 16.6)]);
}

/// A holiday wreath: the ring of greenery with its leaves, berries at the top, and a bow at the bottom.
pub(in crate::stencil::family_icons) fn holiday_wreath(p: &mut Pen) {
    let c = (12.0, 10.5);
    p.circle(c.0, c.1, 8.5);
    p.circle(c.0, c.1, 4.5);
    for k in 0..8 {
        let deg = 22.5 + 45.0 * k as f64;
        let ((x0, y0), (x1, y1)) = (polar(c.0, c.1, 5.6, deg), polar(c.0, c.1, 7.4, deg + 12.0));
        p.line(x0, y0, x1, y1);
    }
    p.dot(10.5, 4.0);
    p.dot(13.5, 4.0);
    p.m(12.0, 19.0).c(9.0, 17.0, 7.0, 19.5, 8.5, 21.0).c(9.5, 22.0, 11.0, 21.0, 12.0, 19.0);
    p.m(12.0, 19.0).c(15.0, 17.0, 17.0, 19.5, 15.5, 21.0).c(14.5, 22.0, 13.0, 21.0, 12.0, 19.0);
    p.line(11.0, 19.8, 9.5, 23.0);
    p.line(13.0, 19.8, 14.5, 23.0);
}

/// A Japanese doll, for the Doll Festival: the head with its hair and ornament, the wide robe with its collar and sleeves, and the hands folded.
pub(in crate::stencil::family_icons) fn japanese_doll(p: &mut Pen) {
    p.circle(12.0, 6.0, 3.0);
    p.m(8.8, 6.5).c(8.5, 2.5, 15.5, 2.5, 15.2, 6.5);
    p.line(12.0, 1.5, 12.0, 3.0);
    p.polygon(&[(10.0, 9.0), (14.0, 9.0), (20.0, 22.0), (4.0, 22.0)]);
    p.poly(&[(10.0, 9.0), (12.0, 12.5), (14.0, 9.0)]);
    p.poly(&[(8.5, 12.5), (3.0, 18.0), (7.0, 18.5)]);
    p.poly(&[(15.5, 12.5), (21.0, 18.0), (17.0, 18.5)]);
    p.rounded(10.5, 14.0, 13.5, 16.5, 0.8);
}

/// A jester's hat, for carnival and April Fools' Day: the band and three floppy points, each with a bell.
pub(in crate::stencil::family_icons) fn joker_hat(p: &mut Pen) {
    p.rounded(4.0, 15.0, 20.0, 18.5, 1.0);
    p.m(4.0, 15.0)
        .c(4.0, 11.0, 3.0, 9.0, 2.0, 8.0)
        .c(5.0, 8.5, 8.0, 10.0, 9.0, 12.0)
        .c(10.0, 9.0, 11.0, 7.0, 12.0, 5.0)
        .c(13.0, 7.0, 14.0, 9.0, 15.0, 12.0)
        .c(16.0, 10.0, 19.0, 8.5, 22.0, 8.0)
        .c(21.0, 9.0, 20.0, 11.0, 20.0, 15.0)
        .close();
    for (x, y) in [(1.9, 6.8), (12.0, 3.8), (22.1, 6.8)] {
        p.circle(x, y, 1.2);
    }
}

/// A woven ketupat, for Eid: the diamond with the weave across it both ways, and the two leaf ends at its top.
pub(in crate::stencil::family_icons) fn ketupat(p: &mut Pen) {
    p.polygon(&[(12.0, 5.0), (19.0, 12.5), (12.0, 20.0), (5.0, 12.5)]);
    for t in [1.0 / 3.0, 2.0 / 3.0] {
        p.line(12.0 - 7.0 * t, 5.0 + 7.5 * t, 19.0 - 7.0 * t, 12.5 + 7.5 * t);
        p.line(12.0 + 7.0 * t, 5.0 + 7.5 * t, 5.0 + 7.0 * t, 12.5 + 7.5 * t);
    }
    p.m(12.0, 5.0).c(11.0, 3.0, 9.5, 2.0, 8.0, 1.5);
    p.m(12.0, 5.0).c(13.0, 3.0, 14.5, 2.0, 16.0, 1.5);
}

/// A leprechaun's hat, for St Patrick's Day: the tall crown, the band with its buckle, and the wide brim.
pub(in crate::stencil::family_icons) fn leprechaun_hat(p: &mut Pen) {
    p.ellipse(12.0, 18.0, 10.0, 2.5);
    p.m(6.5, 17.0).l(7.5, 6.0).l(16.5, 6.0).l(17.5, 17.0);
    p.line(7.1, 11.5, 10.2, 11.5);
    p.line(13.8, 11.5, 16.9, 11.5);
    p.line(6.9, 14.5, 10.2, 14.5);
    p.line(13.8, 14.5, 17.1, 14.5);
    p.rounded(10.2, 10.8, 13.8, 15.2, 0.6);
}

/// A party eye mask: the mask with its two eye holes, and the stick it is held by.
pub(in crate::stencil::family_icons) fn party_mask(p: &mut Pen) {
    p.m(2.0, 8.0)
        .c(5.0, 5.0, 9.0, 6.0, 12.0, 8.0)
        .c(15.0, 6.0, 19.0, 5.0, 22.0, 8.0)
        .c(23.0, 12.0, 20.0, 16.0, 16.0, 15.5)
        .c(14.0, 15.0, 13.0, 13.0, 12.0, 13.0)
        .c(11.0, 13.0, 10.0, 15.0, 8.0, 15.5)
        .c(4.0, 16.0, 1.0, 12.0, 2.0, 8.0)
        .close();
    p.ellipse(7.5, 10.5, 2.5, 1.6);
    p.ellipse(16.5, 10.5, 2.5, 1.6);
    p.line(20.5, 14.8, 22.0, 22.0);
}

/// A pine and bamboo new-year decoration: three bamboo stalks cut aslant, pine sprigs at their sides, and the pot they stand in.
pub(in crate::stencil::family_icons) fn pine_decoration(p: &mut Pen) {
    p.polygon(&[(10.5, 4.5), (13.5, 2.5), (13.5, 15.0), (10.5, 15.0)]);
    p.polygon(&[(7.0, 7.5), (10.0, 5.5), (10.0, 15.0), (7.0, 15.0)]);
    p.polygon(&[(14.0, 7.5), (17.0, 5.5), (17.0, 15.0), (14.0, 15.0)]);
    p.polygon(&[(4.0, 15.0), (20.0, 15.0), (18.5, 22.0), (5.5, 22.0)]);
    p.line(4.6, 18.0, 19.4, 18.0);
    p.m(5.0, 15.0).c(3.0, 13.0, 2.5, 11.0, 3.0, 9.0);
    p.line(3.2, 12.0, 5.2, 11.0);
    p.m(19.0, 15.0).c(21.0, 13.0, 21.5, 11.0, 21.0, 9.0);
    p.line(20.8, 12.0, 18.8, 11.0);
}

/// A pot of gold, for St Patrick's Day: the round pot on its feet with its rim, and coins heaped on it.
pub(in crate::stencil::family_icons) fn pot_of_gold(p: &mut Pen) {
    p.m(5.0, 11.0).c(2.0, 13.0, 3.0, 20.0, 8.0, 21.5).l(16.0, 21.5).c(21.0, 20.0, 22.0, 13.0, 19.0, 11.0).close();
    p.rounded(3.5, 8.5, 20.5, 11.0, 1.2);
    p.ellipse(8.5, 7.3, 2.5, 1.0);
    p.ellipse(15.0, 7.3, 2.5, 1.0);
    p.ellipse(11.8, 5.0, 2.5, 1.0);
    p.line(7.0, 21.5, 6.0, 23.0);
    p.line(17.0, 21.5, 18.0, 23.0);
}

/// A pumpkin, for autumn: its round body with four ribs, the stem and a curling tendril.
pub(in crate::stencil::family_icons) fn pumpkin(p: &mut Pen) {
    p.m(12.0, 6.5)
        .c(18.0, 5.0, 23.0, 8.0, 22.5, 13.5)
        .c(22.0, 19.0, 17.5, 21.0, 12.0, 20.5)
        .c(6.5, 21.0, 2.0, 19.0, 1.5, 13.5)
        .c(1.0, 8.0, 6.0, 5.0, 12.0, 6.5)
        .close();
    p.m(12.0, 6.5).c(8.0, 8.0, 8.0, 19.0, 12.0, 20.5);
    p.m(12.0, 6.5).c(16.0, 8.0, 16.0, 19.0, 12.0, 20.5);
    p.m(7.5, 6.3).c(4.5, 9.0, 4.5, 18.0, 7.5, 20.6);
    p.m(16.5, 6.3).c(19.5, 9.0, 19.5, 18.0, 16.5, 20.6);
    p.m(11.0, 6.5).c(11.0, 4.5, 11.5, 3.0, 13.5, 2.5);
    p.m(12.5, 4.0).c(15.0, 3.0, 17.0, 4.0, 17.5, 5.5);
}

/// A sparkler: the stick aslant with its handle, and the sparks bursting from its tip.
pub(in crate::stencil::family_icons) fn sparkler(p: &mut Pen) {
    p.line(3.0, 21.0, 13.5, 10.5);
    p.line(3.8, 18.6, 5.4, 20.2);
    rays(p, (15.5, 8.5), (2.0, 5.0), 8, 0.0);
    for k in 0..8 {
        let (x, y) = polar(15.5, 8.5, 6.5, 22.5 + 45.0 * k as f64);
        p.dot(x, y);
    }
}

/// A holiday stocking: the cuff, the boot with its heel and toe, and the loop it hangs by.
pub(in crate::stencil::family_icons) fn stocking(p: &mut Pen) {
    p.rounded(7.0, 2.0, 17.0, 6.0, 1.0);
    p.m(8.0, 6.0)
        .l(8.0, 14.0)
        .c(8.0, 15.0, 5.0, 16.5, 4.5, 18.5)
        .c(4.0, 21.0, 6.0, 22.5, 8.5, 22.0)
        .l(13.0, 20.5)
        .c(15.0, 19.8, 16.0, 18.5, 16.0, 16.5)
        .l(16.0, 6.0);
    p.m(5.2, 17.0).c(6.8, 17.6, 7.4, 19.4, 7.0, 22.2);
    p.m(16.0, 3.0).c(18.5, 3.0, 18.5, 0.8, 16.5, 0.8);
}

/// A bamboo branch hung with wishes, for Tanabata: the stalk, two branches with leaves, and three paper slips on strings.
pub(in crate::stencil::family_icons) fn tanabata_tree(p: &mut Pen) {
    p.m(6.0, 23.0).c(7.0, 15.0, 9.0, 8.0, 14.0, 2.0);
    p.m(8.0, 13.0).c(11.0, 12.0, 14.0, 11.0, 18.0, 10.0);
    p.m(10.2, 7.5).c(13.0, 7.0, 16.0, 5.5, 19.0, 4.0);
    p.m(18.0, 10.0).q(20.5, 8.0, 21.5, 10.5).q(19.5, 11.5, 18.0, 10.0);
    p.m(19.0, 4.0).q(21.5, 2.0, 22.5, 4.5).q(20.5, 5.5, 19.0, 4.0);
    p.line(12.0, 11.8, 12.0, 13.5);
    p.rounded(11.0, 13.5, 13.0, 19.0, 0.3);
    p.line(16.5, 10.4, 16.5, 12.0);
    p.rounded(15.5, 12.0, 17.5, 17.0, 0.3);
    p.line(15.0, 6.5, 15.0, 7.5);
    p.rounded(14.0, 7.5, 16.0, 9.5, 0.3);
}

/// A turkey, for Thanksgiving: the fanned tail of feathers, the round body, the neck and head with the beak and wattle, and two legs.
pub(in crate::stencil::family_icons) fn turkey(p: &mut Pen) {
    let c = (13.0, 13.0);
    p.arc(c.0, c.1, 10.0, 10.0, 200.0, 340.0);
    for deg in [210.0, 240.0, 270.0, 300.0, 330.0] {
        let ((x0, y0), (x1, y1)) = (polar(c.0, c.1, 5.5, deg), polar(c.0, c.1, 10.0, deg));
        p.line(x0, y0, x1, y1);
    }
    p.circle(13.0, 15.0, 5.0);
    p.m(8.0, 8.5).c(8.5, 10.5, 9.0, 11.5, 10.0, 12.0);
    p.circle(6.5, 7.0, 1.8);
    p.poly(&[(4.8, 6.6), (3.4, 7.4), (4.9, 8.0)]);
    p.m(5.2, 8.5).c(4.7, 10.0, 5.6, 11.0, 6.0, 9.5);
    p.poly(&[(11.0, 20.0), (10.5, 22.5), (9.5, 23.0)]);
    p.poly(&[(15.0, 20.0), (15.5, 22.5), (16.5, 23.0)]);
}

/// A wind chime: the hook, the roof, four tubes on their strings, and the clapper and sail on the middle string.
pub(in crate::stencil::family_icons) fn wind_chime(p: &mut Pen) {
    p.line(12.0, 1.0, 12.0, 4.0);
    p.polygon(&[(5.0, 7.0), (12.0, 4.0), (19.0, 7.0)]);
    for (x0, x1, bottom) in [(5.5, 7.7, 16.5), (8.5, 10.7, 19.0), (13.3, 15.5, 18.0), (16.3, 18.5, 15.0)] {
        let mid = (x0 + x1) / 2.0;
        p.line(mid, 7.0, mid, 9.0);
        p.rounded(x0, 9.0, x1, bottom, 0.5);
    }
    p.line(12.0, 7.0, 12.0, 20.5);
    p.ellipse(12.0, 13.5, 1.5, 0.8);
    p.rounded(10.8, 20.5, 13.2, 23.5, 0.5);
}

/// A wishbone: the two arms joining at the bottom in a knob, as one outline.
pub(in crate::stencil::family_icons) fn wishbone(p: &mut Pen) {
    p.m(4.0, 2.5)
        .c(4.0, 9.0, 8.0, 15.0, 10.5, 18.0)
        .c(9.5, 19.5, 10.0, 21.5, 12.0, 21.5)
        .c(14.0, 21.5, 14.5, 19.5, 13.5, 18.0)
        .c(16.0, 15.0, 20.0, 9.0, 20.0, 2.5)
        .c(20.0, 1.5, 18.0, 1.5, 18.0, 2.5)
        .c(18.0, 8.5, 14.5, 13.5, 12.0, 16.0)
        .c(9.5, 13.5, 6.0, 8.5, 6.0, 2.5)
        .c(6.0, 1.5, 4.0, 1.5, 4.0, 2.5)
        .close();
}
