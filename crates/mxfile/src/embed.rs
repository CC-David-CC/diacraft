//! A drawing inside an image: the `content` attribute of an SVG's root, and a PNG's `tEXt` or
//! `zTXt` chunk of the keyword `mxfile` or `mxGraphModel` before its first `IDAT`. [`unwrap`] gives the text a claimed image holds, which `file::read_sources` reads as a
//! `.drawio` file of that text.
//!
//! **The read decides by the bytes and never by the name**. An image that holds no drawing is `NotMine`, so that the next reader takes it; **a budget passed while
//! deciding is a refusal**, so that a hostile image is never handed on to be read again. Of an SVG only the prolog and the root's start tag are looked at, and of a PNG the
//! chunks before its first `IDAT`: the picture around the diagram is neither read nor kept. Every loop charges its units to the read's work, every length is checked against the
//! bytes left, and what a chunk or a value claims of itself is never trusted.

use diacraft_container::Work;
use diacraft_container::inflate::{self, InflateError};
use diacraft_container::xml::{ParseOptions, XmlText, parse_with_options};

use crate::decode::{self, StepError};
use crate::error::{DrawioError, ErrorKind, class, size_words};
use crate::limits::MAX_PROLOG_BYTES;
use crate::report::{Form, Reading, Unit};
use crate::sniff::{self, Kind};
use crate::write::{encode_component, escape, escaped_len};
use crate::write_file::{FileLimits, FileWriteError};

/// The picture a drawing is saved inside (W-R14): DiaCraft's export of one page.
#[derive(Clone, Copy, Debug)]
pub enum Image<'a> {
    /// The SVG export of the page.
    Svg(&'a [u8]),
    /// The PNG export of the page.
    Png(&'a [u8]),
}

/// Whether `bytes` are an SVG or a PNG that holds a drawing, by the read's own answer and without reading the drawing: `false` for any other file, for a file past the cap of a
/// file, and for an image the read declines as no drawing of its kind; `true` for an image whose diagram the read goes on to read, and for one whose deciding passes a budget, which
/// the read then refuses in words.
#[must_use]
pub fn holds_drawing(bytes: &[u8], limits: &crate::Limits) -> bool {
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > limits.max_file_bytes {
        return false;
    }
    let Some(image @ (Kind::Svg | Kind::Png)) = sniff::sniff(bytes) else { return false };
    !matches!(unwrap(bytes, image, &mut Reading::new(limits)), Err(e) if e.kind == ErrorKind::NotMine)
}

/// What a claimed image holds: the text of its diagram, what that text is (a file of pages or one page) and which kind of image held it.
pub(crate) struct Held {
    pub(crate) text: String,
    pub(crate) kind: Kind,
    pub(crate) form: Form,
}

/// The drawing inside the image `bytes`, whose kind the sniff said (`Svg` or `Png`): `NotMine` when it holds none, and a refusal when deciding passes a budget.
pub(crate) fn unwrap(bytes: &[u8], image: Kind, reading: &mut Reading<'_>) -> Result<Held, DrawioError> {
    let (text, form) = if image == Kind::Png { (png_text(bytes, reading)?, Form::Png) } else { (svg_text(bytes, reading)?, Form::Svg) };
    claimed(text, form, reading)
}

/// The text of a claimed image as a file of its own: cleaned (R11 step 4), its XML declaration left out (a declared encoding in it is not looked at: the text is characters
/// already), and held to the cap of a file. Its root, found by the sniff's prolog scan, makes it a drawing or not.
fn claimed(text: String, form: Form, reading: &mut Reading<'_>) -> Result<Held, DrawioError> {
    reading.charge(Unit::CleanBytes, length(&text))?;
    let mut text = match decode::clean(&text) {
        Ok(std::borrow::Cow::Borrowed(_)) => text,
        Ok(std::borrow::Cow::Owned(cleaned)) => cleaned,
        Err(_) => return Err(DrawioError::out_of_memory()),
    };
    strip_declaration(&mut text);
    if length(&text) > reading.limits.max_file_bytes {
        return Err(too_long(reading.limits.max_file_bytes));
    }
    let (kind, looked) = sniff::sniff_counted(text.as_bytes());
    reading.charge(Unit::ImageBytes, looked)?;
    match kind {
        Some(kind @ (Kind::Document | Kind::Page)) => Ok(Held { text, kind, form }),
        _ => Err(DrawioError::not_a_drawing()),
    }
}

/// `text` without the white space and the XML declaration it begins with.
fn strip_declaration(text: &mut String) {
    let blank = |c: char| c.is_whitespace() || c == '\u{FEFF}';
    let mut start = text.len() - text.trim_start_matches(blank).len();
    let rest = text.get(start..).unwrap_or_default();
    if let Some(after) = rest.strip_prefix("<?xml")
        && after.starts_with([' ', '\t', '\r', '\n'])
        && let Some(end) = rest.find("?>")
    {
        start += end + 2;
    }
    text.drain(..start);
}

fn length(text: &str) -> u64 {
    u64::try_from(text.len()).unwrap_or(u64::MAX)
}

/// The refusal of a diagram text past `max` bytes.
fn too_long(max: u64) -> DrawioError {
    DrawioError::too_large(format!("The diagram inside the picture is longer than {}, more than DiaCraft reads.", size_words(max)))
}

/// A step that failed: no drawing, but memory that ran out is a refusal.
fn failed(step: StepError) -> DrawioError {
    match step {
        StepError::Invalid => DrawioError::not_a_drawing(),
        StepError::OutOfMemory => DrawioError::out_of_memory(),
    }
}

/// R11 step 3 on `bytes`, charged before it is walked.
fn uri(bytes: &[u8], reading: &mut Reading<'_>) -> Result<String, DrawioError> {
    reading.charge(Unit::UriBytes, bytes.len() as u64)?;
    decode::uri_decode(bytes).map_err(failed)
}

// ------------------------------------------------------------------------------------------------------------------------------------------------------------ SVG

/// The text of the diagram in the `content` of the SVG `bytes`.
fn svg_text(bytes: &[u8], reading: &mut Reading<'_>) -> Result<String, DrawioError> {
    // UTF-16 is made into a string of its own; UTF-8 is read where it is, so that the rest of the SVG is never looked at.
    let decoded;
    let body: &[u8] = if is_utf16(bytes) {
        reading.charge(Unit::ImageBytes, bytes.len() as u64)?;
        decoded = XmlText::new(bytes).map_err(|_| DrawioError::not_a_drawing())?;
        decoded.as_str().as_bytes()
    } else {
        bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes)
    };
    let (attributes, looked) = root_start(body, reading.limits);
    reading.charge(Unit::ImageBytes, looked as u64)?;
    let value = content_of(body, attributes.ok_or_else(DrawioError::not_a_drawing)?, reading)?;
    forms(value, reading)
}

/// Whether the bytes are UTF-16, told as the sniff tells it: by a byte order mark, or by `<?` in that encoding.
fn is_utf16(bytes: &[u8]) -> bool {
    [&[0xFF, 0xFE][..], &[0xFE, 0xFF], b"<\0?\0", b"\0<\0?"].iter().any(|mark| bytes.starts_with(mark))
}

/// The place after `<svg` of the root's start tag, after the prolog (white space, instructions, comments and at most one document type that carries an external id and no
/// internal subset), within the first [`MAX_PROLOG_BYTES`]; and the bytes looked at. `None` for any other beginning.
fn root_start(body: &[u8], limits: &crate::Limits) -> (Option<usize>, usize) {
    let window = body.get(..body.len().min(MAX_PROLOG_BYTES)).unwrap_or_default();
    let mut at = 0usize;
    let mut typed = false;
    loop {
        at += window.get(at..).unwrap_or_default().iter().take_while(|c| is_space(**c)).count();
        let rest = window.get(at..).unwrap_or_default();
        let skipped = if rest.starts_with(b"<?") {
            find(rest, b"?>", 2).map(|end| end + 2)
        } else if rest.starts_with(b"<!--") {
            find(rest, b"-->", 4).map(|end| end + 3)
        } else if rest.starts_with(b"<!DOCTYPE") && !typed {
            typed = true;
            document_type(rest, limits)
        } else if rest.starts_with(b"<svg") && rest.get(4).is_some_and(|c| is_space(*c) || *c == b'/' || *c == b'>') {
            return (Some(at + 4), at + 4);
        } else {
            None
        };
        match skipped {
            Some(n) if n > 0 => at += n,
            _ => return (None, window.len()),
        }
    }
}

/// The length of the document type that `rest` begins with, when it is one that an SVG may have: a name and an external id and no internal subset, which is read and
/// ignored; `None` for any other, whose image is no drawing.
fn document_type(rest: &[u8], limits: &crate::Limits) -> Option<usize> {
    let mut at = b"<!DOCTYPE".len();
    let end = loop {
        match *rest.get(at)? {
            quote @ (b'"' | b'\'') => at += rest.get(at + 1..)?.iter().position(|c| *c == quote)? + 2,
            b'[' => return None,
            b'>' => break at + 1,
            _ => at += 1,
        }
    };
    // The container's own grammar of such a document type, asked of it alone.
    let mut probe = rest.get(..end)?.to_vec();
    probe.extend_from_slice(b"<svg/>");
    let options = ParseOptions { allow_external_doctype: true, ..ParseOptions::default() };
    parse_with_options(&probe, &limits.xml(), options, &mut Work::default()).ok()?;
    Some(end)
}

fn is_space(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\r' | b'\n')
}

/// The place of `needle` in `hay` at or after `from`.
fn find(hay: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    hay.get(from..)?.windows(needle.len()).position(|w| w == needle).map(|p| p + from)
}

/// The value of the attribute `content` of the start tag whose attributes begin at `at`, with its references replaced: read to the tag's `>`, and no further. A tag that is not
/// as XML writes one, or that has no `content` or two of them, is no drawing.
fn content_of(body: &[u8], mut at: usize, reading: &mut Reading<'_>) -> Result<String, DrawioError> {
    let none = DrawioError::not_a_drawing;
    let spaces = |at: usize| body.get(at..).unwrap_or_default().iter().take_while(|c| is_space(**c)).count();
    let mut content: Option<String> = None;
    loop {
        let blank = spaces(at);
        at += blank;
        match body.get(at) {
            Some(b'>') => break,
            Some(b'/') if body.get(at + 1) == Some(&b'>') => break,
            // An attribute has white space before it.
            Some(_) if blank > 0 => {}
            _ => return Err(none()),
        }
        let name_length = body
            .get(at..)
            .unwrap_or_default()
            .iter()
            .take_while(|c| !is_space(**c) && !matches!(**c, b'=' | b'>' | b'/' | b'<' | b'"' | b'\''))
            .count();
        let name = body.get(at..at + name_length).filter(|n| !n.is_empty()).ok_or_else(none)?;
        at += name_length;
        at += spaces(at);
        if body.get(at) != Some(&b'=') {
            return Err(none());
        }
        at += 1;
        at += spaces(at);
        let quote = *body.get(at).filter(|q| matches!(**q, b'"' | b'\'')).ok_or_else(none)?;
        at += 1;
        let rest = body.get(at..).ok_or_else(none)?;
        let end = rest.iter().position(|c| *c == quote).ok_or_else(none)?;
        // What this attribute's walk cost, the name, the quotes and the value.
        reading.charge(Unit::ImageBytes, (name_length + end + 3) as u64)?;
        if name == b"content" {
            if content.is_some() {
                return Err(none());
            }
            content = Some(replaced(rest.get(..end).ok_or_else(none)?, reading.limits.max_svg_content)?);
        }
        at += end + 1;
    }
    content.ok_or_else(none)
}

/// The value of an attribute as XML reads it: its references replaced by the five predefined entities and numeric character references, a literal line break or tab a space;
/// at most `max` bytes of it, past which it is refused. A literal `<`, a reference that is none, a character XML cannot hold and bytes that are not UTF-8 make no
/// drawing.
fn replaced(value: &[u8], max: usize) -> Result<String, DrawioError> {
    let mut out: Vec<u8> = Vec::new();
    let mut at = 0usize;
    while at < value.len() {
        let rest = value.get(at..).unwrap_or_default();
        let plain = rest.iter().position(|c| matches!(*c, b'&' | b'<' | 0..=0x1F)).unwrap_or(rest.len());
        push(&mut out, rest.get(..plain).unwrap_or_default(), max)?;
        at += plain;
        match value.get(at) {
            None => break,
            Some(b'&') => {
                let (c, used) = reference(value.get(at..).unwrap_or_default()).ok_or_else(DrawioError::not_a_drawing)?;
                push(&mut out, c.encode_utf8(&mut [0; 4]).as_bytes(), max)?;
                at += used;
            }
            Some(&c @ (b'\r' | b'\n' | b'\t')) => {
                push(&mut out, b" ", max)?;
                at += if c == b'\r' && value.get(at + 1) == Some(&b'\n') { 2 } else { 1 };
            }
            Some(_) => return Err(DrawioError::not_a_drawing()),
        }
    }
    String::from_utf8(out).map_err(|_| DrawioError::not_a_drawing())
}

/// `bytes` onto `out`, within `max`.
fn push(out: &mut Vec<u8>, bytes: &[u8], max: usize) -> Result<(), DrawioError> {
    if out.len().saturating_add(bytes.len()) > max {
        return Err(too_long(u64::try_from(max).unwrap_or(u64::MAX)));
    }
    out.try_reserve(bytes.len()).map_err(|_| DrawioError::out_of_memory())?;
    out.extend_from_slice(bytes);
    Ok(())
}

/// The character the reference at the start of `bytes` (its `&`) is, and the bytes it takes: one of XML's five entities, or a decimal or hexadecimal character reference to a
/// character XML holds.
pub(crate) fn reference(bytes: &[u8]) -> Option<(char, usize)> {
    let body = bytes.strip_prefix(b"&")?;
    for (name, c) in [("lt;", '<'), ("gt;", '>'), ("amp;", '&'), ("quot;", '"'), ("apos;", '\'')] {
        if body.starts_with(name.as_bytes()) {
            return Some((c, 1 + name.len()));
        }
    }
    let digits = body.strip_prefix(b"#")?;
    let (digits, radix, mut used) = match digits.strip_prefix(b"x") {
        Some(hex) => (hex, 16, 3usize),
        None => (digits, 10, 2usize),
    };
    let mut value = 0u32;
    let mut any = false;
    for &c in digits {
        if let Some(digit) = char::from(c).to_digit(radix) {
            value = value.saturating_mul(radix).saturating_add(digit);
            any = true;
            used += 1;
        } else if c == b';' && any {
            let c = char::from_u32(value).filter(|c| is_xml_char(*c))?;
            return Some((c, used + 1));
        } else {
            break;
        }
    }
    None
}

/// Whether XML 1.0 holds the character (production 2).
fn is_xml_char(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\r' | '\u{20}'..='\u{D7FF}' | '\u{E000}'..='\u{FFFD}' | '\u{10000}'..)
}

/// The three forms of `content`, by its first character that is not white space: the XML as it is, the XML URI-encoded, or Base64 of what JavaScript's `escape` made.
fn forms(value: String, reading: &mut Reading<'_>) -> Result<String, DrawioError> {
    let first = value.trim_start_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}').chars().next();
    match first {
        None => Err(DrawioError::not_a_drawing()),
        Some('<') => Ok(value),
        Some('%') => uri(value.as_bytes(), reading),
        Some(_) => {
            reading.charge(Unit::Base64Chars, length(&value))?;
            let bytes = decode::base64_forgiving(&value).map_err(failed)?;
            drop(value);
            reading.charge(Unit::ImageBytes, bytes.len() as u64)?;
            let text = unescape(&bytes).map_err(failed)?;
            if text.starts_with('%') { uri(text.as_bytes(), reading) } else { Ok(text) }
        }
    }
}

/// JavaScript's `unescape` of `bytes` read as characters of their numbers: `%XX` is the character U+00XX, `%uXXXX` the UTF-16 unit XXXX, and every other byte (a `%` that is
/// no escape among them) the character of its number. A surrogate with no pair is left out, as R11 step 4 would remove it.
pub(crate) fn unescape(bytes: &[u8]) -> Result<String, StepError> {
    let hex = |from: usize, n: usize| -> Option<u16> {
        bytes.get(from..from.checked_add(n)?)?.iter().try_fold(0u16, |v, c| Some(v << 4 | u16::from(decode::hex_digit(*c)?)))
    };
    let mut at = 0usize;
    let units = std::iter::from_fn(|| {
        let byte = *bytes.get(at)?;
        if byte == b'%' {
            if bytes.get(at + 1) == Some(&b'u')
                && let Some(unit) = hex(at + 2, 4)
            {
                at += 6;
                return Some(unit);
            }
            if let Some(unit) = hex(at + 1, 2) {
                at += 3;
                return Some(unit);
            }
        }
        at += 1;
        Some(u16::from(byte))
    });
    let mut out = String::new();
    // A byte makes at most two bytes of UTF-8, and a `%uXXXX` of six at most three.
    out.try_reserve_exact(bytes.len().saturating_mul(2)).map_err(|_| StepError::OutOfMemory)?;
    out.extend(char::decode_utf16(units).filter_map(Result::ok));
    Ok(out)
}

// ------------------------------------------------------------------------------------------------------------------------------------------------------------ PNG

/// The bytes of a PNG's signature, which the sniff has seen.
const SIGNATURE: usize = 8;

/// Where the chunk whose header is at `at` has its data, and where the next chunk begins, in a PNG of `len` bytes: `None` when the chunk, its data of `length` bytes and its CRC,
/// does not end within the file. Integer code.
pub(crate) fn chunk_bounds(len: usize, at: usize, length: u32) -> Option<(usize, usize, usize)> {
    let data = at.checked_add(8)?;
    let end = data.checked_add(usize::try_from(length).ok()?)?;
    let next = end.checked_add(4)?;
    (next <= len).then_some((data, end, next))
}

/// The text of the diagram in the first `tEXt` or `zTXt` chunk of the keyword `mxfile` or `mxGraphModel` before the first `IDAT` of the PNG `bytes`. The walk takes at most
/// the limits' `max_png_chunks` chunks, the first of them `IHDR`; the CRC is not looked at, as draw.io does not.
fn png_text(bytes: &[u8], reading: &mut Reading<'_>) -> Result<String, DrawioError> {
    let none = DrawioError::not_a_drawing;
    let mut at = SIGNATURE;
    for n in 0..reading.limits.max_png_chunks {
        let header = bytes.get(at..).and_then(|rest| rest.first_chunk::<8>()).ok_or_else(none)?;
        let [a, b, c, d, e, f, g, h] = *header;
        let kind = [e, f, g, h];
        // The header is walked, and nothing of the data until its length has been checked against the bytes left.
        reading.charge(Unit::ImageBytes, 12)?;
        let (data, end, next) = chunk_bounds(bytes.len(), at, u32::from_be_bytes([a, b, c, d])).ok_or_else(none)?;
        if (n == 0 && &kind != b"IHDR") || &kind == b"IDAT" || &kind == b"IEND" {
            return Err(none());
        }
        if (&kind == b"tEXt" || &kind == b"zTXt")
            && let Some(rest) = diagram_data(bytes.get(data..end).ok_or_else(none)?)
        {
            let text = if &kind == b"tEXt" { latin1(rest, reading)? } else { inflated(rest, reading)? };
            return twice(text, reading);
        }
        at = next;
    }
    Err(none())
}

/// What follows the keyword of a chunk that holds a diagram.
fn diagram_data(data: &[u8]) -> Option<&[u8]> {
    [&b"mxfile\0"[..], b"mxGraphModel\0"].iter().find_map(|keyword| data.strip_prefix(*keyword))
}

/// The text of a `tEXt` chunk: its bytes up to the end or a second NUL, each the character it is in Latin-1.
fn latin1(rest: &[u8], reading: &mut Reading<'_>) -> Result<String, DrawioError> {
    reading.charge(Unit::ImageBytes, rest.len() as u64)?;
    let text = rest.split(|c| *c == 0).next().unwrap_or_default();
    let size = text.len().saturating_add(text.iter().filter(|c| !c.is_ascii()).count());
    if u64::try_from(size).unwrap_or(u64::MAX) > reading.limits.max_file_bytes {
        return Err(too_long(reading.limits.max_file_bytes));
    }
    let mut out = String::new();
    out.try_reserve_exact(size).map_err(|_| DrawioError::out_of_memory())?;
    out.extend(text.iter().map(|c| char::from(*c)));
    Ok(out)
}

/// The text of a `zTXt` chunk: its compression method skipped, the rest inflated as zlib and, when that fails, as raw DEFLATE, within the caps of a page; UTF-8, with every
/// `+` a space.
fn inflated(rest: &[u8], reading: &mut Reading<'_>) -> Result<String, DrawioError> {
    let stream = rest.get(1..).ok_or_else(DrawioError::not_a_drawing)?;
    let limits = reading.limits;
    let held = inflate::Limits { max_out: limits.max_page_text, ratio: Some((limits.ratio_floor, limits.max_ratio)) };
    let mut work = Work::default();
    let result = match inflate::zlib(stream, &held, &mut work) {
        Err(InflateError::Damaged) => inflate::raw(stream, &held, &mut work),
        other => other,
    };
    // What both attempts made is the work, whether the image is read or refused.
    reading.charge(Unit::Inflated, work.inflated)?;
    let mut bytes = match result {
        Ok(bytes) => bytes,
        Err(InflateError::TooLarge { max }) => return Err(too_long(max)),
        Err(InflateError::Ratio) => {
            return Err(DrawioError::new(
                ErrorKind::TooBig,
                class::RATIO_EXCEEDED,
                format!(
                    "The diagram inside the picture expands to more than {} times its stored size, which no real drawing does.",
                    limits.max_ratio
                ),
            ));
        }
        Err(InflateError::Damaged) => return Err(DrawioError::not_a_drawing()),
        Err(InflateError::OutOfMemory) => return Err(DrawioError::out_of_memory()),
    };
    reading.charge(Unit::ImageBytes, bytes.len() as u64)?;
    for byte in &mut bytes {
        if *byte == b'+' {
            *byte = b' ';
        }
    }
    String::from_utf8(bytes).map_err(|_| DrawioError::not_a_drawing())
}

/// The text of a chunk URI-decoded when it starts with `%`, and again when it still does.
fn twice(text: String, reading: &mut Reading<'_>) -> Result<String, DrawioError> {
    if !text.starts_with('%') {
        return Ok(text);
    }
    let once = uri(text.as_bytes(), reading)?;
    drop(text);
    if once.starts_with('%') { uri(once.as_bytes(), reading) } else { Ok(once) }
}

// ------------------------------------------------------------------------------------------------------------------------------------------------------------ writing

/// The eight bytes every PNG begins with.
const PNG_SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

/// `picture` holding `file`, a `.drawio` file as the writer made it, in the form draw.io writes (W-R14): an SVG whose root start tag has one more attribute, `content`, with the
/// file escaped as an attribute value (W-R10); a PNG with one `tEXt` chunk of the keyword `mxfile` right after `IHDR`, with the file percent-encoded as
/// `encodeURIComponent` does. Refused past the caps of the content and of the whole image, which the reader holds too, and for a picture that cannot hold it.
pub(crate) fn wrap(file: &[u8], picture: Image<'_>, limits: &FileLimits) -> Result<Vec<u8>, FileWriteError> {
    let text = std::str::from_utf8(file).map_err(|_| FileWriteError::PictureUnreadable)?;
    match picture {
        Image::Svg(svg) => wrap_svg(text, svg, limits),
        Image::Png(png) => wrap_png(text, png, limits),
    }
}

fn wrap_svg(file: &str, svg: &[u8], limits: &FileLimits) -> Result<Vec<u8>, FileWriteError> {
    if file.len() > limits.max_svg_content {
        return Err(FileWriteError::ContentTooLarge { cap: limits.max_svg_content });
    }
    let (at, _) = root_start(svg, &crate::Limits::default());
    let (head, rest) = at.and_then(|at| svg.split_at_checked(at)).ok_or(FileWriteError::PictureUnreadable)?;
    const OPEN: &str = " content=\"";
    let attribute_size = OPEN.len().saturating_add(escaped_len(file)).saturating_add(1);
    held(svg.len().saturating_add(attribute_size), limits)?;
    let mut attribute = String::with_capacity(attribute_size);
    attribute.push_str(OPEN);
    escape(&mut attribute, file);
    attribute.push('"');
    Ok([head, attribute.as_bytes(), rest].concat())
}

fn wrap_png(file: &str, png: &[u8], limits: &FileLimits) -> Result<Vec<u8>, FileWriteError> {
    /// The signature and the whole of `IHDR`, of 13 bytes of data: the chunk goes right after them.
    const HEAD: usize = SIGNATURE + 8 + 13 + 4;
    const KEYWORD: &[u8] = b"mxfile\0";
    let (head, rest) = png
        .split_at_checked(HEAD)
        .filter(|(head, _)| head.starts_with(&PNG_SIGNATURE) && head.get(SIGNATURE..SIGNATURE + 8) == Some(b"\0\0\0\x0dIHDR"))
        .ok_or(FileWriteError::PictureUnreadable)?;
    let too_large = FileWriteError::FileTooLarge { cap: limits.max_file_bytes };
    // The picture, and the chunk but for its text: its length, its type, its keyword and its CRC.
    let fixed = png.len().saturating_add(12 + KEYWORD.len());
    let room = limits.max_file_bytes.checked_sub(fixed).ok_or_else(|| too_large.clone())?;
    let text = encode_component(file, room).map_err(|_| too_large.clone())?;
    let length = u32::try_from(KEYWORD.len().saturating_add(text.len())).map_err(|_| too_large)?;
    let mut crc = flate2::Crc::new();
    for part in [&b"tEXt"[..], KEYWORD, text.as_bytes()] {
        crc.update(part);
    }
    Ok([head, &length.to_be_bytes(), b"tEXt", KEYWORD, text.as_bytes(), &crc.sum().to_be_bytes(), rest].concat())
}

/// An image of `size` bytes within the cap of a file.
fn held(size: usize, limits: &FileLimits) -> Result<(), FileWriteError> {
    if size > limits.max_file_bytes { Err(FileWriteError::FileTooLarge { cap: limits.max_file_bytes }) } else { Ok(()) }
}

#[cfg(kani)]
mod kani_k7;
