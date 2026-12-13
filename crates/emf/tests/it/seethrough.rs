//! See-through fills over what lies under them (owner ruling, option (c); as amended): a see-through fill is cut
//! into opaque pieces, one over each opaque thing drawn before it that it covers and one over the paper, each its colour mixed over what lies
//! under it. No clip and no `EMR_ALPHABLEND` for a fill over shapes, lines and gradients: some programs drop a clipped blend. Each test reads
//! the file back with DiaCraft's own reader.

use std::sync::Arc;

use diacraft_color::Rgba;
use diacraft_emf::EmfTarget;
use diacraft_metafile::{Drawn, Paint as MPaint, Picture, Seg};
use diacraft_render::{Gradient, GradientKind, GradientStop, Paint, Pixmap, Target};
use kurbo::{Affine, BezPath, Cap, Join, Point};

use crate::support::{body, check_the_text_bounds, line, poly, read, records, target};

const ORANGE: Rgba = Rgba { r: 255, g: 145, b: 0, a: 255 };
/// The WINTEST fixture's C: green at alpha 128.
const GREEN: Rgba = Rgba { r: 0, g: 192, b: 0, a: 128 };
/// GREEN over white, over ORANGE and over black, each channel (a × c + (255 − a) × under) / 255 rounded to the nearest.
const GREEN_OVER_WHITE: [u8; 4] = [127, 223, 127, 255];
const GREEN_OVER_ORANGE: [u8; 4] = [127, 169, 0, 255];
const GREEN_OVER_BLACK: [u8; 4] = [0, 96, 0, 255];

/// A rectangle from (x0, y0) to (x1, y1) in inches.
fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> kurbo::BezPath {
    poly(&[(x0, y0), (x1, y0), (x1, y1), (x0, y1)], true)
}

/// A filled path item of the reader: its clip, its colour, its box (left, top, right, bottom, in device pixels) and its area by the shoelace
/// over its straight figures.
#[derive(Debug)]
struct Filled {
    clip: u32,
    color: [u8; 4],
    bbox: [f64; 4],
    area: f64,
}

fn filled(pic: &Picture) -> Vec<Filled> {
    let mut out = Vec::new();
    for item in &pic.items {
        let Drawn::Path(p) = &item.drawn else { continue };
        let Some(fill) = &p.fill else { continue };
        let MPaint::Solid(color) = fill.paint else { panic!("a solid fill") };
        let mut bbox = [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
        let (mut area, mut figure): (f64, Vec<[f64; 2]>) = (0.0, Vec::new());
        let close = |figure: &mut Vec<[f64; 2]>, area: &mut f64| {
            for i in 0..figure.len() {
                let (a, b) = (figure[i], figure[(i + 1) % figure.len()]);
                *area += a[0] * b[1] - b[0] * a[1];
            }
            figure.clear();
        };
        for seg in &p.path.segs {
            let q = match seg {
                Seg::Move(q) => {
                    close(&mut figure, &mut area);
                    *q
                }
                Seg::Line(q) => *q,
                Seg::Close => continue,
                other => panic!("a straight piece: {other:?}"),
            };
            let q = [f64::from(q[0]), f64::from(q[1])];
            bbox = [bbox[0].min(q[0]), bbox[1].min(q[1]), bbox[2].max(q[0]), bbox[3].max(q[1])];
            figure.push(q);
        }
        close(&mut figure, &mut area);
        out.push(Filled { clip: item.clip, color, bbox, area: (area / 2.0).abs() });
    }
    out
}

fn near_box(a: [f64; 4], b: [f64; 4]) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() < 0.01)
}

/// No record of a clip path or region or of a blend: what some programs drop. `EMR_SELECTCLIPPATH` (67), `EMR_EXTSELECTCLIPRGN` (75),
/// `EMR_EXCLUDECLIPRECT` (29) and `EMR_INTERSECTCLIPRECT` (30).
fn no_clip_and_no_blend(bytes: &[u8]) {
    let types: Vec<u32> = body(bytes).iter().map(|r| r.0).collect();
    assert!(!types.iter().any(|t| matches!(t, 29 | 30 | 67 | 75)), "a clip: {types:?}");
    assert!(!types.contains(&114), "a blend: {types:?}");
}

/// The owner's first test: a 50 % fill over an opaque shape is two pieces, one over the shape and one over the paper, each its colour mixed
/// exactly over what lies under it.
#[test]
fn a_see_through_fill_over_an_opaque_shape_is_two_pieces() {
    let mut t = target(2.0, 1.0);
    t.fill(&rect(0.25, 0.25, 1.25, 0.75), &Paint::Solid(ORANGE), false);
    t.fill(&rect(1.0, 0.3, 1.75, 0.7), &Paint::Solid(GREEN), false);
    let bytes = t.finish().unwrap();
    no_clip_and_no_blend(&bytes);
    let pic = read(&bytes);
    let f = filled(&pic);
    assert_eq!(f.len(), 3, "{f:?}");
    assert!(pic.items.iter().all(|i| i.clip == 0 && matches!(i.drawn, Drawn::Path(_))));
    assert_eq!(f[0].color, [255, 145, 0, 255]);
    // What is over the paper first, then what is over the shape.
    assert_eq!(f[1].color, GREEN_OVER_WHITE);
    assert!(near_box(f[1].bbox, [120.0, 28.8, 168.0, 67.2]), "{:?}", f[1].bbox);
    assert_eq!(f[2].color, GREEN_OVER_ORANGE);
    assert!(near_box(f[2].bbox, [96.0, 28.8, 120.0, 67.2]), "{:?}", f[2].bbox);
    // The pieces are the fill: no gap and no overlap.
    assert!((f[1].area + f[2].area - 72.0 * 38.4).abs() < 0.01, "{} + {}", f[1].area, f[2].area);
}

/// A fill over the paper only is one piece, its own path, blended over white: over nothing, and over the white paper of a page.
#[test]
fn a_see_through_fill_over_the_paper_only_is_one_piece_over_white() {
    for paper in [false, true] {
        let mut t = target(2.0, 1.0);
        if paper {
            t.fill(&rect(0.0, 0.0, 2.0, 1.0), &Paint::Solid(Rgba::WHITE), false);
        }
        // A shape elsewhere, that the fill does not reach.
        t.fill(&rect(0.05, 0.05, 0.3, 0.3), &Paint::Solid(ORANGE), false);
        t.fill(&rect(1.0, 0.3, 1.75, 0.7), &Paint::Solid(GREEN), false);
        let bytes = t.finish().unwrap();
        no_clip_and_no_blend(&bytes);
        let f = filled(&read(&bytes));
        let last = f.last().unwrap();
        assert_eq!(f.len(), if paper { 3 } else { 2 });
        assert_eq!(last.color, GREEN_OVER_WHITE);
        assert!(near_box(last.bbox, [96.0, 28.8, 168.0, 67.2]), "{:?}", last.bbox);
        // One brush of the mixed colour, one path of four corners.
        let starts = body(&bytes).iter().filter(|r| r.0 == 27).count();
        assert_eq!(starts, f.len());
    }
}

/// A fill wholly inside a shape is one piece, its own path, blended over that shape.
#[test]
fn a_see_through_fill_inside_a_shape_is_one_piece_over_it() {
    let mut t = target(2.0, 1.0);
    t.fill(&rect(0.25, 0.25, 1.75, 0.75), &Paint::Solid(ORANGE), false);
    let tri = poly(&[(0.5, 0.3), (1.5, 0.3), (1.0, 0.7)], true);
    t.fill(&tri, &Paint::Solid(GREEN), true);
    let bytes = t.finish().unwrap();
    no_clip_and_no_blend(&bytes);
    let f = filled(&read(&bytes));
    assert_eq!(f.len(), 2);
    assert_eq!(f[1].color, GREEN_OVER_ORANGE);
    assert!(near_box(f[1].bbox, [48.0, 28.8, 144.0, 67.2]), "{:?}", f[1].bbox);
    // The fill keeps its own path and rule: odd crossings.
    assert!(body(&bytes).iter().any(|r| *r == crate::r!(19; 1)));
}

/// Two overlapping see-through fills blend in drawing order: the second, over the first, is mixed over the first's own mixed colour.
#[test]
fn two_overlapping_see_through_fills_blend_in_order() {
    let mut t = target(2.0, 1.0);
    t.fill(&rect(0.25, 0.25, 1.0, 0.75), &Paint::Solid(Rgba { r: 255, g: 0, b: 0, a: 128 }), false);
    t.fill(&rect(0.75, 0.3, 1.5, 0.7), &Paint::Solid(Rgba { r: 0, g: 0, b: 255, a: 128 }), false);
    let bytes = t.finish().unwrap();
    no_clip_and_no_blend(&bytes);
    let f = filled(&read(&bytes));
    assert_eq!(f.len(), 3, "{f:?}");
    // Red at 128 over white; blue at 128 over white; blue at 128 over the first's (255, 127, 127).
    assert_eq!(f[0].color, [255, 127, 127, 255]);
    assert_eq!(f[1].color, [127, 127, 255, 255]);
    assert!(near_box(f[1].bbox, [96.0, 28.8, 144.0, 67.2]), "{:?}", f[1].bbox);
    assert_eq!(f[2].color, [127, 63, 191, 255]);
    assert!(near_box(f[2].bbox, [72.0, 28.8, 96.0, 67.2]), "{:?}", f[2].bbox);
}

/// A line under a see-through fill is mixed over too: the piece over the line is the fill's colour over the line's. The line has
/// butt caps, so it is its outline (owner ruling Q47 (a)): one `EMR_POLYGON16` of 4 points with `NULL_PEN`, which is the layer the
/// fill is cut over; the fill's two pieces are as before.
#[test]
fn a_line_under_a_see_through_fill_is_mixed_over() {
    let mut t = target(2.0, 1.0);
    t.stroke(&poly(&[(0.25, 0.5), (1.75, 0.5)], false), &line(4.0, Cap::Butt, Join::Miter), &Paint::Solid(Rgba { r: 0, g: 0, b: 0, a: 255 }));
    t.fill(&rect(1.0, 0.3, 1.5, 0.7), &Paint::Solid(GREEN), false);
    let bytes = t.finish().unwrap();
    no_clip_and_no_blend(&bytes);
    let outline: Vec<_> = body(&bytes).into_iter().filter(|r| r.0 == 86).collect();
    assert_eq!(outline, vec![crate::support::pts16(86, [360, 680, 2520, 760], &[[360, 680], [2520, 680], [2520, 760], [360, 760]])]);
    assert!(!body(&bytes).iter().any(|r| matches!(r.0, 38 | 95 | 87)), "no pen and no polyline");
    let f = filled(&read(&bytes));
    assert_eq!(f.len(), 3, "{f:?}");
    assert_eq!(f[0].color, [0, 0, 0, 255], "the line's outline");
    let f = &f[1..];
    assert_eq!(f[0].color, GREEN_OVER_WHITE, "above and below the line");
    assert_eq!(f[1].color, GREEN_OVER_BLACK, "over the line");
    // The line is 4 points (80 twips, 16/3 pixels) wide about y = 48.
    assert!(near_box(f[1].bbox, [96.0, 48.0 - 8.0 / 3.0, 144.0, 48.0 + 8.0 / 3.0]), "{:?}", f[1].bbox);
    assert!((f[0].area + f[1].area - 48.0 * 38.4).abs() < 0.05, "{} + {}", f[0].area, f[1].area);
}

/// Past the most pieces one fill may be cut into, the fill is its stopgap: one piece, its colour over white.
#[test]
fn past_the_cap_of_pieces_a_fill_is_its_colour_over_white() {
    let mut t = target(2.0, 1.0);
    let n = diacraft_emf::limits::MAX_PIECES + 6;
    for i in 0..n {
        let x = 0.05 + 0.025 * i as f64;
        t.fill(&rect(x, 0.4, x + 0.02, 0.6), &Paint::Solid(ORANGE), false);
    }
    t.fill(&rect(0.025, 0.45, 1.85, 0.55), &Paint::Solid(GREEN), false);
    let bytes = t.finish().unwrap();
    no_clip_and_no_blend(&bytes);
    let f = filled(&read(&bytes));
    assert_eq!(f.len(), n + 1);
    let last = f.last().unwrap();
    assert_eq!(last.color, GREEN_OVER_WHITE);
    assert!(near_box(last.bbox, [2.4, 43.2, 177.6, 52.8]), "{:?}", last.bbox);
}

/// A fill whose path holds more elements than one cut may take is its stopgap too, as is every see-through fill after the picture's cuts
/// are spent.
#[test]
fn a_fill_too_large_to_cut_is_its_colour_over_white() {
    let mut t = target(2.0, 1.0);
    t.fill(&rect(0.25, 0.25, 1.25, 0.75), &Paint::Solid(ORANGE), false);
    let k = diacraft_emf::limits::MAX_CUT_ELEMENTS + 10;
    let pts: Vec<(f64, f64)> = (0..k)
        .map(|i| {
            let a = std::f64::consts::TAU * i as f64 / k as f64;
            (1.0 + 0.3 * a.cos(), 0.5 + 0.3 * a.sin())
        })
        .collect();
    t.fill(&poly(&pts, true), &Paint::Solid(GREEN), false);
    let bytes = t.finish().unwrap();
    no_clip_and_no_blend(&bytes);
    let f = filled(&read(&bytes));
    assert_eq!(f.len(), 2);
    assert_eq!(f[1].color, GREEN_OVER_WHITE);
}

/// A see-through fill over an opaque gradient: the piece over it is a gradient of the fill's colour over each of its stops, in bands under
/// the piece's clip as every gradient is, and no blend.
#[test]
fn a_see_through_fill_over_a_gradient_is_a_gradient_of_the_mixed_colours() {
    let mut t = target(1.0, 1.0);
    let g = Gradient {
        kind: GradientKind::Linear { start: Point::new(0.0, 0.5), end: Point::new(1.0, 0.5) },
        stops: vec![GradientStop { offset: 0.0, color: Rgba { r: 0, g: 0, b: 0, a: 255 } }, GradientStop { offset: 1.0, color: Rgba::WHITE }],
    };
    t.fill(&rect(0.0, 0.0, 1.0, 1.0), &Paint::Gradient(g), false);
    t.fill(&rect(0.5, 0.25, 1.0, 0.75), &Paint::Solid(GREEN), false);
    let bytes = t.finish().unwrap();
    assert!(!body(&bytes).iter().any(|r| r.0 == 114), "no blend");
    let pic = read(&bytes);
    let first = pic.items[0].clip;
    let f = filled(&pic);
    let over: Vec<&Filled> = f.iter().filter(|i| i.clip != first).collect();
    assert!(over.len() >= 16, "{}", over.len());
    for b in &over {
        assert_ne!(b.clip, 0);
        // Between GREEN over black, (0, 96, 0), and GREEN over white, (127, 223, 127): red and blue alike, green 96 more.
        let [r, g, bl, a] = b.color;
        assert!(a == 255 && r.abs_diff(bl) <= 1 && (i32::from(g) - i32::from(r) - 96).abs() <= 1, "{:?}", b.color);
    }
    // The bands get lighter to the right, as the gradient under them.
    assert!(over.first().unwrap().color[0] < over.last().unwrap().color[0]);
}

/// Text under a see-through fill is drawn again over it, clipped to the fill, in its colour mixed with the fill's: a label under a
/// see-through shape stays legible.
#[test]
fn text_under_a_see_through_fill_is_drawn_again_over_it() {
    let (face, laid) = crate::text::v5();
    let mut t = target(2.0, 0.5);
    assert!(t.text_run(&crate::text::run(&face, &laid, Affine::translate((0.25, 0.25)))));
    t.fill(&rect(0.2, 0.1, 1.0, 0.45), &Paint::Solid(GREEN), false);
    let bytes = t.finish().unwrap();
    assert!(!body(&bytes).iter().any(|r| r.0 == 114), "no blend");
    let pic = read(&bytes);
    let texts: Vec<(u32, [u8; 4], &str)> =
        pic.items.iter().filter_map(|i| if let Drawn::Text(x) = &i.drawn { Some((i.clip, x.color, x.text.as_str())) } else { None }).collect();
    assert_eq!(texts.len(), 2, "{texts:?}");
    assert_eq!(texts[0], (0, [0, 0, 0, 255], "Abç✓"));
    assert_ne!(texts[1].0, 0, "clipped to the fill");
    assert_eq!((texts[1].1, texts[1].2), (GREEN_OVER_BLACK, "Abç✓"));
    let f = filled(&pic);
    assert_eq!(f.len(), 1);
    assert_eq!((f[0].clip, f[0].color), (0, GREEN_OVER_WHITE));
    // The order: the text, the fill, the text again.
    let kinds: Vec<u8> = pic.items.iter().map(|i| if matches!(i.drawn, Drawn::Text(_)) { b't' } else { b'f' }).collect();
    assert_eq!(kinds, b"tft");
    // The run and the run drawn again have the run's cell in device pixels.
    assert_eq!(check_the_text_bounds(&bytes), vec![[24, 11, 60, 28]; 2]);
}

/// A picture cannot be mixed over in vector: the piece of a see-through fill over a picture keeps the clip and blended pixel, and
/// only that piece. The rest is mixed over what lies under it.
#[test]
fn the_piece_over_a_picture_is_blended() {
    let mut px = Pixmap::new(2, 1);
    px.data_as_u8_slice_mut().copy_from_slice(&[255, 0, 0, 255, 0, 0, 255, 255]);
    let mut t = target(1.0, 1.0);
    t.image(&Arc::new(px), Affine::new([0.25, 0.0, 0.0, -0.25, 0.25, 0.5]));
    t.fill(&rect(0.5, 0.3, 0.9, 0.45), &Paint::Solid(GREEN), false);
    let bytes = t.finish().unwrap();
    let pic = read(&bytes);
    let f = filled(&pic);
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!((f[0].clip, f[0].color), (0, GREEN_OVER_WHITE));
    assert!(near_box(f[0].bbox, [72.0, 52.8, 86.4, 67.2]), "{:?}", f[0].bbox);
    let blends: Vec<&diacraft_metafile::Item> = pic.items.iter().skip(1).filter(|i| matches!(i.drawn, Drawn::Bitmap(_))).collect();
    assert_eq!(blends.len(), 1);
    assert_ne!(blends[0].clip, 0, "the blend is clipped to the piece over the picture");
    assert_eq!(records(&bytes).iter().filter(|r| r.ty == 114).count(), 1);
}

/// A see-through gradient over an opaque shape: each band is a see-through fill, cut over the shape, with no blend.
#[test]
fn a_see_through_gradient_over_a_shape_is_mixed_band_by_band() {
    let mut t = target(1.0, 1.0);
    t.fill(&rect(0.0, 0.0, 0.5, 1.0), &Paint::Solid(ORANGE), false);
    let g = Gradient {
        kind: GradientKind::Linear { start: Point::new(0.0, 0.5), end: Point::new(1.0, 0.5) },
        stops: vec![
            GradientStop { offset: 0.0, color: Rgba { r: 255, g: 0, b: 0, a: 128 } },
            GradientStop { offset: 1.0, color: Rgba { r: 0, g: 0, b: 255, a: 128 } },
        ],
    };
    t.fill(&rect(0.0, 0.25, 1.0, 0.75), &Paint::Gradient(g), false);
    let bytes = t.finish().unwrap();
    assert!(!body(&bytes).iter().any(|r| r.0 == 114), "no blend");
    let pic = read(&bytes);
    assert!(pic.items.iter().all(|i| matches!(i.drawn, Drawn::Path(_))));
    let f = filled(&pic);
    // Left of the shape's edge the bands lie over orange (green 145 under them, mixed to 72), right of it over white (green 127).
    let over_orange = f.iter().skip(1).filter(|b| b.bbox[2] <= 48.01).count();
    let over_white = f.iter().skip(1).filter(|b| b.bbox[0] >= 47.99).count();
    assert!(over_orange >= 8 && over_white >= 8, "{over_orange} {over_white}");
    for b in f.iter().skip(1) {
        let want = if b.bbox[2] <= 48.01 { 72 } else { 127 };
        if b.bbox[2] <= 48.01 || b.bbox[0] >= 47.99 {
            assert_eq!(b.color[1], want, "{b:?}");
        }
    }
}

// ---- Text a cover hides (amended): a run that opaque shapes drawn after it cover is not drawn again ----

/// Blue at alpha 128.
const BLUE: Rgba = Rgba { r: 0, g: 0, b: 255, a: 128 };
/// BLUE over white, over GREEN's mix over white and over black.
const BLUE_OVER_WHITE: [u8; 4] = [127, 127, 255, 255];
const BLUE_OVER_GREEN_ON_WHITE: [u8; 4] = [63, 111, 191, 255];
const BLUE_OVER_BLACK: [u8; 4] = [0, 0, 128, 255];
const BLACK: [u8; 4] = [0, 0, 0, 255];

/// A writer of 2 in by 0.5 in with the four letters of the text vectors written at (0.25, 0.25), and then `more` drawn.
fn after_a_run(more: impl FnOnce(&mut EmfTarget)) -> Vec<u8> {
    let (face, laid) = crate::text::v5();
    let mut t = target(2.0, 0.5);
    assert!(t.text_run(&crate::text::run(&face, &laid, Affine::translate((0.25, 0.25)))));
    more(&mut t);
    t.finish().unwrap()
}

fn solid(t: &mut EmfTarget, p: &BezPath, c: Rgba) {
    t.fill(p, &Paint::Solid(c), false);
}

/// `t` a text item, `f` a filled path, `b` a bitmap, in drawing order.
fn kinds(pic: &Picture) -> String {
    pic.items
        .iter()
        .map(|i| match i.drawn {
            Drawn::Text(_) => 't',
            Drawn::Path(_) => 'f',
            Drawn::Bitmap(_) => 'b',
        })
        .collect()
}

/// Each text item's clip and colour.
fn texts(pic: &Picture) -> Vec<(u32, [u8; 4])> {
    pic.items.iter().filter_map(|i| if let Drawn::Text(x) = &i.drawn { Some((i.clip, x.color)) } else { None }).collect()
}

/// How many records of type `ty` come after the file's first `EMR_EXTTEXTOUTW`, the run's own.
fn after_the_run_s_record(bytes: &[u8], ty: u32) -> usize {
    let types: Vec<u32> = body(bytes).iter().map(|r| r.0).collect();
    let run = types.iter().position(|&t| t == 84).expect("the run's own text record");
    types[run + 1..].iter().filter(|&&t| t == ty).count()
}

/// The run is hidden: one text item, the run's own in black, and no save, clip path or text record after it.
fn hidden(bytes: &[u8]) {
    let pic = read(bytes);
    assert_eq!(texts(&pic), vec![(0, BLACK)], "{}", kinds(&pic));
    for ty in [33, 67, 84] {
        assert_eq!(after_the_run_s_record(bytes, ty), 0, "record {ty} after the run");
    }
}

/// How many text items follow the run's own: the times it is drawn again.
fn again(bytes: &[u8]) -> usize {
    texts(&read(bytes)).len().saturating_sub(1)
}

/// A: an opaque shape drawn after the run holds its band, so the see-through fill over both does not draw it again.
#[test]
fn a_run_under_an_opaque_shape_is_not_drawn_again() {
    let bytes = after_a_run(|t| {
        solid(t, &rect(0.1, 0.05, 0.75, 0.45), ORANGE);
        solid(t, &rect(0.2, 0.1, 1.0, 0.45), GREEN);
    });
    hidden(&bytes);
    assert_eq!(check_the_text_bounds(&bytes), vec![[24, 11, 60, 28]]);
    let pic = read(&bytes);
    assert_eq!(kinds(&pic), "tfff");
    assert!(pic.items.iter().all(|i| i.clip == 0));
    let f = filled(&pic);
    assert_eq!(f[0].color, [255, 145, 0, 255]);
    assert!(near_box(f[0].bbox, [9.6, 4.8, 72.0, 43.2]), "{:?}", f[0].bbox);
    assert_eq!(f[1].color, GREEN_OVER_WHITE);
    assert!(near_box(f[1].bbox, [72.0, 4.8, 96.0, 38.4]), "{:?}", f[1].bbox);
    assert_eq!(f[2].color, GREEN_OVER_ORANGE);
    assert!(near_box(f[2].bbox, [19.2, 4.8, 72.0, 38.4]), "{:?}", f[2].bbox);
}

/// B: a shape that holds only part of the band: the run is drawn again, whole, under the fill's path.
#[test]
fn a_run_partly_under_a_shape_is_drawn_again() {
    let bytes = after_a_run(|t| {
        solid(t, &rect(0.1, 0.05, 0.5, 0.45), ORANGE);
        solid(t, &rect(0.2, 0.1, 1.0, 0.45), GREEN);
    });
    assert_eq!(check_the_text_bounds(&bytes), vec![[24, 11, 60, 28]; 2]);
    let pic = read(&bytes);
    assert_eq!(kinds(&pic), "tffft");
    let t = texts(&pic);
    assert_eq!(t[0], (0, BLACK));
    assert_ne!(t[1].0, 0, "clipped to the fill");
    assert_eq!(t[1].1, GREEN_OVER_BLACK);
    let placements: Vec<_> = pic.items.iter().filter_map(|i| if let Drawn::Text(x) = &i.drawn { Some(&x.placement) } else { None }).collect();
    assert_eq!(placements[0], placements[1], "the same origins");
    let f = filled(&pic);
    assert!(near_box(f[1].bbox, [48.0, 4.8, 96.0, 38.4]), "{:?}", f[1].bbox);
    assert!(near_box(f[2].bbox, [19.2, 4.8, 48.0, 38.4]), "{:?}", f[2].bbox);
}

/// C: a shape drawn before the run is no cover, since the run is drawn over it.
#[test]
fn a_shape_drawn_before_the_run_is_no_cover() {
    let (face, laid) = crate::text::v5();
    let mut t = target(2.0, 0.5);
    solid(&mut t, &rect(0.1, 0.05, 0.75, 0.45), ORANGE);
    assert!(t.text_run(&crate::text::run(&face, &laid, Affine::translate((0.25, 0.25)))));
    solid(&mut t, &rect(0.2, 0.1, 1.0, 0.45), GREEN);
    let pic = read(&t.finish().unwrap());
    assert_eq!(kinds(&pic), "ftfft");
    let got = texts(&pic);
    assert_eq!(got.len(), 2);
    assert_ne!(got[1].0, 0);
    assert_eq!(got[1].1, GREEN_OVER_BLACK);
}

/// A: covers count together: two shapes side by side, each holding part of the band, hide the run.
#[test]
fn two_shapes_side_by_side_hide_the_run_together() {
    let bytes = after_a_run(|t| {
        solid(t, &rect(0.1, 0.05, 0.4, 0.45), ORANGE);
        solid(t, &rect(0.4, 0.05, 0.75, 0.45), ORANGE);
        solid(t, &rect(0.2, 0.1, 1.0, 0.45), GREEN);
    });
    hidden(&bytes);
    assert_eq!(check_the_text_bounds(&bytes), vec![[24, 11, 60, 28]]);
    let pic = read(&bytes);
    assert_eq!(kinds(&pic), "tfffff");
    let f = filled(&pic);
    let pieces = &f[2..];
    assert_eq!(pieces[0].color, GREEN_OVER_WHITE);
    assert!(near_box(pieces[0].bbox, [72.0, 4.8, 96.0, 38.4]), "{:?}", pieces[0].bbox);
    assert_eq!(pieces[1].color, GREEN_OVER_ORANGE);
    assert!(near_box(pieces[1].bbox, [19.2, 4.8, 38.4, 38.4]), "{:?}", pieces[1].bbox);
    assert_eq!(pieces[2].color, GREEN_OVER_ORANGE);
    assert!(near_box(pieces[2].bbox, [38.4, 4.8, 72.0, 38.4]), "{:?}", pieces[2].bbox);
}

/// B: a see-through fill is no cover, since the text under it was drawn again over it and still shows.
#[test]
fn a_see_through_fill_is_no_cover() {
    let bytes = after_a_run(|t| {
        solid(t, &rect(0.1, 0.05, 0.75, 0.45), GREEN);
        solid(t, &rect(0.2, 0.1, 1.0, 0.45), BLUE);
    });
    assert_eq!(check_the_text_bounds(&bytes), vec![[24, 11, 60, 28]; 3]);
    let pic = read(&bytes);
    assert_eq!(kinds(&pic), "tftfft");
    let t = texts(&pic);
    assert_eq!(t.len(), 3);
    assert_eq!(t[0], (0, BLACK));
    assert_eq!(t[1].1, GREEN_OVER_BLACK);
    assert_eq!(t[2].1, BLUE_OVER_BLACK);
    assert!(t[1].0 != 0 && t[2].0 != 0);
    let f = filled(&pic);
    assert_eq!(f[0].color, GREEN_OVER_WHITE);
    assert!(near_box(f[0].bbox, [9.6, 4.8, 72.0, 43.2]), "{:?}", f[0].bbox);
    assert_eq!(f[1].color, BLUE_OVER_WHITE);
    assert!(near_box(f[1].bbox, [72.0, 4.8, 96.0, 38.4]), "{:?}", f[1].bbox);
    assert_eq!(f[2].color, BLUE_OVER_GREEN_ON_WHITE);
    assert!(near_box(f[2].bbox, [19.2, 4.8, 72.0, 38.4]), "{:?}", f[2].bbox);
}

/// The band a cover must hold is in twips, whatever the run's units: a 28 pt run (units of four twips) from (4320, 2160)
/// twips under a shape that holds its band in twips is hidden, and one under a shape that holds only where a band left in units would lie is
/// drawn again.
#[test]
fn the_band_of_a_run_above_12_pt_is_in_twips() {
    let (face, laid) = crate::text::v5();
    let drawn = |cover: BezPath| -> usize {
        let mut t = target(4.0, 2.0);
        assert!(t.text_run(&crate::text::run_at(&face, &laid, Affine::translate((3.0, 0.5)), 28.0)));
        solid(&mut t, &cover, ORANGE);
        solid(&mut t, &rect(2.4, 0.1, 3.9, 1.3), GREEN);
        texts(&read(&t.finish().unwrap())).len()
    };
    // The band in twips: x 4040 to 5132, y 1600 to 2720; the shape holds x 3600 to 5760 and y 1152 to 2880.
    assert_eq!(drawn(rect(2.5, 0.0, 4.0, 1.2)), 1, "hidden");
    // Where the band would lie in units of four twips, x 1010 to 1283 and y 400 to 680 twips: no cover of the run.
    assert_eq!(drawn(rect(0.5, 1.4, 1.0, 1.8)), 2, "drawn again");
}

/// A writer of 2 in square with the four letters turned a quarter counterclockwise from (1.0, 0.5), then `O` on `cover` and the see-through
/// fill over both.
fn after_a_turned_run(cover: BezPath) -> Vec<u8> {
    let (face, laid) = crate::text::v5();
    let mut t = target(2.0, 2.0);
    let turn = Affine::translate((1.0, 0.5)) * Affine::rotate(std::f64::consts::FRAC_PI_2);
    assert!(t.text_run(&crate::text::run(&face, &laid, turn)));
    solid(&mut t, &cover, ORANGE);
    solid(&mut t, &rect(0.8, 0.4, 1.2, 1.0), GREEN);
    t.finish().unwrap()
}

/// C: a turned run's band turns with it, up the page from the reference point. The second shape holds the band only if it ran
/// down the page, and the first only if it ran up.
#[test]
fn a_turned_run_is_covered_along_its_own_baseline() {
    hidden(&after_a_turned_run(rect(0.75, 0.35, 1.25, 1.05)));
    let bytes = after_a_turned_run(rect(0.75, 0.0, 1.25, 0.9));
    // The turned run and its redraw have the cell up the page from (1440, 2160) twips.
    assert_eq!(check_the_text_bounds(&bytes), vec![[83, 108, 100, 144]; 2]);
    let pic = read(&bytes);
    let t = texts(&pic);
    assert_eq!(t.len(), 2, "{}", kinds(&pic));
    assert_ne!(t[1].0, 0);
    assert_eq!(t[1].1, GREEN_OVER_BLACK);
}

/// One way of drawing something over the run.
type Draw<'a> = Box<dyn Fn(&mut EmfTarget) + 'a>;

/// The other things the walk draws opaque hide a run as a shape does: a line by its pen, a line as its outline, an opaque gradient, and a
/// fill held for its line.
#[test]
fn an_opaque_line_outline_gradient_and_filled_outline_hide_the_run() {
    let across = poly(&[(0.1, 0.25), (0.75, 0.25)], false);
    let black = Paint::Solid(Rgba { r: 0, g: 0, b: 0, a: 255 });
    let g = Gradient {
        kind: GradientKind::Linear { start: Point::new(0.1, 0.25), end: Point::new(0.75, 0.25) },
        stops: vec![GradientStop { offset: 0.0, color: ORANGE }, GradientStop { offset: 1.0, color: Rgba::WHITE }],
    };
    let draws: [(&str, Draw<'_>); 4] = [
        ("a pen line", Box::new(|t| t.stroke(&across, &line(30.0, Cap::Round, Join::Round), &black))),
        ("an outline", Box::new(|t| t.stroke(&across, &line(30.0, Cap::Butt, Join::Miter), &black))),
        ("a gradient", Box::new(|t| t.fill(&rect(0.1, 0.05, 0.75, 0.45), &Paint::Gradient(g.clone()), false))),
        (
            "a fill with its line",
            Box::new(|t| {
                let r = rect(0.1, 0.05, 0.75, 0.45);
                solid(t, &r, ORANGE);
                t.stroke(&r, &line(1.0, Cap::Round, Join::Round), &black);
            }),
        ),
    ];
    for (what, draw) in &draws {
        let bytes = after_a_run(|t| {
            draw(t);
            solid(t, &rect(0.2, 0.1, 1.0, 0.45), GREEN);
        });
        assert_eq!(again(&bytes), 0, "{what} hides the run");
    }
}

/// A see-through line is pieces, and a picture may have see-through pixels: neither hides a run.
#[test]
fn a_see_through_line_and_a_picture_hide_nothing() {
    let across = poly(&[(0.1, 0.25), (0.75, 0.25)], false);
    let clear_black = Paint::Solid(Rgba { r: 0, g: 0, b: 0, a: 128 });
    let bytes = after_a_run(|t| {
        t.stroke(&across, &line(30.0, Cap::Butt, Join::Miter), &clear_black);
        solid(t, &rect(0.2, 0.1, 1.0, 0.45), GREEN);
    });
    assert_eq!(again(&bytes), 2, "drawn again over the line and over the fill");

    let mut px = Pixmap::new(1, 1);
    px.data_as_u8_slice_mut().copy_from_slice(&[255, 0, 0, 255]);
    let bytes = after_a_run(|t| {
        // The picture's one pixel over the whole band: (0.1, 0.05) to (0.75, 0.45).
        t.image(&Arc::new(px), Affine::new([0.65, 0.0, 0.0, -0.4, 0.1, 0.45]));
        solid(t, &rect(0.2, 0.1, 1.0, 0.45), GREEN);
    });
    assert_eq!(again(&bytes), 1);
}

/// The pieces of a see-through fill are no cover whatever they show: a piece over a gradient (a gradient kept whole, opaque, as the walk's own
/// are), and a band of a see-through gradient that happens to be opaque.
#[test]
fn a_piece_over_a_gradient_and_a_see_through_gradient_s_bands_hide_nothing() {
    let black_to_white = Gradient {
        kind: GradientKind::Linear { start: Point::new(0.0, 0.25), end: Point::new(2.0, 0.25) },
        stops: vec![GradientStop { offset: 0.0, color: Rgba { r: 0, g: 0, b: 0, a: 255 } }, GradientStop { offset: 1.0, color: Rgba::WHITE }],
    };
    let (face, laid) = crate::text::v5();
    let mut t = target(2.0, 0.5);
    t.fill(&rect(0.0, 0.0, 2.0, 0.5), &Paint::Gradient(black_to_white), false);
    assert!(t.text_run(&crate::text::run(&face, &laid, Affine::translate((0.25, 0.25)))));
    solid(&mut t, &rect(0.1, 0.05, 0.75, 0.45), GREEN);
    solid(&mut t, &rect(0.2, 0.1, 1.0, 0.45), BLUE);
    assert_eq!(again(&t.finish().unwrap()), 2, "the piece over the gradient is no cover");

    // Opaque left of 0.8 in, which is all of the band, and see-through to the right of it.
    let pad_is_opaque = Gradient {
        kind: GradientKind::Linear { start: Point::new(0.8, 0.25), end: Point::new(1.5, 0.25) },
        stops: vec![
            GradientStop { offset: 0.0, color: Rgba { r: 0, g: 0, b: 0, a: 255 } },
            GradientStop { offset: 1.0, color: Rgba { r: 0, g: 0, b: 0, a: 128 } },
        ],
    };
    let bytes = after_a_run(|t| {
        t.fill(&rect(0.0, 0.0, 1.5, 0.5), &Paint::Gradient(pad_is_opaque), false);
        solid(t, &rect(0.2, 0.1, 1.0, 0.45), GREEN);
    });
    assert_eq!(again(&bytes), 1, "the opaque band is no cover");
}

/// A cover is only what its clips leave of it, and a run found partly covered is tested again when another shape comes over it: once hidden it
/// stays hidden for every later fill.
#[test]
fn covers_are_cut_by_their_clips_and_later_shapes_finish_the_job() {
    let bytes = after_a_run(|t| {
        t.push_clip(&rect(0.1, 0.05, 0.4, 0.45));
        solid(t, &rect(0.1, 0.05, 0.75, 0.45), ORANGE);
        t.pop_clip();
        solid(t, &rect(0.2, 0.1, 1.0, 0.45), GREEN);
    });
    assert_eq!(again(&bytes), 1, "the clip leaves the band's right part");

    let bytes = after_a_run(|t| {
        solid(t, &rect(0.1, 0.05, 0.5, 0.45), ORANGE);
        solid(t, &rect(0.2, 0.1, 1.0, 0.45), GREEN);
        solid(t, &rect(0.4, 0.05, 0.75, 0.45), ORANGE);
        solid(t, &rect(0.2, 0.1, 1.0, 0.45), GREEN);
        solid(t, &rect(0.25, 0.1, 0.9, 0.4), BLUE);
    });
    assert_eq!(again(&bytes), 1, "drawn again over the first fill only");
}

/// What follows from hiding: a see-through fill under which every run is hidden has nothing to draw again, so a fill of one piece waits for
/// its line as an opaque fill does, and the two are one item.
#[test]
fn a_fill_of_one_piece_over_hidden_runs_waits_for_its_line() {
    let inner = rect(0.2, 0.1, 0.7, 0.4);
    let bytes = after_a_run(|t| {
        solid(t, &rect(0.1, 0.05, 0.75, 0.45), ORANGE);
        solid(t, &inner, GREEN);
        t.stroke(&inner, &line(1.0, Cap::Round, Join::Round), &Paint::Solid(Rgba { r: 0, g: 0, b: 0, a: 255 }));
    });
    hidden(&bytes);
    let pic = read(&bytes);
    assert_eq!(kinds(&pic), "tff");
    let f = filled(&pic);
    assert_eq!((f[1].clip, f[1].color), (0, GREEN_OVER_ORANGE));
    // Only the shape's own fill is a path bracket: the mixed fill and its line are one polygon record.
    assert_eq!(body(&bytes).iter().filter(|r| r.0 == 62).count(), 1);
}
