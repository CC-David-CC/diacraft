//! The orders cells are read in, **each held once** (a place keeps the order its cells were read in, [`diacraft_doc::Cells`]).
//!
//! A file holds few orders and many places that hold each: every row of a path is `X` then `Y`, and every instance of a master holds the same cells. So a reader keeps a table of the
//! orders it has met, and a place that was read in one of them shares its list. The table holds at most [`ORDERS_MOST`] lists, and an order past that is a list of the place's own,
//! charged to the reader's budget as every list is.

use std::borrow::Borrow;
use std::collections::HashSet;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

use diacraft_doc::CellName;

/// Most distinct orders a reader keeps to share.
pub(crate) const ORDERS_MOST: usize = 4_096;

/// A list of the table, found by the slice of names it holds.
struct Held(Arc<Vec<CellName>>);

impl Borrow<[CellName]> for Held {
    fn borrow(&self) -> &[CellName] {
        &self.0
    }
}

impl Hash for Held {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.as_slice().hash(state);
    }
}

impl PartialEq for Held {
    fn eq(&self, other: &Held) -> bool {
        self.0 == other.0
    }
}

impl Eq for Held {}

/// The orders one reader has met.
#[derive(Default)]
pub(crate) struct Orders(HashSet<Held>);

impl Orders {
    /// The list of the table that holds `order`, if there is one.
    pub(crate) fn find(&self, order: &[CellName]) -> Option<Arc<Vec<CellName>>> {
        self.0.get(order).map(|held| Arc::clone(&held.0))
    }

    /// Whether the table takes another list.
    pub(crate) fn has_room(&self) -> bool {
        self.0.len() < ORDERS_MOST
    }

    /// Puts `list` in the table, which has room for it ([`Orders::has_room`]).
    pub(crate) fn keep(&mut self, list: &Arc<Vec<CellName>>) {
        if self.has_room() {
            self.0.insert(Held(Arc::clone(list)));
        }
    }
}
