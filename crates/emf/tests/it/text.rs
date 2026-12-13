//! Text: and its variants.

use diacraft_color::Rgba;
use diacraft_emf::{EmfArea, EmfOptions, EmfTarget, TextMode};
use diacraft_fonts::Face;
use diacraft_fonts::synth::SynthFont;
use diacraft_metafile::{Drawn, Placement, TextItem};
use diacraft_render::{Paint, Pixmap, Target, TextRun, TextSource};
use diacraft_text::PlacedGlyph;
use kurbo::Affine;

use crate::r;
use crate::support::{body, check_the_text_bounds, check_the_text_map, poly, read, records, target};

pub(crate) fn face(family: &str, chars: &str) -> Face {
    Face::with_table_watch(SynthFont::new(family).chars(chars, 600).build(), |_| {}).expect("a face")
}

/// A run's glyphs and source: one glyph for each character of `text`, at frame x `xs` on y 0, the last advancing `last`.
pub(crate) struct Laid {
    text: String,
    byte_at: Vec<usize>,
    glyphs: Vec<PlacedGlyph>,
}

pub(crate) fn laid(face: &Face, text: &str, xs: &[f64], last: f64) -> Laid {
    let mut byte_at: Vec<usize> = text.char_indices().map(|(i, _)| i).collect();
    byte_at.push(text.len());
    let glyphs = text
        .chars()
        .enumerate()
        .map(|(i, c)| PlacedGlyph {
            gid: face.glyph_for(c),
            x: xs[i],
            y: 0.0,
            advance: xs.get(i + 1).map_or(last, |n| n - xs[i]),
            chars: i..i + 1,
            drawn: Some(c),
        })
        .collect();
    Laid { text: text.to_owned(), byte_at, glyphs }
}

pub(crate) fn run<'a>(face: &'a Face, l: &'a Laid, to_paper: Affine) -> TextRun<'a> {
    TextRun {
        face,
        size: 1.0 / 6.0,
        x_scale: 1.0,
        color: Rgba { r: 0, g: 0, b: 0, a: 255 },
        glyphs: &l.glyphs,
        source: TextSource { text: &l.text, byte_at: &l.byte_at },
        to_paper,
        embolden: 0.0,
        slant: 0.0,
    }
}

pub(crate) fn v5() -> (Face, Laid) {
    let f = face("Quillsans", "Abç✓");
    let l = laid(&f, "Abç✓", &[0.0, 0.10, 0.18, 0.25], 0.12);
    (f, l)
}

fn text_item(bytes: &[u8]) -> TextItem {
    let pic = read(bytes);
    let texts: Vec<&TextItem> = pic.items.iter().filter_map(|i| if let Drawn::Text(t) = &i.drawn { Some(&**t) } else { None }).collect();
    assert_eq!(texts.len(), 1);
    texts[0].clone()
}

/// A run in a face's own glyphs is a font and one `EMR_EXTTEXTOUTW` with advances from the layout's places.
#[test]
fn v5_a_run_is_a_font_and_a_text_record() {
    let (f, l) = v5();
    let mut t = target(2.0, 0.5);
    assert!(t.wants_text());
    assert!(t.text_run(&run(&f, &l, Affine::translate((0.25, 0.25)))));
    let bytes = t.finish().unwrap();
    assert_eq!((records(&bytes).len(), bytes.len()), (16, 756));
    let recs = records(&bytes);
    let font = &recs[9];
    assert_eq!((font.ty, font.body.len() + 8), (82, 368));
    assert_eq!(&font.words()[..6], &[5, (-240i32) as u32, 0, 0, 0, 400]);
    assert_eq!(&font.body[24..32], &[0, 0, 0, 1, 0, 0, 0, 0x22]);
    let name: Vec<u8> = "Quillsans".encode_utf16().flat_map(u16::to_le_bytes).collect();
    assert_eq!(&font.body[32..32 + name.len()], name.as_slice());
    assert!(font.body[32 + name.len()..96 + 256].iter().all(|b| *b == 0));
    assert_eq!(&font.body[352..360], &[0x64, 0x76, 0x00, 0x08, 0, 0, 0, 0]);
    let b = body(&bytes);
    assert_eq!(b[1], r!(37; 5));
    assert_eq!(b[2], r!(24; 0));
    let text = &recs[12];
    assert_eq!((text.ty, text.body.len() + 8), (84, 100));
    let w = text.words();
    // `Bounds` is the piece's own cell in device pixels, not the whole picture in twips (0, 0, 2879, 719).
    assert_eq!(&w[..5], &[24, 11, 60, 28, 1]);
    assert_eq!(check_the_text_bounds(&bytes), vec![[24, 11, 60, 28]]);
    assert_eq!((f32::from_bits(w[5]), f32::from_bits(w[6])), (2540.0f32 / 1440.0, 2540.0f32 / 1440.0));
    assert_eq!(&w[7..17], &[360, 360, 4, 76, 0, 0, 0, 0, 0, 84]);
    let units: Vec<u16> = text.body[68..76].as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).collect();
    assert_eq!(units, vec![0x41, 0x62, 0xE7, 0x2713]);
    assert_eq!(&w[19..23], &[144, 115, 101, 173]);
    assert_eq!(b[4..], [r!(37; 0x8000_000Eu32), r!(40; 5), r!(14; 0, 16, 20)]);

    let item = text_item(&bytes);
    assert_eq!(item.text, "Abç✓");
    assert_eq!(&*item.font.family, "Quillsans");
    assert!(!item.font.bold && !item.cell);
    assert_eq!(item.size, 240.0);
    let Placement::Origins(o) = &item.placement else { panic!("origins") };
    let want = [[24.0, 24.0], [33.6, 24.0], [41.266_667, 24.0], [48.0, 24.0]];
    assert_eq!(o.len(), want.len(), "four origins");
    for (g, w) in o.iter().zip(want) {
        assert!((g[0] - w[0]).abs() < 1.0e-3 && (g[1] - w[1]).abs() < 1.0e-3, "{o:?}");
    }
}

/// The advances of a run's text record.
fn advances(bytes: &[u8]) -> Vec<Vec<i32>> {
    records(bytes)
        .iter()
        .filter(|r| r.ty == 84)
        .map(|r| {
            let n = r.u32_at(36) as usize;
            let dx = r.u32_at(64) as usize - 8;
            (0..n).map(|k| r.i32_at(dx + 4 * k)).collect()
        })
        .collect()
}

/// Advances come from the rounded places, not the rounded steps.
#[test]
fn v5_places_not_steps() {
    let f = face("Quillsans", "A");
    let text = "AAAAAAAAAA";
    let xs: Vec<f64> = (0..10).map(|i| f64::from(i) * 0.01).collect();
    let l = laid(&f, text, &xs, 0.01);
    let mut t = target(2.0, 0.5);
    assert!(t.text_run(&run(&f, &l, Affine::translate((0.25, 0.25)))));
    let bytes = t.finish().unwrap();
    assert_eq!(advances(&bytes), vec![vec![14, 15, 14, 15, 14, 14, 15, 14, 15, 14]]);
}

/// What a GDI font cannot say is outlines, `text_run` answering false and writing nothing.
#[test]
fn v5_runs_a_font_cannot_say_are_outlines() {
    let (f, l) = v5();
    let at = Affine::translate((0.25, 0.25));
    let declined = |r: TextRun<'_>, mode: TextMode| {
        let mut t = EmfTarget::new(
            &EmfArea { left: 0.0, bottom: 0.0, right: 2.0, top: 0.5 },
            &EmfOptions { text: mode, dual: false, ..EmfOptions::default() },
        )
        .unwrap();
        assert!(!t.text_run(&r));
        assert!(diacraft_emf::is_nothing_drawn(&t.finish().unwrap_err()), "nothing written");
    };
    declined(TextRun { x_scale: 1.2, ..run(&f, &l, at) }, TextMode::AsText);
    // A made-up bold or slant, which the renderer hands over with the run is no GDI font's to say: outlines.
    declined(TextRun { embolden: 0.01, ..run(&f, &l, at) }, TextMode::AsText);
    declined(TextRun { slant: 0.2, ..run(&f, &l, at) }, TextMode::AsText);
    declined(TextRun { color: Rgba { r: 0, g: 0, b: 0, a: 128 }, ..run(&f, &l, at) }, TextMode::AsText);
    let long = face(&"Q".repeat(40), "Abç✓");
    let ll = laid(&long, "Abç✓", &[0.0, 0.10, 0.18, 0.25], 0.12);
    declined(run(&long, &ll, at), TextMode::AsText);
    let mut wrong = laid(&f, "Abç✓", &[0.0, 0.10, 0.18, 0.25], 0.12);
    wrong.glyphs[1].gid = wrong.glyphs[0].gid;
    declined(run(&f, &wrong, at), TextMode::AsText);
    // Right to left: the glyphs in visual order run backwards through the text.
    let mut rtl = laid(&f, "Abç✓", &[0.0, 0.10, 0.18, 0.25], 0.12);
    rtl.glyphs.reverse();
    for (i, g) in rtl.glyphs.iter_mut().enumerate() {
        g.x = [0.0, 0.10, 0.18, 0.25][i];
    }
    declined(run(&f, &rtl, at), TextMode::AsText);
    declined(run(&f, &l, Affine::new([1.0, 0.0, 0.0, -1.0, 0.25, 0.25])), TextMode::AsText);
    declined(run(&f, &l, Affine::new([1.0, 0.0, 0.3, 1.0, 0.25, 0.25])), TextMode::AsText);
    let mut t = EmfTarget::new(
        &EmfArea { left: 0.0, bottom: 0.0, right: 2.0, top: 0.5 },
        &EmfOptions { text: TextMode::AsOutlines, dual: false, ..EmfOptions::default() },
    )
    .unwrap();
    assert!(!t.wants_text());
    assert!(!t.text_run(&run(&f, &l, at)));
}

/// A run turned a quarter counterclockwise has an escapement of 900 and the same advances.
#[test]
fn v5_a_turned_run_has_its_angle() {
    let (f, l) = v5();
    let mut t = target(2.0, 2.0);
    assert!(t.text_run(&run(&f, &l, Affine::translate((1.0, 0.5)) * Affine::rotate(std::f64::consts::FRAC_PI_2))));
    let bytes = t.finish().unwrap();
    let font = records(&bytes).into_iter().find(|r| r.ty == 82).unwrap();
    assert_eq!(&font.words()[3..5], &[900, 900], "escapement and orientation");
    assert_eq!(advances(&bytes), vec![vec![144, 115, 101, 173]]);
    // (c) and R65: the baseline runs up the page from (1440, 2160) twips, and the cell with it.
    assert_eq!(check_the_text_bounds(&bytes), vec![[83, 108, 100, 144]]);
}

/// The cell of a run turned a quarter counterclockwise runs up the page from its reference point, past the top of the
/// area: its `Bounds` is not clamped to the picture, and a box laid down the page from the point is wrong.
#[test]
fn v42_a_turned_run_s_bounds_run_up_the_page_past_the_area() {
    let (f, l) = v5();
    let mut t = target(2.0, 0.5);
    assert!(t.text_run(&run(&f, &l, Affine::translate((0.25, 0.25)) * Affine::rotate(std::f64::consts::FRAC_PI_2))));
    let bytes = t.finish().unwrap();
    assert_eq!(references(&bytes), vec![(360, 360)]);
    let bounds = check_the_text_bounds(&bytes);
    assert_eq!(bounds, vec![[11, -12, 28, 24]]);
    assert_ne!(bounds, vec![[11, 24, 28, 60]], "down the page from the point");
    assert_eq!((records(&bytes).len(), bytes.len()), (16, 756), "only the 16 bytes of Bounds change");
}

/// A record's `Bounds` is its own piece's, whatever else the file holds: a run and the same run again at another place,
/// sharing one font, each with the box of its own reference point.
#[test]
fn v42_each_run_has_the_bounds_of_its_own_place() {
    let (f, l) = v5();
    let mut t = target(2.0, 1.0);
    assert!(t.text_run(&run(&f, &l, Affine::translate((0.25, 0.75)))));
    assert!(t.text_run(&run(&f, &l, Affine::translate((0.5, 0.25)))));
    let bytes = t.finish().unwrap();
    assert_eq!(references(&bytes), vec![(360, 360), (720, 1080)]);
    assert_eq!(check_the_text_bounds(&bytes), vec![[24, 11, 60, 28], [48, 59, 84, 76]]);
}

/// A character beyond the plane is a surrogate pair, its first unit taking the advance.
#[test]
fn v5_beyond_the_plane_is_a_pair() {
    let f = face("Quillsans", "A\u{1D401}");
    let l = laid(&f, "A\u{1D401}", &[0.0, 0.10], 0.12);
    let mut t = target(2.0, 0.5);
    assert!(t.text_run(&run(&f, &l, Affine::translate((0.25, 0.25)))));
    let bytes = t.finish().unwrap();
    assert_eq!(advances(&bytes), vec![vec![144, 173, 0]]);
    let rec = records(&bytes).into_iter().find(|r| r.ty == 84).unwrap();
    let units: Vec<u16> = rec.body[68..74].as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).collect();
    assert_eq!(units, vec![0x41, 0xD835, 0xDC01]);
    assert_eq!(text_item(&bytes).text, "A\u{1D401}");
    // The pair's second unit adds nothing to the cell's length, 144 + 173 twips.
    assert_eq!(check_the_text_bounds(&bytes), vec![[24, 11, 46, 28]]);
}

/// A tab is not written; the run is two records, each with its own reference point.
#[test]
fn v5_a_tab_splits_the_run() {
    let f = face("Quillsans", "AB");
    let l = laid(&f, "A\tB", &[0.0, 0.10, 0.5], 0.12);
    let mut t = target(2.0, 0.5);
    assert!(t.text_run(&run(&f, &l, Affine::translate((0.25, 0.25)))));
    let bytes = t.finish().unwrap();
    let texts: Vec<(i32, i32, u32)> = records(&bytes).iter().filter(|r| r.ty == 84).map(|r| (r.i32_at(28), r.i32_at(32), r.u32_at(36))).collect();
    assert_eq!(texts, vec![(360, 360, 1), (1080, 360, 1)]);
    let fonts = records(&bytes).iter().filter(|r| r.ty == 82).count();
    assert_eq!(fonts, 1, "one font for both");
    // Each record has its own piece's cell; one box over both, (24, 11, 84, 28), is wrong.
    assert_eq!(check_the_text_bounds(&bytes), vec![[24, 11, 34, 28], [72, 11, 84, 28]]);
}

// ---- Text above 12 pt: the units of a run (owner ruling Q58 (a)) ----

/// `run` with an em of `pt` points.
pub(crate) fn run_at<'a>(face: &'a Face, l: &'a Laid, to_paper: Affine, pt: f64) -> TextRun<'a> {
    TextRun { size: pt / 72.0, ..run(face, l, to_paper) }
}

/// The records of type `ty`.
fn of_type(bytes: &[u8], ty: u32) -> Vec<crate::support::Rec> {
    records(bytes).into_iter().filter(|r| r.ty == ty).collect()
}

/// A font record's height.
fn font_heights(bytes: &[u8]) -> Vec<i32> {
    of_type(bytes, 82).iter().map(|r| r.i32_at(4)).collect()
}

/// The text records' reference points.
fn references(bytes: &[u8]) -> Vec<(i32, i32)> {
    of_type(bytes, 84).iter().map(|r| (r.i32_at(28), r.i32_at(32))).collect()
}

/// The text records' scales, which are the same on both axes.
fn scales(bytes: &[u8]) -> Vec<f32> {
    of_type(bytes, 84)
        .iter()
        .map(|r| {
            assert_eq!(r.u32_at(20), r.u32_at(24), "both scales alike");
            f32::from_bits(r.u32_at(20))
        })
        .collect()
}

/// The text items of the reader's picture.
fn text_items(bytes: &[u8]) -> Vec<TextItem> {
    read(bytes).items.iter().filter_map(|i| if let Drawn::Text(t) = &i.drawn { Some((**t).clone()) } else { None }).collect()
}

fn origins(t: &TextItem) -> &[[f64; 2]] {
    let Placement::Origins(o) = &t.placement else { panic!("origins") };
    o
}

fn near_points(found: &[[f64; 2]], want: &[[f64; 2]]) {
    assert_eq!(found.len(), want.len(), "{found:?}");
    for (g, w) in found.iter().zip(want) {
        assert!((g[0] - w[0]).abs() < 1.0e-3 && (g[1] - w[1]).abs() < 1.0e-3, "{found:?} against {want:?}");
    }
}

/// The em of a text item in device pixels: its size times the length one logical unit of it runs along the baseline.
fn em_px(t: &TextItem) -> f64 {
    t.size * t.basis[0].hypot(t.basis[1])
}

/// One file with the run at `pt` points at (0.25, 0.25) on an area 2 in by 0.5 in.
fn v5_at(pt: f64) -> Vec<u8> {
    let (f, l) = v5();
    let mut t = target(2.0, 0.5);
    assert!(t.text_run(&run_at(&f, &l, Affine::translate((0.25, 0.25)), pt)));
    t.finish().unwrap()
}

/// The run at 15 pt is written in units of two twips: the map, a font of its own, the text record, the font
/// let go and the map back to twips.
#[test]
fn v32_a_run_above_12_pt_is_in_units_of_two_twips() {
    let bytes = v5_at(15.0);
    assert_eq!((records(&bytes).len(), bytes.len()), (18, 788));
    let b = body(&bytes);
    assert_eq!(b[0], r!(11; 384, 96));
    // The font record with a height of -150 and nothing else changed.
    let mut want_font = of_type(&v5_at(12.0), 82)[0].clone();
    want_font.body[4..8].copy_from_slice(&(-150i32).to_le_bytes());
    assert_eq!(of_type(&bytes, 82), vec![want_font]);
    assert_eq!(b[2], r!(37; 5));
    assert_eq!(b[3], r!(24; 0));
    let text = &of_type(&bytes, 84)[0];
    assert_eq!(text.body.len() + 8, 100);
    let w = text.words();
    assert_eq!(&w[..5], &[24, 8, 60, 28, 1], "Bounds in device pixels whatever the units, GM_COMPATIBLE");
    assert_eq!(&w[5..7], &[0x4061_C71C, 0x4061_C71C], "f32 5080 / 1440");
    assert_eq!(&w[7..17], &[180, 180, 4, 76, 0, 0, 0, 0, 0, 84]);
    let units: Vec<u16> = text.body[68..76].as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).collect();
    assert_eq!(units, vec![0x41, 0x62, 0xE7, 0x2713]);
    assert_eq!(&w[19..23], &[72, 58, 50, 86], "the places 0, 72, 129.6 and 180 units, the end 266.4");
    assert_eq!(b[5..], [r!(37; 0x8000_000Eu32), r!(40; 5), r!(11; 192, 48), r!(14; 0, 16, 20)]);
    assert_eq!(check_the_text_map(&bytes), 1);

    let item = text_item(&bytes);
    assert_eq!((item.text.as_str(), item.size, item.cell, item.font.bold), ("Abç✓", 150.0, false, false));
    assert!((item.basis[0].hypot(item.basis[1]) - 2.0 / 15.0).abs() < 1.0e-9, "{:?}", item.basis);
    assert!((em_px(&item) - 20.0).abs() < 1.0e-9);
    near_points(origins(&item), &[[24.0, 24.0], [33.6, 24.0], [41.333_333, 24.0], [48.0, 24.0]]);
}

/// 13.5 pt is 135 units of two twips; 12.05 pt, which no whole number from 2 to 6 divides, is 121; and 12 pt is the own bytes.
#[test]
fn v32_variants_13_5_12_05_and_12_pt() {
    let bytes = v5_at(13.5);
    assert_eq!(font_heights(&bytes), vec![-135]);
    assert_eq!(references(&bytes), vec![(180, 180)]);
    assert_eq!(advances(&bytes), vec![vec![72, 58, 50, 86]]);
    assert_eq!(records(&bytes).len(), 18);
    let bytes = v5_at(12.05);
    assert_eq!(font_heights(&bytes), vec![-121]);
    assert_eq!(of_type(&bytes, 11)[1].words(), vec![384, 96]);
    assert_eq!(v5_at(12.0), {
        let (f, l) = v5();
        let mut t = target(2.0, 0.5);
        assert!(t.text_run(&run(&f, &l, Affine::translate((0.25, 0.25)))));
        t.finish().unwrap()
    });
    assert_eq!(of_type(&v5_at(12.0), 11).len(), 1, "the prologue's viewport extent only");
}

/// And the owner's ruling: a run of 12 pt or less keeps every byte it had before the ruling, record by record, but its `Bounds`
/// A font of the em in twips, twips for its reference point and advances, f32 2540 / 1440 for its scales, no map record, and the
/// font live for what follows. `Bounds` is its cell in device pixels, whose height follows the em.
#[test]
fn a_run_of_12_pt_or_less_keeps_every_byte_but_its_bounds() {
    let cells = [[24, 11, 60, 28], [24, 11, 60, 28], [24, 15, 60, 27], [24, 22, 60, 25]];
    for ((pt, height), cell) in [(12.0, 240_i32), (11.95, 239), (8.0, 160), (1.0, 20)].into_iter().zip(cells) {
        let bytes = v5_at(pt);
        assert_eq!((records(&bytes).len(), bytes.len()), (16, 756), "{pt} pt");
        crate::support::check_head(&bytes, 192, 48);
        let mut font = vec![0u8; 360];
        font[..4].copy_from_slice(&5u32.to_le_bytes());
        font[4..8].copy_from_slice(&(-height).to_le_bytes());
        font[20..24].copy_from_slice(&400i32.to_le_bytes());
        font[24..32].copy_from_slice(&[0, 0, 0, 1, 0, 0, 0, 0x22]);
        for (k, u) in "Quillsans".encode_utf16().enumerate() {
            font[32 + 2 * k..34 + 2 * k].copy_from_slice(&u.to_le_bytes());
        }
        font[352..356].copy_from_slice(&0x0800_7664u32.to_le_bytes());
        assert_eq!(of_type(&bytes, 82), vec![crate::support::Rec { ty: 82, body: font }], "{pt} pt");
        let scale = (2540.0f32 / 1440.0).to_bits();
        let [x0, y0, x1, y1] = cell.map(|v| v as u32);
        let text: Vec<u32> =
            [x0, y0, x1, y1, 1, scale, scale, 360, 360, 4, 76, 0, 0, 0, 0, 0, 84, 0x0062_0041, 0x2713_00E7, 144, 115, 101, 173].to_vec();
        assert_eq!(of_type(&bytes, 84)[0].words(), text, "{pt} pt");
        assert_eq!(check_the_text_bounds(&bytes), vec![cell], "{pt} pt");
        assert_eq!(body(&bytes)[1..3], [r!(37; 5), r!(24; 0)], "{pt} pt");
        assert_eq!(body(&bytes)[4..], [r!(37; 0x8000_000Eu32), r!(40; 5), r!(14; 0, 16, 20)], "{pt} pt");
    }
}

/// A run's reference point and its places are rounded to units from the walk's unrounded twips, once: not to twips first and
/// then to units.
#[test]
fn v32_the_reference_point_and_places_round_once() {
    // 361.008 twips is 180.504 units, 181; 360.6 twips is 180.3 units, 180, where rounding twips first would give 181.
    let (f, l) = v5();
    for (x, units, first) in [(0.2507, 181, 181.0 * 2.0 / 15.0), (360.6 / 1440.0, 180, 24.0)] {
        let mut t = target(2.0, 0.5);
        assert!(t.text_run(&run_at(&f, &l, Affine::translate((x, 0.25)), 15.0)));
        let bytes = t.finish().unwrap();
        assert_eq!(references(&bytes), vec![(units, 180)], "x {x}");
        near_points(&origins(&text_item(&bytes))[..1], &[[first, 24.0]]);
    }
    // Places at 0 and 144.6 twips with the end at 245.2: 0, 72.3 and 122.6 units, so 72 and 51, where twips first would give 73 and 50.
    let f = face("Quillsans", "A");
    let l = laid(&f, "AA", &[0.0, 144.6 / 1440.0], 100.6 / 1440.0);
    let mut t = target(2.0, 0.5);
    assert!(t.text_run(&run_at(&f, &l, Affine::translate((0.25, 0.25)), 15.0)));
    assert_eq!(advances(&t.finish().unwrap()), vec![vec![72, 51]]);
}

/// A turned, bold, italic label above 12 pt: its angle, weight and slant as at any size, its font and places in
/// units of two twips.
#[test]
fn v34_a_turned_bold_italic_label_at_18_pt() {
    let f = Face::with_table_watch(SynthFont::new("Quillsans").styled("Bold Italic").chars("Abç✓", 600).build(), |_| {}).expect("a face");
    let l = laid(&f, "Abç✓", &[0.0, 0.10, 0.18, 0.25], 0.12);
    let mut t = target(2.0, 2.0);
    let at = Affine::translate((0.5, 0.5)) * Affine::rotate(30f64.to_radians());
    assert!(t.text_run(&run_at(&f, &l, at, 18.0)));
    let bytes = t.finish().unwrap();
    assert_eq!((records(&bytes).len(), bytes.len()), (18, 788));
    assert_eq!(body(&bytes)[0], r!(11; 384, 384));
    let font = &of_type(&bytes, 82)[0];
    assert_eq!((font.i32_at(4), &font.words()[3..6]), (-180, &[300u32, 300, 700][..]));
    assert_eq!(font.body[24], 1, "italic");
    assert_eq!(references(&bytes), vec![(360, 1080)]);
    assert_eq!(advances(&bytes), vec![vec![72, 58, 50, 86]], "a turn changes no distance along the baseline");
    assert_eq!(body(&bytes)[5..], [r!(37; 0x8000_000Eu32), r!(40; 5), r!(11; 192, 192), r!(14; 0, 16, 20)]);
    assert_eq!(check_the_text_map(&bytes), 1);
    // The turned cell's box in device pixels, from the corners (38.4, 127.372), (50.4, 148.157), (69.115, 109.639) and
    // (81.115, 130.424).
    assert_eq!(check_the_text_bounds(&bytes), vec![[38, 109, 82, 149]]);
    let item = text_item(&bytes);
    assert!(item.font.bold && item.font.italic);
    assert_eq!(item.size, 180.0);
    let (cos, sin) = (30f64.to_radians().cos(), 30f64.to_radians().sin());
    let want: Vec<[f64; 2]> = [0.0, 72.0, 130.0, 180.0].iter().map(|s| [48.0 + s * 2.0 / 15.0 * cos, 144.0 - s * 2.0 / 15.0 * sin]).collect();
    near_points(origins(&item), &want);
    near_points(origins(&item), &[[48.0, 144.0], [56.314, 139.2], [63.011, 135.333], [68.785, 132.0]]);
}

/// The picture: three runs of one letter, at 12 pt, 14 pt and 28 pt, then the opaque picture, on an area 2 in by 1 in.
pub(crate) fn v35_draw(t: &mut EmfTarget) {
    let f = face("Quillsans", "A");
    let l = laid(&f, "A", &[0.0], 0.12);
    for (pt, y) in [(12.0, 0.75), (14.0, 0.5), (28.0, 0.25)] {
        assert!(t.text_run(&run_at(&f, &l, Affine::translate((0.25, y)), pt)));
    }
    let mut px = Pixmap::new(2, 1);
    px.data_as_u8_slice_mut().copy_from_slice(&[255, 0, 0, 255, 0, 0, 255, 255]);
    t.image(&std::sync::Arc::new(px), Affine::new([0.25, 0.0, 0.0, -0.25, 0.25, 0.5]));
}

/// Labels of different sizes in one copy. The 14 pt and the 28 pt run have the same `LogFont`, a height of -140,
/// under two maps, so each makes its own font: a font carried across a change of the map is the fault, which no reader shows. The picture
/// after them is in twips.
#[test]
fn v35_labels_of_different_sizes_make_their_own_fonts() {
    let mut t = target(2.0, 1.0);
    v35_draw(&mut t);
    let bytes = t.finish().unwrap();
    assert_eq!((records(&bytes).len(), bytes.len()), (31, 1_908));
    let b = body(&bytes);
    let types: Vec<u32> = b.iter().map(|r| r.0).collect();
    assert_eq!(types, vec![82, 37, 24, 84, 37, 40, 11, 82, 37, 84, 37, 40, 11, 11, 82, 37, 84, 37, 40, 11, 81, 14]);
    assert_eq!(b[4..7], [r!(37; 0x8000_000Eu32), r!(40; 5), r!(11; 384, 192)]);
    assert_eq!(b[10..14], [r!(37; 0x8000_000Eu32), r!(40; 5), r!(11; 192, 96), r!(11; 768, 384)]);
    assert_eq!(b[17..20], [r!(37; 0x8000_000Eu32), r!(40; 5), r!(11; 192, 96)]);
    assert_eq!(font_heights(&bytes), vec![-240, -140, -140]);
    assert_eq!(references(&bytes), vec![(360, 360), (180, 360), (90, 270)]);
    assert_eq!(advances(&bytes), vec![vec![173], vec![86], vec![43]]);
    assert_eq!(scales(&bytes), vec![2540.0 / 1440.0, 3.527_777_7, 7.055_555_3]);
    assert_eq!(&of_type(&bytes, 81)[0].words()[4..6], &[360, 720], "the picture's destination is in twips");
    assert_eq!(check_the_text_map(&bytes), 2);
    // The 14 pt and the 28 pt run share a `LogFont` and have cells of different heights; a box from the font alone fails.
    assert_eq!(check_the_text_bounds(&bytes), vec![[24, 11, 36, 28], [24, 33, 36, 52], [24, 42, 36, 80]]);
    let found = text_items(&bytes);
    let ems: Vec<f64> = found.iter().map(em_px).collect();
    assert_eq!(found.iter().map(|t| t.size).collect::<Vec<_>>(), vec![240.0, 140.0, 140.0]);
    for (em, want) in ems.iter().zip([16.0, 56.0 / 3.0, 112.0 / 3.0]) {
        assert!((em - want).abs() < 1.0e-6, "{ems:?}");
    }
    near_points(origins(&found[0]), &[[24.0, 24.0]]);
    near_points(origins(&found[1]), &[[24.0, 48.0]]);
    near_points(origins(&found[2]), &[[24.0, 72.0]]);
    let pic = read(&bytes);
    let Drawn::Bitmap(bm) = &pic.items[3].drawn else { panic!("a bitmap after the labels") };
    near_points(&bm.quad, &[[24.0, 48.0], [72.0, 48.0], [24.0, 72.0]]);
}

/// A 7.5 pt run (150 twips) and a 15 pt run (150 units of two twips) have the same `LogFont` too, across a run in twips.
#[test]
fn v35_a_run_in_twips_and_one_in_units_make_their_own_fonts() {
    let f = face("Quillsans", "A");
    let l = laid(&f, "A", &[0.0], 0.12);
    let mut t = target(2.0, 1.0);
    assert!(t.text_run(&run_at(&f, &l, Affine::translate((0.25, 0.75)), 7.5)));
    assert!(t.text_run(&run_at(&f, &l, Affine::translate((0.25, 0.25)), 15.0)));
    let bytes = t.finish().unwrap();
    assert_eq!(font_heights(&bytes), vec![-150, -150]);
    assert_eq!(check_the_text_map(&bytes), 1);
    // The same height in the font, cells of one and two twips to a unit.
    assert_eq!(check_the_text_bounds(&bytes), vec![[24, 16, 36, 26], [24, 56, 36, 76]]);
}

/// A label with a fallback face is two runs, each in units of its own: its own map, font and map back.
#[test]
fn v36_a_label_with_a_fallback_face_at_15_pt() {
    let (quill, reed) = (face("Quillsans", "Ab"), face("Reedserif", "✓"));
    let first = laid(&quill, "Ab", &[0.0, 0.10], 0.08);
    let second = laid(&reed, "✓", &[0.18], 0.12);
    let mut t = target(2.0, 0.5);
    let at = Affine::translate((0.25, 0.25));
    assert!(t.text_run(&run_at(&quill, &first, at, 15.0)));
    assert!(t.text_run(&run_at(&reed, &second, at, 15.0)));
    let bytes = t.finish().unwrap();
    assert_eq!((records(&bytes).len(), bytes.len()), (25, 1_296));
    assert_eq!(
        of_type(&bytes, 11).iter().map(crate::support::Rec::words).collect::<Vec<_>>()[1..],
        [vec![384, 96], vec![192, 48], vec![384, 96], vec![192, 48]]
    );
    assert_eq!(font_heights(&bytes), vec![-150, -150]);
    assert_eq!(of_type(&bytes, 82)[1].body[31], 0x12, "serif");
    assert_eq!(references(&bytes), vec![(180, 180), (310, 180)], "619.2 twips halved is 309.6");
    assert_eq!(advances(&bytes), vec![vec![72, 58], vec![86]]);
    assert_eq!(of_type(&bytes, 24).len(), 1, "one colour for both");
    assert_eq!(check_the_text_map(&bytes), 2);
    // Each run's cell from its own reference point, (360, 360) and (620, 360) twips.
    assert_eq!(check_the_text_bounds(&bytes), vec![[24, 8, 42, 28], [41, 8, 53, 28]]);
    let found = text_items(&bytes);
    assert_eq!(found.len(), 2);
    assert_eq!((&*found[0].font.family, &*found[1].font.family), ("Quillsans", "Reedserif"));
    assert_eq!((found[0].size, found[1].size), (150.0, 150.0));
    near_points(origins(&found[1]), &[[310.0 * 2.0 / 15.0, 24.0]]);
}

/// A run of `pt` points of one `A` that advances 1.8 in, at (0.5, 0.5) on an area `w` by `h` inches.
fn one_a(w: f64, h: f64, pt: f64) -> Vec<u8> {
    let f = face("Quillsans", "A");
    let l = laid(&f, "A", &[0.0], 1.8);
    let mut t = target(w, h);
    assert!(t.text_run(&run_at(&f, &l, Affine::translate((0.5, 0.5)), pt)));
    t.finish().unwrap()
}

/// 200 pt is 200 units of 20 twips; 1,200 pt, the last size kept, is 240 units of 100; above it the run is in twips
/// as before the ruling.
#[test]
fn v37_200_pt_1_200_pt_and_1_201_pt() {
    let bytes = one_a(8.0, 3.0, 200.0);
    assert_eq!((records(&bytes).len(), bytes.len()), (18, 772));
    assert_eq!(body(&bytes)[0], r!(11; 15_360, 5_760));
    assert_eq!(font_heights(&bytes), vec![-200]);
    assert_eq!(references(&bytes), vec![(36, 180)]);
    assert_eq!(advances(&bytes), vec![vec![130]]);
    assert_eq!(scales(&bytes).iter().map(|s| s.to_le_bytes()).collect::<Vec<_>>(), vec![[0x72, 0x1C, 0x0D, 0x42]]);
    assert_eq!(check_the_text_map(&bytes), 1);
    // In device pixels at 20 twips to a unit, past the area's 288 pixels at the bottom.
    assert_eq!(check_the_text_bounds(&bytes), vec![[48, 26, 222, 294]]);
    let item = text_item(&bytes);
    assert_eq!(item.size, 200.0);
    assert!((em_px(&item) - 266.666_666).abs() < 1.0e-3);
    near_points(origins(&item), &[[48.0, 240.0]]);

    let bytes = one_a(30.0, 25.0, 1_200.0);
    assert_eq!(body(&bytes)[0], r!(11; 288_000, 240_000));
    assert_eq!(font_heights(&bytes), vec![-240]);
    assert_eq!(check_the_text_map(&bytes), 1);
    // The reference point (7, 353) units of 100 twips, the end 26 units.
    assert_eq!(check_the_text_bounds(&bytes), vec![[46, 1073, 220, 2674]]);

    let bytes = one_a(30.0, 25.0, 1_201.0);
    assert_eq!((records(&bytes).len(), bytes.len()), (16, 740));
    assert_eq!(font_heights(&bytes), vec![-24_020]);
    assert_eq!(of_type(&bytes, 11).len(), 1, "no map record");
    assert_eq!(check_the_text_bounds(&bytes), vec![[48, 1070, 221, 2673]]);
}

/// A run above 12 pt under a see-through fill is drawn again over it in units of its own, inside the save and after
/// the clip, which is in twips.
#[test]
fn v38_text_above_12_pt_is_drawn_again_over_a_see_through_fill_in_its_units() {
    let (f, l) = v5();
    let mut t = target(2.0, 0.5);
    assert!(t.text_run(&run_at(&f, &l, Affine::translate((0.25, 0.25)), 15.0)));
    let green = Rgba { r: 0, g: 192, b: 0, a: 128 };
    t.fill(&poly(&[(0.2, 0.1), (1.0, 0.1), (1.0, 0.45), (0.2, 0.45)], true), &Paint::Solid(green), false);
    let bytes = t.finish().unwrap();
    let b = body(&bytes);
    let types: Vec<u32> = b.iter().map(|r| r.0).collect();
    let save = types.iter().position(|t| *t == 33).expect("a save");
    let restore = types.iter().position(|t| *t == 34).expect("a restore");
    assert_eq!(b[0], r!(11; 384, 96));
    // The fill's pieces are in twips: no viewport extent between the first run's end and the save.
    assert_eq!(types[8..save].iter().filter(|t| **t == 11).count(), 0);
    // After the save, the clip's records and then the map: the same five steps as the first run, with the mixed colour.
    let map = save + types[save..].iter().position(|t| *t == 11).expect("the map");
    assert!(types[save..map].contains(&67), "the clip's path is laid before the map: {types:?}");
    assert!(!types[save..map].iter().any(|t| [82, 84].contains(t)));
    assert_eq!(b[map], r!(11; 384, 96));
    assert_eq!(types[map..restore], [11, 82, 37, 24, 84, 37, 40, 11]);
    assert_eq!(b[map + 3], r!(24; 0x0000_6000u32), "(0, 96, 0)");
    let text = of_type(&bytes, 84);
    assert_eq!(text.len(), 2);
    assert_eq!(text[0].words(), text[1].words(), "the same reference point and advances");
    assert_eq!(check_the_text_map(&bytes), 2);
    // The run drawn again has the cell of the run, in device pixels.
    assert_eq!(check_the_text_bounds(&bytes), vec![[24, 8, 60, 28], [24, 8, 60, 28]]);

    let pic = read(&bytes);
    let kinds: Vec<u8> = pic.items.iter().map(|i| if matches!(i.drawn, Drawn::Text(_)) { b't' } else { b'f' }).collect();
    assert_eq!(kinds, b"tft");
    let found = text_items(&bytes);
    assert_eq!(origins(&found[0]), origins(&found[1]));
    let again = pic.items.iter().rfind(|i| matches!(i.drawn, Drawn::Text(_))).unwrap();
    let clip = &pic.clips[again.clip as usize];
    let points: Vec<[f64; 2]> = clip.parts[0]
        .path
        .segs
        .iter()
        .filter_map(|s| match s {
            diacraft_metafile::Seg::Move(p) | diacraft_metafile::Seg::Line(p) => Some([f64::from(p[0]), f64::from(p[1])]),
            _ => None,
        })
        .collect();
    let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for p in &points {
        (x0, y0, x1, y1) = (x0.min(p[0]), y0.min(p[1]), x1.max(p[0]), y1.max(p[1]));
    }
    // The fill's own path in device pixels, not twice as large.
    assert!((x0 - 19.2).abs() < 1.0e-3 && (x1 - 96.0).abs() < 1.0e-3 && (y0 - 4.8).abs() < 1.0e-3 && (y1 - 38.4).abs() < 1.0e-3, "{points:?}");
}

/// The box that decides which text a see-through fill is drawn over is in twips, however the run's units are: a 28 pt run
/// (units of four twips) is drawn again over a fill that meets it in twips, though a box left in units would miss it, and one that misses it
/// in twips is not drawn again.
#[test]
fn v38_the_run_s_box_is_in_twips() {
    let (f, l) = v5();
    // The run starts at (4320, 2160) twips, or (1080, 540) units: the second fill, in twips, lies where a box in units would.
    let again = |x0: f64, y0: f64, x1: f64, y1: f64| -> usize {
        let mut t = target(4.0, 2.0);
        assert!(t.text_run(&run_at(&f, &l, Affine::translate((3.0, 0.5)), 28.0)));
        let green = Rgba { r: 0, g: 192, b: 0, a: 128 };
        t.fill(&poly(&[(x0, y0), (x1, y0), (x1, y1), (x0, y1)], true), &Paint::Solid(green), false);
        text_items(&t.finish().unwrap()).len()
    };
    assert_eq!(again(2.9, 0.3, 3.4, 0.8), 2, "a fill over the run");
    assert_eq!(again(0.6, 1.5, 0.9, 1.75), 1, "a fill where the box of units would be");
}

/// A run of control characters alone, above 12 pt, writes nothing: no map record, no font.
#[test]
fn a_large_run_of_control_characters_writes_no_map_and_no_font() {
    let f = face("Quillsans", "A");
    let l = laid(&f, "\t\t", &[0.0, 0.5], 0.5);
    let mut t = target(2.0, 0.5);
    assert!(t.text_run(&run_at(&f, &l, Affine::translate((0.25, 0.25)), 18.0)));
    assert!(diacraft_emf::is_nothing_drawn(&t.finish().unwrap_err()));
}

// ---- Every file the recipes make holds the fuzz target's law, `crates/emf/fuzz/src/lib.rs` ----

/// A text call of the recipe: `size` picks the em, and the transform is an even scale of 100, so that the run is above 12 pt.
fn recipe_text(size: u8, x: u8, y: u8) -> [u8; 10] {
    [9, 1, size, 134, 128, 128, 134, x, y, 0]
}

/// Recipes of fills, clips, pictures, marks and text above 12 pt, in both forms of file: each holds, and above 12 pt text
/// is written in units.
#[test]
fn every_file_of_a_scene_with_large_text_holds_the_text_map() {
    let fill = [0u8, 3, 129, 129, 1, 130, 129, 1, 130, 130, 4, 1, 0, 0];
    let see_through = [0u8, 3, 129, 129, 1, 130, 129, 1, 130, 130, 4, 1, 2, 0];
    let clip = [5u8, 3, 129, 129, 1, 130, 129, 1, 130, 130, 4];
    let (pop, mark, rewind) = ([6u8], [10u8], [11u8]);
    let picture = [8u8, 1, 0, 2, 129, 128, 128, 129, 129, 129];
    let sizes = [141u8, 129, 132, 13, 140];
    let mut scaled = 0;
    for mode in [1u8, 5] {
        for (n, size) in sizes.iter().enumerate() {
            let mut r = vec![9u8, mode];
            let text = recipe_text(*size, 129, 130 - (n as u8 % 2));
            r.extend(text);
            r.extend(fill);
            r.extend(clip);
            r.extend(text);
            r.extend(picture);
            r.extend(see_through);
            r.extend(mark);
            r.extend(recipe_text(sizes[(n + 1) % sizes.len()], 129, 129));
            r.extend(rewind);
            r.extend(text);
            r.extend(see_through);
            r.extend(pop);
            r.extend(recipe_text(130, 129, 129));
            crate::fuzz::law::check(&r);
            let (bytes, _) = crate::fuzz::law::play(&r);
            if let Ok(bytes) = bytes {
                scaled += check_the_text_map(&bytes);
                check_the_text_bounds(&bytes);
            }
        }
    }
    assert!(scaled >= 20, "only {scaled} text records in units above a twip");
}

/// The same over recipes from a fixed generator, whatever they draw.
#[test]
fn every_file_of_a_generated_scene_holds_the_text_map() {
    let mut state = 0x2545_F491_4F6C_DD1Du64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let start = std::time::Instant::now();
    let mut n = 0;
    while n < 1_500 && start.elapsed() < std::time::Duration::from_secs(20) {
        let mut r = vec![9u8, if n % 2 == 0 { 1 } else { 5 }];
        for _ in 0..(next() % 12) {
            if next().is_multiple_of(2) {
                r.extend(recipe_text(next() as u8, 129, 129));
            } else {
                r.push((next() % 12) as u8);
                r.extend((0..next() % 20).map(|_| next() as u8));
            }
        }
        if let (Ok(bytes), _) = crate::fuzz::law::play(&r) {
            check_the_text_map(&bytes);
            check_the_text_bounds(&bytes);
        }
        n += 1;
    }
    assert!(n >= 100, "only {n} recipes in the time");
}
