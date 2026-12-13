//! The import keys of the generic cloud family (the owner's ruling of 2026-11-29 on the import keys).
//!
//! The names the reference app gives the masters of its cloud providers' sets are **import keys, and nothing else**. They are held in one input-only data file,
//! `family_cloud/import_keys.tsv`, read with `include_str!`: a row for each of the 1,542 reference masters, with the key, the id of the generic master it
//! maps to (none for the 613 masters DiaCraft does not build) and the metric size the reference drops it at. The file is read **only when a drawing is read**:
//!
//! * a master of a drawing that is no copy of a built-in master (its `BaseID` and `UniqueID` name none), whose name is a key **and whose size is the size
//!   the reference drops that key's master at** (within [`SIZE_SLACK_MM`]), **links to the generic master** the key names ([`master_of`]): the drawing
//!   opens with that master's stencil, and its shapes know the master they stand for. The drawing keeps its own master, its picture and its text: nothing of
//!   the reference's is redrawn or shown. The size keeps a master of another set that shares a plain name with a key (a network diagram's Router, a
//!   flowchart's Database) from being taken for a cloud master;
//! * a master whose key maps to none, a master whose name is no key, and one of another size, link to nothing, and the drawing keeps what it holds.
//!
//! **No listing, search, lookup by name, drop, Replace Shape, tooltip or text reads the file**, and no key is an alias or a search word: a key is never
//! shown. A name the reference gives two kinds (a database's table and a storage service's, a category's glyph and a status glyph) is told apart by the size
//! the drawing's master has: the row whose size is nearest names the master. The `cargo xtask brands` and `export-public` checks let this one file hold the
//! providers' names (`xtask/src/brands.rs`, `xtask/src/export/allowlist.txt`).

use std::collections::HashMap;
use std::sync::LazyLock;

use diacraft_doc::Master;

use crate::stencil::{MasterSpec, find_any};

/// The data file: a header line, then `key<TAB>generic master id or nothing<TAB>width mm<TAB>height mm` for each reference master.
static DATA: &str = include_str!("family_cloud/import_keys.tsv");

const MM_PER_INCH: f64 = 25.4;
/// The longest name looked up, in bytes: no key is longer, and a longer name of a drawing is no key and is not folded.
const MAX_NAME_BYTES: usize = 128;
/// How far, in millimetres on each side, a drawing's master may be from the size its key's row records and still be that master.
pub(crate) const SIZE_SLACK_MM: f64 = 0.5;

/// One row of the data file.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct KeyRow {
    /// The reference master's name.
    pub key: &'static str,
    /// The id of the generic master it maps to; `None` for a master DiaCraft does not build.
    pub target: Option<&'static str>,
    /// The size the reference drops it at, in millimetres.
    pub size_mm: (f64, f64),
}

/// A row of the file, or `None` for the header, a blank line or a line that is not a row.
fn parse(line: &'static str) -> Option<KeyRow> {
    if line.starts_with('#') || line.trim().is_empty() {
        return None;
    }
    let mut cells = line.split('\t');
    let key = cells.next()?;
    let target = cells.next()?;
    let width = cells.next()?.trim().parse::<f64>().ok()?;
    let height = cells.next()?.trim().parse::<f64>().ok()?;
    let target = (!target.trim().is_empty()).then_some(target.trim());
    Some(KeyRow { key, target, size_mm: (width, height) })
}

/// Every row of the file, in its order.
pub(crate) fn rows() -> impl Iterator<Item = KeyRow> {
    DATA.lines().filter_map(parse)
}

/// A name as the table compares it: in lower case, a hyphen and an underscore as a space, and every run of white space as one.
fn fold(name: &str) -> String {
    let spaced: String = name.chars().map(|c| if c == '-' || c == '_' { ' ' } else { c.to_ascii_lowercase() }).collect();
    spaced.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The name a drawing gives a master, without the `.<number>` that tells a second master of the same name from the first.
fn base_name(name: &str) -> &str {
    match name.rsplit_once('.') {
        Some((base, digits)) if !base.is_empty() && !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) => base,
        _ => name,
    }
}

/// The rows by folded key: made the first time a drawing's master asks.
static TABLE: LazyLock<HashMap<String, Vec<KeyRow>>> = LazyLock::new(|| {
    let mut table: HashMap<String, Vec<KeyRow>> = HashMap::new();
    for row in rows() {
        table.entry(fold(row.key)).or_default().push(row);
    }
    table
});

/// The rows of the key `name`: the name as it is, else without the number a drawing gives a second master of a name (`Router.12`).
fn rows_of(name: &str) -> Option<&'static Vec<KeyRow>> {
    let name = name.trim();
    if name.len() > MAX_NAME_BYTES {
        return None;
    }
    TABLE.get(&fold(name)).or_else(|| TABLE.get(&fold(base_name(name))))
}

/// What the import key `name` maps to: `Some(Some(id))` for a generic master, `Some(None)` for a reference master DiaCraft does not build, and `None` when the
/// name is no key. A key that names two kinds is told apart by `size_in`, the drawing's master's size in inches: the row of the nearest size; with no size, the
/// first row. The lookup of the family's tests: a drawing's master is linked by [`master_of`], which holds it to its size.
#[cfg(test)]
pub(crate) fn target_of(name: &str, size_in: Option<(f64, f64)>) -> Option<Option<&'static str>> {
    let found = rows_of(name)?;
    let first = found.first()?;
    if found.iter().all(|row| row.target == first.target) {
        return Some(first.target);
    }
    let Some((w, h)) = size_in.filter(|(w, h)| w.is_finite() && h.is_finite()) else { return Some(first.target) };
    let (w, h) = (w * MM_PER_INCH, h * MM_PER_INCH);
    let off = |row: &KeyRow| (row.size_mm.0 - w).abs() + (row.size_mm.1 - h).abs();
    let nearest = found.iter().fold(first, |best, row| if off(row) < off(best) { row } else { best });
    Some(nearest.target)
}

/// The size of a drawing's master, in inches: its first shape's `Width` and `Height`.
fn size_of(master: &Master) -> Option<(f64, f64)> {
    let shape = master.shapes.get(0)?;
    let number = |name: &str| shape.sheet.cell(name).and_then(|c| c.value.as_ref()).and_then(|v| v.number());
    Some((number("Width")?, number("Height")?))
}

/// The generic master a drawing's master links to by its import key: its universal name, else its local one, is a key, and its size is
/// the size a row of that key records, within [`SIZE_SLACK_MM`] (the nearest row where two match); `None` for a name that is no key, a master of another
/// size or of no size, and a key that maps to none. The caller has found no built-in master by the master's identity first.
pub(crate) fn master_of(master: &Master) -> Option<&'static MasterSpec> {
    let name = master.name_u.as_deref().or(master.name.as_deref())?;
    let (w, h) = size_of(master)?;
    let (w, h) = (w * MM_PER_INCH, h * MM_PER_INCH);
    let off = |row: &KeyRow| (row.size_mm.0 - w).abs().max((row.size_mm.1 - h).abs());
    let found = rows_of(name)?.iter().filter(|row| off(row) <= SIZE_SLACK_MM);
    let nearest = found.fold(None::<&KeyRow>, |best, row| match best {
        Some(b) if off(b) <= off(row) => Some(b),
        _ => Some(row),
    })?;
    find_any(nearest.target?)
}
