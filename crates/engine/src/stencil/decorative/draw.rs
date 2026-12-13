//! **Our own geometry of the 17 Decorative Shapes**, written from the words about each look in (M18) and from the connection points
//! and handles it records (`facts.rs`). Nothing is traced from, or measured on, another application's drawing. DiaCraft's own 8-Point Star and Burst, which have no counterpart, are drawn
//! where they were.

use std::f64::consts::PI;

use super::super::family_general::figure::{E, Member, Path, Pen, UserValue, Z, f, h, w};
use crate::stencil::maths::SameMaths;
use diacraft_doc::Cell;

/// Draws the Decorative Shapes master `id` (the ids of `facts.rs`).
pub(in crate::stencil) fn draw(id: &str, p: &mut Pen) {
    p.line_points(0.24);
    p.text_points(10.0);
    match id {
        "decorative.folded-corner" => folded_corner(p),
        "decorative.smiling-face" | "decorative.neutral-face" | "decorative.frowning-face" => face(p),
        "decorative.heart" => heart(p),
        "decorative.lightning-bolt" => lightning_bolt(p),
        "decorative.sun" => sun(p),
        "decorative.moon" => moon(p),
        "decorative.cloud" => cloud(p),
        "decorative.ribbon" => ribbon(p),
        "decorative.down-ribbon" => {
            ribbon(p);
            turned_over(p);
        }
        "decorative.curved-up-ribbon" => curved_ribbon(p),
        "decorative.curved-down-ribbon" => {
            curved_ribbon(p);
            turned_over(p);
        }
        "decorative.vertical-scroll" => {
            scroll(p);
            scroll_text(p, "Width-User.Roll*2", "Height");
        }
        "decorative.horizontal-scroll" => {
            scroll(p);
            scroll_text(p, "Width-User.Roll", "Height-User.Roll*2");
            // The sheet lies on its side: the same sheet turned a quarter turn to the right, as the tester read the drop.
            p.set("Angle", Cell::with_formula("-90 deg", None));
        }
        "decorative.wave" => wave(p, 1),
        "decorative.double-wave" => wave(p, 2),
        _ => {}
    }
}

fn held(value: &str, least: &str, most: &str) -> String {
    format!("MIN(MAX({value},{least}),{most})")
}

fn n9(v: f64) -> String {
    super::super::number_text(v)
}

/// A square sheet with the bottom right corner turned up as a darker triangle.
fn folded_corner(p: &mut Pen) {
    p.handle_at(0, w(0.8), h(0.2));
    p.user("XFold", UserValue::Length(f(held(&format!("Width-{}", p.hx(0)), "0", "Width*0.5"))));
    p.user("YFold", UserValue::Length(f(held(&p.hy(0), "0", "Height*0.5"))));
    p.path(Path::polygon(vec![(Z, Z), (f("Width-User.XFold"), Z), (w(1.0), f("User.YFold")), (w(1.0), h(1.0)), (Z, h(1.0))]));
    let fold = Path::polygon(vec![
        (f("Width-Sheet.5!User.XFold"), Z),
        (w(1.0), f("Sheet.5!User.YFold")),
        (f("Width-Sheet.5!User.XFold"), f("Sheet.5!User.YFold")),
    ]);
    p.members_over();
    p.member(Member::new("Fold", vec![fold]).tinted(-20));
}

/// A circle with two eyes and a mouth whose bend the handle sets: below the corners of the mouth for a smile, level for neutral, above for a frown.
fn face(p: &mut Pen) {
    let start = p.facts.handles.first().map_or(0.3, |handle| handle.y);
    p.handle_at(0, w(0.5), h(start));
    p.user("Mouth", UserValue::Length(f(held(&p.hy(0), "Height*0.15", "Height*0.45"))));
    p.path(Path::full_ellipse());
    let mouth = Path::from(w(0.28), h(0.3)).arc((w(0.72), h(0.3)), (w(0.5), f("User.Mouth")), f("Width/Height*0.8")).open();
    p.path(mouth);
    // The words stand below the face, as M6 gives: centred and middle, the block's middle at -0.118 of the height and 0.235 of it high (one line of 10 pt). As wide as the face
    // (30 mm at the drop size), DiaCraft's own rule: the spec's 0.094 of the box is the width of an empty block (Q-FLOWSWEEP3).
    for (name, value) in [("TxtPinX", "Width*0.5"), ("TxtPinY", "Height*-0.118"), ("TxtWidth", "Width*1"), ("TxtHeight", "Height*0.235")] {
        p.length(name, value);
    }
    p.length("TxtLocPinX", "TxtWidth*0.5");
    p.length("TxtLocPinY", "TxtHeight*0.5");
    p.members_over();
    for (name, across) in [("Left eye", 0.35), ("Right eye", 0.65)] {
        let frame = [
            format!("Sheet.5!Width*{}", n9(across)),
            "Sheet.5!Height*0.65".to_owned(),
            "Sheet.5!Width*0.15".to_owned(),
            "Sheet.5!Height*0.15".to_owned(),
        ];
        let mut eye = Member::new(name, vec![Path::full_ellipse()]).cell("FillForegnd", Cell::with_formula("Sheet.5!LineColor", None));
        eye.frame = Some(frame);
        p.member(eye);
    }
}

/// A symmetrical heart through the points the spec records: two round lobes above and a point below.
fn heart(p: &mut Pen) {
    // Arcs from the bottom point through the recorded places to the notch on the right, and back down the left as its mirror; the top of each lobe is a circle's arc in the box's shares.
    let side = f("Width/Height");
    let places: [((f64, f64), (f64, f64)); 6] = [
        ((0.9458, 0.5), (0.75, 0.25)),
        ((0.9268, 0.9268), (0.9742, 0.7406)),
        ((0.5, 0.75), (0.75, 1.0)),
        ((0.0732, 0.9268), (0.25, 1.0)),
        ((0.0542, 0.5), (0.0258, 0.7406)),
        ((0.5, 0.0), (0.25, 0.25)),
    ];
    let mut path = Path::from(w(0.5), Z);
    for ((x, y), (through_x, through_y)) in places {
        path = path.arc((w(x), h(y)), (w(through_x), h(through_y)), side.clone());
    }
    p.path(path);
}

/// A zigzag bolt whose corners are the connection points.
fn lightning_bolt(p: &mut Pen) {
    let corners: Vec<(f64, f64)> = p.facts.points.iter().map(|m| (m.x, m.y)).collect();
    p.path(Path::shares(&corners));
}

/// A disc in a ring of eight triangular rays; the handle sets the disc against the rays.
fn sun(p: &mut Pen) {
    p.handle_at(0, w(0.2), h(0.5));
    p.user("Disc", UserValue::Number(f(held(&format!("0.5-{}/Width", p.hx(0)), "0.1", "0.45"))));
    let mut outline = Vec::new();
    for k in 0..8_u32 {
        let tip = PI / 4.0 * f64::from(k);
        let valley = tip + PI / 8.0;
        let round = |v: f64| (v * 1.0e4).round() / 1.0e4;
        outline.push((w(round(0.5 + 0.5 * tip.same_cos())), h(round(0.5 + 0.5 * tip.same_sin()))));
        outline.push((
            f(format!("Width*0.5+Width*User.Disc*{}", n9(valley.same_cos()))),
            f(format!("Height*0.5+Height*User.Disc*{}", n9(valley.same_sin()))),
        ));
    }
    p.path(Path::polygon(outline));
    p.path(Path::ellipse((w(0.5), h(0.5)), f("Width*User.Disc*0.92"), f("Height*User.Disc*0.92")).open());
}

/// A crescent: the left half of a circle outside, and inside an arc whose middle the handle moves.
fn moon(p: &mut Pen) {
    p.handle_at(0, w(0.6), h(0.5));
    p.user("Inner", UserValue::Length(f(held(&p.hx(0), "Width*0.1", "Width*0.95"))));
    let outer = f("Width*2/Height");
    let inner = f("(Width-User.Inner)*2/Height");
    p.path(Path::from(w(1.0), h(1.0)).arc((w(1.0), Z), (Z, h(0.5)), outer).arc((w(1.0), h(1.0)), (f("User.Inner"), h(0.5)), inner));
    p.point_at(2, f("User.Inner"), h(0.5));
}

/// A cloud of puffs: the connection points are the tops of the puffs, and between two of them the outline dips toward the middle.
fn cloud(p: &mut Pen) {
    let tops: Vec<(f64, f64)> = p.facts.points.iter().map(|m| (m.x, m.y)).collect();
    let Some(&first) = tops.first() else { return };
    let round = |v: f64| (v * 1.0e4).round() / 1.0e4;
    let side = f("Width/Height");
    let mut path = Path::from(w(first.0), h(first.1));
    for (i, &from) in tops.iter().enumerate() {
        let to = tops.get((i + 1) % tops.len()).copied().unwrap_or(first);
        let mid = ((from.0 + to.0) / 2.0, (from.1 + to.1) / 2.0);
        // The dip stands a part of the way from the middle of the two tops to the middle of the cloud, and each half of the puff bows out from it.
        let cusp = (round(mid.0 + (0.5 - mid.0) * 0.12), round(mid.1 + (0.5 - mid.1) * 0.12));
        let bow = |a: (f64, f64), b: (f64, f64)| {
            let (x, y) = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
            (w(round(x + (x - 0.5) * 0.08)), h(round(y + (y - 0.5) * 0.08)))
        };
        path = path.arc((w(cusp.0), h(cusp.1)), bow(from, cusp), side.clone());
        path = path.arc((w(to.0), h(to.1)), bow(cusp, to), side.clone());
    }
    p.path(path);
}

/// A Down master is its Up master turned over top to bottom (S-R9, S-R10): the same figure, text block, points, handles and member in its own frame, and `FlipY` 1 on the
/// root. The word is never mirrored, so it reads upright on the front panel.
fn turned_over(p: &mut Pen) {
    p.number("FlipY", 1.0);
}

/// A flat front panel from the band's height to the top of the box with a tail behind it at each end. The handles set the panel's width and the band's thickness.
fn ribbon(p: &mut Pen) {
    p.handle_at(0, w(0.2), Z);
    p.handle_at(1, w(0.5), h(0.2));
    p.user("Front", UserValue::Length(f(held(&p.hx(0), "Width*0.05", "Width*0.45"))));
    p.user("Band", UserValue::Length(f(held(&p.hy(1), "Height*0.05", "Height*0.5"))));
    p.path(Path::polygon(vec![
        (f("User.Front"), f("User.Band")),
        (f("Width-User.Front"), f("User.Band")),
        (f("Width-User.Front"), f("Height")),
        (f("User.Front"), f("Height")),
    ]));
    // A y of the tails, which read the group's cells; the box's bottom edge is said as its own.
    let y = |text: &str| if text == "0" { Z } else { f(text.replace("User.", "Sheet.5!User.")) };
    let g = "Sheet.5!User.Front";
    let left = Path::polygon(vec![
        (Z, y("0")),
        (f(format!("{g}+Width*0.05")), y("0")),
        (f(format!("{g}+Width*0.05")), y("Height-User.Band")),
        (Z, y("Height-User.Band")),
        (f("(Sheet.5!User.Front+Width*0.05)*0.5"), y("(Height-User.Band)*0.5")),
    ]);
    let right = Path::polygon(vec![
        (w(1.0), y("0")),
        (f(format!("Width-{g}-Width*0.05")), y("0")),
        (f(format!("Width-{g}-Width*0.05")), y("Height-User.Band")),
        (w(1.0), y("Height-User.Band")),
        (f("Width-(Sheet.5!User.Front+Width*0.05)*0.5"), y("(Height-User.Band)*0.5")),
    ]);
    p.member(Member::new("Tails", vec![left, right]).tinted(-15));
    // The words keep to the front panel above the band (M6), and the points to the tails' notches and the band.
    front_text(p, "(Height+User.Band)*0.5", "Height-User.Band");
    p.point_at(0, f("(User.Front+Width*0.05)*0.5"), f("(Height-User.Band)*0.5"));
    p.point_at(1, f("Width-(User.Front+Width*0.05)*0.5"), f("(Height-User.Band)*0.5"));
    p.point_at(3, w(0.5), f("User.Band"));
}

/// A ribbon whose band bows into an arc: the third handle sets how far.
fn curved_ribbon(p: &mut Pen) {
    p.handle_at(0, w(0.5), h(0.2));
    p.handle_at(1, Z, h(0.9));
    p.handle_at(2, w(0.2), Z);
    p.user("Band", UserValue::Length(f(held(&p.hy(0), "Height*0.05", "Height*0.5"))));
    p.user("Bow", UserValue::Length(f(held(&format!("Height-{}", p.hy(1)), "Height*0.01", "Height*0.3"))));
    p.user("Front", UserValue::Length(f(held(&p.hx(2), "Width*0.05", "Width*0.45"))));
    // The `User` rows M12 records for the curved ribbons; nothing of the figure reads them.
    p.user("Fold1Pcnt", UserValue::Number(E::N(0.325)));
    p.user("Fold2Pcnt", UserValue::Number(E::N(0.2)));
    p.user("PntOnPath", UserValue::Point("PNT(0.7728,0.2094)"));
    let bow = "User.Bow";
    let ratio = f("(Width-2*User.Front)*0.5/MAX(User.Bow,Height*0.001)");
    let panel = Path::from(f("User.Front"), f(format!("Height-{bow}")))
        .arc((f("Width-User.Front"), f(format!("Height-{bow}"))), (w(0.5), f("Height")), ratio.clone())
        .line(f("Width-User.Front"), f(format!("User.Band-{bow}*0.5")))
        .arc((f("User.Front"), f(format!("User.Band-{bow}*0.5"))), (w(0.5), f("User.Band")), ratio)
        .line(f("User.Front"), f(format!("Height-{bow}")));
    p.path(panel);
    // The tails hang behind, their notch where the spec records its point at the start.
    let top = "(Height-Sheet.5!User.Band-Sheet.5!User.Bow)";
    let notch = f(format!("{top}*0.633714"));
    let upper = f(top.to_owned());
    let lower = f(format!("{top}*0.267428"));
    let g = "Sheet.5!User.Front";
    let tail = |near: E, far: String, tip: String| {
        Path::polygon(vec![
            (near.clone(), upper.clone()),
            (f(far.clone()), upper.clone()),
            (f(far), lower.clone()),
            (near, lower.clone()),
            (f(tip), notch.clone()),
        ])
    };
    let tip = format!("({g}+Width*0.05)*0.4972");
    let left = tail(Z, format!("{g}+Width*0.05"), tip.clone());
    let right = tail(w(1.0), format!("Width-{g}-Width*0.05"), format!("Width-{tip}"));
    p.member(Member::new("Tails", vec![left, right]).tinted(-15));
    // The words keep to the front panel, moving with its bow; the first two points to the tails' notches and the last to the band.
    front_text(p, "(Height+User.Band)*0.5+(User.Bow-Height*0.1)*0.5", "Height-User.Band-User.Bow+Height*0.1");
    let notch_up = "(Height-User.Band-User.Bow)*0.633714";
    p.point_at(0, f("Width-(User.Front+Width*0.05)*0.4972"), f(notch_up));
    p.point_at(1, f("(User.Front+Width*0.05)*0.4972"), f(notch_up));
    p.point_at(3, w(0.5), f("User.Band"));
}

/// A sheet with a rolled curl at the top and at the bottom whose size the handle sets.
fn scroll(p: &mut Pen) {
    p.handle_at(0, Z, h(0.875));
    p.user("Roll", UserValue::Length(f(held(&format!("Height-{}", p.hy(0)), "Height*0.02", "MIN(Width,Height)*0.3"))));
    let d = "User.Roll";
    p.path(Path::polygon(vec![
        (f(d), f(d)),
        (f(format!("Width-{d}")), f(d)),
        (f(format!("Width-{d}")), f(format!("Height-{d}"))),
        (f(d), f(format!("Height-{d}"))),
    ]));
    let g = "Sheet.5!User.Roll";
    // A capsule from `x0` to `x1` between `y0` and `y1`, its ends half circles of the roll.
    let capsule = |x0: String, x1: String, y0: String, y1: String| {
        let r = format!("{g}*0.5");
        Path::from(f(format!("{x0}+{r}")), f(y0.clone()))
            .line(f(format!("{x1}-{r}")), f(y0.clone()))
            .arc((f(format!("{x1}-{r}")), f(y1.clone())), (f(x1.clone()), f(format!("{y0}+{r}"))), E::N(1.0))
            .line(f(format!("{x0}+{r}")), f(y1.clone()))
            .arc((f(format!("{x0}+{r}")), f(y0.clone())), (f(x0), f(format!("{y0}+{r}"))), E::N(1.0))
    };
    let upper = capsule("0".to_owned(), format!("Width-{g}"), format!("Height-{g}"), "Height".to_owned());
    let lower = capsule(g.to_owned(), "Width".to_owned(), "0".to_owned(), g.to_owned());
    p.member(Member::new("Rolls", vec![upper, lower]).tinted(-10));
    p.point_at(0, f(d), h(0.5));
    p.point_at(1, f(format!("Width-{d}")), h(0.5));
}

/// A band whose top and bottom edges are `waves` waves each; the handle sets the height of the wave.
/// A scroll's words on the sheet between its rolls (M6): `wide` by `high`, half a roll below the middle.
fn scroll_text(p: &mut Pen, wide: &str, high: &str) {
    for (name, value) in [("TxtPinX", "Width*0.5"), ("TxtPinY", "Height*0.5-User.Roll*0.5"), ("TxtWidth", wide), ("TxtHeight", high)] {
        p.length(name, value);
    }
    p.length("TxtLocPinX", "TxtWidth*0.5");
    p.length("TxtLocPinY", "TxtHeight*0.5");
}

fn wave(p: &mut Pen, waves: u32) {
    p.handle_at(0, Z, h(0.85));
    // The whole swing of the edge, twice the way the handle stands below the top.
    p.user("Amp", UserValue::Length(f(held(&format!("(Height-{})*2", p.hy(0)), "Height*0.02", "Height*0.5"))));
    let swing = "User.Amp*0.5";
    let halves = waves * 2;
    let share = |k: u32| f64::from(k) / f64::from(halves);
    // The half wave from `k` to `k+1` bows up on the even ones and down on the odd ones, about the line `base`.
    let ratio = f(format!("Width*{}/({swing})", n9(0.5 / f64::from(halves))));
    let crest = |base: &str, k: u32| if k.is_multiple_of(2) { format!("{base}+{swing}") } else { format!("{base}-{swing}") };
    let (low, high) = (swing, "Height-User.Amp*0.5");
    // Along the bottom from the left, up the right side, back along the top.
    let mut path = Path::from(Z, f(low));
    for k in 0..halves {
        path = path.arc((w(share(k + 1)), f(low)), (w((share(k) + share(k + 1)) / 2.0), f(crest(low, k + 1))), ratio.clone());
    }
    path = path.line(w(1.0), f(high));
    for k in (0..halves).rev() {
        path = path.arc((w(share(k)), f(high)), (w((share(k) + share(k + 1)) / 2.0), f(crest(high, k))), ratio.clone());
    }
    p.path(path.line(Z, f(low)));
    // The top and bottom points swing with the edges.
    p.point_at(2, w(0.5), f(p.hy(0)));
    p.point_at(3, w(0.5), f(format!("Height-{}", p.hy(0))));
}

/// The text block of a ribbon's front panel (M6): as wide as the panel, `high` high and centred `up` the box.
fn front_text(p: &mut Pen, up: &str, high: &str) {
    for (name, value) in [("TxtPinX", "Width*0.5"), ("TxtPinY", up), ("TxtWidth", "Width-User.Front*2"), ("TxtHeight", high)] {
        p.length(name, value);
    }
    p.length("TxtLocPinX", "TxtWidth*0.5");
    p.length("TxtLocPinY", "TxtHeight*0.5");
}
