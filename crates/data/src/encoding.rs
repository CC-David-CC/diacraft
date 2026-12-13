//! The encodings a delimited text file is read with.

use std::borrow::Cow;

use crate::{BYTE_ORDER_MARK, Error, MAX_TABLE_TEXT_BYTES};

const UTF16_LITTLE: [u8; 2] = [0xff, 0xfe];
const UTF16_BIG: [u8; 2] = [0xfe, 0xff];

/// The encoding of a delimited text file. A data set keeps the one it was read with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Encoding {
    Utf8,
    /// In the byte order its mark says; little-endian without one.
    Utf16,
    /// The Western-language code page of Windows, which a spreadsheet's plain "CSV" save uses there.
    Windows1252,
}

impl Encoding {
    pub const ALL: [Self; 3] = [Self::Utf8, Self::Utf16, Self::Windows1252];

    /// The name a command takes and a data set keeps.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Utf8 => "utf-8",
            Self::Utf16 => "utf-16",
            Self::Windows1252 => "windows-1252",
        }
    }

    /// The encoding of a [`Encoding::name`], in any case.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|e| e.name().eq_ignore_ascii_case(name))
    }

    /// The words a text page shows for the encoding.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Utf8 => "UTF-8",
            Self::Utf16 => "UTF-16",
            Self::Windows1252 => "Western (Windows-1252)",
        }
    }
}

/// The text of `bytes` in the `chosen` encoding, and which one it was. With none chosen: the one a byte order mark says, else UTF-8 when the bytes are valid UTF-8, else
/// Windows-1252. The byte order mark of the encoding read is not part of the text.
pub(crate) fn decode(bytes: &[u8], chosen: Option<Encoding>) -> Result<(Cow<'_, str>, Encoding), Error> {
    let encoding = chosen.unwrap_or_else(|| detect(bytes));
    let text = match encoding {
        Encoding::Utf8 => {
            let body = bytes.strip_prefix(&BYTE_ORDER_MARK).unwrap_or(bytes);
            Cow::Borrowed(std::str::from_utf8(body).map_err(|_| Error::Invalid("the file is not UTF-8 text"))?)
        }
        Encoding::Utf16 => Cow::Owned(utf16(bytes)?),
        Encoding::Windows1252 => Cow::Owned(windows_1252(bytes)?),
    };
    Ok((text, encoding))
}

fn detect(bytes: &[u8]) -> Encoding {
    if bytes.starts_with(&UTF16_LITTLE) || bytes.starts_with(&UTF16_BIG) {
        Encoding::Utf16
    } else if bytes.starts_with(&BYTE_ORDER_MARK) || std::str::from_utf8(bytes).is_ok() {
        // A file that says it is UTF-8 and is not is refused, not read as something else.
        Encoding::Utf8
    } else {
        Encoding::Windows1252
    }
}

fn utf16(bytes: &[u8]) -> Result<String, Error> {
    let little = !bytes.starts_with(&UTF16_BIG);
    let body = bytes.strip_prefix(&UTF16_LITTLE).or_else(|| bytes.strip_prefix(&UTF16_BIG)).unwrap_or(bytes);
    let (units, remainder) = body.as_chunks::<2>();
    if !remainder.is_empty() {
        return Err(Error::Invalid("incomplete UTF-16 code unit"));
    }
    let units = units.iter().map(|&pair| if little { u16::from_le_bytes(pair) } else { u16::from_be_bytes(pair) });
    let mut text = String::new();
    for ch in char::decode_utf16(units) {
        push(&mut text, ch.map_err(|_| Error::Invalid("invalid UTF-16 text"))?)?;
    }
    Ok(text)
}

/// Bytes `80` to `9F` of Windows-1252, as the index of the WHATWG Encoding Standard reads them. The five the code page leaves unassigned (`81`, `8D`, `8F`, `90`, `9D`) read as
/// the control character of the same number. Every other byte is the character of its own number.
const WINDOWS_1252_HIGH: [char; 32] = [
    '\u{20AC}', '\u{0081}', '\u{201A}', '\u{0192}', '\u{201E}', '\u{2026}', '\u{2020}', '\u{2021}', //
    '\u{02C6}', '\u{2030}', '\u{0160}', '\u{2039}', '\u{0152}', '\u{008D}', '\u{017D}', '\u{008F}', //
    '\u{0090}', '\u{2018}', '\u{2019}', '\u{201C}', '\u{201D}', '\u{2022}', '\u{2013}', '\u{2014}', //
    '\u{02DC}', '\u{2122}', '\u{0161}', '\u{203A}', '\u{0153}', '\u{009D}', '\u{017E}', '\u{0178}',
];

fn windows_1252(bytes: &[u8]) -> Result<String, Error> {
    let mut text = String::new();
    for &byte in bytes {
        let high = byte.checked_sub(0x80).and_then(|i| WINDOWS_1252_HIGH.get(usize::from(i)));
        push(&mut text, high.copied().unwrap_or_else(|| char::from(byte)))?;
    }
    Ok(text)
}

fn push(text: &mut String, ch: char) -> Result<(), Error> {
    if text.len() + ch.len_utf8() > MAX_TABLE_TEXT_BYTES {
        return Err(Error::Limit("decoded text bytes"));
    }
    text.push(ch);
    Ok(())
}

#[cfg(kani)]
mod kani_proofs {
    //! The Windows-1252 reading of a text file, byte by byte. The cap on the decoded text (`push`) is one comparison before
    //! each push and is out of reach of a bounded input (16 MiB). **Not proved here:** the UTF-16 reading (`utf16`), whose harnesses ran out of memory or past 600 s on four
    //! to six free bytes; the unit tests hold it.
    use super::*;

    /// `windows_1252` of **every** byte: exactly one character, the byte's own below 0x80 and from 0xA0; from 0x80 to 0x9F one of the five the code page leaves unassigned
    /// (read as the control character of the same number) or a printable character from U+0152 on, never a control.
    #[kani::proof]
    #[kani::unwind(4)]
    fn every_byte_of_windows_1252_is_one_character_and_a_printable_one_where_the_code_page_assigns_it() {
        let byte: u8 = kani::any();
        let read = windows_1252(&[byte]);
        assert!(read.is_ok());
        let Ok(text) = read else { return };
        let mut chars = text.chars();
        let first = chars.next();
        assert!(chars.next().is_none());
        let Some(c) = first else { return };
        assert!(text.len() == c.len_utf8());
        let unassigned = matches!(byte, 0x81 | 0x8D | 0x8F | 0x90 | 0x9D);
        if !(0x80..0xA0).contains(&byte) || unassigned {
            assert!(u32::from(c) == u32::from(byte));
        } else {
            assert!(u32::from(c) >= 0x152 && !c.is_control());
        }
        kani::cover!(c == '\u{20AC}', "the euro sign of byte 0x80");
        kani::cover!(unassigned, "an unassigned byte");
        kani::cover!(byte == 0xFF, "y with diaeresis");
    }

    /// `windows_1252` of **every** three bytes: the text of each byte read alone, one after another, so no byte changes how another is read.
    #[kani::proof]
    #[kani::unwind(11)]
    fn three_bytes_of_windows_1252_are_read_each_on_its_own() {
        let bytes: [u8; 3] = kani::any();
        let read = windows_1252(&bytes);
        assert!(read.is_ok());
        let Ok(text) = read else { return };
        let mut alone = String::new();
        for b in bytes {
            let Ok(one) = windows_1252(&[b]) else { return };
            alone.push_str(&one);
        }
        assert!(text == alone);
        kani::cover!(text.len() == 9, "three characters of three bytes each");
        kani::cover!(text.len() == 3, "three ASCII characters");
    }
}
