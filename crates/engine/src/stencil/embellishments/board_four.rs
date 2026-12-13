//! The eleven labelled cells of embellishments-04.0 Its last grid cell is empty.

use super::Ink::{Black, Paper, Rust, Teal};
use super::{Flag, Frame, OwnedPath, Recipe, WHOLE, filled, four, member, painted, path, recipe, stroked};
use crate::stencil::maths::SameMaths;

pub(super) const RILL_MEANDER: Recipe = {
    const F: Frame = Frame::new(78.0, 11.0);
    recipe(
        31,
        "embellishments.rill-meander",
        (F, F.divider()),
        &four(F, (0.0, 0.0), (30.0, 0.0), (39.0, 11.0), (78.0, 0.0)),
        "ornament embellishment decoration divider square pulse meander dash",
        &[
            member("Pulses", WHOLE, || {
                let mut vertices = vec![(9.0, 0.0)];
                for x in [15.0, 33.0, 51.0] {
                    vertices.extend([(x, 0.0), (x, 11.0), (x + 12.0, 11.0), (x + 12.0, 0.0)]);
                }
                vertices.push((69.0, 0.0));
                vec![F.stroke(&vertices)]
            }),
            member("Dashes", WHOLE, || vec![F.stroke(&[(0.0, 0.0), (8.0, 0.0)]), F.stroke(&[(70.0, 0.0), (78.0, 0.0)])]),
        ],
        &[stroked(Teal, 4.0), stroked(Black, 1.5)],
    )
};

// The recipe measures its lens along the stalk. In the upward-y drawing frame the board's slope is positive.
fn along_pod(along: f64, across: f64) -> (f64, f64) {
    let (sin, cos) = 42_f64.to_radians().same_sin_cos();
    (along * cos - across * sin, along * sin + across * cos)
}

pub(super) const MARSH_POD: Recipe = {
    const F: Frame = Frame::new(35.6709516, 32.1182691);
    recipe(
        32,
        "embellishments.marsh-pod",
        (F, F.compact()),
        &four(F, (4.458869, 4.014784), (0.0, 0.0), (15.380996, 23.268540), (35.6709516, 32.1182691)),
        "ornament embellishment decoration lens seed pod stalk",
        &[
            member("Pod and stalk", WHOLE, || {
                let (tip, end) = (along_pod(6.0, 0.0), along_pod(48.0, 0.0));
                // For a cubic with equal shoulder heights the midpoint is three quarters of that height.
                let edge = path(
                    true,
                    Flag::Off,
                    vec![
                        F.start(tip),
                        F.cubic(along_pod(20.0, 28.0 / 3.0), along_pod(34.0, 28.0 / 3.0), end),
                        F.cubic(along_pod(34.0, -28.0 / 3.0), along_pod(20.0, -28.0 / 3.0), tip),
                    ],
                );
                vec![edge, F.stroke(&[(0.0, 0.0), tip])]
            }),
            member("Seeds", WHOLE, || [17.0, 27.0, 37.0].into_iter().map(|x| F.disk(along_pod(x, 0.0), 3.0)).collect()),
        ],
        &[painted(Paper, Black, 1.5), filled(Rust)],
    )
};

pub(super) const INK_COMB: Recipe = {
    const F: Frame = Frame::new(64.0, 19.0);
    recipe(
        33,
        "embellishments.ink-comb",
        (F, F.divider()),
        &four(F, (0.0, 17.5), (32.0, 0.0), (32.0, 19.0), (64.0, 17.5)),
        "ornament embellishment decoration divider comb rail teeth",
        &[
            member("Teeth", WHOLE, || {
                [6.0, 9.0, 12.0, 16.0, 12.0, 9.0, 6.0].into_iter().enumerate().map(|(i, h)| F.rect(6.5 + 8.0 * i as f64, 16.0 - h, 3.0, h)).collect()
            }),
            member("Rail", WHOLE, || vec![F.rect(0.0, 16.0, 64.0, 3.0)]),
        ],
        &[filled(Teal), filled(Black)],
    )
};

pub(super) const DUNE_KEYSTONE: Recipe = {
    const F: Frame = Frame::new(42.0, 22.0);
    recipe(
        34,
        "embellishments.dune-keystone",
        (F, F.compact()),
        &four(F, (0.0, 0.0), (21.0, 2.0), (21.0, 22.0), (42.0, 0.0)),
        "ornament embellishment decoration blocks arch keystone",
        &[
            member("Sides", WHOLE, || {
                vec![
                    F.solid(&[(0.0, 0.0), (5.0, 11.0), (13.05, 16.0), (15.5, 2.0)]),
                    F.solid(&[(26.5, 2.0), (28.95, 16.0), (37.0, 11.0), (42.0, 0.0)]),
                ]
            }),
            member("Gutters", WHOLE, || {
                vec![
                    F.solid(&[(13.05, 16.0), (15.05, 16.0), (17.5, 2.0), (15.5, 2.0)]),
                    F.solid(&[(26.95, 16.0), (28.95, 16.0), (26.5, 2.0), (24.5, 2.0)]),
                ]
            }),
            member("Keystone", WHOLE, || vec![F.solid(&[(14.0, 22.0), (28.0, 22.0), (24.5, 2.0), (17.5, 2.0)])]),
        ],
        &[filled(Teal), filled(Paper), filled(Rust)],
    )
};

pub(super) const VELLUM_TURN: Recipe = {
    const F: Frame = Frame::new(34.0, 34.0);
    recipe(
        35,
        "embellishments.vellum-turn",
        (F, F.compact()),
        &four(F, (0.0, 17.0), (17.0, 0.0), (17.0, 34.0), (34.0, 17.0)),
        "ornament embellishment decoration square fold corner page",
        &[
            member("Outline", WHOLE, || {
                vec![F.stroke(&[(0.0, 0.0), (0.0, 34.0), (34.0, 34.0), (34.0, 0.0), (0.0, 0.0)]), F.stroke(&[(8.0, 34.0), (34.0, 8.0)])]
            }),
            member("Fold", WHOLE, || {
                vec![
                    F.solid(&[(21.0, 31.0), (31.0, 31.0), (31.0, 21.0)]),
                    F.stroke(&[(13.0, 31.0), (31.0, 13.0)]),
                    F.stroke(&[(17.0, 31.0), (31.0, 17.0)]),
                ]
            }),
        ],
        &[stroked(Black, 1.5), painted(Rust, Teal, 1.5)],
    )
};

// A quadrant of a radius-15 circle. The signed steps turn the quadrant into the chosen tile.
fn quadrant(f: Frame, x: f64, y: f64, dx: f64, dy: f64) -> OwnedPath {
    let diagonal = std::f64::consts::FRAC_1_SQRT_2;
    path(
        true,
        Flag::On,
        vec![f.start((x, y)), f.line((x + dx, y)), f.arc((x + dx * diagonal, y + dy * diagonal), (x, y + dy), (15.0, 15.0)), f.line((x, y))],
    )
}

pub(super) const LICHEN_MOSAIC: Recipe = {
    const F: Frame = Frame::new(32.0, 32.0);
    recipe(
        36,
        "embellishments.lichen-mosaic",
        (F, F.compact()),
        &four(F, (0.0, 7.5), (7.5, 0.0), (7.5, 32.0), (32.0, 7.5)),
        "ornament embellishment decoration tile mosaic quadrant quarter circle",
        &[
            member("Tiles", WHOLE, || {
                vec![F.rect(0.0, 0.0, 15.0, 15.0), F.rect(17.0, 0.0, 15.0, 15.0), F.rect(0.0, 17.0, 15.0, 15.0), F.rect(17.0, 17.0, 15.0, 15.0)]
            }),
            member("Teal quadrants", WHOLE, || vec![quadrant(F, 0.0, 32.0, 15.0, -15.0), quadrant(F, 32.0, 0.0, -15.0, 15.0)]),
            member("Rust quadrants", WHOLE, || vec![quadrant(F, 32.0, 17.0, -15.0, 15.0), quadrant(F, 0.0, 0.0, 15.0, 15.0)]),
        ],
        &[filled(Paper), filled(Teal), filled(Rust)],
    )
};

/// A 2-unit vertical stripe, following the actual ellipse at both ends.
fn buoy_stripe(f: Frame, x: f64) -> OwnedPath {
    let dy = |x: f64| 7.5 * (1.0 - ((x - 16.0) / 16.0).powi(2)).sqrt();
    let a = x - 1.0;
    let b = x + 1.0;
    let lower = (a, 7.5 - dy(a));
    path(
        true,
        Flag::On,
        vec![
            f.start(lower),
            f.arc((x, 7.5 - dy(x)), (b, 7.5 - dy(b)), (16.0, 7.5)),
            f.line((b, 7.5 + dy(b))),
            f.arc((x, 7.5 + dy(x)), (a, 7.5 + dy(a)), (16.0, 7.5)),
            f.line(lower),
        ],
    )
}

pub(super) const SHOAL_BUOY: Recipe = {
    const F: Frame = Frame::new(32.0, 25.0);
    recipe(
        37,
        "embellishments.shoal-buoy",
        (F, F.compact()),
        &four(F, (0.0, 7.5), (16.0, 0.0), (16.0, 25.0), (32.0, 7.5)),
        "ornament embellishment decoration oval buoy mast stripes",
        &[
            member("Float", WHOLE, || {
                vec![path(
                    true,
                    Flag::On,
                    vec![F.start((0.0, 7.5)), F.arc((16.0, 15.0), (32.0, 7.5), (16.0, 7.5)), F.arc((16.0, 0.0), (0.0, 7.5), (16.0, 7.5))],
                )]
            }),
            member("Stripes", WHOLE, || vec![buoy_stripe(F, 10.0), buoy_stripe(F, 22.0)]),
            member("Mast and light", WHOLE, || vec![F.stroke(&[(16.0, 15.0), (16.0, 20.0)]), F.disk((16.0, 22.5), 2.5)]),
        ],
        &[filled(Teal), filled(Paper), painted(Rust, Black, 1.5)],
    )
};

pub(super) const CAIRN_APERTURE: Recipe = {
    const F: Frame = Frame::new(38.0, 34.944864);
    recipe(
        38,
        "embellishments.cairn-aperture",
        (F, F.compact()),
        &four(F, (0.0, 5.5), (34.5, 0.0), (17.0, 34.944864), (38.0, 3.5)),
        "ornament embellishment decoration triangle square opening aperture",
        &[member("Triangle and square", WHOLE, || {
            vec![F.stroke(&[(29.0, 5.5), (0.0, 5.5), (17.0, 34.944864), (31.5, 9.830127)]), F.rect(31.0, 0.0, 7.0, 7.0)]
        })],
        &[painted(Teal, Black, 3.0)],
    )
};

// The rays share the heel at their base and narrow to a point at a distance of nine units.
fn track(f: Frame, x: f64, y: f64) -> OwnedPath {
    let height = 9.0 * 30_f64.to_radians().same_cos();
    // One contour joins all three toes at the heel. Overlapping triangles cut holes under an even-odd fill.
    f.solid(&[(x - 1.0, y), (x - 4.5, y + height), (x - 0.65, y + 2.0), (x, y + 9.0), (x + 0.65, y + 2.0), (x + 4.5, y + height), (x + 1.0, y)])
}

pub(super) const WREN_TRACKS: Recipe = {
    const F: Frame = Frame::new(23.0, 27.0);
    recipe(
        39,
        "embellishments.wren-tracks",
        (F, F.compact()),
        &four(F, (0.0, 11.794229), (4.5, 0.0), (18.5, 27.0), (23.0, 25.794229)),
        "ornament embellishment decoration bird footprint track",
        &[member("Tracks", WHOLE, || {
            vec![track(F, 4.5, 4.0), track(F, 18.5, 18.0), F.stroke(&[(4.5, 0.0), (4.5, 4.0)]), F.stroke(&[(18.5, 14.0), (18.5, 18.0)])]
        })],
        &[painted(Teal, Black, 2.0)],
    )
};

pub(super) const HARBOR_SPOOL: Recipe = {
    const F: Frame = Frame::new(74.0, 27.0);
    recipe(
        40,
        "embellishments.harbor-spool",
        (F, F.divider()),
        &four(F, (0.0, 13.5), (0.0, 0.0), (74.0, 27.0), (74.0, 13.5)),
        "ornament embellishment decoration divider spool winding thread",
        &[
            member("Endcaps", WHOLE, || {
                vec![F.solid(&[(0.0, 0.0), (18.0, 5.0), (18.0, 22.0), (0.0, 27.0)]), F.solid(&[(56.0, 5.0), (74.0, 0.0), (74.0, 27.0), (56.0, 22.0)])]
            }),
            member("Windings", WHOLE, || {
                let mut segs = Vec::new();
                for x in [21.0, 25.0, 29.0, 33.0, 37.0, 41.0, 45.0, 49.0, 53.0] {
                    segs.extend(F.run(&[(x, 3.5), (x, 23.5)]));
                }
                vec![path(false, Flag::Off, segs)]
            }),
        ],
        &[filled(Rust), stroked(Teal, 2.0)],
    )
};

pub(super) const FROST_PANES: Recipe = {
    const F: Frame = Frame::new(31.0, 25.0);
    recipe(
        41,
        "embellishments.frost-panes",
        (F, F.compact()),
        &four(F, (0.0, 7.5), (15.5, 0.0), (15.5, 25.0), (31.0, 9.5)),
        "ornament embellishment decoration window panes frames triangle",
        &[member("Panes", WHOLE, || {
            let mut paths: Vec<_> = [(0.0, 15.0), (11.0, 25.0), (22.0, 19.0)]
                .into_iter()
                .map(|(x, h)| F.stroke(&[(x, 0.0), (x, h), (x + 9.0, h), (x + 9.0, 0.0), (x, 0.0)]))
                .collect();
            paths.extend([
                F.solid(&[(1.0, 14.0), (5.0, 14.0), (1.0, 10.0)]),
                F.solid(&[(19.0, 1.0), (15.0, 1.0), (19.0, 5.0)]),
                F.solid(&[(30.0, 18.0), (26.0, 18.0), (30.0, 14.0)]),
            ]);
            paths
        })],
        &[painted(Teal, Black, 1.5)],
    )
};
