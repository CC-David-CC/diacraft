//! The pre-built stencil files (of the stencils-on-demand design): one `.diacraft-stencil` file for each built-in stencil outside the basic set, made
//! from today's tables. The generator (`apps/diacraft-stencil-gen`) names and writes them; this module makes their bytes. It is behind the feature
//! `stencil-tables`, which no shipped program turns on.
//!
//! **What a file holds.** One blank page, and a master part for each master the stencil lists, its hidden ones too, for a US and for a metric page: the master
//! `build_master_in` makes, after the masters it brings (a connector's line end), as a drop adds them. A master whose US and metric builds are the same has one
//! part. One whose builds
//! differ has two: every master with a US and a metric size, and some with one `BaseID` whose cells show the page's units. Nothing else tells two
//! parts apart than [`StencilFile::parts`], which says which part a master and units read, so that no reader chooses by name.
//!
//! **The same bytes every time.** A file holds no date and nothing reads the clock. The native writer keeps one order of parts, one level of compression and the
//! date of 1980 in every entry. The masters are made in the catalogue's order, a master's `ID` is its place in that order, and its `UniqueID` is made from what it
//! holds. Text a master measures is set in the faces built into the program, never the machine's.
//!
//! **The six bundled files** (the crops and the electrical clipart) are stencil files already and are given byte for byte ([`BUNDLED_SOURCES`], the files of
//! `assets/stencils/`, which the generator in `crates/engine/tests/it/garden_art.rs` makes). A shipped program holds no copy: it reads them from its stencil folder, like every other.
//!
//! **The tables alone.** A file is made from the tables, never from the stencil index (`catalogue::with_tables`), which is written from what this module says of a file's parts.

#[cfg(test)]
mod tests;

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

use diacraft_doc::Document;
use diacraft_native::{Kind, Limits, State, WriteOptions};

use super::index::FileMaster;
use super::opened::{IconState, Listing, MasterEntry, ModelCost, OpenedStencil};
use super::tree::{self, Folder};
use super::{MAX_BRING_DEPTH, MasterSpec, Units, bring, build_master_in, catalogue, find_any};

pub use super::store::BASIC_SET;

/// One of the six files made elsewhere: what the index and the generator need of it.
pub(crate) struct BundledSource {
    pub id: &'static str,
    /// The title the Shapes window shows: no other stencil's.
    pub title: &'static str,
    /// The folder of More Shapes it stands in.
    pub folder: &'static Folder,
    /// The whole file.
    pub bytes: &'static [u8],
}

macro_rules! bundled_source {
    ($id:literal, $title:literal, $folder:expr) => {
        BundledSource {
            id: $id,
            title: $title,
            folder: $folder,
            bytes: include_bytes!(concat!("../../../../assets/stencils/", $id, ".diacraft-stencil")),
        }
    };
}

/// The six bundled stencils, in the order a listing offers them: the 250 crops of Open Crop Icons in five stencils (owner, 2026-12-03; the three left out of the 253 are
/// in none, and there is no `openfarm-crops`) and the electrical clipart.
pub(crate) static BUNDLED_SOURCES: [BundledSource; 6] = [
    bundled_source!("crops-flowers", "Flowers", &tree::MAPS),
    bundled_source!("crops-field-fibre", "Field and Fibre Crops", &tree::MAPS),
    bundled_source!("crops-kitchen-garden", "Kitchen Garden", &tree::MAPS),
    bundled_source!("crops-vegetables", "Vegetables", &tree::MAPS),
    bundled_source!("crops-fruit", "Fruit", &tree::MAPS),
    bundled_source!("residential-electrical-clipart", "Residential Electrical Clipart", &tree::ELECTRICAL),
];

/// How many masters the file of `source` holds, which the index says for a listing to give before the file is read.
pub(crate) fn bundled_master_count(source: &BundledSource) -> Result<u32, String> {
    let file = diacraft_native::LazyPackage::open(source.bytes.to_vec(), &Limits::default()).map_err(|e| format!("{}: {e}", source.id))?;
    u32::try_from(file.master_count()).map_err(|_| format!("{}: too many masters", source.id))
}

/// The masters of the file of `source`, as opening it lists them (the same listing, of the same reader): what the index holds of a bundled stencil, so that a search finds them
/// and a tile is placed before the file is read.
pub(crate) fn bundled_entries(source: &BundledSource) -> Result<Vec<FileMaster>, String> {
    let mut listing = Listing::default();
    let (file, _) = crate::nativefile::read_stencil(Cow::Borrowed(source.bytes), &Limits::default(), &mut |skeleton, position, master| {
        listing.take_alone(skeleton, position, master);
    })
    .map_err(|e| format!("{}: {e}", source.id))?;
    let size = u64::try_from(source.bytes.len()).unwrap_or(u64::MAX);
    let opened = OpenedStencil::lazy(source.id.to_owned(), source.title.to_owned(), None, size, ModelCost::default(), file, listing);
    opened.entries().iter().map(|entry| file_master(&opened, entry)).collect()
}

fn file_master(stencil: &OpenedStencil, entry: &MasterEntry) -> Result<FileMaster, String> {
    let too_many = |what: &str| format!("{}: `{}` has too many {what}", stencil.id(), entry.name);
    let icon = match entry.icon {
        IconState::None => None,
        IconState::Listed(info) => Some((info.format.word().to_owned(), u32::try_from(info.bytes).map_err(|_| too_many("bytes in its picture"))?)),
        // A picture DiaCraft ships that it cannot show is a fault of the file, and is not written into the index as no picture.
        IconState::Refused(problem) => return Err(format!("{}: the picture of `{}` is {}", stencil.id(), entry.name, problem.words())),
    };
    Ok(FileMaster {
        number: entry.id,
        name: entry.name.clone(),
        size: (entry.width, entry.height),
        points: u32::try_from(entry.connection_points).map_err(|_| too_many("connection points"))?,
        one_d: entry.one_d,
        hidden: entry.hidden,
        part: entry.part,
        icon,
        words: stencil.keywords(entry).into_iter().map(str::to_owned).collect(),
    })
}

/// One master part of a stencil file: the master `master` as a page of `units` gets it, in the part whose master has the `ID` `number`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Part {
    pub master: &'static str,
    pub units: Units,
    pub number: u32,
}

/// A pre-built stencil file.
#[derive(Debug)]
pub struct StencilFile {
    pub id: &'static str,
    pub bytes: Vec<u8>,
    /// Which part each master and units read, in the order the parts were made; empty for a bundled file, which is as it was.
    pub parts: Vec<Part>,
}

/// The ids of the stencils that are files: every shipped built-in stencil outside the basic set, in the catalogue's order, and the bundled ones after them.
pub fn ids() -> Vec<&'static str> {
    catalogue::with_tables(|| {
        super::stencils().iter().map(|s| s.id).filter(|id| !BASIC_SET.contains(id)).chain(BUNDLED_SOURCES.iter().map(|source| source.id)).collect()
    })
}

/// The file of the stencil `id`, which is one of [`ids`] exactly; any other text is refused.
pub fn build(id: &str) -> Result<StencilFile, String> {
    catalogue::with_tables(|| build_from_tables(id))
}

fn build_from_tables(id: &str) -> Result<StencilFile, String> {
    if let Some(source) = BUNDLED_SOURCES.iter().find(|source| source.id == id) {
        return Ok(StencilFile { id: source.id, bytes: source.bytes.to_vec(), parts: Vec::new() });
    }
    let stencil = super::stencils().iter().find(|s| s.id == id && !BASIC_SET.contains(&s.id)).ok_or_else(|| {
        format!("no stencil file is made for `{}`: it is the id of no built-in stencil outside the basic set", crate::error::shown(id))
    })?;
    let mut made = Made { doc: Document::new_blank(), parts: Vec::new(), numbers: HashMap::new(), done: HashSet::new() };
    for spec in stencil.listed() {
        for units in [Units::Us, Units::Metric] {
            made.add(spec, units, MAX_BRING_DEPTH)?;
        }
    }
    let options = WriteOptions { kind: Kind::Stencil, written_by: crate::nativefile::save::written_by(), preview: None, limits: Limits::default() };
    let written = diacraft_native::write(&made.doc, &State::default(), None, &options)
        .map_err(|e| format!("the stencil `{}` could not be written: {e}", stencil.id))?;
    Ok(StencilFile { id: stencil.id, bytes: written.bytes, parts: made.parts })
}

/// The document of a file being made.
struct Made {
    doc: Document,
    parts: Vec<Part>,
    /// The `ID` of each build the document holds, by its `BaseID` and the `UniqueID` it was built with, which is made from what the master holds: two builds that
    /// are the same have the same two.
    numbers: HashMap<(String, String), u32>,
    /// The masters and units that have their part, so that a master brought twice is made once.
    done: HashSet<(&'static str, bool)>,
}

impl Made {
    /// Adds the part the master `spec` reads on a page of `units`, after those of the masters it brings, at most `depth` deep (as [`super::ensure_master`] does).
    fn add(&mut self, spec: &'static MasterSpec, units: Units, depth: usize) -> Result<(), String> {
        if !self.done.insert((spec.id, units == Units::Metric)) {
            return Ok(());
        }
        if depth > 0 {
            for id in spec.more.brings {
                if let Some(brought) = find_any(id).filter(|m| !std::ptr::eq(*m, spec)) {
                    self.add(brought, units, depth - 1)?;
                }
            }
        }
        let next = u32::try_from(self.doc.masters.len())
            .ok()
            .and_then(|n| n.checked_add(1))
            .ok_or_else(|| format!("{}: the file holds too many masters", spec.id))?;
        let mut master = build_master_in(spec, next, units);
        let key = (spec.guid_for(units), master.unique_id.as_deref().unwrap_or_default().to_owned());
        let number = match self.numbers.get(&key) {
            Some(number) => *number,
            None => {
                // A `UniqueID` that another master of the file has in its first three groups is made again, as a drop does (`bring::unique_id_for`).
                master.unique_id = bring::unique_id_for(&self.doc, master.unique_id.as_deref());
                self.doc.add_master(master).map_err(|e| format!("{}: {e}", spec.id))?;
                self.numbers.insert(key, next);
                next
            }
        };
        self.parts.push(Part { master: spec.id, units, number });
        Ok(())
    }
}
