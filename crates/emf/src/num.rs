//! Small number rules the whole writer shares: rounding, colours, sizes. Integer and one-float functions, each a candidate for a Kani proof.

use diacraft_color::Rgba;

use crate::limits::{MAX_LOW_TWIPS_PER_UNIT, MAX_TEXT_HEIGHT, TWIPS_PER_PIXEL};

/// `v` rounded half away from zero to a whole number, or `None` when it is not finite or lies past `limit` either way. Never wraps.
pub(crate) fn round_within(v: f64, limit: f64) -> Option<i32> {
    if !v.is_finite() {
        return None;
    }
    // `f64::round` rounds half away from zero, as every rounding of the spec does.
    let r = v.round();
    if r.abs() > limit || r.abs() > f64::from(i32::MAX) {
        return None;
    }
    Some(r as i32)
}

/// A `ColorRef` (MS-WMF §2.2.2.8): the bytes red, green, blue and 0, as a little-endian `u32`.
pub(crate) fn color_ref(c: Rgba) -> u32 {
    u32::from(c.r) | (u32::from(c.g) << 8) | (u32::from(c.b) << 16)
}

/// One channel of a colour of alpha `a` laid over an opaque channel `under` (source over destination): (a × c + (255 − a) × under) / 255,
/// rounded to the nearest whole number. A sum over 255 never ends in a half, so no rounding rule is needed for ties.
pub(crate) fn over_channel(c: u8, a: u8, under: u8) -> u8 {
    let (c, a, d) = (u32::from(c), u32::from(a), u32::from(under));
    // At most 255 × 255, so nothing wraps; the result is at most 255.
    let sum = a * c + (255 - a) * d;
    u8::try_from((2 * sum + 255) / 510).unwrap_or(u8::MAX)
}

/// `c` laid over the opaque colour `under`: an opaque colour, each channel by [`over_channel`] (as amends it).
pub(crate) fn over(c: Rgba, under: Rgba) -> Rgba {
    Rgba { r: over_channel(c.r, c.a, under.r), g: over_channel(c.g, c.a, under.g), b: over_channel(c.b, c.a, under.b), a: 255 }
}

/// `n` bytes rounded up to a whole number of 4-byte words, or `None` past `u32`.
pub(crate) fn padded(n: usize) -> Option<usize> {
    let p = n.checked_add(3)? & !3usize;
    u32::try_from(p).ok()?;
    Some(p)
}

/// The frame's edge in hundredths of a millimetre for `pixels` at 96 to the inch: round(pixels × 2540 / 96), half away from zero.
pub(crate) fn frame_edge(pixels: u32) -> i32 {
    let hundredths = (u64::from(pixels) * 2540 + 48) / 96;
    i32::try_from(hundredths).unwrap_or(i32::MAX)
}

/// The count of each of `n` stretches of a run of `total` points cut into records of at most `max`: how many records, and the points of the
/// last. `max` is never 0 (the callers pass [`crate::limits::MAX_LINE_POINTS`] or [`crate::limits::MAX_CURVE_POINTS`]).
#[cfg(test)]
pub(crate) fn split(total: usize, max: usize) -> Vec<usize> {
    let mut out = Vec::new();
    let mut left = total;
    while left > 0 && max > 0 {
        let n = left.min(max);
        out.push(n);
        left -= n;
    }
    out
}

/// The slot of the next object of a kind whose slots are `first` and `first + 1`: the other of the one in use, else `first`.
pub(crate) fn next_slot(first: u32, current: Option<u32>) -> u32 {
    match current {
        Some(s) if s == first => first.saturating_add(1),
        _ => first,
    }
}

/// The units of a run of text whose em is `em` whole twips: the twips to a unit, `d`, and the height of the run's font in those
/// units, `h`.
///
/// Up to [`MAX_TEXT_HEIGHT`] twips (12 pt) `d` is 1 and `h` is `em`, and so it is past [`MAX_LOW_TWIPS_PER_UNIT`] times that (1,200 pt), whose
/// text is written as before the owner's ruling. Between, `d` is the smallest whole number from `low`, `em` over 240 rounded up, to 2 × `low` + 2
/// that divides `em`, so that `h` × `d` is `em` and the size is exact, or `low` when none does. `h` is `em` / `d` rounded half away from zero and
/// is never above 240.
pub(crate) fn text_units(em: i32) -> (i32, i32) {
    if em <= MAX_TEXT_HEIGHT || em > MAX_TEXT_HEIGHT * MAX_LOW_TWIPS_PER_UNIT {
        return (1, em);
    }
    let low = (em - 1) / MAX_TEXT_HEIGHT + 1;
    // `em` is past 240, so `low` is at least 2 and no divisor is 0.
    let d = (low..=2 * low + 2).find(|d| em % d == 0).unwrap_or(low);
    // Halves up, and `em` and `d` are positive; `em` is at most 24,000, so nothing wraps.
    (d, (2 * em + d) / (2 * d))
}

/// The cell of one text record, in what the record and its font hold: the record's `Bounds` is [`TextCell::bounds`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TextCell {
    /// The reference point, in the run's units.
    pub(crate) at: [i32; 2],
    /// The sum of the piece's advances, in the run's units: the cell's length along the baseline.
    pub(crate) length: i64,
    /// The twips to a unit of the run, `d`: 1 up to 12 pt.
    pub(crate) unit: i32,
    /// The font's height in the run's units, either sign: its size is the em.
    pub(crate) height: i32,
    /// The baseline's angle, the font's `Escapement`: tenths of a degree, counterclockwise as seen.
    pub(crate) escapement: i32,
    /// The face's ascent above the baseline and descent below it, as shares of the em (`Face::ascent_share`, `Face::descent_share`).
    pub(crate) ascent: f64,
    pub(crate) descent: f64,
}

impl TextCell {
    /// The box of the cell in device pixels, 15 twips each: the four corners P + s b + t v, P the reference point in twips, s
    /// from 0 to the length and t from the ascent to minus the descent (both times the em in twips), b along the baseline and v towards the
    /// letters' tops, y down. Left and top are the floor of the corners' least x and y, right and bottom the ceiling of their greatest; a
    /// corner within 10⁻⁹ of a whole pixel counts as on it. Not clamped to the picture. A share that is not a finite number counts as 0, and
    /// an edge past `i32` stops at it.
    pub(crate) fn bounds(self) -> [i32; 4] {
        let d = f64::from(self.unit);
        let em = f64::from(self.height.unsigned_abs()) * d;
        let share = |s: f64| if s.is_finite() { s } else { 0.0 };
        let (up, down) = (share(self.ascent) * em, share(self.descent) * em);
        let along = self.length as f64 * d;
        let at = [f64::from(self.at[0]) * d, f64::from(self.at[1]) * d];
        let (sin, cos) = (f64::from(self.escapement) * std::f64::consts::PI / 1800.0).sin_cos();
        let px = f64::from(TWIPS_PER_PIXEL);
        let (mut x0, mut y0, mut x1, mut y1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
        for s in [0.0, along] {
            for t in [up, -down] {
                // Along the baseline b = (cos, -sin), towards the tops v = (-sin, -cos).
                let (x, y) = ((at[0] + s * cos - t * sin) / px, (at[1] - s * sin - t * cos) / px);
                (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
            }
        }
        [pixel_edge(x0, f64::floor), pixel_edge(y0, f64::floor), pixel_edge(x1, f64::ceil), pixel_edge(y1, f64::ceil)]
    }
}

/// `v` pixels taken to a whole pixel by `to` (the floor or the ceiling), `v` counting as whole within 10⁻⁹ of a whole number, and within
/// `i32`; 0 for a value that is not a number.
fn pixel_edge(v: f64, to: fn(f64) -> f64) -> i32 {
    let near = v.round();
    let v = if (v - near).abs() <= 1.0e-9 { near } else { v };
    let e = to(v);
    if e.is_nan() {
        return 0;
    }
    // `as` saturates at the ends of `i32`, and the clamp says so.
    e.clamp(f64::from(i32::MIN), f64::from(i32::MAX)) as i32
}

/// The advances of text from places along the baseline: `places` are the rounded places of each glyph from the first, `end` the
/// rounded end of the last. The advance of each is the next one's place less its own, and of the last the end less its place: rounding the
/// places, not the steps, keeps the error from adding up.
pub(crate) fn advances(places: &[i32], end: i32) -> Vec<i32> {
    let mut out = Vec::with_capacity(places.len());
    for (i, at) in places.iter().enumerate() {
        let next = places.get(i + 1).copied().unwrap_or(end);
        out.push(next.saturating_sub(*at));
    }
    out
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    #[test]
    fn rounding_is_half_away_from_zero_and_refuses_what_is_out_of_range() {
        assert_eq!(round_within(2.5, 1.0e9), Some(3));
        assert_eq!(round_within(-2.5, 1.0e9), Some(-3));
        assert_eq!(round_within(2.4999, 1.0e9), Some(2));
        assert_eq!(round_within(1.0e9, 1.0e9), Some(1_000_000_000));
        assert_eq!(round_within(1.0e9 + 1.0, 1.0e9), None);
        assert_eq!(round_within(f64::NAN, 1.0e9), None);
        assert_eq!(round_within(f64::INFINITY, 1.0e9), None);
    }

    #[test]
    fn a_colour_ref_is_red_green_blue_and_zero() {
        assert_eq!(color_ref(Rgba { r: 255, g: 0, b: 0, a: 128 }), 0x0000_00FF);
        assert_eq!(color_ref(Rgba { r: 0, g: 0, b: 255, a: 255 }), 0x00FF_0000);
        assert_eq!(color_ref(Rgba { r: 1, g: 2, b: 3, a: 4 }), 0x0003_0201);
    }

    #[test]
    fn a_colour_over_another_mixes_each_channel_and_rounds_to_the_nearest() {
        assert_eq!(over_channel(0, 128, 255), 127);
        assert_eq!(over_channel(128, 128, 255), 191);
        assert_eq!(over_channel(200, 0, 17), 17, "alpha 0 leaves what is under");
        assert_eq!(over_channel(200, 255, 17), 200, "alpha 255 covers it");
        // Every channel, alpha and colour under: the result lies between the two, within a half of the exact mix.
        for a in [1u8, 64, 127, 128, 200, 254] {
            for c in [0u8, 1, 100, 254, 255] {
                for d in [0u8, 3, 128, 255] {
                    let v = over_channel(c, a, d);
                    let exact = (f64::from(a) * f64::from(c) + f64::from(255 - a) * f64::from(d)) / 255.0;
                    assert!((f64::from(v) - exact).abs() <= 0.5, "{c} at {a} over {d}: {v}, exactly {exact}");
                    assert!(v >= c.min(d) && v <= c.max(d));
                }
            }
        }
        let c = over(Rgba { r: 0, g: 128, b: 0, a: 128 }, Rgba::WHITE);
        assert_eq!(c, Rgba { r: 127, g: 191, b: 127, a: 255 });
    }

    #[test]
    fn records_pad_to_words_and_frames_round() {
        assert_eq!(padded(0), Some(0));
        assert_eq!(padded(1), Some(4));
        assert_eq!(padded(8), Some(8));
        assert_eq!(padded(usize::MAX), None);
        assert_eq!(frame_edge(192), 5080);
        assert_eq!(frame_edge(96), 2540);
        assert_eq!(frame_edge(1), 26);
        assert_eq!(frame_edge(u32::MAX), i32::MAX);
    }

    #[test]
    fn runs_split_at_the_record_caps() {
        assert_eq!(split(3_000, 1_360), vec![1_360, 1_360, 280]);
        assert_eq!(split(1_500, 1_359), vec![1_359, 141]);
        assert_eq!(split(0, 1_360), Vec::<usize>::new());
    }

    #[test]
    fn slots_alternate_within_a_kind() {
        assert_eq!(next_slot(3, None), 3);
        assert_eq!(next_slot(3, Some(3)), 4);
        assert_eq!(next_slot(3, Some(4)), 3);
    }

    /// The em in twips, then the twips to a unit and the font's height in units.
    #[test]
    fn v31_the_units_of_a_run_are_the_spec_s_numbers() {
        // The sizes of the fourth and fifth turns, then the edges: 180, 12.05, 12.25 and 1,200 pt, 1 twip past 1,200 pt, and 1 twip.
        let table = [
            (160, 1, 160),
            (210, 1, 210),
            (240, 1, 240),
            (250, 2, 125),
            (260, 2, 130),
            (280, 2, 140),
            (360, 2, 180),
            (480, 2, 240),
            (720, 3, 240),
            (1_440, 6, 240),
            (4_000, 20, 200),
            (270, 2, 135),
            (300, 2, 150),
            (320, 2, 160),
            (400, 2, 200),
            (560, 4, 140),
            (960, 4, 240),
            (1_320, 6, 220),
            (2_000, 10, 200),
            (3_600, 15, 240),
            (241, 2, 121),
            (245, 5, 49),
            (24_000, 100, 240),
            (24_001, 1, 24_001),
            (1, 1, 1),
        ];
        for (t, d, h) in table {
            assert_eq!(text_units(t), (d, h), "em {t} twips");
        }
    }

    /// Over every em from 1 to 24,000 twips: the height is never above 240, the twips to a unit lie in the range the
    /// search takes, the height is within half a unit of the em, and the sizes the spec calls exact are exact.
    #[test]
    fn v31_every_em_up_to_1_200_pt_holds_the_bounds() {
        for t in 1..=24_000i32 {
            let (d, h) = text_units(t);
            assert!(h <= 240, "em {t}: height {h}");
            if t <= 240 {
                assert_eq!((d, h), (1, t), "12 pt and below stay in twips");
                continue;
            }
            let low = (t - 1) / 240 + 1;
            assert!(h >= 49, "em {t}: height {h}");
            assert!(d >= low && d <= 2 * low + 2, "em {t}: {d} twips to a unit, from {low}");
            assert!(2 * (h * d - t).abs() <= d, "em {t}: {h} of {d} twips");
            // The miss: 1 twip up to 24 pt, 3 up to 72 pt, 7 up to 180 pt, 50 up to 1,200 pt.
            let most = match t {
                241..=480 => 1,
                481..=1_440 => 3,
                1_441..=3_600 => 7,
                _ => 50,
            };
            assert!((h * d - t).abs() <= most, "em {t}: a miss of {} twips", h * d - t);
        }
        // Every whole point size from 13 to 240 pt and every half point size from 12.5 to 120 pt is exact (a point is 20 twips).
        let whole = (13..=240).map(|pt| 20 * pt);
        let half = (12..120).map(|pt| 20 * pt + 10);
        for t in whole.chain(half) {
            let (d, h) = text_units(t);
            assert_eq!(h * d, t, "em {t} twips");
        }
        // The spec's count of the whole sizes from 122 to 179 pt that take more than 15 twips to a unit.
        assert_eq!((122..=179).filter(|pt| text_units(20 * pt).0 > 15).count(), 33);
    }

    /// A cell of the test faces' line, 0.8 em above the baseline and 0.2 below.
    fn cell(at: [i32; 2], length: i64, unit: i32, height: i32, escapement: i32) -> TextCell {
        TextCell { at, length, unit, height, escapement, ascent: 0.8, descent: 0.2 }
    }

    /// The run upright, turned a quarter counterclockwise, a surrogate pair, and the turned run at (1440, 2160) twips.
    #[test]
    fn v42_a_cell_s_bounds_are_its_corners_in_pixels() {
        assert_eq!(cell([360, 360], 533, 1, -240, 0).bounds(), [24, 11, 60, 28]);
        assert_eq!(cell([360, 360], 533, 1, -240, 900).bounds(), [11, -12, 28, 24], "up the page, past the top: not clamped");
        assert_eq!(cell([360, 360], 317, 1, -240, 0).bounds(), [24, 11, 46, 28]);
        assert_eq!(cell([1440, 2160], 533, 1, -240, 900).bounds(), [83, 108, 100, 144]);
        // The height's sign does not matter: it is the em either way.
        assert_eq!(cell([360, 360], 533, 1, 240, 0).bounds(), [24, 11, 60, 28]);
    }

    /// A label in a Dual file, and the runs of the units of text, whose cells are in pixels whatever the twips to a unit.
    #[test]
    fn v43_v44_cells_in_pixels_whatever_the_units() {
        assert_eq!(cell([1080, 792], 677, 1, -240, 0).bounds(), [72, 40, 118, 56]);
        assert_eq!(cell([180, 180], 266, 2, -150, 0).bounds(), [24, 8, 60, 28]);
        assert_eq!(cell([360, 1080], 266, 2, -180, 300).bounds(), [38, 109, 82, 149]);
        assert_eq!(cell([360, 360], 173, 1, -240, 0).bounds(), [24, 11, 36, 28]);
        assert_eq!(cell([180, 360], 86, 2, -140, 0).bounds(), [24, 33, 36, 52]);
        assert_eq!(cell([90, 270], 43, 4, -140, 0).bounds(), [24, 42, 36, 80], "the same height as the last, another unit");
        assert_eq!(cell([180, 180], 130, 2, -150, 0).bounds(), [24, 8, 42, 28]);
        assert_eq!(cell([310, 180], 86, 2, -150, 0).bounds(), [41, 8, 53, 28]);
        assert_eq!(cell([36, 180], 130, 20, -200, 0).bounds(), [48, 26, 222, 294]);
    }

    /// An edge on a whole pixel, or within 10⁻⁹ of one, is that pixel; the box is never smaller than the corners; nothing panics or wraps on
    /// the extremes.
    #[test]
    fn a_cell_s_edges_are_whole_pixels_round_the_corners() {
        // 15 twips is one pixel exactly: a cell from (15, 30) whose line is 15 twips above and 0 below, 30 long.
        let whole = TextCell { at: [15, 30], length: 30, unit: 1, height: 15, escapement: 0, ascent: 1.0, descent: 0.0 };
        assert_eq!(whole.bounds(), [1, 1, 3, 2]);
        assert_eq!(pixel_edge(3.000_000_000_1, f64::ceil), 3);
        assert_eq!(pixel_edge(2.999_999_999_9, f64::floor), 3);
        assert_eq!(pixel_edge(2.5, f64::floor), 2);
        assert_eq!(pixel_edge(f64::NAN, f64::floor), 0);
        assert_eq!(pixel_edge(f64::INFINITY, f64::ceil), i32::MAX);
        assert_eq!(pixel_edge(-1.0e30, f64::floor), i32::MIN);
        let wild = TextCell {
            at: [i32::MAX, i32::MIN],
            length: i64::MAX,
            unit: i32::MAX,
            height: i32::MIN,
            escapement: 1,
            ascent: f64::NAN,
            descent: f64::INFINITY,
        };
        let _ = wild.bounds();
        // Every angle: the corners lie within the box.
        for escapement in (0..3600).step_by(7) {
            let c = cell([500, 700], 400, 3, -120, escapement);
            let [x0, y0, x1, y1] = c.bounds();
            assert!(x0 <= x1 && y0 <= y1, "{escapement}");
            let (sin, cos) = (f64::from(escapement).to_radians() / 10.0).sin_cos();
            for (s, t) in [(0.0, 288.0), (0.0, -72.0), (1200.0, 288.0), (1200.0, -72.0)] {
                let (x, y) = ((1500.0 + s * cos - t * sin) / 15.0, (2100.0 - s * sin - t * cos) / 15.0);
                assert!(f64::from(x0) <= x + 1.0e-9 && x <= f64::from(x1) + 1.0e-9, "{escapement}: x {x} in {x0}..{x1}");
                assert!(f64::from(y0) <= y + 1.0e-9 && y <= f64::from(y1) + 1.0e-9, "{escapement}: y {y} in {y0}..{y1}");
            }
        }
    }

    #[test]
    fn advances_come_from_rounded_places() {
        // Ten glyphs 14.4 twips apart, the last advance 14.4: the places round, not the steps.
        let places: Vec<i32> = (0..10).map(|i| (f64::from(i) * 14.4).round() as i32).collect();
        let a = advances(&places, (9.0f64 * 14.4 + 14.4).round() as i32);
        assert_eq!(a, vec![14, 15, 14, 15, 14, 14, 15, 14, 15, 14]);
        assert_eq!(a.iter().sum::<i32>(), 144);
    }
}
