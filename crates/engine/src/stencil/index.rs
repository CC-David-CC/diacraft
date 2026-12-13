//! The stencil index in the program (of the stencils-on-demand design): what it knows of every built-in stencil without reading a stencil's file.
//!
//! **Where it comes from.** The generator (`apps/diacraft-stencil-gen`, through `cargo xtask stencils`) writes the committed files `crates/engine/stencil-index/` from the tables
//! (`write.rs`, behind `stencil-tables`). `build.rs` checks them and deflates them into one pack, which this module reads once. `cargo xtask stencils --check` holds the committed files to
//! what the generator writes.
//!
//! **What answers from it** (`catalogue.rs`): the lookups of a master by its id, its name or an alias, in the catalogue and in one stencil's listing; every master in order; a stencil by its
//! id or a former title; the stencil and master of a `BaseID`; and the search words. While the tables are still in the program each record is resolved to the master the tables define, so a
//! lookup returns what it returned. Nothing falls back to the tables for a key the index does not hold.
//!
//! **A pack that is missing or cannot be read** is built only with `stencil-tables` (`build.rs` refuses to build any other program with one), so that the generator can be built to write the
//! index again after a merge conflict: the catalogue then reads its tables. The test `the_shipped_catalogue_reads_the_index` fails for such a build.

mod format;
#[cfg(test)]
mod tests;
#[cfg(feature = "stencil-tables")]
pub mod write;

use std::collections::HashMap;
use std::io::Read as _;
use std::sync::LazyLock;

use super::meta::guid_text;
use super::{MasterSpec, StencilSpec, line_ends};

pub(super) use format::{Alias, Coordinate, Does, Field, FileMaster, Local, Master, Opens, Says, Size, Stencil, Top, Written};

/// The index files, checked and deflated by `build.rs`.
static PACK: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/stencil-index.bin"));
/// The most bytes the pack is read to: the files are about 1.5 MB.
const MAX_INFLATED_BYTES: u64 = 32 * 1024 * 1024;

/// The records of the index, read once; `None` for a pack that holds none.
pub(super) fn records() -> Option<&'static [Stencil]> {
    static RECORDS: LazyLock<Option<Vec<Stencil>>> = LazyLock::new(|| decode(PACK));
    RECORDS.as_deref()
}

fn decode(pack: &[u8]) -> Option<Vec<Stencil>> {
    let mut text = String::new();
    flate2::read::DeflateDecoder::new(pack).take(MAX_INFLATED_BYTES).read_to_string(&mut text).ok()?;
    format::unpack(&text).ok().filter(|found| !found.is_empty())
}

/// Every identity a drawing may hold the master of this record by, as [`MasterSpec::identities`] gives them.
pub(super) fn identities(master: &Master) -> Vec<String> {
    let of = |units| guid_text(master.series, units, master.ordinal);
    if master.variants.is_some() { vec![of(1), of(2)] } else { vec![of(0)] }
}

/// An alias of the index with the master it means.
pub(super) struct Named {
    pub alias: &'static Alias,
    pub master: &'static MasterSpec,
}

/// A master of the index: the id of its stencil, its record and the master the tables define.
pub(super) type Row = (&'static str, &'static Master, &'static MasterSpec);

/// What the shipped catalogue reads of the index, each record with the master the tables define for it. A record that no table defines is left out.
pub(super) struct Indexed {
    /// The records of the stencils the catalogue lists, in order (not the bundled ones).
    pub stencils: Vec<&'static Stencil>,
    /// Every master of every stencil, in order.
    pub rows: Vec<Row>,
    /// The masters of [`Indexed::rows`].
    pub masters: Vec<&'static MasterSpec>,
    /// What each stencil lists, by its id.
    pub listed: HashMap<&'static str, Vec<&'static MasterSpec>>,
    /// The stencil of the tables, by id.
    pub tables: HashMap<&'static str, &'static StencilSpec>,
    /// The aliases, in the index's order.
    pub aliases: Vec<Named>,
    /// The search words of a master by its id.
    pub words: HashMap<&'static str, &'static str>,
}

impl Indexed {
    /// The records `records` resolved against the stencils `stencils` and the hidden line ends: one walk of each.
    pub(super) fn new(records: &'static [Stencil], stencils: &'static [StencilSpec]) -> Indexed {
        let mut specs: HashMap<&'static str, &'static MasterSpec> = HashMap::new();
        for master in stencils.iter().flat_map(|s| s.masters()).chain(line_ends::MASTERS.iter()) {
            specs.entry(master.id).or_insert(master);
        }
        let tables: HashMap<&'static str, &'static StencilSpec> = stencils.iter().map(|s| (s.id, s)).collect();
        let held: Vec<&'static Stencil> = records.iter().filter(|r| !r.bundled && tables.contains_key(r.id.as_str())).collect();
        let (mut rows, mut aliases, mut words) = (Vec::new(), Vec::new(), HashMap::new());
        let mut listed = HashMap::new();
        for record in &held {
            let stencil: &'static str = &record.id;
            for master in &record.masters {
                let Some(spec) = specs.get(master.id.as_str()).copied() else { continue };
                rows.push((stencil, master, spec));
                words.entry(spec.id).or_insert(master.words.as_str());
                aliases.extend(master.aliases.iter().map(|alias| Named { alias, master: spec }));
            }
            let ids: Vec<&str> = if record.members.is_empty() {
                record.masters.iter().map(|m| m.id.as_str()).collect()
            } else {
                record.members.iter().map(|m| m.id.as_str()).collect()
            };
            listed.insert(stencil, ids.into_iter().filter_map(|id| specs.get(id).copied()).collect());
        }
        let masters = rows.iter().map(|(_, _, spec)| *spec).collect();
        Indexed { stencils: held, rows, masters, listed, tables, aliases, words }
    }
}
