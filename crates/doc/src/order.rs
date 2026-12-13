//! The cells of one place, and **the order a writer writes them in**.
//!
//! Cell order is content: the reference application lays text out again when a master shape's cells come back in another order, although no public document says so. So a place keeps,
//! beside the map it is looked up in by name, **the order its cells were read in**, and a writer writes them in it. A cell the place did not hold when it was read, and every cell of a
//! place DiaCraft made, is **new**, and takes the order R40 gives:
//!
//! * directly under a sheet, the ten transform cells (`PinX`, `PinY`, `Width`, `Height`, `LocPinX`, `LocPinY`, `Angle`, `FlipX`, `FlipY`, `ResizeMode`) stand first, in that order, and
//!   a new one of them takes its place among them;
//! * any other new cell of a sheet goes after the cells the sheet holds, in the order of the cell tables;
//! * a new row takes the order most rows of its section hold in files, and a cell new to a row goes after the cells the row holds;
//! * a cell no list names follows, by its name.
//!
//! **The order is part of the place and not of its equality.** Two places with the same cells are equal whatever order they were read in (a drawing's content is its names, values and
//! formulas, which is what the content check compares), so a unit that is **shared** between two places must also ask [`Cells::same_read_order`].
//!
//! **What it costs.** A place holds one pointer (8 bytes) beside its map, to a list of the names it was read with, which a reader makes once for every order a file holds and shares
//! between the places that hold it (`SheetReader`, the `.diacraft` decoder). A path of a hundred thousand rows of `X` then `Y` holds one list. A list that no other place shares is 24
//! bytes a cell and an allocation or two. Looking a cell up is what it was: the map is a `BTreeMap` and `Cells` dereferences to it, so a lookup, an insert and a walk by name are the
//! map's own. An insert, a remove or a clear through the map leaves the list as it was: a name that is gone is not written, and one put back stands where it stood.

use std::collections::{BTreeMap, HashMap, HashSet, btree_map};
use std::fmt;
use std::ops::{Deref, DerefMut};
use std::sync::{Arc, OnceLock};

use crate::catalogue::write_order::{DIRECT_ORDER, FIRST_TEN, row_order};
use crate::cell::Cell;
use crate::name::CellName;
use crate::sheet::cells_of;

/// Where a list of cells stands, which is what decides the order of a cell new to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellPlace<'a> {
    /// Directly under a sheet: a shape's, a page's, a master's, a style's or the document's.
    Sheet,
    /// Directly under a section: the flags of a `Geometry` section.
    Section,
    /// In a row of the section called this; the empty name for a row whose section is not known, whose new cells are in the order of their names.
    Row(&'a str),
}

/// The cells of one place by name (names are exact in case), with the order they were read in: see [the module](self). It dereferences to the map.
#[derive(Clone, Default)]
pub struct Cells {
    map: BTreeMap<CellName, Cell>,
    /// The names in the order they were read, or `None` for a list DiaCraft made.
    read: Option<Arc<Vec<CellName>>>,
}

impl Cells {
    /// No cell.
    #[must_use]
    pub fn new() -> Cells {
        Cells::default()
    }

    /// The names the cells were read with, in order, or `None` for a list DiaCraft made. A name that is no cell of the list any more is among them.
    #[must_use]
    pub fn read_order(&self) -> Option<&[CellName]> {
        self.read.as_ref().map(|list| list.as_slice())
    }

    /// The list behind [`Cells::read_order`], as the allocation it is shared by: what a reader that shares equal lists looks up, and a count of memory counts once (`Arc::as_ptr`).
    #[must_use]
    pub fn read_order_list(&self) -> Option<&Arc<Vec<CellName>>> {
        self.read.as_ref()
    }

    /// Sets the order the cells were read in: a reader's, once the cells are in, or a list of the same place taken from the one it is made from.
    pub fn set_read_order(&mut self, order: Option<Arc<Vec<CellName>>>) {
        self.read = order;
    }

    /// Whether two lists would be written in the same order, as far as the order they were read in says: the same list of names, or both none. **What a sharing of equal sheets,
    /// sections or places asks besides `==`**, which does not look at the order.
    #[must_use]
    pub fn same_read_order(&self, other: &Cells) -> bool {
        match (&self.read, &other.read) {
            (None, None) => true,
            (Some(a), Some(b)) => Arc::ptr_eq(a, b) || a == b,
            _ => false,
        }
    }

    /// Puts a cell a reader read **after those it read before** ([`Cells::read_order`]): the order of calls is the order of the file. → the cell the name had, as an insert gives it (a
    /// reader asks first, and takes no second cell of one name).
    pub fn insert_read(&mut self, name: CellName, cell: Cell) -> Option<Cell> {
        Arc::make_mut(self.read.get_or_insert_with(Arc::default)).push(name.clone());
        self.map.insert(name, cell)
    }

    /// The cells in the order a writer of the place writes them: those read, in the order read, with the cells that are new put where [the module](self) says. Each cell once.
    #[must_use]
    pub fn written(&self, place: CellPlace<'_>) -> Vec<(&CellName, &Cell)> {
        self.ordered(self.read_order(), place)
    }

    /// The names in the order a place DiaCraft made of these cells would write them, whatever order they were read in: where a format that holds no order gives them back.
    #[must_use]
    pub fn names_as_new(&self, place: CellPlace<'_>) -> Vec<CellName> {
        self.ordered(None, place).into_iter().map(|(name, _)| name.clone()).collect()
    }

    /// [`Cells::written`] for the cells read in the order `read`.
    fn ordered(&self, read: Option<&[CellName]>, place: CellPlace<'_>) -> Vec<(&CellName, &Cell)> {
        let mut out: Vec<(&CellName, &Cell)> = Vec::with_capacity(self.map.len());
        let mut held: HashSet<&str> = HashSet::new();
        if let Some(read) = read {
            held.reserve(self.map.len());
            for name in read.iter() {
                if let Some((name, cell)) = self.map.get_key_value(name.as_str())
                    && held.insert(name.as_str())
                {
                    out.push((name, cell));
                }
            }
        }
        if out.len() == self.map.len() {
            return out;
        }
        let new = self.map.iter().filter(|(name, _)| !held.contains(name.as_str()));
        match place {
            CellPlace::Sheet => {
                let (mut ten, mut rest): (Vec<_>, Vec<_>) = new.partition(|(name, _)| first_ten_rank(name.as_str()).is_some());
                ten.sort_by_key(|entry| first_ten_rank(entry.0.as_str()));
                for (name, cell) in ten {
                    let at = place_among_the_ten(&out, name.as_str());
                    out.insert(at, (name, cell));
                }
                rest.sort_by(|a, b| (direct_rank(a.0.as_str()), a.0).cmp(&(direct_rank(b.0.as_str()), b.0)));
                out.extend(rest);
            }
            CellPlace::Section => out.extend(new),
            CellPlace::Row(section) => {
                let order = row_order(section);
                let rank = |name: &CellName| order.iter().position(|n| *n == name.as_str()).unwrap_or(order.len());
                let mut rest: Vec<_> = new.collect();
                rest.sort_by(|a, b| (rank(a.0), a.0).cmp(&(rank(b.0), b.0)));
                out.extend(rest);
            }
        }
        out
    }

    /// The names [`Cells::written`] gives, owned: what a change of the cells reads before it, to know where the nodes kept among them stood.
    #[must_use]
    pub fn written_names(&self, place: CellPlace<'_>) -> Vec<CellName> {
        self.written(place).into_iter().map(|(name, _)| name.clone()).collect()
    }

    /// Where the cell `name` stands in the written order, or `None` when the list does not hold it.
    #[must_use]
    pub fn written_position(&self, name: &str, place: CellPlace<'_>) -> Option<usize> {
        self.written(place).iter().position(|(held, _)| held.as_str() == name)
    }
}

/// The place of a name among the ten transform cells a sheet that DiaCraft makes begins with, and `None` for any other name.
#[must_use]
pub fn first_ten_rank(name: &str) -> Option<usize> {
    FIRST_TEN.iter().position(|n| *n == name)
}

/// The cells directly under a sheet in the order a new one takes after the ten transform cells, which are among them: the order of the cell tables.
#[must_use]
pub fn new_cell_order() -> &'static [&'static str] {
    DIRECT_ORDER
}

/// The place of a name in the cell tables of the index, and past them all for a name they do not list.
fn direct_rank(name: &str) -> usize {
    static RANKS: OnceLock<HashMap<&'static str, usize>> = OnceLock::new();
    let ranks = RANKS.get_or_init(|| DIRECT_ORDER.iter().enumerate().map(|(rank, name)| (*name, rank)).collect());
    ranks.get(name).copied().unwrap_or(DIRECT_ORDER.len())
}

/// Where a new cell of the ten goes in `out`: among the cells of the ten that `out` begins with, after the last of them that comes before it, and first when there is none (so before
/// every other cell).
fn place_among_the_ten(out: &[(&CellName, &Cell)], name: &str) -> usize {
    let rank = first_ten_rank(name).unwrap_or(FIRST_TEN.len());
    let mut at = 0usize;
    for (i, (held, _)) in out.iter().enumerate() {
        let Some(held) = first_ten_rank(held.as_str()) else { break };
        if held < rank {
            at = i.saturating_add(1);
        }
    }
    at
}

impl Deref for Cells {
    type Target = BTreeMap<CellName, Cell>;
    fn deref(&self) -> &BTreeMap<CellName, Cell> {
        &self.map
    }
}

impl DerefMut for Cells {
    fn deref_mut(&mut self) -> &mut BTreeMap<CellName, Cell> {
        &mut self.map
    }
}

impl fmt::Debug for Cells {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.map, f)
    }
}

/// The cells, whatever order they were read in: see [the module](self).
impl PartialEq for Cells {
    fn eq(&self, other: &Cells) -> bool {
        self.map == other.map
    }
}

impl PartialEq<BTreeMap<CellName, Cell>> for Cells {
    fn eq(&self, other: &BTreeMap<CellName, Cell>) -> bool {
        &self.map == other
    }
}

impl PartialEq<Cells> for BTreeMap<CellName, Cell> {
    fn eq(&self, other: &Cells) -> bool {
        self == &other.map
    }
}

/// The map without the order: for what takes cells by name only.
impl From<Cells> for BTreeMap<CellName, Cell> {
    fn from(cells: Cells) -> BTreeMap<CellName, Cell> {
        cells.map
    }
}

impl From<BTreeMap<CellName, Cell>> for Cells {
    fn from(map: BTreeMap<CellName, Cell>) -> Cells {
        Cells { map, read: None }
    }
}

impl FromIterator<(CellName, Cell)> for Cells {
    fn from_iter<I: IntoIterator<Item = (CellName, Cell)>>(cells: I) -> Cells {
        cells_of(cells)
    }
}

impl Extend<(CellName, Cell)> for Cells {
    fn extend<I: IntoIterator<Item = (CellName, Cell)>>(&mut self, cells: I) {
        self.map.extend(cells);
    }
}

impl<'a> IntoIterator for &'a Cells {
    type Item = (&'a CellName, &'a Cell);
    type IntoIter = btree_map::Iter<'a, CellName, Cell>;
    fn into_iter(self) -> Self::IntoIter {
        self.map.iter()
    }
}

impl<'a> IntoIterator for &'a mut Cells {
    type Item = (&'a CellName, &'a mut Cell);
    type IntoIter = btree_map::IterMut<'a, CellName, Cell>;
    fn into_iter(self) -> Self::IntoIter {
        self.map.iter_mut()
    }
}

impl IntoIterator for Cells {
    type Item = (CellName, Cell);
    type IntoIter = btree_map::IntoIter<CellName, Cell>;
    fn into_iter(self) -> Self::IntoIter {
        self.map.into_iter()
    }
}
