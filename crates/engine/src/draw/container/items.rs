//! Classifier lists: a UML Class, Interface or Enumeration, a list whose items are top-level shapes of the page. The rules are in
//! `docs/editing-commands.md` ("Classifier lists").
//!
//! **A classifier list is told by its cells**: a top-level shape typed `List` by `User.msvStructureType` whose `User.msvSDListRequiredCategories` names `Member` or
//! `Separator`, or names `DbListItem` while the list holds `User.HdrHgt` and `User.TypeWidth` (an entity with a header and a type column: Crow's Foot's), or names
//! `Interaction operand` while it holds `User.HdrHgt` (UML Sequence's alternative fragment), that is no list of lanes or phases, and whose `Relationships` is a plain list of ties. Its items are the shapes it names under code 2, in that order, and each names it
//! under code 5. DiaCraft's own and a file's are the same to every step here. **No row of DiaCraft's is written on one**: its direction, alignment, spacing, margin and header are read
//! from the reference's cells ([`Classifier`]).
//!
//! * [`lay_out_classifier`] lays one out. It finds its shapes by `ID` ([`Lens`]), never by a walk of the page's list.
//! * [`arrive`] is what a drop, a move or a paste does: join at the place the middle gives, leave, reorder. The middle is in a list's zone when its box holds it, or the band below
//!   it does ([`hold_of`]), but for a paste, which joins by the box alone ([`Zone`]).
//! * [`follow_containers`] keeps the items in the containers their classifier is in.
//! * [`follow_edit`] lays out the classifiers whose size, header or items' heights an edit changed.
//! * [`list_drag`] says which shapes of a drag may join, and [`list_place`] where a shape of those categories would; [`insert_items`] and [`reorder_items`] are the commands'.

use std::collections::{HashMap, HashSet};

use diacraft_calc::{Budget, Changes, EvalResult, Value as Calc, evaluate_text_with, write_value};
use diacraft_doc::{
    Cell, CellAddr, Document, FormulaSlot, RowKey, Shape, ShapeRef, ShapeType, SheetRef, Source, TextPart, WriteOrigin, WriteOutcome,
};
use diacraft_formula::Expr;
use diacraft_sort::SharedSort as _;
use diacraft_units::{Quantity, Unit};

use super::lists::{self, Role};
use super::membership::Graph;
use super::page::{Page, Rect, Unique, Work, categories_of, typed_container};
use super::settings::Settings;
use super::{MAX_LIST_MEMBERS, Problem, locked_words, not_admitted, not_here};
use crate::draw::drop_scale::{Scaling, exact_length, size_cells};
use crate::draw::layers::{Locks, follower_words};
use crate::draw::move_lock::MoveLock;
use crate::draw::ties::{IN_CONTAINER, IN_LIST, LIST_MEMBERS, Ties};
use crate::draw::worked::Worked;
use crate::draw::{Reader, page_index, settle, shape_mut, units_per_inch};

/// Boxes and lengths that differ by less than this (in drawing units) are the same.
const EPS: f64 = 1.0e-9;

/// The depth of the band below a classifier whose items run down that joins a shape, in inches on paper: the reference joined one let go 9.152 mm below the bottom edge, the deepest read (census
/// answer), and 10 mm is DiaCraft's choice, the least round length past it.
const BAND_IN: f64 = 10.0 / 25.4;

/// The most classifiers one edit lays out in the step after it.
const MAX_FOLLOWED: usize = 1_024;

/// The steps of the evaluator one measurement of a Member's text may take.
const MEASURE_STEPS: u64 = 100_000;

/// What one measurement of a text costs the edit's one budget of work ([`Work`]), and a step for each [`TEXT_PER_STEP`] bytes of it: a file of thousands of lists of long texts does not
/// make an edit measure without end.
const MEASURE_COST: usize = 2_000;
const TEXT_PER_STEP: usize = 16;

/// What kind of list a shape is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListKind {
    /// A UML classifier's list, or a database entity's laid out as one.
    Classifier,
    /// The list of lanes of a cross-functional flowchart.
    Lanes,
    /// The list of its phases.
    Phases,
    /// Any other list: it moves with its members and nothing lays it out.
    Other,
}

impl ListKind {
    /// The word programs read: `classifier`, `lanes`, `phases` or `other`.
    pub fn word(self) -> &'static str {
        match self {
            ListKind::Classifier => "classifier",
            ListKind::Lanes => "lanes",
            ListKind::Phases => "phases",
            ListKind::Other => "other",
        }
    }
}

fn row(name: &str) -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(name), "Value")
}

/// What kind of list the shape `id` of page `page` is, from its own or inherited cells and never from its master's name. `None` for a shape that is no list (typed `List` by
/// `User.msvStructureType`, at the top level of the page).
pub fn list_kind(doc: &Document, page: u32, id: u32) -> Result<Option<ListKind>, Problem> {
    kind_in(&Page::read(doc, page)?, id)
}

/// [`list_kind`] for a page that is read already.
pub(super) fn kind_in(page: &Page<'_>, id: u32) -> Result<Option<ListKind>, Problem> {
    if page.typed(id) != Some("List") {
        return Ok(None);
    }
    Ok(Some(match lists::role(page, id)? {
        Role::Lanes => ListKind::Lanes,
        Role::Phases => ListKind::Phases,
        _ if is_classifier(page, id)? => ListKind::Classifier,
        _ => ListKind::Other,
    }))
}

/// Whether the shape `id` of a page that is read is a classifier list.
pub(super) fn is_classifier(page: &Page<'_>, id: u32) -> Result<bool, Problem> {
    if page.typed(id) != Some("List") {
        return Ok(false);
    }
    let Some(sheet) = page.sheet(id) else { return Ok(false) };
    classifier_cells(&page.reader, &page.work, &sheet, |item| page.sheet(item))
}

/// The conditions of for a shape typed `List` at `sheet`: no `User.DiaCraftSwimlane` row, ties that are a plain list, required categories that name `Member`
/// or `Separator` (or `DbListItem`, for a list that holds the header's height and a type column; or `Interaction operand`, for a list that holds the header's height),
/// and no item that is a container. `sheet_of` finds an item's sheet.
fn classifier_cells(reader: &Reader<'_>, work: &Work, sheet: &SheetRef, sheet_of: impl Fn(u32) -> Option<SheetRef>) -> Result<bool, Problem> {
    work.charge(4)?;
    if reader.is_set(sheet, &row(crate::stencil::swimlane::ROLE_ROW)) {
        return Ok(false);
    }
    let required = categories_of(reader, work, sheet, "msvSDListRequiredCategories")?;
    let classifier = required.iter().any(|word| word.eq_ignore_ascii_case("Member") || word.eq_ignore_ascii_case("Separator"));
    // An entity whose header has a height of its own: a list of the reference's that holds no `User.HdrHgt` would be laid out over its header, and stays as built.
    let entity = || {
        required.iter().any(|word| word.eq_ignore_ascii_case("DbListItem"))
            && reader.is_set(sheet, &row("HdrHgt"))
            && reader.is_set(sheet, &row("TypeWidth"))
    };
    // An alternative fragment under a header of its own height: the reference's holds no `User.HdrHgt`, and stays as built.
    let operands = || required.iter().any(|word| word.eq_ignore_ascii_case("Interaction operand")) && reader.is_set(sheet, &row("HdrHgt"));
    if !(classifier || entity() || operands()) {
        return Ok(false);
    }
    let ties = ties_of(reader, work, sheet)?;
    if !ties.is_plain() || ties.truncated {
        return Ok(false);
    }
    for item in ties.ids(LIST_MEMBERS) {
        work.charge(1)?;
        if sheet_of(item).is_some_and(|s| typed_container(reader, &s) == Some("Container")) {
            return Ok(false);
        }
    }
    Ok(true)
}

/// The ties of the sheet's `Relationships`, its own or inherited, charged before they are read.
fn ties_of(reader: &Reader<'_>, work: &Work, sheet: &SheetRef) -> Result<Ties, Problem> {
    work.charge(2)?;
    let cell = reader.resolver().resolve(sheet, &CellAddr::direct("Relationships")).and_then(|f| f.formula.cell);
    if let Some(FormulaSlot::Local(formula)) = cell.map(|c| &c.formula) {
        work.charge(formula.source.len() / 16)?;
    }
    let ties = Ties::of_cell(cell);
    work.charge(ties.named() / 4)?;
    Ok(ties)
}

/// A shape's box on the page, in drawing units (the y axis up).
fn box_of(reader: &Reader<'_>, work: &Work, at: &ShapeRef) -> Result<Option<Rect>, Problem> {
    work.charge(8)?;
    let corners = reader.corners(at);
    if !corners.iter().all(|(x, y)| x.is_finite() && y.is_finite()) {
        return Ok(None);
    }
    let Some(first) = corners.first().copied() else { return Ok(None) };
    let start = Rect { x0: first.0, y0: first.1, x1: first.0, y1: first.1 };
    Ok(Some(corners.iter().fold(start, |r, (x, y)| r.union(Rect { x0: *x, y0: *y, x1: *x, y1: *y }))))
}

/// What a layout and the steps after an edit read of a page: **the shapes they are asked about alone**, found by `ID` in the session's index of the page, never by a walk of the page's
/// list (`drop_page_scan`'s count).
struct Lens<'a> {
    doc: &'a Document,
    page: u32,
    reader: Reader<'a>,
    work: Work,
}

impl<'a> Lens<'a> {
    fn new(doc: &'a Document, page: u32) -> Lens<'a> {
        Lens { doc, page, reader: Reader::new(doc), work: Work::new() }
    }

    /// The shape with this `ID` in the page's own list.
    fn at(&self, id: u32) -> Option<ShapeRef> {
        page_index::find_shape(self.doc, self.page, id).filter(|at| at.path.len() == 1)
    }

    fn sheet(&self, id: u32) -> Option<SheetRef> {
        self.at(id).map(SheetRef::Shape)
    }

    fn shape(&self, id: u32) -> Option<&'a Shape> {
        self.doc.shape(&self.at(id)?).map(|s| &**s)
    }

    fn number(&self, id: u32, name: &str) -> f64 {
        self.sheet(id).map_or(0.0, |s| self.reader.number(&s, name))
    }

    fn user_number(&self, id: u32, name: &str) -> Option<f64> {
        let sheet = self.sheet(id)?;
        self.reader.is_set(&sheet, &row(name)).then(|| self.reader.addr_number(&sheet, &row(name)))
    }

    fn ties(&self, id: u32) -> Result<Ties, Problem> {
        match self.sheet(id) {
            Some(sheet) => ties_of(&self.reader, &self.work, &sheet),
            None => Ok(Ties::default()),
        }
    }

    fn categories(&self, id: u32, name: &str) -> Result<Vec<String>, Problem> {
        match self.sheet(id) {
            Some(sheet) => categories_of(&self.reader, &self.work, &sheet, name),
            None => Ok(Vec::new()),
        }
    }

    fn is_classifier(&self, id: u32) -> Result<bool, Problem> {
        let Some(sheet) = self.sheet(id) else { return Ok(false) };
        if typed_container(&self.reader, &sheet) != Some("List") {
            return Ok(false);
        }
        classifier_cells(&self.reader, &self.work, &sheet, |item| self.sheet(item))
    }

    fn bounds(&self, id: u32) -> Result<Option<Rect>, Problem> {
        match self.at(id) {
            Some(at) => box_of(&self.reader, &self.work, &at),
            None => Ok(None),
        }
    }

    fn turned(&self, id: u32) -> bool {
        self.sheet(id).is_some_and(|s| self.reader.pose(&s).is_turned_or_flipped())
    }

    fn one_d(&self, id: u32) -> bool {
        self.sheet(id).is_some_and(|s| self.reader.is_one_d(&s))
    }

    /// Whether the classifier is under Lock Container.
    fn locked(&self, id: u32) -> bool {
        super::settings::locked_by(|row| self.user_number(id, row))
    }

    /// The layer the shape is on that is locked, when one is.
    fn locked_layer(&self, locks: &mut Locks, id: u32) -> Result<Option<crate::draw::layers::Layer>, Problem> {
        let (Some(at), Some(shape)) = (self.at(id), self.shape(id)) else { return Ok(None) };
        self.work.charge(1)?;
        locks.of(self.reader.worked(), self.page, shape, || SheetRef::Shape(at.clone()))
    }

    /// The items of the classifier `list`, in the order it names them: shapes of the page's own list, each once, none the list itself, each tied both ways. More than [`MAX_LIST_MEMBERS`] are refused.
    fn items(&self, list: u32) -> Result<Vec<u32>, Problem> {
        let out = self.tied_items(list)?;
        if out.len() > MAX_LIST_MEMBERS {
            return Err(too_many(list, out.len()));
        }
        Ok(out)
    }

    /// The items of the list `list` in the order it names them, each tied both ways: a shape the list names that names no list is none of its items.
    fn tied_items(&self, list: u32) -> Result<Vec<u32>, Problem> {
        let named = self.ties(list)?.ids(LIST_MEMBERS);
        let mut out = Unique::new();
        for id in named {
            self.work.charge(1)?;
            // Tied both ways: a shape the list names that names no list is none of its items.
            if id != list && self.at(id).is_some() && self.ties(id)?.contains(IN_LIST, list) {
                out.push(id);
            }
        }
        Ok(out.into_vec())
    }

    /// Whether another classifier, earlier on the page than `list`, names `item` under code 2 and `item` names it under code 5 (the first in page order lays it out).
    fn taken_by_an_earlier(&self, list: u32, item: u32) -> Result<bool, Problem> {
        let Some(own) = self.at(list).and_then(|r| r.path.first().copied()) else { return Ok(false) };
        for other in self.ties(item)?.ids(IN_LIST) {
            if other == list {
                continue;
            }
            let earlier = self.at(other).and_then(|r| r.path.first().copied()).is_some_and(|at| at < own);
            if earlier && self.is_classifier(other)? && self.ties(other)?.contains(LIST_MEMBERS, item) {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

/// The items of the list `list`, tied both ways, as the layout reads them: the shapes it names under code 2 that name it back under code 5, each once, none the list itself, in the order it
/// names them. This is the one reading of a list's items: [`Lens::items`] (the layout), [`Classifiers::read`], `list.info`, `list.insert`, `list.reorder` and a move call it. The cap the layout holds a
/// list to is not applied here, so that a command may still refuse it in its own words.
pub(crate) fn list_items(doc: &Document, page: u32, list: u32) -> Result<Vec<u32>, Problem> {
    Lens::new(doc, page).tied_items(list)
}

fn too_many(list: u32, n: usize) -> Problem {
    Problem::failed(format!("the list {list} holds {n} items, more than the {MAX_LIST_MEMBERS} that DiaCraft lays out: take some away first"))
}

/// Which way the items of a classifier lie: `User.msvSDListDirection`, 0 left to right, 1 right to left, 2 top to bottom, 3 bottom to top.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    Right,
    Left,
    Down,
    Up,
}

impl Way {
    fn of(n: Option<f64>) -> Way {
        match n {
            Some(0.0) => Way::Right,
            Some(1.0) => Way::Left,
            Some(3.0) => Way::Up,
            _ => Way::Down,
        }
    }

    fn number(self) -> f64 {
        match self {
            Way::Right => 0.0,
            Way::Left => 1.0,
            Way::Down => 2.0,
            Way::Up => 3.0,
        }
    }

    fn vertical(self) -> bool {
        matches!(self, Way::Down | Way::Up)
    }

    /// Where a point lies along the way, increasing in the order of the items (the page's y axis is up).
    fn along(self, (x, y): (f64, f64)) -> f64 {
        match self {
            Way::Right => x,
            Way::Left => -x,
            Way::Down => -y,
            Way::Up => y,
        }
    }
}

/// What a classifier's own cells say of its layout. Lengths are drawing units; a cell that holds no finite number of its kind reads as none.
#[derive(Clone, Copy, Debug)]
struct Rules {
    way: Way,
    /// `User.msvSDListAlignment`: 0 against the left or top side, 1 centred, 2 against the right or bottom.
    alignment: f64,
    spacing: f64,
    margin: f64,
    /// `User.HdrHgt`; `None` where the list has none.
    header: Option<f64>,
}

fn length(n: Option<f64>) -> f64 {
    n.filter(|v| v.is_finite()).map_or(0.0, |v| v.max(0.0))
}

impl Rules {
    fn read(lens: &Lens<'_>, list: u32) -> Rules {
        Rules {
            way: Way::of(lens.user_number(list, "msvSDListDirection")),
            alignment: match lens.user_number(list, "msvSDListAlignment") {
                Some(n) if n == 1.0 || n == 2.0 => n,
                _ => 0.0,
            },
            spacing: length(lens.user_number(list, "msvSDListSpacing")),
            margin: length(lens.user_number(list, "msvSDContainerMargin")),
            header: lens.user_number(list, "HdrHgt").filter(|v| v.is_finite()).map(|v| v.max(0.0)),
        }
    }
}

/// What `list.info` says of a list.
#[derive(Clone, Debug, PartialEq)]
pub struct ListInfo {
    pub kind: ListKind,
    pub direction: f64,
    pub alignment: f64,
    /// Paper inches.
    pub spacing: f64,
    pub margin: f64,
    pub header: Option<f64>,
    /// The items, in the order the list names them.
    pub items: Vec<u32>,
    /// Whether DiaCraft lays the list out.
    pub laid: bool,
}

/// What the list `id` is: `None` for a shape that is no list.
pub fn list_info(doc: &Document, page: u32, id: u32) -> Result<Option<ListInfo>, Problem> {
    let p = Page::read(doc, page)?;
    let Some(kind) = kind_in(&p, id)? else { return Ok(None) };
    let lens = Lens::new(doc, page);
    let rules = Rules::read(&lens, id);
    let k = units_per_inch(doc, page);
    let paper = |v: f64| if k.is_finite() && k > 0.0 { v / k } else { v };
    // The layout's own reading: a one-sided name is no item.
    let items = list_items(doc, page, id)?;
    let laid = match kind {
        ListKind::Classifier => items.len() <= MAX_LIST_MEMBERS && !lens.turned(id) && !Settings::read(&p, id)?.locked && !p.on_locked_layer(id)?,
        ListKind::Lanes | ListKind::Phases => lists::direction(&p, id)?.is_some(),
        ListKind::Other => false,
    };
    Ok(Some(ListInfo {
        kind,
        direction: rules.way.number(),
        alignment: rules.alignment,
        spacing: paper(rules.spacing),
        margin: paper(rules.margin),
        header: rules.header.map(paper),
        items,
        laid,
    }))
}

// ---- the layout ------------------------------------------------------------------------------------------------------------------------------------------------

/// A cell to write: the shape, the cell and the number.
type Write = (u32, &'static str, f64);

/// Writes the cells among `writes` whose value is not the one wanted, a `GUARD` kept as it is, and works out what reads them. A shape on a locked layer is not written: the
/// refusal names it and its layer. → whether anything was written.
fn put(doc: &mut Document, page: u32, writes: &[Write]) -> Result<bool, Problem> {
    let mut wanted: Vec<(SheetRef, u32, &'static str, f64)> = Vec::new();
    {
        let lens = Lens::new(doc, page);
        let mut locks = Locks::default();
        for (id, name, value) in writes {
            let Some(sheet) = lens.sheet(*id) else { continue };
            let now = lens.reader.number(&sheet, name);
            if !value.is_finite() || (now - value).abs() <= EPS {
                continue;
            }
            if let Some(layer) = lens.locked_layer(&mut locks, *id)? {
                return Err(Problem::bad(follower_words(*id, &layer, "laid out")));
            }
            wanted.push((sheet, *id, name, *value));
        }
    }
    if wanted.is_empty() {
        return Ok(false);
    }
    // Working the cells out reads the page once, as a lane's layout does: charged to the edit's budget, so that an edit that lays many lists out ends.
    Work::new().charge(16 + doc.page(page).map_or(0, |p| p.shapes.len()) / 64)?;
    let before = doc.clone();
    let mut changed: Vec<(SheetRef, CellAddr)> = Vec::new();
    let mut touched = Unique::new();
    for (sheet, id, name, value) in wanted {
        let addr = CellAddr::direct(name);
        let outcome =
            write_value(doc, &sheet, &addr, &Quantity::new(value, Unit::Inch), WriteOrigin::Drawing).map_err(|e| Problem::failed(e.to_string()))?;
        if outcome == WriteOutcome::Written {
            changed.push((sheet, addr));
            touched.push(id);
        }
    }
    if changed.is_empty() {
        return Ok(false);
    }
    work_out(doc, &before, page, changed, touched.into_vec())?;
    Ok(true)
}

/// Works out what reads the `cells` written on the shapes `touched` of `page`, `before` being the document as it was before the writes.
fn work_out(doc: &mut Document, before: &Document, page: u32, changed: Vec<(SheetRef, CellAddr)>, touched: Vec<u32>) -> Result<(), Problem> {
    // A page with no connection has no connector to route and no shape held to a guide: the cells alone are worked out, with no walk of the page's list.
    if doc.page(page).is_none_or(|p| p.connects.is_empty()) {
        let changes = Changes { cells: changed, ..Changes::default() };
        settle::commit(doc, page, &changes)?;
        crate::draw::fields::refresh_changed(doc, page, &changes.cells);
    } else {
        settle(doc, before, page, &touched, &[])?;
    }
    Ok(())
}

/// Gives each of `ids`, items a move took out of a classifier, its master's width again, around its pin (census answer): the width the layout wrote over it goes, so that it inherits
/// the master's and its local pin and text follow. **What is not the layout's stays**: a width the item holds as a formula (the person's own, a `GUARD` among them, which the layout keeps too) and the
/// width of a shape with no master to take one from. An item dropped beyond the range of its drawing scale (`DropOnPageScale`) takes the master's width times that factor, as its drop did.
pub(super) fn restore_widths(doc: &mut Document, page: u32, ids: &[u32]) -> Result<(), Problem> {
    // An item that holds `User.ItemIndex` reads its place from its ties (`LISTORDER()`, -1 out of any list), and an entity's attribute its height from that: the ties the move
    // wrote are worked out first.
    let placed: Vec<u32> = {
        let worked = Worked::new(doc);
        let addr = row("ItemIndex");
        ids.iter()
            .copied()
            .filter(|id| {
                page_index::find_shape(doc, page, *id)
                    .is_some_and(|at| worked.resolver().resolve(&SheetRef::Shape(at), &addr).is_some_and(|found| found.formula.cell.is_some()))
            })
            .collect()
    };
    work_out_ties(doc, page, placed)?;
    // What each item takes: `None` inherits the master's width, `Some` is the master's at the item's drop factor.
    let mut takes: Vec<(u32, ShapeRef, Option<f64>)> = Vec::new();
    {
        let worked = Worked::new(doc);
        let addr = CellAddr::direct("Width");
        for id in ids {
            let Some(at) = page_index::find_shape(doc, page, *id) else { continue };
            let Some(own) = doc.shape(&at).and_then(|shape| shape.sheet.cell("Width")) else { continue };
            if matches!(own.formula, FormulaSlot::Local(_)) {
                continue;
            }
            let Ok(Some(step)) = worked.resolver().master_step(&at) else { continue };
            let master = SheetRef::Shape(step.shape);
            if worked.resolver().resolve(&master, &addr).is_none_or(|found| found.formula.source == Source::Default) {
                continue;
            }
            let factor = worked.number_named(&SheetRef::Shape(at.clone()), "DropOnPageScale").filter(|f| f.is_finite() && *f > 0.0);
            let scaled = factor
                .and_then(|factor| size_cells(&worked, &master, &Scaling::of(factor, 1.0), false))
                .and_then(|cells| cells.into_iter().find(|(name, _)| *name == "Width").map(|(_, value)| value));
            takes.push((*id, at, scaled));
        }
    }
    if takes.is_empty() {
        return Ok(());
    }
    // Working the cells out reads the page once, as the layout's writes do: charged to the edit's budget.
    Work::new().charge(16 + doc.page(page).map_or(0, |p| p.shapes.len()) / 64)?;
    let before = doc.clone();
    let mut changed: Vec<(SheetRef, CellAddr)> = Vec::with_capacity(takes.len());
    let mut touched = Unique::new();
    for (id, at, value) in takes {
        let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed(format!("shape {id} went away")))?;
        let mut sheet = shape.counted_sheet();
        let addr = CellAddr::direct("Width");
        match value {
            Some(value) => {
                sheet.set_cell(&addr, exact_length(value)).map_err(|e| Problem::failed(e.to_string()))?;
            }
            None => {
                sheet.remove_cell(&addr);
            }
        }
        changed.push((SheetRef::Shape(at), addr));
        touched.push(id);
    }
    work_out(doc, &before, page, changed, touched.into_vec())
}

/// Works out what reads the `Relationships` of the shapes `ids` of `page`: the ties a join, a leave or a reorder wrote (a shape that is not on the page is passed over).
fn work_out_ties(doc: &mut Document, page: u32, ids: impl IntoIterator<Item = u32>) -> Result<(), Problem> {
    let changed: Vec<(SheetRef, CellAddr)> = ids
        .into_iter()
        .filter_map(|id| page_index::find_shape(doc, page, id))
        .map(|at| (SheetRef::Shape(at), CellAddr::direct("Relationships")))
        .collect();
    crate::draw::drop_scale::recalculate(doc, page, changed)
}

/// A Member's text needs more height than its cell holds and its `Height` is no formula: the height it needs, else `None`. Each measurement is charged to the edit's budget.
fn text_need(lens: &Lens<'_>, id: u32) -> Result<Option<f64>, Problem> {
    let (Some(sheet), Some(shape)) = (lens.sheet(id), lens.shape(id)) else { return Ok(None) };
    let Some(text) = shape.text.as_ref().filter(|t| !t.parts.is_empty()) else { return Ok(None) };
    if !lens.categories(id, "msvShapeCategories")?.iter().any(|word| word.eq_ignore_ascii_case("Member"))
        || has_formula(&lens.reader, &sheet, "Height")
    {
        return Ok(None);
    }
    let bytes: usize = text.parts.iter().map(|part| if let TextPart::Chars(chars) = part { chars.len() } else { 1 }).sum();
    lens.work.charge(MEASURE_COST.saturating_add(bytes / TEXT_PER_STEP))?;
    let done =
        evaluate_text_with(lens.doc, &sheet, None, "TEXTHEIGHT(TheText,Width)", &crate::measure::eval_options(), &Budget::with_steps(MEASURE_STEPS));
    let EvalResult::Value(Calc::Number(need)) = done.result else { return Ok(None) };
    Ok((need.stored.is_finite() && need.stored > lens.number(id, "Height") + EPS).then_some(need.stored))
}

/// Whether the shape's cell `name` holds a formula, its own or inherited.
fn has_formula(reader: &Reader<'_>, sheet: &SheetRef, name: &str) -> bool {
    reader
        .resolver()
        .resolve(sheet, &CellAddr::direct(name))
        .and_then(|f| f.formula.cell)
        .is_some_and(|cell| matches!(cell.formula, FormulaSlot::Local(_) | FormulaSlot::Inherit))
}

/// The classifier to be laid out: its rules and the items it lays out, in order.
struct Subject {
    rules: Rules,
    items: Vec<u32>,
    /// Whether its items' heights follow their place (a database entity's, whose required categories name `DbListItem`: an attribute's `User.ItemIndex` reads `LISTORDER()`),
    /// so that the ties are worked out before the heights are read.
    by_place: bool,
    /// Where its left and top edges are, which the layout keeps.
    left: f64,
    top: f64,
}

/// The classifier `list`, when it is one that is laid out: not under Lock Container, not on a locked layer, not turned or flipped. Items that are connectors, or that an
/// earlier classifier lays out, are left out.
fn subject(lens: &Lens<'_>, list: u32) -> Result<Option<Subject>, Problem> {
    if !lens.is_classifier(list)? || lens.turned(list) || lens.locked(list) {
        return Ok(None);
    }
    if lens.locked_layer(&mut Locks::default(), list)?.is_some() {
        return Ok(None);
    }
    let Some(b) = lens.bounds(list)? else { return Ok(None) };
    let mut items = Vec::new();
    for item in lens.items(list)? {
        if !lens.one_d(item) && !lens.taken_by_an_earlier(list, item)? {
            items.push(item);
        }
    }
    let by_place = lens.categories(list, "msvSDListRequiredCategories")?.iter().any(|word| word.eq_ignore_ascii_case("DbListItem"));
    Ok(Some(Subject { rules: Rules::read(lens, list), items, by_place, left: b.x0, top: b.y1 }))
}

/// The first pass: every item takes the width of the inside; an item turned or flipped keeps its own. A list that runs across takes no first pass: every classifier runs down.
fn width_writes(lens: &Lens<'_>, s: &Subject, list: u32) -> Vec<Write> {
    if !s.rules.way.vertical() {
        return Vec::new();
    }
    let inside = lens.number(list, "Width") - 2.0 * s.rules.margin;
    if !(inside.is_finite() && inside > 0.0) {
        return Vec::new();
    }
    s.items.iter().filter(|id| !lens.turned(**id)).map(|id| (*id, "Width", inside)).collect()
}

/// The boxes of the items, as they are now: the width along `way`, the width across it.
fn sizes(lens: &Lens<'_>, items: &[u32], way: Way) -> Result<Vec<(u32, f64, f64, Rect)>, Problem> {
    let mut out = Vec::with_capacity(items.len());
    for id in items {
        let Some(b) = lens.bounds(*id)? else { continue };
        let (w, h) = (b.width(), b.height());
        let (along, across) = if way.vertical() { (h, w) } else { (w, h) };
        out.push((*id, along, across, b));
    }
    Ok(out)
}

/// The list's `Width` (for a list that runs across) and `Height`: the header, the margin, the items with the spacing between them, the margin. `None` when a sum is not finite.
fn outer(rules: &Rules, boxes: &[(u32, f64, f64, Rect)]) -> Option<(f64, f64)> {
    let n = boxes.len();
    let gaps = rules.spacing * f64::from(u32::try_from(n.saturating_sub(1)).ok()?);
    let along: f64 = boxes.iter().map(|b| b.1).sum::<f64>() + gaps;
    let across = boxes.iter().map(|b| b.2).fold(0.0_f64, f64::max);
    let header = rules.header.unwrap_or(0.0);
    let (w, h) = if rules.way.vertical() { (across, along) } else { (along, across) };
    let height = header + 2.0 * rules.margin + h;
    let width = 2.0 * rules.margin + w;
    (width.is_finite() && height.is_finite() && height > 0.0 && width >= 0.0).then_some((width, height))
}

/// The height a list with no item must be given, when its `Height`, `now`, is under its header plus both margins: that sum. `None` keeps `now`.
fn empty_height(now: f64, header: f64, margin: f64) -> Option<f64> {
    let least = header + 2.0 * margin;
    (least.is_finite() && now < least - EPS).then_some(least)
}

/// Where the left and top edges of each item go, from the list's left and top edges: one after another along the way, each placed across it by the alignment.
fn places(rules: &Rules, boxes: &[(u32, f64, f64, Rect)], (left, top): (f64, f64), (width, height): (f64, f64)) -> Vec<(u32, f64, f64)> {
    let header = rules.header.unwrap_or(0.0);
    let (inner_left, inner_top) = (left + rules.margin, top - header - rules.margin);
    let (inner_w, inner_h) = (width - 2.0 * rules.margin, height - header - 2.0 * rules.margin);
    let across = |size: f64, room: f64| (room - size).max(0.0) * rules.alignment / 2.0;
    let mut out = Vec::with_capacity(boxes.len());
    let mut done = 0.0_f64;
    for (id, along, size, _) in boxes {
        let at = match rules.way {
            Way::Down => (*id, inner_left + across(*size, inner_w), inner_top - done),
            Way::Up => (*id, inner_left + across(*size, inner_w), inner_top - inner_h + done + along),
            Way::Right => (*id, inner_left + done, inner_top - across(*size, inner_h)),
            Way::Left => (*id, inner_left + inner_w - done - along, inner_top - across(*size, inner_h)),
        };
        out.push(at);
        done += along + rules.spacing;
    }
    out
}

/// The pin writes that put the shape `id`'s box with its left edge at `left` and its top edge at `top`.
fn pin_writes(lens: &Lens<'_>, id: u32, b: &Rect, (left, top): (f64, f64)) -> [Write; 2] {
    [(id, "PinX", lens.number(id, "PinX") + (left - b.x0)), (id, "PinY", lens.number(id, "PinY") + (top - b.y1))]
}

/// Lays out the classifier list `list` in the current edit. → whether anything was written. A shape that is no classifier list writes nothing and is no error. **A list with
/// no item is not laid out**: it keeps its `Width` and `Height`, and only a `Height` under its header and margins is raised to them.
pub(crate) fn lay_out_classifier(doc: &mut Document, page: u32, list: u32) -> Result<bool, Problem> {
    lay_out(doc, page, list, None)
}

/// [`lay_out_classifier`], keeping the top edge at `top` where one is given, else where the list's is.
fn lay_out(doc: &mut Document, page: u32, list: u32, top: Option<f64>) -> Result<bool, Problem> {
    let Some(mut s) = subject(&Lens::new(doc, page), list)? else { return Ok(false) };
    s.top = top.unwrap_or(s.top);
    // A join, a leave or a reorder wrote ties that the cells reading them (`LISTORDER()`, `LISTSHEETREF()`) have not seen: an entity's items' heights follow them.
    if s.by_place {
        work_out_ties(doc, page, std::iter::once(list).chain(s.items.iter().copied()))?;
    }
    let widths = width_writes(&Lens::new(doc, page), &s, list);
    let mut written = put(doc, page, &widths)?;
    let heights: Vec<Write> = {
        let lens = Lens::new(doc, page);
        let mut heights = Vec::new();
        for id in &s.items {
            if let Some(h) = text_need(&lens, *id)? {
                heights.push((*id, "Height", h));
            }
        }
        heights
    };
    written |= put(doc, page, &heights)?;
    let size = {
        let lens = Lens::new(doc, page);
        if s.items.is_empty() {
            let least = empty_height(lens.number(list, "Height"), s.rules.header.unwrap_or(0.0), s.rules.margin);
            least.map(|height| (list, "Height", height)).into_iter().collect()
        } else {
            let boxes = sizes(&lens, &s.items, s.rules.way)?;
            let Some((width, height)) = outer(&s.rules, &boxes) else { return Ok(written) };
            if s.rules.way.vertical() { vec![(list, "Height", height)] } else { vec![(list, "Width", width), (list, "Height", height)] }
        }
    };
    written |= put(doc, page, &size)?;
    let pins = {
        let lens = Lens::new(doc, page);
        let Some(b) = lens.bounds(list)? else { return Ok(written) };
        let mut pins: Vec<Write> = pin_writes(&lens, list, &b, (s.left, s.top)).to_vec();
        let boxes = sizes(&lens, &s.items, s.rules.way)?;
        for (id, l, t) in places(&s.rules, &boxes, (s.left, s.top), (lens.number(list, "Width"), lens.number(list, "Height"))) {
            if let Some((_, _, _, now)) = boxes.iter().find(|b| b.0 == id) {
                pins.extend(pin_writes(&lens, id, now, (l, t)));
            }
        }
        pins
    };
    written |= put(doc, page, &pins)?;
    if written {
        fit_holders(doc, page, list)?;
    }
    Ok(written)
}

/// Fits the containers a classifier that was laid out stands in: it may be a different size. A classifier in no container costs no read of the page.
fn fit_holders(doc: &mut Document, page: u32, list: u32) -> Result<(), Problem> {
    let holders = {
        let lens = Lens::new(doc, page);
        lens.ties(list)?.ids(IN_CONTAINER)
    };
    if !holders.is_empty() {
        super::fit::refit(doc, page, &holders, false)?;
    }
    Ok(())
}

// ---- what may join -----------------------------------------------------------------------------------------------------------------------------------------------

/// Whether a formula of `PinX` or `PinY` forbids a layout to move the shape: `BOUND`, `GUARD` or `SETATREF`.
fn pin_held(reader: &Reader<'_>, sheet: &SheetRef) -> bool {
    ["PinX", "PinY"].into_iter().any(|name| {
        let Some(cell) = reader.resolver().resolve(sheet, &CellAddr::direct(name)).and_then(|f| f.formula.cell) else { return false };
        let FormulaSlot::Local(formula) = &cell.formula else { return false };
        matches!(&formula.ast, Ok(Expr::Call(call)) if call.is("BOUND") || call.is("GUARD") || call.is("SETATREF"))
    })
}

/// The words of a `User.msvStructureType`.
fn structure_type(reader: &Reader<'_>, sheet: &SheetRef) -> Option<String> {
    let addr = row("msvStructureType");
    let found = reader.resolver().resolve(sheet, &addr)?;
    Some(reader.worked().text_of(sheet, &addr, &found)?.trim().to_owned())
}

/// Why the shape `id` joins no classifier whatever its categories: it is a list or a callout, a connector, or its pin is held by a formula. `None` for a shape that may.
fn never_joins(page: &Page<'_>, id: u32) -> Result<Option<&'static str>, Problem> {
    page.work.charge(4)?;
    let Some(sheet) = page.sheet(id) else { return Ok(Some("it is no shape of the page's own list")) };
    let guide = page.shape_ref(id).and_then(|at| page.doc.shape(&at)).is_some_and(|s| s.kind == ShapeType::Guide);
    Ok(if guide {
        Some("it is a guide")
    } else if page.typed(id) == Some("List") {
        Some("it is a list")
    } else if structure_type(&page.reader, &sheet).is_some_and(|t| t == "Callout") {
        Some("it is a callout")
    } else if page.reader.is_one_d(&sheet) {
        Some("it is a connector or a line")
    } else if pin_held(&page.reader, &sheet) {
        Some("its PinX or PinY holds BOUND, GUARD or SETATREF")
    } else {
        None
    })
}

/// Whether a shape of these categories is one the classifier takes (on categories given: the shape need not be on the page).
fn admits_categories(page: &Page<'_>, list: u32, categories: &[&str]) -> Result<bool, Problem> {
    if categories.iter().any(|c| c.eq_ignore_ascii_case("DoNotContain")) {
        return Ok(false);
    }
    let named = |words: &[String]| words.iter().any(|word| categories.iter().any(|c| c.eq_ignore_ascii_case(word)));
    let required = page.categories(list, "msvSDListRequiredCategories")?;
    if !required.is_empty() && !named(&required) {
        return Ok(false);
    }
    Ok(!named(&page.categories(list, "msvSDListExcludedCategories")?))
}

/// The classifiers of a page that is read, with the items each holds, and the list that lays each item out (the first in page order).
pub(super) struct Classifiers {
    /// In page order: `ID`, items.
    lists: Vec<(u32, Vec<u32>)>,
    holder: HashMap<u32, u32>,
}

impl Classifiers {
    pub(super) fn read(page: &Page<'_>) -> Result<Classifiers, Problem> {
        let mut found = Classifiers { lists: Vec::new(), holder: HashMap::new() };
        for list in &page.containers {
            if page.typed(*list) != Some("List") || !is_classifier(page, *list)? {
                continue;
            }
            // Tied both ways, as the layout takes them.
            let items = list_items(page.doc, page.id, *list)?;
            for item in &items {
                found.holder.entry(*item).or_insert(*list);
            }
            found.lists.push((*list, items));
        }
        Ok(found)
    }

    pub(super) fn is_empty(&self) -> bool {
        self.lists.is_empty()
    }

    /// The classifier that lays `item` out.
    pub(super) fn holder_of(&self, item: u32) -> Option<u32> {
        self.holder.get(&item).copied()
    }

    pub(super) fn contains(&self, list: u32) -> bool {
        self.lists.iter().any(|(l, _)| *l == list)
    }

    /// The items of the classifier `list`, as the page was read.
    pub(super) fn items_of(&self, list: u32) -> Option<&[u32]> {
        self.lists.iter().find(|(l, _)| *l == list).map(|(_, items)| items.as_slice())
    }

    /// Whether the classifier takes and loses no item: Lock Container, or a locked layer.
    fn frozen(page: &Page<'_>, list: u32) -> Result<(bool, bool), Problem> {
        Ok((Settings::read(page, list)?.locked, page.on_locked_layer(list)?))
    }
}

/// How a classifier holds a point: in its box, or in the band below it.
#[derive(Clone, Copy, Debug)]
struct Hold {
    band: bool,
    /// The area of the box, or how far below the bottom edge the point is.
    measure: f64,
}

impl Hold {
    /// Whether this hold takes a shape from `other`: a box beats a band; of two boxes the smaller wins, and of two bands the one whose bottom edge is nearer (our reading).
    fn beats(self, other: Hold) -> bool {
        if self.band != other.band {
            return !self.band;
        }
        self.measure < other.measure
    }
}

/// Where a classifier list takes an arriving shape: its box and the band below it (a drop, a move and a duplicate), or its box alone (a paste).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Zone {
    BoxAndBand,
    BoxOnly,
}

/// The depth of the band in the drawing units of a page that has `k` of them to a paper inch.
fn band_depth(k: f64) -> f64 {
    if k.is_finite() && k > 0.0 { BAND_IN * k } else { BAND_IN }
}

/// How far below the bottom edge of `b` the point is when it is in the band `depth` deep there: strictly between the left and right edges, more than nothing and at most `depth` down.
fn band_below(b: &Rect, depth: f64, (x, y): (f64, f64)) -> Option<f64> {
    let below = b.y0 - y;
    (x > b.x0 + EPS && x < b.x1 - EPS && below > EPS && below <= depth + EPS).then_some(below)
}

/// How the classifier `list`, whose box is `b`, holds `point`, if it does: in the box, or, where `zone` says so, in the band below it for a list whose items run down and that is neither
/// turned nor flipped.
fn hold_of(page: &Page<'_>, list: u32, b: &Rect, point: (f64, f64), zone: Zone) -> Option<Hold> {
    if b.contains(point) {
        return Some(Hold { band: false, measure: b.area() });
    }
    if zone == Zone::BoxOnly {
        return None;
    }
    let below = band_below(b, band_depth(page.k), point)?;
    let sheet = page.sheet(list)?;
    (way_of(page, list) == Way::Down && !page.reader.pose(&sheet).is_turned_or_flipped()).then_some(Hold { band: true, measure: below })
}

/// The classifier whose zone ([`Zone`]) holds the point `centre` and that takes a shape for which `admits` says so: the best hold ([`Hold::beats`]), never one among `moving`, turned or
/// flipped, under Lock Container or on a locked layer. A list drawn later wins a tie.
fn target_at(
    page: &Page<'_>,
    classifiers: &Classifiers,
    centre: (f64, f64),
    moving: &HashSet<u32>,
    zone: Zone,
    admits: impl Fn(u32) -> Result<bool, Problem>,
) -> Result<Option<(u32, Hold)>, Problem> {
    let mut best: Option<(Hold, u32)> = None;
    for (list, _) in &classifiers.lists {
        page.work.charge(1)?;
        if moving.contains(list) || !page.usable(*list)? {
            continue;
        }
        let Some(b) = page.bounds(*list)? else { continue };
        let Some(hold) = hold_of(page, *list, &b, centre, zone) else { continue };
        if !admits(*list)? {
            continue;
        }
        let Some(sheet) = page.sheet(*list) else { continue };
        let (locked, layer) = Classifiers::frozen(page, *list)?;
        if locked || layer || page.reader.pose(&sheet).is_turned_or_flipped() {
            continue;
        }
        if best.is_none_or(|(held, _)| !held.beats(hold)) {
            best = Some((hold, *list));
        }
    }
    Ok(best.map(|(hold, list)| (list, hold)))
}

/// The way the items of the classifier `list` lie.
fn way_of(page: &Page<'_>, list: u32) -> Way {
    let Some(sheet) = page.sheet(list) else { return Way::Down };
    Way::of(page.reader.is_set(&sheet, &row("msvSDListDirection")).then(|| page.reader.addr_number(&sheet, &row("msvSDListDirection"))))
}

/// The place (0-based) among `others` (the list's items but the ones moved) that a middle at `centre` gives: before the first whose middle lies after it along the way, else the end.
fn place_of(page: &Page<'_>, way: Way, others: &[u32], centre: (f64, f64)) -> Result<usize, Problem> {
    let mut middles = Vec::with_capacity(others.len());
    for id in others {
        middles.push(page.bounds(*id)?.map(|b| b.centre()));
    }
    Ok(first_after(way, &middles, centre))
}

/// The index of the first of `middles` that lies after `centre` along the way, else their number. A shape with no box has no middle and is passed over.
fn first_after(way: Way, middles: &[Option<(f64, f64)>], centre: (f64, f64)) -> usize {
    let at = way.along(centre);
    middles.iter().position(|m| m.is_some_and(|m| way.along(m) > at)).unwrap_or(middles.len())
}

/// The index among `others` items of the place `at`, counted from 1: below 1 is the first, past the end is the end (the nearest valid place).
fn index_of_place(at: usize, others: usize) -> usize {
    at.saturating_sub(1).min(others)
}

/// What a drop, a move or a paste did to the classifiers.
#[derive(Debug, Default)]
pub(super) struct Arrived {
    /// The moved shapes that are items now: they follow their classifier's containers, and the container step leaves them.
    pub items: HashSet<u32>,
    /// The classifiers whose items changed, or whose items moved: each is laid out.
    pub lists: Vec<u32>,
    /// The shapes that joined or kept their place, by the classifier they are in.
    pub joined: Vec<(u32, Vec<u32>)>,
    /// The items a move took out of a classifier: each takes its master's width again ([`restore_widths`]).
    pub left: Vec<u32>,
}

/// What a move, a drop or a paste of `ids` does to the classifier lists: a shape whose middle is in the zone of a classifier that takes it (its box, and, but for a paste, the band below it)
/// joins it at the place its middle gives, or takes that place in the one it is in; an item whose middle left the zone leaves; a shape that is moved with its classifier is left alone; a locked
/// classifier (Lock Container) loses no item (an item moved out of it is refused in words) and takes none, and one on a locked layer is passed over. The ties are written to `graph`.
/// `copies` names, for a duplicate, the shape each of `ids` was copied from: a copy of an item of a list joins that list right after its source, wherever its step put it, and takes no
/// zone test (census answer).
pub(super) fn arrive(
    page: &Page<'_>,
    classifiers: &Classifiers,
    graph: &mut Graph,
    ids: &[u32],
    still: &HashSet<u32>,
    zone: Zone,
    copies: &HashMap<u32, u32>,
) -> Result<Arrived, Problem> {
    let mut out = Arrived::default();
    let moved: HashSet<u32> = ids.iter().copied().collect();
    // Where each shape goes, in the order the shapes are named, each once.
    let mut going: Vec<(u32, Option<u32>, Option<u32>)> = Vec::new();
    // The copies that go right after their sources, by the source.
    let mut after: HashMap<u32, u32> = HashMap::new();
    let mut seen: HashSet<u32> = HashSet::new();
    for id in ids {
        if !seen.insert(*id) || !page.has(*id) || classifiers.contains(*id) {
            continue;
        }
        let current = classifiers.holder_of(*id);
        if current.is_some_and(|c| moved.contains(&c)) {
            out.items.insert(*id);
            continue;
        }
        // A shape the move left where it was keeps what it had: it joins no list and leaves none.
        if still.contains(id) {
            continue;
        }
        if current.is_none()
            && let Some((list, source)) = list_of_source(page, classifiers, *id, copies, &moved)?
        {
            going.push((*id, None, Some(list)));
            after.insert(*id, source);
            continue;
        }
        if let Some(c) = current {
            let (locked, layer) = Classifiers::frozen(page, c)?;
            let held = match (page.bounds(*id)?, page.bounds(c)?) {
                (Some(me), Some(b)) => hold_of(page, c, &b, me.centre(), zone).is_some(),
                _ => true,
            };
            if locked && !held {
                return Err(locked_words(*id, c, "moved out of it"));
            }
            if locked || layer {
                if layer && !held {
                    page.pass_over(c);
                }
                out.items.insert(*id);
                continue;
            }
        }
        let target = target_for(page, classifiers, *id, current, &moved, zone)?;
        if target.is_some() || current.is_some() {
            going.push((*id, current, target));
        }
    }
    apply_moves(page, classifiers, graph, &going, &after, &mut out)?;
    Ok(out)
}

/// The list a copy joins by its source, and the source: for the copy `id` of a shape that is an item of a classifier, that classifier, when it takes the copy (not among the shapes
/// moved, not turned or flipped, under no Lock Container and on no locked layer, admitting the copy's categories). `None` for any other copy, which joins by its middle.
fn list_of_source(
    page: &Page<'_>,
    classifiers: &Classifiers,
    id: u32,
    copies: &HashMap<u32, u32>,
    moving: &HashSet<u32>,
) -> Result<Option<(u32, u32)>, Problem> {
    let Some(source) = copies.get(&id).copied() else { return Ok(None) };
    let Some(list) = classifiers.holder_of(source) else { return Ok(None) };
    page.work.charge(1)?;
    if moving.contains(&list) || !page.usable(list)? || !page.usable(id)? || never_joins(page, id)?.is_some() || !page.admits(list, id)? {
        return Ok(None);
    }
    let (locked, layer) = Classifiers::frozen(page, list)?;
    let turned = page.sheet(list).is_none_or(|sheet| page.reader.pose(&sheet).is_turned_or_flipped());
    Ok((!locked && !layer && !turned).then_some((list, source)))
}

/// The classifier the shape `id` goes to: the one that holds its middle best and takes it; the one it is in while its middle is in that one's zone and nothing holds it better.
fn target_for(
    page: &Page<'_>,
    classifiers: &Classifiers,
    id: u32,
    current: Option<u32>,
    moving: &HashSet<u32>,
    zone: Zone,
) -> Result<Option<u32>, Problem> {
    let Some(me) = page.bounds(id)? else { return Ok(current) };
    let joins = never_joins(page, id)?.is_none() && page.usable(id)?;
    let found = target_at(page, classifiers, me.centre(), moving, zone, |list| Ok(joins && current != Some(list) && page.admits(list, id)?))?;
    let stays = match current {
        Some(c) => page.bounds(c)?.and_then(|b| hold_of(page, c, &b, me.centre(), zone)).map(|hold| (c, hold)),
        None => None,
    };
    Ok(match (stays, found) {
        (Some((_, held)), Some((list, hold))) if hold.beats(held) => Some(list),
        (Some((c, _)), _) => Some(c),
        (None, found) => found.map(|(list, _)| list),
    })
}

/// Takes the leavers out of their lists and puts the others where their middles say, several to one list as a block in the order they had.
fn apply_moves(
    page: &Page<'_>,
    classifiers: &Classifiers,
    graph: &mut Graph,
    going: &[(u32, Option<u32>, Option<u32>)],
    after: &HashMap<u32, u32>,
    out: &mut Arrived,
) -> Result<(), Problem> {
    let mut touched = Unique::new();
    // What this move takes out of each list, as (list, item): a list that also takes a shape builds its new order without it.
    let mut departed: HashSet<(u32, u32)> = HashSet::new();
    for (id, current, target) in going {
        if let Some(c) = current
            && *target != Some(*c)
        {
            graph.list_leave(page, *c, *id)?;
            touched.push(*c);
            departed.insert((*c, *id));
            out.left.push(*id);
        }
    }
    let mut targets = Unique::new();
    for (_, _, target) in going {
        if let Some(t) = target {
            targets.push(*t);
        }
    }
    for list in targets.into_vec() {
        // The items the list had, less the ones this move took out: the order written below names only these and the ones put in.
        let order: Vec<u32> = classifiers.items_of(list).unwrap_or_default().iter().copied().filter(|id| !departed.contains(&(list, *id))).collect();
        // The copies of items that go right after their sources and the shapes that go where their middles say.
        let (copies, block): (Vec<u32>, Vec<u32>) = going.iter().filter(|g| g.2 == Some(list)).map(|g| g.0).partition(|id| after.contains_key(id));
        let block = in_order(page, way_of(page, list), &order, block)?;
        let set: HashSet<u32> = block.iter().copied().collect();
        let others: Vec<u32> = order.iter().copied().filter(|id| !set.contains(id)).collect();
        let first = block.first().and_then(|id| page.bounds(*id).transpose()).transpose()?;
        // A shape with no box is passed over, as it always was.
        let block = if first.is_some() { block } else { Vec::new() };
        if block.is_empty() && copies.is_empty() {
            continue;
        }
        let mut new = others;
        if let Some(first) = first {
            let at = place_of(page, way_of(page, list), &new, first.centre())?;
            let at = at.min(new.len());
            new.splice(at..at, block.iter().copied());
        }
        // Each copy right after its own source, wherever its step put it; the sources are in the order the list has them.
        for copy in &copies {
            let place = after.get(copy).and_then(|source| new.iter().position(|id| id == source)).map_or(new.len(), |at| at.saturating_add(1));
            new.insert(place.min(new.len()), *copy);
        }
        if new.len() > MAX_LIST_MEMBERS {
            return Err(too_many(list, new.len()));
        }
        let joined: Vec<u32> = block.into_iter().chain(copies).collect();
        for id in &joined {
            graph.list_put(page, list, *id, None)?;
            out.items.insert(*id);
        }
        graph.list_order(page, list, &new)?;
        touched.push(list);
        out.joined.push((list, joined));
    }
    out.lists = touched.into_vec();
    Ok(())
}

/// `block` in the order of where the shapes' middles lie along the way, the order the list has them now settling a tie.
fn in_order(page: &Page<'_>, way: Way, now: &[u32], block: Vec<u32>) -> Result<Vec<u32>, Problem> {
    let index: HashMap<u32, usize> = now.iter().enumerate().map(|(n, id)| (*id, n)).collect();
    let mut keyed: Vec<(f64, usize, u32)> = Vec::with_capacity(block.len());
    for id in block {
        let along = page.bounds(id)?.map_or(0.0, |b| way.along(b.centre()));
        keyed.push((along, index.get(&id).copied().unwrap_or(usize::MAX), id));
    }
    keyed.shared_sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    Ok(keyed.into_iter().map(|(_, _, id)| id).collect())
}

/// Puts the items of the classifiers `lists` in the containers their classifier is in, and takes them out of the others: a locked container, and one on a locked layer, takes
/// and loses none. → the containers whose members changed.
pub(super) fn follow_containers(
    page: &Page<'_>,
    classifiers: &Classifiers,
    graph: &mut Graph,
    lists: &[(u32, Vec<u32>)],
) -> Result<Vec<u32>, Problem> {
    let mut affected = Unique::new();
    for (list, items) in lists {
        if !classifiers.contains(*list) {
            continue;
        }
        let mut want: Vec<u32> = Vec::new();
        for c in graph.containers_of(page, *list)? {
            if page.is_container(c) && graph.ties(page, *list)?.contains(IN_CONTAINER, c) {
                want.push(c);
            }
        }
        for item in items {
            if !page.has(*item) || !page.usable(*item)? {
                continue;
            }
            let have = graph.containers_of(page, *item)?;
            for c in &have {
                let cand = page.candidate(*c)?;
                if !want.contains(c) && !cand.locked && !cand.on_locked_layer && cand.usable {
                    graph.leave(page, *c, *item)?;
                    affected.push(*c);
                }
            }
            for c in &want {
                let cand = page.candidate(*c)?;
                if !have.contains(c) && !cand.locked && !cand.on_locked_layer && cand.usable && !graph.would_loop(page, *c, *item)? {
                    graph.join(page, *c, *item, None)?;
                    affected.push(*c);
                }
            }
        }
    }
    Ok(affected.into_vec())
}

// ---- after an edit -----------------------------------------------------------------------------------------------------------------------------------------------

/// The classifiers an edit left to be laid out: those whose own `Width`, `Height` or `User.HdrHgt` it changed, and those that hold an item whose `Height`
/// (or, for one whose height is no formula, whose text) it changed. **Only the chunks of a page's list the edit did not share are looked into**, each beside the chunk that was in
/// the same place before.
fn changed_lists(before: &Document, doc: &Document, page: u32) -> Result<Vec<u32>, Problem> {
    let (Some(now), Some(was)) = (doc.page(page), before.page(page)) else { return Ok(Vec::new()) };
    let (now_chunks, was_chunks) = (now.shapes.chunk_arcs(), was.shapes.chunk_arcs());
    let (new, old) = (Reader::new(doc), Reader::new(before));
    let work = Work::new();
    let mut found = Unique::new();
    let (mut place, mut old_place) = (0_usize, 0_usize);
    for (k, chunk) in now_chunks.iter().enumerate() {
        let earlier = was_chunks.get(k);
        if !earlier.is_some_and(|e| std::sync::Arc::ptr_eq(e, chunk)) {
            let mut then: HashMap<u32, (usize, &Shape)> = HashMap::new();
            for (offset, shape) in earlier.into_iter().flat_map(|e| e.iter().enumerate()) {
                then.insert(shape.id, (old_place.saturating_add(offset), shape));
            }
            for (offset, shape) in chunk.iter().enumerate() {
                work.charge(1)?;
                if found.len() >= MAX_FOLLOWED {
                    break;
                }
                let Some((at_then, was_shape)) = then.get(&shape.id).copied() else { continue };
                if std::ptr::eq(was_shape, &**shape) || (std::sync::Arc::ptr_eq(&was_shape.sheet, &shape.sheet) && was_shape.text == shape.text) {
                    continue;
                }
                let (Ok(here), Ok(there)) = (u32::try_from(place.saturating_add(offset)), u32::try_from(at_then)) else { continue };
                let at = SheetRef::Shape(ShapeRef::top(diacraft_doc::Owner::Page(page), here));
                let at_then = SheetRef::Shape(ShapeRef::top(diacraft_doc::Owner::Page(page), there));
                let differs = |name: &str| (new.number(&at, name) - old.number(&at_then, name)).abs() > EPS;
                if typed_container(&new, &at) == Some("List") {
                    let header = (new.addr_number(&at, &row("HdrHgt")) - old.addr_number(&at_then, &row("HdrHgt"))).abs() > EPS;
                    if header || differs("Width") || differs("Height") {
                        found.push(shape.id);
                    }
                    continue;
                }
                let held = ties_of(&new, &work, &at)?.ids(IN_LIST);
                if held.is_empty() {
                    continue;
                }
                if differs("Height") || (was_shape.text != shape.text && !has_formula(&new, &at, "Height")) {
                    // A shape can name thousands of lists: the cap holds here too.
                    for list in held.into_iter().take(MAX_FOLLOWED.saturating_sub(found.len())) {
                        found.push(list);
                    }
                }
            }
        }
        place = place.saturating_add(chunk.len());
        old_place = old_place.saturating_add(earlier.map_or(0, |e| e.len()));
    }
    Ok(found.into_vec())
}

/// The classifier lists the shape at `at` of page `page` is an item of: the lists its `DEPENDSON(5, ...)` names that are classifier lists. Change Shape lays them out
/// again when it replaces the item, whose new `ID` the step after the edit cannot match against the shapes before it ([`follow_edit`]; R31 (d)).
pub(crate) fn classifier_lists_of(doc: &Document, page: u32, at: &ShapeRef) -> Result<Vec<u32>, Problem> {
    lists_in(&Lens::new(doc, page), &SheetRef::Shape(at.clone()))
}

/// [`classifier_lists_of`] with the lens that is made already.
fn lists_in(lens: &Lens<'_>, sheet: &SheetRef) -> Result<Vec<u32>, Problem> {
    let ties = ties_of(&lens.reader, &lens.work, sheet)?;
    let mut out = Vec::new();
    for list in ties.ids(IN_LIST) {
        if lens.is_classifier(list)? {
            out.push(list);
        }
    }
    Ok(out)
}

/// The classifier lists each shape of `ids` is an item of, in the order of `ids`, tied both ways: a list the shape names that does not name it back is not one of them. A shape that is no
/// top-level shape of the page, and every shape of a page that can hold no container, is in none. Only the shapes named, and the lists they name, are found, by `ID` in the session's index, never by a walk
/// of the page's list (`drop_page_scan`'s count).
pub(crate) fn classifier_lists_held(doc: &Document, page: u32, ids: &[u32]) -> Result<Vec<Vec<u32>>, Problem> {
    if !page_index::ask(|index| index.may_hold_containers(doc, page)) {
        return Ok(vec![Vec::new(); ids.len()]);
    }
    let lens = Lens::new(doc, page);
    ids.iter()
        .map(|id| {
            let Some(sheet) = lens.sheet(*id) else { return Ok(Vec::new()) };
            let mut held = Vec::new();
            for list in lists_in(&lens, &sheet)? {
                lens.work.charge(1)?;
                if lens.ties(list)?.contains(LIST_MEMBERS, *id) {
                    held.push(list);
                }
            }
            Ok(held)
        })
        .collect()
}

/// The step of an edit that lays out the classifier lists the edit changed, in the edit's one undo step. A page the edit did not touch is passed by its shared allocation.
pub(crate) fn follow_edit(before: &Document, doc: &mut Document) -> Result<(), Problem> {
    let mut wanted: Vec<(u32, Vec<u32>)> = Vec::new();
    for page in doc.pages.iter() {
        let Some(was) = before.pages.iter().find(|p| p.id == page.id) else { continue };
        if std::sync::Arc::ptr_eq(page, was) {
            continue;
        }
        let lists = changed_lists(before, doc, page.id)?;
        if !lists.is_empty() {
            wanted.push((page.id, lists));
        }
    }
    for (page, lists) in wanted {
        for list in lists {
            let top = top_to_keep(before, doc, page, list)?;
            lay_out(doc, page, list, top)?;
        }
    }
    Ok(())
}

/// Where the layout after an edit puts the top edge of the alternative fragment `list` when the edit changed its height and no operand's: where the edge was before the edit (the
/// owner's ruling (a)). The fragment is as tall as its header and operands, so a drag of its top or bottom edge snaps back, and a drag of the top edge does not move it. `None` for any
/// other list and any other edit: the layout keeps the top edge it finds.
fn top_to_keep(before: &Document, doc: &Document, page: u32, list: u32) -> Result<Option<f64>, Problem> {
    let now = Lens::new(doc, page);
    if !now.categories(list, "msvSDListRequiredCategories")?.iter().any(|word| word.eq_ignore_ascii_case("Interaction operand")) {
        return Ok(None);
    }
    let then = Lens::new(before, page);
    let same = |id: u32| (now.number(id, "Height") - then.number(id, "Height")).abs() <= EPS;
    if then.at(list).is_none() || same(list) {
        return Ok(None);
    }
    let items = now.items(list)?;
    if items != then.items(list)? || !items.iter().all(|item| same(*item)) {
        return Ok(None);
    }
    Ok(then.bounds(list)?.map(|b| b.y1))
}

// ---- the place of a drop, and the commands -----------------------------------------------------------------------------------------------------------------------

/// Where a shape would join a classifier list: the list, the place (0-based) and the insertion bar's two ends in paper inches.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ListPlace {
    pub list: u32,
    pub at: usize,
    pub bar: Bar,
}

/// The two ends of a bar.
type Bar = ((f64, f64), (f64, f64));

/// The bar across the list's inside where a shape at place `at` among the items `others` would go: between two items, above the first or below the last.
fn bar_at(page: &Page<'_>, list: u32, way: Way, others: &[u32], at: usize) -> Result<Option<Bar>, Problem> {
    let (Some(sheet), Some(b)) = (page.sheet(list), page.bounds(list)?) else { return Ok(None) };
    let margin = length(Some(page.reader.addr_number(&sheet, &row("msvSDContainerMargin"))));
    let header = length(Some(page.reader.addr_number(&sheet, &row("HdrHgt"))));
    let inside = Rect { x0: b.x0 + margin, y0: b.y0 + margin, x1: b.x1 - margin, y1: b.y1 - header - margin };
    // The coordinate across the bar: the far edge of the item before the place, else the near edge of the one after it, else the start of the inside.
    let before = match at.checked_sub(1).and_then(|n| others.get(n)) {
        Some(id) => page.bounds(*id)?,
        None => None,
    };
    let after = match others.get(at) {
        Some(id) => page.bounds(*id)?,
        None => None,
    };
    let line = match way {
        Way::Down => before.map(|r| r.y0).or_else(|| after.map(|r| r.y1)).unwrap_or(inside.y1),
        Way::Up => before.map(|r| r.y1).or_else(|| after.map(|r| r.y0)).unwrap_or(inside.y0),
        Way::Right => before.map(|r| r.x1).or_else(|| after.map(|r| r.x0)).unwrap_or(inside.x0),
        Way::Left => before.map(|r| r.x0).or_else(|| after.map(|r| r.x1)).unwrap_or(inside.x1),
    };
    Ok(Some(if way.vertical() { ((inside.x0, line), (inside.x1, line)) } else { ((line, inside.y0), (line, inside.y1)) }))
}

/// Where a shape with these categories, whose middle is at `centre` (paper inches, y up, as the window's drop preview has it), would join a classifier list. `moving` are the shapes being
/// dragged: never a target, and left out of the places. `None` when no classifier list takes it there.
pub fn list_place(doc: &Document, page: u32, centre: (f64, f64), categories: &[&str], moving: &[u32]) -> Result<Option<ListPlace>, Problem> {
    if !(centre.0.is_finite() && centre.1.is_finite()) {
        return Ok(None);
    }
    if !page_index::ask(|index| index.may_hold_containers(doc, page)) {
        return Ok(None);
    }
    let p = Page::read(doc, page)?;
    let classifiers = Classifiers::read(&p)?;
    if classifiers.is_empty() {
        return Ok(None);
    }
    let k = p.k;
    let moving: HashSet<u32> = moving.iter().copied().collect();
    let point = (centre.0 * k, centre.1 * k);
    // A drop's bar: the box and the band below it.
    let Some((list, _)) = target_at(&p, &classifiers, point, &moving, Zone::BoxAndBand, |list| admits_categories(&p, list, categories))? else {
        return Ok(None);
    };
    let others: Vec<u32> = classifiers
        .lists
        .iter()
        .find(|(l, _)| *l == list)
        .map(|(_, items)| items.iter().copied().filter(|id| !moving.contains(id)).collect())
        .unwrap_or_default();
    let way = way_of(&p, list);
    let at = place_of(&p, way, &others, point)?;
    let Some((a, b)) = bar_at(&p, list, way, &others, at)? else { return Ok(None) };
    let paper = |(x, y): (f64, f64)| if k.is_finite() && k > 0.0 { (x / k, y / k) } else { (x, y) };
    Ok(Some(ListPlace { list, at, bar: (paper(a), paper(b)) }))
}

// ---- a drag of shapes on the page: which may join, and where its locks let each go ------------------------------------------------------------------------------

/// The most shapes of one drag that [`list_drag`] looks at.
pub const MAX_DRAGGED: usize = 512;

/// A shape of a drag that a classifier list may take: what the insertion bar is asked with.
#[derive(Clone, Debug, PartialEq)]
pub struct ListMover {
    pub id: u32,
    /// The middle of its box, in paper inches, as the drop measures it.
    pub middle: (f64, f64),
    /// The words of its `User.msvShapeCategories`.
    pub categories: Vec<String>,
    /// The axes of the move its locks hold: none for a copy-drag, whose copies no lock holds.
    pub lock: MoveLock,
}

impl ListMover {
    /// Where the move by `delta` (paper inches) takes the middle of the shape, as its move locks let it. `None` when they leave it where it is: it takes no part in the move, so no
    /// list takes it and no bar is shown for it.
    pub fn goes(&self, delta: (f64, f64)) -> Option<(f64, f64)> {
        let (dx, dy) = self.lock.hold(delta).0;
        let stays = self.lock.any() && dx == 0.0 && dy == 0.0;
        (!stays).then_some((self.middle.0 + dx, self.middle.1 + dy))
    }
}

/// A shape a Lock Container holds: its middle must stay in the box of that container (a classifier's, in the band below it too), or the move is refused whole.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pen {
    middle: (f64, f64),
    inside: Rect,
    /// How deep the band below `inside` holds the shape too, in paper inches: 0 for none.
    band: f64,
    lock: MoveLock,
}

/// What a drag of shapes on a page asks of the classifier lists, read once for the drag: the shapes that may join one (as the move applies it), and the moves the engine
/// refuses whole.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ListDrag {
    pub movers: Vec<ListMover>,
    pens: Vec<Pen>,
    guarded: bool,
}

impl ListDrag {
    /// Whether the move by `delta` (paper inches) is one the engine refuses whole, so that no shape joins: a shape named has a pin a `GUARD` holds, or a member of a locked container or
    /// list would leave it.
    pub fn refused_at(&self, delta: (f64, f64)) -> bool {
        self.guarded
            || self.pens.iter().any(|pen| {
                let (dx, dy) = pen.lock.hold(delta).0;
                let to = (pen.middle.0 + dx, pen.middle.1 + dy);
                !pen.inside.contains(to) && band_below(&pen.inside, pen.band, to).is_none()
            })
    }
}

/// Whether a `GUARD` holds a cell the move of the shape would write, on an axis its locks do not hold: the move is refused (`move_shapes`).
fn move_guarded(reader: &Reader<'_>, sheet: &SheetRef, lock: MoveLock) -> bool {
    let (x, y): (&[&str], &[&str]) = if reader.is_one_d(sheet) { (&["BeginX", "EndX"], &["BeginY", "EndY"]) } else { (&["PinX"], &["PinY"]) };
    let guarded =
        |name: &str| reader.resolver().resolve(sheet, &CellAddr::direct(name)).is_some_and(|f| f.formula.cell.is_some_and(Cell::is_guarded));
    (!lock.x && x.iter().any(|n| guarded(n))) || (!lock.y && y.iter().any(|n| guarded(n)))
}

/// What the drag of the shapes `ids` of `page` asks of its classifier lists (the first [`MAX_DRAGGED`] are looked at); with `copy` (a Ctrl-drag) the originals stay, and no lock and no
/// list they are in counts. A shape moves with its classifier stays an item of it, an item of a locked list stays too, and a shape of (a list, a callout, a line, a pin a formula
/// holds) or whose ties cannot be read joins none; so does a shape both of its move locks hold. A page with no classifier list gives nothing.
pub fn list_drag(doc: &Document, page: u32, ids: &[u32], copy: bool) -> Result<ListDrag, Problem> {
    let mut out = ListDrag::default();
    if !page_index::ask(|index| index.may_hold_containers(doc, page)) {
        return Ok(out);
    }
    let p = Page::read(doc, page)?;
    let classifiers = Classifiers::read(&p)?;
    if classifiers.is_empty() {
        return Ok(out);
    }
    let k = if p.k.is_finite() && p.k > 0.0 { p.k } else { 1.0 };
    let paper = |r: Rect| Rect { x0: r.x0 / k, y0: r.y0 / k, x1: r.x1 / k, y1: r.y1 / k };
    let moved: HashSet<u32> = ids.iter().copied().collect();
    let mut seen: HashSet<u32> = HashSet::new();
    for id in ids.iter().take(MAX_DRAGGED) {
        if !seen.insert(*id) {
            continue;
        }
        let (Some(sheet), Some(b)) = (p.sheet(*id), p.bounds(*id)?) else { continue };
        let centre = b.centre();
        let middle = (centre.0 / k, centre.1 / k);
        let lock = if copy { MoveLock::NONE } else { MoveLock::of(&p.reader, &sheet) };
        let mut stays = false;
        if !copy {
            match classifiers.holder_of(*id) {
                Some(holder) if moved.contains(&holder) => stays = true,
                Some(holder) => {
                    let (locked, layer) = Classifiers::frozen(&p, holder)?;
                    if locked && let Some(r) = p.bounds(holder)? {
                        let turned = p.sheet(holder).is_some_and(|s| p.reader.pose(&s).is_turned_or_flipped());
                        let band = if !turned && way_of(&p, holder) == Way::Down { BAND_IN } else { 0.0 };
                        out.pens.push(Pen { middle, inside: paper(r), band, lock });
                    }
                    stays = locked || layer;
                }
                None => {}
            }
            for container in p.containers_of(*id)? {
                if moved.contains(&container) {
                    continue;
                }
                if super::lock_holds(&p, container, *id)?
                    && let Some(r) = p.candidate(container)?.rect
                {
                    out.pens.push(Pen { middle, inside: paper(r), band: 0.0, lock });
                }
            }
            out.guarded |= move_guarded(&p.reader, &sheet, lock);
        }
        if stays || (lock.x && lock.y) || never_joins(&p, *id)?.is_some() || !p.usable(*id)? {
            continue;
        }
        let categories = p.categories(*id, "msvShapeCategories")?;
        out.movers.push(ListMover { id: *id, middle, categories, lock });
    }
    Ok(out)
}

/// The classifier `list` of a page that is read, refused in words for a shape that is none, for one under Lock Container and for one on a locked layer.
fn editable(page: &Page<'_>, list: u32) -> Result<(), Problem> {
    if !page.has(list) {
        return Err(not_here(list));
    }
    if !is_classifier(page, list)? {
        return Err(Problem::bad(format!(
            "shape {list} is no classifier list: its User.msvSDListRequiredCategories names no Member, Separator or Interaction operand, or it is no list"
        )));
    }
    if Settings::read(page, list)?.locked {
        return Err(Problem::failed(format!("list {list} is locked (Lock Container), so it takes and loses no item: unlock it first")));
    }
    if let Some(layer) = page.locked_layer(list)? {
        return Err(Problem::bad(format!(
            "list {list} is on layer {} (\"{}\"), which is locked: it takes and loses no item; unlock the layer first",
            layer.ix,
            crate::text::shown(&layer.name, 64)
        )));
    }
    Ok(())
}

/// Refuses in words a shape that the classifier `list` never takes, and one that is an item of a locked classifier.
fn admitted(page: &Page<'_>, classifiers: &Classifiers, list: u32, id: u32) -> Result<(), Problem> {
    if !page.has(id) {
        return Err(not_here(id));
    }
    if id == list {
        return Err(Problem::bad(format!("shape {id} is the list itself")));
    }
    if let Some(why) = never_joins(page, id)? {
        return Err(Problem::failed(format!("shape {id} joins no classifier list: {why}")));
    }
    if !page.admits(list, id)? {
        return Err(not_admitted(page, list, id)?);
    }
    if let Some(old) = classifiers.holder_of(id).filter(|old| *old != list) {
        let (locked, layer) = Classifiers::frozen(page, old)?;
        if locked {
            return Err(locked_words(id, old, "moved to another list"));
        }
        if layer {
            return Err(Problem::bad(format!("shape {id} is an item of list {old}, which is on a locked layer: unlock the layer first")));
        }
    }
    Ok(())
}

/// Puts top-level shapes into a classifier list at the 1-based place `at` (none or past the end: the end; below 1: 1), passes over a shape already in it, and lays the list out.
/// → the shapes put in.
pub(crate) fn insert_items(doc: &mut Document, page: u32, list: u32, ids: &[u32], at: Option<usize>) -> Result<Vec<u32>, Problem> {
    let (graph, fresh, lists, affected) = {
        let p = Page::read(doc, page)?;
        editable(&p, list)?;
        let classifiers = Classifiers::read(&p)?;
        // The items the layout takes, in their order: a one-sided name is no place to count.
        let mut order: Vec<u32> = list_items(doc, page, list)?;
        let mut seen: HashSet<u32> = order.iter().copied().collect();
        let mut fresh: Vec<u32> = Vec::new();
        for id in ids {
            if seen.contains(id) {
                continue;
            }
            admitted(&p, &classifiers, list, *id)?;
            seen.insert(*id);
            fresh.push(*id);
        }
        let place = at.map_or(order.len(), |a| index_of_place(a, order.len()));
        order.splice(place..place, fresh.iter().copied());
        if order.len() > MAX_LIST_MEMBERS {
            return Err(too_many(list, order.len()));
        }
        let mut graph = Graph::new();
        let mut lists = Unique::new();
        lists.push(list);
        for id in &fresh {
            if let Some(old) = classifiers.holder_of(*id) {
                lists.push(old);
            }
            graph.list_put(&p, list, *id, None)?;
        }
        graph.list_order(&p, list, &order)?;
        let affected = follow_containers(&p, &classifiers, &mut graph, &[(list, fresh.clone())])?;
        (graph, fresh, lists.into_vec(), affected)
    };
    if fresh.is_empty() {
        return Ok(fresh);
    }
    graph.write(doc, page)?;
    for l in lists {
        lay_out_classifier(doc, page, l)?;
    }
    super::fit_after(doc, page, &affected)?;
    Ok(fresh)
}

/// Moves the items `ids` of the list `list` to the 1-based place `at` (out of range: the nearest valid place), keeping the order they had, and lays the list out. A list of lanes or
/// phases is laid out as one of its commands would; any other list has its order changed and nothing moved. → the new order.
pub(crate) fn reorder_items(doc: &mut Document, page: u32, list: u32, ids: &[u32], at: usize) -> Result<Vec<u32>, Problem> {
    let (graph, kind, order, changed) = {
        let p = Page::read(doc, page)?;
        if !p.has(list) {
            return Err(not_here(list));
        }
        let Some(kind) = kind_in(&p, list)? else { return Err(Problem::bad(format!("shape {list} is no list"))) };
        if kind == ListKind::Classifier {
            editable(&p, list)?;
        } else if Settings::read(&p, list)?.locked {
            return Err(Problem::failed(format!("list {list} is locked (Lock Container): unlock it first")));
        }
        // The items the layout takes: a one-sided name is no item, as for an `ID` that is not one.
        let now: Vec<u32> = list_items(doc, page, list)?;
        let wanted: HashSet<u32> = ids.iter().copied().collect();
        if let Some(id) = ids.iter().find(|id| !now.contains(id)) {
            return Err(Problem::bad(format!("shape {id} is no item of list {list}")));
        }
        if now.len() > MAX_LIST_MEMBERS {
            return Err(too_many(list, now.len()));
        }
        let (block, others): (Vec<u32>, Vec<u32>) = now.iter().partition(|id| wanted.contains(id));
        let place = index_of_place(at, others.len());
        let mut order = others;
        order.splice(place..place, block.iter().copied());
        let changed = order != now;
        let mut graph = Graph::new();
        if changed {
            graph.list_order(&p, list, &order)?;
        }
        (graph, kind, order, changed)
    };
    match kind {
        ListKind::Classifier => {
            graph.write(doc, page)?;
            lay_out_classifier(doc, page, list)?;
        }
        ListKind::Lanes | ListKind::Phases if changed => {
            super::swimlane::set_order(doc, page, list, &order)?;
            lists::after_delete(doc, page, &[list])?;
        }
        _ => {
            graph.write(doc, page)?;
        }
    }
    Ok(order)
}

/// `ids`, each once, with the items of the classifiers among them after each: what a container put round shapes holds.
pub(super) fn with_items(doc: &Document, page: u32, ids: &[u32]) -> Result<Vec<u32>, Problem> {
    let mut out = Unique::new();
    let lens = Lens::new(doc, page);
    for id in ids {
        out.push(*id);
        if lens.is_classifier(*id)? {
            for item in lens.items(*id)? {
                out.push(item);
            }
        }
    }
    Ok(out.into_vec())
}

/// Gives the items of the classifiers among `ids` the containers their classifier is in, after a command that put a classifier in a container.
pub(super) fn sync_items(doc: &mut Document, page: u32, ids: &[u32]) -> Result<(), Problem> {
    for id in ids {
        let items = {
            let lens = Lens::new(doc, page);
            if !lens.is_classifier(*id)? {
                continue;
            }
            lens.items(*id)?
        };
        after_fill(doc, page, *id, &items)?;
    }
    Ok(())
}

/// The items of the classifiers among `lists` given, and the containers those lists are in, for the steps that run after a change that took items out.
pub(super) fn lists_of_items(page: &Page<'_>, classifiers: &Classifiers, ids: &[u32]) -> Vec<u32> {
    let mut out = Unique::new();
    for id in ids {
        if page.has(*id)
            && let Some(list) = classifiers.holder_of(*id)
        {
            out.push(list);
        }
    }
    out.into_vec()
}

/// Gives the members that were just put in a classifier by [`super::fill_list`] the containers the classifier is in.
pub(super) fn after_fill(doc: &mut Document, page: u32, list: u32, members: &[u32]) -> Result<(), Problem> {
    // The lists other masters fill (wireframe bars, task lists) are no classifiers, and cost no read of the page.
    if !Lens::new(doc, page).is_classifier(list)? {
        return Ok(());
    }
    let (graph, affected) = {
        let p = Page::read(doc, page)?;
        let classifiers = Classifiers::read(&p)?;
        let mut graph = Graph::new();
        let affected = follow_containers(&p, &classifiers, &mut graph, &[(list, members.to_vec())])?;
        (graph, affected)
    };
    graph.write(doc, page)?;
    super::fit_after(doc, page, &affected)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use std::sync::Arc;

    use diacraft_doc::{Cell, CellName, Sheet, Value};
    use diacraft_testkit::fixtures::blank_document;

    use super::*;

    /// A page with one shape whose `Relationships` names `lists` lists under code 5, and its `Height`.
    fn item_that_names(lists: u32, height: f64) -> Document {
        let mut doc = blank_document();
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        let mut shape = Shape::new(1);
        shape.kind = ShapeType::Shape;
        let named: String = (0..lists).map(|n| format!(",Sheet.{}!SheetRef()", 100 + n)).collect();
        let mut sheet = Sheet::default();
        sheet.cells.insert(CellName::new("Relationships"), Cell::with_formula(&format!("SUM(DEPENDSON(5{named}))"), Some(Value::from_text("0"))));
        sheet.cells.insert(CellName::new("Height"), Cell::constant(Value::from_text(&height.to_string())).with_unit("IN"));
        shape.sheet = Arc::new(sheet);
        page.shapes.push(Arc::new(shape));
        doc
    }

    #[test]
    fn a_middle_takes_the_place_before_the_first_that_lies_after_it_along_the_way() {
        let middles = [Some((0.0, 3.0)), None, Some((0.0, 2.0)), Some((0.0, 1.0))];
        // Top to bottom (the page's y is up): after the first, before the third.
        assert_eq!(first_after(Way::Down, &middles, (0.0, 2.5)), 2);
        assert_eq!(first_after(Way::Down, &middles, (0.0, 4.0)), 0);
        assert_eq!(first_after(Way::Down, &middles, (0.0, 0.0)), 4);
        assert_eq!(first_after(Way::Up, &middles, (0.0, 0.0)), 0);
        let across = [Some((1.0, 0.0)), Some((2.0, 0.0))];
        assert_eq!(first_after(Way::Right, &across, (1.5, 0.0)), 1);
        assert_eq!(first_after(Way::Left, &across, (1.5, 0.0)), 0);
        assert_eq!(first_after(Way::Down, &[], (0.0, 0.0)), 0);
    }

    #[test]
    fn a_place_counted_from_one_is_the_nearest_valid_index() {
        assert_eq!([0, 1, 2, 3, 4, usize::MAX].map(|at| index_of_place(at, 2)), [0, 0, 1, 2, 2, 2]);
        assert_eq!(index_of_place(5, 0), 0);
    }

    /// The security review: one item that names thousands of lists made the step after an edit collect every one of them, past the cap of an edit's lists.
    #[test]
    fn a_shape_that_names_thousands_of_lists_gives_the_step_after_an_edit_no_more_than_its_cap() {
        let before = item_that_names(2_000, 1.0);
        let after = item_that_names(2_000, 2.0);
        let found = changed_lists(&before, &after, 1).unwrap();
        assert_eq!(found.len(), MAX_FOLLOWED);
    }
}
