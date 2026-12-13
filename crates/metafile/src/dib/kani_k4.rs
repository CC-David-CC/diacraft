//! Kani proofs of group K4 of the 0.2.6-code Kani survey (task), beside the functions of the parent module; written by that group.
//!
//! A device-independent bitmap comes from a hostile file (a metafile's bitmap record) or from another program (a pasted `CF_DIB` or `CF_DIBV5`),
//! so every number in its header is the sender's. These harnesses prove, for **every** byte of a header of up to 52, 128 or 136 bytes and every
//! length it is cut to, that the sizes this module works out of it never overflow or panic and stay inside the bytes:
//!
//! - the length of a packed bitmap's info (`packed_info_len`): the header's size, the three masks after a 40-byte header, and four bytes for each
//!   entry of the colour table, which holds at most 256 entries for a depth of 8 bits or less;
//! - the bytes of the rows (`row_bytes`, through `Header::read`): whole 32-bit words, at least one row of one word, and at most 2^30 bytes, so
//!   that a 32-bit address (the web build) holds them too;
//! - a version 5 header's colour profile (`profile`): not empty, and inside the bytes;
//! - where the rows start (`rows_start`): after the info, or after a profile that ends inside the bytes;
//! - where the rows end at the latest (`rows_end`): at a profile that starts after them, or at the end of the bytes;
//!
//! and, for each depth the decoder takes, that a pixel (`pixel`) reads only the bytes of its line that hold it, so that a line of the stride the
//! header gives always holds every pixel of the row; that a palette entry (`palette`) is its red, green and blue and is black past the table;
//! and the laws of one channel of a masked pixel (`field`).
//!
//! **Not proved here:** that the rows take at most 160,065,536 bytes (4 × 40,000,000 pixels plus a padded word for each of 16,384 rows), which
//! needs the header's pixel cap, a product of two symbolic numbers, against the stride times the height, a second product (the trap of a second
//! circuit); the bound of 2^30 from the two sides' caps is proved instead. That a channel is the share of 255 rounded half up (a second divider
//! beside the code's). The unit tests hold both.
use super::*;

/// The 32-bit little-endian word at `at` of the whole array (read past the length a harness cuts it to, for the laws only).
fn word(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

/// `packed_info_len` for **every** 40 bytes cut to every length: `Some` exactly when the fields it reads are there and the header's size is
/// at least 40, and then the header's size, 12 bytes of masks exactly after a 40-byte header of bit fields, and four bytes for each entry of the
/// colour table: all of `biClrUsed` for a depth past 8 bits, else the 2^depth entries (at most 256) it may hold, or `biClrUsed` when that is fewer and
/// not 0. No overflow: every sum is checked.
#[kani::proof]
fn the_info_of_a_packed_bitmap_is_its_header_its_masks_and_four_bytes_for_each_colour_with_no_overflow() {
    let all: [u8; 40] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= all.len());
    let got = packed_info_len(&all[..len]);
    let size = word(&all, 0) as usize;
    let bpp = u32::from(u16::from_le_bytes([all[14], all[15]]));
    let bit_fields = word(&all, 16) == BI_BITFIELDS;
    let used = word(&all, 32) as usize;
    assert!(got.is_some() == (len >= 36 && size >= 40));
    if let Some(n) = got {
        let masks = if bit_fields && size == 40 { 12 } else { 0 };
        assert!(n >= size + masks);
        let table = n - size - masks;
        assert!(table % 4 == 0);
        let entries = table / 4;
        if bpp <= 8 {
            let most = 1usize << bpp.min(8);
            assert!(entries <= 256 && entries <= most);
            assert!(entries == if used == 0 { most } else { used.min(most) });
        } else {
            assert!(entries == used);
        }
        kani::cover!(masks == 12, "three masks after a 40-byte header");
        kani::cover!((bpp == 8) & (used == 0) & (entries == 256), "a full table of 256 colours");
        kani::cover!((bpp == 1) & (used > 2) & (entries == 2), "a count past what one bit can index");
        kani::cover!((bpp == 24) & (entries == used) & (used > 0), "a table that a true-colour bitmap does not use");
    } else {
        kani::cover!(len >= 36, "a header under 40 bytes");
        kani::cover!(len < 36, "a header cut short");
    }
}

/// `row_bytes` (with `Header::read`) for **every** 52 bytes cut to every length (all the fields `Header::read` takes, the masks of a 40-byte
/// header of bit fields among them, and the same fields of every later header): never an overflow or a panic, and the rows of a header it lets
/// through take whole 32-bit words, at least one, and at most 2^30 bytes (sides of at most 16,384 pixels of at most 32 bits), which even a 32-bit
/// address holds.
#[kani::proof]
fn the_rows_of_a_header_that_reads_take_whole_words_and_at_most_2_to_the_30_bytes() {
    let all: [u8; 52] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= all.len());
    let got = row_bytes(&all[..len]);
    let bpp = u16::from_le_bytes([all[14], all[15]]);
    let top_down = (word(&all, 8) as i32) < 0;
    if let Some(rows) = got {
        assert!(len >= 36);
        assert!(matches!(bpp, 1 | 4 | 8 | 16 | 24 | 32));
        assert!(rows % 4 == 0);
        assert!(rows >= 4);
        assert!(rows <= 1 << 30);
        if word(&all, 16) == BI_BITFIELDS {
            assert!(len >= 52);
        }
        kani::cover!(bpp == 1, "1 bit");
        kani::cover!(bpp == 32, "32 bits");
        kani::cover!(top_down, "a bitmap stored top-down");
        kani::cover!(word(&all, 16) == BI_BITFIELDS, "bit fields");
    } else {
        kani::cover!(true, "a header that does not read");
    }
}

/// `profile` for **every** 128 bytes cut to every length (the 124-byte version 5 header and four more): when it gives a colour profile, the
/// header is one of 124 bytes or more with a linked or embedded profile, the profile starts at `bV5ProfileData` and is `bV5ProfileSize` bytes
/// long, not empty, and ends inside the bytes.
#[kani::proof]
#[kani::unwind(3)]
fn a_colour_profile_is_not_empty_and_ends_inside_the_bitmap() {
    let all: [u8; 128] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= all.len());
    let dib = &all[..len];
    if let Some((at, end)) = profile(dib) {
        assert!(at < end && end <= dib.len());
        assert!(word(&all, 0) >= 124);
        assert!(matches!(word(&all, 56), 0x4C49_4E4B | 0x4D42_4544));
        assert!(at == word(&all, 112) as usize && end - at == word(&all, 116) as usize);
        kani::cover!(at >= 124, "a profile after the header");
        kani::cover!(end == dib.len(), "a profile that ends the bitmap");
    } else {
        kani::cover!(len >= 120, "a header that has no profile, or one that does not fit");
    }
}

/// `rows_start` for **every** 136 bytes cut to every length, and every length of the info: the rows start after the info, or after a colour
/// profile that starts at or after the info and ends inside the bytes, so never past them.
#[kani::proof]
#[kani::unwind(3)]
fn the_rows_start_after_the_info_or_after_a_profile_that_ends_inside_the_bitmap() {
    let all: [u8; 136] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= all.len());
    let dib = &all[..len];
    let info: usize = kani::any();
    let got = rows_start(dib, info);
    if got != info {
        assert!(info < got && got <= dib.len());
        assert!(profile(dib).is_some_and(|(at, end)| end == got && at >= info));
        kani::cover!(true, "rows after a profile");
    } else {
        kani::cover!(profile(dib).is_some(), "a profile that does not stand before the rows");
    }
}

/// `rows_end` for **every** 128 bytes cut to every length, and every place the rows would end: the end of the bytes, or the start of a colour
/// profile that lies between that place and the end of the bytes.
#[kani::proof]
#[kani::unwind(3)]
fn the_rows_end_at_a_profile_after_them_or_at_the_end_of_the_bitmap() {
    let all: [u8; 128] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= all.len());
    let dib = &all[..len];
    let rows_to: usize = kani::any();
    let got = rows_end(dib, rows_to);
    if got != dib.len() {
        assert!(rows_to <= got && got < dib.len());
        assert!(profile(dib).is_some_and(|(at, _)| at == got));
        kani::cover!(true, "rows that end where a profile starts");
    } else {
        kani::cover!(profile(dib).is_some_and(|(at, _)| at < rows_to), "a profile before the rows' end bounds nothing");
    }
}

/// `pixel` at `bpp` bits, for **every** line of up to 8 bytes, every place `x` up to 16,383 (the widest row), every palette of up to 3 entries,
/// mask and alpha mask: `Some` exactly when the line holds the byte with the pixel's last bit, so it reads nothing past the line; a pixel of a row
/// of the stride the header gives is always there; a palette pixel is the entry its bits index (the highest bits first), or black past the table,
/// and opaque; a 24-bit pixel is its blue, green and red bytes; and a 32-bit pixel with no alpha mask is opaque unless its fourth byte is kept.
/// For a palette depth, gives whether the pixel's index was past the table, when the pixel was read.
fn pixel_law(bpp: u32) -> Option<bool> {
    let bytes: [u8; 8] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= bytes.len());
    let line = &bytes[..len];
    let table: [u8; 12] = kani::any();
    let pal_len: usize = kani::any();
    kani::assume(pal_len <= table.len());
    let pal = &table[..pal_len];
    let width: u32 = kani::any();
    kani::assume(width >= 1 && width <= MAX_BITMAP_SIDE);
    let x: usize = kani::any();
    kani::assume(x < MAX_BITMAP_SIDE as usize);
    let hd = Header {
        w: width,
        h: 1,
        top_down: kani::any(),
        bpp,
        masks: [kani::any(), kani::any(), kani::any()],
        pal_off: 0,
        pal_n: pal_len / 4,
        alpha: kani::any(),
    };
    let keep_alpha: bool = kani::any();
    let got = pixel(line, x, &hd, pal, keep_alpha);
    let bits = bpp as usize;
    // The pixel's bits end in this byte (counted from 1).
    let last = (x * bits + bits + 7) / 8;
    assert!(got.is_some() == (last <= len));
    let stride = (width as usize * bits + 31) / 32 * 4;
    if x < width as usize && len >= stride {
        assert!(got.is_some());
    }
    kani::cover!(got.is_some() & (last == len), "a pixel in the line's last byte");
    kani::cover!(got.is_none() & (x < width as usize), "a line shorter than its stride");
    let c = got?;
    match bits {
        1 | 4 | 8 => {
            let byte = usize::from(bytes[x * bits / 8]);
            let shift = 8 - bits - (x * bits) % 8;
            let index = (byte >> shift) & ((1 << bits) - 1);
            let past = index * 4 + 4 > pal_len;
            let rgb = if past { [0, 0, 0] } else { [table[index * 4 + 2], table[index * 4 + 1], table[index * 4]] };
            assert!(c == [rgb[0], rgb[1], rgb[2], 255]);
            return Some(past);
        }
        // Kani's `assert!` ends in a semicolon, so each sits in a block of its own (an arm of its own is an expression the compiler is phasing
        // out).
        24 => {
            assert!(c == [bytes[x * 3 + 2], bytes[x * 3 + 1], bytes[x * 3], 255]);
        }
        16 => {
            assert!(c[3] == 255);
        }
        _ if hd.alpha == 0 => {
            assert!(c[3] == if keep_alpha { bytes[x * 4 + 3] } else { 255 });
        }
        _ => {}
    }
    None
}

/// [`pixel_law`] at a palette depth, with an index into the table and one past it both reached.
fn palette_pixel_law(bpp: u32) {
    let past = pixel_law(bpp);
    kani::cover!(past == Some(true), "an index past the table");
    kani::cover!(past == Some(false), "an index into the table");
}

#[kani::proof]
fn a_pixel_of_1_bit_reads_only_its_byte_of_the_line_and_is_its_palette_entry() {
    palette_pixel_law(1);
}

#[kani::proof]
fn a_pixel_of_4_bits_reads_only_its_byte_of_the_line_and_is_its_palette_entry() {
    palette_pixel_law(4);
}

#[kani::proof]
fn a_pixel_of_8_bits_reads_only_its_byte_of_the_line_and_is_its_palette_entry() {
    palette_pixel_law(8);
}

#[kani::proof]
fn a_pixel_of_16_bits_reads_only_its_bytes_of_the_line_and_is_opaque() {
    pixel_law(16);
}

#[kani::proof]
fn a_pixel_of_24_bits_reads_only_its_bytes_of_the_line_and_is_its_blue_green_and_red() {
    pixel_law(24);
}

#[kani::proof]
fn a_pixel_of_32_bits_reads_only_its_bytes_of_the_line_and_keeps_its_fourth_byte_only_when_asked() {
    pixel_law(32);
}

/// `palette` for **every** table of up to 4 entries (16 bytes, cut to every length) and every index whose bytes an address can count: the
/// entry's third, second and first bytes (red, green, blue) when all four of its bytes are in the table, else black, never a failure.
#[kani::proof]
fn a_palette_entry_is_its_red_green_and_blue_and_an_index_past_the_table_is_black() {
    let table: [u8; 16] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= table.len());
    let i: usize = kani::any();
    kani::assume(i < usize::MAX / 4);
    let got = palette(&table[..len], i);
    if i * 4 + 4 <= len {
        assert!(got == [table[i * 4 + 2], table[i * 4 + 1], table[i * 4]]);
        kani::cover!(i == 3, "the fourth entry");
    } else {
        assert!(got == [0, 0, 0]);
        kani::cover!(i * 4 < len, "an entry cut short");
        kani::cover!(i >= 256, "an index no pixel holds");
    }
}

/// `field` for **every** value and mask: never a panic; 0 for a mask of 0 (the channel is not there); 0 when the value holds none of the mask's
/// bits, and 255 when it holds them all.
#[kani::proof]
fn a_channel_is_0_for_no_mask_0_for_none_of_its_bits_and_255_for_all() {
    let (value, mask): (u32, u32) = (kani::any(), kani::any());
    let got = field(value, mask);
    if mask == 0 || value & mask == 0 {
        assert!(got == 0);
    } else if value & mask == mask {
        assert!(got == 255);
    }
    kani::cover!(mask == 0, "no mask");
    kani::cover!((mask != 0) & (value & mask == mask), "every bit of the mask");
    kani::cover!((mask != 0) & (value & mask == 0), "none of the bits");
    kani::cover!((mask != 0) & (value & mask != 0) & (value & mask != mask), "some of the bits");
}

/// `field` for **every** value and every mask of at most eight bits once shifted down (every mask of a 16-bit or 24-bit layout, and every whole
/// byte): 255 only when the value holds all of the mask's bits, and 0 only when it holds none. A wider mask rounds the share half up, so a value
/// one short of all its bits can give 255 (a cover shows it).
#[kani::proof]
#[kani::solver(kissat)]
fn a_channel_of_a_mask_of_at_most_eight_bits_is_255_only_for_all_of_them_and_0_only_for_none() {
    let (value, mask): (u32, u32) = (kani::any(), kani::any());
    kani::assume(mask != 0);
    let got = field(value, mask);
    let narrow = (mask >> mask.trailing_zeros()) <= 255;
    if narrow {
        if got == 255 {
            assert!(value & mask == mask);
        }
        if got == 0 {
            assert!(value & mask == 0);
        }
    }
    kani::cover!(narrow & (value & mask != mask) & (got == 254), "all but a share of the bits");
    kani::cover!(!narrow & (got == 255) & (value & mask != mask), "a wide mask rounds nearly all of its bits up to 255");
}

/// `field` of a mask that is one whole byte of the pixel (the layout of every 24-bit and 32-bit bitmap without bit fields) is that byte, for
/// **every** value and each of the four bytes.
#[kani::proof]
fn a_channel_of_a_mask_of_one_whole_byte_is_that_byte() {
    let value: u32 = kani::any();
    let byte: u32 = kani::any();
    kani::assume(byte < 4);
    let shift = byte * 8;
    assert!(field(value, 0xFF << shift) == (value >> shift) as u8);
    kani::cover!(byte == 0, "the lowest byte");
    kani::cover!(byte == 3, "the highest byte");
}
