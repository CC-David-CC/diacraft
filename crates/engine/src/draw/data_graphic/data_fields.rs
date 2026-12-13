//! The data fields of a page, which the Data Graphic Fields pane lists, and the two
//! changes the pane makes to the data graphics of shapes: showing or hiding a field ([`show`]) and moving the items of a field ([`place`]). The commands are
//! `cmd/data_graphic_fields.rs`.
//!
//! * The owner's ruling of 2026-12-10. The pane's nodes are the drawing's data sets (`link-data.md`), in the order of the External Data
//!   window's tabs, each with its columns that show, by display name and in display order, and then **Shape Data**: the Shape Data fields that the page's shapes hold and no listed column
//!   names, each by its label (the row's name where the label is empty), hidden fields left out, in the order they are first met on the page. A data set that a file keeps out of its
//!   window has no node. A name with a brace is not listed, because an item names its field in braces.
//! * Our rule. Showing a field gives each shape an item of it: of the type the drawing's last item of that field has, else a Data Bar when every shape holds the field
//!   as a number (where none holds it, when its data sets' columns are numbers or currency), else Text. Hiding a field takes every item of it from the shape, and the shape and its
//!   data stay.
//! * Our rule. A shape has one data graphic and shapes may share one. A change meant for some of them leaves the others as they are: the shapes meant get a data graphic
//!   of their own, one the drawing has with the same content, or else a new one named Data Graphic.<n> (`definition::next_name`). When every shape that has a data graphic is meant, it is changed in place. A shape
//!   whose last item goes has no data graphic, and the definition is left as it was.
//! * Our rule until the reference's rule has been read. A position goes on the item itself, with Use default position cleared, or ticked again when it is the
//!   default. A Color by Value item has no position.
//! * A change that names no shapes passes over those on a locked layer, and the ticks and the item of a page with none named are those of the
//!   others. A shape on a locked layer that a call names is refused by the command registry, as for every command that changes the drawing.
//! * Our rule. A guide and a picture can have no data graphic. Their fields are not listed, and a tick or a move passes over those a call names; a tick that names
//!   nothing else is refused in words.
//! * Our rule (as `host.rs` reads an item). A field is one name in any letter case: an item reads it, a tick and a move reach it, and a column names it.
//!
//! What a data graphic draws on a shape is `host.rs`'s: the changes here give shapes a definition ([`apply_definition`]), draw the shapes of a changed one again
//! ([`redraw`]) and take a data graphic off ([`remove`]).

use std::collections::{HashMap, HashSet};

use diacraft_doc::data_sets::{Column, ColumnType, DataSet};
use diacraft_doc::{Document, MAX_SHAPE_DEPTH, MAX_SHAPES_PER_PAGE, Owner, Resolver, Shape, ShapeRef, ShapeType, SheetRef};

use super::definition::{self, Definition, Horizontal, Item, ItemType, MAX_ITEMS, Position, Vertical};
use super::host::braced;
use super::look::{Look, distinct};
use super::{MARK_ROW, MAX_HOSTS, apply_definition, graphics_on, is_member, redraw, remove, user_cell};
use crate::draw::layers::Locks;
use crate::draw::shapedata::{self, Kind};
use crate::draw::worked::Worked;
use crate::draw::{Problem, require_page};
use crate::error::shown;

/// The most fields that are listed, over all the nodes.
pub const MAX_PAGE_FIELDS: usize = 512;

/// The title of the node of the Shape Data fields that no data set names (the owner's ruling (a)).
pub const SHAPE_DATA: &str = "Shape Data";

/// A field's name as it is compared: in any letter case, as a data graphic reads it.
fn key_of(label: &str) -> String {
    label.to_lowercase()
}

/// Whether two names are one field.
pub fn same_field(a: &str, b: &str) -> bool {
    key_of(a) == key_of(b)
}

/// Whether an item can write `label` in braces, so that it can be listed.
pub(crate) fn usable(label: &str) -> bool {
    !label.trim().is_empty() && !label.contains(['{', '}']) && label.chars().count() < definition::MAX_FIELD_CHARS - 1
}

/// Whether a column holds numbers or amounts of money, as a Data Bar draws them.
fn numbers(kind: ColumnType) -> bool {
    matches!(kind, ColumnType::Number | ColumnType::Currency)
}

/// The data sets that have a node, in the order of the External Data window's tabs: one that a file keeps out of its window has none.
fn listed_sets(doc: &Document) -> impl Iterator<Item = &DataSet> {
    doc.data_sets.tab_order().into_iter().filter_map(move |id| doc.data_sets.get(id)).map(|set| &**set).filter(|set| set.settings().shown_in_window())
}

/// The columns of a data set that its node lists, in display order: those that show (a hidden one is not listed) whose name an item can write.
fn listed_columns(set: &DataSet) -> impl Iterator<Item = &Column> {
    set.columns_in_window().into_iter().filter(|c| c.visible && usable(&c.display_name))
}

/// Whether the shapes a tick is about have an item of a field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tick {
    /// None of them has one.
    Off,
    /// Some have one and some do not.
    Mixed,
    /// Each of them has one.
    On,
}

impl Tick {
    /// What `with` shapes that have an item, of `of` shapes, come to.
    pub fn of(with: usize, of: usize) -> Tick {
        match with {
            0 => Tick::Off,
            n if n >= of => Tick::On,
            _ => Tick::Mixed,
        }
    }

    /// The word the commands say it by.
    pub fn word(self) -> &'static str {
        match self {
            Tick::Off => "none",
            Tick::Mixed => "some",
            Tick::On => "all",
        }
    }
}

/// An item of a field on a shape: the one Configure edits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemAt {
    pub shape: u32,
    /// The name of the shape's data graphic.
    pub graphic: String,
    /// The item's number in it, counted from 1.
    pub index: usize,
}

/// One data field of a page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageField {
    pub label: String,
    /// Whether every shape that holds it holds it as a number or an amount of money, or, where none holds it, whether its columns do.
    pub number: bool,
    /// How many shapes of the page hold it.
    pub shapes: usize,
    /// Whether the shapes asked about (those named, else those that hold the field) have an item of it.
    pub tick: Tick,
    /// The first of those shapes that has an item of it (of any shape of the page when none is named), and where the item is.
    pub item: Option<ItemAt>,
}

/// Where the fields of a node come from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// The columns of the data set with this id.
    DataSet(u32),
    /// The Shape Data of the page's shapes that no data set names.
    ShapeData,
}

/// A node of the pane.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldNode {
    pub source: Source,
    /// The data set's name, or [`SHAPE_DATA`].
    pub title: String,
    pub fields: Vec<PageField>,
}

/// The data fields of a page.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PageFields {
    /// A node for each data set, in the order of the tabs, then Shape Data when it has a field.
    pub nodes: Vec<FieldNode>,
    /// How many more fields there are than are listed.
    pub left_out: usize,
}

impl PageFields {
    /// The first field listed that is called `label`, in any letter case.
    pub fn find(&self, label: &str) -> Option<&PageField> {
        let wanted = key_of(label);
        self.nodes.iter().flat_map(|n| &n.fields).find(|f| key_of(&f.label) == wanted)
    }
}

/// Whether `item` reads the field called `label`, in any letter case.
pub fn reads(item: &Item, label: &str) -> bool {
    braced(&item.field).is_some_and(|field| same_field(field, label))
}

// ---- reading ------------------------------------------------------------------------------------------------------------------

/// A field of a shape.
struct ShapeField {
    label: String,
    /// The label as it is compared.
    key: String,
    /// Whether it holds a number or an amount of money.
    number: bool,
    /// What it holds, as the sheet has it (the values a Color by Value tile starts its rows from).
    value: String,
}

/// A shape of the page, as the pane needs it.
struct Held {
    id: u32,
    /// Its fields, each name once.
    fields: Vec<ShapeField>,
    /// The name, in lower case, of the data graphic it names, when the drawing has one by that name.
    graphic: Option<String>,
    /// It is on a locked layer, so a change that names no shapes passes over it.
    locked: bool,
    /// It can have a data graphic: it is no guide and no picture.
    takes: bool,
}

/// The shapes of a page and the drawing's data graphics.
struct PageRead {
    /// In drawing order.
    shapes: Vec<Held>,
    /// By id, the place of a shape in `shapes`.
    by_id: HashMap<u32, usize>,
    /// By the name in lower case.
    graphics: HashMap<String, Definition>,
    /// By the name of a data graphic in lower case, the fields its items read, as they are compared.
    read_by: HashMap<String, HashSet<String>>,
}

impl PageRead {
    fn graphic_of(&self, shape: &Held) -> Option<&Definition> {
        shape.graphic.as_ref().and_then(|name| self.graphics.get(name))
    }

    /// Whether the data graphic of `shape` has an item of the field that is compared as `key`.
    fn shows(&self, shape: &Held, key: &str) -> bool {
        shape.graphic.as_ref().and_then(|name| self.read_by.get(name)).is_some_and(|fields| fields.contains(key))
    }

    /// The places of the shapes that `meant` says are meant, in drawing order, those on a locked layer passed over.
    fn pick(&self, meant: impl Fn(&Held) -> bool) -> Vec<usize> {
        self.shapes.iter().enumerate().filter(|(_, s)| !s.locked && meant(s)).map(|(at, _)| at).collect()
    }

    /// The places of the shapes `ids` stands for, each once, in their order, guides and pictures passed over. A data graphic, or a part of one, stands for the shape
    /// it shows.
    fn named(&self, doc: &Document, page: u32, ids: &[u32]) -> Result<Vec<usize>, Problem> {
        let drawn = graphics_on(doc, page)?;
        let mut found = Vec::with_capacity(ids.len().min(MAX_HOSTS));
        for id in super::hosts(doc, page, ids, &drawn)? {
            let at = *self.by_id.get(&id).ok_or_else(|| Problem::bad(format!("page {page} has no shape {id}")))?;
            if self.shapes.get(at).is_some_and(|s| s.takes) {
                found.push(at);
            }
        }
        Ok(found)
    }
}

impl Held {
    /// Its field that is compared as `key`.
    fn field(&self, key: &str) -> Option<&ShapeField> {
        self.fields.iter().find(|f| f.key == key)
    }
}

/// The shape's fields that are shown, each name once, with what each holds. A shape whose data cannot be read has none.
fn fields_of(doc: &Document, res: &Resolver<'_>, at: &ShapeRef) -> Vec<ShapeField> {
    let Ok(listed) = shapedata::read_sheet_with(doc, res, &SheetRef::Shape(at.clone())) else { return Vec::new() };
    let mut seen = HashSet::new();
    listed
        .fields
        .into_iter()
        .filter(|f| !f.invisible)
        .filter_map(|f| {
            let number = f.known && matches!(f.kind, Kind::Number | Kind::Currency);
            let value = f.value;
            let label = if f.label.trim().is_empty() { f.row } else { f.label };
            if !usable(&label) {
                return None;
            }
            let key = key_of(&label);
            seen.insert(key.clone()).then_some(ShapeField { label, key, number, value })
        })
        .collect()
}

/// The shapes of a page, in drawing order, one walk of it. A data graphic of one of DiaCraft's designs and a member that draws an item, each with what is inside it, are left out:
/// they are drawn for another shape.
fn read_page(doc: &Document, page: u32) -> Result<PageRead, Problem> {
    require_page(doc, page)?;
    let top = doc.page(page).map(|p| &p.shapes).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    let graphics: HashMap<String, Definition> = definition::definitions(doc).into_iter().map(|d| (d.name.to_lowercase(), d)).collect();
    let read_by = graphics.iter().map(|(name, d)| (name.clone(), d.items.iter().filter_map(|i| braced(&i.field)).map(key_of).collect())).collect();
    let named: HashMap<u32, String> =
        definition::hosts_on(doc, page, None)?.into_iter().map(|host| (host.shape, host.definition.to_lowercase())).collect();
    let res = Resolver::new(doc);
    let worked = Worked::new(doc);
    let mut locks = Locks::default();
    let owner = Owner::Page(page);
    let at_place = |at: usize| u32::try_from(at).unwrap_or(u32::MAX);
    // The shapes still to look at, the next on top.
    let mut stack: Vec<(ShapeRef, &Shape)> = top.iter().enumerate().map(|(i, s)| (ShapeRef::top(owner, at_place(i)), &**s)).collect();
    stack.reverse();
    let (mut shapes, mut by_id) = (Vec::new(), HashMap::new());
    let mut visits = 0_usize;
    while let Some((at, shape)) = stack.pop() {
        visits += 1;
        if visits > MAX_SHAPES_PER_PAGE {
            return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes")));
        }
        if shape.del || user_cell(shape, MARK_ROW).is_some() || is_member(doc, shape) {
            continue;
        }
        if at.path.len() < MAX_SHAPE_DEPTH {
            let from = stack.len();
            stack.extend(shape.children.iter().enumerate().map(|(i, c)| (at.child(at_place(i)), &**c)));
            if let Some(tail) = stack.get_mut(from..) {
                tail.reverse();
            }
        }
        let takes = !matches!(shape.kind, ShapeType::Guide | ShapeType::Foreign);
        let fields = if takes { fields_of(doc, &res, &at) } else { Vec::new() };
        let graphic = named.get(&shape.id).filter(|name| graphics.contains_key(*name)).cloned();
        let locked = locks.of(&worked, page, shape, || SheetRef::Shape(at.clone()))?.is_some();
        by_id.entry(shape.id).or_insert(shapes.len());
        shapes.push(Held { id: shape.id, fields, graphic, locked, takes });
    }
    Ok(PageRead { shapes, by_id, graphics, read_by })
}

/// A field being counted, however many nodes list it.
struct Tally {
    /// Whether every shape that holds it holds it as a number.
    number: bool,
    /// Whether the columns that name it hold numbers: what the field holds where no shape holds it.
    column_number: bool,
    holders: usize,
    /// How many of the holders a change that names no shapes reaches: those not on a locked layer.
    reached: usize,
    with: usize,
    item: Option<ItemAt>,
}

/// A node being listed.
struct Listed {
    source: Source,
    title: String,
    /// Each field's name, as its node spells it, and the place of the field it counts in `Listing::tallies`.
    entries: Vec<(String, usize)>,
}

/// The nodes being listed.
#[derive(Default)]
struct Listing {
    tallies: Vec<Tally>,
    /// By the name as it is compared, the place of a field in `tallies`.
    places: HashMap<String, usize>,
    nodes: Vec<Listed>,
    /// How many rows the nodes have.
    rows: usize,
    /// The names that data sets' columns name, listed or not: Shape Data has none of them.
    named: HashSet<String>,
    /// How many columns are past the limit.
    columns_left_out: usize,
    /// The names of Shape Data past the limit.
    fields_left_out: HashSet<String>,
}

impl Listing {
    /// The field compared as `key`, made when it is new.
    fn tally(&mut self, key: &str, column_number: bool) -> usize {
        if let Some(at) = self.places.get(key) {
            if let Some(tally) = self.tallies.get_mut(*at) {
                tally.column_number &= column_number;
            }
            return *at;
        }
        self.places.insert(key.to_owned(), self.tallies.len());
        self.tallies.push(Tally { number: true, column_number, holders: 0, reached: 0, with: 0, item: None });
        self.tallies.len() - 1
    }

    /// A node for a data set, with its columns.
    fn data_set(&mut self, set: &DataSet) {
        let mut entries = Vec::new();
        for column in listed_columns(set) {
            let key = key_of(&column.display_name);
            self.named.insert(key.clone());
            if self.rows >= MAX_PAGE_FIELDS {
                self.columns_left_out += 1;
                continue;
            }
            self.rows += 1;
            let at = self.tally(&key, numbers(column.kind));
            entries.push((column.display_name.to_string(), at));
        }
        self.nodes.push(Listed { source: Source::DataSet(set.id()), title: set.name().to_owned(), entries });
    }

    /// The field a shape holds, in the row of Shape Data it makes when no data set names it. `None` for a field past the limit.
    fn held(&mut self, field: &ShapeField) -> Option<&mut Tally> {
        let at = match self.places.get(&field.key).copied() {
            Some(at) => at,
            None if self.named.contains(&field.key) => return None,
            None if self.rows >= MAX_PAGE_FIELDS => {
                self.fields_left_out.insert(field.key.clone());
                return None;
            }
            None => {
                self.rows += 1;
                let at = self.tally(&field.key, true);
                if !matches!(self.nodes.last(), Some(Listed { source: Source::ShapeData, .. })) {
                    self.nodes.push(Listed { source: Source::ShapeData, title: SHAPE_DATA.to_owned(), entries: Vec::new() });
                }
                if let Some(node) = self.nodes.last_mut() {
                    node.entries.push((field.label.clone(), at));
                }
                at
            }
        };
        self.tallies.get_mut(at)
    }
}

/// The data fields of a page. `ids` names the shapes the ticks and the item are about; without it each tick is about the shapes that hold its field.
pub fn page_fields(doc: &Document, page: u32, ids: Option<&[u32]>) -> Result<PageFields, Problem> {
    let read = read_page(doc, page)?;
    let named = ids.map(|ids| read.named(doc, page, ids)).transpose()?;
    let mut listing = Listing::default();
    // The columns come first: they are the data sets' fields, and Shape Data lists the others.
    for set in listed_sets(doc) {
        listing.data_set(set);
    }
    for shape in &read.shapes {
        for field in &shape.fields {
            let shows = named.is_none() && !shape.locked && read.shows(shape, &field.key);
            let Some(tally) = listing.held(field) else { continue };
            tally.holders += 1;
            tally.number &= field.number;
            if !shape.locked {
                tally.reached += 1;
                if shows {
                    tally.with += 1;
                }
            }
        }
    }
    // The items, and for named shapes the ticks: each shape once, in the order meant.
    let asked: Vec<usize> = named.clone().unwrap_or_else(|| read.pick(|_| true));
    for shape in asked.iter().filter_map(|at| read.shapes.get(*at)) {
        let Some(graphic) = read.graphic_of(shape) else { continue };
        let mut counted = HashSet::new();
        for (index, item) in graphic.items.iter().enumerate() {
            let Some(key) = braced(&item.field).map(key_of) else { continue };
            let Some(at) = listing.places.get(&key).copied() else { continue };
            let Some(tally) = listing.tallies.get_mut(at) else { continue };
            if tally.item.is_none() {
                tally.item = Some(ItemAt { shape: shape.id, graphic: graphic.name.clone(), index: index + 1 });
            }
            if named.is_some() && counted.insert(at) {
                tally.with += 1;
            }
        }
    }
    let Listing { tallies, nodes, columns_left_out, fields_left_out, .. } = listing;
    let field = |(label, at): (String, usize)| {
        tallies.get(at).map(|t| PageField {
            tick: Tick::of(t.with, named.as_ref().map_or(t.reached, Vec::len)),
            label,
            number: if t.holders > 0 { t.number } else { t.column_number },
            shapes: t.holders,
            item: t.item.clone(),
        })
    };
    let nodes = nodes
        .into_iter()
        .map(|node| FieldNode { source: node.source, title: node.title, fields: node.entries.into_iter().filter_map(field).collect() })
        .collect();
    Ok(PageFields { nodes, left_out: columns_left_out + fields_left_out.len() })
}

// ---- changing -----------------------------------------------------------------------------------------------------------------

/// More shapes than a call changes at once are refused in words.
fn within_limit(targets: &[usize], label: &str) -> Result<(), Problem> {
    if targets.len() > MAX_HOSTS {
        return Err(Problem::failed(format!(
            "the page has {} shapes for the field `{}`, and at most {MAX_HOSTS} are changed at once: select some of them",
            targets.len(),
            shown(label)
        )));
    }
    Ok(())
}

/// Whether every one of `shapes` that holds the field compared as `key` holds it as a number; `None` when none of them holds it.
fn holds_number<'a>(shapes: impl Iterator<Item = &'a Held>, key: &str) -> Option<bool> {
    let mut found = shapes.filter_map(|s| s.field(key)).map(|f| f.number).peekable();
    found.peek()?;
    Some(found.all(|number| number))
}

/// Whether the columns of data sets compared as `key` hold numbers; false when no column is called that.
fn columns_hold_numbers(doc: &Document, key: &str) -> bool {
    let mut found = listed_sets(doc).flat_map(listed_columns).filter(|c| key_of(&c.display_name) == key).map(|c| numbers(c.kind)).peekable();
    found.peek().is_some() && found.all(|number| number)
}

/// The item a shape gets when the field is shown.
fn new_item(doc: &Document, read: &PageRead, targets: &[usize], label: &str) -> Item {
    let last = definition::definitions(doc).iter().rev().flat_map(|d| d.items.iter().rev()).find(|i| reads(i, label)).map(|i| i.kind);
    // The shapes meant say what the field holds; when none of them has it, the page does, and when none of the page does, the data sets do.
    let key = key_of(label);
    let meant = targets.iter().filter_map(|at| read.shapes.get(*at));
    let number = holds_number(meant, &key).or_else(|| holds_number(read.shapes.iter(), &key)).unwrap_or_else(|| columns_hold_numbers(doc, &key));
    let kind = last.unwrap_or(if number { ItemType::DataBar } else { ItemType::Text });
    Item::new(kind, &format!("{{{label}}}"))
}

/// What a change of the pane did.
#[derive(Debug, Default)]
pub struct Changed {
    /// The ids of the shapes whose data graphic changed, in the order meant.
    pub shapes: Vec<u32>,
    /// The highest shape id given on each page that has been given one: the session keeps it so that the id is not given again.
    pub highest: HashMap<u32, u32>,
}

/// Why no shape can be given an item of the field labelled `label`.
fn no_shape_for(read: &PageRead, ids: Option<&[u32]>, key: &str, label: &str) -> Problem {
    if ids.is_some() {
        return Problem::bad("a guide or a picture can have no data graphic: name another shape");
    }
    let locked = read.shapes.iter().any(|s| s.locked && s.field(key).is_some());
    let why = if locked { "every shape with the field is on a locked layer" } else { "no shape of the page has a field called" };
    Problem::failed(format!("{why} `{}`", shown(label)))
}

/// Shows the field labelled `label` on shapes, or hides it: the shapes `ids` names, else the shapes of the page that hold the field (showing) or have an item of it
/// (hiding). `floors` says, by page, the highest shape id already given.
pub fn show(doc: &mut Document, page: u32, ids: Option<&[u32]>, label: &str, on: bool, floors: HashMap<u32, u32>) -> Result<Changed, Problem> {
    let read = read_page(doc, page)?;
    let key = key_of(label);
    let targets = match ids {
        Some(ids) => read.named(doc, page, ids)?,
        None if on => read.pick(|s| s.field(&key).is_some()),
        None => read.pick(|s| read.shows(s, &key)),
    };
    if on && targets.is_empty() {
        return Err(no_shape_for(&read, ids, &key, label));
    }
    within_limit(&targets, label)?;
    let item = new_item(doc, &read, &targets, label);
    change(doc, &read, Meant { page, targets: &targets, floors }, |base| {
        let has = base.is_some_and(|d| d.items.iter().any(|i| reads(i, label)));
        if has == on {
            return None;
        }
        let mut items = base.map_or_else(Vec::new, |d| d.items.clone());
        if on {
            items.push(item.clone());
        } else {
            items.retain(|i| !reads(i, label));
        }
        Some(items)
    })
}

/// Gives the field labelled `label` an item of the look `look` on shapes: the shapes `ids` names, else the shapes of the page that hold the field. A shape with an item of the
/// look's type on the field gets the look's style in its place, and a shape with none gets a new item. A call that changes nothing changes no shape. `floors` says, by page, the highest
/// shape id already given.
pub fn give(doc: &mut Document, page: u32, ids: Option<&[u32]>, label: &str, look: &Look, floors: HashMap<u32, u32>) -> Result<Changed, Problem> {
    let read = read_page(doc, page)?;
    let key = key_of(label);
    let targets = match ids {
        Some(ids) => read.named(doc, page, ids)?,
        None => read.pick(|s| s.field(&key).is_some()),
    };
    if targets.is_empty() {
        return Err(no_shape_for(&read, ids, &key, label));
    }
    within_limit(&targets, label)?;
    let meant = || targets.iter().filter_map(|at| read.shapes.get(*at));
    let number = holds_number(meant(), &key).or_else(|| holds_number(read.shapes.iter(), &key)).unwrap_or(false);
    let values = distinct(meant().filter_map(|s| s.field(&key)).map(|f| f.value.clone()));
    let item = look.item(label, number, &values);
    change(doc, &read, Meant { page, targets: &targets, floors }, |base| {
        let mut items = base.map_or_else(Vec::new, |d| d.items.clone());
        let Some(at) = items.iter().position(|i| i.kind == look.kind && reads(i, label)) else {
            items.push(item.clone());
            return Some(items);
        };
        let old = items.get_mut(at)?;
        if old.style == look.style && look.coloring.is_none_or(|method| method == old.coloring) {
            return None;
        }
        let mut next = item.clone();
        (next.number, next.position, next.use_default_position) = (old.number, old.position, old.use_default_position);
        *old = next;
        Some(items)
    })
}

/// Moves the items of the field labelled `label` on shapes: the shapes `ids` names, else the shapes of the page that have an item of it. A side not given stays where
/// each item has it. `floors` says, by page, the highest shape id already given.
pub fn place(
    doc: &mut Document,
    page: u32,
    ids: Option<&[u32]>,
    label: &str,
    to: (Option<Horizontal>, Option<Vertical>),
    floors: HashMap<u32, u32>,
) -> Result<Changed, Problem> {
    let read = read_page(doc, page)?;
    let movable = |i: &Item| i.kind != ItemType::ColorByValue && reads(i, label);
    let targets = match ids {
        Some(ids) => read.named(doc, page, ids)?,
        None => read.pick(|s| read.graphic_of(s).is_some_and(|d| d.items.iter().any(movable))),
    };
    within_limit(&targets, label)?;
    change(doc, &read, Meant { page, targets: &targets, floors }, |base| {
        let base = base?;
        let mut items = base.items.clone();
        let mut moved = false;
        for item in items.iter_mut().filter(|i| movable(i)) {
            let now = item.place(base.default_position);
            let next = Position { horizontal: to.0.unwrap_or(now.horizontal), vertical: to.1.unwrap_or(now.vertical) };
            if next != now {
                item.position = next;
                item.use_default_position = next == base.default_position;
                moved = true;
            }
        }
        moved.then_some(items)
    })
}

/// The shapes of every page that name each data graphic, by the name in lower case.
fn users_of(doc: &Document) -> Result<HashMap<String, HashSet<(u32, u32)>>, Problem> {
    let pages: Vec<u32> = doc.pages.iter().map(|p| p.id).collect();
    let mut users: HashMap<String, HashSet<(u32, u32)>> = HashMap::new();
    for page in pages {
        for host in definition::hosts_on(doc, page, None)? {
            users.entry(host.definition.to_lowercase()).or_default().insert((page, host.shape));
        }
    }
    Ok(users)
}

/// A data graphic's name in lower case (or none), and the shapes meant that have it.
type Group<'r> = (Option<&'r str>, Vec<&'r Held>);

/// The shapes meant that have the same data graphic (or none), in the order they are meant.
fn groups<'r>(read: &'r PageRead, targets: &[usize]) -> Vec<Group<'r>> {
    let mut found: Vec<Group<'r>> = Vec::new();
    let mut places: HashMap<Option<&'r str>, usize> = HashMap::new();
    for shape in targets.iter().filter_map(|at| read.shapes.get(*at)) {
        let name = shape.graphic.as_deref();
        let at = *places.entry(name).or_insert_with(|| {
            found.push((name, Vec::new()));
            found.len() - 1
        });
        if let Some((_, members)) = found.get_mut(at) {
            members.push(shape);
        }
    }
    found
}

/// The shapes a change is for.
struct Meant<'a> {
    page: u32,
    /// Their places among the page's shapes.
    targets: &'a [usize],
    /// By page, the highest shape id already given.
    floors: HashMap<u32, u32>,
}

/// Changes the items of the data graphics of the shapes meant. `edit` is given a shape's data graphic, if it has one, and answers its new items, or `None` to leave it.
fn change(
    doc: &mut Document,
    read: &PageRead,
    meant: Meant<'_>,
    edit: impl Fn(Option<&Definition>) -> Option<Vec<Item>>,
) -> Result<Changed, Problem> {
    let Meant { page, targets, mut floors } = meant;
    let mut users = users_of(doc)?;
    let mut changed = Vec::new();
    for (name, members) in groups(read, targets) {
        let base = name.and_then(|n| definition::find(doc, n));
        let Some(items) = edit(base.as_ref()) else { continue };
        let ids: Vec<u32> = members.iter().map(|s| s.id).collect();
        let theirs: HashSet<(u32, u32)> = ids.iter().map(|id| (page, *id)).collect();
        let shared = name.and_then(|n| users.get(n)).is_some_and(|u| !u.is_subset(&theirs));
        let given = if items.is_empty() {
            let removed = remove(doc, page, &ids)?;
            if removed.changed() {
                changed.extend(removed.shapes);
            }
            None
        } else {
            let graphic = graphic_for(doc, base.as_ref(), items, shared)?;
            if graphic.in_place {
                for (page, highest) in redraw(doc, &graphic.name, base.as_ref(), &floors)? {
                    floors.insert(page, highest);
                }
                changed.extend(ids);
            } else {
                let above = floors.get(&page).copied().unwrap_or_default();
                let applied = apply_definition(doc, page, &ids, &graphic.name, above)?;
                floors.insert(page, applied.highest.max(above));
                changed.extend(applied.shapes);
            }
            Some(graphic.name.to_lowercase())
        };
        // The later groups ask who has which data graphic now.
        for user in &theirs {
            if let Some(old) = name.and_then(|n| users.get_mut(n)) {
                old.remove(user);
            }
            if let Some(new) = &given {
                users.entry(new.clone()).or_default().insert(*user);
            }
        }
    }
    Ok(Changed { shapes: changed, highest: floors })
}

/// The data graphic that holds some shapes' items.
struct Graphic {
    name: String,
    /// It was changed where it was, so every shape that has it is to be drawn again; else the shapes meant are to be given it.
    in_place: bool,
}

/// The data graphic that holds `items` for some shapes: `base` itself, changed in place, unless it is `shared` with shapes that are not meant; else one the drawing
/// has with the same content; else a new one.
fn graphic_for(doc: &mut Document, base: Option<&Definition>, items: Vec<Item>, shared: bool) -> Result<Graphic, Problem> {
    if items.len() > MAX_ITEMS {
        return Err(Problem::failed(format!("a data graphic holds at most {MAX_ITEMS} items")));
    }
    let mut wanted = base.cloned().unwrap_or_else(|| Definition::new(""));
    wanted.items = items;
    wanted.settle();
    if let Some(base) = base
        && !shared
    {
        let name = base.name.clone();
        definition::put(doc, wanted)?;
        return Ok(Graphic { name, in_place: true });
    }
    // The content is compared without the numbers of the items, which a saved definition has and new items do not. The name is compared too, so `wanted` takes each one's.
    let same = definition::definitions(doc).into_iter().find(|d| {
        wanted.name.clone_from(&d.name);
        d.same_content(&wanted)
    });
    if let Some(same) = same {
        return Ok(Graphic { name: same.name, in_place: false });
    }
    wanted.name = definition::next_name(doc);
    let name = wanted.name.clone();
    definition::put(doc, wanted)?;
    Ok(Graphic { name, in_place: false })
}

#[cfg(kani)]
mod kani_proofs {
    //! The tick of a field in the Data Graphic Fields pane, `Tick::of`.
    use super::Tick;

    /// `Tick::of` for **every** pair of counts: off exactly when no shape has an item, on exactly when some have one and they are at least all the shapes asked about,
    /// and mixed exactly when some but fewer than those have one. A count of 0 shapes asked about with none that has an item is off.
    #[kani::proof]
    fn a_tick_is_off_for_none_on_for_all_and_mixed_for_some() {
        let with: usize = kani::any();
        let of: usize = kani::any();
        let tick = Tick::of(with, of);
        assert_eq!(tick == Tick::Off, with == 0);
        assert_eq!(tick == Tick::On, with > 0 && with >= of);
        assert_eq!(tick == Tick::Mixed, with > 0 && with < of);
        kani::cover!(tick == Tick::Off, "none");
        kani::cover!(tick == Tick::Mixed, "some");
        kani::cover!(tick == Tick::On, "all");
        kani::cover!((with == 0) & (of == 0), "no shapes at all");
        kani::cover!((with > of) & (of > 0), "more with an item than were asked about");
    }
}
