//! The shape data sets of a drawing.
//!
//! A **set** is a named list of field definitions that a person applies to shapes. It is no sheet, so its fields are data of the drawing: each field holds a row name and one text per
//! cell ([`SET_CELLS`]). The reference's form of the whole thing is one XML element, `Custom_Property_Sets`, which holds `Set_Defns` (the sets) and `Change_Log`; [`ShapeDataSets::from_element`]
//! and [`ShapeDataSets::to_element`] read and write that element, so every format that carries it (the VSDX solution part, the `.diacraft` whole model, the `.odg` extension part) carries
//! the same data. **Every attribute and element that has no field here is kept as it was**, at its place.
//!
//! **The caps** are project rules (no spec gives them): [`MAX_SHAPE_DATA_SETS`], [`MAX_SET_FIELDS`] (the figure for the fields of a shape), [`MAX_SET_NAME_CHARS`] (as a row name),
//! [`MAX_FIELD_CELLS`], [`MAX_LOG_ITEMS`] and [`MAX_SHAPE_DATA_SET_BYTES`]. They hold at each door: [`ShapeDataSets::from_element`] is the one a file enters by, [`ShapeDataSets::check`] the model's.

use std::sync::Arc;

use crate::package::Kept;
use crate::raw::{Passthrough, RawAttrs, RawElement, RawNode};

/// The most sets a drawing holds: 1,024 (ours).
pub const MAX_SHAPE_DATA_SETS: usize = 1_024;
/// The most fields one set holds: 512, as many as a shape holds.
pub const MAX_SET_FIELDS: usize = 512;
/// The longest the name of a set that DiaCraft makes is, in characters: as long as a row name (ours). A file's longer name is kept.
pub const MAX_SET_NAME_CHARS: usize = 128;
/// The most cells (child elements) one field of a set holds: the ten and room for what a newer writer adds (ours).
pub const MAX_FIELD_CELLS: usize = 64;
/// The most entries the change log holds, all four lists together (ours).
pub const MAX_LOG_ITEMS: usize = 16_384;
/// The most bytes of names and values the sets hold between them: 8 MiB (ours).
pub const MAX_SHAPE_DATA_SET_BYTES: usize = 8 * 1024 * 1024;

/// The name of the element that holds the sets.
pub const SHAPE_DATA_SETS_ELEMENT: &str = "Custom_Property_Sets";
/// The `Version` the element holds (`11.0` in every file that has one).
pub const SHAPE_DATA_SETS_VERSION: &str = "11.0";
/// The cells of a field, in the order a new field is written in. The cell that is `Verify` on a shape is `Ask` here.
pub const SET_CELLS: [&str; 10] = ["Label", "Prompt", "Type", "Format", "Value", "SortKey", "Invisible", "Ask", "LangID", "Calendar"];
/// The lists of the change log, in order.
pub const LOG_LISTS: [&str; 4] = ["New_Items", "Modified_Items", "Deleted_Items", "Renamed_Items"];

const SET_DEFNS: &str = "Set_Defns";
const SET: &str = "Set";
const CUST_PROP: &str = "CustProp";
const CHANGE_LOG: &str = "Change_Log";
const ITEM: &str = "Item";
const VERSION: &str = "Version";
const NAME: &str = "name";
const ROW_NAME: &str = "rowname";
const RESULT: &str = "result";

/// What can be wrong with the sets of a drawing.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ShapeDataSetsError {
    #[error("the element of the shape data sets is not `Custom_Property_Sets`")]
    NotShapeDataSets,
    #[error("a drawing holds at most {max} shape data sets", max = MAX_SHAPE_DATA_SETS)]
    TooManySets,
    #[error("a shape data set holds at most {max} fields", max = MAX_SET_FIELDS)]
    TooManyFields,
    #[error("a field of a shape data set holds at most {max} cells", max = MAX_FIELD_CELLS)]
    TooManyCells,
    #[error("the change log of the shape data sets holds at most {max} entries", max = MAX_LOG_ITEMS)]
    TooManyLogItems,
    #[error("the shape data sets hold at most {max} bytes of text between them", max = MAX_SHAPE_DATA_SET_BYTES)]
    TooMuchText,
}

/// One cell of a field: an element named after the cell, whose `result` attribute is the value as text.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SetCell {
    pub name: Arc<str>,
    /// `None` for an element with no `result`.
    pub result: Option<Arc<str>>,
    /// The other attributes and the elements inside.
    pub kept: Kept,
}

/// One field of a set: a `CustProp` element.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SetField {
    /// `rowname`: the name of the `Property` row the field makes on a shape.
    pub row: Arc<str>,
    /// The cells, in the order they were read or made.
    pub cells: Vec<SetCell>,
    /// The other attributes and the text and comments inside.
    pub kept: Kept,
}

impl SetField {
    /// A field of row `row` with the ten cells in their order, each holding what `value` gives for its name.
    pub fn new(row: &str, mut value: impl FnMut(&str) -> String) -> SetField {
        let cells = SET_CELLS
            .iter()
            .map(|name| SetCell { name: Arc::from(*name), result: Some(Arc::from(value(name).as_str())), kept: Kept::default() })
            .collect();
        SetField { row: Arc::from(row), cells, kept: Kept::default() }
    }

    /// The text of cell `name`, empty when the field has no such cell or the cell has no `result`.
    pub fn cell(&self, name: &str) -> &str {
        self.cells.iter().find(|c| &*c.name == name).and_then(|c| c.result.as_deref()).unwrap_or_default()
    }

    /// Writes the text of cell `name`: the first cell so named, else a new one after the others. The text a cell already has is no change.
    pub fn put(&mut self, name: &str, value: &str) {
        match self.cells.iter_mut().find(|c| &*c.name == name) {
            Some(cell) => {
                if cell.result.as_deref().unwrap_or_default() != value {
                    cell.result = Some(Arc::from(value));
                }
            }
            None => self.cells.push(SetCell { name: Arc::from(name), result: Some(Arc::from(value)), kept: Kept::default() }),
        }
    }
}

/// One set: a `Set` element.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ShapeDataSet {
    /// `name`.
    pub name: Arc<str>,
    pub fields: Vec<SetField>,
    /// The other attributes and the elements inside.
    pub kept: Kept,
}

/// One entry of the change log: an `Item` element.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LogItem {
    /// `name`: a set's name.
    pub name: Arc<str>,
    pub kept: Kept,
}

/// One list of the change log (`New_Items` and its kin).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LogList {
    /// The element's name.
    pub name: Arc<str>,
    pub items: Vec<LogItem>,
    pub kept: Kept,
}

/// The `Change_Log` element. What it is for is not known (census ask 4): it is kept, and DiaCraft adds an entry to `New_Items` when it adds a set and writes nothing else.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChangeLog {
    pub lists: Vec<LogList>,
    pub kept: Kept,
}

/// The sets a drawing holds: what its `Custom_Property_Sets` element says. A drawing that never held one is [`ShapeDataSets::default`], and no format writes anything for it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ShapeDataSets {
    /// `Version`, as read.
    pub version: Option<Arc<str>>,
    /// The sets, in the order of `Set_Defns`. A set is behind an `Arc`: an undo step copies the list and the one set an edit writes.
    pub sets: Vec<Arc<ShapeDataSet>>,
    /// `None` for an element with no `Change_Log`.
    pub log: Option<ChangeLog>,
    /// The other attributes of `Custom_Property_Sets` and the elements beside `Set_Defns` and `Change_Log`.
    pub kept: Kept,
    /// The attributes of `Set_Defns` and what it holds beside its sets.
    pub defns_kept: Kept,
}

impl ShapeDataSets {
    /// Whether the drawing has none of it: no set and no element.
    pub fn is_empty(&self) -> bool {
        *self == ShapeDataSets::default()
    }

    /// The place of the set named exactly `name`.
    pub fn position(&self, name: &str) -> Option<usize> {
        self.sets.iter().position(|s| &*s.name == name)
    }

    /// The set named exactly `name`.
    pub fn set(&self, name: &str) -> Option<&Arc<ShapeDataSet>> {
        self.sets.iter().find(|s| &*s.name == name)
    }

    /// Whether some set but the one at `but` has the name `name`, ignoring case.
    pub fn is_taken(&self, name: &str, but: Option<usize>) -> bool {
        let wanted = name.to_lowercase();
        self.sets.iter().enumerate().any(|(at, s)| Some(at) != but && s.name.to_lowercase() == wanted)
    }

    /// Adds a set after the others: the drawing's first set makes the element, and the change log's `New_Items` gets an entry for it.
    ///
    /// # Errors
    /// When the drawing holds as many sets as it may.
    pub fn add(&mut self, set: ShapeDataSet) -> Result<(), ShapeDataSetsError> {
        if self.sets.len() >= MAX_SHAPE_DATA_SETS {
            return Err(ShapeDataSetsError::TooManySets);
        }
        if self.version.is_none() {
            self.version = Some(Arc::from(SHAPE_DATA_SETS_VERSION));
        }
        let name = Arc::clone(&set.name);
        let log = self.log.get_or_insert_with(ChangeLog::default);
        for wanted in LOG_LISTS {
            if !log.lists.iter().any(|l| &*l.name == wanted) {
                log.lists.push(LogList { name: Arc::from(wanted), ..LogList::default() });
            }
        }
        let held: usize = log.lists.iter().map(|l| l.items.len()).sum();
        if held < MAX_LOG_ITEMS
            && let Some(list) = log.lists.iter_mut().find(|l| &*l.name == LOG_LISTS[0])
        {
            list.items.push(LogItem { name, kept: Kept::default() });
        }
        self.sets.push(Arc::new(set));
        Ok(())
    }

    /// Whether the sets are within the caps.
    ///
    /// # Errors
    /// For the first cap passed.
    pub fn check(&self) -> Result<(), ShapeDataSetsError> {
        if self.sets.len() > MAX_SHAPE_DATA_SETS {
            return Err(ShapeDataSetsError::TooManySets);
        }
        let mut bytes = 0usize;
        let mut spend = |text: &str| -> Result<(), ShapeDataSetsError> {
            bytes = bytes.saturating_add(text.len());
            if bytes > MAX_SHAPE_DATA_SET_BYTES { Err(ShapeDataSetsError::TooMuchText) } else { Ok(()) }
        };
        for set in &self.sets {
            if set.fields.len() > MAX_SET_FIELDS {
                return Err(ShapeDataSetsError::TooManyFields);
            }
            spend(&set.name)?;
            for field in &set.fields {
                if field.cells.len() > MAX_FIELD_CELLS {
                    return Err(ShapeDataSetsError::TooManyCells);
                }
                spend(&field.row)?;
                for cell in &field.cells {
                    spend(&cell.name)?;
                    spend(cell.result.as_deref().unwrap_or_default())?;
                }
            }
        }
        if let Some(log) = &self.log {
            let items: usize = log.lists.iter().map(|l| l.items.len()).sum();
            if items > MAX_LOG_ITEMS || log.lists.len() > MAX_LOG_ITEMS {
                return Err(ShapeDataSetsError::TooManyLogItems);
            }
            for list in &log.lists {
                spend(&list.name)?;
                for item in &list.items {
                    spend(&item.name)?;
                }
            }
        }
        Ok(())
    }
}

// ----------------------------------------------------------------------------------------------------------------------------------------------- the XML element

/// A name without its prefix.
fn local(name: &str) -> &str {
    name.rsplit(':').next().unwrap_or(name)
}

/// The attributes of an element but those named in `taken`.
fn other_attrs(el: &RawElement, taken: &[&str]) -> RawAttrs {
    RawAttrs::from_pairs(el.attrs.iter().filter(|(n, _)| !taken.contains(n)))
}

/// Sorts an element's children: `take` is given each element child and says whether it read it; what it did not read, and every other node, is kept at its place.
fn read_children(el: &RawElement, mut take: impl FnMut(&RawElement) -> Result<bool, ShapeDataSetsError>) -> Result<Passthrough, ShapeDataSetsError> {
    let mut kept = Passthrough::new();
    let mut typed = 0u32;
    for node in &el.children {
        if let RawNode::Element(child) = node
            && take(child)?
        {
            typed = typed.saturating_add(1);
        } else {
            kept.push(typed, node.clone());
        }
    }
    Ok(kept)
}

/// An element made of its typed children, with what was kept put back at its places.
fn element(name: &str, attrs: RawAttrs, typed: Vec<RawElement>, kept: &Passthrough) -> RawElement {
    let mut children = Vec::with_capacity(typed.len().saturating_add(kept.len()));
    let mut kept = kept.iter().peekable();
    for (at, child) in typed.into_iter().enumerate() {
        let at = u32::try_from(at).unwrap_or(u32::MAX);
        while let Some(placed) = kept.next_if(|p| p.after <= at) {
            children.push(placed.node.clone());
        }
        children.push(RawNode::Element(child));
    }
    children.extend(kept.map(|p| p.node.clone()));
    RawElement { name: Arc::from(name), attrs, children }
}

/// The attributes `first`, then the kept ones.
fn attrs_with(first: &[(&str, &str)], kept: &RawAttrs) -> RawAttrs {
    RawAttrs::from_pairs(first.iter().copied().chain(kept.iter()))
}

impl SetCell {
    fn read(el: &RawElement) -> Result<SetCell, ShapeDataSetsError> {
        Ok(SetCell {
            name: Arc::clone(&el.name),
            result: el.attrs.get(RESULT).map(Arc::from),
            kept: Kept { raw: other_attrs(el, &[RESULT]), kept: read_children(el, |_| Ok(false))? },
        })
    }

    fn write(&self) -> RawElement {
        let result = self.result.as_deref().map(|r| [(RESULT, r)]);
        let result: &[(&str, &str)] = result.as_ref().map_or(&[], |r| &r[..]);
        element(&self.name, attrs_with(result, &self.kept.raw), Vec::new(), &self.kept.kept)
    }
}

impl SetField {
    fn read(el: &RawElement) -> Result<SetField, ShapeDataSetsError> {
        let mut cells = Vec::new();
        let kept = read_children(el, |child| {
            if cells.len() >= MAX_FIELD_CELLS {
                return Err(ShapeDataSetsError::TooManyCells);
            }
            cells.push(SetCell::read(child)?);
            Ok(true)
        })?;
        Ok(SetField { row: Arc::from(el.attrs.get(ROW_NAME).unwrap_or_default()), cells, kept: Kept { raw: other_attrs(el, &[ROW_NAME]), kept } })
    }

    fn write(&self) -> RawElement {
        element(CUST_PROP, attrs_with(&[(ROW_NAME, &self.row)], &self.kept.raw), self.cells.iter().map(SetCell::write).collect(), &self.kept.kept)
    }
}

impl ShapeDataSet {
    fn read(el: &RawElement) -> Result<ShapeDataSet, ShapeDataSetsError> {
        let mut fields = Vec::new();
        let kept = read_children(el, |child| {
            if local(&child.name) != CUST_PROP {
                return Ok(false);
            }
            if fields.len() >= MAX_SET_FIELDS {
                return Err(ShapeDataSetsError::TooManyFields);
            }
            fields.push(SetField::read(child)?);
            Ok(true)
        })?;
        Ok(ShapeDataSet { name: Arc::from(el.attrs.get(NAME).unwrap_or_default()), fields, kept: Kept { raw: other_attrs(el, &[NAME]), kept } })
    }

    fn write(&self) -> RawElement {
        element(SET, attrs_with(&[(NAME, &self.name)], &self.kept.raw), self.fields.iter().map(SetField::write).collect(), &self.kept.kept)
    }
}

impl ChangeLog {
    fn read(el: &RawElement) -> Result<ChangeLog, ShapeDataSetsError> {
        let mut lists: Vec<LogList> = Vec::new();
        let mut items = 0usize;
        let kept = read_children(el, |list| {
            if lists.len() >= MAX_LOG_ITEMS {
                return Err(ShapeDataSetsError::TooManyLogItems);
            }
            let mut read = Vec::new();
            let kept = read_children(list, |item| {
                if local(&item.name) != ITEM {
                    return Ok(false);
                }
                items = items.saturating_add(1);
                if items > MAX_LOG_ITEMS {
                    return Err(ShapeDataSetsError::TooManyLogItems);
                }
                read.push(LogItem {
                    name: Arc::from(item.attrs.get(NAME).unwrap_or_default()),
                    kept: Kept { raw: other_attrs(item, &[NAME]), kept: read_children(item, |_| Ok(false))? },
                });
                Ok(true)
            })?;
            lists.push(LogList { name: Arc::clone(&list.name), items: read, kept: Kept { raw: list.attrs.clone(), kept } });
            Ok(true)
        })?;
        Ok(ChangeLog { lists, kept: Kept { raw: el.attrs.clone(), kept } })
    }

    fn write(&self) -> RawElement {
        let lists = self
            .lists
            .iter()
            .map(|list| {
                let items = list
                    .items
                    .iter()
                    .map(|item| element(ITEM, attrs_with(&[(NAME, &item.name)], &item.kept.raw), Vec::new(), &item.kept.kept))
                    .collect();
                element(&list.name, list.kept.raw.clone(), items, &list.kept.kept)
            })
            .collect();
        element(CHANGE_LOG, self.kept.raw.clone(), lists, &self.kept.kept)
    }
}

impl ShapeDataSets {
    /// The sets an element holds. Its name is `Custom_Property_Sets`, with or without a prefix; the first `Set_Defns` and the first `Change_Log` are read and what else it holds is kept.
    ///
    /// # Errors
    /// For an element of another name, and for the first cap passed: the caller keeps the part as bytes then.
    pub fn from_element(el: &RawElement) -> Result<ShapeDataSets, ShapeDataSetsError> {
        if local(&el.name) != SHAPE_DATA_SETS_ELEMENT {
            return Err(ShapeDataSetsError::NotShapeDataSets);
        }
        let mut sets = Vec::new();
        let mut defns_kept = Kept::default();
        let mut log = None;
        let mut saw_defns = false;
        let kept = read_children(el, |child| match local(&child.name) {
            SET_DEFNS if !saw_defns => {
                saw_defns = true;
                let kept = read_children(child, |set| {
                    if local(&set.name) != SET {
                        return Ok(false);
                    }
                    if sets.len() >= MAX_SHAPE_DATA_SETS {
                        return Err(ShapeDataSetsError::TooManySets);
                    }
                    sets.push(Arc::new(ShapeDataSet::read(set)?));
                    Ok(true)
                })?;
                defns_kept = Kept { raw: child.attrs.clone(), kept };
                Ok(true)
            }
            CHANGE_LOG if log.is_none() => {
                log = Some(ChangeLog::read(child)?);
                Ok(true)
            }
            _ => Ok(false),
        })?;
        let out = ShapeDataSets {
            version: el.attrs.get(VERSION).map(Arc::from),
            sets,
            log,
            kept: Kept { raw: other_attrs(el, &[VERSION]), kept },
            defns_kept,
        };
        out.check()?;
        Ok(out)
    }

    /// The element the sets are written as: `Set_Defns` always (a drawing whose last set was deleted keeps an empty one), the log when there is one.
    pub fn to_element(&self) -> RawElement {
        let defns = element(SET_DEFNS, self.defns_kept.raw.clone(), self.sets.iter().map(|s| s.write()).collect(), &self.defns_kept.kept);
        let typed = std::iter::once(defns).chain(self.log.as_ref().map(ChangeLog::write)).collect();
        let version = self.version.as_deref().map(|v| [(VERSION, v)]);
        let version: &[(&str, &str)] = version.as_ref().map_or(&[], |v| &v[..]);
        element(SHAPE_DATA_SETS_ELEMENT, attrs_with(version, &self.kept.raw), typed, &self.kept.kept)
    }
}
