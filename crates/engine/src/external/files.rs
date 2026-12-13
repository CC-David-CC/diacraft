//! A pasted list of files (ours): Windows' `CF_HDROP` (a `DROPFILES` header and a list of paths), a `text/uri-list` or a macOS
//! file URL, and a file manager's list that begins with `copy` or `cut`. **Local files only**: a `file:` address with no host or `localhost`, or a path from
//! a drive or the root; a network address (`file://server/…`, `\\server\share`, any other scheme) is never resolved. The pictures among them are read as
//! Insert, Pictures reads them (an SVG or an SVGZ file among them), at most [`MAX_FILES`] files, [`MAX_FILE_BYTES`] between the pictures; a drawing is named and not opened; what else there is
//! is left and counted.

use std::path::{Path, PathBuf};

use super::{Content, Kind, Picture, Read, content};
use crate::draw::pictures::{self, MAX_PICTURE_BYTES};

/// The most files a pasted list names.
pub const MAX_FILES: usize = 64;
/// The most bytes of the pictures one paste reads.
pub const MAX_FILE_BYTES: u64 = 128 * 1024 * 1024;
/// The most bytes of a list of files.
pub const MAX_LIST_BYTES: usize = 1024 * 1024;

/// The file types of drawings, told by their names: they are not read.
const DRAWINGS: [&str; 11] = ["diacraft", "vsdx", "vsdm", "vssx", "vssm", "vstx", "odg", "otg", "drawio", "vsd", "vdx"];

/// A picture a pasted list named.
#[derive(Clone, Debug, PartialEq)]
pub struct PastedFile {
    /// The file's name, for a message.
    pub name: String,
    pub picture: Picture,
}

/// What a pasted list of files holds.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileSet {
    /// The pictures, in the list's order.
    pub pictures: Vec<PastedFile>,
    /// The drawings, which a paste does not open.
    pub drawings: Vec<PathBuf>,
}

/// The paths of this computer a list of files names ([`Kind::UriList`] or [`Kind::DropFiles`]), and how many names it holds that are not: the list is read,
/// and no file is.
pub fn list_paths(kind: Kind, bytes: &[u8]) -> Result<(Vec<PathBuf>, usize), String> {
    match kind {
        Kind::DropFiles => drop_paths(bytes),
        _ => uri_paths(bytes),
    }
}

/// `file:` addresses, a line each, comments and a file manager's first line `copy` or `cut` left out.
pub(super) fn uri_list(bytes: &[u8]) -> Result<Read, String> {
    let (paths, refused) = uri_paths(bytes)?;
    read_all(paths, refused)
}

fn uri_paths(bytes: &[u8]) -> Result<(Vec<PathBuf>, usize), String> {
    let text = std::str::from_utf8(bytes).map_err(|_| "the list of files is not text".to_owned())?;
    let mut paths = Vec::new();
    let mut refused = 0usize;
    for (at, line) in text.split(['\n', '\r', '\0']).map(str::trim).filter(|l| !l.is_empty()).enumerate() {
        if line.starts_with('#') || (at == 0 && (line == "copy" || line == "cut")) {
            continue;
        }
        match local_path(line) {
            Some(path) => paths.push(path),
            None => refused = refused.saturating_add(1),
        }
        if paths.len() > MAX_FILES {
            return Err(format!("the list names more than {MAX_FILES} files"));
        }
    }
    Ok((paths, refused))
}

/// The path of a `file:` address of this computer.
fn local_path(uri: &str) -> Option<PathBuf> {
    let rest = uri.get(..5).filter(|s| s.eq_ignore_ascii_case("file:")).and_then(|_| uri.get(5..))?;
    let rest = match rest.strip_prefix("//") {
        Some(after) => {
            let slash = after.find('/')?;
            let host = after.get(..slash)?;
            if !(host.is_empty() || host.eq_ignore_ascii_case("localhost")) {
                return None;
            }
            after.get(slash..)?
        }
        None => rest,
    };
    let rest = rest.split(['?', '#']).next().unwrap_or_default();
    let decoded = percent_decode(rest)?;
    // `file:///C:/x` names a drive: the slash before it is no part of the path.
    let path = match decoded.as_bytes() {
        [b'/', drive, b':', ..] if drive.is_ascii_alphabetic() => decoded.get(1..)?,
        _ => decoded.as_str(),
    };
    is_local(path).then(|| PathBuf::from(path))
}

/// A path from the root of this computer or from a drive, and not one of a network share.
fn is_local(path: &str) -> bool {
    if path.contains('\0') || path.starts_with("//") || path.starts_with("\\\\") || path.starts_with("/\\") || path.starts_with("\\/") {
        return false;
    }
    let drive = matches!(path.as_bytes(), [d, b':', sep, ..] if d.is_ascii_alphabetic() && matches!(sep, b'/' | b'\\'));
    drive || path.starts_with('/')
}

fn percent_decode(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0usize;
    while let Some(&b) = bytes.get(at) {
        if b == b'%' {
            let digit = |n: usize| bytes.get(at.checked_add(n)?).and_then(|d| char::from(*d).to_digit(16));
            let value = digit(1)?.checked_mul(16)?.checked_add(digit(2)?)?;
            out.push(u8::try_from(value).ok()?);
            at = at.saturating_add(3);
        } else {
            out.push(b);
            at = at.saturating_add(1);
        }
    }
    String::from_utf8(out).ok()
}

/// The paths of a `DROPFILES` block: a header of 20 bytes naming where the list starts and whether it is UTF-16, then the names, each ended by a NUL, and a
/// NUL after the last.
pub(super) fn drop_files(bytes: &[u8]) -> Result<Read, String> {
    let (paths, refused) = drop_paths(bytes)?;
    read_all(paths, refused)
}

fn drop_paths(bytes: &[u8]) -> Result<(Vec<PathBuf>, usize), String> {
    let broken = || "the list of files on the clipboard is broken".to_owned();
    let number = |at: usize| bytes.get(at..at.checked_add(4)?).and_then(|b| <[u8; 4]>::try_from(b).ok()).map(u32::from_le_bytes);
    let start = number(0).and_then(|n| usize::try_from(n).ok()).filter(|n| *n >= 20).ok_or_else(broken)?;
    let wide = number(16).ok_or_else(broken)? != 0;
    let list = bytes.get(start..).ok_or_else(broken)?;
    let names: Vec<String> = if wide {
        let units: Vec<u16> = list.as_chunks::<2>().0.iter().map(|b| u16::from_le_bytes(*b)).collect();
        let end = units.windows(2).position(|w| w == [0, 0]).ok_or_else(broken)?;
        units.get(..end).unwrap_or_default().split(|u| *u == 0).map(String::from_utf16).collect::<Result<_, _>>().map_err(|_| broken())?
    } else {
        let end = list.windows(2).position(|w| w == [0, 0]).ok_or_else(broken)?;
        // The bytes of a narrow list are the computer's code page: Western European, as a name's ASCII is in every one.
        list.get(..end).unwrap_or_default().split(|b| *b == 0).map(|name| name.iter().map(|b| super::text::windows_1252(*b)).collect()).collect()
    };
    let mut paths = Vec::new();
    let mut refused = 0usize;
    for name in names.iter().filter(|n| !n.is_empty()) {
        if is_local(name) {
            paths.push(PathBuf::from(name));
        } else {
            refused = refused.saturating_add(1);
        }
        if paths.len() > MAX_FILES {
            return Err(format!("the list names more than {MAX_FILES} files"));
        }
    }
    Ok((paths, refused))
}

/// The name of a file, for a message.
fn name_of(path: &Path) -> String {
    let name = path.file_name().map_or_else(|| path.to_string_lossy(), |n| n.to_string_lossy());
    crate::text::shown(&name, 80)
}

fn is_drawing(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| DRAWINGS.iter().any(|d| e.eq_ignore_ascii_case(d)))
}

/// Reads the pictures of `paths` within the budgets, and says what was left.
fn read_all(paths: Vec<PathBuf>, refused: usize) -> Result<Read, String> {
    let mut set = FileSet::default();
    let mut total = 0u64;
    let mut others = 0usize;
    let mut held = Vec::new();
    for path in paths {
        if is_drawing(&path) {
            set.drawings.push(path);
            continue;
        }
        let Ok(len) = crate::file::file_len(&path) else {
            others = others.saturating_add(1);
            continue;
        };
        if len > MAX_PICTURE_BYTES {
            others = others.saturating_add(1);
            continue;
        }
        total = total.saturating_add(len);
        if total > MAX_FILE_BYTES {
            return Err(format!("the pictures of the list are more than {} MiB between them", MAX_FILE_BYTES / (1024 * 1024)));
        }
        let Ok(bytes) = crate::file::read_file(&path, MAX_PICTURE_BYTES) else {
            others = others.saturating_add(1);
            continue;
        };
        match pictures::read_picture(bytes) {
            Ok(taken) => {
                let name = name_of(&path);
                // An SVG that is held and shown as a placeholder says why, as an insertion of it does, and so does a BMP whose every pixel is see-through.
                if let (pictures::Format::Svg, Some(why)) = (taken.info.format, &taken.note) {
                    held.push(format!("{name}: {why}"));
                } else if taken.info.format == pictures::Format::Bmp && pictures::has_no_visible_pixels(&taken.bytes) {
                    held.push(format!("{name}: {}", pictures::NO_VISIBLE_PIXELS_NOTE));
                }
                set.pictures.push(PastedFile { name, picture: Picture { bytes: taken.bytes, info: taken.info } });
            }
            Err(_) => others = others.saturating_add(1),
        }
    }
    let mut notes = held;
    if others > 0 {
        let (files, are) = if others == 1 { ("file", "is not a picture and was") } else { ("files", "are not pictures and were") };
        notes.push(format!("{others} {files} {are} not pasted"));
    }
    if refused > 0 {
        notes.push(format!("{refused} not on this computer and not read"));
    }
    if let Some(drawing) = set.drawings.first() {
        let more = set.drawings.len().saturating_sub(1);
        let and = if more == 0 { String::new() } else { format!(" and {more} more") };
        notes.push(format!("{}{and}: a paste opens no drawing, open it with File, Open", name_of(drawing)));
    }
    if set.pictures.is_empty() && set.drawings.is_empty() {
        let why = (!notes.is_empty()).then(|| notes.join("; "));
        return Ok(Read::Nothing(why));
    }
    let Read::Content(mut external) = content(Content::Files(set)) else { return Ok(Read::Nothing(None)) };
    external.notes = notes;
    Ok(Read::Content(external))
}
