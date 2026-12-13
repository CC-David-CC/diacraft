//! Compare Drawings: the changes between **this** drawing and **another** one, as a list of items a person or a program reads.
//!
//! **It changes nothing.** The walk reads both drawings and answers: no undo step, no unsaved mark, and no file but the results file a caller asks for ([`crate::cmd`], `drawing.compare`).
//!
//! * Pages are paired by `ID`, then by name (without regard to case), then by place among those left; shapes by `ID`, then by `UniqueID`; masters by `UniqueID`, then
//!   by name; styles and layers by name. What is left over is added or removed, and **nothing is paired by guess**. A pair of shapes the `ID` joins whose two `UniqueID`s differ is no pair: it is
//!   two shapes that were given one number.
//! * Each change is one [`Kind`] with a stable id. Values are compared **by value**, by the rules of the check after a save (a number in another unit, a colour in
//!   another spelling and a value a style gives where the shape held it are no change); a formula that gives the same value is no change unless the call asks for formulas. A cell that holds the
//!   same formula on both sides and works out to another value because something it names changed is **derived**, and is not listed (its cause is). The frame cells of a shape (`PinX`, `Width`,
//!   `Angle`, a connector's ends) are always judged by value: a connector the routing moved is a `moved` change. A member of a group is compared in the group's own coordinates, so a
//!   group moved as a whole is one change.
//! * The walk is charged in steps against [`crate::check::compare::budget`]; past it the comparison stops and says so (`cut`). At most [`MOST_ITEMS`] items are listed
//!   and `counts` stays exact for what was walked.
//!
//! Which drawing is older decides the words: `was` is always the older drawing's value and `now` the newer one's, and a shape only in the newer drawing is added.

mod kind;
mod org;
mod sheets;
mod show;
mod walk;

use std::cell::{OnceCell, RefCell};
use std::collections::{BTreeMap, HashSet};

use diacraft_doc::{Document, Resolver};
use serde_json::{Value, json};

pub use kind::{ALL, GROUPS, Group, Kind, group_of};

use crate::check::cells::{ColourTable, FaceTable};
use crate::check::meter::{Meter, Stop};

/// The most items an answer lists.
pub const MOST_ITEMS: usize = 10_000;

/// What a comparison is asked (`drawing.compare`'s params).
#[derive(Clone, Debug)]
pub struct Request {
    /// Whether the drawing on view is the newer of the two (the default).
    pub this_is_newer: bool,
    /// The pages of this drawing to compare, by `ID`; `None` is all of them.
    pub pages: Option<Vec<u32>>,
    /// The kinds to keep; `None` is all of them.
    pub kinds: Option<Vec<Kind>>,
    /// Whether a formula that gives the same value is a change (`formula`).
    pub formulas: bool,
    /// The most items to list, 1 to [`MOST_ITEMS`].
    pub limit: usize,
    /// Whether only the positions of an organization chart are compared.
    pub org: bool,
}

impl Default for Request {
    fn default() -> Request {
        Request { this_is_newer: true, pages: None, kinds: None, formulas: false, limit: MOST_ITEMS, org: false }
    }
}

/// A page, in the drawing it is told in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageRef {
    pub id: u32,
    pub name: String,
}

/// A shape, in the drawing it is told in: its `ID`, name and the first characters of its text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShapeFacts {
    pub id: u32,
    pub name: String,
    pub text: String,
}

/// Where the subject of an item is in the **other** drawing, when it stands only there (a removed shape of the newer view, an added one of the older).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OtherAt {
    pub page: u32,
    pub shape: Option<u32>,
}

/// How the outline of an item is drawn over the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkStyle {
    /// A shape in both drawings that differs.
    Changed,
    /// A shape only this drawing holds.
    OnlyHere,
    /// Where a shape stood that only the other drawing holds.
    OnlyThere,
}

impl MarkStyle {
    /// The word of the answer.
    pub fn id(self) -> &'static str {
        match self {
            MarkStyle::Changed => "changed",
            MarkStyle::OnlyHere => "only_here",
            MarkStyle::OnlyThere => "only_there",
        }
    }
}

/// The outline a window draws for an item: the page of **this** drawing it is on, the box of the shape in paper inches (left, bottom, right, top) and how it is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
    pub page: u32,
    pub bbox: [f64; 4],
    pub style: MarkStyle,
}

/// One change.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub kind: Kind,
    /// The sentence a person reads: `Rectangle 3 · Cost: was 5, now 7`.
    pub words: String,
    /// The page: in this drawing, or in the other where the subject stands only there. `None` for a change of the drawing itself (a master, a style, a property).
    pub page: Option<PageRef>,
    pub shape: Option<ShapeFacts>,
    pub other: Option<OtherAt>,
    /// The cell, row or section, named as the ShapeSheet names it.
    pub item: Option<String>,
    /// The older drawing's value as plain text.
    pub was: Option<String>,
    /// The newer drawing's value as plain text.
    pub now: Option<String>,
    /// The outline of the shape on a page of this drawing, for a window to draw.
    pub mark: Option<Mark>,
}

impl Item {
    /// The item as the answer's JSON holds it.
    pub fn to_json(&self) -> Value {
        let mut out = json!({ "kind": self.kind.id(), "words": self.words });
        if let Some(page) = &self.page {
            out["page"] = json!({ "id": page.id, "name": page.name });
        }
        if let Some(shape) = &self.shape {
            out["shape"] = json!({ "id": shape.id, "name": shape.name, "text": shape.text });
        }
        if let Some(other) = &self.other {
            out["other"] = match other.shape {
                Some(shape) => json!({ "page": other.page, "shape": shape }),
                None => json!({ "page": other.page }),
            };
        }
        if let Some(item) = &self.item {
            out["item"] = json!(item);
        }
        if let Some(was) = &self.was {
            out["was"] = json!(was);
        }
        if let Some(now) = &self.now {
            out["now"] = json!(now);
        }
        if let Some(mark) = &self.mark {
            out["mark"] = json!({ "page": mark.page, "box": mark.bbox, "style": mark.style.id() });
        }
        out
    }
}

/// What one drawing of the two holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Counts {
    pub name: String,
    pub pages: usize,
    pub shapes: usize,
}

/// The answer of a comparison.
#[derive(Clone, Debug, PartialEq)]
pub struct Answer {
    pub this: Counts,
    pub other: Counts,
    pub this_is_newer: bool,
    /// Nothing differs.
    pub same: bool,
    /// Every change walked, listed or not.
    pub total: usize,
    /// The changes of each kind that was found, in the order of the table.
    pub counts: Vec<(Kind, usize)>,
    pub items: Vec<Item>,
    /// The list or the walk was cut at a limit.
    pub cut: bool,
    pub notes: Vec<String>,
}

impl Answer {
    /// The answer of `drawing.compare`: `{this, other, this_is, same, total, counts, items, cut, notes}`.
    pub fn to_json(&self) -> Value {
        let side = |c: &Counts| json!({ "name": c.name, "pages": c.pages, "shapes": c.shapes });
        let mut counts = serde_json::Map::new();
        for (kind, n) in &self.counts {
            counts.insert(kind.id().to_owned(), json!(n));
        }
        json!({
            "this": side(&self.this),
            "other": side(&self.other),
            "this_is": if self.this_is_newer { "newer" } else { "older" },
            "same": self.same,
            "total": self.total,
            "counts": Value::Object(counts),
            "items": self.items.iter().map(Item::to_json).collect::<Vec<_>>(),
            "cut": self.cut,
            "notes": self.notes,
        })
    }
}

/// The comments of a drawing by the page and the shape they are on (`None`: on the page itself).
pub(crate) type CommentIndex<'d> = std::collections::HashMap<(u32, Option<u32>), Vec<&'d std::sync::Arc<diacraft_doc::Comment>>>;

/// One drawing of the pair, with the lookups a walk of it keeps.
pub(crate) struct Side<'d> {
    pub(crate) doc: &'d Document,
    pub(crate) resolver: Resolver<'d>,
    pub(crate) faces: OnceCell<FaceTable<'d>>,
    pub(crate) colours: OnceCell<ColourTable<'d>>,
    /// The comments of the drawing by (page, shape), made when the first shape asks.
    pub(crate) comments: OnceCell<CommentIndex<'d>>,
    /// The reader that tells where a shape is on its page, made when the first item that has a mark asks.
    pub(crate) reader: OnceCell<crate::draw::Reader<'d>>,
}

impl<'d> Side<'d> {
    fn new(doc: &'d Document) -> Side<'d> {
        Side {
            doc,
            resolver: Resolver::new(doc),
            faces: OnceCell::new(),
            colours: OnceCell::new(),
            comments: OnceCell::new(),
            reader: OnceCell::new(),
        }
    }
}

/// What a walk has found so far.
#[derive(Default)]
pub(crate) struct Out {
    pub(crate) items: Vec<Item>,
    pub(crate) counts: BTreeMap<Kind, usize>,
    pub(crate) total: usize,
    pub(crate) cut: bool,
}

/// The walk of two drawings: the older and the newer. Every method takes `&self`; what it finds goes through `emit`.
pub(crate) struct Walk<'d> {
    pub(crate) req: &'d Request,
    /// While a master is compared and only whether it differs is wanted: the changes found so far, which are not told.
    pub(crate) dry: std::cell::Cell<Option<usize>>,
    pub(crate) old: Side<'d>,
    pub(crate) new: Side<'d>,
    pub(crate) meter: Meter,
    pub(crate) out: RefCell<Out>,
    pub(crate) notes: RefCell<Vec<String>>,
    keep: Option<HashSet<Kind>>,
}

impl<'d> Walk<'d> {
    /// A walk of `old` and `new`, charged `max` steps.
    pub(crate) fn new(old: &'d Document, new: &'d Document, req: &'d Request, max: u64) -> Walk<'d> {
        Walk {
            req,
            dry: std::cell::Cell::new(None),
            old: Side::new(old),
            new: Side::new(new),
            meter: Meter::new(max),
            out: RefCell::new(Out::default()),
            notes: RefCell::new(Vec::new()),
            keep: req.kinds.as_ref().map(|kinds| kinds.iter().copied().collect()),
        }
    }

    /// Charges `n` steps; the walk ends with [`Stop`] when the budget is gone.
    pub(crate) fn step(&self, n: usize) -> Result<(), Stop> {
        self.meter.charge(n);
        self.meter.check()
    }

    /// Whether a kind is asked for.
    pub(crate) fn wants(&self, kind: Kind) -> bool {
        if kind == Kind::Formula && !self.req.formulas {
            return false;
        }
        self.keep.as_ref().is_none_or(|keep| keep.contains(&kind))
    }

    /// Takes one change: counted always, listed while the list has room. `make` builds the item only when it is listed.
    pub(crate) fn emit(&self, kind: Kind, make: impl FnOnce() -> Item) {
        if let Some(found) = self.dry.get() {
            self.dry.set(Some(found.saturating_add(1)));
            return;
        }
        if !self.wants(kind) {
            return;
        }
        let mut out = self.out.borrow_mut();
        let count = out.counts.entry(kind).or_insert(0);
        *count = count.saturating_add(1);
        out.total = out.total.saturating_add(1);
        if out.items.len() < self.req.limit.clamp(1, MOST_ITEMS) {
            out.items.push(make());
        } else {
            out.cut = true;
        }
    }

    /// Tells a sentence the answer's `notes` carry (once).
    pub(crate) fn note(&self, words: &str) {
        let mut notes = self.notes.borrow_mut();
        if !notes.iter().any(|n| n == words) {
            notes.push(words.to_owned());
        }
    }
}

/// The count of pages and shapes a drawing holds, shapes down every group (a shape marked deleted is none).
fn count_of(doc: &Document, name: &str) -> Counts {
    let mut shapes = 0usize;
    let mut lists: Vec<&diacraft_doc::ShapeList> = doc.pages.iter().map(|page| &page.shapes).collect();
    // A bounded pass: a list is looked at once and a group's members are pushed, so the work is the number of shapes the drawing holds.
    let mut guard = 0usize;
    while let Some(list) = lists.pop() {
        guard = guard.saturating_add(list.len().saturating_add(1));
        if guard > 50_000_000 {
            break;
        }
        for shape in list.iter() {
            if !shape.del {
                shapes = shapes.saturating_add(1);
            }
            if !shape.children.is_empty() {
                lists.push(&shape.children);
            }
        }
    }
    Counts { name: name.to_owned(), pages: doc.pages.len(), shapes }
}

/// Compares **this** drawing with **other** (`names` are what the two are called, for the answer's head).
///
/// The answer lists what changed between the older and the newer of the two, which `request.this_is_newer` says: items are in the page order and shape order of this drawing, then the
/// shapes only the other holds, then the drawing's masters, styles, layers, properties, macro project and pictures. Never panics, and is held to the check's budget.
pub fn compare(this: &Document, other: &Document, names: (&str, &str), request: &Request) -> Answer {
    compare_within(this, other, names, request, crate::check::compare::budget(this, other))
}

/// [`compare`] held to `max` steps.
pub(crate) fn compare_within(this: &Document, other: &Document, names: (&str, &str), request: &Request, max: u64) -> Answer {
    let (old, new) = if request.this_is_newer { (other, this) } else { (this, other) };
    let walk = Walk::new(old, new, request, max);
    let stopped = if request.org { walk.run_org().is_err() } else { walk.run().is_err() };
    if stopped {
        walk.note("The drawings were too large to compare all through: what is listed is what was found before the comparison stopped.");
    }
    let out = walk.out.take();
    let mut notes = walk.notes.take();
    let cut = out.cut || stopped;
    if out.cut {
        notes.push(format!("Only the first {} items are listed; the counts hold every change that was found.", request.limit.clamp(1, MOST_ITEMS)));
    }
    Answer {
        this: count_of(this, names.0),
        other: count_of(other, names.1),
        this_is_newer: request.this_is_newer,
        same: out.total == 0 && !stopped,
        total: out.total,
        counts: out.counts.into_iter().collect(),
        items: out.items,
        cut,
        notes,
    }
}

#[cfg(test)]
mod tests;
