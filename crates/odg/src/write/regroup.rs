//! **A shape of the file moved into or out of a group**: the elements of a page whose tree the model changed are put into the
//! lists (the page, a `draw:g` of the file, a new `draw:g`) that hold their shapes in the model.
//!
//! **An element moves whole**, from its start tag to its end tag, with every edit the save makes inside it. An element whose list and place are what the file had does not move: of the elements
//! that stay in their list, a longest run that keeps its order stays, and every other element of the list goes after the stayer before it in the model's order, or before the first that stays.
//! The elements the model does not hold (kept elements) and the face of a group stay where they are in their list; those of a group that is taken apart move out with its members.
//!
//! **What a move changes besides the place**: `draw:z-index` goes from an element inside a `draw:g`, and a page whose top-level shapes carry it numbers its top level by place again; a
//! namespace declaration of a group the element leaves is declared on the element.
//!
//! Other pages, whose elements keep their lists, are written by [`plan`](super::plan) as before.

use std::collections::{HashMap, HashSet};

use diacraft_container::xml_scan::{AttrSpan, tag_attributes};
use diacraft_doc::{Page, ShapeList};

use super::attrs::TagEdit;
use super::compare::{FaceEdit, NewShape, PageDiff};
use super::frame::Editor;
use super::plan::{FacePlan, filled, longest_run, write_face};
use super::scan::{ScanPage, ScanShape};
use super::shapes::NewWrote;
use super::{WriteError, WriteWork};
use crate::index::PageShapes;
use crate::read::names::Ns;

/// A list of the page that holds shapes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum ListAt {
    Page,
    /// The `draw:g` of the file with this ordinal.
    File(u32),
    /// The new group at this place among the new shapes.
    New(usize),
}

/// A shape in a list: an element of the file, by its ordinal, or a new shape, by its place among them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Item {
    File(u32),
    New(usize),
}

/// The page's lists of shapes as the model has them, the page's own first and each group's after the list that holds the group.
#[derive(Debug)]
pub(crate) struct Tree {
    lists: Vec<(ListAt, Vec<Item>)>,
    /// The place of each list among `lists`.
    index: HashMap<ListAt, usize>,
}

/// The words of a refusal of a move that would put an element where one of its XML prefixes names something else.
const WORDS_NAMESPACES: &str = "a shape moved into or out of a group that declares XML namespaces of its own that the shape's element uses";

fn starved(held: usize) -> WriteError {
    WriteError::Limit { what: "memory for the plan of a page", max: held as u64 }
}

impl Tree {
    /// The tree of `page` as the model has it: `held` the file's elements by `ID`, `new` the shapes the file lacks (those of `replaced` groups among them). One step for each shape.
    pub(crate) fn of(page: &Page, held: &PageShapes, replaced: &HashSet<u32>, new: &[NewShape], work: &mut WriteWork) -> Result<Tree, WriteError> {
        let new_at: HashMap<u32, usize> = new.iter().enumerate().map(|(k, n)| (n.shape.id, k)).collect();
        let mut lists: Vec<(ListAt, Vec<Item>)> = Vec::new();
        let mut pending: Vec<(ListAt, &ShapeList)> = vec![(ListAt::Page, &page.shapes)];
        while let Some((at, shapes)) = pending.pop() {
            work.charge_steps(shapes.len())?;
            let mut items = Vec::new();
            items.try_reserve_exact(shapes.len()).map_err(|_| starved(shapes.len()))?;
            for shape in shapes {
                let item = match (new_at.get(&shape.id), held.ordinal(shape.id).filter(|_| !replaced.contains(&shape.id))) {
                    (Some(k), _) => Item::New(*k),
                    (None, Some(ord)) => Item::File(ord),
                    (None, None) => return Err(WriteError::Mismatch("a shape of the drawing is neither the file's nor new")),
                };
                items.push(item);
                if !shape.children.is_empty() {
                    let list = match item {
                        Item::File(ord) => ListAt::File(ord),
                        Item::New(k) => ListAt::New(k),
                    };
                    pending.try_reserve(1).map_err(|_| starved(pending.len()))?;
                    pending.push((list, &shape.children));
                }
            }
            lists.try_reserve(1).map_err(|_| starved(lists.len()))?;
            lists.push((at, items));
        }
        let mut index = HashMap::new();
        index.try_reserve(lists.len()).map_err(|_| starved(lists.len()))?;
        index.extend(lists.iter().enumerate().map(|(i, (at, _))| (*at, i)));
        Ok(Tree { lists, index })
    }

    /// The list each element of the file that is a shape of the model is in, by its ordinal.
    fn homes(&self) -> HashMap<u32, ListAt> {
        self.lists
            .iter()
            .flat_map(|(at, items)| {
                items.iter().filter_map(|item| match item {
                    Item::File(ord) => Some((*ord, *at)),
                    Item::New(_) => None,
                })
            })
            .collect()
    }

    fn items(&self, at: ListAt) -> Option<&[Item]> {
        self.index.get(&at).and_then(|i| self.lists.get(*i)).map(|(_, items)| items.as_slice())
    }
}

/// Which elements of the page go: those of shapes the model deleted, the faces taken out (`faces`) and what is inside an element that goes, but for the elements that move out of it: the
/// shapes of the model and the elements it does not hold (`held`'s kept elements) of a group that is taken apart. Index 0 is the page, never gone.
pub(super) fn gone(scan: &ScanPage, diff: &PageDiff, held: &PageShapes, tree: &Tree, faces: &[FacePlan<'_>]) -> Result<Vec<bool>, WriteError> {
    let homes = tree.homes();
    let mut gone = filled(scan.shapes.len() + 1, false)?;
    for &ord in &diff.deleted {
        if let Some(slot) = gone.get_mut(ord as usize) {
            *slot = true;
        }
    }
    for face in faces {
        if let FacePlan::Out(face) = face
            && let Some(slot) = gone.get_mut(*face as usize)
        {
            *slot = true;
        }
    }
    // A group taken apart: it is deleted, and shapes of the model are inside it. One pass from the last element to the first (a member comes after its group).
    let mut live_inside = filled(scan.shapes.len() + 1, false)?;
    for (i, shape) in scan.shapes.iter().enumerate().rev() {
        let ord = u32::try_from(i + 1).unwrap_or(u32::MAX);
        let live = homes.contains_key(&ord) || live_inside.get(i + 1).copied().unwrap_or(false);
        if live && let Some(slot) = live_inside.get_mut(shape.parent as usize) {
            *slot = true;
        }
    }
    let kept: HashSet<u32> = held.kept().iter().copied().collect();
    for (i, shape) in scan.shapes.iter().enumerate() {
        let ord = u32::try_from(i + 1).unwrap_or(u32::MAX);
        let parent = shape.parent as usize;
        if !gone.get(parent).copied().unwrap_or(false) || homes.contains_key(&ord) {
            continue;
        }
        // An element the model does not hold moves out of a group taken apart; anything else inside what goes goes too.
        let moves_out = kept.contains(&ord) && live_inside.get(parent).copied().unwrap_or(false);
        if !moves_out && let Some(slot) = gone.get_mut(i + 1) {
            *slot = true;
        }
    }
    Ok(gone)
}

/// The elements of the page as the save leaves them, by list: `children[0]` the page's top level, `children[ord]` the group of the file with that ordinal, `children[n + 1 + k]` the new group
/// at place `k`, and after them the faces added; and what was written of each new shape.
pub(super) struct Placed {
    pub children: Vec<Vec<u32>>,
    pub wrote: Vec<NewWrote>,
}

/// Where an element goes in a list of the file: before what stands at `at` in the source; `seq` keeps the order of those put at one place.
struct Put {
    at: usize,
    seq: usize,
    item: u32,
}

/// What is still to emit at a place.
enum Emit {
    Item(Item),
    Text(String),
}

/// The plan of the lists of one page.
struct Lists<'e, 'p, 's, 'd> {
    ed: &'e mut Editor<'p, 's>,
    scan: &'d ScanPage,
    diff: &'d PageDiff,
    tree: &'d Tree,
    /// The list each element of the file that is a shape of the model is in.
    homes: HashMap<u32, ListAt>,
    /// The elements of the file by the element that holds them (0 the page), in file order.
    file_kids: Vec<Vec<u32>>,
    /// The faces of groups of the file that stay.
    faces: HashSet<u32>,
    /// The faces the save writes anew, by their group.
    added: HashMap<u32, &'d FaceEdit>,
    /// The text of each new shape (a new group with elements of the file in it: its start tag and what goes before its members).
    texts: Vec<Option<String>>,
    wrote: Vec<NewWrote>,
    /// The first place number of a new shape.
    pseudo: usize,
    /// The declarations each group of the file makes on its start tag, read once.
    declared: HashMap<u32, Vec<(String, String)>>,
    children: Vec<Vec<u32>>,
    seq: usize,
}

/// The elements the model does not hold that move out of groups taken apart, by the list they go to: each with the element of the model it goes in front of, or `None` for the list's end.
type MovedKept = HashMap<u32, Vec<(Option<u32>, u32)>>;

/// Puts the elements of the page into the lists the model has (see the [module documentation](self)): removes what goes, writes the new shapes, moves the elements and writes the faces. `gone` is
/// [`gone`]'s, `faces` the plan of the groups' figures and `z` whether the page's top-level shapes carry `draw:z-index`.
pub(super) fn place<'d>(
    ed: &mut Editor<'_, '_>,
    scan: &'d ScanPage,
    diff: &'d PageDiff,
    held: &PageShapes,
    tree: &'d Tree,
    (gone, faces): (&[bool], &[FacePlan<'d>]),
    z: bool,
) -> Result<Placed, WriteError> {
    remove_gone(ed, scan, gone)?;
    let pseudo = scan.shapes.len() + 1;
    // The places of the top level, which a page with `draw:z-index` numbers its shapes by.
    let top = tree.items(ListAt::Page).unwrap_or_default();
    ed.work.charge_steps(top.len())?;
    let mut place_of: HashMap<usize, i64> = HashMap::new();
    for (i, item) in top.iter().enumerate() {
        if let (Item::New(k), true) = (item, z) {
            place_of.insert(*k, i64::try_from(i).unwrap_or(i64::MAX));
        }
    }
    let zs: Vec<Option<i64>> = (0..diff.new.len()).map(|k| place_of.get(&k).copied()).collect();
    let (texts, wrote) = if diff.new.is_empty() {
        // No new shape: what is left is the glue of connectors of the file, which names the shapes it is glued to and writes the glue points.
        if diff.glue.iter().any(|g| g.to.is_some()) {
            ed.new_shapes(scan, diff, held, &[])?;
        }
        (Vec::new(), Vec::new())
    } else {
        ed.new_shapes(scan, diff, held, &zs)?
    };
    renumber_levels(ed, scan, tree, z)?;

    // The elements that stay in the lists the tree does not hold, in file order: a kept wrapper's, and the lists of groups that are gone.
    let mut children: Vec<Vec<u32>> = filled(pseudo + diff.new.len(), Vec::new())?;
    let homes = tree.homes();
    for (i, shape) in scan.shapes.iter().enumerate() {
        let ord = u32::try_from(i + 1).unwrap_or(u32::MAX);
        if gone.get(i + 1).copied().unwrap_or(false) || homes.contains_key(&ord) {
            continue;
        }
        if let Some(list) = children.get_mut(shape.parent as usize) {
            list.try_reserve(1).map_err(|_| starved(scan.shapes.len()))?;
            list.push(ord);
        }
    }
    let mut file_kids: Vec<Vec<u32>> = filled(scan.shapes.len() + 1, Vec::new())?;
    for (i, shape) in scan.shapes.iter().enumerate() {
        if let Some(list) = file_kids.get_mut(shape.parent as usize) {
            list.try_reserve(1).map_err(|_| starved(scan.shapes.len()))?;
            list.push(u32::try_from(i + 1).unwrap_or(u32::MAX));
        }
    }
    let stays = |ord: u32| !gone.get(ord as usize).copied().unwrap_or(false);
    let mut lists = Lists {
        ed,
        scan,
        diff,
        tree,
        homes,
        file_kids,
        faces: held.faces().iter().map(|(face, _)| *face).filter(|face| stays(*face)).collect(),
        added: faces
            .iter()
            .filter_map(|f| match f {
                FacePlan::New(edit) => Some((edit.group, *edit)),
                _ => None,
            })
            .collect(),
        texts: texts.into_iter().map(Some).collect(),
        wrote,
        pseudo,
        declared: HashMap::new(),
        children,
        seq: 0,
    };
    let moved_kept = lists.kept_moved_out(held, gone)?;
    for (at, items) in &tree.lists {
        match *at {
            ListAt::Page => lists.file_list(0, items, &moved_kept)?,
            ListAt::File(ord) => lists.file_list(ord, items, &moved_kept)?,
            ListAt::New(k) => lists.new_list(k, items)?,
        }
    }
    let Lists { children, wrote, .. } = lists;
    Ok(Placed { children, wrote })
}

/// Takes the elements that go out of the part: each element that goes and whose parent stays, with what is inside it but for what moves out of it. The styles lose the references of the bytes
/// taken out, and a style nothing names after the save goes.
fn remove_gone(ed: &mut Editor<'_, '_>, scan: &ScanPage, gone: &[bool]) -> Result<(), WriteError> {
    let is_gone = |ord: usize| gone.get(ord).copied().unwrap_or(false);
    // The element at the root of what goes that each element that goes is inside (pre-order: a parent before its members).
    let mut root = filled(scan.shapes.len() + 1, 0u32)?;
    // The elements that move out of each root, in file order.
    let mut out_of: HashMap<u32, Vec<u32>> = HashMap::new();
    for (i, shape) in scan.shapes.iter().enumerate() {
        let ord = u32::try_from(i + 1).unwrap_or(u32::MAX);
        let parent = shape.parent as usize;
        if is_gone(i + 1) {
            let top = if is_gone(parent) { root.get(parent).copied().unwrap_or(ord) } else { ord };
            if let Some(slot) = root.get_mut(i + 1) {
                *slot = top;
            }
        } else if is_gone(parent) {
            let top = root.get(parent).copied().unwrap_or(0);
            out_of.entry(top).or_default().push(ord);
        }
    }
    ed.work.charge_steps(scan.shapes.len())?;
    for (i, shape) in scan.shapes.iter().enumerate() {
        let ord = u32::try_from(i + 1).unwrap_or(u32::MAX);
        if !is_gone(i + 1) || is_gone(shape.parent as usize) {
            continue;
        }
        let inside = out_of.get(&ord).map_or(&[][..], Vec::as_slice);
        if inside.is_empty() {
            ed.splicer.remove(shape.lead, shape.end);
        } else {
            ed.splicer.drop_unit((shape.lead, shape.end));
        }
        if ed.book.is_some() {
            let mut from = shape.lead;
            for &member in inside {
                let (lead, end) =
                    scan.shape(member).map(|s| (s.lead, s.end)).ok_or(WriteError::Mismatch("a shape of the model has no element in the part"))?;
                if let Some(book) = ed.book.as_mut() {
                    book.unit_removed(from, lead, ed.work);
                }
                from = end;
            }
            if let Some(book) = ed.book.as_mut() {
                book.unit_removed(from, shape.end, ed.work);
            }
        }
    }
    Ok(())
}

/// `draw:z-index` after the moves (R61 item 1): an element of the file that lands inside a `draw:g` loses it; on a page whose top-level shapes carry it, each top-level shape of the file whose
/// number is not its place gets it (the new ones are written with theirs). An element that moves to the top level of a page that carries none loses one it brought.
fn renumber_levels(ed: &mut Editor<'_, '_>, scan: &ScanPage, tree: &Tree, z: bool) -> Result<(), WriteError> {
    for (at, items) in &tree.lists {
        ed.work.charge_steps(items.len())?;
        for (i, item) in items.iter().enumerate() {
            let Item::File(ord) = item else { continue };
            let shape = element(scan, *ord)?;
            let moved = match at {
                ListAt::Page => shape.parent != 0,
                ListAt::File(group) => shape.parent != *group,
                ListAt::New(_) => true,
            };
            if *at == ListAt::Page && z {
                let place = i64::try_from(i).unwrap_or(i64::MAX);
                let tag = TagEdit::new(ed.bytes, shape.open, shape.scope, ed.work)?;
                let held = tag.find(&mut ed.scopes, Ns::Draw, "z-index", ed.work).and_then(|a| crate::read::units::integer(&tag.text(a)));
                if held != Some(place) {
                    ed.set_z(shape, place)?;
                }
            } else if moved {
                let tag = TagEdit::new(ed.bytes, shape.open, shape.scope, ed.work)?;
                if let Some(a) = tag.find(&mut ed.scopes, Ns::Draw, "z-index", ed.work) {
                    ed.work.charge_attribute(ed.limits)?;
                    tag.remove(&mut ed.splicer, a)?;
                }
            }
        }
    }
    Ok(())
}

fn element(scan: &ScanPage, ord: u32) -> Result<&ScanShape, WriteError> {
    scan.shape(ord).ok_or(WriteError::Mismatch("a shape of the model has no element in the part"))
}

impl<'d> Lists<'_, '_, '_, 'd> {
    /// The elements the model does not hold that move out of a group taken apart, by the list they go to and the element of the file they go beside: `(list, before, element)`, where `before`
    /// is the element of the model they go in front of, or `None` for the end of the list.
    fn kept_moved_out(&mut self, held: &PageShapes, gone: &[bool]) -> Result<MovedKept, WriteError> {
        let is_gone = |ord: u32| gone.get(ord as usize).copied().unwrap_or(false);
        let mut out = MovedKept::new();
        let scan = self.scan;
        for &ord in held.kept() {
            let shape = element(scan, ord)?;
            if shape.parent == 0 || is_gone(ord) || !is_gone(shape.parent) {
                continue;
            }
            // The list it goes to: the first list up from the group that stays.
            let mut list = shape.parent;
            let mut steps = 0usize;
            while list != 0 && is_gone(list) {
                list = element(scan, list)?.parent;
                steps += 1;
                if steps > scan.shapes.len() {
                    return Err(WriteError::Mismatch("a kept element is inside no list"));
                }
            }
            let at = if list == 0 { ListAt::Page } else { ListAt::File(list) };
            // The sibling after it that goes to the same list: it goes in front of that one; else at the end.
            let siblings = self.file_kids.get(shape.parent as usize).map_or(&[][..], Vec::as_slice);
            let from = siblings.partition_point(|o| *o <= ord);
            let after = siblings.get(from..).unwrap_or_default();
            self.ed.work.charge_steps(after.len())?;
            let before = after.iter().copied().find(|o| self.homes.get(o) == Some(&at));
            out.entry(list).or_default().push((before, ord));
        }
        Ok(out)
    }

    /// The elements of a list of the file (`list` 0 for the page): what stays, what goes after what, and the face of the group.
    fn file_list(&mut self, list: u32, items: &'d [Item], moved_kept: &MovedKept) -> Result<(), WriteError> {
        let scan = self.scan;
        let group = if list == 0 { None } else { Some(*element(scan, list)?) };
        // What the list holds in the file, in file order, and what of it stays in the list.
        let file: Vec<u32> = self.file_kids.get(list as usize).cloned().unwrap_or_default();
        self.ed.work.charge_steps(file.len().saturating_add(items.len()))?;
        let fixed: Vec<u32> = self.children.get(list as usize).cloned().unwrap_or_default();
        let place: HashMap<u32, usize> = file.iter().enumerate().map(|(i, o)| (*o, i)).collect();
        // The shapes of the model that are in this list in the file too, by the places they had: the longest run that keeps its order stays.
        let own: Vec<(u32, usize)> = items
            .iter()
            .filter_map(|item| match item {
                Item::File(ord) => place.get(ord).map(|p| (*ord, *p)),
                Item::New(_) => None,
            })
            .collect();
        let positions: Vec<usize> = own.iter().map(|(_, p)| *p).collect();
        let run: HashSet<usize> = longest_run(&positions).into_iter().collect();
        let stay: HashSet<u32> = own.iter().filter(|(_, p)| run.contains(p)).map(|(o, _)| *o).collect();
        // Where the list starts: before its first element, or, behind a face that is first, after it; an empty element is opened.
        let empty = group.is_some_and(|g| g.close_start == g.end);
        let face_first = list != 0 && self.faces.contains(&list.saturating_add(1)) && fixed.first().copied() == Some(list.saturating_add(1));
        let start = match group {
            None => file.first().map(|o| element(scan, *o).map(|s| s.lead)).transpose()?.unwrap_or_else(|| scan.first_place.unwrap_or(scan.open.1)),
            Some(g) if empty => g.open.1.saturating_sub(2),
            Some(g) if face_first => element(scan, list + 1).map(|s| s.end).unwrap_or(g.close_start),
            Some(g) => file.first().map(|o| element(scan, *o).map(|s| s.lead)).transpose()?.unwrap_or(g.close_start),
        };
        let first_stayer = items.iter().find_map(|item| match item {
            Item::File(ord) if stay.contains(ord) => Some(*ord),
            _ => None,
        });
        let before_first = match first_stayer {
            Some(ord) => element(scan, ord)?.lead,
            None => start,
        };
        // A face added behind the members goes first.
        let added = self.added.get(&list).copied();
        let mut puts: Vec<Put> = Vec::new();
        if empty && !items.is_empty() {
            let g = group.ok_or(WriteError::Mismatch("a page has no group to open"))?;
            self.ed.splicer.insert(g.open.1.saturating_sub(2), ">".to_owned());
        }
        if let Some(edit) = added.filter(|e| e.now.as_ref().is_some_and(|n| n.face.behind)) {
            let at = if empty { start } else { file.first().map(|o| element(scan, *o).map(|s| s.lead)).transpose()?.unwrap_or(start) };
            self.add_face(list, edit, at, &mut puts)?;
        }
        let kept_here = moved_kept.get(&list).map_or(&[][..], Vec::as_slice);
        let mut anchor: Option<usize> = None;
        for item in items {
            if let Item::File(ord) = item
                && stay.contains(ord)
            {
                anchor = Some(element(scan, *ord)?.end);
                continue;
            }
            let at = anchor.unwrap_or(before_first);
            // The kept elements that go in front of this shape go where it does, before it.
            if let Item::File(ord) = item {
                for &(_, kept) in kept_here.iter().filter(|(before, _)| *before == Some(*ord)) {
                    self.put(list, Item::File(kept), at, &mut puts)?;
                }
            }
            self.put(list, *item, at, &mut puts)?;
        }
        // The kept elements with no shape of theirs to go before, at the end of what the list is given.
        for &(before, kept) in kept_here.iter().filter(|(b, _)| b.is_none_or(|o| stay.contains(&o))) {
            let at = match before {
                Some(o) => element(scan, o)?.lead,
                None => anchor.unwrap_or(before_first),
            };
            self.put(list, Item::File(kept), at, &mut puts)?;
        }
        if let Some(edit) = added.filter(|e| e.now.as_ref().is_some_and(|n| !n.face.behind)) {
            let at = if empty { start } else { group.map_or(start, |g| g.close_start) };
            self.add_face(list, edit, at, &mut puts)?;
        }
        if let Some(g) = group.filter(|_| empty && !items.is_empty()) {
            let name = self.qname(&g)?;
            let at = g.open.1.saturating_sub(2);
            self.ed.splicer.insert(at, format!("</{name}>"));
            self.ed.splicer.remove(at, g.open.1);
        }
        // The elements of the list as the document will hold them: what stays where it is, and what is put among it.
        let mut order: Vec<(usize, u8, usize, u32)> = Vec::new();
        order.try_reserve_exact(fixed.len() + stay.len() + puts.len()).map_err(|_| starved(puts.len()))?;
        for ord in fixed.iter().copied().chain(stay.iter().copied()) {
            order.push((element(scan, ord)?.lead, 1, 0, ord));
        }
        order.extend(puts.iter().map(|p| (p.at, 0, p.seq, p.item)));
        order.sort_unstable();
        if let Some(slot) = self.children.get_mut(list as usize) {
            *slot = order.into_iter().map(|(_, _, _, ord)| ord).collect();
        }
        Ok(())
    }

    /// The qualified name of the element, as written.
    fn qname(&self, shape: &ScanShape) -> Result<String, WriteError> {
        let bytes = self.ed.bytes.get(shape.open.0.saturating_add(1)..shape.open.1).unwrap_or_default();
        let name: Vec<u8> = bytes.iter().copied().take_while(|b| !b.is_ascii_whitespace() && *b != b'/' && *b != b'>').collect();
        String::from_utf8(name).map_err(|_| WriteError::Mismatch("an element's name is not text"))
    }

    /// Puts `item` at `at` of the source, in the list `list` of the file, noting the element it is for the list's order.
    fn put(&mut self, list: u32, item: Item, at: usize, puts: &mut Vec<Put>) -> Result<(), WriteError> {
        let number = self.number(item);
        let chain = self.chain(list)?;
        self.emit(item, at, &chain)?;
        self.seq += 1;
        puts.try_reserve(1).map_err(|_| starved(puts.len()))?;
        puts.push(Put { at, seq: self.seq, item: number });
        Ok(())
    }

    fn number(&self, item: Item) -> u32 {
        match item {
            Item::File(ord) => ord,
            Item::New(k) => u32::try_from(self.pseudo + k).unwrap_or(u32::MAX),
        }
    }

    /// The groups of the file around an element in the list `list` of the file, the list's own among them.
    fn chain(&mut self, list: u32) -> Result<HashSet<u32>, WriteError> {
        let mut out = HashSet::new();
        let mut at = list;
        while at != 0 && out.insert(at) {
            at = match self.homes.get(&at) {
                Some(ListAt::File(up)) => *up,
                _ => 0,
            };
            self.ed.work.charge_steps(1)?;
        }
        Ok(out)
    }

    /// Emits `item` at `at`, where the groups of the file around it are `chain`: an element of the file is moved there, a new shape is written there, and a new group with elements of the file
    /// in it is written around them. A stack of what is still to emit, so no tree makes it recurse.
    fn emit(&mut self, item: Item, at: usize, chain: &HashSet<u32>) -> Result<(), WriteError> {
        let tree = self.tree;
        let mut stack: Vec<Emit> = vec![Emit::Item(item)];
        while let Some(next) = stack.pop() {
            match next {
                Emit::Text(text) => self.ed.splicer.insert(at, text),
                Emit::Item(Item::File(ord)) => {
                    let shape = *element(self.scan, ord)?;
                    self.declarations(&shape, chain)?;
                    self.ed.splicer.move_unit((shape.lead, shape.end), at);
                }
                Emit::Item(Item::New(k)) => {
                    let text = self.texts.get_mut(k).and_then(Option::take).ok_or(WriteError::Mismatch("a new shape is put twice"))?;
                    self.ed.splicer.insert(at, text);
                    let Some(tail) = self.wrote.get_mut(k).and_then(|w| w.tail.take()) else { continue };
                    let members = tree.items(ListAt::New(k)).unwrap_or_default();
                    stack.try_reserve(members.len() + 1).map_err(|_| starved(members.len()))?;
                    stack.push(Emit::Text(tail));
                    stack.extend(members.iter().rev().map(|m| Emit::Item(*m)));
                }
            }
        }
        Ok(())
    }

    /// Declares on the element of the file `shape`, which moves to a place whose groups of the file are `chain`, the prefixes the groups it leaves declare for it; and refuses a move into a
    /// group that binds a prefix the element uses.
    fn declarations(&mut self, shape: &ScanShape, chain: &HashSet<u32>) -> Result<(), WriteError> {
        // The groups around the element in the file, the nearest first.
        let mut left: Vec<u32> = Vec::new();
        let mut old: HashSet<u32> = HashSet::new();
        let mut at = shape.parent;
        while at != 0 && old.insert(at) {
            if !chain.contains(&at) {
                left.push(at);
            }
            at = element(self.scan, at)?.parent;
        }
        let entered: Vec<u32> = chain.iter().copied().filter(|g| !old.contains(g)).collect();
        if left.is_empty() && entered.is_empty() {
            return Ok(());
        }
        let mut own: HashSet<String> = self.declarations_of(shape)?.into_iter().map(|(p, _)| p).collect();
        let bytes = self.ed.bytes;
        let unit = bytes.get(shape.open.0..shape.end).unwrap_or_default();
        let end = shape.open.1.saturating_sub(if shape.close_start == shape.end { 2 } else { 1 });
        for group in left {
            for (prefix, uri) in self.declared_by(group)? {
                if prefix.is_empty() {
                    return Err(WriteError::Unsupported(WORDS_NAMESPACES));
                }
                if own.insert(prefix.clone()) {
                    self.ed.splicer.declare(shape.open.0, end, &prefix, &uri);
                }
            }
        }
        for group in entered {
            for (prefix, _) in self.declared_by(group)? {
                let named = format!("{prefix}:");
                self.ed.work.charge_copy(unit.len(), self.ed.limits)?;
                if !own.contains(&prefix) && (prefix.is_empty() || unit.windows(named.len()).any(|w| w == named.as_bytes())) {
                    return Err(WriteError::Unsupported(WORDS_NAMESPACES));
                }
            }
        }
        Ok(())
    }

    /// The prefixes the start tag of the element declares, each with its URI.
    fn declarations_of(&mut self, shape: &ScanShape) -> Result<Vec<(String, String)>, WriteError> {
        let bytes = self.ed.bytes;
        self.ed.work.charge_attribute_bytes(shape.open.1 - shape.open.0)?;
        let mut spans: Vec<AttrSpan> = Vec::new();
        if tag_attributes(bytes, shape.open.0, shape.open.1, &mut spans).is_none() {
            return Err(WriteError::Mismatch("a start tag the writer cannot read the attributes of"));
        }
        Ok(spans
            .iter()
            .filter_map(|a| {
                let name = std::str::from_utf8(bytes.get(a.name.0..a.name.1)?).ok()?;
                let prefix = if name == "xmlns" { "" } else { name.strip_prefix("xmlns:")? };
                Some((prefix.to_owned(), crate::package::unescape(bytes.get(a.value.0..a.value.1)?)))
            })
            .collect())
    }

    fn declared_by(&mut self, group: u32) -> Result<Vec<(String, String)>, WriteError> {
        if let Some(held) = self.declared.get(&group) {
            return Ok(held.clone());
        }
        let shape = *element(self.scan, group)?;
        let found = self.declarations_of(&shape)?;
        self.declared.insert(group, found.clone());
        Ok(found)
    }

    /// Writes the face `edit` adds to the group `list` at `at`, numbered past every other element, and notes it for the list's order.
    fn add_face(&mut self, list: u32, edit: &'d FaceEdit, at: usize, puts: &mut Vec<Put>) -> Result<(), WriteError> {
        let scope = element(self.scan, list)?.scope;
        let text = write_face(self.ed, self.scan, self.diff, edit, scope)?;
        let Some(text) = text else { return Ok(()) };
        self.ed.splicer.insert(at, text);
        let number = u32::try_from(self.children.len()).unwrap_or(u32::MAX);
        self.children.try_reserve(1).map_err(|_| starved(self.children.len()))?;
        self.children.push(Vec::new());
        self.seq += 1;
        puts.try_reserve(1).map_err(|_| starved(puts.len()))?;
        puts.push(Put { at, seq: self.seq, item: number });
        Ok(())
    }

    /// A new group's list: its members in the model's order, with the face it was written with first or last.
    fn new_list(&mut self, k: usize, items: &[Item]) -> Result<(), WriteError> {
        let mut order: Vec<u32> = items.iter().map(|item| self.number(*item)).collect();
        if let Some(behind) = self.wrote.get(k).and_then(|w| w.face) {
            let number = u32::try_from(self.children.len()).unwrap_or(u32::MAX);
            self.children.try_reserve(1).map_err(|_| starved(self.children.len()))?;
            self.children.push(Vec::new());
            if behind {
                order.insert(0, number);
            } else {
                order.push(number);
            }
        }
        let at = self.pseudo + k;
        if let Some(slot) = self.children.get_mut(at) {
            *slot = order;
        }
        Ok(())
    }
}
