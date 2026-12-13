//! **The shapes format of the clipboard** (the public specification is the section "The clipboard fragment" of `docs/diacraft-format.md`): a selection
//! of shapes with what they use, as a small `.diacraft` package behind a header that says how long it is.
//!
//! ```text
//!  0  magic     8 bytes  "DCSHAPES"
//!  8  version   u16      2
//! 10  flags     u16      0, or 1 for a marker
//! 12  meta      u32      length of the meta block, bytes
//! 16  package   u32      length of the package, bytes
//! 20  checksum  u32      CRC-32 of the meta block and then the package
//! 24  meta block, then package
//! ```
//!
//! Numbers are little-endian. **The header says where the fragment ends**: bytes after it are not part of it, since a system clipboard may hand back more than was put
//! on it. The package is the `.diacraft` package of a document of one page (the page the shapes were copied from, cut to the shapes selected and the settings they
//! need) with the masters, styles, colour entries and face names they use, and their pictures. The meta block says what a paste needs beside the model: the box that
//! held the shapes, for each shape of the page the map that carries a member copied alone out of its groups, and for each master whether its ids told it apart in the
//! drawing it came from.
//!
//! ```text
//! bounds          4 f64: left, bottom, right, top
//! entries         u32 n, then n times: u8 flags (0, or bit 0: lifted out of groups, then bit 1: the map flips x and bit 2: it flips y); when lifted 3 f64: the
//!                 map's angle in radians and its move right and up; u16 k, k u32: the IDs of the groups it left
//! masters         u32 m, then m times: u32 ID, u8 flags (bit 0: its UniqueID is on no other master there; bit 1: so is its BaseID)
//! source          u32 k, then k bytes: the absolute path of the drawing's file the shapes were copied from, UTF-8 (k = 0: none)
//! ```
//!
//! **The source** (owner ruling on 2026-11-29, as fragment version 2): a copy from a drawing that has a file names that file, so that Paste as
//! Hyperlink can link back to it. The path goes only in DiaCraft's own format, never in the copy a web page can read ([`without_source`]); one longer than
//! [`MAX_SOURCE_CHARS`] characters, or holding a NUL, is not recorded. A reader takes it as hostile: its length is checked against the bytes of the meta block,
//! it must be text of at most [`MAX_SOURCE_CHARS`] characters with no NUL, and nothing here opens or resolves it. **Version 2 alone is read**: a higher one is a
//! newer DiaCraft's and a lower one is not known, and each is refused, in words.
//!
//! **A marker** ([`marker`], flags 1) stands for a copy that stayed with the program that made it (too large, or holding what the format cannot carry): its meta
//! block is a `u64` that tells copies apart and it has no package. A reader refuses to paste it, and says the copy did not leave.
//!
//! **Never crash.** Every byte is another program's. The lengths are checked against the bytes there are and against [`MAX_BYTES`] before anything is made; the counts
//! against the bytes that are left of the meta block; the checksum before the package is read; the package is read within [`Limits`] as a file is; and what the
//! package holds is held to what a selection can hold, so that nothing a copy never puts there reaches a paste. A refusal is in words and never partial.

use std::collections::HashSet;

use diacraft_doc::{Document, MAX_SHAPE_DEPTH, Shape};

use crate::{Kind, Limits, NativeError, State, WriteOptions, read, write};

/// The first bytes of a fragment.
pub const MAGIC: [u8; 8] = *b"DCSHAPES";
/// The version of the format: the one this DiaCraft writes, and the only one it reads.
pub const VERSION: u16 = 2;
/// The most characters of the source's path: the most `hyperlink.set` takes for one text.
pub const MAX_SOURCE_CHARS: usize = 4_096;
/// The most bytes of the source's path: four for each character.
const MAX_SOURCE_BYTES: usize = MAX_SOURCE_CHARS * 4;
/// The flags of a marker.
const MARKER: u16 = 1;
/// The bytes of a marker's meta block: which copy it stands for.
const MARKER_BYTES: usize = 8;
/// The bytes of the header.
pub const HEADER_BYTES: usize = 24;
/// The most bytes a fragment may be: what one format of the system clipboard holds, the cap on a picture.
pub const MAX_BYTES: usize = 64 * 1024 * 1024;
/// The most bytes of the meta block.
pub const MAX_META_BYTES: usize = 8 * 1024 * 1024;
/// The most shapes, members counted, a fragment holds: what a copy takes at most.
pub const MAX_SHAPES: usize = 50_000;
/// The most masters a fragment holds: far more than a selection of a drawing uses.
pub const MAX_MASTERS: usize = 4_096;
/// The most groups a shape copied alone can have left: no deeper than the model nests.
pub const MAX_LEAVES: usize = MAX_SHAPE_DEPTH;
/// The most entries of the container a fragment may have: the document, one page, the masters, the pictures and the state.
const MAX_PARTS: usize = 20_000;
/// A coordinate of the box beyond this is no coordinate of a drawing.
const MAX_COORDINATE: f64 = 1.0e12;

/// The name the format has on the Windows clipboard.
pub const WINDOWS_NAME: &str = "DiaCraft Shapes";
/// The type it has on the macOS pasteboard.
pub const MAC_NAME: &str = "app.diacraft.shapes";
/// The MIME type it has on X11 and Wayland, and in a browser's custom formats.
pub const MIME_NAME: &str = "application/x-diacraft-shapes";

/// What a paste needs to know of a shape of the fragment's page beside the model.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Entry {
    /// The map that carries the cells of a member copied alone out of its groups, from the frame they are in to the page. `None` for a shape that was a shape of the page.
    pub lift: Option<Lifted>,
    /// The `ID`s of the groups it was in, outermost first.
    pub leaves: Vec<u32>,
}

/// A rigid map with flips, from a frame to the page: the flips (about the origin), then the turn by `angle`, then the move by (`dx`, `dy`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Lifted {
    pub angle: f64,
    pub flip_x: bool,
    pub flip_y: bool,
    pub dx: f64,
    pub dy: f64,
}

/// Whether a master's ids told it apart among the masters of the drawing it was copied from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MasterIdentity {
    pub id: u32,
    pub unique_is_unique: bool,
    pub base_is_unique: bool,
}

/// A selection and what it uses.
#[derive(Clone, Debug)]
pub struct Fragment {
    /// A document of one page, whose shapes are the selection in the order of the drawing, with the masters, styles, colours and faces they use.
    pub document: Document,
    /// The box that held the shapes on their page, in its drawing units: left, bottom, right, top.
    pub bounds: [f64; 4],
    /// One entry for each shape of the page, in order.
    pub entries: Vec<Entry>,
    /// One for each master of the document.
    pub masters: Vec<MasterIdentity>,
    /// The absolute path of the drawing's file the shapes were copied from: `None` for a drawing never saved and for the
    /// copy a web page reads. A path [`is_recordable`] refuses is written as none.
    pub source: Option<String>,
}

/// Why bytes were not taken as a fragment, or a fragment could not be made.
#[derive(Debug)]
pub enum FragmentError {
    /// The bytes do not begin as a fragment does.
    NotShapes,
    /// A fragment of a version after this one.
    Newer(u16),
    /// Something this version does not know.
    Unknown(&'static str),
    /// Fewer bytes than the header says.
    Truncated,
    /// Larger than a fragment may be.
    TooLarge(&'static str),
    /// Not what the format says.
    Damaged(&'static str),
    /// A marker: its copy stayed with the program that made it.
    NotCarried,
    /// The package could not be read or written.
    Package(NativeError),
}

impl std::fmt::Display for FragmentError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FragmentError::NotShapes => f.write_str("what the clipboard holds is not DiaCraft shapes"),
            FragmentError::Newer(version) => {
                write!(f, "the shapes were copied by a newer DiaCraft (shapes format {version}), which this one cannot read")
            }
            FragmentError::Unknown(what) => write!(f, "the shapes are in a form this DiaCraft does not know: {what}"),
            FragmentError::Truncated => f.write_str("the shapes are cut short: there is less than they say"),
            FragmentError::TooLarge(what) => write!(f, "the shapes are too large: {what}"),
            FragmentError::Damaged(what) => write!(f, "the shapes are damaged: {what}"),
            FragmentError::NotCarried => f.write_str("the copy did not leave the DiaCraft that made it"),
            FragmentError::Package(why) => write!(f, "the shapes cannot be read or written: {why}"),
        }
    }
}

impl std::error::Error for FragmentError {}

/// The limits a fragment is read within: a file's, with the file and the entries held to what a fragment may be. The caller lowers [`Limits::max_memory`] to what is free.
pub fn limits() -> Limits {
    let mut limits = Limits { max_file_bytes: MAX_BYTES as u64, ..Limits::default() };
    limits.container.max_parts = MAX_PARTS;
    limits
}

/// The marker of a copy that stays with the program that made it: `nonce` tells one copy's marker from another's.
pub fn marker(nonce: u64) -> Vec<u8> {
    let body = nonce.to_le_bytes();
    let mut out = Vec::with_capacity(HEADER_BYTES + MARKER_BYTES);
    header(&mut out, MARKER, MARKER_BYTES as u32, 0, crc32fast::hash(&body));
    out.extend_from_slice(&body);
    out
}

/// Writes a header into `out`.
fn header(out: &mut Vec<u8>, flags: u16, meta: u32, package: u32, checksum: u32) {
    out.extend_from_slice(&MAGIC);
    out.extend_from_slice(&VERSION.to_le_bytes());
    out.extend_from_slice(&flags.to_le_bytes());
    out.extend_from_slice(&meta.to_le_bytes());
    out.extend_from_slice(&package.to_le_bytes());
    out.extend_from_slice(&checksum.to_le_bytes());
}

/// The fragment at the head of `bytes`, as long as its header says: whatever follows it is not part of it. Only the header is looked at; [`decode`] checks the rest.
pub fn delimited(bytes: &[u8]) -> Result<&[u8], FragmentError> {
    let Some(magic) = bytes.get(..MAGIC.len()) else {
        return Err(if MAGIC.starts_with(bytes) && !bytes.is_empty() { FragmentError::Truncated } else { FragmentError::NotShapes });
    };
    if magic != MAGIC {
        return Err(FragmentError::NotShapes);
    }
    let header = bytes.get(..HEADER_BYTES).ok_or(FragmentError::Truncated)?;
    let mut fields = Take(header.get(MAGIC.len()..).unwrap_or_default());
    let version = fields.u16().ok_or(FragmentError::Truncated)?;
    if version > VERSION {
        return Err(FragmentError::Newer(version));
    }
    if version < VERSION {
        return Err(FragmentError::Unknown("its version"));
    }
    if fields.u16().ok_or(FragmentError::Truncated)? > MARKER {
        return Err(FragmentError::Unknown("its flags"));
    }
    let meta = length(fields.u32().ok_or(FragmentError::Truncated)?);
    let package = length(fields.u32().ok_or(FragmentError::Truncated)?);
    if meta > MAX_META_BYTES {
        return Err(FragmentError::TooLarge("what it says of the shapes passes its limit"));
    }
    let total = HEADER_BYTES.checked_add(meta).and_then(|n| n.checked_add(package)).filter(|n| *n <= MAX_BYTES);
    let total = total.ok_or(FragmentError::TooLarge("they pass 64 MiB"))?;
    bytes.get(..total).ok_or(FragmentError::Truncated)
}

/// Reads a fragment from the head of `bytes` within `limits` ([`limits`], with less memory where less is free).
pub fn decode(bytes: &[u8], limits: &Limits) -> Result<Fragment, FragmentError> {
    let parts = parts(bytes)?;
    let meta = read_meta(parts.meta)?;
    let (document, opened) = read(parts.package, limits).map_err(FragmentError::Package)?;
    if !opened.notes.is_empty() {
        return Err(FragmentError::Damaged("a picture or a part of them is missing"));
    }
    if opened.kept_parts > 0 {
        return Err(FragmentError::Unknown("a part this DiaCraft does not know"));
    }
    let fragment = Fragment { document, bounds: meta.bounds, entries: meta.entries, masters: meta.masters, source: meta.source };
    check(&fragment)?;
    Ok(fragment)
}

/// The source of the fragment at the head of `bytes`: the path of the drawing's file its shapes were copied from, `None` when it names none
/// (a drawing never saved, the copy a web page reads). The header, the checksum and the meta block are checked as [`decode`] checks
/// them; the package is not read, since only the path is wanted. The path is never opened or resolved here.
pub fn source_of(bytes: &[u8]) -> Result<Option<String>, FragmentError> {
    let parts = parts(bytes)?;
    Ok(read_meta(parts.meta)?.source)
}

/// The fragment at the head of `bytes` as the copy a web page reads takes it: **with no source**, the same fragment otherwise. A fragment
/// that names none is given as it is, and a marker too.
pub fn without_source(bytes: &[u8]) -> Result<Vec<u8>, FragmentError> {
    let whole = delimited(bytes)?;
    let parts = match parts(whole) {
        Err(FragmentError::NotCarried) => return Ok(whole.to_vec()),
        other => other?,
    };
    let at = read_meta(parts.meta)?.source_at;
    let kept = parts.meta.get(..at).ok_or(META)?;
    if parts.meta.len().saturating_sub(at) == 4 {
        // Its length is 0 already: nothing to take out.
        return Ok(whole.to_vec());
    }
    let mut body = Vec::new();
    body.try_reserve_exact(kept.len().saturating_add(4).saturating_add(parts.package.len()))
        .map_err(|_| FragmentError::TooLarge("there is not enough memory for them"))?;
    body.extend_from_slice(kept);
    body.extend_from_slice(&0_u32.to_le_bytes());
    let meta_length = u32::try_from(body.len()).map_err(|_| FragmentError::TooLarge("they pass 64 MiB"))?;
    let package_length = u32::try_from(parts.package.len()).map_err(|_| FragmentError::TooLarge("they pass 64 MiB"))?;
    body.extend_from_slice(parts.package);
    let mut out = Vec::new();
    out.try_reserve_exact(HEADER_BYTES.saturating_add(body.len())).map_err(|_| FragmentError::TooLarge("there is not enough memory for them"))?;
    header(&mut out, 0, meta_length, package_length, crc32fast::hash(&body));
    out.extend_from_slice(&body);
    Ok(out)
}

/// Whether `path` can be the source of a fragment: at most [`MAX_SOURCE_CHARS`] characters, not empty, and no NUL. One that cannot is not recorded.
pub fn is_recordable(path: &str) -> bool {
    !path.is_empty() && !path.contains('\0') && path.chars().take(MAX_SOURCE_CHARS + 1).count() <= MAX_SOURCE_CHARS
}

/// The parts of a fragment that is not a marker, its checksum checked.
struct Parts<'a> {
    meta: &'a [u8],
    package: &'a [u8],
}

/// Splits the fragment at the head of `bytes` into its meta block and its package, after its header and checksum are checked; a marker is refused.
fn parts(bytes: &[u8]) -> Result<Parts<'_>, FragmentError> {
    let whole = delimited(bytes)?;
    let header = whole.get(..HEADER_BYTES).ok_or(FragmentError::Truncated)?;
    let body = whole.get(HEADER_BYTES..).ok_or(FragmentError::Truncated)?;
    let mut fields = Take(header.get(MAGIC.len()..).unwrap_or_default());
    // The version, which `delimited` has checked.
    fields.u16().ok_or(FragmentError::Truncated)?;
    let flags = fields.u16().ok_or(FragmentError::Truncated)?;
    let meta_length = length(fields.u32().ok_or(FragmentError::Truncated)?);
    let package_length = fields.u32().ok_or(FragmentError::Truncated)?;
    let checksum = fields.u32().ok_or(FragmentError::Truncated)?;
    if crc32fast::hash(body) != checksum {
        return Err(FragmentError::Damaged("the checksum of the shapes does not match them"));
    }
    if flags == MARKER {
        return Err(if meta_length == MARKER_BYTES && package_length == 0 {
            FragmentError::NotCarried
        } else {
            FragmentError::Damaged("a marker holds more than which copy it stands for")
        });
    }
    let meta = body.get(..meta_length).ok_or(FragmentError::Truncated)?;
    let package = body.get(meta_length..).ok_or(FragmentError::Truncated)?;
    Ok(Parts { meta, package })
}

/// The bytes of `fragment`: the same fragment gives the same bytes. Refused, in words, for one a reader would refuse and for one past the limits.
pub fn encode(fragment: &Fragment) -> Result<Vec<u8>, FragmentError> {
    check(fragment)?;
    let meta = write_meta(fragment)?;
    let room = MAX_BYTES.saturating_sub(HEADER_BYTES).saturating_sub(meta.len());
    let options = WriteOptions {
        kind: Kind::Drawing,
        written_by: "DiaCraft clipboard".to_owned(),
        preview: None,
        limits: Limits { max_file_bytes: u64::try_from(room).unwrap_or(u64::MAX), ..Limits::default() },
    };
    let package = write(&fragment.document, &State::default(), None, &options)
        .map_err(|e| match e {
            NativeError::TooLarge(_) => FragmentError::TooLarge("they pass 64 MiB"),
            other => FragmentError::Package(other),
        })?
        .bytes;
    if package.len() > room {
        return Err(FragmentError::TooLarge("they pass 64 MiB"));
    }
    let mut body = meta;
    let meta_length = u32::try_from(body.len()).map_err(|_| FragmentError::TooLarge("they pass 64 MiB"))?;
    let package_length = u32::try_from(package.len()).map_err(|_| FragmentError::TooLarge("they pass 64 MiB"))?;
    body.extend_from_slice(&package);
    let mut out = Vec::new();
    out.try_reserve_exact(HEADER_BYTES.saturating_add(body.len())).map_err(|_| FragmentError::TooLarge("there is not enough memory for them"))?;
    header(&mut out, 0, meta_length, package_length, crc32fast::hash(&body));
    out.extend_from_slice(&body);
    Ok(out)
}

/// A length of the header as a `usize`: past what a `usize` holds is past every cap.
fn length(n: u32) -> usize {
    usize::try_from(n).unwrap_or(usize::MAX)
}

/// Reads little-endian numbers off the head of a slice.
struct Take<'a>(&'a [u8]);

impl<'a> Take<'a> {
    /// The next `n` bytes.
    fn bytes(&mut self, n: usize) -> Option<&'a [u8]> {
        let (head, rest) = self.0.split_at_checked(n)?;
        self.0 = rest;
        Some(head)
    }

    fn array<const N: usize>(&mut self) -> Option<[u8; N]> {
        let (head, rest) = self.0.split_at_checked(N)?;
        self.0 = rest;
        head.try_into().ok()
    }

    fn u8(&mut self) -> Option<u8> {
        self.array().map(u8::from_le_bytes)
    }

    fn u16(&mut self) -> Option<u16> {
        self.array().map(u16::from_le_bytes)
    }

    fn u32(&mut self) -> Option<u32> {
        self.array().map(u32::from_le_bytes)
    }

    fn f64(&mut self) -> Option<f64> {
        self.array().map(f64::from_le_bytes)
    }
}

const META: FragmentError = FragmentError::Damaged("what it says of the shapes is not as the format says");

/// The least bytes an entry and a master take: a count that says more of them than the bytes left could hold is refused before room is made.
const ENTRY_LEAST: usize = 3;
const MASTER_BYTES: usize = 5;

/// What the meta block says.
struct Meta {
    bounds: [f64; 4],
    entries: Vec<Entry>,
    masters: Vec<MasterIdentity>,
    source: Option<String>,
    /// Where the source's length is in the block.
    source_at: usize,
}

fn read_meta(bytes: &[u8]) -> Result<Meta, FragmentError> {
    let mut at = Take(bytes);
    let mut bounds = [0.0; 4];
    for side in &mut bounds {
        *side = at.f64().ok_or(META)?;
    }
    let count = length(at.u32().ok_or(META)?);
    if count > MAX_SHAPES {
        return Err(FragmentError::TooLarge("more shapes than a copy holds"));
    }
    if count > at.0.len() / ENTRY_LEAST {
        return Err(META);
    }
    let mut entries = Vec::with_capacity(count);
    for _ in 0..count {
        let flags = at.u8().ok_or(META)?;
        let lift = match flags {
            0 => None,
            1 | 3 | 5 | 7 => {
                let angle = at.f64().ok_or(META)?;
                let dx = at.f64().ok_or(META)?;
                let dy = at.f64().ok_or(META)?;
                Some(Lifted { angle, flip_x: flags & 2 != 0, flip_y: flags & 4 != 0, dx, dy })
            }
            _ => return Err(FragmentError::Unknown("a kind of shape it copied")),
        };
        let leaves = usize::from(at.u16().ok_or(META)?);
        if leaves > MAX_LEAVES {
            return Err(FragmentError::TooLarge("more groups than a drawing nests"));
        }
        let leaves = (0..leaves).map(|_| at.u32().ok_or(META)).collect::<Result<Vec<_>, _>>()?;
        entries.push(Entry { lift, leaves });
    }
    let count = length(at.u32().ok_or(META)?);
    if count > MAX_MASTERS {
        return Err(FragmentError::TooLarge("more masters than a selection uses"));
    }
    if count > at.0.len() / MASTER_BYTES {
        return Err(META);
    }
    let mut masters = Vec::with_capacity(count);
    for _ in 0..count {
        let id = at.u32().ok_or(META)?;
        let flags = at.u8().ok_or(META)?;
        if flags > 3 {
            return Err(FragmentError::Unknown("a flag of a master"));
        }
        masters.push(MasterIdentity { id, unique_is_unique: flags & 1 != 0, base_is_unique: flags & 2 != 0 });
    }
    let source_at = bytes.len().saturating_sub(at.0.len());
    let source = read_source(&mut at)?;
    if !at.0.is_empty() {
        return Err(FragmentError::Unknown("more than the format says of the shapes"));
    }
    Ok(Meta { bounds, entries, masters, source, source_at })
}

/// The source's path at the end of a version-2 meta block: its length is checked against the bytes left, and it must be text of at most
/// [`MAX_SOURCE_CHARS`] characters with no NUL.
fn read_source(at: &mut Take<'_>) -> Result<Option<String>, FragmentError> {
    let n = length(at.u32().ok_or(META)?);
    if n == 0 {
        return Ok(None);
    }
    if n > at.0.len() {
        return Err(FragmentError::Damaged("the path of the drawing they were copied from is longer than what holds it"));
    }
    if n > MAX_SOURCE_BYTES {
        return Err(FragmentError::TooLarge("the path of the drawing they were copied from passes 4,096 characters"));
    }
    let bytes = at.bytes(n).ok_or(META)?;
    let text = std::str::from_utf8(bytes).map_err(|_| FragmentError::Damaged("the path of the drawing they were copied from is not text"))?;
    if text.contains('\0') {
        return Err(FragmentError::Damaged("the path of the drawing they were copied from holds a NUL"));
    }
    if text.chars().count() > MAX_SOURCE_CHARS {
        return Err(FragmentError::TooLarge("the path of the drawing they were copied from passes 4,096 characters"));
    }
    Ok(Some(text.to_owned()))
}

fn write_meta(f: &Fragment) -> Result<Vec<u8>, FragmentError> {
    let too_large = || FragmentError::TooLarge("what it says of the shapes passes its limit");
    let mut out = Vec::new();
    for side in f.bounds {
        out.extend_from_slice(&side.to_le_bytes());
    }
    out.extend_from_slice(&u32::try_from(f.entries.len()).map_err(|_| too_large())?.to_le_bytes());
    for entry in &f.entries {
        match entry.lift {
            None => out.push(0),
            Some(map) => {
                out.push(1 | (u8::from(map.flip_x) << 1) | (u8::from(map.flip_y) << 2));
                for value in [map.angle, map.dx, map.dy] {
                    out.extend_from_slice(&value.to_le_bytes());
                }
            }
        }
        out.extend_from_slice(&u16::try_from(entry.leaves.len()).map_err(|_| too_large())?.to_le_bytes());
        for group in &entry.leaves {
            out.extend_from_slice(&group.to_le_bytes());
        }
        if out.len() > MAX_META_BYTES {
            return Err(too_large());
        }
    }
    out.extend_from_slice(&u32::try_from(f.masters.len()).map_err(|_| too_large())?.to_le_bytes());
    for master in &f.masters {
        out.extend_from_slice(&master.id.to_le_bytes());
        out.push(u8::from(master.unique_is_unique) | (u8::from(master.base_is_unique) << 1));
    }
    // A path that cannot be recorded is written as none.
    let source = f.source.as_deref().filter(|path| is_recordable(path)).unwrap_or_default();
    out.extend_from_slice(&u32::try_from(source.len()).map_err(|_| too_large())?.to_le_bytes());
    out.extend_from_slice(source.as_bytes());
    if out.len() > MAX_META_BYTES {
        return Err(too_large());
    }
    Ok(out)
}

/// What a fragment must be, whoever made it: the document of a selection and nothing else, with one entry for each shape of its page and one identity for each master.
fn check(f: &Fragment) -> Result<(), FragmentError> {
    let doc = &f.document;
    if !doc.themes.is_empty()
        || !doc.parts.is_empty()
        || !doc.comments.is_empty()
        || !doc.validation.is_empty()
        || !doc.shape_data_sets.is_empty()
        || doc.vsdx.is_some()
        || doc.diacraft.is_some()
    {
        return Err(FragmentError::Unknown("content that a selection of shapes does not have"));
    }
    let (Some(page), 1) = (doc.pages.iter().next(), doc.pages.len()) else {
        return Err(FragmentError::Damaged("it does not hold the one page of a selection"));
    };
    if page.shapes.is_empty() {
        return Err(FragmentError::Damaged("it holds no shape"));
    }
    if f.entries.len() != page.shapes.len() {
        return Err(FragmentError::Damaged("what it says of the shapes does not match them"));
    }
    count_shapes(page.shapes.iter().map(|s| &**s))?;
    let [left, bottom, right, top] = f.bounds;
    if !f.bounds.iter().all(|v| v.is_finite() && v.abs() <= MAX_COORDINATE) || left > right || bottom > top {
        return Err(FragmentError::Damaged("the box of the shapes is not a box"));
    }
    for entry in &f.entries {
        if entry.leaves.len() > MAX_LEAVES {
            return Err(FragmentError::TooLarge("more groups than a drawing nests"));
        }
        if entry.lift.is_some_and(|map| ![map.angle, map.dx, map.dy].iter().all(|v| v.is_finite() && v.abs() <= MAX_COORDINATE)) {
            return Err(FragmentError::Damaged("a shape's place is not a place"));
        }
    }
    if doc.masters.len() > MAX_MASTERS || f.masters.len() > MAX_MASTERS {
        return Err(FragmentError::TooLarge("more masters than a selection uses"));
    }
    let held: HashSet<u32> = doc.masters.iter().map(|m| m.id).collect();
    let said: HashSet<u32> = f.masters.iter().map(|m| m.id).collect();
    if held.len() != doc.masters.len() || said.len() != f.masters.len() || held != said {
        return Err(FragmentError::Damaged("what it says of the masters does not match them"));
    }
    Ok(())
}

/// Refuses more shapes than a copy holds, members counted. The walk keeps its own stack and stops at the first shape past the cap.
fn count_shapes<'a>(top: impl Iterator<Item = &'a Shape>) -> Result<(), FragmentError> {
    let mut count = 0_usize;
    let mut stack: Vec<&Shape> = Vec::new();
    for shape in top {
        stack.push(shape);
        while let Some(shape) = stack.pop() {
            count = count.saturating_add(1);
            if count.saturating_add(stack.len()) > MAX_SHAPES {
                return Err(FragmentError::TooLarge("more shapes than a copy holds"));
            }
            if shape.children.len() > MAX_SHAPES {
                return Err(FragmentError::TooLarge("more shapes than a copy holds"));
            }
            stack.extend(shape.children.iter().map(|s| &**s));
        }
    }
    Ok(())
}
