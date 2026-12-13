//! Stencils opened from files: what a session keeps of one, and what it answers about it.
//!
//! An opened stencil is a list of its masters worked out once, when it is opened (each master's name, its size, whether it is one-dimensional,
//! how many places a connector can join, and its icon, looked at and not decoded: `icon.rs`), and what its masters are had from, never changed:
//!
//! * for a `.vssx` or `.vssm`, the document the file reads as (`diacraft_vsdx::read`), kept whole behind an `Arc`;
//! * for a `.diacraft-stencil` (a person's file, and the stencils the program holds as files), **the file's own bytes, compressed**
//!   ([`diacraft_native::LazyPackage`]): its document part, and a master's part inflated and parsed when a drop, a tile or its icon asks
//!   for it, the last used kept. The open reads each master once, one at a time, for the listing and the words a search and a lookup need, and
//!   keeps those and no model of it.
//!
//! Nothing is drawn from a stencil and nothing in it runs: a stencil that allows macros is read like the rest, and its project is not a part the
//! reader takes.
//!
//! **Costs.** The work of opening is the reader's, which is bounded by its limits, and then one pass over the masters, each with a handful
//! of cell reads and a pass over its own icon text if that is short enough to be an icon. A listing holds at most [`MAX_LISTED_MASTERS`]
//! masters of a stencil; the masters past it are still there to drop, by their `ID` or their name.

use std::borrow::Cow;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use diacraft_doc::{CellAddr, Document, Master, Owner, Resolver, ShapeRef, SharedVec, SheetRef};
use diacraft_native::LazyPackage;
use serde_json::{Value, json};

use super::bring::{Identity, guid_key};
use super::bundled_rows::{self, Bundled};
use super::icon::{self, IconInfo, IconProblem};
use super::search;
use crate::draw::worked::Worked;
use crate::file::FileStamp;
use crate::memory::Hold;
use crate::text::shown;

/// The most stencils open at once: each holds its file's whole model, or its file's bytes.
pub const MAX_OPEN_STENCILS: usize = 16;

/// How many stencil models this process has read and parsed (a stencil file, or the bytes of a bundled one): counted where a read begins, whether or not it ends in a stencil.
static MODELS_PARSED: AtomicU64 = AtomicU64::new(0);

/// How many times this process has read and parsed a stencil's bytes into a model (`stencil.open` of a file, or of a bundled stencil that no session holds): the work that a stencil
/// opened once must not repeat for a preview. A count of work, for a test and for a measure; a stencil a session takes from another is not one.
pub fn models_parsed() -> u64 {
    MODELS_PARSED.load(Ordering::Relaxed)
}

/// Notes that a stencil's bytes are about to be read and parsed.
pub(crate) fn note_model_parse() {
    MODELS_PARSED.fetch_add(1, Ordering::Relaxed);
}

/// What the opened stencils together may hold of what the reader limits for one file (`diacraft_vsdx::Limits`): its 512 MiB of XML parsed, 12
/// million items kept and 512 MiB of pictures (20 million and 1 GiB before; 12 million items are some 2.4 GB of model and trees at their dearest). **A file's size says nothing of its model**: a file of a few hundred kilobytes may inflate to its
/// 512 MiB of XML, so sixteen of them would hold sixteen times the largest model `file.open` takes. Each stencil is charged what the reader
/// reports it took (`Stats::xml_bytes`, `items`, `media_bytes`), and the sum of all of them stays within one file's limits.
pub const MAX_OPEN_XML_BYTES: u64 = diacraft_vsdx::MAX_XML_BYTES;
/// See [`MAX_OPEN_XML_BYTES`]: the items the reader keeps.
pub const MAX_OPEN_ITEMS: u64 = diacraft_vsdx::MAX_ITEMS as u64;
/// See [`MAX_OPEN_XML_BYTES`]: the bytes of pictures the reader holds.
pub const MAX_OPEN_MEDIA_BYTES: u64 = diacraft_vsdx::MAX_MEDIA_BYTES;

/// What a stencil's model took of the reader's limits: the figures of its report.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ModelCost {
    pub xml_bytes: u64,
    pub items: u64,
    pub media_bytes: u64,
    /// The bytes of memory the model took, as the reader charged them (`Stats::memory_bytes`): what a read of another file leaves room for while the stencil is open. **The
    /// sums above are caps of what the stencils may hold of one file's limits; this is what they hold of the memory** (the items were summed, and a model is
    /// not its items).
    pub memory_bytes: u64,
}

impl ModelCost {
    /// The cost the reader reports for a file it read.
    pub fn of(stats: &diacraft_vsdx::Stats) -> ModelCost {
        ModelCost {
            xml_bytes: stats.xml_bytes,
            items: u64::try_from(stats.items).unwrap_or(u64::MAX),
            media_bytes: stats.media_bytes,
            memory_bytes: stats.memory_bytes,
        }
    }
}

/// The most masters of one stencil a listing holds. The answer of a stencil of 65,536 masters would be several megabytes of text that no
/// window shows; `masters_total` says how many there are.
pub const MAX_LISTED_MASTERS: usize = 2_048;

/// The shapes of one master whose size a listing reads, and the most shapes it reads over a whole stencil.
const SIZED_PER_MASTER: usize = 8;
const MAX_SIZED_SHAPES: usize = 10_000;

/// The most characters of a master's or a stencil's name an answer holds.
const NAME_CHARS: usize = 128;

/// The farthest a size an answer gives may be from 0, in inches: the editing commands' own bound (`draw::MAX_COORD`).
const MAX_SIZE: f64 = 1.0e6;

/// The longest name a lookup looks at, in bytes: a stencil of thousands of masters with names of megabytes costs a search for a master nothing.
const MAX_KEY_NAME: usize = 1_024;

/// The most characters of a master's prompt that are kept: what the window takes of one.
const PROMPT_CHARS: usize = 512;

/// How many of a master's shapes are looked at for its help entry.
const HELP_SHAPES: usize = 64;

/// What a master's icon is, as far as a listing can tell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconState {
    /// The master has none.
    None,
    /// It has one, and it is within the caps.
    Listed(IconInfo),
    /// It has text that is not an icon we list.
    Refused(IconProblem),
}

/// One master of an opened stencil, as a listing has it.
#[derive(Clone, Debug)]
pub struct MasterEntry {
    /// Where the master is in the stencil's model (`Document::masters`).
    pub position: usize,
    /// The master's `ID`. The first master with an `ID` is the one that has an entry; a hostile file's second one cannot be told from it.
    pub id: u32,
    pub name: String,
    /// The shape's size in inches: for a master of one shape, its `Width` and `Height`; of several, the box that holds them.
    pub width: f64,
    pub height: f64,
    pub connection_points: usize,
    pub one_d: bool,
    pub hidden: bool,
    /// How many shapes the master holds at its top level (a drop takes one).
    pub top_shapes: usize,
    pub icon: IconState,
    /// Whether the master's shape is a part of a structure: typed `Container` or `List` by its `User.msvStructureType`. The AutoConnect strip does
    /// not offer it, and AutoConnect does not join it.
    pub part: bool,
}

impl MasterEntry {
    pub(super) fn to_json(&self) -> Value {
        let mut v = json!({
            "id": self.id.to_string(),
            "name": self.name,
            "width": self.width,
            "height": self.height,
            "connection_points": self.connection_points,
            "one_d": self.one_d,
            "hidden": self.hidden,
            "icon": match self.icon {
                IconState::Listed(info) => json!({ "format": info.format.word(), "bytes": info.bytes }),
                IconState::None | IconState::Refused(_) => Value::Null,
            },
        });
        if let (IconState::Refused(problem), Some(map)) = (self.icon, v.as_object_mut()) {
            map.insert("icon_refused".to_owned(), json!(problem.words()));
        }
        if let (true, Some(map)) = (self.part, v.as_object_mut()) {
            map.insert("part".to_owned(), json!(true));
            if !self.one_d {
                map.insert("autoconnect".to_owned(), json!(false));
            }
        }
        v
    }
}

/// A stencil file that is open in a session.
#[derive(Debug)]
pub struct OpenedStencil {
    id: String,
    /// What the window and the listings call it: the title the file gives itself ([`OpenedStencil::titled`]), else the file's name.
    name: String,
    /// The file's name without its type: what the drawing's Quick Shapes are kept by (`quick.rs`), whatever the stencil is titled.
    file_name: String,
    /// Where the file is, with links resolved when it was opened: opening it again is answered with this stencil.
    canonical: Option<PathBuf>,
    /// The row of [`bundled_rows::rows`] the stencil is, for a bundled one; `None` for a file a person opened.
    bundled: Option<&'static Bundled>,
    /// The size of the file it was read from.
    file_bytes: u64,
    /// How the file looked when it was read (its size and modified time): a session that is to take this stencil asks whether the file still looks so. `None` for a
    /// bundled stencil.
    stamp: Option<FileStamp>,
    /// What its model took of the reader's limits, charged against [`MAX_OPEN_XML_BYTES`] and the others.
    cost: ModelCost,
    /// The memory it takes ([`OpenedStencil::memory_bytes`]), held in the process's ledger for as long as the stencil is open in any session: a read of another file, in whatever session,
    /// leaves room for it.
    hold: Hold,
    model: Model,
    entries: Vec<MasterEntry>,
    by_id: HashMap<u32, usize>,
    /// Masters whose `ID` an earlier master has: not addressable, and not listed.
    ignored: usize,
    /// How many masters of the model have each `UniqueID`, and each `BaseID` (as [`guid_key`] makes them), for the master matching.
    unique_counts: HashMap<String, u32>,
    base_counts: HashMap<String, u32>,
}

/// What an opened stencil's masters are had from.
#[derive(Debug)]
enum Model {
    /// The document a `.vssx` or `.vssm` reads as, whole.
    Whole(Arc<Document>),
    /// A `.diacraft-stencil` file kept as its bytes, and what is kept of each master beside its entry, in the entries' order.
    Lazy { file: Box<LazyPackage>, facts: Vec<Facts> },
}

/// What is kept of a master whose part is read only when it is asked for: what a lookup, a search, the matching of masters and the window say of it.
#[derive(Debug, Default)]
struct Facts {
    name: Option<Box<str>>,
    name_u: Option<Box<str>>,
    unique_id: Option<Box<str>>,
    base_id: Option<Box<str>>,
    /// The words of a search ([`search::keyword_texts`]), each cut where a search stops reading it.
    keywords: Vec<Box<str>>,
    prompt: Option<Box<str>>,
}

/// A listing made a master at a time: the entries, which master each `ID` is, how many of the file's masters have each identity, and what is left of
/// what a listing reads over the whole stencil.
pub struct Listing {
    entries: Vec<MasterEntry>,
    by_id: HashMap<u32, usize>,
    ignored: usize,
    unique_counts: HashMap<String, u32>,
    base_counts: HashMap<String, u32>,
    /// What is left of the icon text a listing reads (`icon::MAX_ICON_SCAN`).
    icon_text_left: usize,
    sized_left: usize,
    /// What is kept of each entry of a stencil that keeps no model of its masters.
    facts: Vec<Facts>,
    /// The bytes of names and search words a search would read of the entries so far, and the bytes the facts hold.
    searched: usize,
    facts_bytes: u64,
}

impl Default for Listing {
    fn default() -> Listing {
        Listing {
            entries: Vec::new(),
            by_id: HashMap::new(),
            ignored: 0,
            unique_counts: HashMap::new(),
            base_counts: HashMap::new(),
            icon_text_left: icon::MAX_ICON_SCAN,
            sized_left: MAX_SIZED_SHAPES,
            facts: Vec::new(),
            searched: 0,
            facts_bytes: 0,
        }
    }
}

impl Listing {
    /// Takes the master at `position` of its file, read against `res` and `worked`: counted, and listed unless an earlier master has its `ID`.
    /// → whether it is listed.
    fn take(&mut self, res: &Resolver<'_>, worked: &Worked<'_>, position: usize, master: &Master) -> bool {
        if let Some(u) = master.unique_id.as_deref() {
            *self.unique_counts.entry(guid_key(u)).or_insert(0) += 1;
        }
        if let Some(b) = master.raw.get("BaseID") {
            *self.base_counts.entry(guid_key(b)).or_insert(0) += 1;
        }
        if self.by_id.contains_key(&master.id) {
            self.ignored += 1;
            return false;
        }
        self.by_id.insert(master.id, self.entries.len());
        self.entries.push(entry_of(res, worked, position, master, &mut self.icon_text_left, &mut self.sized_left));
        true
    }

    /// [`Listing::take`] for a master that is read alone, against the document part of its file, and what is kept of it besides its entry: the model
    /// is the caller's to let go.
    pub(crate) fn take_alone(&mut self, skeleton: &Document, position: usize, master: &Arc<Master>) {
        let one = alone(skeleton, master);
        let res = Resolver::new(&one);
        let worked = Worked::new(&one);
        if !self.take(&res, &worked, position, master) {
            return;
        }
        let Some(entry) = self.entries.last() else { return };
        let short = |text: Option<&str>| text.filter(|t| t.len() <= MAX_KEY_NAME).map(Box::<str>::from);
        // A search reads a master that is shown, in the order of the entries, and stops for good once it has read `MAX_SEARCHED_BYTES`: the words
        // of the masters past that are never read.
        let keywords: Vec<Box<str>> = if entry.hidden || self.searched > search::MAX_SEARCHED_BYTES {
            Vec::new()
        } else {
            let texts = search::keyword_texts(master);
            self.searched = self.searched.saturating_add(entry.name.len());
            self.searched = texts.iter().fold(self.searched, |sum, t| sum.saturating_add(t.len().min(search::MAX_KEYWORD_BYTES)));
            // Four bytes past the most a search reads, so that it still knows the words were longer.
            texts.iter().map(|t| search::cut(t, search::MAX_KEYWORD_BYTES + 4).into()).collect()
        };
        let facts = Facts {
            name: short(master.name.as_deref()),
            name_u: short(master.name_u.as_deref()),
            unique_id: short(master.unique_id.as_deref()),
            base_id: short(master.raw.get("BaseID")),
            keywords,
            prompt: (self.facts.len() < MAX_LISTED_MASTERS)
                .then(|| master.raw.get("Prompt"))
                .flatten()
                .map(|p| p.chars().take(PROMPT_CHARS).collect::<String>().into_boxed_str()),
        };
        let texts = [&facts.name, &facts.name_u, &facts.unique_id, &facts.base_id, &facts.prompt];
        let held = texts.iter().filter_map(|t| t.as_deref()).map(str::len).chain(facts.keywords.iter().map(|k| k.len()));
        let own = std::mem::size_of::<Facts>() + std::mem::size_of::<MasterEntry>() + entry.name.len();
        self.facts_bytes = self.facts_bytes.saturating_add(u64::try_from(held.fold(own, usize::saturating_add)).unwrap_or(u64::MAX));
        self.facts.push(facts);
    }

    /// What the listing holds of the masters, in bytes.
    pub(crate) fn bytes(&self) -> u64 {
        self.facts_bytes
    }
}

/// The document that holds `master` and nothing else of the file but its document part.
fn alone(skeleton: &Document, master: &Arc<Master>) -> Document {
    let mut one = skeleton.clone();
    one.masters = SharedVec::from_vec(vec![Arc::clone(master)]);
    one
}

impl OpenedStencil {
    /// The stencil the document `doc` is. The entries of its masters are worked out here, once.
    pub fn new(id: String, name: String, canonical: Option<PathBuf>, file_bytes: u64, cost: ModelCost, doc: Document) -> OpenedStencil {
        let mut listing = Listing::default();
        {
            let res = Resolver::new(&doc);
            // A master's size and kind are read as the picture reads them: a cell that holds a formula and no saved value is what the formula works out to.
            let worked = Worked::new(&doc);
            for (position, master) in doc.masters.iter().enumerate() {
                listing.take(&res, &worked, position, master);
            }
        }
        OpenedStencil::made(id, name, canonical, file_bytes, cost, Model::Whole(Arc::new(doc)), listing)
    }

    /// The stencil that is the lazy package `file`, whose masters a checked open handed to `listing`. `cost.memory_bytes` is what it
    /// holds beside the masters it keeps parsed.
    pub(crate) fn lazy(
        id: String,
        name: String,
        canonical: Option<PathBuf>,
        file_bytes: u64,
        cost: ModelCost,
        file: LazyPackage,
        mut listing: Listing,
    ) -> OpenedStencil {
        let facts = std::mem::take(&mut listing.facts);
        OpenedStencil::made(id, name, canonical, file_bytes, cost, Model::Lazy { file: Box::new(file), facts }, listing)
    }

    fn made(id: String, name: String, canonical: Option<PathBuf>, file_bytes: u64, cost: ModelCost, model: Model, listing: Listing) -> OpenedStencil {
        OpenedStencil {
            id,
            file_name: name.clone(),
            name,
            canonical,
            bundled: None,
            file_bytes,
            stamp: None,
            cost,
            hold: Hold::new(cost.memory_bytes),
            model,
            entries: listing.entries,
            by_id: listing.by_id,
            ignored: listing.ignored,
            unique_counts: listing.unique_counts,
            base_counts: listing.base_counts,
        }
    }

    /// The memory the stencil takes: what it took when it was opened (`ModelCost::memory_bytes`) and, for one that keeps the file's bytes, the
    /// masters it keeps parsed.
    pub fn memory_bytes(&self) -> u64 {
        match &self.model {
            Model::Whole(_) => self.cost.memory_bytes,
            Model::Lazy { file, .. } => self.cost.memory_bytes.saturating_add(file.cached().bytes),
        }
    }

    /// How many master parts this stencil has inflated, the ones its open read for the listing counted; none for one that keeps the whole model.
    pub fn masters_inflated(&self) -> u64 {
        match &self.model {
            Model::Whole(_) => 0,
            Model::Lazy { file, .. } => file.masters_inflated(),
        }
    }

    /// The master of `entry`: of a stencil that keeps the file's bytes, its part is read now unless it is one of the last used.
    ///
    /// # Errors
    /// In words: the part could not be read.
    pub fn master(&self, entry: &MasterEntry) -> Result<Arc<Master>, String> {
        let missing = || "the stencil file holds no such master".to_owned();
        match &self.model {
            Model::Whole(doc) => doc.masters.get(entry.position).cloned().ok_or_else(missing),
            Model::Lazy { file, .. } => {
                // A master too large to be kept is read each time it is asked for, and only where there is room for it now.
                let large = file.master_bytes(entry.position);
                let room = (large > diacraft_native::CACHED_BYTES).then(crate::memory::reserve_read_brief);
                if room.as_ref().is_some_and(|room| large > room.bytes()) {
                    return Err("there is not enough memory for it. Close a stencil or a drawing and try again".to_owned());
                }
                let read = file.master(entry.position);
                self.hold.set(self.memory_bytes());
                read.map_err(|e| format!("the master could not be read from the stencil file: {e}"))
            }
        }
    }

    /// A document that holds the master of `entry` and what a drawing takes of the stencil beside it (its styles, colours and fonts), and where the
    /// master is in it: what a drop and Change Shape bring in.
    ///
    /// # Errors
    /// As [`OpenedStencil::master`].
    pub fn source(&self, entry: &MasterEntry) -> Result<(Cow<'_, Document>, usize), String> {
        match &self.model {
            Model::Whole(doc) => Ok((Cow::Borrowed(doc.as_ref()), entry.position)),
            Model::Lazy { file, .. } => {
                let master = self.master(entry)?;
                Ok((Cow::Owned(alone(file.skeleton(), &master)), 0))
            }
        }
    }

    /// What is kept of the master of `entry`, where no model of it is.
    fn facts(&self, entry: &MasterEntry) -> Option<&Facts> {
        match &self.model {
            Model::Whole(_) => None,
            Model::Lazy { facts, .. } => self.by_id.get(&entry.id).and_then(|at| facts.get(*at)),
        }
    }

    /// The master of `entry` in the whole model, where there is one.
    fn held(&self, entry: &MasterEntry) -> Option<&Master> {
        match &self.model {
            Model::Whole(doc) => doc.masters.get(entry.position).map(Arc::as_ref),
            Model::Lazy { .. } => None,
        }
    }

    /// The master's `NameU` and `Name`, as the file gives them.
    fn names(&self, entry: &MasterEntry) -> [Option<&str>; 2] {
        match (self.held(entry), self.facts(entry)) {
            (Some(master), _) => [master.name_u.as_deref(), master.name.as_deref()],
            (None, Some(facts)) => [facts.name_u.as_deref(), facts.name.as_deref()],
            (None, None) => [None, None],
        }
    }

    /// The words a search reads of the master, each at least as far as a search reads it.
    pub(crate) fn keywords(&self, entry: &MasterEntry) -> Vec<&str> {
        match (self.held(entry), self.facts(entry)) {
            (Some(master), _) => search::keyword_texts(master),
            (None, Some(facts)) => facts.keywords.iter().map(AsRef::as_ref).collect(),
            (None, None) => Vec::new(),
        }
    }

    /// The help entry the master of `entry` names of its own: the `HelpTopic` of the first of its shapes that states one, cut at `most` characters.
    /// DiaCraft keeps the cell and opens no help file it names: the Help pane only says what it is. Of a stencil that keeps the file's bytes the
    /// master's part is read now.
    ///
    /// # Errors
    /// As [`OpenedStencil::master`].
    pub fn help_topic(&self, entry: &MasterEntry, most: usize) -> Result<Option<String>, String> {
        let master = self.master(entry)?;
        let named = master.shapes.iter().take(HELP_SHAPES).filter(|s| !s.del).find_map(|s| {
            let cell = s.sheet.cell("HelpTopic")?;
            cell.text().or_else(|| cell.value.as_ref().map(|v| v.text())).filter(|t| !t.trim().is_empty())
        });
        Ok(named.map(|text| text.chars().take(most).collect()))
    }

    /// The `Prompt` the file's master states.
    pub fn prompt(&self, entry: &MasterEntry) -> Option<&str> {
        match (self.held(entry), self.facts(entry)) {
            (Some(master), _) => master.raw.get("Prompt"),
            (None, Some(facts)) => facts.prompt.as_deref(),
            (None, None) => None,
        }
    }

    /// The stencil as the program's own `row`: it is named by the row's id, listed with the row's title as built in, and closed as a built-in one is.
    pub(crate) fn into_bundled(mut self, row: &'static Bundled) -> OpenedStencil {
        row.id.clone_into(&mut self.id);
        row.title.clone_into(&mut self.name);
        row.title.clone_into(&mut self.file_name);
        self.bundled = Some(row);
        self
    }

    /// The row of the program's own table the stencil is, if it is one of them.
    pub fn bundled(&self) -> Option<&'static Bundled> {
        self.bundled
    }

    /// `file-1`, or the id of a bundled stencil: what `stencil.close` and `shape.drop` name it by.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The file's name without its type.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The stencil read from a file that looked as `stamp` when it was read.
    pub(crate) fn stamped(mut self, stamp: FileStamp) -> OpenedStencil {
        self.stamp = Some(stamp);
        self
    }

    /// How the file looked when the stencil was read, where it was read from one.
    pub(crate) fn stamp(&self) -> Option<FileStamp> {
        self.stamp
    }

    /// The stencil named by `title` where it states one, with its file's name kept ([`OpenedStencil::file_name`]).
    pub fn titled(mut self, title: Option<String>) -> OpenedStencil {
        if let Some(title) = title {
            self.name = title;
        }
        self
    }

    /// The place on the disk the file was opened from, links followed: `None` for a file the engine keeps in memory (the browser's, whose
    /// name there is new at every opening).
    pub(super) fn place(&self) -> Option<&std::path::Path> {
        if crate::memfs::active() { None } else { self.canonical.as_deref() }
    }

    /// The file's name without its type, which the stencil is called by where it states no title.
    pub fn file_name(&self) -> &str {
        &self.file_name
    }

    pub fn file_bytes(&self) -> u64 {
        self.file_bytes
    }

    /// What its model took of the reader's limits.
    pub(crate) fn cost(&self) -> ModelCost {
        self.cost
    }

    /// The masters that can be dropped, in the file's order.
    pub fn entries(&self) -> &[MasterEntry] {
        &self.entries
    }

    /// How many masters of the file are addressable.
    pub fn master_count(&self) -> usize {
        self.entries.len()
    }

    /// How many masters were left out because an earlier one has their `ID`.
    pub fn ignored(&self) -> usize {
        self.ignored
    }

    /// The master a person or a program means by `key`: its `ID` (a whole number, as text) or its name, in any case, with spaces and
    /// underscores alike; an `ID` wins over a name. The first of several masters with one name is the one.
    pub fn find(&self, key: &str) -> Option<&MasterEntry> {
        if key.len() > 256 {
            return None;
        }
        let key = key.trim();
        if let Ok(id) = key.parse::<u32>()
            && let Some(at) = self.by_id.get(&id)
        {
            return self.entries.get(*at);
        }
        let simple = |text: &str| text.trim().to_lowercase().replace(['_', '-'], " ");
        let wanted = simple(key);
        // A name longer than a key can be is not looked at: a stencil of thousands of masters with names of megabytes costs a search nothing.
        let named = |m: &MasterEntry| {
            let [name_u, name] = self.names(m);
            [Some(m.name.as_str()), name_u, name].into_iter().flatten().any(|n| n.len() <= MAX_KEY_NAME && simple(n) == wanted)
        };
        self.entries.iter().find(|m| named(m))
    }

    /// The master with this `ID`, by one lookup (no name is looked at).
    pub fn entry_by_id(&self, id: u32) -> Option<&MasterEntry> {
        self.by_id.get(&id).and_then(|at| self.entries.get(*at))
    }

    /// What decides whether a master of this stencil may be matched by its `UniqueID` or its `BaseID` (`bring.rs`).
    pub fn identity(&self, entry: &MasterEntry) -> Identity {
        let (unique, base) = match (self.held(entry), self.facts(entry)) {
            (Some(master), _) => (master.unique_id.as_deref(), master.raw.get("BaseID")),
            (None, Some(facts)) => (facts.unique_id.as_deref(), facts.base_id.as_deref()),
            (None, None) => (None, None),
        };
        let (unique, base) = (unique.map(guid_key), base.map(guid_key));
        let one = |counts: &HashMap<String, u32>, key: Option<String>| key.is_some_and(|k| counts.get(&k).copied() == Some(1));
        Identity { unique_is_unique: one(&self.unique_counts, unique), base_is_unique: one(&self.base_counts, base) }
    }

    /// The master that has the icon of `entry`: of a stencil that keeps the file's bytes, its part is read only where the listing took an icon from it.
    fn master_with_icon(&self, entry: &MasterEntry) -> Result<Arc<Master>, IconError> {
        if matches!(self.model, Model::Lazy { .. }) {
            match entry.icon {
                IconState::None => return Err(IconError::None),
                // The listing's own word for it, but for one it did not look at, which is looked at now.
                IconState::Refused(problem) if problem != IconProblem::Skipped => return Err(IconError::Problem(problem)),
                IconState::Refused(_) | IconState::Listed(_) => {}
            }
        }
        self.master(entry).map_err(|_| IconError::None)
    }

    /// The master's icon, decoded.
    pub fn icon_bytes(&self, entry: &MasterEntry) -> Result<(icon::IconFormat, Vec<u8>), IconError> {
        let master = self.master_with_icon(entry)?;
        let text = master.icon.as_deref().ok_or(IconError::None)?;
        icon::decode(text).map_err(IconError::Problem)
    }

    /// The master's icon text without its white space, for an answer.
    pub fn icon_text(&self, entry: &MasterEntry) -> Option<String> {
        let master = self.master_with_icon(entry).ok()?;
        let text = master.icon.as_deref()?;
        // Only text that `inspect` took is passed on, so this is a pass over at most `MAX_ICON_TEXT` characters.
        icon::inspect(text).ok().map(|_| icon::compact(text))
    }

    /// The stencil as `stencil.list` and `stencil.open` answer it.
    pub fn to_json(&self) -> Value {
        let masters: Vec<Value> = self.entries.iter().take(MAX_LISTED_MASTERS).map(MasterEntry::to_json).collect();
        let mut v = match self.bundled {
            Some(row) => bundled_rows::listing_json(row),
            None => json!({ "id": self.id, "name": self.name, "builtin": false }),
        };
        if let Some(map) = v.as_object_mut() {
            map.insert("masters".to_owned(), Value::Array(masters));
            map.insert("masters_total".to_owned(), json!(self.entries.len()));
        }
        if let (true, Some(map)) = (self.ignored > 0, v.as_object_mut()) {
            map.insert("masters_ignored".to_owned(), json!(self.ignored));
        }
        v
    }

    /// Whether the file this stencil came from is `path` (both with links resolved).
    pub(crate) fn is_file(&self, path: &std::path::Path) -> bool {
        self.canonical.as_deref() == Some(path)
    }
}

/// Why an icon is not given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconError {
    /// The master has none.
    None,
    Problem(IconProblem),
}

/// A master's entry: read from the master shape's cells by inheritance (a size may come from a style).
fn entry_of(
    res: &Resolver<'_>,
    worked: &Worked<'_>,
    position: usize,
    master: &Master,
    icon_text_left: &mut usize,
    sized_left: &mut usize,
) -> MasterEntry {
    // The shapes a master holds at its top level that are not deleted (`Del`): the count the resolver gives a master, and what an instance
    // of it is made of. Positions of the first few are kept, for the size.
    let top_shapes = master.shapes.iter().filter(|s| !s.del).count();
    let live: Vec<usize> = master.shapes.iter().enumerate().filter(|(_, s)| !s.del).map(|(at, _)| at).take(SIZED_PER_MASTER).collect();
    // Sizing a master is a few cell reads for each shape it looks at, and the whole stencil's share is bounded: a stencil of two million shapes
    // in masters of sixty-four would otherwise cost twelve million reads on opening. A master past the share is listed with no size.
    let sized = live.len() <= *sized_left;
    if sized {
        *sized_left -= live.len();
    }
    let live = if sized { live } else { Vec::new() };
    let number = |sheet: &SheetRef, name: &str| -> Option<f64> { worked.number_named(sheet, name).filter(|n| n.is_finite()) };
    let is_set = |sheet: &SheetRef, name: &str| {
        res.resolve(sheet, &CellAddr::direct(name)).is_some_and(|f| f.formula.cell.is_some() || f.value.cell.is_some())
    };
    let at = |k: usize| SheetRef::Shape(ShapeRef::top(Owner::Master(master.id), u32::try_from(k).unwrap_or(u32::MAX)));
    let (mut width, mut height, mut one_d, mut part) = (0.0, 0.0, false, false);
    if top_shapes == 1 && !live.is_empty() {
        let first = live.first().copied().unwrap_or(0);
        let sheet = at(first);
        width = number(&sheet, "Width").unwrap_or(0.0);
        height = number(&sheet, "Height").unwrap_or(0.0);
        one_d = ["BeginX", "BeginY", "EndX", "EndY"].iter().all(|name| is_set(&sheet, name));
        let typed = CellAddr::in_row("User", None, diacraft_doc::RowKey::name("msvStructureType"), "Value");
        part = res
            .resolve(&sheet, &typed)
            .and_then(|f| worked.text_of(&sheet, &typed, &f).map(|text| matches!(text.trim(), "Container" | "List")))
            .unwrap_or(false);
    } else if top_shapes > 1 && !live.is_empty() {
        // The box that holds the shapes, from their pins and sizes (turns are not followed: this is for a tile's proportions). Only the first
        // few are looked at, so a master of thousands costs what they do.
        let (mut left, mut bottom, mut right, mut top) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
        for k in live.iter().copied() {
            let sheet = at(k);
            let (w, h) = (number(&sheet, "Width").unwrap_or(0.0), number(&sheet, "Height").unwrap_or(0.0));
            let (px, py) = (number(&sheet, "PinX").unwrap_or(0.0), number(&sheet, "PinY").unwrap_or(0.0));
            let (lx, ly) = (number(&sheet, "LocPinX").unwrap_or(w / 2.0), number(&sheet, "LocPinY").unwrap_or(h / 2.0));
            left = left.min(px - lx);
            bottom = bottom.min(py - ly);
            right = right.max(px - lx + w);
            top = top.max(py - ly + h);
        }
        width = (right - left).max(0.0);
        height = (top - bottom).max(0.0);
    }
    // The places a connector can join: the rows of the `Connection` section of each shape the master holds at its top level (of a master of several,
    // which drops as a group, those of all of them: a connector glues to a member). Counted whether or not the master was sized.
    let connection_points: usize = master
        .shapes
        .iter()
        .filter(|s| !s.del)
        .map(|s| {
            s.sheet
                .sections
                .iter()
                .find(|sec| sec.name.as_str() == "Connection" && !sec.del)
                .map_or(0, |sec| sec.rows.iter().filter(|r| !r.del).count())
        })
        .fold(0_usize, usize::saturating_add);
    let size = |n: f64| if n.is_finite() && n.abs() <= MAX_SIZE { n } else { 0.0 };
    let name = [master.name.as_deref(), master.name_u.as_deref()]
        .into_iter()
        .flatten()
        .map(str::trim)
        .find(|n| !n.is_empty())
        .map_or_else(|| format!("Master {}", master.id), |n| shown(n, NAME_CHARS));
    let icon = match master.icon.as_deref() {
        None => IconState::None,
        // A text past the cap is refused without a pass over it; one within it is charged for the pass.
        Some(text) if text.len() <= icon::MAX_ICON_TEXT && text.len() > *icon_text_left => IconState::Refused(IconProblem::Skipped),
        Some(text) => {
            if text.len() <= icon::MAX_ICON_TEXT {
                *icon_text_left -= text.len();
            }
            match icon::inspect(text) {
                Ok(info) => IconState::Listed(info),
                Err(problem) => IconState::Refused(problem),
            }
        }
    };
    let hidden = matches!(master.raw.get("Hidden"), Some("1" | "true"));
    MasterEntry { position, id: master.id, name, width: size(width), height: size(height), connection_points, one_d, hidden, top_shapes, icon, part }
}

/// The ids of the built-in stencils a new session has open, in the order of the catalogue: the shipped ones that are open by default.
fn all_builtin_ids() -> Vec<&'static str> {
    super::default_open_ids()
}

/// The stencils open in a session: the built-in ones that are (a drawing made from a template opens the ones that kind needs) and the
/// stencil files, in the order they were opened. Cheap to clone: a command that fails puts the list back as it was.
#[derive(Clone, Debug)]
pub struct OpenedStencils {
    items: Vec<Arc<OpenedStencil>>,
    /// The bundled stencils that were read for one of their shapes and are not open ([`OpenedStencils::keep_aside`]): at most one of each of the program's own.
    aside: Vec<Arc<OpenedStencil>>,
    /// The number the next stencil's id has. Ids are not given again in a session.
    next: u32,
    /// The built-in stencils that are open, in the order the Shapes window lists them, **the bundled ones among them** (they are built in, and each of them has a
    /// stencil of its own in `items`). A new session has the built-in stencils open by default, in the order of the catalogue; a template names the ones it opens (`template/`),
    /// `stencil.open {id}` opens one more by hand and `stencil.close {id}` closes one.
    builtins: Vec<&'static str>,
    /// The bundled stencils the drawing names that could not be opened (no room in the memory, a damaged file): **a save keeps them in the drawing's list**, as the person did not close
    /// them. Empty once the built-in stencils are set anew; a stencil that is opened since is none of them.
    unopened: Vec<&'static str>,
    /// The bundled stencils whose files the page has not given yet, or could not get: listed by their titles until they are opened ([`Awaited`]). Empty once the built-in stencils are
    /// set anew, as `unopened` is.
    awaited: Vec<Awaited>,
}

impl Default for OpenedStencils {
    fn default() -> Self {
        OpenedStencils { items: Vec::new(), aside: Vec::new(), next: 0, builtins: all_builtin_ids(), unopened: Vec::new(), awaited: Vec::new() }
    }
}

/// A bundled stencil whose file the browser has not given yet: the drawing names it, or a person asked for it. The window lists it by its title, with "Loading…" or
/// the failure where its shapes will be, until the file is here and it is opened ([`crate::Session::open_arrived_stencils`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Awaited {
    row: &'static str,
    /// The stencils listed before it: it is opened after the last of them that is open then, and first when none is.
    before: Vec<&'static str>,
    /// What the open of the drawing said of it in its warnings, which stops being true once it is open.
    note: Option<String>,
}

impl Awaited {
    /// The stencil's id.
    pub fn id(&self) -> &'static str {
        self.row
    }

    /// The stencils listed before it, in their order.
    pub fn before(&self) -> &[&'static str] {
        &self.before
    }

    /// What the open of the drawing said of it in its warnings.
    pub fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }

    /// What a listing says of it while its file is not here: as a bundled stencil is listed, with no master (the index holds how many there are, and not which).
    pub fn listing(&self) -> Option<Value> {
        let row = bundled_rows::find(self.row)?;
        let mut listing = bundled_rows::listing_json(row);
        if let Some(map) = listing.as_object_mut() {
            map.insert("masters".to_owned(), Value::Array(Vec::new()));
            map.insert("masters_total".to_owned(), json!(row.masters));
        }
        Some(listing)
    }
}

/// Why a stencil could not be added to the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AddError {
    TooMany,
    TooMuch,
}

impl OpenedStencils {
    pub fn new() -> OpenedStencils {
        OpenedStencils::default()
    }

    /// The stencil `id` that is open, or the bundled stencil `id` that was read for one of its shapes: what a command that takes a master of a stencil looks in.
    pub fn get(&self, id: &str) -> Option<&Arc<OpenedStencil>> {
        self.items.iter().chain(&self.aside).find(|s| s.id == id)
    }

    /// The built-in stencils that are open, by id, in the order the Shapes window lists them; a bundled stencil that is open is among them.
    pub fn open_builtins(&self) -> &[&'static str] {
        &self.builtins
    }

    /// The bundled stencils the drawing names that could not be opened and have not been opened since.
    pub(crate) fn unopened(&self) -> &[&'static str] {
        &self.unopened
    }

    /// Notes the stencils a drawing names that could not be opened: see `unopened`. One that is open is none of them.
    pub(crate) fn note_unopened(&mut self, ids: &[&'static str]) {
        self.unopened = ids.iter().copied().filter(|id| !self.builtins.contains(id)).collect();
    }

    /// The bundled stencils that wait for their files, in the order they were noted.
    pub fn awaited(&self) -> &[Awaited] {
        &self.awaited
    }

    /// Waits for the file of the bundled stencil `row`, which is opened after the last of `before` that is open. A stencil that is open, or awaited already, is left as it is.
    pub(crate) fn await_file(&mut self, row: &'static str, before: Vec<&'static str>, note: Option<String>) {
        if self.bundled_open(row).is_some() || self.awaited.iter().any(|a| a.row == row) {
            return;
        }
        self.awaited.push(Awaited { row, before, note });
    }

    /// Waits no more for `id`: it is opened, or could not be. → what was awaited.
    pub(crate) fn forget_awaited(&mut self, id: &str) -> Option<Awaited> {
        let at = self.awaited.iter().position(|a| a.row == id)?;
        Some(self.awaited.remove(at))
    }

    /// The person closed the awaited stencil `id`: the wait ends, and a save no longer names it (**a save takes from the list only what the person closed**). → whether it was awaited.
    pub(crate) fn close_awaited(&mut self, id: &str) -> bool {
        let was = self.forget_awaited(id).is_some();
        if was {
            self.unopened.retain(|kept| *kept != id);
        }
        was
    }

    /// Takes the awaited stencils of `other` (a drawing made in a session of its own, a wizard's, brings them with it).
    pub(crate) fn adopt_awaited(&mut self, other: &OpenedStencils) {
        self.awaited.clone_from(&other.awaited);
    }

    /// Moves the open built-in stencil `id` to just after the last stencil of `before` that is open, or to the front when none is: the place a list that was read before its file came
    /// gave it.
    pub(crate) fn place_builtin(&mut self, id: &str, before: &[&'static str]) {
        let Some(from) = self.builtins.iter().position(|open| *open == id) else { return };
        let id = self.builtins.remove(from);
        let after = before.iter().rev().find_map(|earlier| self.builtins.iter().position(|open| open == earlier));
        let at = after.map_or(0, |found| found.saturating_add(1)).min(self.builtins.len());
        self.builtins.insert(at, id);
    }

    /// Opens the built-in stencil `id` (at the end of the list) → `Some(true)`; `Some(false)` if it is open already; `None` if no built-in stencil has
    /// that id (in any case).
    pub fn open_builtin(&mut self, id: &str) -> Option<bool> {
        let id = super::find_stencil(id)?.id;
        if self.builtins.contains(&id) {
            return Some(false);
        }
        self.builtins.push(id);
        Some(true)
    }

    /// The built-in stencils that are open become exactly `ids`, in that order: an id twice or that no built-in stencil has is left out, and so is the id of a bundled stencil that
    /// has not been read ([`OpenedStencils::add_bundled`]). A bundled stencil that is not among `ids` is closed.
    pub fn set_builtins(&mut self, ids: &[&str]) {
        let mut next: Vec<&'static str> = Vec::with_capacity(ids.len().min(super::stencils().len() + bundled_rows::rows().len()));
        for id in ids {
            let found = super::find_stencil(id)
                .map(|s| s.id)
                .or_else(|| bundled_rows::find(id).map(|row| row.id).filter(|row| self.bundled_open(row).is_some()));
            if let Some(found) = found
                && !next.contains(&found)
            {
                next.push(found);
            }
        }
        self.items.retain(|s| s.bundled.is_none_or(|row| next.contains(&row.id)));
        self.builtins = next;
        self.unopened.clear();
        self.awaited.clear();
    }

    /// The built-in stencils that are open by default are open, in the order of the catalogue: what a new drawing, a drawing read from a file and a new session have. A bundled
    /// stencil is none of them and is closed.
    pub fn reset_builtins(&mut self) {
        self.items.retain(|s| s.bundled.is_none());
        self.aside.clear();
        self.builtins = all_builtin_ids();
        self.unopened.clear();
        self.awaited.clear();
    }

    /// The bundled stencil `id` as it is open, if it is.
    pub fn bundled_open(&self, id: &str) -> Option<&Arc<OpenedStencil>> {
        self.items.iter().find(|s| s.bundled.is_some_and(|row| row.id == id))
    }

    /// Opens the stencil of the program's own table that `stencil` is (`OpenedStencil::into_bundled`), at the end of the built-in stencils; one that is open stays as it was.
    pub(crate) fn add_bundled(&mut self, stencil: OpenedStencil) -> Arc<OpenedStencil> {
        let Some(row) = stencil.bundled else { return self.add(stencil) };
        if let Some(open) = self.bundled_open(row.id) {
            return Arc::clone(open);
        }
        self.list_bundled(row.id);
        self.add(stencil)
    }

    /// Notes that the bundled stencil `id` is open: it stands at the end of the built-in stencils, and is neither one that could not be opened nor one that is awaited, nor one that
    /// is kept aside.
    fn list_bundled(&mut self, id: &'static str) {
        if !self.builtins.contains(&id) {
            self.builtins.push(id);
        }
        self.unopened.retain(|kept| *kept != id);
        self.awaited.retain(|a| a.row != id);
        self.aside.retain(|s| s.id != id);
    }

    /// Keeps the bundled stencil `stencil`, read for one of its shapes, **without opening it**: a command and the Shapes window find it by its id ([`OpenedStencils::get`]), and no
    /// list, no drawing's list and no limit of open stencils counts it. One that is open or kept already stays as it was.
    pub(crate) fn keep_aside(&mut self, stencil: OpenedStencil) -> Arc<OpenedStencil> {
        if let Some(held) = self.get(&stencil.id) {
            return Arc::clone(held);
        }
        let stencil = Arc::new(stencil);
        self.aside.push(Arc::clone(&stencil));
        stencil
    }

    /// Whether the bundled stencil `id` is kept aside.
    pub(crate) fn is_aside(&self, id: &str) -> bool {
        self.aside.iter().any(|s| s.id == id)
    }

    /// Opens the bundled stencil `id` that is kept aside: **the same model, not read again**. → it, or `None` when it is not kept; refused when it does not fit beside the open
    /// stencils.
    pub(crate) fn open_aside(&mut self, id: &str) -> Option<Result<Arc<OpenedStencil>, AddError>> {
        let held = self.aside.iter().find(|s| s.id == id).cloned()?;
        let row = held.bundled?;
        if let Err(no_room) = self.fits(&held.cost) {
            return Some(Err(no_room));
        }
        self.list_bundled(row.id);
        self.items.push(Arc::clone(&held));
        Some(Ok(held))
    }

    /// Takes the bundled stencils of `other` that are not open here, so that [`OpenedStencils::set_builtins`] may name them (a drawing made in a session of its own, a wizard's,
    /// brings the stencils it opened).
    pub(crate) fn adopt_bundled(&mut self, other: &OpenedStencils) {
        for stencil in other.items.iter().filter(|s| s.bundled.is_some()) {
            if self.bundled_open(&stencil.id).is_none() {
                self.items.push(Arc::clone(stencil));
            }
        }
    }

    /// Takes the bundled stencil `id` (its row's own id) as `other` has it, open or kept aside, **the same model, shared and not read again**, and opens it at the end of
    /// the built-in stencils. A stencil of that id that is open here already is left as it is. → whether what is open here is what `other` has: `false` where `other` does not have it,
    /// this session holds another read of it, or no more stencils fit.
    pub(crate) fn share_bundled(&mut self, other: &OpenedStencils, id: &str) -> bool {
        let Some(theirs) = other.get(id).filter(|s| s.bundled.is_some()) else { return false };
        if let Some(mine) = self.bundled_open(id) {
            return Arc::ptr_eq(mine, theirs);
        }
        let Some(row) = theirs.bundled else { return false };
        if self.room_for_one().is_err() || self.fits(&theirs.cost).is_err() {
            return false;
        }
        self.list_bundled(row.id);
        self.items.push(Arc::clone(theirs));
        true
    }

    /// Takes the stencil **file** `id` (`file-1`, ...) as `other` has it open, **the same model, shared and not read again**, under the id `other` gives it. A stencil of that id
    /// that is open here already is left as it is. → whether what is open here is what `other` has open: `false` where `other` has no stencil file of that id, this session holds another
    /// read under it, or no more stencils fit. The built-in stencils are not touched, and the ids this session gives later come after the one it took.
    pub(crate) fn share_file(&mut self, other: &OpenedStencils, id: &str) -> bool {
        let Some(theirs) = other.get(id).filter(|s| s.bundled.is_none()) else { return false };
        self.take_file(theirs)
    }

    /// [`OpenedStencils::share_file`] for a stencil file that is held by the caller: a session that is made for a drawing read from a file takes the stencils the window had open.
    pub(crate) fn take_file(&mut self, theirs: &Arc<OpenedStencil>) -> bool {
        if theirs.bundled.is_some() {
            return false;
        }
        let id = theirs.id.as_str();
        if let Some(mine) = self.get(id) {
            return Arc::ptr_eq(mine, theirs);
        }
        if self.room_for_one().is_err() || self.fits(&theirs.cost).is_err() {
            return false;
        }
        if let Some(number) = id.strip_prefix("file-").and_then(|n| n.parse::<u32>().ok()) {
            self.next = self.next.max(number);
        }
        self.items.push(Arc::clone(theirs));
        true
    }

    pub fn iter(&self) -> impl Iterator<Item = &Arc<OpenedStencil>> {
        self.items.iter()
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// The stencil open from the file at `path` (links resolved), if there is one.
    pub fn of_file(&self, path: &std::path::Path) -> Option<&Arc<OpenedStencil>> {
        self.items.iter().find(|s| s.is_file(path))
    }

    /// Whether another stencil may be opened at all: fewer than [`MAX_OPEN_STENCILS`] are.
    pub fn room_for_one(&self) -> Result<(), AddError> {
        if self.items.len() >= MAX_OPEN_STENCILS { Err(AddError::TooMany) } else { Ok(()) }
    }

    /// Whether a stencil whose model took `cost` fits beside the open ones: the sums of all of them stay within what the reader limits for one file.
    pub fn fits(&self, cost: &ModelCost) -> Result<(), AddError> {
        let held = |f: fn(&ModelCost) -> u64| self.items.iter().map(|s| f(&s.cost)).fold(0_u64, u64::saturating_add);
        let within = held(|c| c.xml_bytes).saturating_add(cost.xml_bytes) <= MAX_OPEN_XML_BYTES
            && held(|c| c.items).saturating_add(cost.items) <= MAX_OPEN_ITEMS
            && held(|c| c.media_bytes).saturating_add(cost.media_bytes) <= MAX_OPEN_MEDIA_BYTES;
        if within { Ok(()) } else { Err(AddError::TooMuch) }
    }

    /// The memory the open stencils take, summed ([`OpenedStencil::memory_bytes`]).
    pub fn memory_bytes(&self) -> u64 {
        self.items.iter().map(|s| s.memory_bytes()).fold(0_u64, u64::saturating_add)
    }

    /// The id the next stencil is given, and the list moves on: `file-1`, `file-2`, ...
    pub fn next_id(&mut self) -> String {
        self.next = self.next.saturating_add(1);
        format!("file-{}", self.next)
    }

    /// Adds a stencil (its id came from [`OpenedStencils::next_id`]).
    pub fn add(&mut self, stencil: OpenedStencil) -> Arc<OpenedStencil> {
        let stencil = Arc::new(stencil);
        self.items.push(Arc::clone(&stencil));
        stencil
    }

    /// Closes the stencil file with this id, or the bundled stencil; whether there was one.
    pub fn close(&mut self, id: &str) -> bool {
        let before = self.items.len();
        if let Some(row) = self.items.iter().find(|s| s.id == id).and_then(|s| s.bundled) {
            self.builtins.retain(|open| *open != row.id);
        }
        self.items.retain(|s| s.id != id);
        self.items.len() != before
    }

    /// Closes the built-in stencil `id` (it is open again after [`OpenedStencils::open_builtin`], at the end of the list); whether it was open.
    pub fn close_builtin(&mut self, id: &str) -> bool {
        let before = self.builtins.len();
        self.builtins.retain(|open| *open != id);
        self.builtins.len() != before
    }
}
