//! A template's picture as a file: the two sizes of it in one palette PNG, and the comparison of two such files that the check makes.
//!
//! **The file.** The picture at twice the tile's size ([`TWICE`]) is on top, and the one at the tile's size ([`ONCE`]) under it at the left; the rest is the
//! paper. Both share one palette of at most [`MAX_COLOURS`] colours, which is what keeps the files small: a diagram is a few flat colours and the soft edges
//! between them. The window reads the same layout (`crates/ui-egui/src/template_previews.rs`).
//!
//! **The palette.** The colours are cut down by a median cut over the colours the pixels use, each box of colours standing for its most used colour, so that a
//! flat fill keeps its colour exactly and only the soft edges move to a near one. Everything is whole numbers and sorted orders: the same pixels give the same
//! bytes.

use std::collections::BTreeMap;
use std::io::Cursor;

/// The picture at the tile's size, and at twice it, in pixels.
pub const ONCE: (u32, u32) = (112, 70);
pub const TWICE: (u32, u32) = (224, 140);
/// The side of the file: the larger picture's width, and the two pictures' heights.
pub const FILE: (u32, u32) = (TWICE.0, TWICE.1 + ONCE.1);
/// The most colours of a file's palette.
pub const MAX_COLOURS: usize = 64;

/// Opaque pixels, as `[r, g, b]`, rows from the top.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rgb {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<[u8; 3]>,
}

impl Rgb {
    pub fn filled(width: u32, height: u32, colour: [u8; 3]) -> Rgb {
        Rgb { width, height, pixels: vec![colour; width as usize * height as usize] }
    }

    /// Premultiplied RGBA laid over `paper`.
    pub fn over_paper(width: u32, height: u32, premultiplied: &[u8], paper: [u8; 3]) -> Option<Rgb> {
        if premultiplied.len() != width as usize * height as usize * 4 {
            return None;
        }
        let over = |c: u8, a: u8, p: u8| -> u8 { u8::try_from(u32::from(c) + (u32::from(p) * (255 - u32::from(a)) + 127) / 255).unwrap_or(u8::MAX) };
        let pixels = premultiplied
            .as_chunks::<4>()
            .0
            .iter()
            .map(|[r, g, b, a]| [over(*r, *a, paper[0]), over(*g, *a, paper[1]), over(*b, *a, paper[2])])
            .collect();
        Some(Rgb { width, height, pixels })
    }

    /// Lays `other` into this picture with its top left corner at `(x, y)`; what falls outside is left out.
    pub fn put(&mut self, other: &Rgb, x: u32, y: u32) {
        for row in 0..other.height {
            for column in 0..other.width {
                let (tx, ty) = (x + column, y + row);
                if tx >= self.width || ty >= self.height {
                    continue;
                }
                let from = (row * other.width + column) as usize;
                let to = (ty * self.width + tx) as usize;
                if let (Some(colour), Some(slot)) = (other.pixels.get(from).copied(), self.pixels.get_mut(to)) {
                    *slot = colour;
                }
            }
        }
    }
}

/// A box of the median cut: the colours in it, each with how many pixels use it.
struct Bin(Vec<([u8; 3], u32)>);

impl Bin {
    fn count(&self) -> u64 {
        self.0.iter().map(|(_, n)| u64::from(*n)).sum()
    }

    /// The channel along which the colours spread most, and how far.
    fn widest(&self) -> (usize, u8) {
        (0..3)
            .map(|k| {
                let low = self.0.iter().map(|(c, _)| c[k]).min().unwrap_or(0);
                let high = self.0.iter().map(|(c, _)| c[k]).max().unwrap_or(0);
                (k, high - low)
            })
            .fold((0, 0), |best, this| if this.1 > best.1 { this } else { best })
    }

    /// The colour most pixels of the box use (the lowest of equals).
    fn most_used(&self) -> [u8; 3] {
        self.0.iter().fold(([0; 3], 0), |best, &(c, n)| if n > best.1 || (n == best.1 && c < best.0) { (c, n) } else { best }).0
    }

    /// The box cut in two along its widest channel at the pixel count's middle; `None` for a box of one colour.
    fn split(mut self) -> Result<(Bin, Bin), Bin> {
        let (k, spread) = self.widest();
        if self.0.len() < 2 || spread == 0 {
            return Err(self);
        }
        self.0.sort_by_key(|(c, _)| (c[k], *c));
        let half = self.count() / 2;
        let mut seen = 0_u64;
        let mut cut = 1;
        for (i, (_, n)) in self.0.iter().enumerate() {
            seen += u64::from(*n);
            if seen >= half {
                cut = (i + 1).clamp(1, self.0.len() - 1);
                break;
            }
        }
        let high = self.0.split_off(cut);
        Ok((self, Bin(high)))
    }
}

/// The palette of `pixels`: every colour when there are at most `most`, else `most` colours a median cut finds. Sorted, so that the same colours give the
/// same palette.
pub fn palette(pixels: &[[u8; 3]], most: usize) -> Vec<[u8; 3]> {
    let mut used: BTreeMap<[u8; 3], u32> = BTreeMap::new();
    for p in pixels {
        let n = used.entry(*p).or_insert(0);
        *n = n.saturating_add(1);
    }
    let most = most.clamp(1, 256);
    if used.len() <= most {
        return used.into_keys().collect();
    }
    let mut bins = vec![Bin(used.into_iter().collect())];
    let mut whole: Vec<Bin> = Vec::new();
    // Cut the box with the most pixels (of those that can be cut) until there are enough.
    while bins.len() + whole.len() < most {
        let Some(at) = (0..bins.len()).max_by_key(|&i| (bins[i].count(), std::cmp::Reverse(i))) else { break };
        let bin = bins.swap_remove(at);
        match bin.split() {
            Ok((low, high)) => {
                bins.push(low);
                bins.push(high);
            }
            Err(one) => whole.push(one),
        }
    }
    let mut colours: Vec<[u8; 3]> = bins.iter().chain(&whole).map(Bin::most_used).collect();
    colours.sort_unstable();
    colours.dedup();
    colours
}

/// The palette entry nearest `colour` (the first of equals).
fn nearest(palette: &[[u8; 3]], colour: [u8; 3]) -> u8 {
    let distance = |p: &[u8; 3]| -> u32 { (0..3).map(|k| u32::from(p[k].abs_diff(colour[k])).pow(2)).sum() };
    let best = palette.iter().enumerate().fold((0_usize, u32::MAX), |best, (i, p)| {
        let d = distance(p);
        if d < best.1 { (i, d) } else { best }
    });
    u8::try_from(best.0).unwrap_or(0)
}

/// A palette PNG of `picture`, with at most [`MAX_COLOURS`] colours.
pub fn encode(picture: &Rgb) -> Result<Vec<u8>, String> {
    if picture.pixels.len() != picture.width as usize * picture.height as usize || picture.width == 0 || picture.height == 0 {
        return Err("the pixels do not fill the picture".to_owned());
    }
    let colours = palette(&picture.pixels, MAX_COLOURS);
    let mut lookup: BTreeMap<[u8; 3], u8> = BTreeMap::new();
    let indices: Vec<u8> = picture.pixels.iter().map(|p| *lookup.entry(*p).or_insert_with(|| nearest(&colours, *p))).collect();
    let fail = |e: png::EncodingError| e.to_string();
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, picture.width, picture.height);
    encoder.set_color(png::ColorType::Indexed);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_palette(colours.iter().flatten().copied().collect::<Vec<u8>>());
    encoder.set_deflate_compression(png::DeflateCompression::Level(9));
    encoder.set_filter(png::Filter::NoFilter);
    let mut writer = encoder.write_header().map_err(fail)?;
    writer.write_image_data(&indices).map_err(fail)?;
    writer.finish().map_err(fail)?;
    Ok(bytes)
}

/// The pixels of a PNG, of any colour type, as opaque RGB; `None` for bytes that are no PNG, or one larger than a file of a template's picture may be.
pub fn decode(bytes: &[u8]) -> Option<Rgb> {
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().ok()?;
    let (width, height) = (reader.info().width, reader.info().height);
    if width == 0 || height == 0 || width > 4 * FILE.0 || height > 4 * FILE.1 {
        return None;
    }
    let mut buf = vec![0_u8; reader.output_buffer_size()?];
    let frame = reader.next_frame(&mut buf).ok()?;
    let data = buf.get(..frame.buffer_size())?;
    let pixels: Vec<[u8; 3]> = match frame.color_type {
        png::ColorType::Rgb => data.as_chunks::<3>().0.to_vec(),
        png::ColorType::Rgba => data.as_chunks::<4>().0.iter().map(|[r, g, b, _]| [*r, *g, *b]).collect(),
        png::ColorType::Grayscale => data.iter().map(|g| [*g; 3]).collect(),
        png::ColorType::GrayscaleAlpha => data.as_chunks::<2>().0.iter().map(|[g, _]| [*g; 3]).collect(),
        png::ColorType::Indexed => return None,
    };
    (pixels.len() == width as usize * height as usize).then_some(Rgb { width, height, pixels })
}

/// How far apart two channels may be for a pixel to count as the same, and the share of pixels (in thousandths) that may be further apart, before two
/// pictures are not the same picture: the renderer's soft edges may come out a shade apart on another machine's processor, and a moved shape, another colour
/// or another master is far past both.
pub const SAME_CHANNEL: u8 = 40;
pub const SAME_SHARE_PER_MILLE: usize = 5;

/// Whether two PNGs are the same picture within [`SAME_CHANNEL`] and [`SAME_SHARE_PER_MILLE`]; the words say why not.
pub fn same_picture(held: &[u8], made: &[u8]) -> Result<(), String> {
    if held == made {
        return Ok(());
    }
    let held = decode(held).ok_or("the file is no PNG that reads")?;
    let made = decode(made).ok_or("the picture made does not read")?;
    if (held.width, held.height) != (made.width, made.height) {
        return Err(format!("it is {} by {} pixels, and the picture is {} by {}", held.width, held.height, made.width, made.height));
    }
    let apart = held.pixels.iter().zip(&made.pixels).filter(|(a, b)| (0..3).any(|k| a[k].abs_diff(b[k]) > SAME_CHANNEL)).count();
    let allowed = held.pixels.len() * SAME_SHARE_PER_MILLE / 1000;
    if apart <= allowed { Ok(()) } else { Err(format!("{apart} of its {} pixels are another colour", held.pixels.len())) }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    const PAPER: [u8; 3] = [0xEF, 0xE9, 0xDC];

    /// A picture of paper with a filled box and a ramp of soft edges: more colours than a palette holds.
    fn sample() -> Rgb {
        let mut p = Rgb::filled(FILE.0, FILE.1, PAPER);
        for y in 20..60 {
            for x in 30..90 {
                p.pixels[(y * FILE.0 + x) as usize] = [0x33, 0x66, 0x99];
            }
        }
        for x in 0..200_u32 {
            let shade = u8::try_from(x).unwrap();
            p.pixels[(100 * FILE.0 + x) as usize] = [shade, 255 - shade, shade / 2];
        }
        p
    }

    #[test]
    fn a_picture_comes_back_from_its_file_with_its_flat_colours_exact() {
        let picture = sample();
        let bytes = encode(&picture).unwrap();
        let back = decode(&bytes).unwrap();
        assert_eq!((back.width, back.height), FILE);
        assert_eq!(back.pixels[0], PAPER, "the paper is exact");
        assert_eq!(back.pixels[(30 * FILE.0 + 50) as usize], [0x33, 0x66, 0x99], "a flat fill is exact");
        let worst = back.pixels.iter().zip(&picture.pixels).map(|(a, b)| (0..3).map(|k| a[k].abs_diff(b[k])).max().unwrap()).max().unwrap();
        assert!(worst < 64, "a soft edge moves to a near colour: {worst}");
        assert_eq!(encode(&picture).unwrap(), bytes, "the same pixels give the same bytes");
        assert!(palette(&picture.pixels, MAX_COLOURS).len() <= MAX_COLOURS);
    }

    #[test]
    fn a_palette_keeps_every_colour_when_there_are_few_and_the_most_used_ones_when_there_are_many() {
        assert_eq!(palette(&[[3, 3, 3], [1, 1, 1], [3, 3, 3]], 4), [[1, 1, 1], [3, 3, 3]]);
        let mut many: Vec<[u8; 3]> = (0..=255_u8).map(|n| [n, n, n]).collect();
        many.extend(std::iter::repeat_n([200, 10, 10], 5000));
        let cut = palette(&many, 8);
        assert!(cut.len() <= 8 && cut.contains(&[200, 10, 10]), "{cut:?}");
    }

    #[test]
    fn two_files_are_the_same_picture_within_a_shade_and_not_past_it() {
        let picture = sample();
        let held = encode(&picture).unwrap();
        assert_eq!(same_picture(&held, &held), Ok(()));
        // A shade apart in a few pixels: another machine's soft edges.
        let mut shaded = picture.clone();
        for x in 30..90 {
            shaded.pixels[(20 * FILE.0 + x) as usize] = [0x40, 0x70, 0xA0];
        }
        assert_eq!(same_picture(&held, &encode(&shaded).unwrap()), Ok(()));
        // The box moved: another picture.
        let mut moved = Rgb::filled(FILE.0, FILE.1, PAPER);
        moved.put(&Rgb::filled(60, 40, [0x33, 0x66, 0x99]), 34, 20);
        let why = same_picture(&encode(&moved).unwrap(), &held).unwrap_err();
        assert!(why.contains("pixels are another colour"), "{why}");
        assert!(same_picture(b"not a picture", &held).is_err());
        let small = encode(&Rgb::filled(4, 4, PAPER)).unwrap();
        assert!(same_picture(&small, &held).unwrap_err().contains("4 by 4"));
    }

    #[test]
    fn premultiplied_pixels_are_laid_over_the_paper() {
        let pixels = [0, 0, 0, 0, 255, 0, 0, 255, 64, 0, 0, 128];
        let rgb = Rgb::over_paper(3, 1, &pixels, PAPER).unwrap();
        assert_eq!(rgb.pixels[0], PAPER, "nothing drawn: the paper");
        assert_eq!(rgb.pixels[1], [255, 0, 0], "opaque: the colour");
        assert_eq!(u32::from(rgb.pixels[2][0]), 64 + (0xEF * 127 + 127) / 255, "half: half of each");
        assert!(Rgb::over_paper(2, 2, &pixels, PAPER).is_none(), "pixels that do not fill the picture");
    }
}
