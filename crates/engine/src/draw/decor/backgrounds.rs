//! The page background designs: the 24 of collection A, in the order of the two boards (twelve a board, read across and then down), and then the Sketch Paper, which no board shows.
//! Each is DiaCraft's own design, drawn here as shapes from the proportions its recipe states: a share of the page's width or height, or logical units on the 400 by 300 page. **Nothing is
//! traced from a picture.** `docs/design/decorative-sets/0.2.6/page-decoration-implementation.md` names, for each board design, the board and the place it was drawn from.

use std::f64::consts::{FRAC_PI_3, PI, TAU};

use diacraft_doc::splitmix64;

use super::kit::{
    ZERO, across, arc_curves, area, boxed, disc, down, edged, high, p, page, polygon, polyline, rectangle, solid, stroke, strokes, units, wide,
};
use super::shape::{Fill, Frame, Ink, Len, Line, Path, Piece, Seg, at, past};
use super::{Design, Ground};

use Ink::{Black, Fibre, Mist, Ochre, Paper, Rust, Teal};

/// The id of the Sketch Paper design: a warm off-white sheet with faint fibres and fine specks.
pub const SKETCH_PAPER: &str = "sketch-paper";

/// A design of the background family with a plain paper ground.
const fn plain(id: &'static str, name: &'static str, inks: &'static [Ink], draw: fn() -> Vec<Piece>) -> Design {
    Design { id, name, inks, ground: Ground::Paper, draw, title: None }
}

pub(super) static BACKGROUNDS: [Design; 25] = [
    plain("brackish-lintel", "Brackish Lintel", &[Paper, Teal, Rust, Mist, Ochre], brackish_lintel),
    plain("inkwell-bank", "Inkwell Bank", &[Paper, Teal, Black, Mist, Ochre], inkwell_bank),
    plain("shallow-sound", "Shallow Sound", &[Paper, Mist, Teal], shallow_sound),
    plain("opposite-shores", "Opposite Shores", &[Paper, Rust, Teal, Mist], opposite_shores),
    plain("mica-fold", "Mica Fold", &[Paper, Rust, Teal, Mist], mica_fold),
    plain("double-swell", "Double Swell", &[Paper, Teal, Mist], double_swell),
    plain("ripple-reach", "Ripple Reach", &[Paper, Teal, Mist], ripple_reach),
    plain("nested-quay", "Nested Quay", &[Paper, Teal, Mist], nested_quay),
    plain("sounding-grid", "Sounding Grid", &[Paper, Mist, Teal], sounding_grid),
    plain("reed-dots", "Reed Dots", &[Paper, Teal, Mist], reed_dots),
    // The gradient is the design: it runs from mist at the left to paper at the right.
    Design {
        id: "estuary-wash",
        name: "Estuary Wash",
        inks: &[Mist, Paper],
        ground: Ground::Linear { from: Mist, to: Paper },
        draw: nothing,
        title: None,
    },
    plain("basalt-steps", "Basalt Steps", &[Paper, Teal, Mist], basalt_steps),
    plain("tern-cut", "Tern Cut", &[Paper, Black, Rust, Mist], tern_cut),
    plain("slipway-rise", "Slipway Rise", &[Paper, Mist, Teal], slipway_rise),
    Design { id: "folio-seam", name: "Folio Seam", inks: &[Paper, Mist, Teal], ground: Ground::Mist, draw: folio_seam, title: None },
    plain("shoal-window", "Shoal Window", &[Paper, Mist], shoal_window),
    plain("spindle-rain", "Spindle Rain", &[Paper, Teal, Mist], spindle_rain),
    plain("reef-shelf", "Reef Shelf", &[Paper, Teal, Black, Mist], reef_shelf),
    plain("salt-ladder", "Salt Ladder", &[Paper, Teal, Mist], salt_ladder),
    // The gradient is the design: a soft mist glow from the upper right into paper.
    Design {
        id: "silt-halo",
        name: "Silt Halo",
        inks: &[Paper, Mist],
        ground: Ground::RadialTopRight { from: Mist, to: Paper },
        draw: nothing,
        title: None,
    },
    plain("jetty-teeth", "Jetty Teeth", &[Paper, Teal, Mist], jetty_teeth),
    plain("firth-fan", "Firth Fan", &[Paper, Mist, Teal], firth_fan),
    plain("pebble-slope", "Pebble Slope", &[Paper, Mist], pebble_slope),
    plain("tidal-fold", "Tidal Fold", &[Paper, Teal, Rust, Mist], tidal_fold),
    plain(SKETCH_PAPER, "Sketch Paper", &[Paper, Fibre], sketch_paper),
];

fn nothing() -> Vec<Piece> {
    Vec::new()
}

/// A teal top band 5 % of the height, and a rust rule 74 % of the width, 2 % of the height below it.
fn brackish_lintel() -> Vec<Piece> {
    vec![
        solid(boxed(ZERO, ZERO, wide(1.0), high(0.05)), Teal, rectangle()),
        stroke(boxed(ZERO, high(0.07), wide(0.74), units(2.0)), Rust, 2.0, across()),
    ]
}

/// A black and a teal strip at the left, each 6 % of the width, with 1 % of paper between.
fn inkwell_bank() -> Vec<Piece> {
    vec![
        solid(boxed(ZERO, ZERO, wide(0.06), high(1.0)), Black, rectangle()),
        solid(boxed(wide(0.07), ZERO, wide(0.06), high(1.0)), Teal, rectangle()),
    ]
}

/// Mist over the lower 18 % of the height with a 2-unit teal top edge.
fn shallow_sound() -> Vec<Piece> {
    vec![
        solid(boxed(ZERO, high(0.82), wide(1.0), high(0.18)), Mist, rectangle()),
        stroke(boxed(ZERO, high(0.82).minus(units(1.0)), wide(1.0), units(2.0)), Teal, 2.0, across()),
    ]
}

/// Right triangles at opposite corners, their legs 36 % of the width: teal at the top left, rust at the bottom right.
fn opposite_shores() -> Vec<Piece> {
    let leg = wide(0.36);
    vec![
        solid(boxed(ZERO, ZERO, leg, leg), Teal, polygon(&[p(0.0, 0.0), p(1.0, 0.0), p(0.0, 1.0)])),
        solid(boxed(wide(0.64), high(1.0).minus(leg), leg, leg), Rust, polygon(&[p(1.0, 1.0), p(0.0, 1.0), p(1.0, 0.0)])),
    ]
}

/// A rust diamond cut off at the top right and a 2-unit teal chevron set outside it.
fn mica_fold() -> Vec<Piece> {
    // The diamond: its corners as shares of the page, in a box from x 0.708 to 1 and y 0 to 0.415.
    let x = |share: f64| (share - 0.708) / 0.292;
    let y = |share: f64| share / 0.415;
    let diamond = polygon(&[p(x(0.81), 0.0), p(1.0, 0.0), p(1.0, y(0.36)), p(x(0.952), 1.0), p(0.0, y(0.12))]);
    // The chevron: from the top edge to its point and down to the right, in a box from x 0.667 to 0.93 and y 0 to 0.443.
    let chevron = polyline(&[p((0.76 - 0.667) / 0.263, 0.0), p(0.0, 0.119 / 0.443), p(1.0, 1.0)]);
    vec![
        solid(boxed(wide(0.708), ZERO, wide(0.292), high(0.415)), Rust, diamond),
        stroke(boxed(wide(0.667), ZERO, wide(0.263), high(0.443)), Teal, 2.0, chevron),
    ]
}

/// Two overlapping low waves under 28 % of the height: mist behind, teal in front.
fn double_swell() -> Vec<Piece> {
    let curve = |c1: (f64, f64), c2: (f64, f64), to: (f64, f64)| Seg::Curve { c1, c2, to };
    let wave = |start: f64, curves: Vec<Seg>| {
        let mut segments = vec![Seg::Move(at(0.0), at(start))];
        segments.extend(curves);
        segments.push(Seg::Line(at(1.0), at(1.0)));
        segments.push(Seg::Line(at(0.0), at(1.0)));
        segments.push(Seg::Line(at(0.0), at(start)));
        Path { segments, filled: true, stroked: false }
    };
    let mist = wave(
        0.821,
        vec![
            curve((0.2, 0.786), (0.3, 0.643), (0.4, 0.571)),
            curve((0.55, 0.429), (0.68, 0.071), (0.82, 0.071)),
            curve((0.9, 0.071), (0.95, 0.161), (1.0, 0.232)),
        ],
    );
    let teal = wave(
        0.589,
        vec![
            curve((0.06, 0.482), (0.14, 0.357), (0.22, 0.393)),
            curve((0.38, 0.464), (0.5, 0.786), (0.64, 0.804)),
            curve((0.74, 0.804), (0.8, 0.589), (0.9, 0.589)),
            curve((0.95, 0.589), (0.98, 0.607), (1.0, 0.614)),
        ],
    );
    let low = || boxed(ZERO, high(0.72), wide(1.0), high(0.28));
    vec![solid(low(), Mist, mist), solid(low(), Teal, teal)]
}

/// Three 2-unit teal quarter circles round the lower left corner, with radii 24 %, 35 % and 46 % of the logical width (96, 140 and 184 units).
fn ripple_reach() -> Vec<Piece> {
    [96.0, 140.0, 184.0]
        .into_iter()
        .map(|r| {
            let mut segments = vec![Seg::Move(at(0.0), at(0.0))];
            // The quarter circle from the top left of the box to its bottom right, round the bottom left corner.
            segments.extend(arc_curves((0.0, 1.0), (1.0, 1.0), -std::f64::consts::FRAC_PI_2, 0.0));
            let frame = boxed(ZERO, high(1.0).minus(units(r)), units(r), units(r));
            stroke(frame, Teal, 2.0, Path { segments, filled: false, stroked: true })
        })
        .collect()
}

/// Two teal rectangles of 1.5 units, 3 % and 6 % in from the edges.
fn nested_quay() -> Vec<Piece> {
    [0.03, 0.06]
        .into_iter()
        .map(|inset| {
            let size = 1.0 - 2.0 * inset;
            let frame = boxed(wide(inset), high(inset), wide(size), high(size));
            stroke(frame, Teal, 1.5, rectangle())
        })
        .collect()
}

/// A 1-unit teal grid of 7 % pitch over the foot of the page (five rows of 28 units), fading toward its top.
fn sounding_grid() -> Vec<Piece> {
    const PITCH: f64 = 28.0;
    const BANDS: [f64; 5] = [0.85, 0.65, 0.45, 0.25, 0.0];
    BANDS
        .iter()
        .enumerate()
        .map(|(n, transparency)| {
            // The top of the band, counted in rows up from the foot of the page.
            let rows_up = (BANDS.len() - n) as f64;
            let frame = boxed(ZERO, high(1.0).minus(units(PITCH * rows_up)), wide(1.0), units(PITCH));
            let mut lines: Vec<Vec<_>> = (1..=14).map(|i| vec![p(f64::from(i) * 0.07, 0.0), p(f64::from(i) * 0.07, 1.0)]).collect();
            lines.push(vec![p(0.0, 0.0), p(1.0, 0.0)]);
            if n + 1 == BANDS.len() {
                lines.push(vec![p(0.0, 1.0), p(1.0, 1.0)]);
            }
            let mut piece = stroke(frame, Teal, 1.0, strokes(&lines));
            piece.line = Some(Line { ink: Teal, width: 1.0, transparency: *transparency });
            piece
        })
        .collect()
}

/// Five columns of teal dots of 0.7 % radius, 6 % apart, in the left 28 % of the width: twelve dots a column.
fn reed_dots() -> Vec<Piece> {
    const RADIUS: f64 = 2.8;
    (0..5)
        .map(|column| {
            let centre = 0.02 + 0.06 * f64::from(column);
            let frame: Frame = boxed(wide(centre).minus(units(RADIUS)), ZERO, units(2.0 * RADIUS), high(1.0));
            let segments = (0..12).map(|row| Seg::Circle { x: at(0.5), y: at(f64::from(2 * row + 1) / 25.0), radius: 0.5 }).collect();
            Piece { frame, paths: vec![Path { segments, filled: true, stroked: false }], fill: Some(Fill::Solid(Teal)), line: None }
        })
        .collect()
}

/// Three adjacent teal steps, each 14 % wide, 12 %, 24 % and 36 % high, at the lower right.
fn basalt_steps() -> Vec<Piece> {
    [(0.58, 0.12), (0.72, 0.24), (0.86, 0.36)]
        .into_iter()
        .map(|(left, height)| solid(boxed(wide(left), high(1.0 - height), wide(0.14), high(height)), Teal, rectangle()))
        .collect()
}

/// Two shallow 3-unit ink chevrons at the top left, spanning 18 % of the width.
fn tern_cut() -> Vec<Piece> {
    [20.0, 38.0]
        .into_iter()
        .map(|top| {
            let frame = boxed(wide(0.045), units(top), wide(0.18), units(18.0));
            stroke(frame, Black, 3.0, polyline(&[p(0.0, 0.0), p(0.5, 1.0), p(1.0, 0.0)]))
        })
        .collect()
}

/// A mist slope rising from the lower left to 34 % of the height at the right, with a 2-unit teal edge.
fn slipway_rise() -> Vec<Piece> {
    let frame = boxed(ZERO, high(0.66), wide(1.0), high(0.34));
    let slope = area(&[p(0.0, 1.0), p(1.0, 0.0), p(1.0, 1.0)]);
    vec![edged(frame, Mist, Teal, 2.0, slope, polyline(&[p(0.0, 1.0), p(1.0, 0.0)]))]
}

/// A paper panel on mist, and a straight 2-unit teal seam 10 % in from the left.
fn folio_seam() -> Vec<Piece> {
    let height: Len = high(1.0).minus(units(40.0));
    vec![
        solid(boxed(units(22.0), units(20.0), wide(1.0).minus(units(44.0)), height), Paper, rectangle()),
        stroke(boxed(wide(0.1).minus(units(1.0)), units(20.0), units(2.0), height), Teal, 2.0, down()),
    ]
}

/// A mist ring, outer radius 32 % and 5 % wide (128 and 108 units), cut off by the top and the right edge.
fn shoal_window() -> Vec<Piece> {
    // The ring about its centre, in units of the outer radius: the page's edges are 0.5 to the right of it and 0.29 above it.
    const RIGHT: f64 = 0.5;
    const TOP: f64 = -0.29;
    const INNER: f64 = 108.0 / 128.0;
    // The box of what is left, from -1 to `RIGHT` across and `TOP` to 1 down, as shares of it.
    let centre = (1.0 / (1.0 + RIGHT), -TOP / (1.0 - TOP));
    let radius = |r: f64| (r / (1.0 + RIGHT), r / (1.0 - TOP));
    let place = |x: f64, y: f64| (centre.0 + x / (1.0 + RIGHT), centre.1 + y / (1.0 - TOP));
    // Angles clockwise from the right (y runs down). The outer circle leaves the right edge at 60 degrees and the top edge past 180.
    let outer_from = FRAC_PI_3;
    let outer_to = PI + (-TOP).asin();
    let inner_from = PI + (-TOP / INNER).asin();
    let inner_to = (RIGHT / INNER).acos();
    let start = place(outer_from.cos(), outer_from.sin());
    let mut segments = vec![Seg::Move(at(start.0), at(start.1))];
    segments.extend(arc_curves(centre, radius(1.0), outer_from, outer_to));
    let inner_start = place(INNER * inner_from.cos(), INNER * inner_from.sin());
    segments.push(Seg::Line(at(inner_start.0), at(inner_start.1)));
    segments.extend(arc_curves(centre, radius(INNER), inner_from, inner_to));
    segments.push(Seg::Line(at(start.0), at(start.1)));
    // The box is 1.5 and 1.29 radii of 128 units.
    let frame = boxed(wide(1.0).minus(units(192.0)), ZERO, units(192.0), units(165.12));
    vec![solid(frame, Mist, Path { segments, filled: true, stroked: false })]
}

/// Four groups of three 1.5-unit teal diagonals near the top edge.
fn spindle_rain() -> Vec<Piece> {
    (0..4)
        .map(|group| {
            let left = (19.0 + 100.0 * f64::from(group)) / 400.0;
            // A group is 73 units wide: three lines 12 apart, each 49 across.
            let lines: Vec<Vec<_>> = (0..3)
                .map(|n| {
                    let x = 12.0 * f64::from(n);
                    vec![p(x / 73.0, 1.0), p((x + 49.0) / 73.0, 0.0)]
                })
                .collect();
            stroke(boxed(wide(left), units(7.0), wide(73.0 / 400.0), units(45.0)), Teal, 1.5, strokes(&lines))
        })
        .collect()
}

/// A teal block 32 % wide and 8 % high at the top left and a thin ink rule running on to the right.
fn reef_shelf() -> Vec<Piece> {
    vec![
        solid(boxed(ZERO, ZERO, wide(0.32), high(0.08)), Teal, rectangle()),
        stroke(boxed(wide(0.32), high(0.055).minus(units(0.5)), wide(0.68), units(1.0)), Black, 1.0, across()),
    ]
}

/// Five 2-unit teal ticks down the left edge, 11 % apart, growing longer.
fn salt_ladder() -> Vec<Piece> {
    [0.095, 0.165, 0.24, 0.31, 0.39]
        .into_iter()
        .enumerate()
        .map(|(n, end)| {
            let down_by = 0.15 + 0.11 * n as f64;
            let frame = boxed(wide(0.015), high(down_by).minus(units(1.0)), wide(end - 0.015), units(2.0));
            stroke(frame, Teal, 2.0, across())
        })
        .collect()
}

/// Six narrow teal rectangles hanging from the top at the right, each smaller than the one before.
fn jetty_teeth() -> Vec<Piece> {
    // The width and the height of each tooth, as shares of the page; 0.014 of the width stands between two.
    let teeth = [(0.075, 0.22), (0.062, 0.18), (0.052, 0.145), (0.044, 0.112), (0.036, 0.082), (0.028, 0.055)];
    let mut left = 0.623;
    teeth
        .into_iter()
        .map(|(width, height)| {
            let piece = solid(boxed(wide(left), ZERO, wide(width), high(height)), Teal, rectangle());
            left += width + 0.014;
            piece
        })
        .collect()
}

/// Three rays from the lower right corner: mist, teal and paper.
fn firth_fan() -> Vec<Piece> {
    vec![
        solid(page(), Mist, polygon(&[p(0.0, 0.0), p(0.428, 0.0), p(1.0, 1.0), p(0.0, 0.224)])),
        solid(boxed(ZERO, high(0.224), wide(1.0), high(0.776)), Teal, polygon(&[p(0.0, 0.0), p(1.0, 1.0), p(0.0, (0.639 - 0.224) / 0.776)])),
        solid(boxed(ZERO, high(0.639), wide(1.0), high(0.361)), Paper, polygon(&[p(0.0, 0.0), p(1.0, 1.0), p(0.0, (0.87 - 0.639) / 0.361)])),
    ]
}

/// Five mist discs drifting up from the lower left, their radii 1 % to 5 % of the width (4 to 20 units).
fn pebble_slope() -> Vec<Piece> {
    [(0.028, 0.96), (0.088, 0.9), (0.159, 0.84), (0.247, 0.77), (0.348, 0.68)]
        .into_iter()
        .enumerate()
        .map(|(n, (x, y))| disc((wide(x), high(y)), 4.0 * (n + 1) as f64, Mist))
        .collect()
}

/// Two angled ribbons cut off at the upper right: teal, with rust over it.
fn tidal_fold() -> Vec<Piece> {
    // The teal's upper edge runs under the rust ribbon, so that no paper shows between the two.
    let teal = polygon(&[p(0.0, 0.0), p((0.72 - 0.391) / 0.609, 0.0), p(1.0, 0.27 / 0.517), p(1.0, 1.0)]);
    let rust = polygon(&[p(0.0, 0.0), p((0.79 - 0.68) / 0.32, 0.0), p(1.0, 0.132 / 0.301), p(1.0, 1.0)]);
    vec![solid(boxed(wide(0.391), ZERO, wide(0.609), high(0.517)), Teal, teal), solid(boxed(wide(0.68), ZERO, wide(0.32), high(0.301)), Rust, rust)]
}

/// The fibres and the specks of the paper, and the number that seeds their places, so that every page and every save draws the same paper.
const FIBRES: u32 = 140;
const SPECKS: u32 = 160;
const PAPER_SEED: u64 = 0x5045_4e43;

/// A share from 0 to 1 of the quantity `channel` of the mark `index`: `splitmix64` of the design's seed, the mark and the channel.
fn scatter(index: u32, channel: u8) -> f64 {
    let key = (PAPER_SEED << 32) | (u64::from(index) << 8) | u64::from(channel);
    // The top 53 bits: every one is a double that is exact, and the quotient stands in 0 to 1.
    (splitmix64(key) >> 11) as f64 / (1_u64 << 53) as f64
}

/// `value` to `places` decimal places: the file's numbers stay short, and a difference in the last bit of a sine on another machine changes no cell.
fn rounded_to(value: f64, places: i32) -> f64 {
    let scale = 10_f64.powi(places);
    (value * scale).round() / scale
}

/// The share of the page that keeps a mark of the paper at least `margin` of the page's side from its edges.
fn within(share: f64, margin: f64) -> f64 {
    rounded_to(margin + (1.0 - 2.0 * margin) * share, 4)
}

/// The paper's fibres and specks, one shape each; the ground under them is the design's own.
fn sketch_paper() -> Vec<Piece> {
    vec![paper_fibres(), paper_specks()]
}

/// 140 short curves at every angle, each from a point to a point 3 to 9 units away with a bow of up to a fifth of its length, in one `Geometry` section.
fn paper_fibres() -> Piece {
    let segments = (0..FIBRES)
        .flat_map(|n| {
            // The ends of a fibre are at most 4.5 units from its centre, which is 0.015 of a side at most (a unit is a 300th of the height at most): a margin of 0.02 holds them on the page.
            let (x, y) = (within(scatter(n, 0), 0.02), within(scatter(n, 1), 0.02));
            let length = 3.0 + 6.0 * scatter(n, 2);
            let angle = TAU * scatter(n, 3);
            let bow = rounded_to((2.0 * scatter(n, 4) - 1.0) * length / 5.0, 3);
            let (dx, dy) = (rounded_to(angle.cos() * length / 2.0, 3), rounded_to(angle.sin() * length / 2.0, 3));
            [Seg::Move(past(x, -dx), past(y, -dy)), Seg::Bow { to: (past(x, dx), past(y, dy)), bow }]
        })
        .collect();
    let path = Path { segments, filled: false, stroked: true };
    Piece { frame: page(), paths: vec![path], fill: None, line: Some(Line { ink: Fibre, width: 0.35, transparency: 0.4 }) }
}

/// 160 dots of a radius of 0.25 to 0.6 units. Each is the one row of its own `Geometry` section, as an `Ellipse` row must be.
fn paper_specks() -> Piece {
    let paths = (0..SPECKS)
        .map(|n| {
            let mark = FIBRES + n;
            let (x, y) = (within(scatter(mark, 0), 0.005), within(scatter(mark, 1), 0.005));
            let radius = rounded_to(0.25 + 0.35 * scatter(mark, 2), 3);
            Path { segments: vec![Seg::Speck { x: at(x), y: at(y), radius }], filled: true, stroked: false }
        })
        .collect();
    Piece { frame: page(), paths, fill: Some(Fill::Tinted { ink: Fibre, transparency: 0.25 }), line: None }
}
