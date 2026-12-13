//! BMP files: the one reader of a BMP's headers and pixels. `decode_bmp` gives the straight RGBA
//! every drawn output takes, and `no_visible_pixels` says, from the same reading of the headers, whether every pixel's alpha is 0, without
//! decoding a colour.
//!
//! * **Headers.** The 14-byte file header, then a core (12), `BITMAPINFOHEADER` (40) or later (52, 56, 108, 124) header.
//!   1, 4, 8, 16, 24 and 32 bits; uncompressed, by bit fields (`BI_BITFIELDS`) or by four bit fields (`BI_ALPHABITFIELDS`, 6). Run-length,
//!   JPEG and PNG bitmaps are refused. Rows run bottom-up unless the height is negative.
//! * **Colour masks**: with bit fields, at file offset 54, after a 40-byte header or inside a later one. Under `BI_RGB` the standard
//!   layout, whatever a later header holds there.
//! * **Alpha** (the owner's revised ruling): the fourth byte of a 32-bit pixel is alpha, even when it is 0 in
//!   every pixel and whatever its header. Under bit fields, a header of 56 bytes or more and `BI_ALPHABITFIELDS` take it from their alpha mask
//!   at file offset 66 instead, with 16 bits as with 32. 1, 4, 8 and 24 bits, the core header and a 16-bit bitmap with no alpha mask are
//!   opaque.
//! * **Where the pixels start**: the larger of `bfOffBits` and the end of the headers, masks and colour table: a writer's
//!   `bfOffBits` that points at the masks does not move the picture.
//! * **Straight colour** (the owner's ruling): the colour of a bitmap with alpha is always straight, as the reference
//!   app reads it.
//!
//! The two choices the owner may still rule on (owner questions and 5) are each one small function: `pixel_start` and
//! `alpha_from_mask`.
//!
//! **Hostile bytes.** Every read is within the bytes there are; the size is checked against the picture limits before a pixel is allocated,
//! and the rows against the file's length before one is read.

use crate::limits::MAX_PICTURE_BYTES;
use crate::picture::{Raw, agree, check_size};

/// Uncompressed.
const BI_RGB: u32 = 0;
/// Three colour masks.
const BI_BITFIELDS: u32 = 3;
/// Four masks: red, green, blue and alpha.
const BI_ALPHABITFIELDS: u32 = 6;

/// The size of the file header.
const FILE_HEADER: usize = 14;
/// Where the colour masks are: after a 40-byte header, or inside a later one.
const MASKS_AT: usize = 54;
/// Where the alpha mask is: inside a header of 56 bytes or more, or the fourth mask after a 40-byte header with `BI_ALPHABITFIELDS`.
const ALPHA_MASK_AT: usize = 66;
/// The smallest header that holds an alpha mask.
const HEADER_WITH_ALPHA: usize = 56;
/// The fourth byte of a 32-bit pixel.
const FOURTH_BYTE: u32 = 0xFF00_0000;

/// What a BMP's headers say of its pixels, checked against its bytes.
struct Layout {
    width: u32,
    height: u32,
    top_down: bool,
    bits: u32,
    /// The red, green and blue masks of a 16-bit or 32-bit pixel.
    masks: [u32; 3],
    /// The alpha mask of a 16-bit or 32-bit pixel; `None` for a bitmap with no alpha, whose every pixel is opaque.
    alpha: Option<u32>,
    /// The colour table of a bitmap of 1, 4 or 8 bits: where it starts, its entries' size (3 after a core header, else 4) and how many.
    table_at: usize,
    entry: usize,
    entries: usize,
    /// Where the first row in the file starts, and the bytes of a row, padded to four.
    start: usize,
    stride: usize,
}

impl Layout {
    /// The bytes of the `n`th row in the file.
    fn row<'b>(&self, bytes: &'b [u8], n: usize) -> Option<&'b [u8]> {
        let from = self.start.checked_add(n.checked_mul(self.stride)?)?;
        bytes.get(from..from.checked_add(self.stride)?)
    }
}

fn le16(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from(u16::from_le_bytes([*bytes.get(at)?, *bytes.get(at.checked_add(1)?)?])))
}

fn le32(bytes: &[u8], at: usize) -> Option<u32> {
    let b = bytes.get(at..at.checked_add(4)?)?;
    Some(u32::from_le_bytes([*b.first()?, *b.get(1)?, *b.get(2)?, *b.get(3)?]))
}

fn cut_short() -> String {
    "a BMP that is cut short".to_owned()
}

/// What the file header and the info header say.
struct Header {
    /// `bfOffBits`.
    off_bits: usize,
    /// The info header's size.
    size: usize,
    width: u32,
    /// The height as written: a negative one is a bitmap stored top-down.
    raw_height: i64,
    bits: u32,
    compression: u32,
    colors_used: usize,
}

/// Reads the file header and the info header. A core header (12 bytes) has no compression and no colour count; a header of another size
/// below 40 is refused.
fn header(bytes: &[u8]) -> Result<Header, String> {
    let bad = cut_short;
    let word = |at: usize| le32(bytes, at).ok_or_else(bad);
    let half = |at: usize| le16(bytes, at).ok_or_else(bad);
    let off_bits = usize::try_from(word(10)?).map_err(|_| bad())?;
    let size = usize::try_from(word(14)?).map_err(|_| bad())?;
    if size == 12 {
        return Ok(Header {
            off_bits,
            size,
            width: half(18)?,
            raw_height: i64::from(half(20)?),
            bits: half(24)?,
            compression: BI_RGB,
            colors_used: 0,
        });
    }
    if size < 40 {
        return Err("a BMP with a header of an unknown size".to_owned());
    }
    let colors_used = usize::try_from(word(46)?).map_err(|_| bad())?;
    let raw_height = i64::from(word(22)?.cast_signed());
    Ok(Header { off_bits, size, width: word(18)?, raw_height, bits: half(28)?, compression: word(30)?, colors_used })
}

/// The red, green and blue masks of a 16-bit or 32-bit pixel: with bit fields, the three at file offset 54; under `BI_RGB`, the
/// standard layout, whatever a later header holds there.
fn colour_masks(bytes: &[u8], head: &Header) -> Result<[u32; 3], String> {
    if head.compression == BI_RGB {
        return Ok(if head.bits == 16 { [0x7C00, 0x03E0, 0x001F] } else { [0x00FF_0000, 0x0000_FF00, 0x0000_00FF] });
    }
    let word = |at: usize| le32(bytes, at).ok_or_else(cut_short);
    Ok([word(MASKS_AT)?, word(MASKS_AT + 4)?, word(MASKS_AT + 8)?])
}

/// The alpha mask of a 16-bit or 32-bit pixel, `None` for a bitmap with no alpha. A 32-bit `BI_RGB` bitmap takes the
/// fourth byte, whatever its header (the owner's revised ruling). Under bit fields a header of 56 bytes or more, and
/// `BI_ALPHABITFIELDS`, take the alpha mask at file offset 66; a 40-byte header with `BI_BITFIELDS` takes the fourth byte when no colour mask
/// does, and a 16-bit pixel has none.
fn alpha_mask(bytes: &[u8], head: &Header, masks: &[u32; 3]) -> Result<Option<u32>, String> {
    if !matches!(head.bits, 16 | 32) || head.size == 12 {
        return Ok(None);
    }
    if head.bits == 32 && head.compression == BI_RGB {
        return Ok(Some(FOURTH_BYTE));
    }
    if head.size >= HEADER_WITH_ALPHA || head.compression == BI_ALPHABITFIELDS {
        return Ok(alpha_from_mask(le32(bytes, ALPHA_MASK_AT).ok_or_else(cut_short)?));
    }
    Ok((head.bits == 32 && masks.iter().all(|m| m & FOURTH_BYTE == 0)).then_some(FOURTH_BYTE))
}

/// The colour table: its entries' size (3 after a core header, else 4) and how many. 1, 4 and 8 bits index a table of the colours used, or
/// of all their values when that is 0; a true-colour bitmap may hold an optional table of the colours used, which is stepped over.
fn table(head: &Header) -> (usize, usize) {
    let entry = if head.size == 12 { 3 } else { 4 };
    if head.bits > 8 {
        return (entry, head.colors_used);
    }
    let all = 1usize << head.bits;
    (entry, if head.colors_used == 0 { all } else { head.colors_used.min(all) })
}

/// Reads the headers of a BMP: its size, checked against the picture limits and against `expect`, how its
/// pixels are read, and where they are, checked against the bytes there are.
fn layout(bytes: &[u8], expect: Option<(u32, u32)>) -> Result<Layout, String> {
    let head = header(bytes)?;
    let (width, bits, compression) = (head.width, head.bits, head.compression);
    let height = u32::try_from(head.raw_height.unsigned_abs()).map_err(|_| "a BMP too tall".to_owned())?;
    check_size(width, height)?;
    agree(width, height, expect)?;
    if !matches!(bits, 1 | 4 | 8 | 16 | 24 | 32) || !matches!(compression, BI_RGB | BI_BITFIELDS | BI_ALPHABITFIELDS) {
        return Err(format!("a BMP of {bits} bits and compression {compression}"));
    }
    let masks = colour_masks(bytes, &head)?;
    let alpha = alpha_mask(bytes, &head, &masks)?;
    // The masks after a 40-byte header come before the colour table; a later header holds them.
    let masks_len = match (head.size, compression) {
        (40, BI_BITFIELDS) => 12,
        (40, BI_ALPHABITFIELDS) => 16,
        _ => 0,
    };
    let (entry, entries) = table(&head);
    let table_at = FILE_HEADER.checked_add(head.size).and_then(|at| at.checked_add(masks_len)).ok_or_else(cut_short)?;
    let start = entries.checked_mul(entry).and_then(|len| pixel_start(head.off_bits, table_at, len)).ok_or_else(cut_short)?;
    let stride = usize::try_from((u64::from(width) * u64::from(bits)).div_ceil(32) * 4).map_err(|_| "a BMP too wide".to_owned())?;
    let all = usize::try_from(height).ok().and_then(|rows| stride.checked_mul(rows));
    if all.and_then(|all| start.checked_add(all)).is_none_or(|end| end > bytes.len()) {
        return Err(cut_short());
    }
    let entries = if bits <= 8 { entries } else { 0 };
    Ok(Layout { width, height, top_down: head.raw_height < 0, bits, masks, alpha, table_at, entry, entries, start, stride })
}

/// **Where the pixels start** (owner question, option (a)): the larger of `bfOffBits` and the end of the headers, masks and
/// colour table, `headers_end` (the table's start) and `table_len` past it. `None` past what an address holds.
fn pixel_start(off_bits: usize, headers_end: usize, table_len: usize) -> Option<usize> {
    Some(off_bits.max(headers_end.checked_add(table_len)?))
}

/// **An alpha mask's alpha** (the owner's revised ruling on keeps option (a) under bit fields): a mask of 0 says the
/// bitmap has no alpha, and every pixel is opaque.
fn alpha_from_mask(mask: u32) -> Option<u32> {
    (mask != 0).then_some(mask)
}

/// A channel of a 16-bit or 32-bit pixel: `value` ANDed with `mask`, shifted down by the mask's trailing zeros and scaled to 0 to
/// 255, rounded down. A colour mask of 0 gives 255.
pub(crate) fn channel(value: u32, mask: u32) -> u8 {
    if mask == 0 {
        return 255;
    }
    let shift = mask.trailing_zeros();
    let max = u64::from(mask >> shift);
    let got = u64::from((value & mask) >> shift);
    // `got` is at most `max`, which is at least 1: the share is at most 255.
    u8::try_from(got * 255 / max.max(1)).unwrap_or(u8::MAX)
}

/// The 16-bit or 32-bit value of pixel `x` of a row.
fn value(line: &[u8], x: usize, bits: u32) -> Option<u32> {
    if bits == 16 {
        let at = x.checked_mul(2)?;
        le16(line, at)
    } else {
        let at = x.checked_mul(4)?;
        le32(line, at)
    }
}

/// The straight RGBA of pixel `x` of a row: a colour of the table for 1, 4 and 8 bits, three bytes for 24, and the masks' channels for 16
/// and 32. `None` past the row.
fn pixel(lay: &Layout, palette: &[[u8; 3]], line: &[u8], x: usize) -> Option<[u8; 4]> {
    let byte = |at: usize| line.get(at).copied();
    let indexed = |i: u8| {
        let [r, g, b] = palette.get(usize::from(i)).copied().unwrap_or([0; 3]);
        [r, g, b, 255]
    };
    Some(match lay.bits {
        1 => indexed(byte(x / 8)? >> (7 - x % 8) & 1),
        4 => indexed(if x.is_multiple_of(2) { byte(x / 2)? >> 4 } else { byte(x / 2)? & 15 }),
        8 => indexed(byte(x)?),
        24 => [byte(x * 3 + 2)?, byte(x * 3 + 1)?, byte(x * 3)?, 255],
        bits => {
            let v = value(line, x, bits)?;
            let [r, g, b] = lay.masks;
            [channel(v, r), channel(v, g), channel(v, b), lay.alpha.map_or(255, |a| channel(v, a))]
        }
    })
}

/// A BMP decoded to straight RGBA: `expect` is the size a caller counted from the header, which the decoder holds the body to.
pub(crate) fn decode_bmp(bytes: &[u8], expect: Option<(u32, u32)>) -> Result<Raw, String> {
    let lay = layout(bytes, expect)?;
    let palette: Vec<[u8; 3]> = (0..lay.entries)
        .map(|i| {
            let at = lay.table_at.saturating_add(i.saturating_mul(lay.entry));
            // An entry is blue, green and red, then a byte that is no part of the colour.
            bytes.get(at..at.saturating_add(3)).and_then(|b| Some([*b.get(2)?, *b.get(1)?, *b.first()?])).unwrap_or([0; 3])
        })
        .collect();
    let (width, height) = (lay.width as usize, lay.height as usize);
    let mut rgba = vec![0u8; width * height * 4];
    for (row, out_row) in rgba.chunks_exact_mut(width * 4).enumerate() {
        let source_row = if lay.top_down { row } else { height - 1 - row };
        let line = lay.row(bytes, source_row).ok_or_else(cut_short)?;
        for (x, out) in out_row.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            *out = pixel(&lay, &palette, line, x).ok_or_else(cut_short)?;
        }
    }
    Ok(Raw { width: lay.width, height: lay.height, rgba })
}

/// **Whether a picture has no visible pixels**: a BMP whose every pixel's alpha is 0, read by the rows of `decode_bmp` without
/// decoding a colour. `false` for bytes past the picture limits, a BMP that does not decode or has no alpha, and any other format.
#[must_use]
pub fn no_visible_pixels(bytes: &[u8]) -> bool {
    if bytes.len() > MAX_PICTURE_BYTES || !bytes.starts_with(b"BM") {
        return false;
    }
    let Ok(lay) = layout(bytes, None) else { return false };
    let Some(mask) = lay.alpha else { return false };
    let (width, height) = (lay.width as usize, lay.height as usize);
    (0..height).all(|n| lay.row(bytes, n).is_some_and(|line| (0..width).all(|x| value(line, x, lay.bits).is_some_and(|v| v & mask == 0))))
}

#[cfg(test)]
mod tests;

#[cfg(kani)]
mod kani_proofs {
    //! The reader of a BMP's headers on hostile bytes. `std::fmt::format` is stubbed by an
    //! empty text: only the words of a refusal are made with it, and no law here reads them.
    //!
    //! **Not proved here:** the colour of a 16-bit or 32-bit pixel against the formula of for every mask (the bound `r * max <= got * 255 < (r + 1) * max` is
    //! a second divider beside the code's, the trap of a second circuit; masks of whole bytes are proved instead), and `decode_bmp` against `no_visible_pixels` (a bitmap of two by one
    //! pixels in 146 symbolic bytes ran out of 20 GB at every header size, with `channel` stubbed by its laws). Their unit tests hold them.
    use super::*;
    use crate::limits::MAX_PICTURE_PIXELS;

    fn no_text(_: std::fmt::Arguments<'_>) -> String {
        String::new()
    }

    /// A channel for **every** value and mask: never a panic; 255 for a mask of 0; 0 when the value holds none of the mask's bits, and 255 when it holds them all.
    #[kani::proof]
    fn a_channel_of_a_pixel_is_255_for_no_mask_0_for_none_of_its_bits_and_255_for_all() {
        let (value, mask): (u32, u32) = (kani::any(), kani::any());
        let got = channel(value, mask);
        if mask == 0 {
            assert!(got == 255);
        } else if value & mask == 0 {
            assert!(got == 0);
        } else if value & mask == mask {
            assert!(got == 255);
        }
        kani::cover!(mask == 0, "no mask");
        kani::cover!((mask != 0) & (value & mask == mask), "every bit of the mask");
        kani::cover!((mask != 0) & (value & mask == 0), "none of the bits");
        kani::cover!((mask != 0) & (value & mask != 0) & (value & mask != mask), "some of the bits");
    }

    /// A channel for **every** value and mask that is not 0: 255 only when the value holds all of the mask's bits, and for a mask of at most eight bits 0 only when
    /// it holds none (a wider mask rounds a small share down to 0).
    #[kani::proof]
    #[kani::solver(kissat)]
    fn a_channel_of_a_pixel_is_255_only_for_all_of_its_bits_and_0_only_for_none_of_a_byte() {
        let (value, mask): (u32, u32) = (kani::any(), kani::any());
        kani::assume(mask != 0);
        let got = channel(value, mask);
        if got == 255 {
            assert!(value & mask == mask);
        }
        let narrow = (mask >> mask.trailing_zeros()) <= 255;
        if got == 0 && narrow {
            assert!(value & mask == 0);
        }
        kani::cover!((value & mask != mask) & (got == 254), "all but a share of the bits");
        kani::cover!(!narrow & (got == 0) & (value & mask != 0), "a small share of a wide mask");
    }

    /// A channel whose mask is one whole byte of the pixel (the masks of every 24-bit and 32-bit layout DiaCraft writes, and of the standard layout) is that
    /// byte, for **every** value and each of the four bytes.
    #[kani::proof]
    fn a_channel_of_a_mask_of_one_whole_byte_is_that_byte() {
        let value: u32 = kani::any();
        let byte: u32 = kani::any();
        kani::assume(byte < 4);
        let shift = byte * 8;
        assert!(channel(value, 0xFF << shift) == (value >> shift) as u8);
        kani::cover!(byte == 0, "the lowest byte");
        kani::cover!(byte == 3, "the highest byte");
    }

    /// Where the pixels start (owner question (a)) for **every** `bfOffBits`, end of the headers and length of the colour table: the larger of
    /// `bfOffBits` and the table's end, so never before either; `None` exactly when the table's end is past what an address holds.
    #[kani::proof]
    fn the_pixels_start_at_the_later_of_bf_off_bits_and_the_end_of_the_colour_table() {
        let (off, end, len): (usize, usize, usize) = (kani::any(), kani::any(), kani::any());
        match pixel_start(off, end, len) {
            Some(start) => {
                let table_end = end.checked_add(len);
                assert!(table_end.is_some_and(|table_end| start >= table_end && (start == table_end || start == off)));
                assert!(start >= off);
                kani::cover!(start == off, "bfOffBits is later");
                kani::cover!(start != off, "the table's end is later");
            }
            None => {
                assert!(end.checked_add(len).is_none());
                kani::cover!(true, "past what an address holds");
            }
        }
    }

    /// An alpha mask's alpha (owner question (a)) for **every** mask: none exactly for 0, else the mask itself.
    #[kani::proof]
    fn an_alpha_mask_of_0_says_no_alpha_and_any_other_is_the_mask() {
        let mask: u32 = kani::any();
        match alpha_from_mask(mask) {
            Some(alpha) => {
                assert!(mask != 0 && alpha == mask);
            }
            None => {
                assert!(mask == 0);
            }
        }
        kani::cover!(mask == 0, "a mask of 0");
        kani::cover!(mask == FOURTH_BYTE, "the fourth byte");
    }

    /// Reads the headers of `bytes`, and for a BMP they let through checks what the decoder takes from them: a size from 1 by 1 within the picture limits, a known
    /// depth, every row within the bytes, and a colour table that ends where the pixels start or before.
    fn check_layout(bytes: &[u8]) {
        match layout(bytes, None) {
            Ok(lay) => {
                assert!(lay.width >= 1 && lay.height >= 1);
                assert!(u64::from(lay.width) * u64::from(lay.height) <= MAX_PICTURE_PIXELS);
                assert!(matches!(lay.bits, 1 | 4 | 8 | 16 | 24 | 32));
                assert!(lay.row(bytes, lay.height as usize - 1).is_some());
                if lay.entries > 0 {
                    assert!(lay.bits <= 8 && lay.entries <= 256);
                    assert!(lay.entries.checked_mul(lay.entry).and_then(|len| lay.table_at.checked_add(len)).is_some_and(|end| end <= lay.start));
                }
                kani::cover!(lay.bits == 1, "1 bit");
                kani::cover!(lay.bits == 8, "8 bits");
                kani::cover!(lay.bits == 24, "24 bits");
                kani::cover!(lay.bits == 32, "32 bits");
                kani::cover!(lay.alpha.is_some(), "a bitmap with alpha");
            }
            Err(_) => {
                kani::cover!(true, "refused");
            }
        }
    }

    /// The headers of **every** file of 70 bytes (`layout`): never a panic or an overflow, and what they let through is a picture
    /// within the limits whose every row and colour table is within the bytes.
    #[kani::proof]
    #[kani::stub(std::fmt::format, no_text)]
    #[kani::unwind(5)]
    fn the_headers_of_any_70_bytes_give_rows_and_a_colour_table_within_them() {
        let bytes: [u8; 70] = kani::any();
        check_layout(&bytes);
    }

    /// The same for every file of 70 bytes whose 40-byte header says a width and a height below 256 pixels (their high bytes are 0): the size checks with small sides.
    #[kani::proof]
    #[kani::stub(std::fmt::format, no_text)]
    #[kani::unwind(8)]
    fn the_headers_of_any_70_bytes_of_a_small_bitmap_give_rows_and_a_colour_table_within_them() {
        let mut bytes: [u8; 70] = kani::any();
        for at in [19, 20, 21, 23, 24, 25] {
            bytes[at] = 0;
        }
        check_layout(&bytes);
    }
}
