//! **A drawing with background pages written as `.odg`** (item 4 and the `diacraft:copy-of`).
//!
//! **What is planned here**, before a byte is written, for a drawing or a file that has background pages:
//! * a **background page is a `style:master-page`** of `styles.xml` that holds its shapes, named for the page, on a page layout of its own size;
//! * a **foreground page names** the master page of its background page when the two have one width and height ([`one_size`]), else a **copy** made for its size ([`Planner::copy_for`]), and a
//!   master page with no shapes of its size when it names no background page;
//! * a **background of a background** is one level in the markup (Q34 (b), the owner's ruling of 2026-12-05): a master page holds its own page's shapes alone, and the chain is the entry's `back`
//!   in DiaCraft's document file ([`Planner::contents`], [`Planner::entries`]);
//! * a copy of a master page is **written again whole** when the page it is a copy of changed its shapes; a master page nothing changed keeps its bytes, and an edit of a background page's shapes
//!   is spliced into its own master page as a page's is;
//! * a background page taken away takes its master page out, and the pages that named it name one with no shapes.
//!
//! The shapes are written by the same writer as a new page's ([`super::plan::apply_page`]), against the height of the master page's layout, so that the lower-left corners meet.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, Page, RawAttrs, RawNode, Shape, Sheet, Value};

use super::attrs::TagEdit;
use super::compare::{Diff, PageDiff};
use super::emit::Pfx;
use super::frame::Editor;
use super::scan::{Fam, LayoutDef, Scan, ScanPage};
use super::splice::{WORDS_XML_CHAR, escape_value, has_bad_char};
use super::stylemap::{CellVal, Op, PAGE_CELLS, page_ops};
use super::styles::{Ctx, Names};
use super::{WriteError, WriteWork};
use crate::index::{PageShapes, PageSource, ShapeIndex};
use crate::limits::Limits;
use crate::read::names::Ns;
use crate::read::units::LenUnit;
use crate::read::{LayoutSize, MasterInfo};

const WORDS_BACK_COMMENT: &str = "a comment on a background page that is written anew (an .odg master page holds no comment)";
const WORDS_BACK_SIZE: &str = "a background page with no width or no height";
const WORDS_BACK_NOWHERE: &str = "a page whose BackPage names no background page (an .odg page says its background only by the master page it names)";

/// A master page element the save writes.
#[derive(Debug)]
pub(crate) struct NewMaster {
    pub name: String,
    pub display: Option<String>,
    pub layout: String,
    /// The drawing-page style it names.
    pub style: Option<String>,
    /// The place of the background page in the model whose entry this is; `None` for a copy or a master page with no shapes.
    pub page_at: Option<usize>,
    /// The shapes it holds, as new shapes: the background page's own; `None` for a master page with no shapes.
    pub contents: Option<PageDiff>,
    /// What the model keeps of the master page's other children (`.odg` data of a page read from one).
    pub kept: Vec<RawNode>,
    /// The place among the styles part's master pages it is put before; `None` at the end of the master styles.
    pub before: Option<usize>,
}

/// A page layout the save adds.
#[derive(Debug)]
pub(crate) struct NewLayout {
    pub name: String,
    pub ops: Vec<Op>,
    pub unit: LenUnit,
}

/// What a save of a drawing with background pages does to `styles.xml` and to the pages' master page names.
#[derive(Debug, Default)]
pub(crate) struct BackPlan {
    pub masters: Vec<NewMaster>,
    pub layouts: Vec<NewLayout>,
    /// The master pages taken out, by place among the styles part's, ascending: those written again and those no longer needed.
    pub removed: Vec<usize>,
    /// Those of them that are gone for good, whose pictures and styles go with them.
    pub gone: Vec<usize>,
    /// A master page that is to name another page layout.
    pub relayout: Vec<(usize, String)>,
    /// A page layout edited where it is.
    pub layout_ops: Vec<(String, Vec<Op>, LenUnit)>,
    /// The master page a `draw:page` of the file names after the save, by its place in the content part's scan.
    pub pages: Vec<(usize, String)>,
    /// The master page each page the model added names, by its place in the model.
    pub added: HashMap<usize, String>,
    /// The places in the model of the foreground pages the plan places.
    pub handled: HashSet<usize>,
    /// The places in the model of the pages of the file that name another master page after the save.
    pub repointed: HashSet<usize>,
    /// The page layouts a master page named before the save and no master page names after it: they are taken out.
    pub dead_layouts: Vec<String>,
    /// What DiaCraft's document file says of the master pages.
    pub entries: Entries,
}

impl BackPlan {
    pub(crate) fn any(&self) -> bool {
        !self.masters.is_empty()
            || !self.layouts.is_empty()
            || !self.removed.is_empty()
            || !self.relayout.is_empty()
            || !self.dead_layouts.is_empty()
            || !self.layout_ops.is_empty()
            || !self.pages.is_empty()
    }
}

/// What DiaCraft's document file says of the master pages of the drawing as the save leaves it (item 4).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Entries {
    /// For each background page, by its place in the model: the name of its master page and of the master page of its own background page.
    pub backgrounds: HashMap<usize, (String, Option<String>)>,
    /// Each copy of a master page: its name and the name of the master page it is a copy of.
    pub copies: Vec<(String, String)>,
    /// For each page on a master page of a background page or a copy of one, by its place in the model: where the markup takes its margins and orientation from, which may not be the page's own
    /// (Q33B (b)).
    pub papers: HashMap<usize, Paper>,
}

/// Where the layout of the master page a page names has its margins and orientation from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Paper {
    /// The page of the model at this place, whose cells the layout is written from.
    Model(usize),
    /// The page of the file at this place, which names the same master page: its markup says what the layout holds.
    Held(usize),
}

/// The layout cells of the page `sheet`; `None` when the sheet gives no width and height.
pub(crate) fn layout_of(sheet: &Sheet) -> Option<LayoutSize> {
    let number = |name: &str| sheet.cell(name).and_then(|c| c.value.as_ref()?.number()).filter(|n| n.is_finite());
    Some(LayoutSize {
        width: number("PageWidth")?,
        height: number("PageHeight")?,
        margins: [number("PageLeftMargin"), number("PageRightMargin"), number("PageTopMargin"), number("PageBottomMargin")],
        orientation: number("PrintPageOrientation").and_then(|n| {
            if n == 1.0 {
                Some(1)
            } else if n == 2.0 {
                Some(2)
            } else {
                None
            }
        }),
    })
}

/// Two lengths that are one.
fn near(x: f64, y: f64) -> bool {
    (x - y).abs() <= 1e-9 * x.abs().max(y.abs()).max(1.0)
}

/// **Q33B (b), the one place** (the owner's ruling of 2026-12-05): whether pages of the layouts `a` and `b` are of one size, which is their width and height alone. A page of one size with its
/// background page names that page's master page, and pages of one size share one copy of it; the margins and the orientation of a page whose master page has others are in DiaCraft's data, and
/// another program shows the master page's.
fn one_size(a: &LayoutSize, b: &LayoutSize) -> bool {
    near(a.width, b.width) && near(a.height, b.height)
}

/// Whether two layouts are one: the same size, margins and orientation. What a page layout of the file or a master page with no shapes is taken again for.
pub(crate) fn same_layout(a: &LayoutSize, b: &LayoutSize) -> bool {
    one_size(a, b)
        && a.margins.iter().zip(&b.margins).all(|(x, y)| match (x, y) {
            (Some(x), Some(y)) => near(*x, *y),
            (None, None) => true,
            _ => false,
        })
        && a.orientation == b.orientation
}

/// Refuses a drawing in which a page's `BackPage` names no page, a page that is not a background page, or the page itself: such a value has no place in an `.odg`, and
/// it is not dropped without a word.
pub(super) fn check_back_pages(doc: &Document, work: &mut WriteWork) -> Result<(), WriteError> {
    let pages = doc.pages.len();
    work.charge_steps(pages.saturating_mul(2))?;
    let mut backgrounds = HashSet::new();
    backgrounds.try_reserve(pages).map_err(|_| WriteError::Limit { what: "memory for the pages of the drawing", max: pages as u64 })?;
    backgrounds.extend(doc.pages.iter().filter(|p| p.background).map(|p| p.id));
    for page in doc.pages.iter() {
        if page.back_page.is_some_and(|back| back == page.id || !backgrounds.contains(&back)) {
            return Err(WriteError::Unsupported(WORDS_BACK_NOWHERE));
        }
    }
    Ok(())
}

/// A master page with no shapes: no background page, no copy.
pub(super) fn is_blank(m: &MasterInfo) -> bool {
    !m.shapes && m.page.is_none() && m.copy_of.is_none()
}

/// What the plan is made from: the drawing as the save is given it (its pages in the order a file reads them, [`super::structure::file_order`]), what the comparison found, the file's index
/// and master pages as the file reads now, and the scan of the content part.
pub(super) struct Inputs<'a> {
    pub doc: &'a Document,
    pub diff: &'a Diff,
    pub held: &'a ShapeIndex,
    pub masters: &'a [MasterInfo],
    pub content: &'a Scan,
}

/// A copy of a master page the plan makes for a size: the background page's place, the size, the copy's name, and the place of the page whose layout it was made for.
type CopyMade = (usize, LayoutSize, String, usize);

struct Planner<'a, 'w> {
    i: &'w Inputs<'a>,
    namer: &'a mut Names,
    work: &'w mut WriteWork,
    limits: &'w Limits,
    /// The place in the model of each page `ID`.
    place_of: HashMap<u32, usize>,
    /// The master pages of the file by name, the first of a name.
    by_name: HashMap<&'a str, usize>,
    /// The names of the master pages the file keeps and the ones the plan makes.
    taken: HashSet<String>,
    removed: BTreeSet<usize>,
    gone: BTreeSet<usize>,
    /// The layouts a master page of the file keeps or the plan makes, with their cells.
    layouts: Vec<(LayoutSize, String)>,
    /// The name each background page (by place) has after the save.
    names: HashMap<usize, String>,
    /// The master pages the plan makes for a background page at a layout other than its own: (place of the background page, layout, name).
    copies: Vec<CopyMade>,
    /// The master pages with no shapes the plan makes.
    blanks: Vec<(LayoutSize, String)>,
    /// The next free number for a copy of each name.
    next_number: HashMap<String, u64>,
    out: BackPlan,
}

/// Plans what a save does to the master pages of a drawing with background pages ([module documentation](self)). `users` counts the pages of the file that name each master page by name, the
/// pages the save takes away already out, and is brought to what it is after the save.
pub(super) fn plan<'a>(
    i: &Inputs<'a>,
    users: &mut HashMap<String, usize>,
    namer: &mut Names,
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<BackPlan, WriteError> {
    let pages = i.doc.pages.len();
    let mut place_of = HashMap::new();
    place_of.try_reserve(pages).map_err(|_| WriteError::Limit { what: "memory for the pages of the drawing", max: pages as u64 })?;
    for (at, page) in i.doc.pages.iter().enumerate() {
        place_of.entry(page.id).or_insert(at);
    }
    let masters: &'a [MasterInfo] = i.masters;
    let mut by_name: HashMap<&'a str, usize> = HashMap::new();
    for (m, info) in masters.iter().enumerate() {
        by_name.entry(info.name.as_str()).or_insert(m);
    }
    work.charge_steps(pages.saturating_add(i.masters.len()))?;
    let taken = i.masters.iter().map(|m| m.name.clone()).collect();
    let layouts = i.masters.iter().filter_map(|m| Some((m.size.clone()?, m.layout.clone()?))).collect();
    let mut p = Planner {
        i,
        namer,
        work,
        limits,
        place_of,
        by_name,
        taken,
        removed: BTreeSet::new(),
        gone: BTreeSet::new(),
        layouts,
        names: HashMap::new(),
        copies: Vec::new(),
        blanks: Vec::new(),
        next_number: HashMap::new(),
        out: BackPlan::default(),
    };
    p.run(users)?;
    Ok(p.out)
}

impl Planner<'_, '_> {
    fn page(&self, at: usize) -> Result<&Arc<Page>, WriteError> {
        self.i.doc.pages.get(at).ok_or(WriteError::Mismatch("a page the plan names is not in the drawing"))
    }

    /// The place in the model of the background page the page at `at` names, when it names one that is a background page.
    fn target(&self, at: usize) -> Option<usize> {
        let id = self.i.doc.pages.get(at)?.back_page?;
        let t = *self.place_of.get(&id)?;
        self.i.doc.pages.get(t).filter(|page| page.background && t != at).map(|_| t)
    }

    /// The master page of the file the background page at `at` is read from.
    fn held_master(&self, at: usize) -> Option<usize> {
        let h = self.i.diff.structure.matched.get(at).copied().flatten()?;
        match self.i.held.page(h)?.source {
            PageSource::MasterPage(m) => Some(m),
            PageSource::Page(_) => None,
        }
    }

    /// The place in the content part's scan of the foreground page at `at`.
    fn content_place(&self, at: usize) -> Option<usize> {
        let h = self.i.diff.structure.matched.get(at).copied().flatten()?;
        match self.i.held.page(h)?.source {
            PageSource::Page(k) => Some(k),
            PageSource::MasterPage(_) => None,
        }
    }

    /// The master page the foreground page at `at` names in the file.
    fn current_master(&self, at: usize) -> Option<usize> {
        let name = self.i.content.pages.get(self.content_place(at)?)?.master.as_deref()?;
        self.by_name.get(name).copied()
    }

    /// The master page of the file of the background page the page at `at` is read with.
    fn base_back(&self, at: usize) -> Option<usize> {
        let current = self.current_master(at)?;
        let own = self.i.masters.get(current)?.copy_of.unwrap_or(current);
        self.i.masters.get(own).filter(|m| m.page.is_some()).map(|_| own)
    }

    fn back_changed(&self, at: usize) -> bool {
        match (self.target(at), self.base_back(at)) {
            (None, None) => false,
            (Some(t), Some(b)) => self.held_master(t) != Some(b),
            _ => true,
        }
    }

    /// Whether the background page at `at` changed the shapes it holds (what a copy of its master page paints).
    fn shapes_changed(&self, at: usize) -> bool {
        self.i.diff.pages.get(at).is_some_and(|p| {
            !p.shapes.is_empty()
                || !p.deleted.is_empty()
                || !p.levels.is_empty()
                || !p.new.is_empty()
                || !p.glue.is_empty()
                || !p.faces.is_empty()
                || p.regroup.is_some()
        })
    }

    fn resized(&self, at: usize) -> bool {
        self.i.diff.pages.get(at).is_some_and(|p| p.size.is_some())
    }

    fn name_of(&self, at: usize) -> Result<String, WriteError> {
        self.names.get(&at).cloned().ok_or(WriteError::Mismatch("a background page with no master page"))
    }

    fn size(&self, at: usize) -> Result<LayoutSize, WriteError> {
        layout_of(&self.page(at)?.sheet).ok_or(WriteError::Unsupported(WORDS_BACK_SIZE))
    }

    /// A name no master page has: `base`, or `base_n` with the lowest free number from 2.
    fn unique(&mut self, base: &str) -> Result<String, WriteError> {
        if self.taken.insert(base.to_owned()) {
            return Ok(base.to_owned());
        }
        let mut n = self.next_number.get(base).copied().unwrap_or(2);
        loop {
            self.work.master_name_tries += 1;
            self.work.charge_steps(1)?;
            let name = format!("{base}_{n}");
            n = n.saturating_add(1);
            if self.taken.insert(name.clone()) {
                self.next_number.insert(base.to_owned(), n);
                return Ok(name);
            }
        }
    }

    /// The name of a new master page of the background page at `at`: the one its data says it had, else the one its `Name` makes.
    fn wanted_name(&self, at: usize) -> Result<String, WriteError> {
        let page = self.page(at)?;
        let held = page.ext.get().and_then(|d| d.odf.master_page.as_deref()).filter(|n| crate::write::kept::is_ncname(n));
        let made = match held {
            Some(name) => name.to_owned(),
            None => super::newstyles::style_name(&page.name),
        };
        Ok(if made.is_empty() { "Background".to_owned() } else { made })
    }

    /// The page layout of `size`: one a master page keeps or the plan makes, else a new one whose cells are `sheet`'s.
    fn layout_for(&mut self, size: &LayoutSize, page: &Page) -> Result<String, WriteError> {
        self.work.charge_steps(self.layouts.len())?;
        if let Some((_, name)) = self.layouts.iter().find(|(s, _)| same_layout(s, size)) {
            return Ok(name.clone());
        }
        let mut changes = Vec::new();
        for name in PAGE_CELLS {
            let Some(cell) = page.sheet.cell(name) else { continue };
            let value = CellVal::of(cell).map_err(WriteError::Unsupported)?;
            if name == "PrintPageOrientation" && !matches!(value.number, Some(1.0) | Some(2.0)) {
                continue;
            }
            changes.push((name, Some(value)));
        }
        let ops = page_ops(&changes).map_err(WriteError::Unsupported)?;
        let name = self.namer.next(Fam::Layout);
        self.out.layouts.push(NewLayout { name: name.clone(), ops, unit: super::compare::page_unit(page) });
        self.layouts.push((size.clone(), name.clone()));
        Ok(name)
    }

    fn run(&mut self, users: &mut HashMap<String, usize>) -> Result<(), WriteError> {
        let doc = self.i.doc;
        let backgrounds: Vec<usize> = doc.pages.iter().enumerate().filter(|(_, p)| p.background).map(|(at, _)| at).collect();
        let held: HashSet<usize> = backgrounds.iter().filter_map(|&at| self.held_master(at)).collect();
        // The background pages the model took away: their master pages and the copies of them.
        for (m, info) in self.i.masters.iter().enumerate() {
            let gone_own = info.page.is_some() && !held.contains(&m);
            let gone_copy = info.copy_of.is_some_and(|o| self.i.masters.get(o).is_some_and(|o_info| o_info.page.is_some()) && !held.contains(&o));
            if gone_own || gone_copy {
                self.take_out(m, true);
            }
        }
        self.resize_in_place(&backgrounds)?;
        self.name_backgrounds(&backgrounds)?;
        let named = self.place_pages(users)?;
        self.copies_kept(&named)?;
        self.write_backgrounds(&backgrounds)?;
        self.entries(&backgrounds)?;
        self.out.removed = self.removed.iter().copied().collect();
        self.out.gone = self.gone.iter().copied().collect();
        Ok(())
    }

    /// Takes the master page `m` out; `gone` says its page is gone for good, and its name is free.
    fn take_out(&mut self, m: usize, gone: bool) {
        self.removed.insert(m);
        if gone {
            self.gone.insert(m);
            if let Some(info) = self.i.masters.get(m) {
                self.taken.remove(&info.name);
                self.layouts.retain(|(_, l)| {
                    Some(l.as_str()) != info.layout.as_deref()
                        || self.i.masters.iter().enumerate().any(|(o, i)| o != m && !self.gone.contains(&o) && i.layout == info.layout)
                });
            }
        }
    }

    /// A background page whose size was edited has its own layout edited, or, when another master page names the layout too, a new one.
    fn resize_in_place(&mut self, backgrounds: &[usize]) -> Result<(), WriteError> {
        for &at in backgrounds {
            let Some(m) = self.held_master(at) else { continue };
            if !self.resized(at) {
                continue;
            }
            let layout =
                self.i.masters.get(m).and_then(|i| i.layout.clone()).ok_or(WriteError::Unsupported("a master page that names no page layout"))?;
            let shared =
                self.i.masters.iter().enumerate().any(|(o, i)| o != m && !self.gone.contains(&o) && i.layout.as_deref() == Some(layout.as_str()));
            let size = self.size(at)?;
            let page = Arc::clone(self.page(at)?);
            if shared {
                let new = self.layout_for(&size, &page)?;
                self.out.relayout.push((m, new));
            } else {
                let changes = &self
                    .i
                    .diff
                    .pages
                    .get(at)
                    .and_then(|p| p.size.as_ref())
                    .ok_or(WriteError::Mismatch("a page plan for a page whose size was not edited"))?
                    .changes;
                let ops = page_ops(changes).map_err(WriteError::Unsupported)?;
                self.out.layout_ops.push((layout.clone(), ops, super::compare::page_unit(&page)));
                self.layouts.retain(|(_, l)| *l != layout);
                self.layouts.push((size, layout));
            }
        }
        Ok(())
    }

    /// The name each background page's master page has after the save: the file's, or one for a new page.
    fn name_backgrounds(&mut self, backgrounds: &[usize]) -> Result<(), WriteError> {
        for &at in backgrounds {
            if let Some(m) = self.held_master(at) {
                let name = self.i.masters.get(m).map(|i| i.name.clone()).ok_or(WriteError::Mismatch("a master page the file lacks"))?;
                self.names.insert(at, name);
            }
        }
        for &at in backgrounds {
            if self.held_master(at).is_some() {
                continue;
            }
            let wanted = self.wanted_name(at)?;
            self.reclaim(&wanted)?;
            let name = self.unique(&wanted)?;
            self.names.insert(at, name);
        }
        Ok(())
    }

    /// A master page with no shapes that only pages which move to a background page's master page name is taken out, and its name is free for the background page's own: a drawing read from an
    /// `.odg` keeps the name its master page had.
    fn reclaim(&mut self, wanted: &str) -> Result<(), WriteError> {
        let Some(&m) = self.by_name.get(wanted) else { return Ok(()) };
        if self.removed.contains(&m) || !self.i.masters.get(m).is_some_and(is_blank) {
            return Ok(());
        }
        self.work.charge_steps(self.i.doc.pages.len())?;
        let mut used = false;
        for at in 0..self.i.doc.pages.len() {
            if !self.page(at)?.background && self.current_master(at) == Some(m) {
                used = true;
                if self.target(at).is_none() {
                    return Ok(());
                }
            }
        }
        if used {
            self.take_out(m, true);
        }
        Ok(())
    }

    /// The master page each foreground page the plan places names after the save, by the page's place.
    fn place_pages(&mut self, users: &mut HashMap<String, usize>) -> Result<HashMap<usize, String>, WriteError> {
        let doc = self.i.doc;
        let mut named = HashMap::new();
        // A page of the file on each master page, by the master page's name, as the file is.
        let mut on: HashMap<&str, usize> = HashMap::new();
        for at in 0..doc.pages.len() {
            if let (Some(h), Some(m)) = (self.i.diff.structure.matched.get(at).copied().flatten(), self.current_master(at))
                && let Some(info) = self.i.masters.get(m)
            {
                on.entry(info.name.as_str()).or_insert(h);
            }
        }
        self.work.charge_steps(doc.pages.len())?;
        for (at, page) in doc.pages.iter().enumerate() {
            if page.background {
                continue;
            }
            self.work.charge_steps(1)?;
            let matched = self.i.diff.structure.matched.get(at).copied().flatten();
            let current = self.current_master(at);
            let (target, base) = (self.target(at), self.base_back(at));
            let has_back = current.is_some_and(|c| self.i.masters.get(c).is_some_and(|i| i.page.is_some() || i.copy_of.is_some()));
            if matched.is_some() && target.is_none() && base.is_none() && !has_back {
                continue;
            }
            self.out.handled.insert(at);
            let now = self.content_place(at).and_then(|k| self.i.content.pages.get(k)).and_then(|p| p.master.clone());
            let assign = matched.is_none()
                || self.resized(at)
                || self.back_changed(at)
                || current.is_some_and(|c| self.gone.contains(&c))
                || target.is_some_and(|t| self.held_master(t).is_none() || self.resized(t));
            let name = match (&now, assign) {
                (Some(now), false) => now.clone(),
                _ => {
                    let size = self.size(at)?;
                    match target {
                        Some(t) => {
                            let of_back = self.size(t)?;
                            if one_size(&size, &of_back) { self.name_of(t)? } else { self.copy_for(t, &size, at)? }
                        }
                        None => self.blank_for(&size, at, current)?,
                    }
                }
            };
            if let Some(now) = &now
                && let Some(count) = users.get_mut(now.as_str())
            {
                *count = count.saturating_sub(1);
            }
            *users.entry(name.clone()).or_insert(0) += 1;
            match (matched.and(self.content_place(at)), &now) {
                (Some(k), now) if now.as_deref() != Some(name.as_str()) => {
                    self.out.pages.push((k, name.clone()));
                    self.out.repointed.insert(at);
                }
                (Some(_), _) => {}
                (None, _) => {
                    self.out.added.insert(at, name.clone());
                }
            }
            // The layout of a master page of a background page, or of a copy, need not have the page's own margins and orientation: the document file is told whose it has.
            if let Some(t) = target {
                self.work.charge_steps(self.copies.len())?;
                let paper = if self.names.get(&t) == Some(&name) {
                    Some(Paper::Model(t))
                } else if let Some((.., made_for)) = self.copies.iter().find(|(_, _, copy, _)| *copy == name) {
                    Some(Paper::Model(*made_for))
                } else if now.as_deref() == Some(name.as_str()) {
                    matched.map(Paper::Held)
                } else {
                    on.get(name.as_str()).copied().map(Paper::Held)
                };
                if let Some(paper) = paper {
                    self.out.entries.papers.insert(at, paper);
                }
            }
            named.insert(at, name);
        }
        Ok(named)
    }

    /// **Q33** (a page of another size than its background page's): the master page of the background page at `t` made for the layout of the page at `at`: one the file has for it, or one the plan makes.
    fn copy_for(&mut self, t: usize, size: &LayoutSize, at: usize) -> Result<String, WriteError> {
        if let Some(m) = self.held_master(t) {
            self.work.charge_steps(self.i.masters.len())?;
            if let Some(found) = self
                .i
                .masters
                .iter()
                .enumerate()
                .find(|(c, i)| i.copy_of == Some(m) && !self.gone.contains(c) && i.size.as_ref().is_some_and(|s| one_size(s, size)))
            {
                return Ok(found.1.name.clone());
            }
        }
        if let Some((_, _, name, _)) = self.copies.iter().find(|(p, s, ..)| *p == t && one_size(s, size)) {
            return Ok(name.clone());
        }
        let own = self.name_of(t)?;
        // A copy's name is the background page's master page name followed by `_` and the lowest number from 2 that is free.
        self.taken.insert(own.clone());
        let name = self.unique(&own)?;
        self.copies.push((t, size.clone(), name.clone(), at));
        let page = Arc::clone(self.page(at)?);
        let layout = self.layout_for(size, &page)?;
        let display = format!("{} {}", self.page(t)?.name, name.rsplit_once('_').map_or("2", |(_, n)| n));
        let contents = Some(self.contents(t, size.height, &page, true)?);
        let style = self.style_of(self.held_master(t));
        let kept = self.kept_children(t)?;
        self.out.masters.push(NewMaster { name: name.clone(), display: Some(display), layout, style, page_at: None, contents, kept, before: None });
        Ok(name)
    }

    /// A master page with no shapes of the layout of the page at `at`: the page's own when it is one, one the file or the plan has, or a new one.
    fn blank_for(&mut self, size: &LayoutSize, at: usize, current: Option<usize>) -> Result<String, WriteError> {
        let fits = |p: &Planner<'_, '_>, m: usize| {
            !p.removed.contains(&m) && p.i.masters.get(m).is_some_and(|i| is_blank(i) && i.size.as_ref().is_some_and(|s| same_layout(s, size)))
        };
        if let Some(c) = current.filter(|&c| fits(self, c)) {
            return Ok(self.i.masters[c].name.clone());
        }
        self.work.charge_steps(self.i.masters.len())?;
        if let Some(m) = (0..self.i.masters.len()).find(|&m| fits(self, m)) {
            return Ok(self.i.masters[m].name.clone());
        }
        if let Some((_, name)) = self.blanks.iter().find(|(s, _)| same_layout(s, size)) {
            return Ok(name.clone());
        }
        let name = self.unique("Default")?;
        self.blanks.push((size.clone(), name.clone()));
        let page = Arc::clone(self.page(at)?);
        let layout = self.layout_for(size, &page)?;
        let style = self.style_of(None);
        self.out.masters.push(NewMaster {
            name: name.clone(),
            display: None,
            layout,
            style,
            page_at: None,
            contents: None,
            kept: Vec::new(),
            before: None,
        });
        Ok(name)
    }

    /// The drawing-page style a master page the plan makes names: that of the master page `of` it replaces, else the first of any master page.
    fn style_of(&self, of: Option<usize>) -> Option<String> {
        of.and_then(|m| self.i.masters.get(m)).and_then(|i| i.style.clone()).or_else(|| self.i.masters.iter().find_map(|i| i.style.clone()))
    }

    /// The copies of the master pages of background pages that the file has: those no page names are taken out, and those of a page that changed are written again.
    fn copies_kept(&mut self, named: &HashMap<usize, String>) -> Result<(), WriteError> {
        let wanted: HashSet<&str> = named.values().map(String::as_str).collect();
        for c in 0..self.i.masters.len() {
            let Some(info) = self.i.masters.get(c) else { break };
            let Some(of) = info.copy_of else { continue };
            if self.gone.contains(&c) {
                continue;
            }
            self.work.charge_steps(self.i.doc.pages.len())?;
            let own =
                (0..self.i.doc.pages.len()).find(|&at| self.i.doc.pages.get(at).is_some_and(|p| p.background) && self.held_master(at) == Some(of));
            let Some(own) = own else { continue };
            // A page the plan does not place still names its master page.
            let unplaced = (0..self.i.doc.pages.len()).any(|at| !named.contains_key(&at) && self.current_master(at) == Some(c));
            // A copy a page of the file named, which none names after the save, is taken out; one the file keeps unnamed stays as it is.
            self.work.charge_steps(self.i.content.pages.len())?;
            let named_before = self.i.content.pages.iter().any(|p| p.master.as_deref() == Some(info.name.as_str()));
            if !wanted.contains(info.name.as_str()) && !unplaced && named_before {
                self.take_out(c, true);
            } else if self.shapes_changed(own) {
                let (name, layout, size) = (info.name.clone(), info.layout.clone(), info.size.clone());
                let (Some(layout), Some(size)) = (layout, size) else {
                    return Err(WriteError::Unsupported("a master page that names no page layout"));
                };
                self.removed.insert(c);
                let page = self.sized_page(own, &size)?;
                let contents = Some(self.contents(own, size.height, &page, true)?);
                let style = self.style_of(Some(c));
                let kept = self.kept_children(own)?;
                let display = Some(format!("{} {}", self.page(own)?.name, name.rsplit_once('_').map_or("2", |(_, n)| n)));
                self.out.masters.push(NewMaster { name, display, layout, style, page_at: None, contents, kept, before: Some(c) });
            }
        }
        Ok(())
    }

    /// The background page at `at` with the size of `size` (what a copy made for a size has).
    fn sized_page(&self, at: usize, size: &LayoutSize) -> Result<Arc<Page>, WriteError> {
        let mut page = (**self.page(at)?).clone();
        set_number(&mut page, "PageWidth", size.width)?;
        set_number(&mut page, "PageHeight", size.height)?;
        Ok(Arc::new(page))
    }

    /// **Q34 (b)**: what a master page of the background page at `at`, `height` tall, holds: its own shapes alone (no copies of the shapes of the pages it is painted over, which the entry's `back`
    /// keeps for DiaCraft). `copy` says the master page is itself a copy, whose shapes take new ids.
    fn contents(&mut self, at: usize, height: f64, like: &Page, copy: bool) -> Result<PageDiff, WriteError> {
        self.as_new(at, height, like, copy)
    }

    /// The shapes of the background page at `at` as new shapes of a page `height` tall; with `strip` they hold none of the ids the file gave them.
    fn as_new(&mut self, at: usize, height: f64, like: &Page, strip: bool) -> Result<PageDiff, WriteError> {
        let mut page = (**self.page(at)?).clone();
        set_number(&mut page, "PageHeight", height)?;
        if let Some(width) = like.sheet.cell("PageWidth").cloned() {
            put_cell(&mut page, "PageWidth", width)?;
        }
        if strip {
            page.shapes = stripped(&page.shapes, 0, self.work)?;
        }
        super::compare::page_as_new(self.i.doc, at, &page, &self.i.diff.new_layers, self.limits, self.work)
    }

    /// The children of the master page the model keeps for the background page at `at` (`.odg` data of a page read from one).
    fn kept_children(&mut self, at: usize) -> Result<Vec<RawNode>, WriteError> {
        let page = self.page(at)?;
        let Some(odf) = page.ext.get().map(|d| &d.odf) else { return Ok(Vec::new()) };
        Ok(odf.kept.kept.iter().map(|placed| placed.node.clone()).collect())
    }

    /// The master pages of the new background pages.
    fn write_backgrounds(&mut self, backgrounds: &[usize]) -> Result<(), WriteError> {
        for (order, &at) in backgrounds.iter().enumerate() {
            if self.held_master(at).is_some() {
                continue;
            }
            let id = self.page(at)?.id;
            if self.i.doc.comments.iter().any(|c| c.page == id) {
                return Err(WriteError::Unsupported(WORDS_BACK_COMMENT));
            }
            let size = self.size(at)?;
            let page = Arc::clone(self.page(at)?);
            let layout = self.layout_for(&size, &page)?;
            let contents = Some(self.contents(at, size.height, &page, false)?);
            // A new page's master page goes before the next background page of the file after it, so that the file reads the background pages in the order the model has them.
            let before = backgrounds.iter().skip(order + 1).find_map(|&n| self.held_master(n));
            let name = self.name_of(at)?;
            let style = self.style_of(None);
            let kept = self.kept_children(at)?;
            self.out.masters.push(NewMaster { name, display: Some(page.name.to_string()), layout, style, page_at: Some(at), contents, kept, before });
        }
        Ok(())
    }

    fn entries(&mut self, backgrounds: &[usize]) -> Result<(), WriteError> {
        let mut entries = Entries { papers: std::mem::take(&mut self.out.entries.papers), ..Entries::default() };
        for &at in backgrounds {
            let back = match self.target(at) {
                Some(t) => Some(self.name_of(t)?),
                None => None,
            };
            entries.backgrounds.insert(at, (self.name_of(at)?, back));
        }
        for (c, info) in self.i.masters.iter().enumerate() {
            let Some(of) = info.copy_of else { continue };
            if !self.gone.contains(&c)
                && let Some(of) = self.i.masters.get(of)
            {
                entries.copies.push((info.name.clone(), of.name.clone()));
            }
        }
        for (t, _, name, _) in &self.copies {
            let own = self.name_of(*t)?;
            entries.copies.push((name.clone(), own));
        }
        self.out.entries = entries;
        Ok(())
    }
}

/// Puts `value` as the number of the cell `name` of `page`, keeping its unit.
fn set_number(page: &mut Page, name: &str, value: f64) -> Result<(), WriteError> {
    let mut cell = page.sheet.cell(name).cloned().unwrap_or_default();
    cell.value = Value::from_number(value);
    put_cell(page, name, cell)
}

/// Puts `cell` under `name` on the sheet of `page`.
fn put_cell(page: &mut Page, name: &str, cell: diacraft_doc::Cell) -> Result<(), WriteError> {
    let address = diacraft_doc::CellAddr::direct(name);
    Arc::make_mut(&mut page.sheet).set_cell(&address, cell).map_err(|_| WriteError::Mismatch("a page sheet that takes no cell"))?;
    Ok(())
}

/// The shapes without the ids an `.odg` read gave them, so that a copy of a shape is written with ids of its own.
fn stripped(shapes: &diacraft_doc::ShapeList, depth: usize, work: &mut WriteWork) -> Result<diacraft_doc::ShapeList, WriteError> {
    let mut out = diacraft_doc::ShapeList::new();
    for shape in shapes.iter() {
        work.charge_steps(1)?;
        let mut copy: Shape = (**shape).clone();
        if copy.ext.get().is_some() {
            let data = copy.ext.make_mut();
            let kept: Vec<(String, String)> = data
                .odf
                .kept
                .raw
                .iter()
                .filter(|(name, _)| !matches!(*name, "xml:id" | "draw:id" | "draw:text-style-name"))
                .map(|(k, v)| (k.to_owned(), v.to_owned()))
                .collect();
            data.odf.kept.raw = RawAttrs::from_pairs(kept);
            data.odf.style_name = None;
        }
        if depth < diacraft_doc::MAX_SHAPE_DEPTH && !copy.children.is_empty() {
            copy.children = stripped(&copy.children, depth + 1, work)?;
        }
        out.push(Arc::new(copy));
    }
    Ok(out)
}

// ------------------------------------------------------------------------------------------------------------------------------ writing

/// What writing the master pages of a plan leaves: for each background page written (by its place in the model), the entry of its shapes and what the check reads back of them.
#[derive(Default)]
pub(super) struct Wrote {
    pub pages: Vec<(usize, super::plan::Applied)>,
}

impl Editor<'_, '_> {
    /// Writes what the plan `back` says into `styles.xml`: the layouts edited and added, the master pages renamed to another layout, taken out and added.
    pub(super) fn write_backgrounds(
        &mut self,
        back: &BackPlan,
        masters: &[ScanPage],
        layouts: &[LayoutDef],
        master_styles: Option<&super::scan::CommonStyles>,
    ) -> Result<Wrote, WriteError> {
        let mut wrote = Wrote::default();
        if !back.any() {
            return Ok(wrote);
        }
        let layout_at: HashMap<&str, usize> = layouts.iter().enumerate().rev().map(|(i, l)| (l.name.as_str(), i)).collect();
        for (name, ops, unit) in &back.layout_ops {
            self.work.charge_steps(1)?;
            let layout = layout_at
                .get(name.as_str())
                .and_then(|i| layouts.get(*i))
                .ok_or(WriteError::Mismatch("a layout the plan names is not in the part"))?;
            let props = layout.props.ok_or(WriteError::Unsupported("a page layout with no properties element"))?;
            let mut tag = TagEdit::untracked(self.bytes, props.open, props.scope, self.work)?;
            let mut said = Vec::new();
            let mut ctx = Ctx { scopes: &mut self.scopes, work: &mut *self.work, limits: self.limits, unit: *unit };
            ctx.write_ops(&mut tag, &mut self.splicer, ops, &mut said)?;
        }
        if !back.layouts.is_empty() {
            // After the last layout the part has (one taken out ends where the new ones begin: the edits touch and share no byte).
            let last = layouts.iter().max_by_key(|l| l.end).ok_or(WriteError::Unsupported("a part with no page layout to put a new one by"))?;
            let scope = last.props.map(|p| p.scope).ok_or(WriteError::Unsupported("a page layout with no properties element"))?;
            for new in &back.layouts {
                self.work.charge_steps(1)?;
                let pfx = Pfx::of(&mut self.scopes, scope, self.work);
                let mut said = Vec::new();
                let attrs = Ctx { scopes: &mut self.scopes, work: &mut *self.work, limits: self.limits, unit: new.unit }
                    .attributes(&pfx, &new.ops, &mut said)?;
                let text = format!(
                    "<{0}:page-layout {0}:name=\"{1}\"{2}><{0}:page-layout-properties{attrs}/></{0}:page-layout>",
                    pfx.style,
                    escape_value(&new.name, b'"'),
                    pfx.declare
                );
                self.work.charge_copy(text.len(), self.limits)?;
                self.splicer.insert(last.end, text);
            }
        }
        for (at, layout) in &back.relayout {
            let master = masters.get(*at).ok_or(WriteError::Mismatch("a master page the plan names is not in the part"))?;
            let mut tag = TagEdit::untracked(self.bytes, master.open, master.scope, self.work)?;
            self.work.charge_attribute(self.limits)?;
            match tag.find(&mut self.scopes, Ns::Style, "page-layout-name", self.work) {
                Some(found) => tag.set(&mut self.splicer, found, layout)?,
                None => tag.add(&mut self.splicer, &mut self.scopes, self.work, Ns::Style, "page-layout-name", layout)?,
            }
        }
        let holder = master_styles.ok_or(WriteError::Unsupported("a styles.xml with no office:master-styles to put a master page in"))?;
        if holder.empty && !back.masters.is_empty() {
            return Err(WriteError::Unsupported("a styles.xml whose office:master-styles is empty"));
        }
        for new in &back.masters {
            let to = match new.before {
                Some(at) => masters.get(at).ok_or(WriteError::Mismatch("a master page the plan names is not in the part"))?.lead,
                None => holder.close_start,
            };
            self.write_master(new, to, holder.scope, &mut wrote)?;
        }
        for &at in &back.removed {
            let master = masters.get(at).ok_or(WriteError::Mismatch("a master page the plan takes out is not in the part"))?;
            self.splicer.remove(master.lead, master.end);
            if let Some(book) = self.book.as_mut() {
                book.unit_removed(master.lead, master.end, self.work);
            }
        }
        for name in &back.dead_layouts {
            self.work.charge_steps(1)?;
            let layout = layout_at
                .get(name.as_str())
                .and_then(|i| layouts.get(*i))
                .ok_or(WriteError::Mismatch("a layout the plan takes out is not in the part"))?;
            self.splicer.remove(layout.lead, layout.end);
        }
        Ok(wrote)
    }

    /// Writes the new master page `new` at `to`, in the scope of `office:master-styles`.
    fn write_master(&mut self, new: &NewMaster, to: usize, scope: u32, wrote: &mut Wrote) -> Result<(), WriteError> {
        self.work.charge_steps(1)?;
        let pfx = Pfx::of(&mut self.scopes, scope, self.work);
        let mut tag = format!("<{0}:master-page {0}:name=\"{1}\"", pfx.style, escape_value(&new.name, b'"'));
        if let Some(display) = &new.display {
            if has_bad_char(display) {
                return Err(WriteError::Unsupported(WORDS_XML_CHAR));
            }
            tag.push_str(&pfx.attr(Ns::Style, "display-name", display));
        }
        tag.push_str(&pfx.attr(Ns::Style, "page-layout-name", &new.layout));
        if let Some(style) = &new.style {
            tag.push_str(&pfx.attr(Ns::Draw, "style-name", style));
        }
        tag.push_str(&pfx.declare);
        tag.push('>');
        self.work.charge_copy(tag.len(), self.limits)?;
        self.splicer.insert(to, tag);
        // The master page has no element in the part: its shapes are put after the start tag, in the order the model has them.
        let page = ScanPage { open: (to, to), scope, ns: Some(Vec::new()), ..ScanPage::default() };
        for node in &new.kept {
            if let RawNode::Element(el) = node {
                match self.kept_element(el, &page, &pfx)? {
                    Some((text, _)) => self.splicer.insert(to, text),
                    None => self.notes.push(crate::SaveNote::DocumentDataUnwritten { definitions: 0, layers: 0, styles: 0, containers: 1 }),
                }
            }
        }
        if let Some(diff) = &new.contents {
            let held = PageShapes::new(diff.source);
            let done = super::plan::apply_page(self, &page, diff, &held)?;
            // New connectors take ids above the largest the part holds, and the next master page's go on from there.
            self.max_id = self.max_id.saturating_add(diff.new_connects.len() as u64);
            if let Some(at) = new.page_at {
                wrote.pages.push((at, done));
            }
        }
        self.splicer.insert(to, format!("</{}:master-page>", pfx.style));
        Ok(())
    }
}
