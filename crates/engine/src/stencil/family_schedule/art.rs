//! The 32 day marks of Calendar Shapes (S-R8, masters 9 to 40): small pictures to put on a day, each **DiaCraft's own drawing in code**, from the name and the words
//! of M18 alone (no icon file, no other application's art). Each is a 15 mm group of two members, a picture and the member that holds the words a person types, whose place the one
//! control handle sets (ours): the words stand right of the picture, as the handle sits on drop. Moon phases has five members: the disc, the dark of each phase that shows
//! one (new moon, first quarter, last quarter) and the words, and its menu picks the phase (`User.MoonPhase`, 0 new, 1 first quarter, 2 last quarter, 3 full).

use diacraft_doc::Cell;

use super::build::{Figure, words_member};
use super::spec::Extra;
use crate::stencil::MASTER_SHAPE_ID;
use crate::stencil::family_general::figure::{E, Facts, Member, Path, h, w};
use crate::stencil::maths::SameMaths;

/// A point of the picture as shares of the box.
type P = (f64, f64);

fn at((x, y): P) -> (E, E) {
    (w(x), h(y))
}

/// An open polyline through `points`.
fn polyline(points: &[P]) -> Path {
    let mut rest = points.iter();
    let Some(first) = rest.next() else { return Path::shares(&[]) };
    let (x, y) = at(*first);
    let mut path = Path::from(x, y);
    for p in rest {
        let (x, y) = at(*p);
        path = path.line(x, y);
    }
    path.open()
}

/// The ellipse about `centre` with the half axes `rx` and `ry`, as shares.
fn ellipse(centre: P, rx: f64, ry: f64) -> Path {
    Path::ellipse(at(centre), w(rx), h(ry))
}

/// A circular arc from `from` to `to` through `via` (shares), closed or open by the caller.
fn round(path: Path, to: P, via: P) -> Path {
    path.arc(at(to), at(via), E::N(1.0))
}

/// A cloud in the box from `(x0, y0)` to `(x1, y1)` (shares): a flat bottom and three bumps.
fn cloud(x0: f64, y0: f64, x1: f64, y1: f64) -> Path {
    let (dx, dy) = (x1 - x0, y1 - y0);
    let p = |u: f64, v: f64| (x0 + u * dx, y0 + v * dy);
    let (sx, sy) = at(p(0.12, 0.0));
    let mut path = Path::from(sx, sy).line(w(x0 + 0.88 * dx), h(y0));
    path = round(path, p(0.86, 0.62), p(1.0, 0.3));
    path = round(path, p(0.52, 0.86), p(0.75, 0.98));
    path = round(path, p(0.2, 0.62), p(0.3, 0.98));
    path = round(path, p(0.12, 0.0), p(0.0, 0.3));
    path
}

/// A star of `n` points about `centre`, its outer and inner radii shares of the box's sides.
fn star(n: u32, centre: P, outer: f64, inner: f64) -> Path {
    let points: Vec<P> = (0..n * 2)
        .map(|k| {
            let r = if k % 2 == 0 { outer } else { inner };
            let a = std::f64::consts::FRAC_PI_2 + f64::from(k) * std::f64::consts::PI / f64::from(n);
            (centre.0 + r * a.same_cos(), centre.1 + r * a.same_sin())
        })
        .collect();
    Path::shares(&points)
}

/// Rays round a sun at `centre`: `n` short lines from `r0` to `r1` (shares of the box's sides).
fn rays(n: u32, centre: P, r0: f64, r1: f64) -> Vec<Path> {
    (0..n)
        .map(|k| {
            let a = f64::from(k) * std::f64::consts::TAU / f64::from(n);
            polyline(&[(centre.0 + r0 * a.same_cos(), centre.1 + r0 * a.same_sin()), (centre.0 + r1 * a.same_cos(), centre.1 + r1 * a.same_sin())])
        })
        .collect()
}

/// A colour of DiaCraft's palette for a picture's fill.
fn colour(rgb: (u8, u8, u8)) -> Cell {
    Cell::with_formula(&format!("RGB({},{},{})", rgb.0, rgb.1, rgb.2), None)
}

const SUN: (u8, u8, u8) = (247, 196, 64);
const SKY: (u8, u8, u8) = (120, 170, 220);
const LEAF: (u8, u8, u8) = (96, 170, 96);
const ROSE: (u8, u8, u8) = (220, 96, 96);
const PAPER: (u8, u8, u8) = (250, 246, 230);
const SLATE: (u8, u8, u8) = (150, 160, 175);
const NIGHT: (u8, u8, u8) = (60, 64, 80);
const MOON: (u8, u8, u8) = (240, 236, 200);

/// The picture of the mark `kind`: its paths and the colour of their fill.
fn picture(kind: &str) -> (Vec<Path>, (u8, u8, u8)) {
    match kind {
        "clock" => (vec![ellipse((0.5, 0.5), 0.48, 0.48), polyline(&[(0.5, 0.82), (0.5, 0.5), (0.74, 0.38)])], PAPER),
        "note" => (
            vec![
                Path::shares(&[(0.12, 0.02), (0.88, 0.02), (0.88, 0.72), (0.62, 0.98), (0.12, 0.98)]),
                polyline(&[(0.62, 0.98), (0.62, 0.72), (0.88, 0.72)]),
                polyline(&[(0.24, 0.6), (0.56, 0.6)]),
                polyline(&[(0.24, 0.42), (0.76, 0.42)]),
                polyline(&[(0.24, 0.24), (0.76, 0.24)]),
            ],
            PAPER,
        ),
        "reminder" => (
            vec![
                Path::shares(&[(0.1, 0.18), (0.9, 0.18), (0.78, 0.36), (0.74, 0.74), (0.5, 0.92), (0.26, 0.74), (0.22, 0.36)]),
                ellipse((0.5, 0.1), 0.09, 0.08),
            ],
            SUN,
        ),
        "important" => (
            vec![
                ellipse((0.5, 0.5), 0.48, 0.48),
                Path::shares(&[(0.44, 0.36), (0.56, 0.36), (0.58, 0.82), (0.42, 0.82)]),
                ellipse((0.5, 0.2), 0.07, 0.07),
            ],
            ROSE,
        ),
        "attention" => (
            vec![Path::shares(&[(0.05, 0.05), (0.95, 0.05), (0.5, 0.95)]), polyline(&[(0.5, 0.65), (0.5, 0.35)]), ellipse((0.5, 0.2), 0.06, 0.04)],
            SUN,
        ),
        "meeting" => (
            vec![
                ellipse((0.32, 0.72), 0.16, 0.14),
                ellipse((0.68, 0.72), 0.16, 0.14),
                Path::shares(&[(0.02, 0.05), (0.5, 0.05), (0.5, 0.34), (0.32, 0.52), (0.14, 0.52), (0.02, 0.34)]),
                Path::shares(&[(0.5, 0.05), (0.98, 0.05), (0.98, 0.34), (0.86, 0.52), (0.68, 0.52), (0.5, 0.34)]),
            ],
            SKY,
        ),
        "pushpin" => (vec![ellipse((0.5, 0.74), 0.38, 0.24), Path::shares(&[(0.46, 0.5), (0.54, 0.5), (0.5, 0.02)])], ROSE),
        "idea" => (
            vec![
                ellipse((0.5, 0.62), 0.46, 0.34),
                Path::shares(&[(0.3, 0.06), (0.7, 0.06), (0.7, 0.3), (0.3, 0.3)]),
                polyline(&[(0.3, 0.18), (0.7, 0.18)]),
            ],
            SUN,
        ),
        "to-do" => (
            vec![
                Path::shares(&[(0.06, 0.02), (0.94, 0.02), (0.94, 0.98), (0.06, 0.98)]),
                polyline(&[(0.18, 0.74), (0.28, 0.64), (0.44, 0.84)]),
                polyline(&[(0.54, 0.72), (0.84, 0.72)]),
                polyline(&[(0.18, 0.44), (0.28, 0.34), (0.44, 0.54)]),
                polyline(&[(0.54, 0.42), (0.84, 0.42)]),
                polyline(&[(0.18, 0.16), (0.84, 0.16)]),
            ],
            PAPER,
        ),
        "completion" => (vec![ellipse((0.5, 0.5), 0.48, 0.48), polyline(&[(0.24, 0.5), (0.42, 0.3), (0.76, 0.7)])], LEAF),
        "milestone" => (vec![polyline(&[(0.14, 0.02), (0.14, 0.98)]), Path::shares(&[(0.14, 0.98), (0.96, 0.8), (0.14, 0.58)])], ROSE),
        "kickoff" => (
            vec![
                Path::shares(&[(0.5, 0.98), (0.8, 0.66), (0.8, 0.24), (0.2, 0.24), (0.2, 0.66)]),
                Path::shares(&[(0.2, 0.4), (0.02, 0.18), (0.2, 0.24)]),
                Path::shares(&[(0.8, 0.4), (0.98, 0.18), (0.8, 0.24)]),
                Path::shares(&[(0.36, 0.24), (0.64, 0.24), (0.5, 0.02)]),
                ellipse((0.5, 0.6), 0.12, 0.08),
            ],
            SKY,
        ),
        "travel-air" => (
            vec![Path::shares(&[
                (0.02, 0.5),
                (0.4, 0.56),
                (0.3, 0.96),
                (0.44, 0.96),
                (0.64, 0.58),
                (0.92, 0.62),
                (0.98, 0.5),
                (0.92, 0.38),
                (0.64, 0.42),
                (0.44, 0.04),
                (0.3, 0.04),
                (0.4, 0.44),
            ])],
            SLATE,
        ),
        "travel-train" => (
            vec![
                Path::shares(&[(0.16, 0.16), (0.84, 0.16), (0.84, 0.98), (0.16, 0.98)]),
                Path::shares(&[(0.24, 0.6), (0.76, 0.6), (0.76, 0.88), (0.24, 0.88)]),
                ellipse((0.32, 0.34), 0.06, 0.06),
                ellipse((0.68, 0.34), 0.06, 0.06),
                polyline(&[(0.24, 0.16), (0.1, 0.02)]),
                polyline(&[(0.76, 0.16), (0.9, 0.02)]),
            ],
            ROSE,
        ),
        "travel-car" => (
            vec![
                Path::shares(&[(0.02, 0.2), (0.98, 0.2), (0.98, 0.5), (0.78, 0.56), (0.64, 0.92), (0.3, 0.92), (0.18, 0.56), (0.02, 0.5)]),
                ellipse((0.26, 0.2), 0.11, 0.18),
                ellipse((0.74, 0.2), 0.11, 0.18),
            ],
            SKY,
        ),
        "travel-ship" => (
            vec![
                Path::shares(&[(0.02, 0.44), (0.98, 0.44), (0.82, 0.04), (0.16, 0.04)]),
                Path::shares(&[(0.3, 0.44), (0.7, 0.44), (0.7, 0.72), (0.3, 0.72)]),
                Path::shares(&[(0.44, 0.72), (0.58, 0.72), (0.58, 0.98), (0.44, 0.98)]),
            ],
            SLATE,
        ),
        "vacation" => {
            let mut canopy = Path::from(w(0.04), h(0.62)).line(w(0.96), h(0.62));
            canopy = round(canopy, (0.04, 0.62), (0.5, 0.98));
            (vec![canopy, polyline(&[(0.5, 0.62), (0.5, 0.06), (0.4, 0.02)]), polyline(&[(0.02, 0.06), (0.98, 0.06)])], SUN)
        }
        "special-event" => (
            vec![
                Path::shares(&[(0.06, 0.02), (0.94, 0.02), (0.94, 0.64), (0.06, 0.64)]),
                polyline(&[(0.5, 0.02), (0.5, 0.64)]),
                polyline(&[(0.06, 0.4), (0.94, 0.4)]),
                Path::shares(&[(0.5, 0.64), (0.2, 0.92), (0.14, 0.72)]),
                Path::shares(&[(0.5, 0.64), (0.8, 0.92), (0.86, 0.72)]),
            ],
            ROSE,
        ),
        "celebration" => (
            vec![
                ellipse((0.36, 0.66), 0.26, 0.3),
                ellipse((0.7, 0.72), 0.24, 0.26),
                polyline(&[(0.36, 0.36), (0.44, 0.02)]),
                polyline(&[(0.7, 0.46), (0.5, 0.02)]),
            ],
            ROSE,
        ),
        "birthday" => (
            vec![
                Path::shares(&[(0.06, 0.02), (0.94, 0.02), (0.94, 0.5), (0.06, 0.5)]),
                polyline(&[(0.06, 0.26), (0.94, 0.26)]),
                Path::shares(&[(0.28, 0.5), (0.34, 0.5), (0.34, 0.78), (0.28, 0.78)]),
                Path::shares(&[(0.47, 0.5), (0.53, 0.5), (0.53, 0.78), (0.47, 0.78)]),
                Path::shares(&[(0.66, 0.5), (0.72, 0.5), (0.72, 0.78), (0.66, 0.78)]),
                ellipse((0.31, 0.88), 0.04, 0.08),
                ellipse((0.5, 0.88), 0.04, 0.08),
                ellipse((0.69, 0.88), 0.04, 0.08),
            ],
            PAPER,
        ),
        "anniversary" => (vec![ellipse((0.34, 0.5), 0.32, 0.36).open(), ellipse((0.66, 0.5), 0.32, 0.36).open()], SUN),
        "sports" => {
            let left = round(Path::from(w(0.2), h(0.14)), (0.2, 0.86), (0.42, 0.5)).open();
            let right = round(Path::from(w(0.8), h(0.14)), (0.8, 0.86), (0.58, 0.5)).open();
            (vec![ellipse((0.5, 0.5), 0.48, 0.48), left, right, polyline(&[(0.02, 0.5), (0.98, 0.5)])], SUN)
        }
        "circle-label" => (vec![ellipse((0.5, 0.5), 0.48, 0.48)], SKY),
        "square-label" => (vec![Path::shares(&[(0.02, 0.02), (0.98, 0.02), (0.98, 0.98), (0.02, 0.98)])], SKY),
        "star-label" => (vec![star(5, (0.5, 0.48), 0.5, 0.2)], SUN),
        "sunny" => {
            let mut paths = vec![ellipse((0.5, 0.5), 0.26, 0.26)];
            paths.extend(rays(6, (0.5, 0.5), 0.34, 0.48));
            (paths, SUN)
        }
        "partly-cloudy" => {
            let mut paths = vec![ellipse((0.62, 0.66), 0.22, 0.26)];
            paths.extend(rays(6, (0.62, 0.66), 0.3, 0.38));
            paths.push(cloud(0.02, 0.04, 0.72, 0.62));
            (paths, SUN)
        }
        "cloudy" => (vec![cloud(0.02, 0.04, 0.98, 0.96)], SLATE),
        "rain" => (
            vec![
                cloud(0.04, 0.36, 0.96, 0.98),
                polyline(&[(0.28, 0.28), (0.2, 0.04)]),
                polyline(&[(0.52, 0.28), (0.44, 0.04)]),
                polyline(&[(0.76, 0.28), (0.68, 0.04)]),
            ],
            SKY,
        ),
        "lightning" => (
            vec![
                cloud(0.04, 0.4, 0.96, 0.98),
                Path::shares(&[(0.5, 0.42), (0.3, 0.2), (0.48, 0.2), (0.36, 0.0), (0.66, 0.28), (0.5, 0.28), (0.62, 0.42)]),
            ],
            SUN,
        ),
        "storm" => (
            vec![
                cloud(0.04, 0.4, 0.96, 0.98),
                Path::shares(&[(0.56, 0.42), (0.38, 0.2), (0.52, 0.2), (0.42, 0.0), (0.7, 0.28), (0.56, 0.28), (0.66, 0.42)]),
                polyline(&[(0.22, 0.32), (0.16, 0.08)]),
                polyline(&[(0.84, 0.32), (0.78, 0.08)]),
            ],
            SLATE,
        ),
        _ => (vec![ellipse((0.5, 0.5), 0.48, 0.48)], SLATE),
    }
}

/// The member that holds the words a person types: unpainted, over the whole box, its text block where the group's handle is.
fn label() -> Member {
    let g = format!("Sheet.{MASTER_SHAPE_ID}");
    let mut member = words_member("Label");
    for (name, formula) in [
        ("TxtPinX", format!("{g}!Controls.Row_1")),
        ("TxtPinY", format!("{g}!Controls.Row_1.Y")),
        ("TxtWidth", "Width*1.6".to_owned()),
        ("TxtHeight", "Height*0.6".to_owned()),
        ("TxtLocPinX", "0".to_owned()),
        ("TxtLocPinY", "TxtHeight*0.5".to_owned()),
    ] {
        member = member.cell(name, Cell::with_formula(&formula, None).with_unit("IN"));
    }
    member
}

/// Draws the day mark `facts` names.
pub(super) fn draw(facts: &'static Facts, _: &'static Extra, fig: &mut Figure) {
    let kind = facts.id.strip_prefix("calendar.").unwrap_or(facts.id);
    if kind == "moon-phases" {
        moon(fig);
    } else {
        let (paths, fill) = picture(kind);
        fig.pen.member(Member::new("Picture", paths).cell("FillForegnd", colour(fill)));
    }
    fig.text_member(label());
}

/// The disc and the dark of each phase: dark for new, the left half dark for the first quarter, the right half dark for the last quarter, none for full (M18).
fn moon(fig: &mut Figure) {
    let phase = |k: u8| format!("Sheet.{MASTER_SHAPE_ID}!User.MoonPhase<>{k}");
    let half = |x0: f64| {
        let path = Path::from(w(0.5), h(0.02)).line(w(0.5), h(0.98));
        round(path, (0.5, 0.02), (x0, 0.5))
    };
    fig.pen.member(Member::new("Disc", vec![ellipse((0.5, 0.5), 0.48, 0.48)]).cell("FillForegnd", colour(MOON)));
    fig.pen.member(Member::new("New", vec![ellipse((0.5, 0.5), 0.48, 0.48).hidden_when(phase(0))]).cell("FillForegnd", colour(NIGHT)));
    fig.pen.member(Member::new("First", vec![half(0.02).hidden_when(phase(1))]).cell("FillForegnd", colour(NIGHT)));
    fig.pen.member(Member::new("Last", vec![half(0.98).hidden_when(phase(2))]).cell("FillForegnd", colour(NIGHT)));
    // The full moon is the disc alone: no member is dark.
}
