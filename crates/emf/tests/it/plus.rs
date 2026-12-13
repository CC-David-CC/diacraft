//! EMF+ Dual (section I, as commit 5 has it: the reference app's start, frames, units and clip reset, and text
//! in GetDC sections). The writer is called with `dual` on, its bytes held to the vectors' records, then read back with DiaCraft's own reader,
//! which plays the EMF+ half of a Dual file: never its fallback. The GDI half is read too, with the comments dropped.

use std::sync::Arc;

use diacraft_color::Rgba;
use diacraft_emf::{EmfArea, EmfOptions, EmfTarget, ExportError};
use diacraft_metafile::{Detail, Drawn, Image, Kind, Picture, Seg};
use diacraft_render::{Paint, Pixmap, Target};
use kurbo::{Affine, Cap, Join};

use crate::r;
use crate::support::{check_the_text_bounds, check_the_text_map, gdi_half, line, poly, read, records, target_dual};

const RED: Rgba = Rgba { r: 255, g: 0, b: 0, a: 255 };
const BLACK: Rgba = Rgba { r: 0, g: 0, b: 0, a: 255 };
const BLUE: Rgba = Rgba { r: 0, g: 0, b: 255, a: 255 };
const VERSION: u32 = 0xDBC0_1002;
const ID: u32 = 0x2B46_4D45;

/// The identity, the inch and the EMU world transforms.
const I: [f32; 6] = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
const IN: [f32; 6] = [96.0, 0.0, 0.0, 96.0, 0.0, 0.0];
fn emu() -> [f32; 6] {
    let k = (96.0 / 914_400.0) as f32;
    [k, 0.0, 0.0, k, 0.0, 0.0]
}

/// The index of the first record after the start: the header, the EMF+ header, the prologue, the settings and the first section.
const FIRST: usize = 14;

/// An EMF+ record: type and flags, size, data size, then the data words.
fn prec(ty: u32, flags: u32, data: &[u32]) -> Vec<u32> {
    let n = data.len() as u32 * 4;
    [vec![ty | (flags << 16), 12 + n, n], data.to_vec()].concat()
}

/// A comment of the EMF+ records given.
fn comment(records: &[Vec<u32>]) -> Vec<u32> {
    let body: Vec<u32> = records.concat();
    let n = body.len() as u32 * 4;
    [vec![70, 16 + n, 4 + n, ID], body].concat()
}

fn swt(m: &[f32; 6]) -> Vec<u32> {
    prec(0x402A, 0, &m.map(f32::to_bits))
}

/// The opening of an item's frame: `Save` k, the text hint, anti-aliasing, the interpolation mode and the world transform.
fn open(k: u32, m: &[f32; 6]) -> Vec<u32> {
    [prec(0x4025, 0, &[k]), prec(0x401F, 3, &[]), prec(0x401E, 9, &[]), prec(0x4021, 7, &[]), swt(m)].concat()
}

/// The close of an item's frame: the identity twice and `Restore` k.
fn close(k: u32) -> Vec<u32> {
    [swt(&I), swt(&I), prec(0x4026, 0, &[k])].concat()
}

/// The end's comment: the close of the item open, the clip reset to the infinite region, and the EMF+ end.
fn end(k: Option<u32>) -> Vec<u32> {
    let mut v = Vec::new();
    if let Some(k) = k {
        v.push(close(k));
    }
    v.push(prec(0x4008, 0x0402, &[VERSION, 0, 0x1000_0003]));
    v.push(prec(0x4034, 0x0002, &[]));
    v.push(prec(0x4002, 0, &[]));
    comment(&v)
}

/// A path object in `id` of float points and their types.
fn path_rec(id: u32, pts: &[(f32, f32)], types: &[u8]) -> Vec<u32> {
    let mut data = vec![VERSION, pts.len() as u32, 0];
    for p in pts {
        data.push(p.0.to_bits());
        data.push(p.1.to_bits());
    }
    let mut t = types.to_vec();
    t.resize(types.len().next_multiple_of(4), 0);
    data.extend(t.as_chunks::<4>().0.iter().map(|c| u32::from_le_bytes(*c)));
    prec(0x4008, 0x0300 | id, &data)
}

/// A pen object in id 1: width, caps (left out when both flat), join, the mitre limit when given, `LineStyle` 5 and the
/// dash cap (left out when flat) of a dashed pen, `DashOffset` 0, the dash lengths, and the colour.
fn pen_rec(width: f32, caps: (i32, i32), join: i32, miter: Option<f32>, dashes: Option<(i32, &[f32])>, argb: u32) -> Vec<u32> {
    let mut flags = 0x88;
    let both_flat = caps == (0, 0);
    if !both_flat {
        flags |= 0x06;
    }
    if miter.is_some() {
        flags |= 0x10;
    }
    if let Some((cap, _)) = dashes {
        flags |= 0x120;
        if cap != 0 {
            flags |= 0x40;
        }
    }
    let mut data = vec![VERSION, 0, flags, 0, width.to_bits()];
    if !both_flat {
        data.extend([caps.0 as u32, caps.1 as u32]);
    }
    data.push(join as u32);
    if let Some(m) = miter {
        data.push(m.to_bits());
    }
    if let Some((cap, _)) = dashes {
        data.push(5);
        if cap != 0 {
            data.push(cap as u32);
        }
    }
    data.push(0f32.to_bits());
    if let Some((_, lengths)) = dashes {
        data.push(lengths.len() as u32);
        data.extend(lengths.iter().map(|l| l.to_bits()));
    }
    data.extend([VERSION, 0, argb]);
    prec(0x4008, 0x0201, &data)
}

fn fill_rec(argb: u32) -> Vec<u32> {
    prec(0x4014, 0x8000, &[argb])
}

fn draw_rec() -> Vec<u32> {
    prec(0x4015, 0, &[1])
}

/// Twips in inches, as an `f32`.
fn inch(twips: f64) -> f32 {
    (twips / 1440.0) as f32
}

/// The words of every record, type and size first.
fn words(bytes: &[u8]) -> Vec<Vec<u32>> {
    records(bytes)
        .iter()
        .map(|r| {
            let mut w = vec![r.ty, r.body.len() as u32 + 8];
            w.extend(r.words());
            w
        })
        .collect()
}

/// The 8 prologue records of for `w` by `h` pixels, as (type, words).
fn prologue(w: u32, h: u32) -> Vec<(u32, Vec<u32>)> {
    vec![r!(17; 8), r!(9; 15 * w, 15 * h), r!(10; 0, 0), r!(11; w, h), r!(12; 0, 0), r!(18; 1), r!(22; 0x18), r!(21; 3)]
}

/// The records from `from` on, as (type, words) without the size.
fn tail(bytes: &[u8], from: usize) -> Vec<(u32, Vec<u32>)> {
    records(bytes).iter().skip(from).map(|r| (r.ty, r.words())).collect()
}

/// The start of for `w` by `h` pixels at `dpi`: the EMF+ header, the prologue, the settings comment ending in `GetDC`, and the first
/// section (a save, the clip reset, the restore): 14 records, 456 bytes with the EMF header.
fn check_start(bytes: &[u8], w: u32, h: u32, dpi: u32) {
    let ws = words(bytes);
    assert_eq!(ws[1], [70, 44, 32, ID, 0x0001_4001, 28, 16, VERSION, 1, dpi, dpi], "the EMF+ header alone");
    assert_eq!(tail(bytes, 2)[..8], prologue(w, h)[..]);
    let settings = comment(&[
        prec(0x4030, 2, &[1f32.to_bits()]),
        prec(0x4022, 4, &[]),
        swt(&I),
        prec(0x4032, 0x0100, &[0, 0, (w as f32).to_bits(), (h as f32).to_bits()]),
        swt(&I),
        prec(0x4004, 0, &[]),
    ]);
    assert_eq!(ws[10], settings);
    assert_eq!(ws[10][1], 156);
    assert_eq!(tail(bytes, 11)[..3], [r!(33), r!(75; 0, 5), r!(34; -1)]);
    let start: usize = records(bytes)[..FIRST].iter().map(|r| r.body.len() + 8).sum();
    assert_eq!(start, 456);
}

/// The reader's picture of a Dual file: its EMF+ half, with nothing left out and no fallback.
fn read_plus(bytes: &[u8]) -> Picture {
    let pic = read(bytes);
    assert_eq!(pic.kind, Kind::EmfPlus, "the EMF+ half drew it");
    assert_eq!(pic.report.count(Detail::GdiFallback), 0, "{:?}", pic.report.entries());
    assert!(pic.report.is_empty(), "{:?}", pic.report.entries());
    pic
}

/// An EMF+ record that does not advance past its header is refused, not walked for ever.
#[test]
#[should_panic(expected = "does not advance past its 12-byte header")]
fn plus_records_refuse_a_record_that_does_not_advance() {
    let mut bytes = Vec::new();
    for _ in 0..FIRST {
        bytes.extend_from_slice(&1u32.to_le_bytes());
        bytes.extend_from_slice(&8u32.to_le_bytes());
    }
    let body = [4u32, ID, 0x4025, 0, 0];
    bytes.extend_from_slice(&70u32.to_le_bytes());
    bytes.extend_from_slice(&(8 + (body.len() * 4) as u32).to_le_bytes());
    for word in body {
        bytes.extend_from_slice(&word.to_le_bytes());
    }
    let _ = plus_records(&bytes);
}

/// The EMF+ records of every comment after the start, one list for each comment: (type, flags, data bytes).
fn plus_records(bytes: &[u8]) -> Vec<Vec<(u16, u16, Vec<u8>)>> {
    let mut out = Vec::new();
    for r in records(bytes).iter().skip(FIRST).filter(|r| r.ty == 70) {
        let mut list = Vec::new();
        let mut p = 8;
        while p < r.body.len() {
            let ty = u16::from_le_bytes([r.body[p], r.body[p + 1]]);
            let flags = u16::from_le_bytes([r.body[p + 2], r.body[p + 3]]);
            let size = u32::from_le_bytes(r.body[p + 4..p + 8].try_into().unwrap()) as usize;
            let data = u32::from_le_bytes(r.body[p + 8..p + 12].try_into().unwrap()) as usize;
            assert!(size >= 12, "EMF+ record 0x{ty:04X} at {p}: size {size} does not advance past its 12-byte header");
            let end = p.checked_add(size);
            assert!(
                end.is_some_and(|end| end <= r.body.len()),
                "EMF+ record 0x{ty:04X} at {p}: size {size} ends past the comment's {} bytes",
                r.body.len()
            );
            let end = end.unwrap_or(r.body.len());
            assert!(data <= size - 12 && p + 12 + data <= end, "EMF+ record 0x{ty:04X} at {p}: data {data} passes its size {size}");
            list.push((ty, flags, r.body[p + 12..p + 12 + data].to_vec()));
            p = end;
        }
        out.push(list);
    }
    out
}

/// The path objects of a file's EMF+ records: their points and types.
fn path_objects(bytes: &[u8]) -> Vec<(Vec<[f32; 2]>, Vec<u8>)> {
    plus_records(bytes)
        .concat()
        .into_iter()
        .filter(|(ty, flags, _)| *ty == 0x4008 && flags >> 8 == 3)
        .map(|(_, _, d)| {
            let n = u32::from_le_bytes(d[4..8].try_into().unwrap()) as usize;
            let pts = (0..n)
                .map(|i| {
                    let at = 12 + 8 * i;
                    [f32::from_le_bytes(d[at..at + 4].try_into().unwrap()), f32::from_le_bytes(d[at + 4..at + 8].try_into().unwrap())]
                })
                .collect();
            (pts, d[12 + 8 * n..12 + 9 * n].to_vec())
        })
        .collect()
}

/// The dash cap and dash lengths of a file's first dashed pen, or `None` when it has none.
fn pen_dashes(bytes: &[u8]) -> Option<(i32, Vec<f32>)> {
    let recs = plus_records(bytes).concat();
    let pen = recs.iter().find(|(ty, flags, _)| *ty == 0x4008 && flags >> 8 == 2)?;
    let d = &pen.2;
    let flags = u32::from_le_bytes(d[8..12].try_into().unwrap());
    if flags & 0x100 == 0 {
        return None;
    }
    // Width at 16; then the caps (0x06), the join (0x08), the limit (0x10), the line style (0x20), the dash cap (0x40), the offset (0x80).
    let mut at = 20 + if flags & 0x06 != 0 { 8 } else { 0 } + 4 + if flags & 0x10 != 0 { 4 } else { 0 } + 4;
    let cap = if flags & 0x40 != 0 {
        at += 4;
        i32::from_le_bytes(d[at - 4..at].try_into().unwrap())
    } else {
        0
    };
    at += 4;
    let k = u32::from_le_bytes(d[at..at + 4].try_into().unwrap()) as usize;
    Some((cap, (0..k).map(|i| f32::from_le_bytes(d[at + 4 + 4 * i..at + 8 + 4 * i].try_into().unwrap())).collect()))
}

/// The types of every EMF+ record after the start.
fn plus_types(bytes: &[u8]) -> Vec<u16> {
    plus_records(bytes).concat().iter().map(|r| r.0).collect()
}

/// The GDI half without the start's first section (its save, clip reset and restore), which the GDI records alone do not have.
fn gdi_records_alone(dual: &[u8]) -> Vec<u8> {
    let half = gdi_half(dual);
    let mut out = Vec::with_capacity(half.len());
    let mut at = 0;
    let mut kept = 0u32;
    for (i, r) in records(&half).iter().enumerate() {
        let size = r.body.len() + 8;
        // The header, the 8 prologue records, then the first section's three.
        if !(9..12).contains(&i) {
            out.extend_from_slice(&half[at..at + size]);
            kept += 1;
        }
        at += size;
    }
    let len = out.len() as u32;
    out[48..52].copy_from_slice(&len.to_le_bytes());
    out[52..56].copy_from_slice(&kept.to_le_bytes());
    out
}

/// The same calls on a writer of the GDI records alone and on a Dual one. With no GetDC section of its own, the GDI half of the Dual file is
/// the other byte for byte, but for the start's first section; with one, it holds the section's records besides, and draws
/// the same items.
fn both(w: f64, h: f64, draw: impl Fn(&mut EmfTarget)) -> (Vec<u8>, Vec<u8>) {
    let mut plain = crate::support::target(w, h);
    draw(&mut plain);
    let mut dual = target_dual(w, h);
    draw(&mut dual);
    let (plain, dual) = (plain.finish().unwrap(), dual.finish().unwrap());
    if plus_types(&dual).contains(&0x4004) {
        assert_eq!(read(&gdi_half(&dual)).items, read(&plain).items, "the GDI half draws the GDI records' items");
    } else {
        assert_eq!(gdi_records_alone(&dual), plain, "the GDI half is the GDI records alone, byte for byte");
    }
    (plain, dual)
}

/// A writer of a Dual file at a logical DPI.
fn target_at(w: f64, h: f64, dpi: u32) -> EmfTarget {
    EmfTarget::new(&EmfArea { left: 0.0, bottom: 0.0, right: w, top: h }, &EmfOptions { logical_dpi: dpi, ..EmfOptions::default() }).unwrap()
}

/// A picture of `w` by `h` pixels from premultiplied RGBA bytes.
fn pixmap(w: u16, h: u16, rgba: &[u8]) -> Arc<Pixmap> {
    let mut p = Pixmap::new(w, h);
    p.data_as_u8_slice_mut().copy_from_slice(rgba);
    Arc::new(p)
}

/// The place: a picture's pixels on (0.25, 0.25) to (0.75, 0.5) inches, its top row at the top.
fn v7_place(w: f64, h: f64) -> Affine {
    Affine::new([0.5 / w, 0.0, 0.0, -0.25 / h, 0.25, 0.5])
}

fn v1_path() -> kurbo::BezPath {
    poly(&[(0.25, 0.25), (1.75, 0.25), (1.75, 0.75), (0.25, 0.75)], true)
}

fn v1_draw(t: &mut EmfTarget) {
    t.fill(&v1_path(), &Paint::Solid(RED), false);
    t.stroke(&v1_path(), &line(1.0, Cap::Butt, Join::Miter), &Paint::Solid(BLACK));
}

// ---- The start, sections and pictures ----

/// An opaque picture is drawn by GDI only, in a GetDC section in a frame of the identity, which saves, resets the clip and sets the
/// prologue again; the end closes the frame, resets the clip and ends the EMF+ records.
#[test]
fn v29_a_picture_is_gdi_in_a_get_dc_section_that_sets_the_prologue_again() {
    let mut t = target_dual(1.0, 1.0);
    t.image(&pixmap(2, 1, &[255, 0, 0, 255, 0, 0, 255, 255]), v7_place(2.0, 1.0));
    let bytes = t.finish().unwrap();
    assert_eq!((records(&bytes).len(), bytes.len()), (29, 1_020));
    check_start(&bytes, 96, 96, 96);
    let w = words(&bytes);
    assert_eq!(w[0][12..14], [1_020, 29], "the header counts the comments");
    assert_eq!(w[FIRST], comment(&[open(1, &I), prec(0x4004, 0, &[])]));
    assert_eq!(w[FIRST][1], 116);
    assert_eq!(tail(&bytes, FIRST + 1)[..10], [vec![r!(33), r!(75; 0, 5)], prologue(96, 96)].concat()[..], "a save, the reset, the prologue");
    let bitmap = &records(&bytes)[FIRST + 11];
    assert_eq!((bitmap.ty, bitmap.body.len() + 8), (81, 128));
    assert_eq!(&bitmap.words()[0..10], &[360, 720, 1079, 1079, 360, 720, 0, 0, 2, 1]);
    assert_eq!(tail(&bytes, FIRST + 12)[..1], [r!(34; -1)]);
    assert_eq!(w[FIRST + 13], end(Some(1)));
    assert_eq!(w[FIRST + 13][1], 152);
    assert_eq!(tail(&bytes, FIRST + 14), [r!(14; 0, 16, 20)]);

    let pic = read_plus(&bytes);
    assert_eq!(pic.items.len(), 1);
    let Drawn::Bitmap(bm) = &pic.items[0].drawn else { panic!("a bitmap") };
    let Image::Rgba { data, .. } = &bm.image else { panic!("pixels") };
    assert_eq!(data.as_slice(), &[255, 0, 0, 255, 0, 0, 255, 255]);
    assert_eq!(bm.quad, [[24.0, 48.0], [72.0, 48.0], [24.0, 72.0]]);

    let half = read(&gdi_half(&bytes));
    assert_eq!(half.kind, Kind::Emf);
    let Drawn::Bitmap(hb) = &half.items[0].drawn else { panic!("a bitmap") };
    assert_eq!(hb.quad, bm.quad, "the GDI half draws the same");
}

/// The variant: without the prologue in the section, a player of EMF+ reads its twips as pixels, and the picture lands 15 times too
/// far and too large. This is why a section sets the prologue again.
#[test]
fn v29_without_the_prologue_in_the_section_the_picture_is_15_times_too_far() {
    let mut t = target_dual(1.0, 1.0);
    t.image(&pixmap(2, 1, &[255, 0, 0, 255, 0, 0, 255, 255]), v7_place(2.0, 1.0));
    let bytes = t.finish().unwrap();
    // Drop the 8 records after the section's save and clip reset, and mend the header.
    let mut cut = Vec::new();
    let mut at = 0;
    for (i, r) in records(&bytes).iter().enumerate() {
        let size = r.body.len() + 8;
        if !(FIRST + 3..FIRST + 11).contains(&i) {
            cut.extend_from_slice(&bytes[at..at + size]);
        }
        at += size;
    }
    let (len, n) = (cut.len() as u32, records(&cut).len() as u32);
    cut[48..52].copy_from_slice(&len.to_le_bytes());
    cut[52..56].copy_from_slice(&n.to_le_bytes());
    assert_eq!((n, len), (21, 908));
    let pic = read_plus(&cut);
    let Drawn::Bitmap(bm) = &pic.items[0].drawn else { panic!("a bitmap") };
    assert_eq!(bm.quad, [[360.0, 720.0], [1080.0, 720.0], [360.0, 1080.0]], "twips read as pixels");
}

/// A Dual file holds 31 clips in force; the 32nd refuses the picture in the words "the EMF picture would nest more than 31 clips".
#[test]
fn a_dual_file_nests_31_clips_and_refuses_the_32nd() {
    let square = poly(&[(0.1, 0.1), (0.9, 0.1), (0.9, 0.9), (0.1, 0.9)], true);
    let mut t = target_dual(1.0, 1.0);
    for _ in 0..31 {
        t.push_clip(&square);
    }
    t.image(&pixmap(1, 1, &[255, 0, 0, 255]), Affine::new([0.5, 0.0, 0.0, -0.5, 0.25, 0.75]));
    t.fill(&square, &Paint::Solid(RED), false);
    t.rewind(0);
    let bytes = t.finish().unwrap();
    let pic = read_plus(&bytes);
    assert_eq!(pic.items.len(), 2);

    let mut t = target_dual(1.0, 1.0);
    for _ in 0..32 {
        t.push_clip(&square);
    }
    t.fill(&square, &Paint::Solid(RED), false);
    match t.finish() {
        Err(ExportError::TooLarge(words)) => assert_eq!(words, "the EMF picture would nest more than 31 clips"),
        other => panic!("{other:?}"),
    }
}

// ---- Fills, lines, dashes ----

/// The comment: the frame in inches, the path, `FillPath`, the flat pen with a mitre, `DrawPath` on the same path.
fn v21_comment() -> Vec<u32> {
    comment(&[
        open(1, &IN),
        path_rec(0, &[(0.25, 0.75), (1.75, 0.75), (1.75, 0.25), (0.25, 0.25)], &[0x00, 0x01, 0x01, 0x81]),
        fill_rec(0xFFFF_0000),
        pen_rec(inch(20.0), (0, 0), 3, Some(3.0), None, 0xFF00_0000),
        draw_rec(),
    ])
}

/// The fill and line in a Dual file: one item in inches, then the GDI records (the fill alone, then the line's outline);
/// a player of EMF+ draws the fill by odd crossings and the line with its exact caps and join, at the frame's places.
#[test]
fn v21_a_fill_and_its_line_are_one_item_in_inches_before_v1_s_records() {
    let (plain, bytes) = both(2.0, 1.0, v1_draw);
    assert_eq!((records(&bytes).len(), bytes.len()), (33, 1_200));
    assert_eq!((records(&plain).len(), plain.len()), (26, 560), "V1");
    check_start(&bytes, 192, 96, 96);
    let w = words(&bytes);
    assert_eq!(w[FIRST], v21_comment());
    assert_eq!(w[FIRST][1], 252);
    let types: Vec<u32> = records(&bytes)[FIRST + 1..FIRST + 17].iter().map(|r| r.ty).collect();
    assert_eq!(types, [19, 39, 37, 59, 27, 6, 61, 60, 62, 39, 37, 40, 37, 91, 37, 40], "The 14 GDI records, then the brush's clean-up");
    assert_eq!(w[FIRST + 17], end(Some(1)));

    let pic = read_plus(&bytes);
    assert_eq!(pic.items.len(), 2, "a fill, then a line");
    let Drawn::Path(fill) = &pic.items[0].drawn else { panic!("a path") };
    assert_eq!(fill.fill.as_ref().map(|f| (&f.paint, f.even_odd)), Some((&diacraft_metafile::Paint::Solid([255, 0, 0, 255]), true)));
    assert_eq!(
        fill.path.segs,
        vec![Seg::Move([24.0, 72.0]), Seg::Line([168.0, 72.0]), Seg::Line([168.0, 24.0]), Seg::Line([24.0, 24.0]), Seg::Close]
    );
    let Drawn::Path(l) = &pic.items[1].drawn else { panic!("a path") };
    let s = l.stroke.as_ref().unwrap();
    assert_eq!(l.path, fill.path);
    assert!((s.width - 4.0 / 3.0).abs() < 1.0e-5, "{}", s.width);
    assert_eq!((s.cap, s.join, s.miter_limit), (diacraft_metafile::Cap::Butt, diacraft_metafile::Join::Miter, 3.0));
}

/// (owner ruling Q44 (b) D1): at a logical DPI of 120 or 144 only the EMF+ header's two numbers change; the drawing keeps its size.
#[test]
fn v21_at_a_logical_dpi_of_120_and_144_keeps_its_size() {
    let mut t = target_dual(2.0, 1.0);
    v1_draw(&mut t);
    let at96 = t.finish().unwrap();
    for dpi in [120, 144] {
        let mut t = target_at(2.0, 1.0, dpi);
        v1_draw(&mut t);
        let bytes = t.finish().unwrap();
        assert_eq!(bytes.len(), 1_200);
        check_start(&bytes, 192, 96, dpi);
        let differ: Vec<usize> = (0..bytes.len()).filter(|i| bytes[*i] != at96[*i]).collect();
        assert_eq!(differ, vec![144, 148], "the two DPI numbers alone");
        assert_eq!(read_plus(&bytes).items, read_plus(&at96).items, "the same items");
    }
}

/// The two round blue figures: one item in inches, a path of two figures of cubics (the quadratic raised), a round pen.
#[test]
fn v22_curves_are_one_path_object_with_a_round_pen() {
    let (_, bytes) = both(1.0, 1.0, |t| {
        let mut p = kurbo::BezPath::new();
        p.move_to((0.1, 0.1));
        p.curve_to((0.1, 0.9), (0.9, 0.9), (0.9, 0.1));
        p.move_to((0.1, 0.1));
        p.quad_to((0.5, 0.9), (0.9, 0.1));
        t.stroke(&p, &line(2.0, Cap::Round, Join::Round), &Paint::Solid(BLUE));
    });
    assert_eq!((records(&bytes).len(), bytes.len()), (24, 1_068));
    let (a, b) = (inch(144.0), inch(1296.0));
    let want = comment(&[
        open(1, &IN),
        path_rec(
            0,
            &[(a, b), (a, a), (b, a), (b, b), (a, b), (inch(528.0), inch(528.0)), (inch(912.0), inch(528.0)), (b, b)],
            &[0x00, 0x03, 0x03, 0x03, 0x00, 0x03, 0x03, 0x03],
        ),
        pen_rec(inch(40.0), (2, 2), 2, None, None, 0xFF00_00FF),
        draw_rec(),
    ]);
    assert_eq!(words(&bytes)[FIRST], want);
    assert_eq!(words(&bytes)[FIRST][1], 276);
    let pic = read_plus(&bytes);
    assert_eq!(pic.items.len(), 1, "one line of two figures");
    let Drawn::Path(l) = &pic.items[0].drawn else { panic!("a path") };
    let s = l.stroke.as_ref().unwrap();
    assert!((s.width - 8.0 / 3.0).abs() < 1.0e-5, "{}", s.width);
    assert_eq!((s.cap, s.join), (diacraft_metafile::Cap::Round, diacraft_metafile::Join::Round));
    assert_eq!(l.path.segs.iter().filter(|s| matches!(s, Seg::Cubic(..))).count(), 2);
}

fn v3_line() -> kurbo::BezPath {
    poly(&[(0.25, 0.25), (2.75, 0.25)], false)
}

fn v3_stroke(cap: Cap, offset: f64, pattern: &[f64]) -> kurbo::Stroke {
    line(2.0, cap, Join::Miter).with_dashes(offset, pattern.iter().map(|d| d / 72.0))
}

/// The dashed 2 pt butt line is one item in EMUs, its own path drawn by a pen with `LineStyleCustom` and the
/// lengths 7 and 5 (in widths of the pen); its GDI half is the plain file's: the outline of the 8 dashes in one `EMR_POLYPOLYGON16`.
#[test]
fn v23_a_dashed_line_is_its_own_path_in_emus_with_the_pen_s_dashes() {
    let (plain, bytes) = both(3.0, 0.5, |t| t.stroke(&v3_line(), &v3_stroke(Cap::Butt, 0.0, &[14.0, 10.0]), &Paint::Solid(BLACK)));
    assert_eq!((records(&bytes).len(), bytes.len()), (24, 1_140));
    assert_eq!((records(&plain).len(), plain.len()), (17, 516), "V3");
    let types: Vec<u32> = records(&bytes)[FIRST + 1..FIRST + 8].iter().map(|r| r.ty).collect();
    assert_eq!(types, [19, 39, 37, 37, 91, 37, 40], "The 5 GDI records, then the brush's clean-up");
    let want = comment(&[
        open(1, &emu()),
        path_rec(0, &[(228_600.0, 228_600.0), (2_514_600.0, 228_600.0)], &[0x00, 0x01]),
        pen_rec(25_400.0, (0, 0), 3, Some(3.0), Some((0, &[7.0, 5.0])), 0xFF00_0000),
        draw_rec(),
    ]);
    assert_eq!(words(&bytes)[FIRST], want);
    assert_eq!(words(&bytes)[FIRST][1], 236);
    let pic = read_plus(&bytes);
    assert_eq!(pic.items.len(), 1);
    let Drawn::Path(l) = &pic.items[0].drawn else { panic!("a path") };
    assert_eq!(l.path.segs, vec![Seg::Move([24.0, 24.0]), Seg::Line([264.0, 24.0])]);
    let s = l.stroke.as_ref().unwrap();
    assert!((s.width - 8.0 / 3.0).abs() < 1.0e-4, "{}", s.width);
    assert_eq!(s.dashes.len(), 2);
    assert!((s.dashes[0] - 56.0 / 3.0).abs() < 1.0e-3 && (s.dashes[1] - 40.0 / 3.0).abs() < 1.0e-3, "{:?}", s.dashes);
    assert_eq!(s.dash_offset, 0.0);
}

/// The cases: round caps keep the pen's dashes with a round dash cap; an odd pattern is written twice over; square caps, an offset
/// that is not a whole number of the pattern, a line thinner than a pixel, a zero entry and two caps keep the dashes as figures,
/// one path of all of them, in inches.
#[test]
fn v23_variants_round_odd_square_offset_thin_and_zero() {
    let draw = |stroke: kurbo::Stroke| both(3.0, 0.5, |t| t.stroke(&v3_line(), &stroke, &Paint::Solid(BLACK))).1;

    // 14 and 10 pt at 2 pt are 7 and 5 widths; under round caps each mark gains a width and each gap loses one (commit 6).
    let round = draw(v3_stroke(Cap::Round, 0.0, &[14.0, 10.0]));
    assert_eq!(pen_dashes(&round), Some((2, vec![8.0, 4.0])), "round dash caps");
    assert_eq!(path_objects(&round), vec![(vec![[228_600.0, 228_600.0], [2_514_600.0, 228_600.0]], vec![0, 1])], "in EMUs");

    let odd = draw(v3_stroke(Cap::Butt, 0.0, &[14.0, 10.0, 6.0]));
    assert_eq!(pen_dashes(&odd), Some((0, vec![7.0, 5.0, 3.0, 7.0, 5.0, 3.0])), "an odd pattern twice over");

    let whole = draw(v3_stroke(Cap::Butt, 24.0 / 72.0, &[14.0, 10.0]));
    assert_eq!(pen_dashes(&whole), Some((0, vec![7.0, 5.0])), "an offset of one whole pattern is none");

    for (why, stroke) in [
        ("square caps", v3_stroke(Cap::Square, 0.0, &[14.0, 10.0])),
        ("an offset", v3_stroke(Cap::Butt, 5.0 / 72.0, &[14.0, 10.0])),
        ("thinner than a pixel", line(0.5, Cap::Butt, Join::Miter).with_dashes(0.0, [14.0 / 72.0, 10.0 / 72.0])),
        ("a zero mark", v3_stroke(Cap::Butt, 0.0, &[0.0, 10.0, 14.0, 10.0])),
        ("two caps", v3_stroke(Cap::Butt, 0.0, &[14.0, 10.0]).with_end_cap(Cap::Round)),
        ("an odd round pattern with a zero gap", line(1.0, Cap::Round, Join::Round).with_dashes(0.0, [7.0 / 72.0, 5.0 / 72.0, 0.0])),
        ("a round gap equal to the width", v3_stroke(Cap::Round, 0.0, &[14.0, 2.0])),
    ] {
        let bytes = draw(stroke);
        assert_eq!(pen_dashes(&bytes), None, "{why}: a pen with no dashes");
        let objects = path_objects(&bytes);
        assert_eq!(objects.len(), 1, "{why}: one path of the dashes");
        assert!(objects[0].0.iter().all(|p| p[0] < 3.0 && p[1] < 0.5), "{why}: in inches");
        let starts = objects[0].1.iter().filter(|t| **t == 0).count();
        // The GDI half: the dashes' outline in one record, a figure for each dash, but where dashes meet under round ends (one
        // figure, or more where they only touch) or a mark of 0 under butt caps draws nothing.
        let half = gdi_half(&bytes);
        assert_eq!(records(&half).iter().filter(|r| matches!(r.ty, 91 | 8)).count(), 1, "{why}: one outline");
        assert!(!records(&half).iter().any(|r| matches!(r.ty, 85 | 86 | 87 | 38 | 95)), "{why}: no pen and no points record of a dash");
        let gdi_figures = crate::support::outline_figures(&half).len();
        assert!(starts > 1, "{why}: {starts} figures");
        if matches!(why, "square caps" | "an offset" | "thinner than a pixel" | "two caps") {
            assert_eq!(starts, gdi_figures, "{why}: as many figures as the GDI half's dashes");
        } else {
            assert!(gdi_figures >= 1 && gdi_figures <= starts, "{why}: {gdi_figures} figures of {starts} dashes");
        }
        read_plus(&bytes);
    }
}

/// Commit 6: a round-capped dash is seen on DiaCraft's canvas with half a width of round end beyond each mark, and
/// the players draw that round cap inside the entry, so each mark's entry gains a width and each gap's loses one. DiaCraft's line pattern 2
/// at 2 pt is laid as 7 and 5 widths under round caps and 8 and 4 under flat ones; both therefore write 8 and 4, and butt caps are unchanged.
#[test]
fn v23_round_entries_add_a_width_to_marks_and_remove_one_from_gaps() {
    let dashes = |cap: Cap, pattern: &[f64]| {
        let bytes = both(3.0, 0.5, |t| t.stroke(&v3_line(), &v3_stroke(cap, 0.0, pattern), &Paint::Solid(BLACK))).1;
        pen_dashes(&bytes)
    };
    assert_eq!(dashes(Cap::Round, &[14.0, 10.0]), Some((2, vec![8.0, 4.0])), "7 and 5 widths under round caps");
    assert_eq!(dashes(Cap::Butt, &[16.0, 8.0]), Some((0, vec![8.0, 4.0])), "8 and 4 widths under flat caps");
    assert_eq!(dashes(Cap::Butt, &[14.0, 10.0]), Some((0, vec![7.0, 5.0])), "butt caps are unchanged");
    assert_eq!(dashes(Cap::Round, &[16.0, 8.0]), Some((2, vec![9.0, 3.0])), "the rule applies to every round pattern");
    assert_eq!(dashes(Cap::Round, &[14.0, 2.0]), None, "a gap equal to the width keeps figures");
}

/// Case 9: a 3 pt line with flat caps is one item in inches, a pen 1/24 in wide with no cap fields.
#[test]
fn v24_a_flat_3pt_line_keeps_its_caps_and_width() {
    let (plain, bytes) = both(3.0, 0.5, |t| t.stroke(&v3_line(), &line(3.0, Cap::Butt, Join::Miter), &Paint::Solid(BLACK)));
    assert_eq!((records(&plain).len(), plain.len()), (17, 368));
    assert_eq!((records(&bytes).len(), bytes.len()), (24, 976));
    // The GDI half: the line's outline, the reference app's own flat line read as one filled shape.
    let mut want = vec![
        r!(19; 2),
        r!(39; 3, 0, 0, 0),
        r!(37; 3),
        r!(37; 0x8000_0008u32),
        crate::support::pts16(86, [360, 330, 3960, 390], &[[360, 330], [3960, 330], [3960, 390], [360, 390]]),
    ];
    want.extend(crate::support::end(None, Some(3), None));
    assert_eq!(crate::support::body(&plain), want);
    let gdi = read(&plain);
    assert_eq!(gdi.items.len(), 1);
    let Drawn::Path(o) = &gdi.items[0].drawn else { panic!("a path") };
    assert!(o.stroke.is_none() && o.fill.as_ref().is_some_and(|f| !f.even_odd));
    assert_eq!(o.path.segs, vec![Seg::Move([24.0, 22.0]), Seg::Line([264.0, 22.0]), Seg::Line([264.0, 26.0]), Seg::Line([24.0, 26.0]), Seg::Close]);
    let want = comment(&[
        open(1, &IN),
        path_rec(0, &[(0.25, 0.25), (2.75, 0.25)], &[0x00, 0x01]),
        pen_rec(inch(60.0), (0, 0), 3, Some(3.0), None, 0xFF00_0000),
        draw_rec(),
    ]);
    assert_eq!(words(&bytes)[FIRST], want);
    assert_eq!(words(&bytes)[FIRST][1], 220);
    let pic = read_plus(&bytes);
    let Drawn::Path(l) = &pic.items[0].drawn else { panic!("a path") };
    let s = l.stroke.as_ref().unwrap();
    assert!((s.width - 4.0).abs() < 1.0e-5 && s.cap == diacraft_metafile::Cap::Butt, "{} {:?}", s.width, s.cap);
}

/// The see-through triangle is one `FillPath` of its own colour at alpha 128, by odd crossings; its GDI half is the opaque mix.
#[test]
fn v25_a_see_through_fill_is_one_fill_of_its_own_colour() {
    let green = Rgba { r: 0, g: 128, b: 0, a: 128 };
    let (_, bytes) = both(1.0, 1.0, |t| t.fill(&poly(&[(0.5, 0.9), (0.9, 0.1), (0.1, 0.1)], true), &Paint::Solid(green), true));
    assert_eq!((records(&bytes).len(), bytes.len()), (28, 980));
    let want = comment(&[open(1, &IN), path_rec(0, &[(0.5, 0.1), (0.9, 0.9), (0.1, 0.9)], &[0x00, 0x01, 0x81]), fill_rec(0x8000_8000)]);
    assert_eq!(words(&bytes)[FIRST], want);
    assert_eq!(words(&bytes)[FIRST][1], 172);
    let pic = read_plus(&bytes);
    assert_eq!(pic.items.len(), 1);
    let Drawn::Path(f) = &pic.items[0].drawn else { panic!("a path") };
    assert_eq!(f.fill.as_ref().map(|f| (&f.paint, f.even_odd)), Some((&diacraft_metafile::Paint::Solid([0, 128, 0, 128]), true)));
    let half = read(&gdi_half(&bytes));
    let Drawn::Path(g) = &half.items[0].drawn else { panic!("a path") };
    assert_eq!(g.fill.as_ref().map(|f| f.paint.clone()), Some(diacraft_metafile::Paint::Solid([127, 191, 127, 255])));
}

/// Whether `p` lies inside the figures of `segs` by odd crossings (a cubic taken as the line to its end: enough for a point well inside).
fn inside_odd(segs: &[Seg], p: [f32; 2]) -> bool {
    let mut inside = false;
    let (mut start, mut cur) = ([0.0f32; 2], [0.0f32; 2]);
    let mut edge = |a: [f32; 2], b: [f32; 2]| {
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + (p[1] - a[1]) * (b[0] - a[0]) / (b[1] - a[1]) {
            inside = !inside;
        }
    };
    for s in segs {
        match *s {
            Seg::Move(q) => {
                edge(cur, start);
                (start, cur) = (q, q);
            }
            Seg::Line(q) | Seg::Cubic(_, _, q) => {
                edge(cur, q);
                cur = q;
            }
            Seg::Close => {
                edge(cur, start);
                cur = start;
            }
        }
    }
    edge(cur, start);
    inside
}

/// A non-zero fill that is not convex (a five-pointed star, whose middle odd crossings leave empty) is written as its union, which
/// odd crossings fill as the non-zero rule fills the star; a convex one and an odd-crossings ring are their own paths.
#[test]
fn a_non_zero_star_is_its_union_and_a_ring_is_its_own_path() {
    let star: Vec<(f64, f64)> = (0..5)
        .map(|i| {
            let a = std::f64::consts::FRAC_PI_2 + f64::from(i * 2) * std::f64::consts::TAU / 5.0;
            (0.5 + 0.4 * a.cos(), 0.5 + 0.4 * a.sin())
        })
        .collect();
    let (_, bytes) = both(1.0, 1.0, |t| t.fill(&poly(&star, true), &Paint::Solid(RED), false));
    let objects = path_objects(&bytes);
    assert_eq!(objects.len(), 1);
    assert!(objects[0].0.len() >= 10, "the union's outline, not the star's 5 points: {:?}", objects[0].0);
    let pic = read_plus(&bytes);
    let Drawn::Path(f) = &pic.items[0].drawn else { panic!("a path") };
    assert!(inside_odd(&f.path.segs, [48.0, 48.0]), "the middle is filled by odd crossings");
    let own: Vec<Seg> = std::iter::once(Seg::Move([star[0].0 as f32 * 96.0, (1.0 - star[0].1) as f32 * 96.0]))
        .chain(star[1..].iter().map(|p| Seg::Line([p.0 as f32 * 96.0, (1.0 - p.1) as f32 * 96.0])))
        .chain(std::iter::once(Seg::Close))
        .collect();
    assert!(!inside_odd(&own, [48.0, 48.0]), "the star's own path by odd crossings leaves its middle empty");

    let (_, tri) = both(1.0, 1.0, |t| t.fill(&poly(&[(0.5, 0.9), (0.9, 0.1), (0.1, 0.1)], true), &Paint::Solid(RED), false));
    assert_eq!(path_objects(&tri)[0].0, vec![[0.5, 0.1], [0.9, 0.9], [0.1, 0.9]], "a convex non-zero triangle is its own path");

    use kurbo::Shape as _;
    let mut ring = kurbo::BezPath::new();
    for r in [0.4, 0.2] {
        ring.extend(kurbo::Circle::new((0.5, 0.5), r).path_elements(1.0e-3));
    }
    let (_, rb) = both(1.0, 1.0, |t| t.fill(&ring, &Paint::Solid(RED), true));
    let types = &path_objects(&rb)[0].1;
    assert_eq!(types.iter().filter(|t| **t == 0).count(), 2, "a ring by odd crossings is its own path, two figures");
    read_plus(&rb);
}

/// A closed figure of `n` points on a circle.
fn ring(n: u32, r: f64) -> kurbo::BezPath {
    let pts: Vec<(f64, f64)> = (0..n)
        .map(|i| {
            let a = f64::from(i) * std::f64::consts::TAU / f64::from(n);
            (0.5 + r * a.cos(), 0.5 + r * a.sin())
        })
        .collect();
    poly(&pts, true)
}

/// A gradient fill and a fill whose path passes 7,277 points are GDI only, in a GetDC section; a path of 7,277 points is one
/// EMF+ path object.
#[test]
fn gradients_and_paths_past_an_object_are_gdi_in_a_section() {
    let (_, ok) = both(1.0, 1.0, |t| t.fill(&ring(7_277, 0.4), &Paint::Solid(RED), true));
    assert_eq!(path_objects(&ok)[0].0.len(), 7_277);
    assert!(!plus_types(&ok).contains(&0x4004), "no section");
    assert_eq!(read_plus(&ok).items.len(), 1);

    let (_, big) = both(1.0, 1.0, |t| t.fill(&ring(7_278, 0.4), &Paint::Solid(RED), true));
    let types = plus_types(&big);
    assert!(path_objects(&big).is_empty() && types.contains(&0x4004) && !types.contains(&0x4014), "{types:?}");
    assert_eq!(read_plus(&big).items.len(), 1, "drawn once, through the section");

    let gradient = Paint::Gradient(diacraft_render::Gradient {
        kind: diacraft_render::GradientKind::Linear { start: kurbo::Point::new(0.0, 0.5), end: kurbo::Point::new(1.0, 0.5) },
        stops: vec![diacraft_render::GradientStop { offset: 0.0, color: BLACK }, diacraft_render::GradientStop { offset: 1.0, color: Rgba::WHITE }],
    });
    let (_, g) = both(1.0, 1.0, |t| t.fill(&poly(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)], true), &gradient, false));
    let types = plus_types(&g);
    assert!(types.contains(&0x4004) && !types.contains(&0x4014), "{types:?}");
    assert_eq!(read_plus(&g).items.len(), 64, "the bands, once");
}

/// An item whose path object fills a comment of its own: the frame's opening goes first in a comment of its own, the path in
/// the next (65,536 bytes), and `FillPath`, the pen and `DrawPath` in the one after, with no EMF record between them.
#[test]
fn a_comment_goes_on_in_the_next_at_a_record_s_end() {
    let path = ring(7_277, 0.4);
    let (_, bytes) = both(1.0, 1.0, |t| {
        t.fill(&path, &Paint::Solid(RED), true);
        t.stroke(&path, &line(1.0, Cap::Round, Join::Round), &Paint::Solid(BLACK));
    });
    let recs = records(&bytes);
    assert_eq!((recs[FIRST].ty, recs[FIRST + 1].ty, recs[FIRST + 2].ty), (70, 70, 70), "three comments in a row");
    assert_eq!(recs[FIRST + 1].body.len() + 8, 65_536, "the path alone fills a comment");
    let lists = plus_records(&bytes);
    assert_eq!(lists[0].iter().map(|r| r.0).collect::<Vec<_>>(), vec![0x4025, 0x401F, 0x401E, 0x4021, 0x402A]);
    assert_eq!(lists[1].iter().map(|r| r.0).collect::<Vec<_>>(), vec![0x4008]);
    assert_eq!(lists[2].iter().map(|r| r.0).collect::<Vec<_>>(), vec![0x4014, 0x4008, 0x4015]);
    assert_eq!(read_plus(&bytes).items.len(), 2);
}

/// A dashed line whose dashes keep figures (square caps) and pass 7,277 points is two path objects, cut between dashes, each with
/// its `DrawPath`.
#[test]
fn many_dashes_go_in_two_path_objects_cut_between_dashes() {
    let stroke = line(0.75, Cap::Square, Join::Miter).with_dashes(0.0, [2.0 / 1440.0, 1.0 / 1440.0]);
    let (_, bytes) = both(10.0, 0.5, |t| t.stroke(&poly(&[(0.1, 0.25), (9.9, 0.25)], false), &stroke, &Paint::Solid(BLACK)));
    let objects = path_objects(&bytes);
    assert_eq!(objects.len(), 2, "two path objects");
    assert!(objects.iter().all(|o| o.0.len() <= 7_277));
    assert!(objects.iter().all(|o| o.1.chunks(2).all(|c| c == [0x00, 0x01])), "whole dashes, two points each");
    let dashes: usize = objects.iter().map(|o| o.0.len() / 2).sum();
    // The GDI half: the dashes' outline, past the union's budget written as kurbo strokes it, a figure for each dash, and past
    // 16,000 points a path bracket filled by `EMR_FILLPATH`: a start for each figure.
    let half = gdi_half(&bytes);
    let gdi = records(&half).iter().filter(|r| r.ty == 27).count();
    assert_eq!(dashes, gdi, "as many dashes as the GDI half's figures");
    assert_eq!(records(&half).iter().filter(|r| r.ty == 62).count(), 1, "one EMR_FILLPATH");
    assert_eq!(plus_types(&bytes).iter().filter(|t| **t == 0x4015).count(), 2, "a DrawPath for each");
    assert_eq!(read_plus(&bytes).items.len(), 2);
}

/// A see-through line is one EMF+ line of its own colour, blended once; a line whose caps differ is one pen with both caps.
#[test]
fn a_see_through_line_and_one_of_two_caps_are_one_pen_each() {
    let see = Rgba { r: 0, g: 0, b: 255, a: 128 };
    let (_, bytes) = both(3.0, 0.5, |t| t.stroke(&v3_line(), &line(2.0, Cap::Butt, Join::Miter), &Paint::Solid(see)));
    let want = comment(&[
        open(1, &IN),
        path_rec(0, &[(0.25, 0.25), (2.75, 0.25)], &[0x00, 0x01]),
        pen_rec(inch(40.0), (0, 0), 3, Some(3.0), None, 0x8000_00FF),
        draw_rec(),
    ]);
    assert_eq!(words(&bytes)[FIRST], want);
    assert_eq!(read_plus(&bytes).items.len(), 1);

    let two = line(2.0, Cap::Butt, Join::Round).with_end_cap(Cap::Round);
    let (_, bytes) = both(3.0, 0.5, |t| t.stroke(&v3_line(), &two, &Paint::Solid(BLACK)));
    let want = comment(&[
        open(1, &IN),
        path_rec(0, &[(0.25, 0.25), (2.75, 0.25)], &[0x00, 0x01]),
        pen_rec(inch(40.0), (0, 2), 2, None, None, 0xFF00_0000),
        draw_rec(),
    ]);
    assert_eq!(words(&bytes)[FIRST], want);
}

/// A pen equal to the one in id 1 is not written again; each item's comment closes the frame before it.
#[test]
fn a_pen_equal_to_the_last_is_not_written_again() {
    let stroke = line(1.0, Cap::Round, Join::Round);
    let (_, bytes) = both(2.0, 1.0, |t| {
        t.stroke(&poly(&[(0.2, 0.2), (1.0, 0.2)], false), &stroke, &Paint::Solid(BLACK));
        t.stroke(&poly(&[(0.2, 0.5), (1.0, 0.5)], false), &stroke, &Paint::Solid(BLACK));
        t.fill(&v1_path(), &Paint::Solid(RED), false);
        t.stroke(&poly(&[(0.2, 0.8), (1.0, 0.8)], false), &stroke, &Paint::Solid(BLACK));
    });
    let lists = plus_records(&bytes);
    let pens = |l: &Vec<(u16, u16, Vec<u8>)>| l.iter().filter(|r| r.0 == 0x4008 && r.1 >> 8 == 2).count();
    assert_eq!(lists.iter().map(pens).collect::<Vec<_>>(), vec![1, 0, 0, 0, 0]);
    let restores = |l: &Vec<(u16, u16, Vec<u8>)>| l.iter().filter(|r| r.0 == 0x4026).count();
    assert_eq!(lists.iter().map(restores).collect::<Vec<_>>(), vec![0, 1, 1, 1, 1], "each comment closes the item before it");
    assert_eq!(read_plus(&bytes).items.len(), 4);
}

/// A clip whose path passes 7,277 points is held by the GDI records only; every item under it is then drawn by GDI only, in a
/// section that lays it again, so both kinds of player cut it alike.
#[test]
fn under_a_clip_past_an_object_s_points_every_item_is_gdi_only() {
    let (_, bytes) = both(1.0, 1.0, |t| {
        // A picture first: a section is open when the clip comes, and closes before the clip's save.
        t.image(&pixmap(1, 1, &[0, 0, 255, 255]), Affine::new([0.1, 0.0, 0.0, -0.1, 0.0, 0.1]));
        t.push_clip(&ring(7_300, 0.45));
        t.fill(&poly(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)], true), &Paint::Solid(RED), false);
        t.stroke(&poly(&[(0.0, 0.5), (1.0, 0.5)], false), &line(2.0, Cap::Butt, Join::Miter), &Paint::Solid(BLACK));
        t.pop_clip();
        t.fill(&poly(&[(0.1, 0.1), (0.2, 0.1), (0.2, 0.2)], true), &Paint::Solid(BLUE), false);
    });
    let types = plus_types(&bytes);
    assert_eq!(types.iter().filter(|t| **t == 0x4033).count(), 0, "no EMF+ clip: {types:?}");
    assert_eq!(types.iter().filter(|t| **t == 0x4004).count(), 2, "the picture's section, then one for both items under the clip: {types:?}");
    assert_eq!(types.iter().filter(|t| **t == 0x4014).count(), 1, "the fill after the pop is EMF+");
    // Every save is restored, innermost first: the start's, the picture's section, the clip's and the section under it.
    let recs = records(&bytes);
    let (saves, restores) = (recs.iter().filter(|r| r.ty == 33).count(), recs.iter().filter(|r| r.ty == 34).count());
    assert_eq!((saves, restores), (4, 4));
    let pic = read_plus(&bytes);
    assert_eq!(pic.items.len(), 4);
    // The two under the clip are cut by its 7,300 points, laid again in their section; the picture's section has no clip, and the EMF+ fill
    // after the pop is cut only by the picture's frame, the start's `SetClipRect`.
    let segs = |k: usize| -> Vec<usize> { pic.clips[pic.items[k].clip as usize].parts.iter().map(|p| p.path.segs.len()).collect() };
    assert_eq!(pic.items[0].clip, 0);
    assert!(segs(1).iter().any(|n| *n > 7_000) && segs(2).iter().any(|n| *n > 7_000), "{:?} {:?}", segs(1), segs(2));
    assert!(!segs(3).is_empty() && segs(3).iter().all(|n| *n <= 6), "the frame's rectangle: {:?}", segs(3));
}

/// The clips in force in a Dual file hold at most 125,000 points.
#[test]
fn a_dual_file_s_clips_hold_at_most_125000_points() {
    let mut t = target_dual(1.0, 1.0);
    for k in 0..18 {
        t.push_clip(&ring(7_000, 0.45 - f64::from(k) * 0.001));
    }
    t.fill(&poly(&[(0.1, 0.1), (0.9, 0.1), (0.9, 0.9)], true), &Paint::Solid(RED), false);
    match t.finish() {
        Err(ExportError::TooLarge(words)) => assert_eq!(words, "a clip of the EMF picture would hold more than 125,000 points"),
        other => panic!("{other:?}"),
    }
}

/// The clip: the rectangle (0.25, 0.1) to (1.0, 0.4) in on an area 2 in by 0.5 in.
fn v27_clip() -> kurbo::BezPath {
    poly(&[(0.25, 0.1), (1.0, 0.1), (1.0, 0.4), (0.25, 0.4)], true)
}

/// The clip's comment: `Save` 1, the clip's path in px in id 2, `SetClipPath` intersect.
fn v27_clip_comment() -> Vec<u32> {
    comment(&[
        prec(0x4025, 0, &[1]),
        path_rec(2, &[(24.0, 38.4), (96.0, 38.4), (96.0, 9.6), (24.0, 9.6)], &[0x00, 0x01, 0x01, 0x81]),
        prec(0x4033, 0x0102, &[]),
    ])
}

/// The GDI records of the clip after its save.
fn v27_gdi_clip() -> Vec<(u32, Vec<u32>)> {
    vec![r!(19; 1), r!(59), r!(27; 360, 576), r!(6; 360, 144, 1440, 576, 3, 1440, 576, 1440, 144, 360, 144), r!(61), r!(60), r!(67; 1)]
}

/// (owner ruling Q44 (b) D5): a red fill under the clip: the clip's comment and GDI records, the item in inches
/// with the frame's index 2, then the pop's comment that closes the item and restores the clip, and the end's reset.
#[test]
fn v30_a_clipped_item_closes_before_its_clip_s_restore() {
    let mut t = target_dual(2.0, 0.5);
    t.push_clip(&v27_clip());
    t.fill(&poly(&[(0.5, 0.2), (1.5, 0.2), (1.5, 0.3), (0.5, 0.3)], true), &Paint::Solid(RED), true);
    t.pop_clip();
    let bytes = t.finish().unwrap();
    let w = words(&bytes);
    assert_eq!(w[FIRST], v27_clip_comment());
    assert_eq!(w[FIRST][1], 104);
    assert_eq!(tail(&bytes, FIRST + 1)[..8], [vec![r!(33)], v27_gdi_clip()].concat()[..]);
    let item =
        comment(&[open(2, &IN), path_rec(0, &[(0.5, 0.3), (1.5, 0.3), (1.5, 0.2), (0.5, 0.2)], &[0x00, 0x01, 0x01, 0x81]), fill_rec(0xFFFF_0000)]);
    assert_eq!(w[FIRST + 9], item);
    assert_eq!(w[FIRST + 9][1], 180);
    // The fill's GDI records: the brush and the path bracket under the clip's fill rule (`ALTERNATE`, already in force: writes it
    // again only when it differs), and `EMR_FILLPATH`. No `EMR_RESTOREDC` lies between the clip's `EMR_SETPOLYFILLMODE` and the fill (the
    // item's frame is EMF+), so V30 is 38 records and 1,256 bytes, not the 39 and 1,268 of the spec's vector, which counts the fill rule again.
    let types: Vec<u32> = records(&bytes).iter().map(|r| r.ty).collect();
    assert_eq!(&types[FIRST + 10..FIRST + 18], &[39, 37, 59, 27, 6, 61, 60, 62]);
    assert_eq!(w[FIRST + 18], comment(&[close(2), prec(0x4026, 0, &[1])]));
    assert_eq!(w[FIRST + 18][1], 120);
    assert_eq!(tail(&bytes, FIRST + 19)[..3], [r!(37; 0x8000_0005u32), r!(40; 3), r!(34; -1)]);
    assert_eq!(w[FIRST + 22], end(None));
    assert_eq!(w[FIRST + 22][1], 64);
    assert_eq!((records(&bytes).len(), bytes.len()), (38, 1_256));
    let pic = read_plus(&bytes);
    assert_eq!(pic.items.len(), 1);
    let clip = &pic.clips[pic.items[0].clip as usize];
    assert!(!clip.parts.is_empty(), "the fill is cut by the clip");
}

// ---- Text, the reference app's way (owner ruling 2026-11-30, Q43-A revised): GDI in a GetDC section, no EMF+ text ----

/// The text items of a picture.
fn texts(pic: &Picture) -> Vec<diacraft_metafile::TextItem> {
    pic.items.iter().filter_map(|i| if let Drawn::Text(t) = &i.drawn { Some((**t).clone()) } else { None }).collect()
}

/// No EMF+ text record (`DrawString` 0x401C, `DrawDriverString` 0x4036) and no font object (type 6) in the file.
fn no_plus_text(bytes: &[u8]) {
    let recs = plus_records(bytes).concat();
    assert!(!recs.iter().any(|r| r.0 == 0x401C || r.0 == 0x4036), "an EMF+ text record");
    assert!(!recs.iter().any(|r| r.0 == 0x4008 && r.1 >> 8 == 6), "an EMF+ font");
}

/// The origins of a text item.
fn origins(t: &diacraft_metafile::TextItem) -> Vec<[f64; 2]> {
    let diacraft_metafile::Placement::Origins(o) = &t.placement else { panic!("origins") };
    o.clone()
}

/// The run in a Dual file is its GDI records in a GetDC section in a frame of the identity, which saves, resets the clip and sets
/// the prologue again; a player of EMF+ draws it once, at the places, and there is no EMF+ text.
#[test]
fn v26_a_run_is_gdi_text_in_a_section_drawn_once() {
    let (f, l) = crate::text::v5();
    let mut t = target_dual(2.0, 0.5);
    assert!(t.text_run(&crate::text::run(&f, &l, Affine::translate((0.25, 0.25)))));
    let bytes = t.finish().unwrap();
    assert_eq!((records(&bytes).len(), bytes.len()), (34, 1_408));
    let w = words(&bytes);
    assert_eq!(w[FIRST], comment(&[open(1, &I), prec(0x4004, 0, &[])]));
    assert_eq!(tail(&bytes, FIRST + 1)[..10], [vec![r!(33), r!(75; 0, 5)], prologue(192, 48)].concat()[..]);
    let types: Vec<u32> = records(&bytes).iter().map(|r| r.ty).collect();
    assert_eq!(&types[FIRST + 11..], &[82, 37, 24, 84, 37, 40, 34, 70, 14]);
    assert_eq!(w[32], end(Some(1)));
    // The run's cell in device pixels, in the section as in a plain file.
    assert_eq!(check_the_text_bounds(&bytes), vec![[24, 11, 60, 28]]);
    no_plus_text(&bytes);
    let pic = read_plus(&bytes);
    let found = texts(&pic);
    assert_eq!(found.len(), 1, "drawn once");
    assert_eq!(found[0].text, "Abç✓");
    assert!(found[0].background.is_none(), "no background");
    let o = origins(&found[0]);
    assert!((o[0][0] - 24.0).abs() < 1.0e-9 && (o[0][1] - 24.0).abs() < 1.0e-9, "{o:?}");
    assert!((o[3][0] - 48.0).abs() < 1.0e-9, "{o:?}");
    let half = read(&gdi_half(&bytes));
    assert_eq!(texts(&half).len(), 1, "the GDI half draws it once too");
    assert_eq!(origins(&texts(&half)[0]), o);
}

/// The run under a clip: the clip's comment and GDI records, then the run in a section of frame index 2 that resets the clip and
/// lays it again, then the pop's comment that closes the section's frame and restores the clip.
#[test]
fn v27_a_run_under_a_clip_is_in_a_section_that_lays_the_clip_again() {
    let (f, l) = crate::text::v5();
    let mut t = target_dual(2.0, 0.5);
    t.push_clip(&v27_clip());
    assert!(t.text_run(&crate::text::run(&f, &l, Affine::translate((0.25, 0.25)))));
    t.pop_clip();
    let bytes = t.finish().unwrap();
    assert_eq!((records(&bytes).len(), bytes.len()), (52, 1_796));
    let w = words(&bytes);
    assert_eq!(w[FIRST], v27_clip_comment());
    assert_eq!(w[FIRST + 9], comment(&[open(2, &I), prec(0x4004, 0, &[])]));
    assert_eq!(tail(&bytes, FIRST + 10)[..17], [vec![r!(33), r!(75; 0, 5)], prologue(192, 48), v27_gdi_clip()].concat()[..]);
    assert_eq!(w[48], comment(&[close(2), prec(0x4026, 0, &[1])]));
    assert_eq!(w[50], end(None));
    assert_eq!(check_the_text_bounds(&bytes), vec![[24, 11, 60, 28]], "the cell, not the clip's box");
    no_plus_text(&bytes);
    let pic = read_plus(&bytes);
    assert_eq!(texts(&pic).len(), 1, "drawn once");
    let clip = &pic.clips[pic.items[0].clip as usize];
    assert_eq!(clip.parts.len(), 1, "the section's own clip, laid once after the reset");
}

/// A labelled rectangle: the item and the records, then the label in a section whose comment closes the rectangle's frame and
/// opens its own; three items in a player of EMF+, the label once.
#[test]
fn v28_a_labelled_rectangle_draws_its_label_once() {
    let f = crate::text::face("Quillsans", "Alpha");
    let l = crate::text::laid(&f, "Alpha", &[0.0, 0.10, 0.17, 0.27, 0.37], 0.10);
    let mut t = target_dual(2.0, 1.0);
    v1_draw(&mut t);
    assert!(t.text_run(&crate::text::run(&f, &l, Affine::translate((0.75, 0.45)))));
    let bytes = t.finish().unwrap();
    assert_eq!((records(&bytes).len(), bytes.len()), (51, 2_076));
    let w = words(&bytes);
    assert_eq!(w[FIRST], v21_comment());
    let types: Vec<u32> = records(&bytes).iter().map(|r| r.ty).collect();
    assert_eq!(&types[FIRST + 14..FIRST + 20], &[91, 37, 40, 70, 33, 75], "the outline, the brush's clean-up, then the section");
    assert_eq!(w[FIRST + 17], comment(&[close(1), open(1, &I), prec(0x4004, 0, &[])]));
    assert_eq!(w[FIRST + 17][1], 204);
    assert_eq!(w[49], end(Some(1)));
    // The label's cell from (1080, 792) twips over 677, in its section.
    assert_eq!(check_the_text_bounds(&bytes), vec![[72, 40, 118, 56]]);
    no_plus_text(&bytes);
    let pic = read_plus(&bytes);
    assert_eq!(pic.items.len(), 3, "the fill, the line and the label");
    let found = texts(&pic);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].text, "Alpha");
    let want = [72.0, 81.6, 88.333, 97.933, 107.533];
    let o = origins(&found[0]);
    assert_eq!(o.len(), want.len(), "five origins");
    for (o, x) in o.iter().zip(want) {
        assert!((o[0] - x).abs() < 1.0e-3 && (o[1] - 52.8).abs() < 1.0e-9, "{o:?}");
    }
}

// ---- Text above 12 pt in a Dual file ----

/// The comments of a file, which carry its EMF+ records.
fn comments(bytes: &[u8]) -> Vec<Vec<u32>> {
    words(bytes).into_iter().filter(|w| w[0] == 70).collect()
}

/// V32 in a Dual file: the section with the run's five steps in it, and the EMF+ records byte for byte.
#[test]
fn v33_a_run_above_12_pt_in_a_dual_file() {
    let (f, l) = crate::text::v5();
    let at = Affine::translate((0.25, 0.25));
    let draw = |pt: f64| {
        let mut t = target_dual(2.0, 0.5);
        assert!(t.text_run(&crate::text::run_at(&f, &l, at, pt)));
        t.finish().unwrap()
    };
    let (bytes, small) = (draw(15.0), draw(12.0));
    assert_eq!((records(&bytes).len(), bytes.len()), (36, 1_440));
    assert_eq!(comments(&bytes), comments(&small), "The EMF+ records");
    let w = words(&bytes);
    assert_eq!(w[FIRST], comment(&[open(1, &I), prec(0x4004, 0, &[])]));
    assert_eq!(tail(&bytes, FIRST + 1)[..10], [vec![r!(33), r!(75; 0, 5)], prologue(192, 48)].concat()[..]);
    // The plain file's records of the run, from the map to the map back.
    let mut plain = crate::support::target(2.0, 0.5);
    assert!(plain.text_run(&crate::text::run_at(&f, &l, at, 15.0)));
    let plain = plain.finish().unwrap();
    assert_eq!(tail(&bytes, FIRST + 11)[..8], tail(&plain, 9)[..8]);
    assert_eq!(tail(&bytes, FIRST + 19)[..1], [r!(34; -1)]);
    assert_eq!(w[34], end(Some(1)));
    no_plus_text(&bytes);
    assert_eq!(check_the_text_map(&bytes), 1);
    assert_eq!(check_the_text_bounds(&bytes), vec![[24, 8, 60, 28]]);
    for pic in [read_plus(&bytes), read(&gdi_half(&bytes))] {
        let found = texts(&pic);
        assert_eq!(found.len(), 1, "drawn once");
        assert_eq!((found[0].size, found[0].text.as_str()), (150.0, "Abç✓"));
        let o = origins(&found[0]);
        assert!((o[0][0] - 24.0).abs() < 1.0e-9 && (o[3][0] - 48.0).abs() < 1.0e-9, "{o:?}");
    }
}

/// In a Dual file: the three runs and the picture share one section, and each run above 12 pt has its own map.
#[test]
fn v35_labels_of_different_sizes_in_one_section_of_a_dual_file() {
    let mut t = target_dual(2.0, 1.0);
    crate::text::v35_draw(&mut t);
    let bytes = t.finish().unwrap();
    assert_eq!((records(&bytes).len(), bytes.len()), (49, 2_560));
    let types: Vec<u32> = records(&bytes).iter().skip(FIRST).map(|r| r.ty).collect();
    assert_eq!(types.iter().filter(|t| **t == 33).count(), 1, "one section: {types:?}");
    assert_eq!(check_the_text_map(&bytes), 2);
    assert_eq!(check_the_text_bounds(&bytes), vec![[24, 11, 36, 28], [24, 33, 36, 52], [24, 42, 36, 80]]);
    no_plus_text(&bytes);
    let pic = read_plus(&bytes);
    assert_eq!(texts(&pic).iter().map(|t| t.size).collect::<Vec<_>>(), vec![240.0, 140.0, 140.0]);
    assert_eq!(pic.items.len(), 4);
    assert_eq!(read(&gdi_half(&bytes)).items.len(), 4);
}

/// A 15 pt run under a clip: the clip's records and the ones laid again in the section are those of the 12 pt run's file, in twips,
/// and the run's five steps come after them.
#[test]
fn v39_a_run_above_12_pt_under_a_clip() {
    let (f, l) = crate::text::v5();
    let draw = |pt: f64| {
        let mut t = target_dual(2.0, 0.5);
        t.push_clip(&v27_clip());
        assert!(t.text_run(&crate::text::run_at(&f, &l, Affine::translate((0.25, 0.25)), pt)));
        t.pop_clip();
        t.finish().unwrap()
    };
    let (bytes, v27) = (draw(15.0), draw(12.0));
    assert_eq!((records(&bytes).len(), bytes.len()), (54, 1_828));
    let (new, old) = (tail(&bytes, 0), tail(&v27, 0));
    // Everything to the run's map, the clip's records and the ones laid again among them, is the 12 pt run's file's, the header's counts aside.
    let map = FIRST + 10 + 17;
    assert_eq!(new[1..map], old[1..map]);
    assert_eq!(new[map..map + 1], [r!(11; 384, 96)]);
    assert_eq!(new[map + 8..], old[map + 6..], "and everything after the run");
    assert_eq!(check_the_text_map(&bytes), 1);
    assert_eq!(check_the_text_bounds(&bytes), vec![[24, 8, 60, 28]]);
    no_plus_text(&bytes);
    let pic = read_plus(&bytes);
    let found = texts(&pic);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].size, 150.0);
    let clip = &pic.clips[pic.items[0].clip as usize];
    assert_eq!(clip.parts.len(), 1);
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for s in &clip.parts[0].path.segs {
        if let Seg::Move(p) | Seg::Line(p) = s {
            (x0, y0, x1, y1) = (x0.min(p[0]), y0.min(p[1]), x1.max(p[0]), y1.max(p[1]));
        }
    }
    assert!((x0 - 24.0).abs() < 1.0e-3 && (x1 - 96.0).abs() < 1.0e-3 && (y0 - 9.6).abs() < 1.0e-3 && (y1 - 38.4).abs() < 1.0e-3);
}

/// The owner's ruling Q58 (a): nothing else of an EMF changes. A picture with a fill and its line, a clip, a picture, a see-through fill over
/// a label above 12 pt: every record but the label's own is the one of the same picture with a 12 pt label, the EMF+ records among them.
#[test]
fn text_above_12_pt_changes_no_record_but_the_label_s() {
    let (f, l) = crate::text::v5();
    let green = Rgba { r: 0, g: 192, b: 0, a: 128 };
    let scene = |pt: f64, dual: bool| {
        let mut t = if dual { target_dual(2.0, 1.0) } else { crate::support::target(2.0, 1.0) };
        v1_draw(&mut t);
        t.push_clip(&v27_clip());
        assert!(t.text_run(&crate::text::run_at(&f, &l, Affine::translate((0.25, 0.25)), pt)));
        t.image(&pixmap(2, 1, &[255, 0, 0, 255, 0, 0, 255, 255]), v7_place(2.0, 1.0));
        t.fill(&poly(&[(0.2, 0.1), (0.9, 0.1), (0.9, 0.45), (0.2, 0.45)], true), &Paint::Solid(green), false);
        t.pop_clip();
        v1_draw(&mut t);
        t.finish().unwrap()
    };
    // The records that say nothing of a run's font, map or letters: the header's counts aside.
    let rest = |bytes: &[u8]| -> Vec<(u32, Vec<u32>)> {
        records(bytes)
            .iter()
            .skip(1)
            .filter(|r| !matches!(r.ty, 11 | 24 | 82 | 84) && !(matches!(r.ty, 37 | 40) && [5, 6, 0x8000_000E].contains(&r.words()[0])))
            .map(|r| (r.ty, r.words()))
            .collect()
    };
    for dual in [false, true] {
        let (small, large) = (scene(12.0, dual), scene(18.0, dual));
        assert_ne!(small, large);
        assert_eq!(check_the_text_map(&large), 2, "the label and its redraw");
        assert_eq!(check_the_text_bounds(&small), vec![[24, 59, 60, 76]; 2], "the 12 pt label and its redraw");
        assert_eq!(check_the_text_bounds(&large), vec![[24, 52, 60, 77]; 2], "the 18 pt label and its redraw");
        assert_eq!(rest(&small), rest(&large), "dual {dual}");
        assert_eq!(small[8..40], large[8..40], "the bounds and the frame");
    }
}
