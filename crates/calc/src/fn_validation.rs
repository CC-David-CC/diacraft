//! The validation functions: the twelve functions a rule's filter and test may use, and the **set**, the one
//! value they make and take ([`Value::Set`]).
//!
//! **Only in a validation evaluation.** A function here works only when [`EvalOptions::validation`](crate::EvalOptions::validation) is set, which the check of a diagram sets and nothing else
//! does. In any other evaluation (a cell's formula, the formula bar, the oracle) each is [`Value::Unsupported`], **as a function the evaluator does not have is**: the saved value stands and
//! nothing here runs.
//!
//! **What each answers** (the numbers are the reference's, the code is ours):
//!
//! * `ROLE()`: 0 for an element, 1 a connector (a shape with an end cell, as `IS1D` reads), 2 a container or a list (`User.msvStructureType`, or a `Relationships` cell with ties of code 1 or 2),
//!   4 a callout (`User.msvStructureType` or a tie of code 6); `#REF!` on a page, a master's sheet or the document.
//! * `ONLAYER(name)`: whether the shape is on the layer called `name` (`Name` or `NameUniv`, compared without regard to ASCII letter case: project rule, `unknown`); on a page, whether the
//!   page has the layer; `#REF!` on the document. A shape's layers are read from its `LayerMember` cell, as the layers' commands read them.
//! * `GLUEDSHAPES(direction)` and `CONNECTEDSHAPES(direction)`: sets from the page's `Connect` records, indexed once for a page and charged by their count. A connector glued to a shape at
//!   one end is the shape's incoming one-dimensional shape when it is the connector's **end** that is glued, outgoing when its **begin** is.
//! * `CONTAINERMEMBERS()`, `LISTMEMBERS()`, `CALLOUTS()`, `PARENTCONTAINERS()` and `ONBOUNDARYOF()`: the live targets of the shape's `Relationships` ties of codes 1 and 2 (nested ones
//!   followed, each once), 2, 3, 4 (followed upward, each once) and 7 to 10.
//! * `SHAPESONPAGE()`: the top-level shapes of the target's page (a qualifier names another), guides and deleted-member markers left out.
//! * `AGGCOUNT(set)`: the number of shapes in a set. `FILTERSET(set, expression)`: those for which the text `expression` works out TRUE (a number that is not 0 counts) in the shape's own sheet;
//!   an expression that cannot be worked out leaves the shape out. **Nested evaluations stop at [`MAX_NESTED_EVALUATIONS`]** and the step budget stops a run that is too long.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{CellAddr, MAX_SHAPE_DEPTH, MAX_SHAPES_PER_PAGE, Owner, RowKey, SectionKey, ShapeList, ShapeRef, ShapeType, SheetRef};

use crate::convert::slot;
use crate::eval::{Env, Evaluator, Site};
use crate::registry::{FnDef, eager};
use crate::rules::{BAD_ARGUMENT_ERROR, LOOP_ERROR, MAX_NESTED_EVALUATIONS};
use crate::value::{CellError, Value};

type Slots<'a> = &'a [Option<Value>];

/// The most layers of a page that `ONLAYER` reads on a page's sheet: the engine's own cap for a layer table.
const MAX_LAYER_ROWS: usize = 4_096;

/// The most numbers of a `LayerMember` list read.
const MAX_MEMBER_NUMBERS: usize = 1_024;

/// The most shapes a set holds. A project rule: a page holds at most [`MAX_SHAPES_PER_PAGE`] shapes, and a set is never bigger than one page of them.
const MAX_SET: usize = MAX_SHAPES_PER_PAGE;

fn bad() -> Value {
    Value::Error(BAD_ARGUMENT_ERROR)
}

fn reference() -> Value {
    Value::Error(CellError::Ref)
}

/// The value of a set.
fn set_value(items: Vec<SheetRef>) -> Value {
    Value::Set(Arc::new(items))
}

/// What a page's `Connect` records say, by the shape each names: built once for a page, charged by the count of the records and of the page's shapes.
#[derive(Default)]
pub(crate) struct GlueIndex {
    /// By the shape glued to (`ToSheet`): each connector (`FromSheet`) and whether its begin is the glued end.
    to: HashMap<u32, Vec<(u32, bool)>>,
    /// By the connector (`FromSheet`): each shape it is glued to and whether it is at its begin.
    from: HashMap<u32, Vec<(u32, bool)>>,
    /// The first shape of each `ID`, wherever it is on the page.
    ids: HashMap<u32, ShapeRef>,
}

impl Evaluator<'_, '_> {
    /// The index of a page's glue, made on first use. `None` when the budget ran out while it was made.
    fn glue_of(&mut self, page: u32) -> Option<Arc<GlueIndex>> {
        if let Some(known) = self.glue.get(&page) {
            return Some(Arc::clone(known));
        }
        let mut index = GlueIndex::default();
        let doc = self.doc;
        if let Some(p) = doc.page(page) {
            if !self.steps(p.connects.len()) {
                return None;
            }
            for c in p.connects.iter() {
                let name = c.from_cell.as_deref().unwrap_or("");
                let begin = name.starts_with("Begin");
                if !begin && !name.starts_with("End") {
                    continue;
                }
                index.to.entry(c.to_sheet).or_default().push((c.from_sheet, begin));
                index.from.entry(c.from_sheet).or_default().push((c.to_sheet, begin));
            }
            // The page's shapes by `ID`, found by a walk with a stack of its own, down to the depth a model holds.
            let owner = Owner::Page(page);
            let mut stack: Vec<(&ShapeList, usize, Vec<u32>)> = vec![(&p.shapes, 0, Vec::new())];
            let mut seen = 0_usize;
            while let Some((list, at, path)) = stack.pop() {
                let Some(shape) = list.get(at) else { continue };
                seen += 1;
                if seen > MAX_SHAPES_PER_PAGE || !self.steps(1) {
                    return None;
                }
                let mut mine = path.clone();
                mine.push(u32::try_from(at).unwrap_or(u32::MAX));
                stack.push((list, at + 1, path));
                if !shape.del {
                    index.ids.entry(shape.id).or_insert_with(|| ShapeRef { owner, path: mine.clone() });
                }
                if !shape.children.is_empty() && mine.len() < MAX_SHAPE_DEPTH {
                    stack.push((&shape.children, 0, mine));
                }
            }
        }
        let index = Arc::new(index);
        self.glue.insert(page, Arc::clone(&index));
        Some(index)
    }

    /// Whether the shape has an end cell: what `IS1D` reads (a connector or a line).
    fn has_ends(&mut self, sheet: &SheetRef) -> bool {
        ["BeginX", "BeginY", "EndX", "EndY"]
            .iter()
            .any(|cell| self.res.resolve(sheet, &CellAddr::direct(cell)).is_some_and(|r| r.formula.cell.is_some() || r.value.cell.is_some()))
    }

    /// The page a shape of a page is on.
    fn page_of(sheet: &SheetRef) -> Option<u32> {
        match sheet {
            SheetRef::Shape(ShapeRef { owner: Owner::Page(p), .. }) | SheetRef::Page(p) => Some(*p),
            _ => None,
        }
    }

    /// The `ID` of the shape a sheet is.
    fn shape_id(&self, sheet: &SheetRef) -> Option<u32> {
        match sheet {
            SheetRef::Shape(at) => self.res.shape(at).map(|s| s.id),
            _ => None,
        }
    }

    /// The text of a user cell of a sheet (`User.msvStructureType`).
    fn user_cell_text(&mut self, sheet: &SheetRef, row: &str) -> Option<Arc<str>> {
        let read = self.read_cell(sheet, &CellAddr::in_row("User", None, RowKey::name(row), "Value"));
        match &read.view {
            Value::Text(t) => Some(Arc::clone(t)),
            _ => None,
        }
    }

    /// Whether the shape holds a tie of the code in its `Relationships` cell.
    fn holds_tie(&mut self, sheet: &SheetRef, code: u32) -> bool {
        self.ties_of(sheet).is_some_and(|t| t.iter().any(|(c, _)| *c == code))
    }
}

/// The function answers as an unknown one does, outside a validation evaluation.
fn closed(ev: &Evaluator<'_, '_>, name: &'static str) -> Option<Value> {
    if ev.options().validation { None } else { Some(Value::unsupported(name)) }
}

/// The shape a call's sheet is, or the answer that says it is none.
fn on_shape(site: &Site<'_>) -> Result<SheetRef, Value> {
    match &site.target.sheet {
        s @ SheetRef::Shape(_) => Ok(s.clone()),
        _ => Err(reference()),
    }
}

fn role(ev: &mut Evaluator<'_, '_>, site: &Site<'_>, _: Slots<'_>) -> Value {
    if let Some(v) = closed(ev, "ROLE") {
        return v;
    }
    let me = match on_shape(site) {
        Ok(me) => me,
        Err(e) => return e,
    };
    let structure = ev.user_cell_text(&me, "msvStructureType");
    let structure = structure.as_deref();
    let code = if ev.has_ends(&me) {
        1.0
    } else if matches!(structure, Some("Container" | "List")) || ev.holds_tie(&me, 1) || ev.holds_tie(&me, 2) {
        2.0
    } else if matches!(structure, Some("Callout")) || ev.holds_tie(&me, 6) {
        4.0
    } else {
        0.0
    };
    Value::num(code)
}

/// The layer numbers a `LayerMember` text lists: digits parted by semicolons, at most [`MAX_MEMBER_NUMBERS`].
fn layer_numbers(text: &str) -> Vec<u32> {
    text.split(';').take(MAX_MEMBER_NUMBERS).filter_map(|t| t.trim().parse::<u32>().ok()).collect()
}

fn onlayer(ev: &mut Evaluator<'_, '_>, site: &Site<'_>, slots: Slots<'_>) -> Value {
    if let Some(v) = closed(ev, "ONLAYER") {
        return v;
    }
    let wanted = match ev.arg_text(slots, 0) {
        Ok(t) => t,
        Err(e) => return e,
    };
    let names_it = |ev: &mut Evaluator<'_, '_>, page: &SheetRef, ix: u32| -> bool {
        ["Name", "NameUniv"].iter().any(|cell| {
            let read = ev.read_cell(page, &CellAddr::in_row("Layer", None, RowKey::Ix(ix), cell));
            matches!(&read.view, Value::Text(t) if t.eq_ignore_ascii_case(&wanted))
        })
    };
    match site.target.sheet.clone() {
        SheetRef::Shape(at) => {
            let Some(page) = Evaluator::page_of(&SheetRef::Shape(at.clone())) else { return Value::Bool(false) };
            let me = SheetRef::Shape(at);
            let read = ev.read_cell(&me, &CellAddr::direct("LayerMember"));
            let numbers = match &read.view {
                Value::Text(list) => layer_numbers(list),
                // One layer number alone is a number to the cell.
                Value::Number(q) => layer_numbers(&q.stored.to_string()),
                _ => return Value::Bool(false),
            };
            if !ev.steps(numbers.len().saturating_add(1)) {
                return Value::Error(LOOP_ERROR);
            }
            let page = SheetRef::Page(page);
            Value::Bool(numbers.into_iter().any(|ix| names_it(ev, &page, ix)))
        }
        SheetRef::Page(id) => {
            let page = SheetRef::Page(id);
            let rows = match ev.res.effective_rows_within(&page, &SectionKey::new("Layer", None), MAX_LAYER_ROWS) {
                Some(Ok(rows)) => rows,
                Some(Err(_)) => return Value::Error(LOOP_ERROR),
                None => return Value::Bool(false),
            };
            let ixs: Vec<u32> = rows.iter().filter_map(|r| if let RowKey::Ix(ix) = &r.key { Some(*ix) } else { None }).collect();
            if !ev.steps(ixs.len().saturating_add(1)) {
                return Value::Error(LOOP_ERROR);
            }
            Value::Bool(ixs.into_iter().any(|ix| names_it(ev, &page, ix)))
        }
        _ => reference(),
    }
}

/// The direction argument of `GLUEDSHAPES` and `CONNECTEDSHAPES`: a whole number from 0 to `most` (at most 5), else the bad-argument error.
fn direction(ev: &mut Evaluator<'_, '_>, site: &Site<'_>, slots: Slots<'_>, most: u32) -> Result<u32, Value> {
    let n = ev.arg_double(site, slots, 0)?.stored;
    [0_u32, 1, 2, 3, 4, 5].into_iter().take_while(|d| *d <= most).find(|d| f64::from(*d) == n).ok_or_else(bad)
}

/// The shapes a connector or a shape is glued to or by, as `GLUEDSHAPES` says: see the module documentation.
fn glued(ev: &mut Evaluator<'_, '_>, me: &SheetRef, direction: u32) -> Result<Vec<SheetRef>, Value> {
    let Some(page) = Evaluator::page_of(me) else { return Err(reference()) };
    let Some(id) = ev.shape_id(me) else { return Err(reference()) };
    let Some(index) = ev.glue_of(page) else { return Err(Value::Error(LOOP_ERROR)) };
    // Directions 0 to 2 name the one-dimensional shapes glued to this shape (the connectors), 3 to 5 the two-dimensional shapes this shape is glued to (a connector's ends).
    let (links, want_1d) = if direction <= 2 { (index.to.get(&id), true) } else { (index.from.get(&id), false) };
    let mut out: Vec<SheetRef> = Vec::new();
    let mut seen: HashSet<u32> = HashSet::new();
    for (other, begin) in links.map_or(&[][..], Vec::as_slice) {
        // Incoming is the glued end of the connector (its end), outgoing its begin: direction 1 and 4 mean the begin or the end, in the order the module documentation says.
        let keep = match direction {
            0 | 3 => true,
            1 => !*begin,
            2 => *begin,
            4 => *begin,
            _ => !*begin,
        };
        if !keep || !seen.insert(*other) {
            continue;
        }
        let Some(at) = index.ids.get(other) else { continue };
        let target = SheetRef::Shape(at.clone());
        if ev.has_ends(&target) != want_1d {
            continue;
        }
        if out.len() >= MAX_SET || !ev.steps(1) {
            return Err(Value::Error(LOOP_ERROR));
        }
        out.push(target);
    }
    Ok(out)
}

fn gluedshapes(ev: &mut Evaluator<'_, '_>, site: &Site<'_>, slots: Slots<'_>) -> Value {
    if let Some(v) = closed(ev, "GLUEDSHAPES") {
        return v;
    }
    let me = match on_shape(site) {
        Ok(me) => me,
        Err(e) => return e,
    };
    let d = match direction(ev, site, slots, 5) {
        Ok(d) => d,
        Err(e) => return e,
    };
    match glued(ev, &me, d) {
        Ok(items) => set_value(items),
        Err(e) => e,
    }
}

fn connectedshapes(ev: &mut Evaluator<'_, '_>, site: &Site<'_>, slots: Slots<'_>) -> Value {
    if let Some(v) = closed(ev, "CONNECTEDSHAPES") {
        return v;
    }
    let me = match on_shape(site) {
        Ok(me) => me,
        Err(e) => return e,
    };
    let d = match direction(ev, site, slots, 2) {
        Ok(d) => d,
        Err(e) => return e,
    };
    let mut out: Vec<SheetRef> = Vec::new();
    let mut seen: HashSet<SheetRef> = HashSet::new();
    seen.insert(me.clone());
    if ev.has_ends(&me) {
        // A connector connects the shapes at its ends: the begin's is the incoming one, the end's the outgoing one.
        let wanted: &[u32] = match d {
            0 => &[4, 5],
            1 => &[4],
            _ => &[5],
        };
        for w in wanted {
            match glued(ev, &me, *w) {
                Ok(items) => out.extend(items.into_iter().filter(|s| seen.insert(s.clone()))),
                Err(e) => return e,
            }
        }
        return set_value(out);
    }
    // A shape is connected to the shape at the other end of each connector glued to it: a connector that ends here comes from the shape at its begin.
    let directions: &[u32] = match d {
        0 => &[1, 2],
        1 => &[1],
        _ => &[2],
    };
    for w in directions {
        let connectors = match glued(ev, &me, *w) {
            Ok(items) => items,
            Err(e) => return e,
        };
        for connector in connectors {
            // Incoming connectors (their end here) lead to the shape at their begin; outgoing ones (their begin here) to the shape at their end.
            let far = if *w == 1 { 4 } else { 5 };
            match glued(ev, &connector, far) {
                Ok(items) => {
                    for item in items {
                        if seen.insert(item.clone()) {
                            if out.len() >= MAX_SET {
                                return Value::Error(LOOP_ERROR);
                            }
                            out.push(item);
                        }
                    }
                }
                Err(e) => return e,
            }
        }
    }
    set_value(out)
}

/// Every target of the ties of the codes, each once, in the order the formula gives them.
fn tied(ev: &mut Evaluator<'_, '_>, me: &SheetRef, codes: &[u32]) -> Vec<SheetRef> {
    let mut seen: HashSet<SheetRef> = HashSet::new();
    let mut out = Vec::new();
    for code in codes {
        for t in ev.live_targets(me, *code) {
            if seen.insert(t.clone()) {
                out.push(t);
            }
        }
    }
    out
}

fn containermembers(ev: &mut Evaluator<'_, '_>, site: &Site<'_>, _: Slots<'_>) -> Value {
    if let Some(v) = closed(ev, "CONTAINERMEMBERS") {
        return v;
    }
    let me = match on_shape(site) {
        Ok(me) => me,
        Err(e) => return e,
    };
    // The members, and the members of the members, each once; the shape itself is no member of itself.
    let mut seen: HashSet<SheetRef> = HashSet::new();
    seen.insert(me.clone());
    let mut out: Vec<SheetRef> = Vec::new();
    let mut queue: Vec<SheetRef> = tied(ev, &me, &[1, 2]);
    queue.reverse();
    while let Some(next) = queue.pop() {
        if !ev.steps(1) {
            return Value::Error(LOOP_ERROR);
        }
        if !seen.insert(next.clone()) {
            continue;
        }
        if out.len() >= MAX_SET {
            return Value::Error(LOOP_ERROR);
        }
        let mut deeper = tied(ev, &next, &[1, 2]);
        deeper.reverse();
        queue.extend(deeper);
        out.push(next);
    }
    set_value(out)
}

fn listmembers(ev: &mut Evaluator<'_, '_>, site: &Site<'_>, _: Slots<'_>) -> Value {
    if let Some(v) = closed(ev, "LISTMEMBERS") {
        return v;
    }
    match on_shape(site) {
        Ok(me) => set_value(tied(ev, &me, &[2])),
        Err(e) => e,
    }
}

fn callouts(ev: &mut Evaluator<'_, '_>, site: &Site<'_>, _: Slots<'_>) -> Value {
    if let Some(v) = closed(ev, "CALLOUTS") {
        return v;
    }
    match on_shape(site) {
        Ok(me) => set_value(tied(ev, &me, &[3])),
        Err(e) => e,
    }
}

fn onboundaryof(ev: &mut Evaluator<'_, '_>, site: &Site<'_>, _: Slots<'_>) -> Value {
    if let Some(v) = closed(ev, "ONBOUNDARYOF") {
        return v;
    }
    match on_shape(site) {
        Ok(me) => set_value(tied(ev, &me, &[7, 8, 9, 10])),
        Err(e) => e,
    }
}

fn parentcontainers(ev: &mut Evaluator<'_, '_>, site: &Site<'_>, _: Slots<'_>) -> Value {
    if let Some(v) = closed(ev, "PARENTCONTAINERS") {
        return v;
    }
    let me = match on_shape(site) {
        Ok(me) => me,
        Err(e) => return e,
    };
    // The containers that hold the shape and those that hold them, each once (as `CONTAINERCOUNT` counts them).
    let mut seen: HashSet<SheetRef> = HashSet::new();
    seen.insert(me.clone());
    let mut out: Vec<SheetRef> = Vec::new();
    let mut queue: Vec<SheetRef> = tied(ev, &me, &[4]);
    queue.reverse();
    while let Some(next) = queue.pop() {
        if !ev.steps(1) {
            return Value::Error(LOOP_ERROR);
        }
        if !seen.insert(next.clone()) {
            continue;
        }
        if out.len() >= MAX_SET {
            return Value::Error(LOOP_ERROR);
        }
        let mut higher = tied(ev, &next, &[4]);
        higher.reverse();
        queue.extend(higher);
        out.push(next);
    }
    set_value(out)
}

fn shapesonpage(ev: &mut Evaluator<'_, '_>, site: &Site<'_>, _: Slots<'_>) -> Value {
    if let Some(v) = closed(ev, "SHAPESONPAGE") {
        return v;
    }
    let owner = match &site.target.sheet {
        SheetRef::Page(id) => Owner::Page(*id),
        SheetRef::Master(id) => Owner::Master(*id),
        SheetRef::Shape(at) => at.owner,
        _ => return reference(),
    };
    let doc = ev.doc;
    let Some(list) = doc.shapes_of(owner) else { return reference() };
    if !ev.steps(list.len()) {
        return Value::Error(LOOP_ERROR);
    }
    let mut out: Vec<SheetRef> = Vec::new();
    for (at, shape) in list.iter().enumerate() {
        if shape.del || shape.kind == ShapeType::Guide {
            continue;
        }
        if out.len() >= MAX_SET {
            return Value::Error(LOOP_ERROR);
        }
        out.push(SheetRef::Shape(ShapeRef::top(owner, u32::try_from(at).unwrap_or(u32::MAX))));
    }
    set_value(out)
}

/// The set an argument is, or the answer that says it is none.
fn set_arg(slots: Slots<'_>, i: usize) -> Result<Arc<Vec<SheetRef>>, Value> {
    match slot(slots, i)? {
        Value::Set(s) => Ok(Arc::clone(s)),
        _ => Err(bad()),
    }
}

fn aggcount(ev: &mut Evaluator<'_, '_>, _: &Site<'_>, slots: Slots<'_>) -> Value {
    if let Some(v) = closed(ev, "AGGCOUNT") {
        return v;
    }
    match set_arg(slots, 0) {
        Ok(s) => Value::num(s.len() as f64),
        Err(e) => e,
    }
}

/// Whether a value is TRUE for `FILTERSET`: a Boolean, or a number that is not 0.
fn truthy(v: &Value) -> bool {
    match v {
        Value::Bool(b) => *b,
        Value::Number(q) => q.stored != 0.0 && !q.stored.is_nan(),
        _ => false,
    }
}

fn filterset(ev: &mut Evaluator<'_, '_>, site: &Site<'_>, slots: Slots<'_>) -> Value {
    if let Some(v) = closed(ev, "FILTERSET") {
        return v;
    }
    let set = match set_arg(slots, 0) {
        Ok(s) => s,
        Err(e) => return e,
    };
    let text = match ev.arg_text(slots, 1) {
        Ok(t) => t,
        Err(e) => return e,
    };
    if site.env.nested + 1 > MAX_NESTED_EVALUATIONS {
        return Value::Error(LOOP_ERROR);
    }
    let mut out: Vec<SheetRef> = Vec::new();
    for member in set.iter() {
        if !ev.steps(1) {
            return Value::Error(LOOP_ERROR);
        }
        let mut env = Env::new(member.clone(), None);
        env.nested = site.env.nested + 1;
        let kept = match ev.eval_string_formula(&text, &env) {
            Some(v) => truthy(&v),
            None => false,
        };
        // A run the budget ended says nothing of the members after it: the whole call is the loop error.
        if ev.exhausted() {
            return Value::Error(LOOP_ERROR);
        }
        if kept {
            out.push(member.clone());
        }
    }
    set_value(out)
}

pub(crate) static DEFS: &[FnDef] = &[
    eager("AGGCOUNT", 1, 1, aggcount),
    eager("CALLOUTS", 0, 0, callouts),
    eager("CONNECTEDSHAPES", 1, 1, connectedshapes),
    eager("CONTAINERMEMBERS", 0, 0, containermembers),
    eager("FILTERSET", 2, 2, filterset),
    eager("GLUEDSHAPES", 1, 1, gluedshapes),
    eager("LISTMEMBERS", 0, 0, listmembers),
    eager("ONBOUNDARYOF", 0, 0, onboundaryof),
    eager("ONLAYER", 1, 1, onlayer),
    eager("PARENTCONTAINERS", 0, 0, parentcontainers),
    eager("ROLE", 0, 0, role),
    eager("SHAPESONPAGE", 0, 0, shapesonpage),
];
