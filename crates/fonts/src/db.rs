//! The font database: which face draws a name.
//!
//! [`FontDb::pick`] always answers. A name the machine has gets its own face. A name it lacks gets the stand-in for that name,
//! then the default stand-in for its kind of face, then a bundled face, so text is never left undrawn.
//! At each step the faces are searched in this order: those the caller added, the craft-fonts faces built into the binary,
//! the machine's, and the bundled faces last (Ubuntu Light, Hack and, on a desktop build, the handwriting face,
//! [`HANDWRITING_FAMILY`](crate::HANDWRITING_FAMILY)). Nothing here is ever a Microsoft face's metrics from memory: see
//! [`standin`](crate::standin).
//!
//! The database is built once and shared. A face is parsed the first time it is wanted, behind a `OnceLock`, so lookups take `&self`
//! and the database is `Send + Sync`. A file that can't be read, or a font whose tables are damaged, is skipped for good the first
//! time it is tried, with one log line; it never fails a lookup.
//!
//! **What a search for a fallback costs and keeps.** [`FontDb::covering_checked`] reads each face's `cmap` table once (not the
//! whole file) into a list of ranges, so it holds a few kilobytes a face and loads nothing but the face it finds. It looks at faces
//! in one fixed order that does not depend on what is loaded, so a text lays out the same in any session. A database holds at most
//! 1 GiB of whole font files (for the faces it draws with) and has read at most 512 MiB of `cmap` tables; past either, a search
//! says it was cut short ([`Cover::Cut`]) and does not remember that as an answer. A face the `cmap` finds is loaded before it is the
//! answer, and one that holds pictures of glyphs (a colour emoji face) is the answer only where its outlines for the characters put ink on
//! the page ([`Face::draws`]). [`FontDb::explain_cover`] walks the same search face by face and says what it made of each, for a diagnostic.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use crate::catalog::{Budgets, Cov, Entry, Hint, MAX_ENTRIES, Origin, entries_from_bytes, hint};
use crate::face::{Face, FontBytes};
use crate::standin::{GenericClass, class_defaults, classify, is_no_font, key, stand_ins};
use crate::{CRAFT_FONTS, DEJAVU_SANS_FACES, HANDWRITING_FACE};

/// What a request asks of a face's weight and slant.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct FontStyle {
    pub bold: bool,
    pub italic: bool,
}

/// How a request found its face.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MatchKind {
    /// A face of that name.
    Named,
    /// The stand-in for that name (`Carlito` for `Calibri`).
    StandIn,
    /// The default for its kind of face, or a bundled face: nothing better was found.
    Default,
}

/// A face for a request, and what to make up for where the face falls short.
#[derive(Clone, Debug)]
pub struct Resolved {
    pub face: Face,
    /// The request was for bold and the face isn't: the renderer emboldens the outlines.
    pub synthetic_bold: bool,
    /// The request was for italic and the face isn't: the renderer slants the outlines.
    pub synthetic_italic: bool,
    pub kind: MatchKind,
}

/// What [`FontDb::add_font_data`] did with a font file.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AddReport {
    /// Faces added.
    pub added: usize,
    /// Faces, or whole files, that couldn't be read.
    pub rejected: usize,
}

/// The most characters whose coverage search is remembered.
const MAX_COVER_CACHE: usize = 4096;
/// The largest font a caller may add by bytes.
const MAX_ADDED_FONT: usize = 128 << 20;

/// The font database.
pub struct FontDb {
    entries: Vec<Entry>,
    /// Entries by normalised family name, best origin first.
    by_key: HashMap<String, Vec<usize>>,
    /// Every entry, best origin first: the order a search for a covering face goes in.
    order: Vec<usize>,
    bundled_sans: Option<usize>,
    bundled_mono: Option<usize>,
    budgets: Budgets,
    searches: AtomicUsize,
    /// Searches that ended with an answer: the entry found, or that none has the characters. A search that was cut short is not here.
    cover_cache: Mutex<HashMap<Vec<char>, Option<usize>>>,
}

/// What a search for a face that has some characters found.
#[derive(Clone, Debug)]
pub enum Cover {
    /// A face that has them all.
    Found(Face),
    /// Every face was looked at, and none has them all.
    Missing,
    /// Not every face could be looked at: the database has read all the `cmap` bytes it may, or holds all the font files it may, so
    /// a face that has them may exist. Not remembered, and not the same as `Missing`.
    Cut,
}

/// What the search for a face that draws a cluster made of one face ([`FontDb::explain_cover`]): the one test
/// [`FontDb::covering_checked`] makes of each face it looks at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// The face draws every character of the cluster: the search's answer, if no face before it does.
    Draws,
    /// The face's `cmap` has them all, and it holds pictures of glyphs and does not draw at least one of them: its glyph is a picture whose
    /// outline is blank, or encloses no area ([`Face::draws`]).
    PicturesOnly,
    /// The face's `cmap` has them all, and the face could not be loaded: damaged for good, or past the bytes a database may hold for now.
    NotLoaded,
    /// The face's `cmap` lacks at least one of them.
    Lacks,
    /// The face's `cmap` cannot be read.
    Unreadable,
    /// The database has read all the `cmap` bytes it may, so the face was not looked at.
    OverBudget,
}

/// One face the search for a cluster looks at, in its order, and what it made of it ([`FontDb::explain_cover`]).
#[derive(Clone, Debug)]
pub struct CoverStep {
    /// The family and style the catalogue holds for the face.
    pub family: String,
    pub style: String,
    pub origin: Origin,
    /// The font file, for a face read from a font folder; `None` for one held in memory.
    pub file: Option<PathBuf>,
    /// The face's index in its file: 0 unless the file is a collection.
    pub index: u32,
    /// The pass the face is looked at in: what its `OS/2` ranges say of the cluster's first character.
    pub pass: Hint,
    pub verdict: Verdict,
    /// The face, where its `cmap` has the cluster and it loaded, to be asked more.
    pub face: Option<Face>,
}

/// What [`FontDb::explain_cover`] found: every face in the order the search looks at them, and the one it takes.
#[derive(Clone, Debug, Default)]
pub struct CoverTrace {
    /// The characters that decide the search: the cluster's, with spaces, controls and joiners left out.
    pub wanted: Vec<char>,
    pub steps: Vec<CoverStep>,
    /// The step of the face the search takes, the first whose verdict is [`Verdict::Draws`]; `None` if no face draws the cluster.
    pub chosen: Option<usize>,
}

/// Characters that never decide which face draws a cluster: spaces, controls, joiners and variation selectors.
pub fn is_ignorable(c: char) -> bool {
    c.is_whitespace()
        || c.is_control()
        || matches!(c as u32, 0x200B..=0x200F | 0x202A..=0x202E | 0x2060..=0x2069 | 0xFE00..=0xFE0F | 0xFEFF | 0xE0100..=0xE01EF)
}

impl FontDb {
    /// A database with no faces. [`FontDb::pick`] on it answers with the face that has no glyphs.
    pub fn empty() -> FontDb {
        FontDb::build(Vec::new())
    }

    /// The craft-fonts faces built into the binary, if any, and the bundled Ubuntu Light, Hack and, on a desktop build, the handwriting
    /// face: the same on every machine (on `wasm32` the handwriting face is not in the module).
    pub fn bundled() -> FontDb {
        FontDb::build(FontDb::built_in())
    }

    /// The built-in faces and the ones installed on the machine, found by reading its font folders. Reading them costs a few
    /// kilobytes a file, once; share the database rather than building another. On `wasm32` there are no folders, so this is
    /// [`FontDb::bundled`].
    pub fn system_and_bundled() -> FontDb {
        FontDb::with_font_dirs(&crate::system::font_dirs())
    }

    /// The built-in faces and the font files under `dirs` (ignored on `wasm32`, which has no file system). The scan stops after
    /// eight seconds with the faces it has; see the `system` module for what a folder can make it do.
    pub fn with_font_dirs(dirs: &[PathBuf]) -> FontDb {
        let mut entries = FontDb::built_in();
        crate::system::scan(dirs, Origin::System, MAX_ENTRIES, &mut entries);
        FontDb::build(entries)
    }

    /// As [`FontDb::with_font_dirs`] with a time of its own for the scan, for tests that cannot wait for eight seconds.
    #[cfg(all(feature = "test-support", not(target_arch = "wasm32")))]
    #[doc(hidden)]
    pub fn with_font_dirs_for(dirs: &[PathBuf], scan_time: std::time::Duration) -> FontDb {
        let mut entries = FontDb::built_in();
        crate::system::scan_for(dirs, Origin::System, MAX_ENTRIES, &mut entries, scan_time);
        FontDb::build(entries)
    }

    /// The craft-fonts faces, then the bundled ones: Ubuntu Light, Hack and, except on `wasm32`, the handwriting face. A face whose
    /// bytes don't parse is dropped with a log line.
    fn built_in() -> Vec<Entry> {
        let mut entries = Vec::new();
        for f in CRAFT_FONTS {
            let (found, rejected) = entries_from_bytes(FontBytes::Static(f.bytes), Origin::Craft);
            if rejected > 0 {
                log::warn!("craft-fonts face {} {} could not be read and is left out", f.family, f.style);
            }
            entries.extend(found);
        }
        // DejaVu Sans after the two typefaces, which stay the stand-ins of a name nothing else answers (the first bundled sans that is
        // not Hack is the default of its class: Ubuntu Light), and the handwriting face last.
        let faces = [epaint_default_fonts::UBUNTU_LIGHT, epaint_default_fonts::HACK_REGULAR].into_iter().chain(DEJAVU_SANS_FACES);
        for bytes in faces.chain(HANDWRITING_FACE) {
            entries.extend(entries_from_bytes(FontBytes::Static(bytes), Origin::Bundled).0);
        }
        entries
    }

    fn build(mut entries: Vec<Entry>) -> FontDb {
        entries.truncate(MAX_ENTRIES);
        let mut db = FontDb {
            entries,
            by_key: HashMap::new(),
            order: Vec::new(),
            bundled_sans: None,
            bundled_mono: None,
            budgets: Budgets::default(),
            searches: AtomicUsize::new(0),
            cover_cache: Mutex::new(HashMap::new()),
        };
        db.index();
        db
    }

    /// Rebuild the lookup tables after the entries change.
    fn index(&mut self) {
        self.by_key.clear();
        self.order = (0..self.entries.len()).collect();
        // Best origin first; within one origin, the order they were catalogued in.
        self.order.sort_by_key(|i| (self.entries.get(*i).map(|e| e.origin), *i));
        for &i in &self.order {
            let Some(e) = self.entries.get(i) else { continue };
            for k in &e.keys {
                self.by_key.entry(k.clone()).or_default().push(i);
            }
        }
        let bundled = |db: &FontDb, mono: bool| {
            db.order
                .iter()
                .copied()
                .find(|i| db.entries.get(*i).is_some_and(|e| e.origin == Origin::Bundled && !e.last_resort && (e.info.family == "Hack") == mono))
        };
        self.bundled_sans = bundled(self, false);
        self.bundled_mono = bundled(self, true);
    }

    /// Add the faces in a font file or collection held in memory, as the highest priority faces there are. This is how a
    /// browser shell supplies fonts, and how a document's embedded fonts would be added. Files over 128 MiB, and anything that
    /// isn't a font, are rejected, and a damaged font never panics or poisons the database.
    pub fn add_font_data(&mut self, data: Vec<u8>) -> AddReport {
        if data.len() > MAX_ADDED_FONT || self.entries.len() >= MAX_ENTRIES {
            return AddReport { added: 0, rejected: 1 };
        }
        let (mut found, rejected) = entries_from_bytes(FontBytes::Shared(Arc::new(data)), Origin::Added);
        found.truncate(MAX_ENTRIES - self.entries.len());
        let added = found.len();
        self.entries.extend(found);
        self.index();
        self.cover_cache.lock().unwrap_or_else(PoisonError::into_inner).clear();
        AddReport { added, rejected }
    }

    /// How many searches of the whole catalogue [`FontDb::covering`] has made: an answer it remembered is not one.
    pub fn cover_searches(&self) -> usize {
        self.searches.load(Ordering::Relaxed)
    }

    /// Change the two byte limits (whole files held, `cmap` bytes read), for tests that cannot make a gigabyte of fonts. Call it
    /// before the database is used.
    #[cfg(feature = "test-support")]
    #[doc(hidden)]
    pub fn with_byte_limits(mut self, held: u64, indexed: u64) -> FontDb {
        self.budgets = Budgets::with_caps(held, indexed);
        self
    }

    /// Change the most ranges of code points kept from `cmap` tables, for the same tests. Call it before the database is used.
    #[cfg(feature = "test-support")]
    #[doc(hidden)]
    pub fn with_range_limit(mut self, ranges: u64) -> FontDb {
        self.budgets = std::mem::take(&mut self.budgets).with_ranges_cap(ranges);
        self
    }

    /// Bytes of whole font files the database holds in memory now: the faces drawn with, each file once. At most 1 GiB.
    pub fn held_bytes(&self) -> u64 {
        self.budgets.held()
    }

    /// Bytes of `cmap` tables read so far to find fallback faces. At most 512 MiB.
    pub fn indexed_bytes(&self) -> u64 {
        self.budgets.indexed()
    }

    /// The number of faces catalogued.
    pub fn face_count(&self) -> usize {
        self.entries.len()
    }

    /// The family names catalogued, sorted, each once (typographic names; a legacy name is found but not listed).
    pub fn families(&self) -> Vec<String> {
        let mut names: Vec<String> = self.entries.iter().map(|e| e.info.family.clone()).collect();
        names.sort_unstable();
        names.dedup();
        names
    }

    /// Is there a face of this name (any case)? Stand-ins don't count.
    pub fn has_family(&self, family: &str) -> bool {
        self.by_key.contains_key(&key(family))
    }

    /// The face that draws `family` in `style`. Always a face: see [`FontDb::resolve`].
    pub fn pick(&self, family: &str, style: FontStyle) -> Face {
        self.resolve(family, style).face
    }

    /// The family of the face a run is drawn in when no cell gives it a face (`""`, which [`FontDb::resolve`] answers with the default of the
    /// sans class: the first of Carlito, Calibri, Liberation Sans, Arimo and Arial the database holds, else a face whose name says it is sans,
    /// else a bundled face). The name a window shows for such a run, so that what it shows is what is drawn: one lookup of the same kind a layout makes.
    /// Regular, bold and italic faces of one family share the name. `None` for a database that holds no face at all.
    pub fn default_family(&self) -> Option<String> {
        let face = self.resolve("", FontStyle::default()).face;
        (!face.is_null() && !face.family().is_empty()).then(|| face.family().to_owned())
    }

    /// The face for a name, and how it was found. A face of that name if the machine has one, else the stand-in for that name,
    /// else the default for its kind of face, else a bundled face. If nothing can be loaded at all, the face with no glyphs.
    /// A missing bold or italic is made up by the renderer, as the flags say.
    pub fn resolve(&self, family: &str, style: FontStyle) -> Resolved {
        let k = key(family);
        let class = if is_no_font(&k) { GenericClass::Sans } else { classify(&k) };
        let named = [k.as_str()];
        let steps: [(&[&str], MatchKind); 3] =
            [(&named[..], MatchKind::Named), (stand_ins(&k), MatchKind::StandIn), (class_defaults(class), MatchKind::Default)];
        for (names, kind) in steps {
            if is_no_font(&k) && kind != MatchKind::Default {
                continue;
            }
            for name in names {
                if let Some(r) = self.by_key.get(*name).and_then(|c| self.choose(c, style, kind, name)) {
                    return r;
                }
            }
        }
        // Before the bundled faces, a face the caller or the machine has whose name says it is of this class (`Foo Sans`).
        if let Some(r) = self.of_class(class, style) {
            return r;
        }
        let last = if class == GenericClass::Mono { [self.bundled_mono, self.bundled_sans] } else { [self.bundled_sans, self.bundled_mono] };
        let found = last.into_iter().flatten().chain(self.order.iter().copied()).find_map(|i| self.choose(&[i], style, MatchKind::Default, &k));
        found.unwrap_or_else(|| Resolved { face: Face::null(), synthetic_bold: false, synthetic_italic: false, kind: MatchKind::Default })
    }

    /// The best face that is not a bundled one and whose family name says it is of `class`, if there is one.
    fn of_class(&self, class: GenericClass, style: FontStyle) -> Option<Resolved> {
        let first = self.order.iter().copied().find(|&i| {
            self.entries.get(i).is_some_and(|e| e.origin != Origin::Bundled && e.class == Some(class) && e.face(&self.budgets).is_some())
        })?;
        // The whole family of that face, so that bold and italic are found where it has them.
        let family = self.entries.get(first)?.keys.first()?;
        let same: Vec<usize> =
            self.by_key.get(family)?.iter().copied().filter(|i| self.entries.get(*i).is_some_and(|e| e.origin != Origin::Bundled)).collect();
        self.choose(&same, style, MatchKind::Default, family)
    }

    /// The best of `candidates` for a style that loads, with what has to be made up. `requested` is the name's key, which decides the
    /// face whose own family name it is.
    fn choose(&self, candidates: &[usize], style: FontStyle, kind: MatchKind, requested: &str) -> Option<Resolved> {
        let target = if style.bold { 700i32 } else { 400 };
        // Among the faces of a name, the width class nearest 5 (normal) first, so that a condensed face sharing the
        // family's typographic name never draws it; then a mismatch of weight or slant costs one each, and then the weight; ties keep
        // the origin order the candidates came in (a stable sort). At equal width, weight and slant, a face whose own family name
        // (name ID 1) is the name asked for beats one that matches only by its typographic family (name ID 16).
        let rank = |i: usize| -> (u16, u8, i32, u8) {
            self.entries.get(i).map_or((u16::MAX, u8::MAX, i32::MAX, u8::MAX), |e| {
                let mismatch = u8::from(e.info.bold != style.bold) + u8::from(e.info.italic != style.italic);
                let own = e.info.legacy.as_deref().unwrap_or(&e.info.family);
                (e.info.width.abs_diff(5), mismatch, (i32::from(e.info.weight) - target).abs(), u8::from(key(own) != requested))
            })
        };
        let mut ranked: Vec<((u16, u8, i32, u8), usize)> = candidates.iter().map(|i| (rank(*i), *i)).collect();
        ranked.sort_by_key(|(r, _)| *r);
        ranked.into_iter().find_map(|(_, i)| {
            let face = self.entries.get(i)?.face(&self.budgets)?.clone();
            let (synthetic_bold, synthetic_italic) = (style.bold && !face.is_bold(), style.italic && !face.is_italic());
            Some(Resolved { face, synthetic_bold, synthetic_italic, kind })
        })
    }

    /// A face that has a glyph for every character of `cluster` (spaces, controls and joiners aside), for a cluster the faces
    /// asked for lack, or `None`: see [`FontDb::covering_checked`] to tell that no face has it from not having been able to look.
    pub fn covering(&self, cluster: &[char]) -> Option<Face> {
        match self.covering_checked(cluster) {
            Cover::Found(face) => Some(face),
            Cover::Missing | Cover::Cut => None,
        }
    }

    /// Search for a face that has every character of `cluster` (spaces, controls and joiners aside). Each face's `cmap` is read
    /// once, not the file, and the faces are looked at in one fixed order whatever is loaded: first those whose `OS/2` ranges say they
    /// have the block, then those that say nothing, then those whose ranges leave it out (the ranges are a hint: 15 faces on one
    /// machine hold Han with the bit clear). Within each, the order is the one lookups use: callers' faces, craft-fonts, the
    /// machine's, then the bundled. The handwriting face DiaCraft carries comes after all of those, whatever it declares: it is the
    /// answer only where no other face has the characters.
    ///
    /// A face that holds pictures of glyphs, such as a colour emoji face ([`Face::has_pictures`]), is passed over where its glyph for a
    /// character has no outline that puts ink on the page, since the renderer draws outlines only: a blank outline, or one of points that
    /// enclose no area, as a Mac's colour emoji face keeps beside each picture ([`Face::draws`]). A character that only such faces have is
    /// `Missing`, and the text says so (public issue 20). A face with outlines and pictures
    /// both is used where it has the outline.
    pub fn covering_checked(&self, cluster: &[char]) -> Cover {
        // What decides the answer is the characters that need a glyph; the same ones always get the same answer, so an answer is
        // remembered (for clusters of up to eight such characters), and a text of one uncovered cluster repeated costs one search.
        let wanted: Vec<char> = cluster.iter().copied().filter(|c| !is_ignorable(*c)).collect();
        if wanted.is_empty() {
            return Cover::Missing;
        }
        let cacheable = wanted.len() <= 8;
        if cacheable && let Some(hit) = self.cover_cache.lock().unwrap_or_else(PoisonError::into_inner).get(&wanted).copied() {
            return match hit {
                None => Cover::Missing,
                Some(i) => match self.entries.get(i).and_then(|e| e.face(&self.budgets)) {
                    Some(face) => Cover::Found(face.clone()),
                    None => Cover::Cut,
                },
            };
        }
        self.searches.fetch_add(1, Ordering::Relaxed);
        let (found, cut) = self.search_covering(&wanted);
        let answer = match found {
            Some(i) => self.entries.get(i).and_then(|e| e.face(&self.budgets)).map(|f| (i, f.clone())),
            None => None,
        };
        if cacheable && !cut {
            let mut cache = self.cover_cache.lock().unwrap_or_else(PoisonError::into_inner);
            if cache.len() < MAX_COVER_CACHE {
                cache.insert(wanted, answer.as_ref().map(|(i, _)| *i));
            }
        }
        match answer {
            Some((_, face)) => Cover::Found(face),
            None if cut => Cover::Cut,
            None => Cover::Missing,
        }
    }

    /// The first entry in the fixed order whose coverage has all of `wanted`, that loads, and that draws them all (a face that holds
    /// pictures of glyphs must have an outline with ink for each: [`Face::draws`]), and whether a face that might have them could not be
    /// looked at.
    fn search_covering(&self, wanted: &[char]) -> (Option<usize>, bool) {
        let Some(&first) = wanted.first() else { return (None, false) };
        let mut cut = false;
        for (_, i) in self.search_order(first) {
            let Some(e) = self.entries.get(i) else { continue };
            match self.judge(e, wanted).0 {
                Verdict::Draws => return (Some(i), cut),
                // A face that is damaged is skipped for good; one that can't be held right now may be wanted later.
                Verdict::NotLoaded => cut |= !e.face_failed(),
                Verdict::OverBudget => cut = true,
                Verdict::PicturesOnly | Verdict::Lacks | Verdict::Unreadable => {}
            }
        }
        (None, cut)
    }

    /// The faces in the order a search for `first` looks at them, each once, with the pass it is looked at in: every face but the
    /// handwriting one and the system's last-resort faces by what its `OS/2` ranges say of `first` (declared, silent, denied), then the
    /// handwriting face the same way. A last-resort face draws a box for anything, so it is never looked at ([`Entry::is_system_last_resort`]).
    fn search_order(&self, first: char) -> impl Iterator<Item = (Hint, usize)> + '_ {
        self.passes(first, false).chain(self.passes(first, true))
    }

    /// The faces whose `last_resort` is `last_resort`, pass by pass, in [`FontDb::order`] within each.
    fn passes(&self, first: char, last_resort: bool) -> impl Iterator<Item = (Hint, usize)> + '_ {
        [Hint::Declared, Hint::Silent, Hint::Denied].into_iter().flat_map(move |pass| {
            self.order.iter().copied().filter_map(move |i| {
                let e = self.entries.get(i)?;
                (e.last_resort == last_resort && !e.is_system_last_resort() && hint(&e.info.ranges, first) == pass).then_some((pass, i))
            })
        })
    }

    /// What the search makes of one entry for `wanted`, and its face where the `cmap` has them and it loaded: the one test of
    /// [`FontDb::search_covering`] and [`FontDb::explain_cover`].
    fn judge<'e>(&self, e: &'e Entry, wanted: &[char]) -> (Verdict, Option<&'e Face>) {
        match e.coverage(&self.budgets) {
            Cov::Known(c) if wanted.iter().all(|ch| c.contains(*ch)) => match e.face(&self.budgets) {
                // A face that holds pictures of glyphs (a colour emoji face) is used only if it draws each: the renderer draws outlines, so a
                // glyph that is a picture alone, with a blank outline or one of points that enclose nothing, would be drawn as nothing.
                Some(face) if !face.has_pictures() || wanted.iter().all(|ch| face.draws(*ch)) => (Verdict::Draws, Some(face)),
                Some(face) => (Verdict::PicturesOnly, Some(face)),
                None => (Verdict::NotLoaded, None),
            },
            Cov::Known(_) => (Verdict::Lacks, None),
            Cov::Unreadable => (Verdict::Unreadable, None),
            Cov::OverBudget => (Verdict::OverBudget, None),
        }
    }

    /// The search [`FontDb::covering_checked`] makes for `cluster`, face by face, for a diagnostic: every face in the order the search looks
    /// at them, with the pass it is looked at in and what the search's test made of it, and the face the search takes. The search stops at
    /// that face; this goes on to the end, so it loads every face whose `cmap` has the cluster, and it is not remembered.
    pub fn explain_cover(&self, cluster: &[char]) -> CoverTrace {
        let wanted: Vec<char> = cluster.iter().copied().filter(|c| !is_ignorable(*c)).collect();
        let mut trace = CoverTrace { wanted: wanted.clone(), ..CoverTrace::default() };
        let Some(&first) = wanted.first() else { return trace };
        for (pass, i) in self.search_order(first) {
            let Some(e) = self.entries.get(i) else { continue };
            let (verdict, face) = self.judge(e, &wanted);
            if verdict == Verdict::Draws && trace.chosen.is_none() {
                trace.chosen = Some(trace.steps.len());
            }
            trace.steps.push(CoverStep {
                family: e.info.family.clone(),
                style: e.info.style.clone(),
                origin: e.origin,
                file: e.file(),
                index: e.index(),
                pass,
                verdict,
                face: face.cloned(),
            });
        }
        trace
    }

    /// The font file a loaded face was read from, if it was read from one (a face of a font folder), for a diagnostic.
    pub fn file_of(&self, face: &Face) -> Option<PathBuf> {
        self.entries.iter().find(|e| e.loaded().is_some_and(|f| f.id() == face.id())).and_then(Entry::file)
    }
}
