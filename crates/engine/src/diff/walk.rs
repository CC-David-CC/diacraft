//! The walk of two drawings: pages, the shapes on them, masters, styles and the drawing's own data.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;

use diacraft_doc::{Comment, Connect, Document, MAX_SHAPE_DEPTH, Master, Owner, Page, PartRole, Row, Shape, ShapeList, ShapeRef, SheetRef};
use diacraft_units::Unit;

use super::sheets::{CellChange, Mode, SheetCtx, gather};
use super::show::{HEAD_CHARS, VALUE_CHARS, label, plain, sentence, text_of};
use super::{Item, Kind, Mark, MarkStyle, OtherAt, PageRef, ShapeFacts, Side, Walk};
use crate::check::meter::Stop;

/// The kinds a shape is told in, in the order of the table.
const SHAPE_KINDS: [Kind; 20] = [
    Kind::Moved,
    Kind::Resized,
    Kind::Rotated,
    Kind::Flipped,
    Kind::Text,
    Kind::TextFormat,
    Kind::Format,
    Kind::Geometry,
    Kind::Data,
    Kind::User,
    Kind::Connections,
    Kind::Hyperlinks,
    Kind::Layers,
    Kind::Master,
    Kind::Order,
    Kind::Protection,
    Kind::Comments,
    Kind::Other,
    Kind::Pictures,
    Kind::Formula,
];

/// The most layers a page's list is read for.
const MOST_LAYERS: usize = 4_096;

/// The custom properties a program writes into a file of its own accord (the build that saved it, its unit system, a request to recalculate): the file's bookkeeping, which is no
/// change.
const BOOKKEEPING_PROPS: [&str; 5] = ["BuildNumberCreated", "BuildNumberEdited", "IsMetric", "RecalcDocument", "TimeEdited"];

/// Whether a custom property is the file's bookkeeping.
fn is_bookkeeping(name: &str) -> bool {
    BOOKKEEPING_PROPS.iter().any(|b| b.eq_ignore_ascii_case(name.trim()))
}

/// One end of a glue, told in the newer drawing's numbers: the shape on the other end, as a pair, or as one only a drawing holds.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum End {
    Pair(u32),
    OldOnly(u32),
    NewOnly(u32),
}

/// A glue of one shape: whether the shape is the one that glues (`from`), its cell, the shape on the other end and that shape's cell.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Glue {
    from: bool,
    cell: String,
    other: End,
    other_cell: String,
}

/// A pair of shapes the walk found, or a shape only one drawing holds, and the members of a pair of groups.
pub(super) struct Node<'d> {
    pub(super) old: Option<(usize, &'d Arc<Shape>)>,
    pub(super) new: Option<(usize, &'d Arc<Shape>)>,
    kids: Vec<Node<'d>>,
    /// The shape's place among its paired siblings in the older and in the newer drawing, when it is not where the rest keep their order (`order`).
    moved: Option<(usize, usize)>,
}

/// What the walk of one page (or master) keeps while it goes.
pub(super) struct PageCx<'d> {
    /// The page, in this drawing.
    pub(super) page: Option<PageRef>,
    /// The page, in the other drawing: where a shape only it holds is told.
    pub(super) other_page: Option<PageRef>,
    pub(super) unit: Unit,
    pub(super) owner: (Owner, Owner),
    /// The older drawing's shape `ID`s paired with the newer's.
    pub(super) ids: HashMap<u32, u32>,
    pub(super) paired_new: HashSet<u32>,
    pub(super) old_by_id: HashMap<u32, &'d Arc<Shape>>,
    pub(super) new_by_id: HashMap<u32, &'d Arc<Shape>>,
    pub(super) old_glue: HashMap<u32, Vec<&'d Connect>>,
    pub(super) new_glue: HashMap<u32, Vec<&'d Connect>>,
    pub(super) layers: (Vec<String>, Vec<String>),
    /// The page `ID`s the comments on the shapes are on, in the older and in the newer drawing.
    pub(super) comment_pages: (u32, u32),
    /// Where the shape being told is in this drawing (the places of the shapes from the top of the page down), for the outline of its items.
    pub(super) here: RefCell<Vec<u32>>,
}

/// The members of a list that are in the longest run that keeps its order: `seq` is the newer places of the shapes in the older order; the answer says, for each, whether it is in the run.
pub(super) fn longest_increasing(seq: &[usize]) -> Vec<bool> {
    let mut tails: Vec<usize> = Vec::new();
    let mut prev: Vec<Option<usize>> = vec![None; seq.len()];
    for (at, value) in seq.iter().enumerate() {
        let place = tails.partition_point(|t| seq.get(*t).is_some_and(|v| v < value));
        if let Some(slot) = prev.get_mut(at) {
            *slot = place.checked_sub(1).and_then(|p| tails.get(p).copied());
        }
        if place == tails.len() {
            tails.push(at);
        } else if let Some(slot) = tails.get_mut(place) {
            *slot = at;
        }
    }
    let mut keep = vec![false; seq.len()];
    let mut at = tails.last().copied();
    while let Some(i) = at {
        if let Some(slot) = keep.get_mut(i) {
            *slot = true;
        }
        at = prev.get(i).copied().flatten();
    }
    keep
}

fn unique_of(shape: &Shape) -> Option<&str> {
    shape.raw.get("UniqueID").filter(|u| !u.is_empty())
}

/// The names of a page's layers by their place, from the page sheet's `Layer` section.
fn layer_names(page: &Page) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let Some(section) = page.sheet.sections.iter().find(|s| !s.del && s.name.as_str() == "Layer") else { return out };
    for (position, row) in section.rows.iter().enumerate().take(MOST_LAYERS) {
        if row.del {
            continue;
        }
        let at = usize::try_from(row.ix.unwrap_or(0)).ok().filter(|_| row.ix.is_some()).unwrap_or(position).min(MOST_LAYERS);
        let name = row.cells.get("Name").and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned()).unwrap_or_default();
        while out.len() <= at {
            out.push(String::new());
        }
        if let Some(slot) = out.get_mut(at) {
            *slot = name;
        }
    }
    out
}

/// The `UniqueID` a master carries, if it has one.
fn unique_master(master: &Master) -> Option<&str> {
    master.unique_id.as_deref().filter(|u| !u.is_empty())
}

/// The name a master is told by.
fn master_name(master: &Master) -> String {
    master.name_u.as_deref().or(master.name.as_deref()).unwrap_or("").to_owned()
}

fn page_ref(page: &Page) -> PageRef {
    PageRef { id: page.id, name: page.name.to_string() }
}

impl<'d> Walk<'d> {
    /// The drawing on view.
    fn this_side(&self) -> &Side<'d> {
        if self.req.this_is_newer { &self.new } else { &self.old }
    }

    /// The measurement unit of a page of the drawing on view: the unit of its `DrawingScale`; the inch for a cell with none.
    fn page_unit(&self, page: u32) -> Unit {
        let side = self.this_side();
        let unit = side
            .resolver
            .resolve(&SheetRef::Page(page), &diacraft_doc::CellAddr::direct("DrawingScale"))
            .and_then(|found| found.value.cell.or(found.formula.cell).and_then(|c| c.unit.as_deref().map(str::to_owned)))
            .unwrap_or_default();
        crate::lengths::page_unit(&unit)
    }

    // ------------------------------------------------------------------------------------------------------------------------ the whole

    /// The comparison: the pages of this drawing in order, the pages only the other holds, then what belongs to the drawing.
    pub(crate) fn run(&self) -> Result<(), Stop> {
        let (old, new) = (self.old.doc, self.new.doc);
        self.step(old.pages.len().saturating_add(new.pages.len()))?;
        let (old_to_new, new_to_old) = self.pair_pages();
        let order = self.page_order(&old_to_new);
        let (this_pages, other_pages) = if self.req.this_is_newer { (&new.pages, &old.pages) } else { (&old.pages, &new.pages) };
        let (this_map, other_map) = if self.req.this_is_newer { (&new_to_old, &old_to_new) } else { (&old_to_new, &new_to_old) };
        let wanted: Option<HashSet<u32>> = self.req.pages.as_ref().map(|pages| pages.iter().copied().collect());
        let asked = |id: u32| wanted.as_ref().is_none_or(|set| set.contains(&id));
        for (at, page) in this_pages.iter().enumerate() {
            if !asked(page.id) {
                continue;
            }
            match this_map.get(at).copied().flatten() {
                Some(partner) => {
                    let (oi, ni) = if self.req.this_is_newer { (partner, at) } else { (at, partner) };
                    self.page_pair(oi, ni, order.contains(&oi))?;
                }
                None => self.lone_page(page, true),
            }
        }
        // The pages only the other drawing holds follow, in its order; a call that names pages asks for no others.
        if self.req.pages.is_none() {
            for (at, page) in other_pages.iter().enumerate() {
                if other_map.get(at).copied().flatten().is_none() {
                    self.lone_page(page, false);
                }
            }
        }
        if self.req.pages.is_none() {
            self.masters()?;
            self.styles()?;
            self.properties()?;
            self.macros_and_objects()?;
        }
        Ok(())
    }

    // ------------------------------------------------------------------------------------------------------------------------ pages

    /// Pages paired: foreground with foreground and background with background, by `ID`, then by name without regard to case, then by place among those left.
    pub(super) fn pair_pages(&self) -> (Vec<Option<usize>>, Vec<Option<usize>>) {
        let (old, new) = (&self.old.doc.pages, &self.new.doc.pages);
        let mut o2n: Vec<Option<usize>> = vec![None; old.len()];
        let mut n2o: Vec<Option<usize>> = vec![None; new.len()];
        for background in [false, true] {
            let olds: Vec<usize> = (0..old.len()).filter(|i| old.get(*i).is_some_and(|p| p.background == background)).collect();
            let news: Vec<usize> = (0..new.len()).filter(|i| new.get(*i).is_some_and(|p| p.background == background)).collect();
            for pass in 0..2 {
                let key = |page: &Page| -> String { if pass == 0 { page.id.to_string() } else { page.name.to_lowercase() } };
                let mut queues: HashMap<String, VecDeque<usize>> = HashMap::new();
                let left_new: Vec<usize> = news.iter().copied().filter(|n| n2o.get(*n).copied().flatten().is_none()).collect();
                for n in left_new {
                    if let Some(page) = new.get(n) {
                        queues.entry(key(page)).or_default().push_back(n);
                    }
                }
                let left_old: Vec<usize> = olds.iter().copied().filter(|o| o2n.get(*o).copied().flatten().is_none()).collect();
                for o in left_old {
                    let Some(page) = old.get(o) else { continue };
                    if let Some(n) = queues.get_mut(&key(page)).and_then(VecDeque::pop_front) {
                        if let Some(slot) = o2n.get_mut(o) {
                            *slot = Some(n);
                        }
                        if let Some(slot) = n2o.get_mut(n) {
                            *slot = Some(o);
                        }
                    }
                }
            }
            // By place among those left.
            let left_old: Vec<usize> = olds.iter().copied().filter(|o| o2n.get(*o).copied().flatten().is_none()).collect();
            let left_new: Vec<usize> = news.iter().copied().filter(|n| n2o.get(*n).copied().flatten().is_none()).collect();
            for (o, n) in left_old.into_iter().zip(left_new) {
                if let Some(slot) = o2n.get_mut(o) {
                    *slot = Some(n);
                }
                if let Some(slot) = n2o.get_mut(n) {
                    *slot = Some(o);
                }
            }
        }
        (o2n, n2o)
    }

    /// The older pages (by place in the older drawing) that are paired and are not where the rest keep their order.
    fn page_order(&self, old_to_new: &[Option<usize>]) -> HashSet<usize> {
        let paired: Vec<(usize, usize)> = old_to_new.iter().enumerate().filter_map(|(o, n)| n.map(|n| (o, n))).collect();
        // Rank the newer places among the paired, so that a page added or removed moves none of the others.
        let mut by_new: Vec<usize> = paired.iter().map(|(_, n)| *n).collect();
        by_new.sort_unstable();
        let rank = |n: usize| by_new.partition_point(|x| *x < n);
        let seq: Vec<usize> = paired.iter().map(|(_, n)| rank(*n)).collect();
        let keep = longest_increasing(&seq);
        paired.iter().zip(keep).filter(|(_, kept)| !kept).map(|((o, _), _)| *o).collect()
    }

    /// A page only one drawing holds: added or removed, by which is the newer.
    fn lone_page(&self, page: &Arc<Page>, in_this: bool) {
        let is_new = in_this == self.req.this_is_newer;
        let kind = if is_new { Kind::PageAdded } else { Kind::PageRemoved };
        self.emit(kind, || {
            let name = page.name.to_string();
            Item {
                kind,
                words: sentence(&format!("Page {name}"), kind.words(), None, None, None),
                page: Some(page_ref(page)),
                shape: None,
                other: (!in_this).then_some(OtherAt { page: page.id, shape: None }),
                item: None,
                was: None,
                now: None,
                mark: None,
            }
        });
    }

    /// A page the two drawings both hold: its name and place, its setup, its comments, its shapes and its layers.
    fn page_pair(&self, oi: usize, ni: usize, order_moved: bool) -> Result<(), Stop> {
        let (Some(op), Some(np)) = (self.old.doc.pages.get(oi), self.new.doc.pages.get(ni)) else { return Ok(()) };
        let this = if self.req.this_is_newer { np } else { op };
        let other = if self.req.this_is_newer { op } else { np };
        let subject = format!("Page {}", this.name);
        let page = Some(page_ref(this));
        let unit = self.page_unit(this.id);
        let page_item = |kind: Kind, item: Option<String>, was: Option<String>, now: Option<String>| Item {
            kind,
            words: sentence(&subject, kind.words(), item.as_deref(), was.as_deref(), now.as_deref()),
            page: page.clone(),
            shape: None,
            other: None,
            item,
            was,
            now,
            mark: None,
        };
        if op.name != np.name {
            self.emit(Kind::PageRenamed, || {
                page_item(Kind::PageRenamed, Some("Name".to_owned()), Some(plain(&op.name, VALUE_CHARS)), Some(plain(&np.name, VALUE_CHARS)))
            });
        }
        if order_moved {
            self.emit(Kind::PageOrder, || {
                page_item(Kind::PageOrder, Some("Place".to_owned()), Some((oi + 1).to_string()), Some((ni + 1).to_string()))
            });
        }
        // The page sheet: size, scale, orientation and the rest of its cells, and the background page it is given.
        let ctx = SheetCtx { mode: Mode::PageSheet, unit, layers: None };
        let sheets = (SheetRef::Page(op.id), SheetRef::Page(np.id));
        let mut changes = self.sheet_changes(&ctx, &sheets, &op.sheet, &np.sheet)?;
        let back = |doc: &Document, page: &Page| page.back_page.and_then(|id| doc.page(id)).map(|p| p.name.to_string());
        let (was_back, now_back) = (back(self.old.doc, op), back(self.new.doc, np));
        if was_back != now_back {
            changes.push(CellChange { kind: Kind::PageSetup, name: "Background page".to_owned(), was: was_back, now: now_back, row: None });
        }
        for (item, was, now) in gather(&changes, Kind::PageSetup) {
            self.emit(Kind::PageSetup, || page_item(Kind::PageSetup, Some(item), was, now));
        }
        for (item, was, now) in gather(&changes, Kind::Formula) {
            self.emit(Kind::Formula, || page_item(Kind::Formula, Some(item), was, now));
        }
        // The comments on the page itself.
        self.comment_items(&page_item, (op.id, None), (np.id, None))?;
        // The shapes.
        let mut cx = self.page_cx(Some(page_ref(this)), Some(page_ref(other)), unit, (Owner::Page(op.id), Owner::Page(np.id)), (op.id, np.id));
        cx.layers = (layer_names(op), layer_names(np));
        self.shape_lists(&mut cx, &op.shapes, &np.shapes, op.connects.iter().collect(), np.connects.iter().collect())?;
        self.layer_items(&page_item, op, np)?;
        Ok(())
    }

    /// The state of the walk of a page or a master, before its shapes.
    pub(super) fn page_cx(
        &self,
        page: Option<PageRef>,
        other_page: Option<PageRef>,
        unit: Unit,
        owner: (Owner, Owner),
        comment_pages: (u32, u32),
    ) -> PageCx<'d> {
        PageCx {
            page,
            other_page,
            unit,
            owner,
            ids: HashMap::new(),
            paired_new: HashSet::new(),
            old_by_id: HashMap::new(),
            new_by_id: HashMap::new(),
            old_glue: HashMap::new(),
            new_glue: HashMap::new(),
            layers: (Vec::new(), Vec::new()),
            comment_pages,
            here: RefCell::new(Vec::new()),
        }
    }

    /// The layers of a page, paired by name: one that only one side holds, and one whose cells differ.
    fn layer_items(
        &self,
        page_item: &dyn Fn(Kind, Option<String>, Option<String>, Option<String>) -> Item,
        op: &'d Page,
        np: &'d Page,
    ) -> Result<(), Stop> {
        let rows = |page: &'d Page| -> Vec<&'d Arc<Row>> {
            page.sheet
                .sections
                .iter()
                .find(|s| !s.del && s.name.as_str() == "Layer")
                .map(|s| s.rows.iter().filter(|r| !r.del).collect())
                .unwrap_or_default()
        };
        let (old_rows, new_rows) = (rows(op), rows(np));
        self.step(old_rows.len().saturating_add(new_rows.len()))?;
        let name_of = |row: &Row| row.cells.get("Name").and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned()).unwrap_or_default();
        let mut by_name: HashMap<String, VecDeque<usize>> = HashMap::new();
        for (at, row) in new_rows.iter().enumerate() {
            by_name.entry(name_of(row)).or_default().push_back(at);
        }
        let mut taken = vec![false; new_rows.len()];
        let sheets = (SheetRef::Page(op.id), SheetRef::Page(np.id));
        let unit = self.page_unit(if self.req.this_is_newer { np.id } else { op.id });
        let ctx = SheetCtx { mode: Mode::Layer, unit, layers: None };
        for row in &old_rows {
            let name = name_of(row);
            match by_name.get_mut(&name).and_then(VecDeque::pop_front).and_then(|at| new_rows.get(at).map(|r| (at, r))) {
                None => self.emit(Kind::LayerList, || page_item(Kind::LayerList, Some(format!("Layer {name}")), Some("present".to_owned()), None)),
                Some((at, found)) => {
                    if let Some(slot) = taken.get_mut(at) {
                        *slot = true;
                    }
                    let mut changes = Vec::new();
                    self.layer_row_changes(&ctx, &sheets, row, found, &mut changes)?;
                    if !changes.is_empty() {
                        let names: Vec<String> = changes.iter().map(|c| c.name.clone()).collect();
                        self.emit(Kind::LayerList, || {
                            page_item(Kind::LayerList, Some(format!("Layer {name}: {}", super::show::listed(&names))), None, None)
                        });
                    }
                }
            }
        }
        for (at, row) in new_rows.iter().enumerate() {
            if !taken.get(at).copied().unwrap_or(false) {
                let name = name_of(row);
                self.emit(Kind::LayerList, || page_item(Kind::LayerList, Some(format!("Layer {name}")), None, Some("present".to_owned())));
            }
        }
        Ok(())
    }

    // ------------------------------------------------------------------------------------------------------------------------ shapes

    /// The shapes of two lists (a page's or a master's) paired, and every change in them told.
    fn shape_lists(
        &self,
        cx: &mut PageCx<'d>,
        old: &'d ShapeList,
        new: &'d ShapeList,
        old_connects: Vec<&'d Connect>,
        new_connects: Vec<&'d Connect>,
    ) -> Result<(), Stop> {
        self.step(old_connects.len().saturating_add(new_connects.len()))?;
        for c in old_connects {
            cx.old_glue.entry(c.from_sheet).or_default().push(c);
            if c.to_sheet != c.from_sheet {
                cx.old_glue.entry(c.to_sheet).or_default().push(c);
            }
        }
        for c in new_connects {
            cx.new_glue.entry(c.from_sheet).or_default().push(c);
            if c.to_sheet != c.from_sheet {
                cx.new_glue.entry(c.to_sheet).or_default().push(c);
            }
        }
        let nodes = self.pair_list(cx, old, new, 0)?;
        let (mut path_old, mut path_new) = (Vec::new(), Vec::new());
        self.tell_nodes(cx, &nodes, &mut path_old, &mut path_new)
    }

    /// The shapes of two lists paired by `ID`, then by `UniqueID`, and their members down every pair of groups. The nodes are in the order of this drawing's list, then the other's leftovers.
    pub(super) fn pair_list(&self, cx: &mut PageCx<'d>, old: &'d ShapeList, new: &'d ShapeList, depth: usize) -> Result<Vec<Node<'d>>, Stop> {
        if depth >= MAX_SHAPE_DEPTH {
            return Err(Stop);
        }
        self.step(old.len().saturating_add(new.len()))?;
        let live = |list: &ShapeList| -> Vec<usize> { (0..list.len()).filter(|i| list.get(*i).is_some_and(|s| !s.del)).collect() };
        let (olds, news) = (live(old), live(new));
        let mut o2n: Vec<Option<usize>> = vec![None; old.len()];
        let mut n2o: Vec<Option<usize>> = vec![None; new.len()];
        let link = |o: usize, n: usize, o2n: &mut Vec<Option<usize>>, n2o: &mut Vec<Option<usize>>| {
            if let Some(slot) = o2n.get_mut(o) {
                *slot = Some(n);
            }
            if let Some(slot) = n2o.get_mut(n) {
                *slot = Some(o);
            }
        };
        // By `ID`: the n-th shape of one `ID` against the n-th of the other; two shapes that carry different `UniqueID`s are two shapes that were given one number.
        let mut by_id: HashMap<u32, VecDeque<usize>> = HashMap::new();
        for n in &news {
            if let Some(shape) = new.get(*n) {
                by_id.entry(shape.id).or_default().push_back(*n);
            }
        }
        for o in &olds {
            let Some(shape) = old.get(*o) else { continue };
            let Some(queue) = by_id.get_mut(&shape.id) else { continue };
            let Some(front) = queue.front().copied() else { continue };
            let conflict = match (unique_of(shape), new.get(front).and_then(|s| unique_of(s))) {
                (Some(a), Some(b)) => a != b,
                _ => false,
            };
            if !conflict {
                queue.pop_front();
                link(*o, front, &mut o2n, &mut n2o);
            }
        }
        // By `UniqueID`.
        let mut by_unique: HashMap<&'d str, VecDeque<usize>> = HashMap::new();
        let left_new: Vec<usize> = news.iter().copied().filter(|n| n2o.get(*n).copied().flatten().is_none()).collect();
        for n in left_new {
            if let Some(unique) = new.get(n).and_then(|s| unique_of(s)) {
                by_unique.entry(unique).or_default().push_back(n);
            }
        }
        let left_old: Vec<usize> = olds.iter().copied().filter(|o| o2n.get(*o).copied().flatten().is_none()).collect();
        for o in left_old {
            if let Some(n) = old.get(o).and_then(|s| unique_of(s)).and_then(|u| by_unique.get_mut(u)).and_then(VecDeque::pop_front) {
                link(o, n, &mut o2n, &mut n2o);
            }
        }
        // The order of the paired: the shapes that are not in the longest run that keeps the order were put elsewhere in the stack.
        let paired: Vec<(usize, usize)> = olds.iter().filter_map(|o| o2n.get(*o).copied().flatten().map(|n| (*o, n))).collect();
        let mut by_new: Vec<usize> = paired.iter().map(|(_, n)| *n).collect();
        by_new.sort_unstable();
        let ranks: Vec<usize> = paired.iter().map(|(_, n)| by_new.partition_point(|x| x < n)).collect();
        let keep = longest_increasing(&ranks);
        let mut moved: HashMap<usize, (usize, usize)> = HashMap::new();
        for (rank_old, (((o, _), kept), rank_new)) in paired.iter().zip(keep).zip(ranks.iter()).enumerate() {
            if !kept {
                moved.insert(*o, (rank_old, *rank_new));
            }
        }
        let node_of = |o: Option<usize>, n: Option<usize>, this: &mut PageCx<'d>| -> Result<Node<'d>, Stop> {
            let old_shape = o.and_then(|i| old.get(i).map(|s| (i, s)));
            let new_shape = n.and_then(|i| new.get(i).map(|s| (i, s)));
            let mut kids = Vec::new();
            if let (Some((_, so)), Some((_, sn))) = (old_shape, new_shape) {
                this.ids.entry(so.id).or_insert(sn.id);
                this.paired_new.insert(sn.id);
                if !so.children.is_empty() || !sn.children.is_empty() {
                    kids = self.pair_list(this, &so.children, &sn.children, depth.saturating_add(1))?;
                }
            }
            if let Some((_, s)) = old_shape {
                this.old_by_id.entry(s.id).or_insert(s);
            }
            if let Some((_, s)) = new_shape {
                this.new_by_id.entry(s.id).or_insert(s);
            }
            Ok(Node { old: old_shape, new: new_shape, kids, moved: o.and_then(|o| moved.get(&o).copied()) })
        };
        let mut nodes = Vec::new();
        // This drawing's list, in its order; then the shapes only the other drawing holds, in its order.
        let (this_live, other_live, this_to_other, other_to_this) =
            if self.req.this_is_newer { (&news, &olds, &n2o, &o2n) } else { (&olds, &news, &o2n, &n2o) };
        for t in this_live {
            let partner = this_to_other.get(*t).copied().flatten();
            let (o, n) = if self.req.this_is_newer { (partner, Some(*t)) } else { (Some(*t), partner) };
            nodes.push(node_of(o, n, cx)?);
        }
        for x in other_live {
            if other_to_this.get(*x).copied().flatten().is_none() {
                let (o, n) = if self.req.this_is_newer { (Some(*x), None) } else { (None, Some(*x)) };
                nodes.push(node_of(o, n, cx)?);
            }
        }
        Ok(nodes)
    }

    /// The changes of the nodes of a list, depth first; `path_*` is where the list is in each drawing.
    fn tell_nodes(&self, cx: &PageCx<'d>, nodes: &[Node<'d>], path_old: &mut Vec<u32>, path_new: &mut Vec<u32>) -> Result<(), Stop> {
        for node in nodes {
            self.step(1)?;
            match (node.old, node.new) {
                (Some((oi, so)), Some((ni, sn))) => {
                    path_old.push(u32::try_from(oi).unwrap_or(u32::MAX));
                    path_new.push(u32::try_from(ni).unwrap_or(u32::MAX));
                    let told = self.shape_pair(cx, so, sn, node.moved, path_old, path_new);
                    let kids = if told.is_ok() { self.tell_nodes(cx, &node.kids, path_old, path_new) } else { Ok(()) };
                    path_old.pop();
                    path_new.pop();
                    told?;
                    kids?;
                }
                (None, Some((ni, sn))) => {
                    path_new.push(u32::try_from(ni).unwrap_or(u32::MAX));
                    self.lone_shape(cx, sn, !self.req.this_is_newer, path_new);
                    path_new.pop();
                }
                (Some((oi, so)), None) => {
                    path_old.push(u32::try_from(oi).unwrap_or(u32::MAX));
                    self.lone_shape(cx, so, self.req.this_is_newer, path_old);
                    path_old.pop();
                }
                (None, None) => {}
            }
        }
        Ok(())
    }

    /// The facts of a shape.
    pub(super) fn facts(shape: &Shape) -> ShapeFacts {
        ShapeFacts {
            id: shape.id,
            name: shape.name.as_deref().or(shape.name_u.as_deref()).unwrap_or("").to_owned(),
            text: plain(&text_of(shape), HEAD_CHARS),
        }
    }

    /// The outline of the shape at `path` of the drawing that holds it (the newer one with `holder_new`): where it is on its page, told for a page of this drawing.
    pub(super) fn mark(&self, cx: &PageCx<'d>, holder_new: bool, path: &[u32], style: MarkStyle) -> Option<Mark> {
        let page = cx.page.as_ref()?.id;
        let (side, owner) = if holder_new { (&self.new, cx.owner.1) } else { (&self.old, cx.owner.0) };
        let Owner::Page(held_on) = owner else { return None };
        let reader = side.reader.get_or_init(|| crate::draw::Reader::new(side.doc));
        let corners = reader.corners(&ShapeRef { owner, path: path.to_vec() });
        let k = crate::draw::units_per_inch(side.doc, held_on);
        if !(k.is_finite() && k > 0.0) {
            return None;
        }
        let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
        for (x, y) in corners {
            (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
        }
        let bbox = [x0 / k, y0 / k, x1 / k, y1 / k];
        bbox.iter().all(|v| v.is_finite()).then_some(Mark { page, bbox, style })
    }

    /// A shape only one drawing holds, at `path` of the drawing that holds it. `in_other`: it is the other drawing's.
    fn lone_shape(&self, cx: &PageCx<'d>, shape: &Shape, in_other: bool, path: &[u32]) {
        // The shape is added when it is in the newer drawing: `in_other` says which drawing holds it, `this_is_newer` which is newer.
        let is_new = in_other != self.req.this_is_newer;
        let kind = if is_new { Kind::ShapeAdded } else { Kind::ShapeRemoved };
        self.emit(kind, || {
            let page = if in_other { cx.other_page.clone() } else { cx.page.clone() };
            let other_page = cx.other_page.as_ref().map(|p| p.id).or_else(|| page.as_ref().map(|p| p.id)).unwrap_or(0);
            Item {
                kind,
                words: sentence(&label(shape), kind.words(), None, None, None),
                page,
                shape: Some(Walk::facts(shape)),
                other: in_other.then_some(OtherAt { page: other_page, shape: Some(shape.id) }),
                item: None,
                was: None,
                now: None,
                mark: self.mark(cx, is_new, path, if in_other { MarkStyle::OnlyThere } else { MarkStyle::OnlyHere }),
            }
        });
    }

    /// One item of a paired shape.
    fn shape_item(&self, cx: &PageCx<'d>, this: &Shape, kind: Kind, item: Option<String>, was: Option<String>, now: Option<String>) {
        self.emit(kind, || Item {
            kind,
            words: sentence(&label(this), kind.words(), item.as_deref(), was.as_deref(), now.as_deref()),
            page: cx.page.clone(),
            shape: Some(Walk::facts(this)),
            other: None,
            item,
            was,
            now,
            mark: self.mark(cx, self.req.this_is_newer, &cx.here.borrow(), MarkStyle::Changed),
        });
    }

    /// Two shapes that stand for one: every kind of change, in the order of the table.
    fn shape_pair(
        &self,
        cx: &PageCx<'d>,
        so: &'d Arc<Shape>,
        sn: &'d Arc<Shape>,
        moved: Option<(usize, usize)>,
        path_old: &[u32],
        path_new: &[u32],
    ) -> Result<(), Stop> {
        let this: &Shape = if self.req.this_is_newer { sn } else { so };
        *cx.here.borrow_mut() = if self.req.this_is_newer { path_new.to_vec() } else { path_old.to_vec() };
        let sheets = (
            SheetRef::Shape(ShapeRef { owner: cx.owner.0, path: path_old.to_vec() }),
            SheetRef::Shape(ShapeRef { owner: cx.owner.1, path: path_new.to_vec() }),
        );
        let ctx = SheetCtx { mode: Mode::Shape, unit: cx.unit, layers: Some((cx.layers.0.as_slice(), cx.layers.1.as_slice())) };
        let changes = self.sheet_changes(&ctx, &sheets, &so.sheet, &sn.sheet)?;
        for kind in SHAPE_KINDS {
            match kind {
                Kind::Text => {
                    let (a, b) = (text_of(so), text_of(sn));
                    self.step(a.len().max(b.len()) / 64 + 1)?;
                    if a != b {
                        self.shape_item(cx, this, Kind::Text, None, Some(plain(&a, VALUE_CHARS)), Some(plain(&b, VALUE_CHARS)));
                    }
                    for (item, was, now) in gather(&changes, kind) {
                        self.shape_item(cx, this, kind, Some(item), was, now);
                    }
                }
                Kind::Connections => self.connection_items(cx, this, so, sn)?,
                Kind::Master => {
                    let (was, now) = (self.master_of(&self.old, so), self.master_of(&self.new, sn));
                    if was != now {
                        self.shape_item(cx, this, Kind::Master, Some("Master".to_owned()), was, now);
                    }
                }
                Kind::Order => {
                    if let Some((was, now)) = moved {
                        self.shape_item(
                            cx,
                            this,
                            Kind::Order,
                            Some("Stacking order".to_owned()),
                            Some((was + 1).to_string()),
                            Some((now + 1).to_string()),
                        );
                    }
                }
                Kind::Comments => {
                    let make = |kind: Kind, item: Option<String>, was: Option<String>, now: Option<String>| Item {
                        kind,
                        words: sentence(&label(this), kind.words(), item.as_deref(), was.as_deref(), now.as_deref()),
                        page: cx.page.clone(),
                        shape: Some(Walk::facts(this)),
                        other: None,
                        item,
                        was,
                        now,
                        mark: self.mark(cx, self.req.this_is_newer, &cx.here.borrow(), MarkStyle::Changed),
                    };
                    self.comment_items(&make, (cx.comment_pages.0, Some(so.id)), (cx.comment_pages.1, Some(sn.id)))?;
                }
                Kind::Pictures => self.picture_item(cx, this, so, sn)?,
                _ => {
                    for (item, was, now) in gather(&changes, kind) {
                        self.shape_item(cx, this, kind, Some(item), was, now);
                    }
                }
            }
        }
        Ok(())
    }

    /// The master a shape is an instance of, told by its universal name (a `UniqueID` where a drawing holds no name).
    fn master_of(&self, side: &Side<'d>, shape: &Shape) -> Option<String> {
        let id = shape.master?;
        match side.doc.master(id) {
            Some(master) => {
                let name = master_name(master);
                Some(if name.is_empty() { master.unique_id.as_deref().unwrap_or("").to_owned() } else { name })
            }
            None => Some(format!("Master {id}")),
        }
    }

    /// What a shape's glue is, told in the newer drawing's numbers: the other shape of each, as a pair or as one only a drawing holds.
    fn glue_of(&self, cx: &PageCx<'d>, id: u32, old_side: bool) -> Vec<Glue> {
        let list = if old_side { cx.old_glue.get(&id) } else { cx.new_glue.get(&id) };
        let mut out = Vec::new();
        for c in list.map(Vec::as_slice).unwrap_or_default() {
            let (from, mine_cell, other_id, other_cell) =
                if c.from_sheet == id { (true, &c.from_cell, c.to_sheet, &c.to_cell) } else { (false, &c.to_cell, c.from_sheet, &c.from_cell) };
            let other = if old_side {
                cx.ids.get(&other_id).map_or(End::OldOnly(other_id), |n| End::Pair(*n))
            } else if cx.paired_new.contains(&other_id) {
                End::Pair(other_id)
            } else {
                End::NewOnly(other_id)
            };
            out.push(Glue {
                from,
                cell: mine_cell.as_deref().unwrap_or("").to_owned(),
                other,
                other_cell: other_cell.as_deref().unwrap_or("").to_owned(),
            });
        }
        out.sort();
        out
    }

    /// The label of the shape on the other end of a glue.
    fn end_label(&self, cx: &PageCx<'d>, glue: &Glue, old_side: bool) -> String {
        let (id, map) = match &glue.other {
            End::Pair(new_id) => (*new_id, &cx.new_by_id),
            End::OldOnly(id) => (*id, &cx.old_by_id),
            End::NewOnly(id) => (*id, &cx.new_by_id),
        };
        let _ = old_side;
        map.get(&id).map_or_else(|| format!("Shape {id}"), |shape| label(shape))
    }

    /// What a shape is glued to, or is the glue of, against the other drawing's (the glue of a connector that was deleted is a change of each shape it joined).
    fn connection_items(&self, cx: &PageCx<'d>, this: &Shape, so: &Shape, sn: &Shape) -> Result<(), Stop> {
        let (old_glue, new_glue) = (self.glue_of(cx, so.id, true), self.glue_of(cx, sn.id, false));
        self.step(old_glue.len().saturating_add(new_glue.len()))?;
        if old_glue == new_glue {
            return Ok(());
        }
        // The two sorted lists as multisets: what the older holds and the newer does not, and the other way.
        let mut removed: Vec<&Glue> = Vec::new();
        let mut added: Vec<&Glue> = Vec::new();
        let (mut i, mut j) = (0usize, 0usize);
        while i < old_glue.len() || j < new_glue.len() {
            match (old_glue.get(i), new_glue.get(j)) {
                (Some(a), Some(b)) if a == b => {
                    i += 1;
                    j += 1;
                }
                (Some(a), Some(b)) if a < b => {
                    removed.push(a);
                    i += 1;
                }
                (Some(_), Some(b)) => {
                    added.push(b);
                    j += 1;
                }
                (Some(a), None) => {
                    removed.push(a);
                    i += 1;
                }
                (None, Some(b)) => {
                    added.push(b);
                    j += 1;
                }
                (None, None) => break,
            }
        }
        let mut cells: Vec<String> = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();
        for glue in removed.iter().chain(added.iter()) {
            let cell = if glue.cell.is_empty() { "Glue".to_owned() } else { glue.cell.clone() };
            if seen.insert(cell.clone()) {
                cells.push(cell);
            }
        }
        let told = |glues: &[&Glue], old_side: bool| -> Option<String> {
            if glues.is_empty() {
                return None;
            }
            let names: Vec<String> = glues.iter().map(|g| self.end_label(cx, g, old_side)).collect();
            Some(plain(&names.join(", "), VALUE_CHARS))
        };
        let (was, now) = (told(&removed, true), told(&added, false));
        self.shape_item(cx, this, Kind::Connections, Some(super::show::listed(&cells)), was, now);
        Ok(())
    }

    /// A picture's bytes, compared as bytes.
    fn picture_item(&self, cx: &PageCx<'d>, this: &Shape, so: &Shape, sn: &Shape) -> Result<(), Stop> {
        let bytes = |s: &Shape| s.foreign.as_ref().and_then(|f| f.picture.as_ref()).map(|m| m.bytes.clone());
        let (a, b) = (bytes(so), bytes(sn));
        if a.is_none() && b.is_none() {
            return Ok(());
        }
        self.step(a.as_ref().map_or(0, |x| x.len() / 4096).max(b.as_ref().map_or(0, |x| x.len() / 4096)) + 1)?;
        if a != b {
            let told = |x: &Option<Arc<[u8]>>| x.as_ref().map(|x| format!("{} bytes", x.len()));
            self.shape_item(cx, this, Kind::Pictures, Some("Picture".to_owned()), told(&a), told(&b));
        }
        Ok(())
    }

    // ------------------------------------------------------------------------------------------------------------------------ comments

    /// The comments on one place of a drawing (a page, or a shape on a page), from an index made once.
    fn comments_on(&self, side: &Side<'d>, at: (u32, Option<u32>)) -> Result<Vec<&'d Arc<Comment>>, Stop> {
        if side.doc.comments.is_empty() {
            return Ok(Vec::new());
        }
        if side.comments.get().is_none() {
            self.step(side.doc.comments.len())?;
            let mut map: super::CommentIndex<'d> = HashMap::new();
            for c in side.doc.comments.iter() {
                map.entry((c.page, c.shape)).or_default().push(c);
            }
            let _ = side.comments.set(map);
        }
        Ok(side.comments.get().and_then(|map| map.get(&at)).cloned().unwrap_or_default())
    }

    /// The comments on one place of each drawing: paired by number; one that only one side holds is added or removed, and one whose text changed is told with both.
    fn comment_items(
        &self,
        make: &dyn Fn(Kind, Option<String>, Option<String>, Option<String>) -> Item,
        old_at: (u32, Option<u32>),
        new_at: (u32, Option<u32>),
    ) -> Result<(), Stop> {
        let (old_on, new_on) = (self.comments_on(&self.old, old_at)?, self.comments_on(&self.new, new_at)?);
        if old_on.is_empty() && new_on.is_empty() {
            return Ok(());
        }
        self.step(old_on.len().saturating_add(new_on.len()))?;
        let (mut old_ids, mut new_by): (HashSet<u32>, HashMap<u32, &Arc<Comment>>) = (HashSet::new(), HashMap::new());
        for c in &old_on {
            old_ids.insert(c.id);
        }
        for c in &new_on {
            new_by.entry(c.id).or_insert(c);
        }
        let said = |c: &Comment| plain(&c.text, VALUE_CHARS);
        for c in &old_on {
            match new_by.get(&c.id) {
                Some(n) if n.text != c.text => {
                    self.emit(Kind::Comments, || make(Kind::Comments, Some("Comment".to_owned()), Some(said(c)), Some(said(n))))
                }
                Some(_) => {}
                None => self.emit(Kind::Comments, || make(Kind::Comments, Some("Comment".to_owned()), Some(said(c)), None)),
            }
        }
        for c in new_on.iter().filter(|c| !old_ids.contains(&c.id)) {
            self.emit(Kind::Comments, || make(Kind::Comments, Some("Comment".to_owned()), None, Some(said(c))));
        }
        Ok(())
    }

    // ------------------------------------------------------------------------------------------------------------------------ the drawing

    /// A drawing-level item.
    fn drawing_item(&self, kind: Kind, subject: &str, item: Option<String>, was: Option<String>, now: Option<String>) {
        self.emit(kind, || Item {
            kind,
            words: sentence(subject, kind.words(), item.as_deref(), was.as_deref(), now.as_deref()),
            page: None,
            shape: None,
            other: None,
            item,
            was,
            now,
            mark: None,
        });
    }

    /// Masters paired by `UniqueID`, then by universal name; one that only a drawing holds is added or removed, and one that differs is told once.
    fn masters(&self) -> Result<(), Stop> {
        let (old, new): (&'d diacraft_doc::SharedVec<Arc<Master>>, &'d diacraft_doc::SharedVec<Arc<Master>>) =
            (&self.old.doc.masters, &self.new.doc.masters);
        self.step(old.len().saturating_add(new.len()))?;
        let mut o2n: Vec<Option<usize>> = vec![None; old.len()];
        let mut taken = vec![false; new.len()];
        let mut by_unique: HashMap<&str, VecDeque<usize>> = HashMap::new();
        for (at, m) in new.iter().enumerate() {
            if let Some(u) = unique_master(m) {
                by_unique.entry(u).or_default().push_back(at);
            }
        }
        let mark = |o: usize, n: usize, o2n: &mut Vec<Option<usize>>, taken: &mut Vec<bool>| {
            if let Some(slot) = o2n.get_mut(o) {
                *slot = Some(n);
            }
            if let Some(slot) = taken.get_mut(n) {
                *slot = true;
            }
        };
        for (o, m) in old.iter().enumerate() {
            if let Some(n) = unique_master(m).and_then(|u| by_unique.get_mut(u)).and_then(VecDeque::pop_front) {
                mark(o, n, &mut o2n, &mut taken);
            }
        }
        let mut by_name: HashMap<String, VecDeque<usize>> = HashMap::new();
        for (at, m) in new.iter().enumerate().filter(|(at, _)| !taken.get(*at).copied().unwrap_or(true)) {
            by_name.entry(master_name(m)).or_default().push_back(at);
        }
        let unpaired: Vec<usize> = (0..old.len()).filter(|o| o2n.get(*o).copied().flatten().is_none()).collect();
        for o in unpaired {
            let Some(m) = old.get(o) else { continue };
            if let Some(n) = by_name.get_mut(&master_name(m)).and_then(VecDeque::pop_front) {
                mark(o, n, &mut o2n, &mut taken);
            }
        }
        self.lone_masters(&o2n, &taken)?;
        for (o, so) in old.iter().enumerate() {
            if let Some(sn) = o2n.get(o).copied().flatten().and_then(|n| new.get(n)) {
                self.master_pair(so, sn)?;
            }
        }
        Ok(())
    }

    /// The masters only one drawing holds: added or removed, **unless a shape of that drawing is an instance of it**, when the shape's own change tells it (a master comes into a
    /// drawing with the first shape dropped from it, as the triangle of does).
    fn lone_masters(&self, o2n: &[Option<usize>], taken: &[bool]) -> Result<(), Stop> {
        let (old, new) = (&self.old.doc.masters, &self.new.doc.masters);
        let lone_old: Vec<&Arc<Master>> = old.iter().enumerate().filter(|(o, _)| o2n.get(*o).copied().flatten().is_none()).map(|(_, m)| m).collect();
        let lone_new: Vec<&Arc<Master>> = new.iter().enumerate().filter(|(n, _)| !taken.get(*n).copied().unwrap_or(false)).map(|(_, m)| m).collect();
        if !lone_old.is_empty() {
            let used = self.masters_in_use(self.old.doc)?;
            for m in lone_old.into_iter().filter(|m| !used.contains(&m.id)) {
                self.drawing_item(Kind::Masters, &format!("Master {}", master_name(m)), Some("Master".to_owned()), Some("present".to_owned()), None);
            }
        }
        if !lone_new.is_empty() {
            let used = self.masters_in_use(self.new.doc)?;
            for m in lone_new.into_iter().filter(|m| !used.contains(&m.id)) {
                self.drawing_item(Kind::Masters, &format!("Master {}", master_name(m)), Some("Master".to_owned()), None, Some("present".to_owned()));
            }
        }
        Ok(())
    }

    /// The `ID`s of the masters the shapes on a drawing's pages are instances of, down every group: a step for each shape.
    fn masters_in_use(&self, doc: &Document) -> Result<HashSet<u32>, Stop> {
        let mut used = HashSet::new();
        let mut lists: Vec<&ShapeList> = doc.pages.iter().map(|page| &page.shapes).collect();
        while let Some(list) = lists.pop() {
            self.step(list.len())?;
            for shape in list.iter().filter(|shape| !shape.del) {
                if let Some(id) = shape.master {
                    used.insert(id);
                }
                if !shape.children.is_empty() {
                    lists.push(&shape.children);
                }
            }
        }
        Ok(used)
    }

    /// Two masters that stand for one: told as one change when anything in them differs (their shapes are compared as a page's are, and only whether they differ is kept).
    fn master_pair(&self, so: &'d Arc<Master>, sn: &'d Arc<Master>) -> Result<(), Stop> {
        let before = self.dry.replace(Some(0));
        let result = (|| -> Result<(), Stop> {
            let ctx = SheetCtx { mode: Mode::Master, unit: Unit::Inch, layers: None };
            let sheets = (SheetRef::Master(so.id), SheetRef::Master(sn.id));
            if !self.sheet_changes(&ctx, &sheets, &so.sheet, &sn.sheet)?.is_empty() {
                self.dry.set(Some(self.dry.get().unwrap_or(0).saturating_add(1)));
            }
            let mut cx = self.page_cx(None, None, Unit::Inch, (Owner::Master(so.id), Owner::Master(sn.id)), (u32::MAX, u32::MAX));
            self.shape_lists(&mut cx, &so.shapes, &sn.shapes, so.connects.iter().collect(), sn.connects.iter().collect())
        })();
        let found = self.dry.replace(before).unwrap_or(0);
        result?;
        if found > 0 {
            self.drawing_item(Kind::Masters, &format!("Master {}", master_name(sn)), Some("Master".to_owned()), None, Some("changed".to_owned()));
        }
        Ok(())
    }

    /// Styles paired by name; one that only a drawing holds is added or removed, and one whose cells differ is told once.
    fn styles(&self) -> Result<(), Stop> {
        let (old, new) = (&self.old.doc.styles, &self.new.doc.styles);
        self.step(old.len().saturating_add(new.len()))?;
        let name_of = |s: &diacraft_doc::Style| s.name_u.as_deref().or(s.name.as_deref()).unwrap_or("").to_owned();
        let mut by_name: HashMap<String, VecDeque<usize>> = HashMap::new();
        for (at, s) in new.iter().enumerate() {
            by_name.entry(name_of(s)).or_default().push_back(at);
        }
        let mut taken = vec![false; new.len()];
        for so in old.iter() {
            let name = name_of(so);
            match by_name.get_mut(&name).and_then(VecDeque::pop_front).and_then(|at| new.get(at).map(|s| (at, s))) {
                None => self.drawing_item(Kind::Styles, &format!("Style {name}"), Some("Style".to_owned()), Some("present".to_owned()), None),
                Some((at, sn)) => {
                    if let Some(slot) = taken.get_mut(at) {
                        *slot = true;
                    }
                    let ctx = SheetCtx { mode: Mode::Style, unit: Unit::Inch, layers: None };
                    let sheets = (SheetRef::Style(so.id), SheetRef::Style(sn.id));
                    if !self.sheet_changes(&ctx, &sheets, &so.sheet, &sn.sheet)?.is_empty() {
                        self.drawing_item(Kind::Styles, &format!("Style {name}"), Some("Style".to_owned()), None, Some("changed".to_owned()));
                    }
                }
            }
        }
        for (at, s) in new.iter().enumerate() {
            if !taken.get(at).copied().unwrap_or(false) {
                self.drawing_item(Kind::Styles, &format!("Style {}", name_of(s)), Some("Style".to_owned()), None, Some("present".to_owned()));
            }
        }
        Ok(())
    }

    /// The drawing's own properties: what a person typed into them. The dates of a file and who saved it last are the file's bookkeeping.
    fn properties(&self) -> Result<(), Stop> {
        let (a, b) = (&self.old.doc.props, &self.new.doc.props);
        self.step(a.custom.len().saturating_add(b.custom.len()).saturating_add(16))?;
        let text = |v: &Option<Arc<str>>| v.as_deref().map(|t| plain(t, VALUE_CHARS)).filter(|t| !t.is_empty());
        let fields: [(&str, Option<String>, Option<String>); 9] = [
            ("Subject", text(&a.subject), text(&b.subject)),
            ("Creator", text(&a.creator), text(&b.creator)),
            ("Keywords", text(&a.keywords), text(&b.keywords)),
            ("Description", text(&a.description), text(&b.description)),
            ("Category", text(&a.category), text(&b.category)),
            ("Company", text(&a.company), text(&b.company)),
            ("Manager", text(&a.manager), text(&b.manager)),
            ("Hyperlink base", text(&a.hyperlink_base), text(&b.hyperlink_base)),
            ("Language", text(&a.language), text(&b.language)),
        ];
        for (name, was, now) in fields {
            if was != now {
                self.drawing_item(Kind::Properties, "Document", Some(name.to_owned()), was, now);
            }
        }
        // Custom properties by name (the first of a name wins), so that every lookup costs one probe.
        let by_name = |list: &'d [diacraft_doc::CustomProp]| -> HashMap<&'d str, &'d str> {
            let mut map: HashMap<&str, &str> = HashMap::new();
            for c in list.iter().filter(|c| !is_bookkeeping(&c.name)) {
                map.entry(&*c.name).or_insert(&*c.value);
            }
            map
        };
        let (a_by, b_by) = (by_name(&a.custom), by_name(&b.custom));
        for custom in a.custom.iter().filter(|c| !is_bookkeeping(&c.name)) {
            match b_by.get(&*custom.name) {
                Some(value) if *value != &*custom.value => self.drawing_item(
                    Kind::Properties,
                    "Document",
                    Some(custom.name.to_string()),
                    Some(plain(&custom.value, VALUE_CHARS)),
                    Some(plain(value, VALUE_CHARS)),
                ),
                Some(_) => {}
                None => self.drawing_item(Kind::Properties, "Document", Some(custom.name.to_string()), Some(plain(&custom.value, VALUE_CHARS)), None),
            }
        }
        for custom in b.custom.iter().filter(|c| !is_bookkeeping(&c.name) && !a_by.contains_key(&*c.name)) {
            self.drawing_item(Kind::Properties, "Document", Some(custom.name.to_string()), None, Some(plain(&custom.value, VALUE_CHARS)));
        }
        Ok(())
    }

    /// The macro project and the embedded objects, as bytes: never run, never opened.
    fn macros_and_objects(&self) -> Result<(), Stop> {
        let (old, new) = (&self.old.doc.parts, &self.new.doc.parts);
        self.step(old.len().saturating_add(new.len()))?;
        let project = |parts: &diacraft_doc::SharedVec<Arc<diacraft_doc::Part>>| {
            parts.iter().find(|p| p.role == PartRole::MacroProject).map(|p| p.bytes.clone())
        };
        let (a, b) = (project(old), project(new));
        let big = a.as_ref().map_or(0, |x| x.len()).max(b.as_ref().map_or(0, |x| x.len()));
        self.step(big / 4096 + 1)?;
        if a != b {
            let told = |x: &Option<Arc<[u8]>>| x.as_ref().map(|x| format!("{} bytes", x.len()));
            self.drawing_item(Kind::Macros, "Document", Some("Macro project".to_owned()), told(&a), told(&b));
        }
        // Embedded objects: by type and bytes, with no regard to the names of their parts.
        let objects = |parts: &diacraft_doc::SharedVec<Arc<diacraft_doc::Part>>| -> Vec<(String, usize, u64)> {
            use std::hash::{Hash, Hasher};
            let mut out: Vec<(String, usize, u64)> = parts
                .iter()
                .filter(|p| matches!(p.role, PartRole::Embedding | PartRole::ObjectFile))
                .map(|p| {
                    let mut hasher = std::collections::hash_map::DefaultHasher::new();
                    p.bytes.hash(&mut hasher);
                    (p.media_type.to_string(), p.bytes.len(), hasher.finish())
                })
                .collect();
            out.sort();
            out
        };
        let total: usize = old
            .iter()
            .chain(new.iter())
            .filter(|p| matches!(p.role, PartRole::Embedding | PartRole::ObjectFile))
            .map(|p| p.bytes.len() / 4096 + 1)
            .sum();
        self.step(total)?;
        let (oa, ob) = (objects(old), objects(new));
        if oa != ob {
            let was = (!oa.is_empty()).then(|| format!("{} embedded", oa.len()));
            let now = (!ob.is_empty()).then(|| format!("{} embedded", ob.len()));
            self.drawing_item(Kind::Other, "Document", Some("Embedded objects".to_owned()), was, now);
        }
        Ok(())
    }
}

#[cfg(kani)]
mod kani_proofs {
    //! The run of shapes that kept their order (`longest_increasing`).
    use super::*;

    /// Whether the members of `seq` that `chosen` (a bit for each) picks rise strictly in order.
    fn rises(seq: &[usize], chosen: u32) -> bool {
        let mut last: Option<usize> = None;
        for (at, value) in seq.iter().enumerate() {
            if chosen & (1 << at) != 0 {
                if last.is_some_and(|last| last >= *value) {
                    return false;
                }
                last = Some(*value);
            }
        }
        true
    }

    macro_rules! run_harnesses {
        ($($name:ident: $n:literal),* $(,)?) => {
            $(
                /// `longest_increasing` for **every** list of this many places from 0 to 7, repeats included: it marks one mark for each member, the members marked rise
                /// strictly in order, and no rising run of the list is longer.
                #[kani::proof]
                #[kani::unwind(18)]
                fn $name() {
                    let seq: [usize; $n] = kani::any();
                    kani::assume(seq.iter().all(|v| *v < 8));
                    let keep = longest_increasing(&seq);
                    assert!(keep.len() == $n);
                    let marked = (0..$n).fold(0u32, |bits, at| if keep[at] { bits | 1 << at } else { bits });
                    assert!(rises(&seq, marked));
                    let longest = (0u32..1 << $n).filter(|&chosen| rises(&seq, chosen)).map(u32::count_ones).max().unwrap_or(0);
                    assert!(marked.count_ones() == longest);
                    kani::cover!(marked.count_ones() == $n, "the whole list kept its order");
                    kani::cover!(marked.count_ones() == 1, "no two kept their order");
                }
            )*
        };
    }

    run_harnesses! {
        the_longest_run_that_kept_its_order_is_marked_in_any_list_of_three: 3,
        the_longest_run_that_kept_its_order_is_marked_in_any_list_of_four: 4,
    }
}
