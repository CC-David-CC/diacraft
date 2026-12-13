//! The Protection locks: where an edit a person asks for meets a shape's locks (owner ruling, 2026-11-30: "DiaCraft honours every
//! Protection lock as the reference does"; and each lock's rows; `docs/editing-commands.md`).
//!
//! This is the one place the rules are read: every route of a lock asks here, as every move asks `move_lock`.
//!
//! * **When a lock is on.** When its value is not 0: the value its formula works out to now, on the shape or inherited from its master or the root style
//!   (`style-any`); an error reads 0.
//! * **What a lock bars.** The commands a person or a program runs (the window, the control channel, MCP and the command line reach one registry), never a write in
//!   the ShapeSheet (`sheet.set_cell` and its kin), and never a layout, glue or a theme (each follows its own rules).
//! * **How a route answers** (the project rule): a shape a lock bars is **passed over**, the shapes that are free are acted on, and the answer lists the ones passed
//!   over (`locked`) with words that say why (`says`, [`passed_words`]). When every shape named is passed over, the command is refused in those words and changes nothing:
//!   no undo step.

use std::collections::{HashSet, VecDeque};

use diacraft_doc::{Document, RawNode, ShapeRef, SheetRef};

use super::Problem;
use super::container::Holders;
use super::read::Reader;
use super::scan;

/// A Protection lock (section `Protection`) that one of the routes here reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lock {
    /// `LockWidth`: the width is kept in sizing, and a line keeps its length and its direction.
    Width,
    /// `LockHeight`: the height is kept in sizing.
    Height,
    /// `LockAspect`: sized in proportion only.
    Aspect,
    /// `LockRotate`: not turned, and not flipped (the owner ruling takes flips in, the project rule flipped).
    Rotate,
    /// `LockBegin`: a line's begin point stays put.
    Begin,
    /// `LockEnd`: a line's end point stays put.
    End,
    /// `LockDelete`: not deleted.
    Delete,
    /// `LockSelect`: not selected, while Protect Document's shapes are on.
    Select,
    /// `LockFormat`: not formatted.
    Format,
    /// `LockCustProp`: Define Shape Data is off for it.
    CustProp,
    /// `LockGroup`: not ungrouped, and its members are not deleted, taken out or added to.
    Group,
    /// `LockFromGroupFormat`: a format given to its group does not reach it.
    FromGroupFormat,
}

impl Lock {
    /// The cell that holds the lock.
    pub const fn cell(self) -> &'static str {
        match self {
            Lock::Width => "LockWidth",
            Lock::Height => "LockHeight",
            Lock::Aspect => "LockAspect",
            Lock::Rotate => "LockRotate",
            Lock::Begin => "LockBegin",
            Lock::End => "LockEnd",
            Lock::Delete => "LockDelete",
            Lock::Select => "LockSelect",
            Lock::Format => "LockFormat",
            Lock::CustProp => "LockCustProp",
            Lock::Group => "LockGroup",
            Lock::FromGroupFormat => "LockFromGroupFormat",
        }
    }

    /// What the lock is against, in the words "locked against ...".
    const fn against(self) -> &'static str {
        match self {
            Lock::Width => "changes to its width",
            Lock::Height => "changes to its height",
            Lock::Aspect => "sizing out of proportion",
            Lock::Rotate => "turning and flipping",
            Lock::Begin => "moving its begin point",
            Lock::End => "moving its end point",
            Lock::Delete => "deletion",
            Lock::Select => "selection",
            Lock::Format => "formatting",
            Lock::CustProp => "changes to its Shape Data fields",
            Lock::Group => "changes to its members",
            Lock::FromGroupFormat => "formatting from its group",
        }
    }
}

/// Whether `lock` is on for the shape `sheet` now: its value, its own or inherited, is not 0; a cell that holds none, and an error, read 0.
pub(crate) fn is_on(reader: &Reader<'_>, sheet: &SheetRef, lock: Lock) -> bool {
    let value = reader.number(sheet, lock.cell());
    value != 0.0 && !value.is_nan()
}

/// Why a shape named was passed over.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Why {
    /// Its own lock.
    Own(Lock),
    /// It holds a shape, `member` by its name, whose lock bars the act: a group deleted with a member locked against deletion under [`GroupDelete::Refuse`], and a list that
    /// holds such a shape, or a container that holds such a list, that stays for it ([`split_holders`]; a list may still give up its free items, [`measured_list`],
    /// and a container that holds a measured list may go with it, [`goes_with_its_lists`]).
    Holds { member: String, lock: Lock },
    /// It is in a group, `group` by its name, whose `LockGroup` keeps its members.
    InGroup { group: String },
}

/// A shape a command named that a lock made it pass over.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Passed {
    pub id: u32,
    /// The name it is shown by (its name, else its universal name, else `Sheet.<ID>`).
    pub name: String,
    pub why: Why,
}

impl Passed {
    /// The words of why: "is locked against deletion", "holds Sheet.4, which is locked against deletion", "is in Sheet.2, whose members are locked (`LockGroup`)".
    fn reason(&self) -> String {
        match &self.why {
            Why::Own(lock) => format!("is locked against {}", lock.against()),
            Why::Holds { member, lock } => format!("holds {member}, which is locked against {}", lock.against()),
            Why::InGroup { group } => format!("is in {group}, which is locked against {}", Lock::Group.against()),
        }
    }
}

/// The shapes a route names one at a time, as `shape.move` names them: one shape by its name and why, and "so it was not `done`"; several, up to five named with why, and
/// how many more. `None` when none was passed over.
pub fn passed_words(passed: &[Passed], done: &str) -> Option<String> {
    const NAMED: usize = 5;
    match passed {
        [] => None,
        [one] => Some(format!("{} {}, so it was not {done}", one.name, one.reason())),
        _ => {
            let named: Vec<String> = passed.iter().take(NAMED).map(|p| format!("{} ({})", p.name, p.reason())).collect();
            let more = passed.len().saturating_sub(NAMED);
            let tail = if more > 0 { format!(", and {more} more") } else { String::new() };
            Some(format!("{} shapes were not {done}, as their locks say: {}{tail}", passed.len(), named.join(", ")))
        }
    }
}

/// How a refusal by a Protection lock ends: how to free the shape.
pub const CLEAR_LOCK: &str = "; a lock is cleared in the Protection dialog or the ShapeSheet";

/// The refusal of a route every shape of which was passed over: [`passed_words`], and how to free them. A route that passes some over and acts on the rest is not refused.
pub fn refusal(passed: &[Passed], done: &str) -> Problem {
    let words = passed_words(passed, done).unwrap_or_else(|| format!("nothing was {done}"));
    Problem::failed(format!("{words}{CLEAR_LOCK}"))
}

/// The name a shape is shown by in the words (`move_lock`'s).
pub(crate) fn name_of(doc: &Document, at: &ShapeRef, id: u32) -> String {
    super::move_lock::shown_name(doc, at, id)
}

/// The shapes `ids` named on a page, split by `lock` on each shape itself (the one partition): the `ID`s that are free, in the order named, and the shapes passed
/// over. An `ID` that is not on the page is kept with the free ones, for the command to refuse in its own words. Found in one walk of the page.
pub(crate) fn split_own(doc: &Document, page: u32, ids: &[u32], lock: Lock) -> Result<(Vec<u32>, Vec<Passed>), Problem> {
    if ids.is_empty() {
        return Ok((Vec::new(), Vec::new()));
    }
    let named = scan::Named::of(doc, page, ids.iter().copied())?;
    let reader = Reader::new(doc);
    let mut free = Vec::with_capacity(ids.len());
    let mut passed: Vec<Passed> = Vec::new();
    let mut seen: HashSet<u32> = HashSet::with_capacity(ids.len());
    for id in ids {
        match named.get(*id) {
            Some(at) if is_on(&reader, &SheetRef::Shape(at.clone()), lock) => {
                if seen.insert(*id) {
                    passed.push(Passed { id: *id, name: name_of(doc, at, *id), why: Why::Own(lock) });
                }
            }
            _ => free.push(*id),
        }
    }
    Ok((free, passed))
}

/// The shapes `ids` of a page by their names, each passed over for its own `lock` (for a route whose own code found which: `shape.rotate` and `shape.flip` leave the shapes their
/// `LockRotate` holds). An `ID` not on the page is named `Sheet.<ID>`.
pub(crate) fn passed_own(doc: &Document, page: u32, ids: &[u32], lock: Lock) -> Result<Vec<Passed>, Problem> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let named = scan::Named::of(doc, page, ids.iter().copied())?;
    Ok(ids
        .iter()
        .map(|id| Passed { id: *id, name: named.get(*id).map_or_else(|| format!("Sheet.{id}"), |at| name_of(doc, at, *id)), why: Why::Own(lock) })
        .collect())
}

/// Reads the locks of many shapes of one document, for a walk outside this module (`formatting`'s walk of a group's members).
pub(crate) struct LockReader<'a> {
    reader: Reader<'a>,
}

impl<'a> LockReader<'a> {
    pub(crate) fn new(doc: &'a Document) -> LockReader<'a> {
        LockReader { reader: Reader::new(doc) }
    }

    /// Whether `lock` is on for the shape at `at` ([`is_on`]).
    pub(crate) fn on(&self, at: &ShapeRef, lock: Lock) -> bool {
        is_on(&self.reader, &SheetRef::Shape(at.clone()), lock)
    }
}

/// The group above the shape at `at`, at any depth, that holds `LockGroup` (its members are not deleted, cut, taken out or grouped apart):
/// the nearest such group, by its name. `None` for a shape at the top of the page, and for one no group above holds the lock.
pub(crate) fn locked_group_above(doc: &Document, reader: &Reader<'_>, at: &ShapeRef) -> Option<String> {
    let depth = at.path.len();
    for keep in (1..depth).rev() {
        let group = ShapeRef { owner: at.owner, path: at.path.get(..keep)?.to_vec() };
        if is_on(reader, &SheetRef::Shape(group.clone()), Lock::Group) {
            let id = doc.shape(&group).map_or(0, |s| s.id);
            return Some(name_of(doc, &group, id));
        }
    }
    None
}

/// The most shapes inside one shape the delete's look at its members reads: a group's members to any depth, all on one budget for the call.
const MAX_LOOKED_INSIDE: usize = 200_000;

/// The first shape below `at` (its members, to any depth) whose `LockDelete` is on, by its name, charging `budget` for every shape looked at. `None` when none is, or the budget
/// ran out (a group too big to look through is not refused for it: the delete goes on, as before).
fn locked_member(doc: &Document, reader: &Reader<'_>, at: &ShapeRef, budget: &mut usize) -> Option<String> {
    let shape = doc.shape(at)?;
    let mut stack: Vec<ShapeRef> = (0..shape.children.len()).filter_map(|i| u32::try_from(i).ok()).map(|i| at.child(i)).collect();
    while let Some(member) = stack.pop() {
        if *budget == 0 {
            return None;
        }
        *budget -= 1;
        let Some(m) = doc.shape(&member).filter(|m| !m.del) else { continue };
        if is_on(reader, &SheetRef::Shape(member.clone()), Lock::Delete) {
            return Some(name_of(doc, &member, m.id));
        }
        if member.path.len() < super::MAX_GROUP_DEPTH {
            stack.extend((0..m.children.len()).filter_map(|i| u32::try_from(i).ok()).map(|i| member.child(i)));
        }
    }
    None
}

/// What a delete or a cut of a group does when a member of it, at any depth, holds `LockDelete` (`unknown` in the spec until the owner's ruling on Q37).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GroupDelete {
    /// The former project rule, "a group is deleted whole or not at all": the group is passed over, naming the member. Kept as a setting, tested, not used.
    Refuse,
    /// The group is deleted whole, the member with it; a locked shape selected by itself, a member inside its group or a shape at the top of the page, is not removed.
    Whole,
}

/// **The setting the commands use: [`GroupDelete::Whole`]**, observed (census) plus owner ruling, 2026-11-30: "Deleting or cutting a whole group removes it with
/// its members, even members with LockDelete = 1, in one undo step. A LockDelete = 1 shape selected on its own, whether a member inside its group or a top-level shape, is not
/// removed and gets no undo step. In a mixed selection, the shapes that are not locked are removed, and the locked ones (a group with its own LockDelete = 1, plus its members)
/// stay. Cut on a locked shape removes nothing, but still copies to the clipboard." And, the owner's own addition to the reference, which shows nothing: a short status-bar note
/// names the locked shapes that stayed (the answer's `says`), with no dialog.
pub const GROUP_DELETE: GroupDelete = GroupDelete::Whole;

/// The shapes a delete or a cut names, split by what the locks let it take ([`split_deletable`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Split {
    /// The free shapes, in the order named.
    pub(crate) free: Vec<u32>,
    /// The shapes passed over.
    pub(crate) passed: Vec<Passed>,
    /// Whether a free one holds members as a container does (only then is what it takes looked for: a walk of the page).
    pub(crate) holders: bool,
    /// The shapes passed over for their own `LockDelete` that hold members as a container or a list does: each still gives up the free shapes it holds.
    pub(crate) kept_holders: Vec<u32>,
}

/// The shapes `ids` a delete or a cut names, split by what the locks let it take: a shape whose `LockDelete` is on and a member
/// of a group that holds `LockGroup` at any level above it are passed over; a group that holds a member locked against deletion goes as `policy` says
/// ([`GroupDelete`]). A group that holds `LockGroup` itself is deleted. What the containers and the lists among the free ones take, and what the ones passed over
/// for their own `LockDelete` give up (`kept_holders`), the caller finds ([`deletable`]).
pub(crate) fn split_deletable(doc: &Document, page: u32, ids: &[u32], policy: GroupDelete) -> Result<Split, Problem> {
    if ids.is_empty() {
        return Ok(Split::default());
    }
    let named = scan::Named::of(doc, page, ids.iter().copied())?;
    let reader = Reader::new(doc);
    let mut split = Split { free: Vec::with_capacity(ids.len()), ..Split::default() };
    let mut seen: HashSet<u32> = HashSet::with_capacity(ids.len());
    let mut budget = MAX_LOOKED_INSIDE;
    for id in ids {
        let Some(at) = named.get(*id) else {
            split.free.push(*id);
            continue;
        };
        let why = if is_on(&reader, &SheetRef::Shape(at.clone()), Lock::Delete) {
            Some(Why::Own(Lock::Delete))
        } else if let Some(group) = locked_group_above(doc, &reader, at) {
            Some(Why::InGroup { group })
        } else if policy == GroupDelete::Refuse {
            locked_member(doc, &reader, at, &mut budget).map(|member| Why::Holds { member, lock: Lock::Delete })
        } else {
            None
        };
        match why {
            Some(why) => {
                if seen.insert(*id) {
                    if why == Why::Own(Lock::Delete) && super::container::holds_members(&reader, Some(at.clone()))? {
                        split.kept_holders.push(*id);
                    }
                    split.passed.push(Passed { id: *id, name: name_of(doc, at, *id), why });
                }
            }
            None => {
                split.holders = split.holders || super::container::holds_members(&reader, Some(at.clone()))?;
                split.free.push(*id);
            }
        }
    }
    Ok(split)
}

/// The shapes inside the shape `id`, to any depth, itself left out, each once, in the order a walk breadth first finds them: what a delete of a container takes.
fn all_inside(holders: &Holders<'_>, id: u32) -> Result<Vec<u32>, Problem> {
    let mut seen: HashSet<u32> = std::iter::once(id).collect();
    let mut found: Vec<u32> = Vec::new();
    let mut queue: VecDeque<u32> = std::iter::once(id).collect();
    while let Some(next) = queue.pop_front() {
        for member in holders.parts(next)? {
            if seen.insert(member) {
                found.push(member);
                queue.push_back(member);
            }
        }
    }
    Ok(found)
}

/// Whether the shape `id`'s own `LockDelete` is on.
fn delete_locked(holders: &Holders<'_>, reader: &Reader<'_>, id: u32) -> bool {
    holders.shape_ref(id).is_some_and(|at| is_on(reader, &SheetRef::Shape(at), Lock::Delete))
}

/// Whether the shape `id` is a line or a connector (one-dimensional). An `ID` that is no shape of the page's list counts as one.
fn is_line(holders: &Holders<'_>, reader: &Reader<'_>, id: u32) -> bool {
    holders.shape_ref(id).is_none_or(|at| reader.is_one_d(&SheetRef::Shape(at)))
}

/// The first shape locked against deletion that a list at or below `root` holds, to any depth, a list whose own `LockDelete` is off. `None` when no such list holds one.
fn locked_in_a_list(holders: &Holders<'_>, reader: &Reader<'_>, root: u32) -> Result<Option<u32>, Problem> {
    let locked = |id: u32| delete_locked(holders, reader, id);
    let mut below = all_inside(holders, root)?;
    if !below.iter().any(|id| locked(*id)) {
        return Ok(None);
    }
    below.insert(0, root);
    for list in below {
        if holders.is_list(list)?
            && !locked(list)
            && let Some(found) = all_inside(holders, list)?.into_iter().find(|id| locked(*id))
        {
            return Ok(Some(found));
        }
    }
    Ok(None)
}

/// The words of why `id` is passed over, holding `member` which is locked against deletion.
fn holds_locked(doc: &Document, holders: &Holders<'_>, id: u32, member: u32) -> Passed {
    let name = |shape: u32| holders.shape_ref(shape).map_or_else(|| format!("Sheet.{shape}"), |at| name_of(doc, &at, shape));
    Passed { id, name: name(id), why: Why::Holds { member: name(member), lock: Lock::Delete } }
}

/// The items of a list, each with whether it is locked, when the list is **the one case census measured** (observed, F743; owner ruling, 2026-12-03): it has a locked
/// item and a free one, it is not under Lock Container or on a locked layer, and no free item holds a shape locked against deletion at any depth. Such a list selected itself stays
/// with its locked items and gives up its free ones ([`keep_measured`]), and a container selected that holds it goes with it ([`goes_with_its_lists`]): one measure serves both
/// rules. `None` for every other list, and for a shape that is no list, which stays whole until its census question is answered (every item locked). A locked shape inside a
/// free lane is the second case that the census measured, and has a measure of its own ([`locked_in_free_lanes`]).
fn measured_list(holders: &Holders<'_>, reader: &Reader<'_>, id: u32) -> Result<Option<Vec<(u32, bool)>>, Problem> {
    if !holders.is_list(id)? || holders.keeps(id)? {
        return Ok(None);
    }
    let locked = |id: u32| delete_locked(holders, reader, id);
    let items: Vec<(u32, bool)> = holders.parts(id)?.into_iter().map(|item| (item, locked(item))).collect();
    if items.iter().all(|(_, locked)| *locked) || items.iter().all(|(_, locked)| !*locked) {
        return Ok(None);
    }
    for (item, _) in items.iter().filter(|(_, locked)| !*locked) {
        if all_inside(holders, *item)?.into_iter().any(locked) {
            return Ok(None);
        }
    }
    Ok(Some(items))
}

/// The locked shapes that the free lanes of `list` hold, when `list`, selected itself, is **the second case that the census measured**: a locked shape inside a free lane (observed,
/// census, F859; owner ruling, 2026-12-03). It holds when `list` is the list of lanes of a Cross-Functional Flowchart that is no pool's ([`Holders::flowchart_of`]), the
/// list's own `LockDelete` is 0, neither the list nor the frame keeps what it holds (Lock Container on the list, a locked layer on either: project rule, the lead's decision, 2026-12-03), no shape of
/// the flowchart but the list is selected, and the lanes are as [`locked_of_the_lanes`] says. `None` in every other case, which stays as it was (project rule, census Q7 (r)). What
/// is not asked: how many lanes and locked shapes there are, what free shapes the lanes hold, the frame's own lock and the phases. The frame asked for such a shape is a flowchart
/// asked as one ([`asked_as_one`]).
fn locked_in_free_lanes(holders: &Holders<'_>, reader: &Reader<'_>, list: u32, selected: &HashSet<u32>) -> Result<Option<HashSet<u32>>, Problem> {
    let Some((frame, _)) = holders.flowchart_of(list)? else { return Ok(None) };
    if delete_locked(holders, reader, list)
        || holders.keeps(list)?
        || holders.keeps(frame)?
        || !alone_of_the_flowchart(holders, frame, list, selected)?
    {
        return Ok(None);
    }
    locked_of_the_lanes(holders, reader, list)
}

/// Whether `asked` is the one shape of the flowchart of the frame `frame` among the shapes `selected`: no other shape inside the frame, at any depth, nor the frame, is selected.
fn alone_of_the_flowchart(holders: &Holders<'_>, frame: u32, asked: u32, selected: &HashSet<u32>) -> Result<bool, Problem> {
    let mut flowchart = all_inside(holders, frame)?;
    flowchart.push(frame);
    Ok(!flowchart.into_iter().any(|id| id != asked && selected.contains(&id)))
}

/// The locked shapes inside the list of lanes `list`, when its lanes are as the census saw them: no lane has `LockDelete`, at least one lane holds a locked shape and
/// at least one holds none, and every locked shape inside the list stands in a lane itself, holds no shape of its own and is not one-dimensional. `None` otherwise. The lanes are
/// the list's items alone: a list of a file names the shape in a lane as its member too.
fn locked_of_the_lanes(holders: &Holders<'_>, reader: &Reader<'_>, list: u32) -> Result<Option<HashSet<u32>>, Problem> {
    let locked = |id: u32| delete_locked(holders, reader, id);
    let (mut direct, mut with_one, mut with_none) = (HashSet::new(), false, false);
    for lane in holders.list_members_of(list)? {
        if locked(lane) {
            return Ok(None);
        }
        let held = holders.parts(lane)?;
        if held.iter().any(|id| locked(*id)) {
            with_one = true;
        } else {
            with_none = true;
        }
        direct.extend(held);
    }
    if !with_one || !with_none {
        return Ok(None);
    }
    let found: HashSet<u32> = all_inside(holders, list)?.into_iter().filter(|id| locked(*id)).collect();
    for id in &found {
        if is_line(holders, reader, *id) || !direct.contains(id) || !holders.parts(*id)?.is_empty() {
            return Ok(None);
        }
    }
    Ok(Some(found))
}

/// The locked lanes that stay with all they hold when the frame `id`, selected itself, goes **and its flowchart is not asked as one** ([`asked_as_one`]): the cases no row reads, as
/// built since census the frame rider (F880), such as a list of phases with its own `LockDelete`, or a locked phase beside a locked lane. It holds when `id` is
/// the frame of the Cross-Functional Flowchart whose list of lanes it holds, no pool's, the list is the case [`measured_list`] accepts, no other shape of the flowchart is selected,
/// the frame does not keep what it holds (a locked layer, since its Lock Container is inert), and every shape in a locked lane stands in the lane itself, holds no shape of its own and is not
/// one-dimensional. Nothing in every other case. A locked lane that holds no shape is not listed here: it stays by its own lock.
fn lanes_kept_whole(holders: &Holders<'_>, reader: &Reader<'_>, id: u32, selected: &HashSet<u32>) -> Result<(Vec<u32>, HashSet<u32>), Problem> {
    let (mut lanes, mut covered) = (Vec::new(), HashSet::new());
    for list in holders.parts(id)? {
        if !holders.is_list(list)? || delete_locked(holders, reader, list) {
            continue;
        }
        let Some((frame, _)) = holders.flowchart_of(list)? else { continue };
        if frame != id || holders.keeps(id)? || !alone_of_the_flowchart(holders, id, id, selected)? || measured_list(holders, reader, list)?.is_none()
        {
            continue;
        }
        for lane in holders.list_members_of(list)?.into_iter().filter(|lane| delete_locked(holders, reader, *lane)) {
            let held: HashSet<u32> = holders.parts(lane)?.into_iter().collect();
            if held.is_empty() {
                continue;
            }
            for shape in all_inside(holders, lane)? {
                if is_line(holders, reader, shape) || !held.contains(&shape) || !holders.parts(shape)?.is_empty() {
                    return Ok((Vec::new(), HashSet::new()));
                }
            }
            covered.insert(lane);
            covered.extend(held);
            lanes.push(lane);
        }
    }
    Ok((lanes, covered))
}

/// A cross-functional flowchart's parts, as [`asked_as_one`] reads them.
struct Flowchart {
    frame: u32,
    /// The list of lanes.
    list: u32,
    /// The list of phases, which a flowchart may lack.
    phases: Option<u32>,
    /// Every shape inside the frame, at any depth.
    inside: Vec<u32>,
}

/// The lanes of a flowchart's list of lanes and what they hold, as [`asked_as_one`] reads them.
struct Lanes {
    /// The lanes, in the order the list names them.
    all: Vec<u32>,
    /// The lanes with `LockDelete`.
    locked: Vec<u32>,
    /// Everything a locked lane holds, at any depth.
    covered: HashSet<u32>,
    /// What a lane without `LockDelete` holds itself.
    in_free: HashSet<u32>,
}

impl Lanes {
    fn read(holders: &Holders<'_>, reader: &Reader<'_>, list: u32) -> Result<Lanes, Problem> {
        let all = holders.list_members_of(list)?;
        let (mut locked, mut covered, mut in_free) = (Vec::new(), HashSet::new(), HashSet::new());
        for lane in &all {
            if delete_locked(holders, reader, *lane) {
                locked.push(*lane);
                covered.extend(all_inside(holders, *lane)?);
            } else {
                in_free.extend(holders.parts(*lane)?);
            }
        }
        Ok(Lanes { all, locked, covered, in_free })
    }
}

/// Whether the shapes `selected` ask the flowchart of the frame `frame` **as one** (observed, census; owner ruling,
/// 2026-12-03): the frame with nothing else of the flowchart (**the frame alone**, [`frame_alone`]), or with every shape inside it (**Select
/// All**, [`whole_selected`]; what is selected outside every flowchart goes by its own rules beside it), or with its list of lanes and nothing else at all ([`frame_and_list`], census
/// F882). Then the frame, its list of lanes and its list of phases go with all that is inside the frame but what is locked against deletion: a locked lane, phase or shape in a lane
/// stays, and a locked lane keeps all it holds, at any depth, but a free shape that is selected itself. A BPMN pool is never asked so ([`Holders::flowchart_of`]).
/// → `None` when the flowchart is not asked as one, so that each shape selected is asked by its own rule (the frame by [`goes_with_its_lists`]); else the locked lanes that stay with
/// all they hold, which the caller keeps before it walks ([`keep_item`]). What no row reads stays as built, each case a small predicate for the seed that reads it to delete.
fn asked_as_one(holders: &Holders<'_>, reader: &Reader<'_>, frame: u32, selected: &HashSet<u32>) -> Result<Option<Vec<u32>>, Problem> {
    for list in holders.parts(frame)? {
        if !holders.is_list(list)? {
            continue;
        }
        let Some((of, phases)) = holders.flowchart_of(list)? else { continue };
        if of != frame {
            continue;
        }
        let inside = all_inside(holders, frame)?;
        let named = inside.iter().filter(|id| selected.contains(id)).count();
        let chart = Flowchart { frame, list, phases, inside };
        return if named == 0 {
            frame_alone(holders, reader, &chart)
        } else if named == chart.inside.len() {
            whole_selected(holders, reader, &chart)
        } else if selected.len() == 2 && selected.contains(&list) {
            frame_and_list(holders, reader, &chart)
        } else {
            Ok(None)
        };
    }
    Ok(None)
}

/// Whether the frame and the two lists of `chart` let it be asked as one: none has `LockDelete` (the list of lanes with its own lock is 's), the frame
/// is on no locked layer, and the list of lanes is under neither Lock Container nor a locked layer (as built). **Lock Container on the frame is not asked**
/// (observed, case 12: it changes nothing in what the frame's delete takes).
fn frame_and_lists_are_free(holders: &Holders<'_>, reader: &Reader<'_>, chart: &Flowchart) -> Result<bool, Problem> {
    let locked = |id: u32| delete_locked(holders, reader, id);
    let own = locked(chart.frame) || locked(chart.list) || chart.phases.is_some_and(locked);
    Ok(!own && !holders.on_locked_layer(chart.frame)? && !holders.keeps(chart.list)?)
}

/// Whether a phase of `chart` is locked against deletion.
fn a_phase_is_locked(holders: &Holders<'_>, reader: &Reader<'_>, chart: &Flowchart) -> Result<bool, Problem> {
    let Some(phases) = chart.phases else { return Ok(false) };
    Ok(holders.list_members_of(phases)?.into_iter().any(|phase| delete_locked(holders, reader, phase)))
}

/// The cases no row reads that the frame alone and Select All share, each as built: a flowchart of one lane with a locked shape in it, a locked phase together
/// with a locked shape standing in a free lane (case 17), and a locked phase under Lock Container or on a locked layer of the list of phases.
fn read_by_no_row(holders: &Holders<'_>, reader: &Reader<'_>, chart: &Flowchart, lanes: &Lanes) -> Result<bool, Problem> {
    let locked = |id: u32| delete_locked(holders, reader, id);
    if let [only] = lanes.all.as_slice()
        && all_inside(holders, *only)?.into_iter().any(locked)
    {
        return Ok(true);
    }
    if !a_phase_is_locked(holders, reader, chart)? {
        return Ok(false);
    }
    let kept = match chart.phases {
        Some(phases) => holders.keeps(phases)?,
        None => false,
    };
    Ok(kept || lanes.in_free.iter().any(|id| locked(*id)))
}

/// **The frame alone**: the frame of `chart` selected with nothing else of the flowchart. Every locked lane keeps all it holds (observed, F880, and 11), every
/// locked phase and every locked shape standing in a free lane stays alone (F887, F890, cases 8 to 10). As built, since no row reads them, besides [`frame_and_lists_are_free`] and
/// [`read_by_no_row`]: a locked lane with a locked phase (census question Q7 (y) 1), a line or a connector that a locked lane holds, a locked shape deeper than a
/// free lane, holding shapes or a line (cases 14 and 15; Q7 (y) 4), and a locked shape that the frame holds in no lane (Q7 (y) 5). → the locked lanes.
fn frame_alone(holders: &Holders<'_>, reader: &Reader<'_>, chart: &Flowchart) -> Result<Option<Vec<u32>>, Problem> {
    if !frame_and_lists_are_free(holders, reader, chart)? {
        return Ok(None);
    }
    let lanes = Lanes::read(holders, reader, chart.list)?;
    if read_by_no_row(holders, reader, chart, &lanes)? || (!lanes.locked.is_empty() && a_phase_is_locked(holders, reader, chart)?) {
        return Ok(None);
    }
    if lanes.covered.iter().any(|id| is_line(holders, reader, *id)) {
        return Ok(None);
    }
    // Every locked shape but a lane and a phase is held by a locked lane, or stands in a free lane itself, holds nothing and is no line.
    let parts = lists_and_items(holders, chart)?;
    for id in chart.inside.iter().filter(|id| !parts.contains(id) && delete_locked(holders, reader, **id)) {
        let alone = lanes.in_free.contains(id) && !is_line(holders, reader, *id) && holders.parts(*id)?.is_empty();
        if !alone && !lanes.covered.contains(id) {
            return Ok(None);
        }
    }
    Ok(Some(lanes.locked))
}

/// **Select All**: the frame of `chart` selected with every shape inside it. Each shape selected goes unless its own lock keeps it, so a locked lane keeps its locked shapes alone
/// (observed, F926 and F927), and every locked phase and locked shape standing in a lane stays. As built, since no row reads them, besides
/// [`frame_and_lists_are_free`] and [`read_by_no_row`]: every lane locked (census question Q7 (y) 2), and a flowchart that holds anything but its lists, their items and shapes
/// standing in a lane that hold nothing and are no line ([`holds_only_lane_shapes`]): a container or a line that a locked lane holds (Q7 (y) 3), a locked shape deeper
/// than a lane, holding shapes or a line (cases 14 and 15; Q7 (y) 4), a locked shape the frame holds in no lane (Q7 (y) 5) and, as pin them, a free container
/// or line in a free lane and a free shape the frame holds in no lane. → the locked lanes.
fn whole_selected(holders: &Holders<'_>, reader: &Reader<'_>, chart: &Flowchart) -> Result<Option<Vec<u32>>, Problem> {
    if !frame_and_lists_are_free(holders, reader, chart)? {
        return Ok(None);
    }
    let lanes = Lanes::read(holders, reader, chart.list)?;
    let every_lane_locked = !lanes.all.is_empty() && lanes.locked.len() == lanes.all.len();
    if every_lane_locked || read_by_no_row(holders, reader, chart, &lanes)? || !holds_only_lane_shapes(holders, reader, chart)? {
        return Ok(None);
    }
    Ok(Some(lanes.locked))
}

/// **The frame of `chart` and its list of lanes, selected together with nothing else** (observed, census (a), F882; owner ruling, 2026-12-03). Project rules, as far as
/// no row reads more: the frame and its lists are free ([`frame_and_lists_are_free`], and Lock Container on the frame is not asked), the list is the case
/// [`measured_list`] accepts with exactly one locked lane, which is the one shape inside the frame locked against deletion, and no lane holds a shape. → no lane to keep apart: the
/// list is selected, so its walk asks each lane.
fn frame_and_list(holders: &Holders<'_>, reader: &Reader<'_>, chart: &Flowchart) -> Result<Option<Vec<u32>>, Problem> {
    let locked = |id: u32| delete_locked(holders, reader, id);
    if !frame_and_lists_are_free(holders, reader, chart)? || holders.keeps(chart.frame)? || measured_list(holders, reader, chart.list)?.is_none() {
        return Ok(None);
    }
    let lanes = holders.list_members_of(chart.list)?;
    if lanes.iter().filter(|lane| locked(**lane)).count() != 1 || chart.inside.iter().any(|id| locked(*id) && !lanes.contains(id)) {
        return Ok(None);
    }
    for lane in &lanes {
        if !holders.parts(*lane)?.is_empty() {
            return Ok(None);
        }
    }
    Ok(holds_only_lane_shapes(holders, reader, chart)?.then(Vec::new))
}

/// The list of lanes of `chart`, its lanes, its list of phases and the phases.
fn lists_and_items(holders: &Holders<'_>, chart: &Flowchart) -> Result<HashSet<u32>, Problem> {
    let mut parts: HashSet<u32> = std::iter::once(chart.list).chain(holders.list_members_of(chart.list)?).collect();
    if let Some(phases) = chart.phases {
        parts.insert(phases);
        parts.extend(holders.list_members_of(phases)?);
    }
    Ok(parts)
}

/// Whether the shapes inside the frame of `chart` are its lists, their items ([`lists_and_items`]) and shapes that stand in a lane itself, hold no shape and are not
/// one-dimensional (observed for a free rectangle in each lane, census, F926, and a locked one in the locked lane, F927; a locked one in a free lane). A file's
/// list of lanes and its phase name such a shape too, which is no hindrance.
fn holds_only_lane_shapes(holders: &Holders<'_>, reader: &Reader<'_>, chart: &Flowchart) -> Result<bool, Problem> {
    let parts = lists_and_items(holders, chart)?;
    let mut in_a_lane = HashSet::new();
    for lane in holders.list_members_of(chart.list)? {
        in_a_lane.extend(holders.parts(lane)?);
    }
    for id in chart.inside.iter().filter(|id| !parts.contains(id)) {
        if is_line(holders, reader, *id) || !in_a_lane.contains(id) || !holders.parts(*id)?.is_empty() {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Whether the shapes `selected` delete the frame `frame` of a BPMN pool that holds a shape locked against deletion (observed, census, F985,
/// (a), F1006, F1009 and F1010). **The pool goes, and no lock inside it keeps it.** A lane with `LockDelete` stays with all it holds, at any depth (observed, empty and with a free
/// rectangle in it). So does a lane that holds a locked shape at any depth (project rule: no row reads one). The other lanes go with what they hold (observed, F985). A locked
/// shape that is in no lane stays by its own lock. It holds when no other shape of the pool is selected, neither the frame nor the list of lanes keeps what it holds (Lock
/// Container, a locked layer) and the list of lanes has no `LockDelete` of its own.
/// → the lanes that stay, which the caller keeps before it walks ([`keep_lane`]). `None` for a shape that is no pool's frame, for a pool that holds no locked shape (it goes by
/// the common rule) and in every other case, which stays as it was. A frame with its own `LockDelete` is not asked: it is not among the free shapes.
fn pool_goes(holders: &Holders<'_>, reader: &Reader<'_>, frame: u32, selected: &HashSet<u32>) -> Result<Option<Vec<u32>>, Problem> {
    let locked = |id: &u32| delete_locked(holders, reader, *id);
    for list in holders.parts(frame)? {
        if !holders.is_list(list)? || holders.pool_of(list)? != Some(frame) {
            continue;
        }
        if locked(&list) || holders.keeps(list)? || holders.keeps(frame)? || !alone_of_the_flowchart(holders, frame, frame, selected)? {
            return Ok(None);
        }
        if !all_inside(holders, frame)?.iter().any(locked) {
            return Ok(None);
        }
        let mut stay = Vec::new();
        for lane in holders.list_members_of(list)? {
            if locked(&lane) || all_inside(holders, lane)?.iter().any(locked) {
                stay.push(lane);
            }
        }
        return Ok(Some(stay));
    }
    Ok(None)
}

/// Whether the container `id`, selected itself and holding a list with a locked shape, goes all the same (observed for a
/// Cross-Functional Flowchart's frame with one locked and one free lane, census, for a Classic container round a UML Class and a BPMN pool's frame; owner ruling,
/// 2026-12-03; how far it reaches is a project rule). **A flowchart's frame is asked as one first** ([`asked_as_one`]); this is asked of a container that is none, and of a frame in
/// the cases that no row reads, where it keeps what was built. It does when every list in it with its own `LockDelete` off and a locked shape in it is held by the container itself, is
/// the case [`measured_list`] accepts and has no locked item that holds a shape, and no list in it is among the shapes `selected`. A list with its own `LockDelete`, or with no locked
/// shape, is no hindrance. The kinds of container and list are not asked. A shape that is a list is not asked this: it keeps the list's rule. A locked lane that holds shapes
/// ([`lanes_kept_whole`]) may hold them, and a list whose locked shapes all stand in such a lane, as a file's list of phases does, is no hindrance. Every case that is not here stays
/// whole, until the census reads it.
/// → `None` when the container stays whole, else the locked lanes that stay with all they hold.
fn goes_with_its_lists(holders: &Holders<'_>, reader: &Reader<'_>, id: u32, selected: &HashSet<u32>) -> Result<Option<Vec<u32>>, Problem> {
    if holders.is_list(id)? {
        return Ok(None);
    }
    let (lanes, covered) = lanes_kept_whole(holders, reader, id, selected)?;
    let locked = |id: u32| delete_locked(holders, reader, id);
    let own: HashSet<u32> = holders.parts(id)?.into_iter().collect();
    for list in all_inside(holders, id)? {
        if !holders.is_list(list)? {
            continue;
        }
        // A list of the frame that is selected too keeps the frame (not asked for a flowchart's frame that [`asked_as_one`] accepts: [`split_holders`]).
        if selected.contains(&list) {
            return Ok(None);
        }
        if locked(list) || all_inside(holders, list)?.into_iter().all(|shape| !locked(shape) || covered.contains(&shape)) {
            continue;
        }
        if !own.contains(&list) {
            return Ok(None);
        }
        let Some(items) = measured_list(holders, reader, list)? else { return Ok(None) };
        for (item, item_locked) in items {
            if item_locked && !lanes.contains(&item) && !holders.parts(item)?.is_empty() {
                return Ok(None);
            }
        }
    }
    Ok(Some(lanes))
}

/// The frame that `list`, a list selected itself that goes, takes with it ("The list goes when all its items are free, and the whole flowchart goes with it":
/// observed for a flowchart's list of two free lanes, census; owner ruling, 2026-12-03; the conditions are a project rule). It is the frame of the Cross-Functional
/// Flowchart whose list of lanes `list` is ([`Holders::flowchart_of`], never a BPMN pool's), when its own `LockDelete` is 0, it is on no locked layer (its Lock Container is not asked)
/// and stands in no container, it holds nothing of its own but the list of lanes and the list of phases, and no shape of the list of phases is locked against deletion or on a locked
/// layer. `None` otherwise, and the frame stays, also for a list that holds no lane (no row reads one). A list that goes holds no shape locked against deletion ([`split_holders`]
/// passes over one that does), so what the lanes hold is not asked.
fn frame_along(doc: &Document, page: u32, holders: &Holders<'_>, reader: &Reader<'_>, list: u32) -> Result<Option<u32>, Problem> {
    let Some((frame, phases)) = holders.flowchart_of(list)? else { return Ok(None) };
    if holders.parts(list)?.is_empty() {
        return Ok(None);
    }
    if delete_locked(holders, reader, frame) || holders.keeps(frame)? || holders.stands_in_one(frame)? {
        return Ok(None);
    }
    if holders.parts(frame)?.into_iter().any(|part| part != list && Some(part) != phases) {
        return Ok(None);
    }
    if let Some(phases) = phases {
        let mut of_phases = all_inside(holders, phases)?;
        of_phases.push(phases);
        if of_phases.iter().any(|id| delete_locked(holders, reader, *id)) || super::layers::first_locked(doc, page, &of_phases)?.is_some() {
            return Ok(None);
        }
    }
    Ok(Some(frame))
}

/// The frames that the lists of `named`, shapes selected that go, take with them ([`frame_along`]), each once and left out when it is among the shapes `decided` (a frame that is
/// selected itself is decided by its own lock), and each marked decided.
fn frames_along(
    doc: &Document,
    page: u32,
    holders: &Holders<'_>,
    reader: &Reader<'_>,
    named: &[u32],
    decided: &mut HashSet<u32>,
) -> Result<Vec<u32>, Problem> {
    let mut frames = Vec::new();
    for id in named {
        if !holders.is_list(*id)? {
            continue;
        }
        if let Some(frame) = frame_along(doc, page, holders, reader, *id)?
            && decided.insert(frame)
        {
            frames.push(frame);
        }
    }
    Ok(frames)
}

/// The shapes of `free` that are a list holding a shape locked against deletion, or that hold such a list, are passed over, each naming the first such shape: nothing of them, and
/// nothing around them, is taken by this step, but for these cases. The free items of a list the caller finds measured go ([`measured_list`]), and the lanes
/// of a flowchart's list of lanes with a locked shape in a free lane ([`locked_in_free_lanes`]). And a container that holds measured lists stays free ([`goes_with_its_lists`];
/// a Cross-Functional Flowchart's frame is such a container): the walk takes it with what it holds.
/// And a flowchart asked as one, by its frame alone, whole as Select All names it, or by its frame and its list of lanes, goes with its lists ([`asked_as_one`]), each flowchart of the
/// page by itself. So does a BPMN pool by its frame, whatever it holds ([`pool_goes`]). `selected` is every shape the delete or the cut names. The lanes of the frames among the free
/// ones that stay with all they hold are added to `kept_lanes`, which the caller keeps before it walks ([`keep_lane`]). → the shapes still free, in the order named, and the ones
/// passed over.
pub(crate) fn split_holders(
    doc: &Document,
    holders: &Holders<'_>,
    reader: &Reader<'_>,
    free: Vec<u32>,
    selected: &HashSet<u32>,
    kept_lanes: &mut Vec<u32>,
) -> Result<(Vec<u32>, Vec<Passed>), Problem> {
    let mut still = Vec::with_capacity(free.len());
    let mut passed = Vec::new();
    // Every flowchart asked as one, and every pool deleted by its frame. The frame and the lists the frame holds go whatever they hold: a file's list of phases holds a locked shape
    // of a lane through its phase.
    let mut whole: HashSet<u32> = HashSet::new();
    for id in &free {
        if holders.is_list(*id)? {
            continue;
        }
        let lanes = match asked_as_one(holders, reader, *id, selected)? {
            Some(lanes) => Some(lanes),
            None => pool_goes(holders, reader, *id, selected)?,
        };
        if let Some(lanes) = lanes {
            whole.insert(*id);
            whole.extend(holders.parts(*id)?);
            kept_lanes.extend(lanes);
        }
    }
    for id in free {
        if !whole.contains(&id)
            && let Some(member) = locked_in_a_list(holders, reader, id)?
        {
            let Some(lanes) = goes_with_its_lists(holders, reader, id, selected)? else {
                passed.push(holds_locked(doc, holders, id, member));
                continue;
            };
            kept_lanes.extend(lanes);
        }
        still.push(id);
    }
    Ok((still, passed))
}

/// What a delete or a cut of the shapes named takes, and what the locks keep ([`deletable`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Deletable {
    /// The shapes named that go, in the order named.
    pub named: Vec<u32>,
    /// The shapes that go that were not named and that a container or a list that stays gave up, with what those hold: one kept by its own `LockDelete`, and
    /// a list that a locked item keeps (census).
    pub given_up: Vec<u32>,
    /// The shapes that go that were not named because a container or a list that goes holds them, at any depth, with the frames of `frames` and what they hold.
    pub held: Vec<u32>,
    /// The frames that a list of lanes selected takes with it ([`frame_along`]), also in `held`: a cut copies each with all it holds (`draw::cut_copy`), or
    /// the frame and the phases would be lost.
    pub frames: Vec<u32>,
    /// The shapes passed over: the ones named that the locks keep, and the shapes a container or a list holds that their own locks keep, whether or not anybody named them.
    pub passed: Vec<Passed>,
    /// The shapes to select after the delete or the cut: the one locked list item that stayed when a container round a classifier list went ([`select_after`]). Empty in every
    /// other case, where nothing is selected after beyond what the person had selected and the locks kept.
    pub select_after: Vec<u32>,
}

impl Deletable {
    /// **Every shape that goes, exactly**: the ones named, the ones given up and the ones held. A delete takes these and nothing else, and a cut takes these off the page. Nobody
    /// asks the container module again what they hold: that would take a locked member along.
    pub fn taken(&self) -> Vec<u32> {
        self.named.iter().chain(&self.given_up).chain(&self.held).copied().collect()
    }
}

/// How the shapes of a holder are treated in the walk of [`deletable_with`].
#[derive(Clone, Copy, PartialEq, Eq)]
enum Frame {
    /// The holder goes, as one named: its free shapes go with it.
    Goes,
    /// The holder goes, as one a kept holder gave up: its free shapes are given up with it.
    GivenUp,
    /// The holder stays for its own lock: its free shapes are given up.
    Kept,
}

/// The shapes `ids` a delete or a cut names that it takes, and the ones the locks keep: [`split_deletable`],
/// then the shapes that the containers and the lists among them hold, each by its own lock. What `shape.delete` and `edit.cut` ask. (A cut copies every shape named with all it
/// holds, `draw::cut_copy`, and removes these.)
///
/// **A container goes with every member whose own `LockDelete` is 0, at every depth, and a member whose own `LockDelete` is 1 stays** (observed, census; owner
/// ruling, 2026-12-03), also when it is the only member. The locked member is listed (`passed`, its own lock) though nobody named it. It joins no container: the delete
/// writes only the tie that named a shape that went. A frame inside with its own lock stays and gives up its free members, but not when Lock Container is on
/// for it (project rule; a flowchart's frame aside, whose lock is inert for its flowchart). Lock Container on a frame that goes changes nothing here.
///
/// **A container or a list kept by its own `LockDelete` still gives up the free shapes it holds**, removed in the same undo step (observed, census: a list with its own
/// `LockDelete` 1 deleted alone stays with its own members and its list's items go, "Undo Delete" giving all back; the owner's ruling on Q37: "the shapes that are not locked are
/// removed, and the locked ones ... stay. That is one undo step for what was removed"). What it gives up goes through the same locks as the shapes named. A locked container (Lock
/// Container) loses no member, so it gives up none. A flowchart's list of lanes so kept keeps its locked lanes with all that they hold ([`keep_locked_lanes`], census
/// F824).
///
/// **A flowchart's list of lanes selected itself with no locked shape takes the whole flowchart with it**: its frame, the list of phases and the phases
/// (observed, census; owner ruling Q56; [`frame_along`] says when the frame stays instead). The frame is in `frames` and in `held`.
///
/// **A list selected itself that has a locked item and a free one stays with its locked items, and its free items go** (observed, census; [`measured_list`]), the locked
/// items listed after the list; a locked item keeps all it holds. **A container selected that holds such a list goes with it and its free items, and the locked items stay**
/// (observed for a flowchart's frame, census; owner ruling Q56; [`goes_with_its_lists`] says how far).
///
/// **A flowchart's list of lanes selected itself, with a locked shape inside a free lane and no locked lane, stays with no lane left, and the locked shape stays** (observed, census
/// F859; owner ruling Q56; [`locked_in_free_lanes`] says how far).
/// **A flowchart asked as one, by its frame selected alone or whole as Select All names it, loses everything but what is locked** (observed, census, with
/// F820, F880, F881, F885 to F890, F926 and F927; owner ruling Q56; [`asked_as_one`] says how far): a locked lane, phase or shape in a lane stays; with the frame alone a locked lane
/// keeps all it holds and nothing is selected after, with Select All its locked shapes alone, and what stays stays selected. Lock Container on the frame changes nothing (case 12).
/// **The frame and its list of lanes selected together, with one empty locked lane, take everything but the lane, and nothing is selected after** (observed, census (a),
/// F882).
/// **A BPMN pool's frame goes whatever the pool holds**: a lane that is locked, or that holds a locked shape, stays with all it holds, the other lanes go, and nothing is selected
/// after (observed for a locked lane, census (a), F1006, F1009 and F1010; [`pool_goes`] says how far).
/// **Every other list that holds a locked shape, and a container that holds such a list, stay whole** ([`split_holders`]; project rule, each waiting for its census question).
/// **After a container round a classifier list and its items goes, the one locked item that stayed is the shape to select** (`select_after`, [`select_after`]).
pub fn deletable(doc: &Document, page: u32, ids: &[u32]) -> Result<Deletable, Problem> {
    deletable_with(doc, page, ids, GROUP_DELETE)
}

/// [`deletable`] as a delete or a cut asks it: a shape given up that is on a locked layer refuses in the words of `what`: "deleted", "cut", as it would for a
/// container deleted that holds it.
pub(crate) fn deletable_for(doc: &Document, page: u32, ids: &[u32], what: &str) -> Result<Deletable, Problem> {
    let split = deletable(doc, page, ids)?;
    if !split.given_up.is_empty()
        && let Some((id, layer)) = super::layers::first_locked(doc, page, &split.given_up)?
    {
        return Err(Problem::bad(super::layers::follower_words(id, &layer, what)));
    }
    Ok(split)
}

/// [`deletable`] with the group rule `policy` in place of [`GROUP_DELETE`]: what a test of each setting asks.
pub fn deletable_with(doc: &Document, page: u32, ids: &[u32], policy: GroupDelete) -> Result<Deletable, Problem> {
    let split = split_deletable(doc, page, ids, policy)?;
    let mut passed = split.passed;
    // No container or list among the shapes named: nothing else is taken or given up, and the page is not read again.
    if !split.holders && split.kept_holders.is_empty() {
        return Ok(Deletable { named: split.free, passed, ..Deletable::default() });
    }
    let holders = Holders::read(doc, page)?;
    let reader = Reader::new(doc);
    // Every shape named is decided by its own lock; each shape inside one is decided once, by its own.
    let selected: HashSet<u32> = ids.iter().copied().collect();
    let mut decided = selected.clone();
    let mut kept_lanes = Vec::new();
    let (named, whole) = split_holders(doc, &holders, &reader, split.free, &selected, &mut kept_lanes)?;
    // All the measured lists first, so that what walks does not take a shape of a locked item.
    let free_items = keep_measured(doc, &holders, &reader, whole, &selected, &mut decided, &mut passed)?;
    for lane in kept_lanes {
        keep_lane(doc, &holders, &reader, lane, &mut decided, &mut passed)?;
    }
    let mut queue: VecDeque<(u32, Frame)> = named.iter().map(|id| (*id, Frame::Goes)).collect();
    for id in &split.kept_holders {
        if !holders.keeps(*id)? {
            keep_locked_lanes(doc, &holders, &reader, *id, &selected, &mut decided, &mut passed)?;
            queue.push_back((*id, Frame::Kept));
        }
    }
    let mut given_up = Vec::new();
    for item in free_items {
        if decided.insert(item) {
            given_up.push(item);
            queue.push_back((item, Frame::GivenUp));
        }
    }
    let frames = frames_along(doc, page, &holders, &reader, &named, &mut decided)?;
    queue.extend(frames.iter().map(|id| (*id, Frame::Goes)));
    let mut taken = Taken { given_up, held: frames.clone(), passed };
    walk(doc, &holders, &reader, queue, &mut decided, &mut taken)?;
    let select_after = select_after(&holders, &reader, &selected, &named, &taken.passed)?;
    Ok(Deletable { named, given_up: taken.given_up, held: taken.held, frames, passed: taken.passed, select_after })
}

/// The shapes to select after a delete or a cut of the shapes `selected`: **the one locked item of a list that stayed**, when a container went round the list and each of its
/// items (observed, census (a), F1007; how far it reaches is a project rule). All of these hold: the
/// container is the one shape selected, and it goes (`named`); it is no flowchart's frame and no BPMN pool's; the one shape that the locks keep (`passed`) is an item of a list
/// typed `List` that the container holds, locked by its own lock; the container holds each item of that list; no other item of the list is locked; and neither the container nor
/// the list is under Lock Container or on a locked layer. Empty in every other case, in which nothing is selected after (observed for a flowchart's frame, a pool's frame and a
/// Classic container round shapes, F1005, F1006 and F1008 to F1010).
fn select_after(holders: &Holders<'_>, reader: &Reader<'_>, selected: &HashSet<u32>, named: &[u32], passed: &[Passed]) -> Result<Vec<u32>, Problem> {
    let (Some(container), [stayed]) = (named.first().copied(), passed) else { return Ok(Vec::new()) };
    if selected.len() != 1 || !selected.contains(&container) || !delete_locked(holders, reader, stayed.id) {
        return Ok(Vec::new());
    }
    if holders.is_frame(container)? || holders.keeps(container)? {
        return Ok(Vec::new());
    }
    let parts = holders.parts(container)?;
    let held: HashSet<u32> = parts.iter().copied().collect();
    for list in parts {
        if !holders.is_typed_list(list) || holders.keeps(list)? {
            continue;
        }
        let items = holders.list_members_of(list)?;
        let locked = items.iter().filter(|item| delete_locked(holders, reader, **item)).count();
        if locked == 1 && items.contains(&stayed.id) && items.iter().all(|item| held.contains(item)) {
            return Ok(vec![stayed.id]);
        }
    }
    Ok(Vec::new())
}

/// The items of the list `id`, each with whether it is locked, when `id`, selected itself, gives up its free ones: [`measured_list`], else a flowchart's list of lanes with a
/// locked shape in a free lane ([`locked_in_free_lanes`]), where every lane is free and goes. A list of a file names that locked shape too, so it is an item here, listed by its
/// own lock. `None` for every other list.
fn given_up_items(holders: &Holders<'_>, reader: &Reader<'_>, id: u32, selected: &HashSet<u32>) -> Result<Option<Vec<(u32, bool)>>, Problem> {
    if let Some(items) = measured_list(holders, reader, id)? {
        return Ok(Some(items));
    }
    if locked_in_free_lanes(holders, reader, id, selected)?.is_none() {
        return Ok(None);
    }
    Ok(Some(holders.parts(id)?.into_iter().map(|item| (item, delete_locked(holders, reader, item))).collect()))
}

/// Lists each shape of `whole` as passed over, and for the lists among them that give up their free items ([`given_up_items`]) the locked items after the list, each item with all
/// inside it decided so that nothing of it is taken. → the free items of those lists, which the caller takes.
fn keep_measured(
    doc: &Document,
    holders: &Holders<'_>,
    reader: &Reader<'_>,
    whole: Vec<Passed>,
    selected: &HashSet<u32>,
    decided: &mut HashSet<u32>,
    passed: &mut Vec<Passed>,
) -> Result<Vec<u32>, Problem> {
    let mut free = Vec::new();
    for list in whole {
        let id = list.id;
        passed.push(list);
        let Some(items) = given_up_items(holders, reader, id, selected)? else { continue };
        for (item, locked) in items {
            if locked {
                keep_item(doc, holders, item, decided, passed)?;
            } else {
                free.push(item);
            }
        }
    }
    Ok(free)
}

/// Lists `item`, a locked item of a list that stays, by its own lock, and marks it and all inside it decided, so that nothing of it is taken.
fn keep_item(doc: &Document, holders: &Holders<'_>, item: u32, decided: &mut HashSet<u32>, passed: &mut Vec<Passed>) -> Result<(), Problem> {
    if decided.insert(item)
        && let Some(at) = holders.shape_ref(item)
    {
        passed.push(Passed { id: item, name: name_of(doc, &at, item), why: Why::Own(Lock::Delete) });
    }
    decided.extend(all_inside(holders, item)?);
    Ok(())
}

/// Keeps `lane`, which stays with all it holds when the frame round it goes: a lane with `LockDelete` is listed by its own lock ([`keep_item`]). A pool's lane with no lock of its
/// own stays for the locked shapes it holds ([`pool_goes`]), and those are listed.
fn keep_lane(
    doc: &Document,
    holders: &Holders<'_>,
    reader: &Reader<'_>,
    lane: u32,
    decided: &mut HashSet<u32>,
    passed: &mut Vec<Passed>,
) -> Result<(), Problem> {
    if delete_locked(holders, reader, lane) {
        return keep_item(doc, holders, lane, decided, passed);
    }
    decided.insert(lane);
    for shape in all_inside(holders, lane)? {
        if decided.insert(shape)
            && delete_locked(holders, reader, shape)
            && let Some(at) = holders.shape_ref(shape)
        {
            passed.push(Passed { id: shape, name: name_of(doc, &at, shape), why: Why::Own(Lock::Delete) });
        }
    }
    Ok(())
}

/// **A flowchart's list of lanes with its own `LockDelete`, selected itself, keeps its locked lanes with all that they hold** (observed, census, F824): each
/// locked lane is listed and decided before anything is walked, since a list of a file names a shape of a lane too. It holds when no other shape of the flowchart is selected and
/// the frame does not keep what it holds (a locked layer on it keeps what was done before: project rule, the lead's decision, 2026-12-03; census
///). Any other list, and a container with its own lock, gives up what it did.
fn keep_locked_lanes(
    doc: &Document,
    holders: &Holders<'_>,
    reader: &Reader<'_>,
    list: u32,
    selected: &HashSet<u32>,
    decided: &mut HashSet<u32>,
    passed: &mut Vec<Passed>,
) -> Result<(), Problem> {
    let Some((frame, _)) = holders.flowchart_of(list)? else { return Ok(()) };
    if holders.keeps(frame)? || !alone_of_the_flowchart(holders, frame, list, selected)? {
        return Ok(());
    }
    for lane in holders.list_members_of(list)? {
        if delete_locked(holders, reader, lane) {
            keep_item(doc, holders, lane, decided, passed)?;
        }
    }
    Ok(())
}

/// What the walk of [`walk`] finds: the shapes given up, the shapes held by what goes, and the shapes the locks keep.
struct Taken {
    given_up: Vec<u32>,
    held: Vec<u32>,
    passed: Vec<Passed>,
}

/// Walks what the holders of `queue` hold, breadth first, each shape not yet `decided` once and by its own lock: a free one goes (held by what goes, or given up by what stays) and
/// is looked into; a locked one stays and is listed, and gives up its free shapes if it is a frame that is not a locked container.
fn walk(
    doc: &Document,
    holders: &Holders<'_>,
    reader: &Reader<'_>,
    mut queue: VecDeque<(u32, Frame)>,
    decided: &mut HashSet<u32>,
    taken: &mut Taken,
) -> Result<(), Problem> {
    while let Some((frame, how)) = queue.pop_front() {
        for member in holders.parts(frame)? {
            // A flowchart's frame that stays gives up its flowchart's shapes whatever its Lock Container says, and nothing that the lock holds.
            if how == Frame::Kept && holders.lock_holds(frame, member)? {
                continue;
            }
            if !decided.insert(member) {
                continue;
            }
            let Some(at) = holders.shape_ref(member) else { continue };
            if is_on(reader, &SheetRef::Shape(at.clone()), Lock::Delete) {
                taken.passed.push(Passed { id: member, name: name_of(doc, &at, member), why: Why::Own(Lock::Delete) });
                if !holders.parts(member)?.is_empty() && !holders.keeps(member)? {
                    queue.push_back((member, Frame::Kept));
                }
                continue;
            }
            if how == Frame::Kept
                && let Some(inside) = locked_in_a_list(holders, reader, member)?
            {
                taken.passed.push(holds_locked(doc, holders, member, inside));
                continue;
            }
            let next = if how == Frame::Goes {
                taken.held.push(member);
                Frame::Goes
            } else {
                taken.given_up.push(member);
                Frame::GivenUp
            };
            queue.push_back((member, next));
        }
    }
    Ok(())
}

/// The shapes `ids` an ungroup names, split by `LockGroup`: a group that holds it, and a group inside one that does (taking it apart changes
/// the members of the locked group), are passed over.
pub(crate) fn split_ungroup(doc: &Document, page: u32, ids: &[u32]) -> Result<(Vec<u32>, Vec<Passed>), Problem> {
    split_by(doc, page, ids, |reader, at| {
        if is_on(reader, &SheetRef::Shape(at.clone()), Lock::Group) {
            Some(Why::Own(Lock::Group))
        } else {
            locked_group_above(doc, reader, at).map(|group| Why::InGroup { group })
        }
    })
}

/// The shapes `ids` named, split by `why` asked of each shape found on the page (one walk of it): an `ID` not on the page is kept with the free ones.
fn split_by(doc: &Document, page: u32, ids: &[u32], why: impl Fn(&Reader<'_>, &ShapeRef) -> Option<Why>) -> Result<(Vec<u32>, Vec<Passed>), Problem> {
    if ids.is_empty() {
        return Ok((Vec::new(), Vec::new()));
    }
    let named = scan::Named::of(doc, page, ids.iter().copied())?;
    let reader = Reader::new(doc);
    let mut free = Vec::with_capacity(ids.len());
    let mut passed: Vec<Passed> = Vec::new();
    let mut seen: HashSet<u32> = HashSet::with_capacity(ids.len());
    for id in ids {
        match named.get(*id).and_then(|at| why(&reader, at).map(|w| (at, w))) {
            Some((at, why)) => {
                if seen.insert(*id) {
                    passed.push(Passed { id: *id, name: name_of(doc, at, *id), why });
                }
            }
            None => free.push(*id),
        }
    }
    Ok((free, passed))
}

/// The first of the shapes `ids` that is in a group holding `LockGroup`: a group made of members of such a group would take them out of it.
/// → its words, for a refusal; `None` when none is.
pub(crate) fn grouping_refusal(doc: &Document, page: u32, ids: &[u32]) -> Result<Option<Problem>, Problem> {
    let (_, passed) = split_members(doc, page, ids)?;
    Ok((!passed.is_empty()).then(|| refusal(&passed, "grouped")))
}

/// The shapes `ids` split by the groups they are in: those in a group that holds `LockGroup`, at any depth above them, are passed over (a
/// locked group gives up no member), the others are free. A shape's own `LockGroup` keeps its members, not its place.
pub(crate) fn split_members(doc: &Document, page: u32, ids: &[u32]) -> Result<(Vec<u32>, Vec<Passed>), Problem> {
    split_by(doc, page, ids, |reader, at| locked_group_above(doc, reader, at).map(|group| Why::InGroup { group }))
}

// ---- size ---------------------------------------------------------------------------------------------------------------------------

/// The size locks of a two-dimensional shape: `LockWidth`, `LockHeight`, `LockAspect`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SizeLocks {
    pub width: bool,
    pub height: bool,
    pub aspect: bool,
}

/// Lengths closer than this, relative to the larger, are one length: a size the window sends back unchanged has gone through inches and back.
const SAME_LENGTH: f64 = 1.0e-9;

fn same_length(a: f64, b: f64) -> bool {
    (a - b).abs() <= SAME_LENGTH * a.abs().max(b.abs()).max(1.0)
}

/// What the size locks make of a size asked for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sizes {
    /// The size the shape takes (the one asked for, or with a kept axis or the proportions kept), and whether a lock changed it from the one asked for.
    To { width: f64, height: f64, held: bool },
    /// The locks keep the size whole (both size locks, or either with `LockAspect`) and the size asked for differs.
    Refused,
    /// A lock kept the one axis the size asked to change: nothing is left to change.
    Kept,
}

impl SizeLocks {
    /// The locks of the shape `sheet`.
    pub(crate) fn of(reader: &Reader<'_>, sheet: &SheetRef) -> SizeLocks {
        SizeLocks { width: is_on(reader, sheet, Lock::Width), height: is_on(reader, sheet, Lock::Height), aspect: is_on(reader, sheet, Lock::Aspect) }
    }

    /// Whether any is on.
    pub fn any(self) -> bool {
        self.width || self.height || self.aspect
    }

    /// Whether the sizing handle that moves the width (`x`), the height (`y`) or both (a corner) has nothing it can change, so that the window gives it no press:
    /// each axis it moves is locked, or the locks keep the size whole (both size locks, or either with `LockAspect`).
    pub fn bars_handle(self, x: bool, y: bool) -> bool {
        let whole = (self.width && self.height) || (self.aspect && (self.width || self.height));
        whole || !((x && !self.width) || (y && !self.height))
    }

    /// The size a shape `old` (width, height) is given for the size asked `want`, `None` on an axis not asked for:
    /// a locked axis keeps its length and the other takes the one asked for (2 by 1 dragged to 3 by 4 comes to 2 by 4; to 3 by 1); with
    /// `LockAspect` alone both axes go by one factor, the one of the axis that changes when only one does (2 by 1 dragged by a side to 3 wide comes to 3 by 1.5),
    /// else the geometric mean of the two, as stretches a set; with both size locks, or either with `LockAspect`, a size that differs is refused.
    pub fn size(self, old: (f64, f64), want: (Option<f64>, Option<f64>)) -> Sizes {
        let asked = (want.0.unwrap_or(old.0), want.1.unwrap_or(old.1));
        let changes = (!same_length(asked.0, old.0), !same_length(asked.1, old.1));
        let whole = (self.width && self.height) || (self.aspect && (self.width || self.height));
        if whole {
            return if changes.0 || changes.1 { Sizes::Refused } else { Sizes::To { width: old.0, height: old.1, held: false } };
        }
        if self.aspect {
            let factor = |new: f64, was: f64| if was.abs() > 0.0 { new / was } else { 1.0 };
            let f = match changes {
                (false, false) => return Sizes::To { width: old.0, height: old.1, held: false },
                (true, false) => factor(asked.0, old.0),
                (false, true) => factor(asked.1, old.1),
                (true, true) => (factor(asked.0, old.0) * factor(asked.1, old.1)).abs().sqrt(),
            };
            let (width, height) = (old.0 * f, old.1 * f);
            let held = !(same_length(width, asked.0) && same_length(height, asked.1));
            // Twice as wide and half as high is one factor of 1: the proportions leave nothing to change.
            if held && same_length(width, old.0) && same_length(height, old.1) {
                return Sizes::Kept;
            }
            return Sizes::To { width, height, held };
        }
        let width = if self.width { old.0 } else { asked.0 };
        let height = if self.height { old.1 } else { asked.1 };
        let held = (self.width && changes.0) || (self.height && changes.1);
        if held && same_length(width, old.0) && same_length(height, old.1) {
            return Sizes::Kept;
        }
        Sizes::To { width, height, held }
    }

    /// The box a person's resize of one shape leaves, in the shape's own frame, where the old box is (0, 0) to `old` and `asked` is the box the drag asks for (lower left, upper right)
    /// The rule `shape.resize` with `id` writes, for a window that shows the drag as the release leaves it. **A kept axis keeps the box's place and
    /// length along it** (the cell is not written and the pin is held), the other is as asked; **`LockAspect` alone** sizes both axes by one factor, the side or corner pulled
    /// moving and an axis the box does not change growing about its middle ([`proportional_low`]); a size the locks keep whole, or leave nothing to change, is the old box.
    pub fn frame_of(self, old: (f64, f64), asked: ((f64, f64), (f64, f64))) -> ((f64, f64), (f64, f64)) {
        let want = (asked.1.0 - asked.0.0, asked.1.1 - asked.0.1);
        match self.size(old, (Some(want.0), Some(want.1))) {
            Sizes::Refused | Sizes::Kept => ((0.0, 0.0), old),
            Sizes::To { width, height, .. } if self.aspect && !(self.width || self.height) => {
                let lo = (proportional_low(asked.0.0, want.0, old.0, width), proportional_low(asked.0.1, want.1, old.1, height));
                (lo, (lo.0 + width, lo.1 + height))
            }
            Sizes::To { width, height, .. } => {
                let axis = |kept: bool, lo: f64, len: f64, was: f64| if kept { (0.0, was) } else { (lo, lo + len) };
                let (x, y) = (axis(self.width, asked.0.0, width, old.0), axis(self.height, asked.0.1, height, old.1));
                ((x.0, y.0), (x.1, y.1))
            }
        }
    }

    /// The lock the words name for a shape whose size it held: `LockAspect` when it is on, else the size lock of the axis held.
    pub fn named(self) -> Lock {
        match (self.aspect, self.width, self.height) {
            (true, ..) => Lock::Aspect,
            (false, true, false) => Lock::Width,
            (false, false, true) => Lock::Height,
            _ => Lock::Width,
        }
    }

    /// The words of a size the locks keep whole: "locked against sizing (`LockWidth` and `LockHeight`)" and the like.
    pub fn whole_words(self) -> &'static str {
        match (self.width, self.height, self.aspect) {
            (true, true, _) => "LockWidth and LockHeight",
            (true, false, _) => "LockWidth and LockAspect",
            _ => "LockHeight and LockAspect",
        }
    }
}

/// The words for one shape a size lock left nothing to change (the one axis asked for is locked).
pub(crate) fn kept_refusal(doc: &Document, at: &ShapeRef, id: u32, locks: SizeLocks) -> Problem {
    refusal(&[Passed { id, name: name_of(doc, at, id), why: Why::Own(locks.named()) }], "sized")
}

/// The words for one shape whose size the locks kept whole.
pub(crate) fn size_refusal(name: &str, locks: SizeLocks) -> Problem {
    Problem::failed(format!(
        "{name} is locked against sizing ({}), so it was not sized; a lock is cleared in the Protection dialog or the ShapeSheet",
        locks.whole_words()
    ))
}

/// Where the low edge of a box that `LockAspect` makes `new` long goes along one of the shape's own axes: the box asked for has its low edge at `lo`,
/// is `len` long, and the shape was `was` long (its old box is 0 to `was`). An edge of the old box the asked box keeps stays, so the side or the corner pulled is the one that
/// moves; an axis the box does not change grows about its middle; one whose two edges both move grows about the middle asked for.
pub(crate) fn proportional_low(lo: f64, len: f64, was: f64, new: f64) -> f64 {
    let close = |a: f64, b: f64| (a - b).abs() <= 1.0e-9 * a.abs().max(b.abs()).max(1.0);
    let hi = lo + len;
    match (close(lo, 0.0), close(hi, was)) {
        (true, false) => lo,
        (false, true) => hi - new,
        (true, true) => (was - new) / 2.0,
        (false, false) => (lo + hi - new) / 2.0,
    }
}

// ---- line ends ----------------------------------------------------------------------------------------------------------------------

/// Refuses a move of the end `begin` (else the end point) of the line `id` that its locks bar: `LockBegin` or `LockEnd` on that end,
/// and `LockWidth` on a line, which keeps its length and its direction, so neither end moves (the project rule). → the refusal, in words; `None`
/// when the end is free. Glue that moves an end is no move of the person's and reads no lock here.
pub(crate) fn end_refusal(doc: &Document, page: u32, id: u32, begin: bool) -> Result<Option<Problem>, Problem> {
    let at = super::require_shape(doc, page, id)?;
    let sheet = SheetRef::Shape(at.clone());
    let reader = Reader::new(doc);
    if !reader.is_one_d(&sheet) {
        return Ok(None);
    }
    let lock = if begin { Lock::Begin } else { Lock::End };
    let which = if begin { "begin" } else { "end" };
    let name = name_of(doc, &at, id);
    if is_on(&reader, &sheet, lock) {
        return Ok(Some(Problem::failed(format!(
            "{name} is locked against {} ({}), so its {which} point was left where it is; a lock is cleared in the Protection dialog or the ShapeSheet",
            lock.against(),
            lock.cell()
        ))));
    }
    if is_on(&reader, &sheet, Lock::Width) {
        return Ok(Some(Problem::failed(format!(
            "{name} is a line locked against changes to its length and direction (LockWidth), so its {which} point was left where it is; a lock is cleared in the Protection dialog or the ShapeSheet"
        ))));
    }
    Ok(None)
}

// ---- selection ----------------------------------------------------------------------------------------------------------------------

/// The name of the element of a drawing's settings that holds Protect Document's Shapes box.
const SETTINGS: &str = "DocumentSettings";
const PROTECT_SHAPES: &str = "ProtectShapes";

fn local(name: &str) -> &str {
    name.rsplit_once(':').map_or(name, |(_, local)| local)
}

/// Whether the drawing's Protect Document has its Shapes box on: its settings' `ProtectShapes` holds 1 (or `true`) (a shape's `LockSelect` counts only
/// then). A drawing that holds no such setting has it off.
pub fn protects_shapes(doc: &Document) -> bool {
    doc.passthrough.iter().any(|placed| match &placed.node {
        RawNode::Element(settings) if local(&settings.name) == SETTINGS => settings.children.iter().any(|child| match child {
            RawNode::Element(el) if local(&el.name) == PROTECT_SHAPES => {
                let text: String = el.children.iter().filter_map(|n| if let RawNode::Text(t) = n { Some(&**t) } else { None }).collect();
                let word = text.trim();
                word.eq_ignore_ascii_case("true") || word.parse::<f64>().is_ok_and(|n| n != 0.0 && n.is_finite())
            }
            _ => false,
        }),
        _ => false,
    })
}

/// The shapes of a page that cannot be selected for their `LockSelect`: every shape, at any depth, whose `LockSelect` is on, while
/// the drawing's Protect Document protects shapes ([`protects_shapes`]); none otherwise, and nothing is walked. What a click, a rubber band, Select All and `select.*` pass over.
pub fn unselectable(doc: &Document, page: u32) -> Result<HashSet<u32>, Problem> {
    if !protects_shapes(doc) {
        return Ok(HashSet::new());
    }
    let every = scan::scan_every(doc, page)?;
    let reader = Reader::new(doc);
    Ok(every.into_iter().filter(|(_, at)| is_on(&reader, &SheetRef::Shape(at.clone()), Lock::Select)).map(|(id, _)| id).collect())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    const NONE: SizeLocks = SizeLocks { width: false, height: false, aspect: false };
    const WIDTH: SizeLocks = SizeLocks { width: true, height: false, aspect: false };
    const HEIGHT: SizeLocks = SizeLocks { width: false, height: true, aspect: false };
    const ASPECT: SizeLocks = SizeLocks { width: false, height: false, aspect: true };

    fn to(width: f64, height: f64, held: bool) -> Sizes {
        Sizes::To { width, height, held }
    }

    /// A kept axis keeps its length, `LockAspect` goes by the axis that changes, and two locks that keep the size whole refuse.
    #[test]
    fn the_size_locks_keep_an_axis_or_the_proportions_or_the_whole_size() {
        assert_eq!(NONE.size((2.0, 1.0), (Some(3.0), Some(4.0))), to(3.0, 4.0, false));
        assert_eq!(WIDTH.size((2.0, 1.0), (Some(3.0), Some(4.0))), to(2.0, 4.0, true));
        assert_eq!(HEIGHT.size((2.0, 1.0), (Some(3.0), Some(4.0))), to(3.0, 1.0, true));
        assert_eq!(ASPECT.size((2.0, 1.0), (Some(3.0), Some(1.0))), to(3.0, 1.5, true));
        assert_eq!(ASPECT.size((2.0, 1.0), (None, Some(2.0))), to(4.0, 2.0, true));
        assert_eq!(ASPECT.size((2.0, 1.0), (Some(4.0), Some(2.0))), to(4.0, 2.0, false), "a size in proportion is not held");
        assert_eq!(ASPECT.size((2.0, 1.0), (Some(4.0), Some(0.5))), Sizes::Kept, "twice as wide and half as high is a factor of 1");
        assert_eq!(WIDTH.size((2.0, 1.0), (None, Some(3.0))), to(2.0, 3.0, false), "an axis not asked for is not held");
        assert_eq!(WIDTH.size((2.0, 1.0), (Some(3.0), None)), Sizes::Kept, "the one axis asked for is locked");
        assert_eq!(WIDTH.size((2.0, 1.0), (Some(3.0), Some(1.0))), Sizes::Kept);
        let both = SizeLocks { width: true, height: true, aspect: false };
        assert_eq!(both.size((2.0, 1.0), (Some(3.0), None)), Sizes::Refused);
        assert_eq!(both.size((2.0, 1.0), (Some(2.0), Some(1.0))), to(2.0, 1.0, false), "no change is no refusal");
        assert_eq!(SizeLocks { width: true, height: false, aspect: true }.size((2.0, 1.0), (None, Some(3.0))), Sizes::Refused);
    }

    /// The words name the shape and why; several are named five at most and the rest counted.
    #[test]
    fn the_words_name_each_shape_and_why_it_was_passed_over() {
        let one = Passed { id: 4, name: "Sheet.4".to_owned(), why: Why::Own(Lock::Delete) };
        assert_eq!(passed_words(std::slice::from_ref(&one), "deleted").unwrap(), "Sheet.4 is locked against deletion, so it was not deleted");
        let held = Passed { id: 2, name: "Group.2".to_owned(), why: Why::Holds { member: "Sheet.3".to_owned(), lock: Lock::Delete } };
        assert_eq!(passed_words(&[held], "deleted").unwrap(), "Group.2 holds Sheet.3, which is locked against deletion, so it was not deleted");
        let member = Passed { id: 3, name: "Sheet.3".to_owned(), why: Why::InGroup { group: "Group.2".to_owned() } };
        assert_eq!(
            passed_words(&[member], "deleted").unwrap(),
            "Sheet.3 is in Group.2, which is locked against changes to its members, so it was not deleted"
        );
        assert_eq!(passed_words(&[], "deleted"), None);
        let many: Vec<Passed> = (1..=7).map(|id| Passed { id, name: format!("Sheet.{id}"), why: Why::Own(Lock::Format) }).collect();
        let words = passed_words(&many, "formatted").unwrap();
        assert!(words.starts_with("7 shapes were not formatted, as their locks say: Sheet.1 (is locked against formatting)"), "{words}");
        assert!(words.ends_with("Sheet.5 (is locked against formatting), and 2 more"), "{words}");
    }
}
