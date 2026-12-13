//! A package whose master parts are read when they are asked for.
//!
//! [`LazyPackage::open`] reads the ZIP's central directory, `mimetype`, `manifest.xml` and `document.xml`, under the limits of [`read`](super::read), and keeps the
//! bytes of the file, which are compressed. **No master part is inflated until [`LazyPackage::master`] asks for it**, and the masters most recently used are kept,
//! at most [`CACHED_MASTERS`] of them and [`CACHED_BYTES`] of model: a master that alone is larger is given and not kept. [`LazyPackage::open_checked`] also reads
//! every other part once, a part at a time, and lets each go: for a file a person opens, whose listing needs each master and which is refused when any part of it
//! is damaged, as a whole read refuses it.
//!
//! **Every byte is hostile here too.** The directory is judged once and never again ([`Detached`]); each part is held to the part cap, and decoded under a budget of
//! its own made of the same pools as a whole read's; the items of the parts a checked open reads are summed against what one open may read; and every master is
//! held to the model's caps before it is given.

use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use diacraft_container::Work;
use diacraft_container::zip::{Archive, Detached};
use diacraft_doc::{Document, Master, SharedVec};
use diacraft_sheetxml::model::{Budget, CodecError, DecodeNote, PartContext, decode_document_part, decode_master_part, decode_page_part, part_lists};

use super::{Blobs, Package, Plan, ReadNote, Record, read_manifest, read_notes};
use crate::error::NativeError;
use crate::kind::{Kind, Sniffed, sniff_bytes};
use crate::limits::{Limits, Pools, pools};
use crate::manifest;
use crate::names::{DOCUMENT, NativeJudge};
use crate::state::{self, highest_ids};

/// The most parsed masters a package keeps.
pub const CACHED_MASTERS: usize = 32;

/// The most bytes of model, by the decode's own count, the kept masters may be together.
pub const CACHED_BYTES: u64 = 16 * 1024 * 1024;

/// What a checked open hands each master to: the document without its pages and masters, where the master is in the document's list, and the master. It is let
/// go when the call returns, unless the caller keeps it.
pub type Visit<'v> = dyn FnMut(&Document, usize, &Arc<Master>) + 'v;

/// What the cache of a package holds now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CacheUse {
    /// How many parsed masters.
    pub masters: usize,
    /// Their bytes of model, by the decode's count.
    pub bytes: u64,
}

/// A parsed master that is kept.
struct Kept {
    position: usize,
    bytes: u64,
    master: Arc<Master>,
}

/// What of a lazy package changes as it is read.
struct Live {
    /// The archive without the file's bytes; out only while a part is read.
    archive: Option<Detached>,
    index: HashMap<String, usize>,
    work: Work,
    /// The most recently used last.
    cache: Vec<Kept>,
    cache_bytes: u64,
    inflated: u64,
}

/// What every read of a part is made with: fixed once the document part is read.
struct Fixed {
    bytes: Cow<'static, [u8]>,
    limits: diacraft_container::Limits,
    pools: Pools,
    records: Arc<HashMap<u32, Record>>,
    context: PartContext,
}

/// A package opened without its pages and masters: see the module's documentation.
pub struct LazyPackage {
    fixed: Fixed,
    kind: Kind,
    format: (u32, u32),
    /// The `ID` and the part's name of each master, in the document's order.
    masters: Vec<(u32, String)>,
    skeleton: Document,
    notes: Vec<DecodeNote>,
    unused_blobs: u64,
    lost_extras: u64,
    kept_parts: usize,
    /// The bytes of model of each master a checked open read, by its position; empty after an open that read none.
    sizes: Vec<u64>,
    live: Mutex<Live>,
}

impl fmt::Debug for LazyPackage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LazyPackage").field("kind", &self.kind).field("masters", &self.masters.len()).finish_non_exhaustive()
    }
}

/// The blobs inflated so far, by number.
type Loaded = HashMap<u32, Arc<[u8]>>;

/// What one read of a part spent of its budget.
struct Spent {
    /// Bytes of model and of blobs.
    bytes: u64,
    items: u64,
}

impl Fixed {
    /// Runs `with` over the archive attached to the file's bytes again, and takes it back: whatever `with` answers, the archive, the index and what it cost are
    /// where they were.
    fn with_package<T>(&self, live: &mut Live, with: impl FnOnce(&RefCell<Package<'_>>) -> Result<T, NativeError>) -> Result<T, NativeError> {
        let detached = live.archive.take().ok_or_else(|| NativeError::damaged("part_missing"))?;
        let archive: Archive<'_> = detached.attach(self.bytes.as_ref())?;
        let package = RefCell::new(Package {
            archive,
            work: live.work,
            xml: manifest::xml_limits(&self.limits, self.pools.tree_items),
            part_cap: self.pools.part_bytes,
            parsed_items: 0,
            items_cap: self.pools.items,
            index: std::mem::take(&mut live.index),
            failure: None,
            document_stamp: None,
        });
        let out = with(&package);
        let package = package.into_inner();
        live.work = package.work;
        live.index = package.index;
        live.archive = Some(package.archive.detach());
        out
    }

    /// A budget of its own for one part, with `items` of the open's items left for it.
    fn budget(&self, items: u64) -> Budget {
        let mut budget = self.pools.budget(&self.limits);
        budget.items = items;
        budget
    }

    /// The part named `name`, inflated and given to `decode` with the blobs it names and a budget of its own. A part or a blob that could not be given is the
    /// refusal, in place of whatever the decode made of its absence. `loaded` is the blobs inflated already, and takes the ones this part adds: a caller that
    /// reads many parts keeps it, so that a blob they share is inflated once.
    fn part<T>(
        &self,
        live: &mut Live,
        loaded: &mut Loaded,
        name: &str,
        items: u64,
        decode: impl FnOnce(&[u8], &Blobs<'_, '_>, &mut Budget) -> Result<T, CodecError>,
    ) -> Result<(T, Spent), NativeError> {
        self.with_package(live, |package| {
            let bytes = package.borrow_mut().bytes(name)?;
            let blobs = Blobs::new(package, Arc::clone(&self.records));
            blobs.loaded.replace(std::mem::take(loaded));
            let mut budget = self.budget(items);
            let room = budget.room();
            let decoded = decode(&bytes, &blobs, &mut budget);
            *loaded = blobs.loaded.take();
            if let Some(failure) = package.borrow_mut().failure.take() {
                return Err(failure);
            }
            let spent = Spent { bytes: room.saturating_sub(budget.room()), items: items.saturating_sub(budget.items) };
            Ok((decoded?, spent))
        })
    }

    /// The master of the part named `name`, whose `ID` is `id`: decoded, and held to the model's caps.
    fn master(
        &self,
        live: &mut Live,
        loaded: &mut Loaded,
        (id, name): (u32, &str),
        items: u64,
        notes: &mut Vec<DecodeNote>,
    ) -> Result<(Arc<Master>, Spent), NativeError> {
        let (master, spent) =
            self.part(live, loaded, name, items, |bytes, blobs, budget| decode_master_part(bytes, id, &self.context, blobs, budget, notes))?;
        live.inflated = live.inflated.saturating_add(1);
        let master = Arc::new(master);
        let mut one = Document::empty();
        one.masters = SharedVec::from_vec(vec![Arc::clone(&master)]);
        one.check_limits().map_err(|e| NativeError::Codec(CodecError::from(e)))?;
        Ok((master, spent))
    }
}

impl LazyPackage {
    /// Reads the directory, `mimetype`, the manifest and the document part of `bytes` within `limits`. No page or master part is inflated.
    ///
    /// # Errors
    /// What [`read`](super::read) refuses those of: a file that is no package, a newer version, damage and the limits.
    pub fn open(bytes: impl Into<Cow<'static, [u8]>>, limits: &Limits) -> Result<LazyPackage, NativeError> {
        LazyPackage::begin(bytes.into(), limits, None)
    }

    /// [`LazyPackage::open`], and then every other part read once, in the order [`read`](super::read) reads them: each page part, read and let go; each
    /// master part, given to `visit` in the document's order and let go; each part of a role this version does not know; and the state. A file with any
    /// damaged part is refused as [`read`](super::read) refuses it, and [`LazyPackage::notes`] says what it would say. A blob that parts share is inflated
    /// once, and all are let go when the open ends.
    ///
    /// # Errors
    /// What [`read`](super::read) refuses, in its words.
    pub fn open_checked(bytes: impl Into<Cow<'static, [u8]>>, limits: &Limits, visit: &mut Visit<'_>) -> Result<LazyPackage, NativeError> {
        LazyPackage::begin(bytes.into(), limits, Some(visit))
    }

    fn begin(bytes: Cow<'static, [u8]>, limits: &Limits, visit: Option<&mut Visit<'_>>) -> Result<LazyPackage, NativeError> {
        let file_len = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
        if file_len > limits.max_file_bytes {
            return Err(NativeError::TooLarge("the file is larger than a DiaCraft file may be"));
        }
        let sniffed = match sniff_bytes(&bytes) {
            Sniffed::Kind(kind) => kind,
            Sniffed::UnknownKind => return Err(NativeError::damaged("kind_unknown")),
            Sniffed::No => return Err(NativeError::NotNative),
        };
        let pools = pools(limits, &bytes)?;
        let mut work = Work::default();
        let mut judge = NativeJudge::new(&limits.container, pools.part_bytes);
        let archive = Archive::read_with(&bytes, &limits.container, &mut judge, &mut work)?;
        let index: HashMap<String, usize> = archive.entries().iter().enumerate().map(|(i, e)| (e.name.clone(), i)).collect();
        let package = RefCell::new(Package {
            archive,
            work,
            xml: manifest::xml_limits(&limits.container, pools.tree_items),
            part_cap: pools.part_bytes,
            parsed_items: 0,
            items_cap: pools.items,
            index,
            failure: None,
            document_stamp: None,
        });
        let mut budget = pools.budget(&limits.container);
        let manifest = read_manifest(&mut package.borrow_mut(), sniffed, &mut budget, limits)?;
        let mut plan = Plan::of(&manifest, &package.borrow(), &mut budget)?;
        let document_tree = package.borrow_mut().tree(DOCUMENT)?;
        let lists = part_lists(&document_tree)?;
        plan.check_lists(&lists)?;
        let records = Arc::new(plan.records(&lists, &package.borrow(), &pools)?);
        let context = PartContext::new(&lists);
        let mut notes: Vec<DecodeNote> = Vec::new();
        let decoded = {
            let blobs = Blobs::new(&package, Arc::clone(&records));
            decode_document_part(&document_tree, &context, &blobs, &mut budget, &mut notes)
        };
        drop(document_tree);
        let failure = package.borrow_mut().failure.take();
        let skeleton = match (decoded, failure) {
            (_, Some(failure)) => return Err(failure),
            (Err(e), None) => return Err(e.into()),
            (Ok(doc), None) => doc,
        };
        skeleton.check_limits().map_err(|e| NativeError::Codec(CodecError::from(e)))?;
        let package = package.into_inner();
        let live = Live {
            archive: Some(package.archive.detach()),
            index: package.index,
            work: package.work,
            cache: Vec::new(),
            cache_bytes: 0,
            inflated: 0,
        };
        let mut opened = LazyPackage {
            fixed: Fixed { bytes, limits: limits.container.clone(), pools, records, context },
            kind: manifest.kind,
            format: manifest.format,
            masters: lists.masters.clone(),
            skeleton,
            notes,
            unused_blobs: plan.unused_blobs,
            lost_extras: 0,
            kept_parts: plan.extras.len(),
            sizes: Vec::new(),
            live: Mutex::new(live),
        };
        if let Some(visit) = visit {
            opened.check_everything(&plan, &lists.pages, budget, visit)?;
        }
        Ok(opened)
    }

    /// Every part an open leaves unread, read once and let go: the pages, the masters (each given to `visit`), the parts of a role this version does not know
    /// and the state. `budget` is the open's own, whose items are what is left for all of them together.
    fn check_everything(&mut self, plan: &Plan<'_>, pages: &[(u32, String)], mut budget: Budget, visit: &mut Visit<'_>) -> Result<(), NativeError> {
        let LazyPackage { fixed, masters, skeleton, notes, sizes, live, .. } = self;
        let live = live.get_mut().unwrap_or_else(PoisonError::into_inner);
        let mut loaded = Loaded::new();
        let mut page_ids: HashSet<u32> = HashSet::with_capacity(pages.len());
        let mut highest = std::collections::BTreeMap::new();
        for (id, name) in pages {
            let (page, spent) = fixed
                .part(live, &mut loaded, name, budget.items, |bytes, blobs, own| decode_page_part(bytes, *id, &fixed.context, blobs, own, notes))?;
            budget.charge_items(spent.items)?;
            let mut one = Document::empty();
            one.pages = SharedVec::from_vec(vec![Arc::new(page)]);
            one.check_limits().map_err(|e| NativeError::Codec(CodecError::from(e)))?;
            page_ids.insert(*id);
            highest.extend(highest_ids(&one));
        }
        for (position, (id, name)) in masters.iter().enumerate() {
            let (master, spent) = fixed.master(live, &mut loaded, (*id, name), budget.items, notes)?;
            budget.charge_items(spent.items)?;
            sizes.push(spent.bytes);
            visit(skeleton, position, &master);
        }
        drop(loaded);
        let (kept, lost) = fixed.with_package(live, |package| {
            let mut package = package.borrow_mut();
            let (extras, lost) = plan.read_extras(&mut package, &mut budget)?;
            if let Some(index) = plan.state {
                let name = package.archive.entries().get(index).map(|e| e.name.clone()).ok_or_else(|| NativeError::damaged("state_malformed"))?;
                let tree = package.tree(&name)?;
                state::parse(&tree, &page_ids, &highest)?;
            }
            Ok((extras.len(), lost))
        })?;
        self.kept_parts = kept;
        self.lost_extras = lost;
        Ok(())
    }

    fn live(&self) -> MutexGuard<'_, Live> {
        self.live.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The kind the file states.
    #[must_use]
    pub fn kind(&self) -> Kind {
        self.kind
    }

    /// The version the manifest states, `major.minor`.
    #[must_use]
    pub fn format(&self) -> (u32, u32) {
        self.format
    }

    /// The document without its pages and masters: its sheet, styles, colours, fonts and themes.
    #[must_use]
    pub fn skeleton(&self) -> &Document {
        &self.skeleton
    }

    /// How many masters the document part lists.
    #[must_use]
    pub fn master_count(&self) -> usize {
        self.masters.len()
    }

    /// The `ID` of each master the document part lists, in its order.
    pub fn master_ids(&self) -> impl Iterator<Item = u32> + '_ {
        self.masters.iter().map(|(id, _)| *id)
    }

    /// The master at `position` of the document's list: the kept one, or its part inflated and parsed now.
    ///
    /// # Errors
    /// A position past the list, a damaged part, or a part past a limit, in the words of [`read`](super::read).
    pub fn master(&self, position: usize) -> Result<Arc<Master>, NativeError> {
        let mut live = self.live();
        if let Some(at) = live.cache.iter().position(|kept| kept.position == position) {
            let kept = live.cache.remove(at);
            let master = Arc::clone(&kept.master);
            live.cache.push(kept);
            return Ok(master);
        }
        let (id, name) = self.masters.get(position).ok_or_else(|| NativeError::damaged("part_missing"))?;
        let (master, spent) = self.fixed.master(&mut live, &mut Loaded::new(), (*id, name), self.fixed.pools.items, &mut Vec::new())?;
        if spent.bytes <= CACHED_BYTES {
            live.cache_bytes = live.cache_bytes.saturating_add(spent.bytes);
            live.cache.push(Kept { position, bytes: spent.bytes, master: Arc::clone(&master) });
            // Each turn takes one out, and there is at least the one just put in, which is within both bounds by itself.
            while live.cache.len() > CACHED_MASTERS || live.cache_bytes > CACHED_BYTES {
                let out = live.cache.remove(0);
                live.cache_bytes = live.cache_bytes.saturating_sub(out.bytes);
            }
        }
        Ok(master)
    }

    /// The bytes of model, by the decode's count, that the master at `position` was when a checked open read it: what a caller that reads one too large to be
    /// kept ([`CACHED_BYTES`]) makes room for. 0 where no checked open read it.
    #[must_use]
    pub fn master_bytes(&self, position: usize) -> u64 {
        self.sizes.get(position).copied().unwrap_or(0)
    }

    /// What an open that checked everything lost or did not understand, as [`read`](super::read) says it; of an open that read the document part only, what
    /// that part lost.
    #[must_use]
    pub fn notes(&self) -> Vec<ReadNote> {
        read_notes(&self.notes, self.unused_blobs, self.lost_extras)
    }

    /// How many parts of a role this version does not know the file holds.
    #[must_use]
    pub fn kept_parts(&self) -> usize {
        self.kept_parts
    }

    /// What the reads have cost so far, in the container's units.
    #[must_use]
    pub fn work(&self) -> Work {
        self.live().work
    }

    /// How many master parts have been inflated, the ones a checked open read counted.
    #[must_use]
    pub fn masters_inflated(&self) -> u64 {
        self.live().inflated
    }

    /// What the cache holds now.
    #[must_use]
    pub fn cached(&self) -> CacheUse {
        let live = self.live();
        CacheUse { masters: live.cache.len(), bytes: live.cache_bytes }
    }
}
