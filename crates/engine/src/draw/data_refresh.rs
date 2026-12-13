//! What a refresh of linked data writes to a drawing (part E): the new rows of a data set, the shapes in conflict,
//! the fields of the linked shapes and Autolink After Refresh; and what resolving a conflict does. What the rows of a file are to the rows a set holds is
//! [`crate::data_refresh`], and writing the fields [`super::data_linking`].

use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

use diacraft_doc::Document;
use diacraft_doc::data_sets::{Conflict, ConflictKind, DataSet, DataSetError};

use super::Problem;
use super::data_linking::{self, Decorated, Linked};
use crate::data_refresh::Matched;

fn data_set(doc: &Document, set: u32) -> Result<Arc<DataSet>, Problem> {
    doc.data_sets.get(set).cloned().ok_or_else(|| Problem::bad(DataSetError::NoSuchSet(set).to_string()))
}

fn data_set_mut(doc: &mut Document, set: u32) -> Result<&mut DataSet, Problem> {
    Arc::make_mut(&mut doc.data_sets).get_mut(set).ok_or_else(|| Problem::bad(DataSetError::NoSuchSet(set).to_string()))
}

/// What a refresh did to one data set.
#[derive(Debug, Default)]
pub(crate) struct Refreshed {
    /// How many rows came, and how many went.
    pub added: Vec<u32>,
    pub removed: usize,
    /// How many linked shapes took a value.
    pub updated: usize,
    /// How many shapes are in conflict now.
    pub conflicts: usize,
}

/// Puts the rows `matched` in data set `set_id`, which was read at `time`, and brings the linked shapes to them.
///
/// A shape whose row is gone loses its link and is listed as a conflict, as one a refresh before left so is until it is resolved. A shape whose row has the key of another keeps its link
/// and its values, and is listed too: the rows cannot be told apart. Every other linked shape takes its row's values.
pub(crate) fn apply(doc: &mut Document, set_id: u32, matched: Matched, time: Option<Arc<str>>) -> Result<Refreshed, Problem> {
    let before = data_set(doc, set_id)?;
    // A shape whose row is gone stays listed until it is resolved.
    let mut conflicts: BTreeMap<(u32, u32), Conflict> =
        before.conflicts().iter().filter(|c| c.kind == ConflictKind::RowDeleted).map(|c| ((c.page, c.shape), *c)).collect();
    let data = data_set_mut(doc, set_id)?;
    let gone = data.replace_rows(matched.rows).map_err(|e| Problem::failed(e.to_string()))?;
    for link in gone {
        let conflict = Conflict { row: link.row, page: link.page, shape: link.shape, kind: ConflictKind::RowDeleted };
        conflicts.insert((link.page, link.shape), conflict);
    }
    link_returned_rows(data, &conflicts);
    let mut to_write: BTreeMap<u32, Vec<(u32, u32)>> = BTreeMap::new();
    for link in data.links() {
        if matched.repeated.contains(&link.row) {
            let conflict = Conflict { row: link.row, page: link.page, shape: link.shape, kind: ConflictKind::RowRepeated };
            conflicts.insert((link.page, link.shape), conflict);
        } else {
            conflicts.remove(&(link.page, link.shape));
            to_write.entry(link.page).or_default().push((link.shape, link.row));
        }
    }
    let mut done = Refreshed { added: matched.added, removed: matched.removed, conflicts: conflicts.len(), ..Refreshed::default() };
    data.set_conflicts(conflicts.into_values().collect());
    data.settings_mut().time_refreshed = time;
    for (page, pairs) in to_write {
        let written = data_linking::refresh_fields(doc, page, set_id, &pairs)?;
        done.updated = done.updated.saturating_add(written.updated);
    }
    Ok(done)
}

/// Links a shape listed for a row that is there again back to it, which ends its conflict. Only a set keyed by row order can give an id again: its n-th row is row n. A saved file
/// says nothing of why a shape is in conflict but its row, so a conflict of a row that is there would be read back as the other kind.
fn link_returned_rows(data: &mut DataSet, conflicts: &BTreeMap<(u32, u32), Conflict>) {
    for conflict in conflicts.values() {
        if data.row_of_shape(conflict.page, conflict.shape).is_none() && data.row(conflict.row).is_some() {
            // A row that links all the shapes it may takes no more: the shape stays in conflict.
            let _ = data.link(conflict.row, conflict.page, conflict.shape);
        }
    }
}

/// What Autolink After Refresh linked.
#[derive(Debug, Default)]
pub(crate) struct Autolinked {
    pub linked: Vec<u32>,
    pub decorated: Decorated,
}

/// Links the rows `rows`, which a refresh added to data set `set_id`, to the shapes of page `page` that match them by the pairs of the set's last Link Data run, and that have no row
/// of the set and no conflict. A set with no such pairs links nothing. New `ID`s of data graphics are above `above`.
///
/// **Provisional (census ask 5):** what the reference links on a later refresh is not read.
pub(crate) fn autolink(doc: &mut Document, set_id: u32, page: u32, rows: &[u32], above: u32) -> Result<Autolinked, Problem> {
    let set = data_set(doc, set_id)?;
    if rows.is_empty() || set.link_rules().is_empty() {
        return Ok(Autolinked::default());
    }
    let among: HashSet<u32> = rows.iter().copied().collect();
    let found = data_linking::matching(doc, page, set_id, set.link_rules(), None, false, Some(&among))?;
    let conflicted: HashSet<u32> = set.conflicts().iter().filter(|c| c.page == page).map(|c| c.shape).collect();
    let pairs: Vec<(u32, u32)> =
        found.pairs.into_iter().filter(|&(shape, _)| !conflicted.contains(&shape) && set.row_of_shape(page, shape).is_none()).collect();
    let linked = data_linking::link(doc, page, set_id, &pairs)?;
    let decorated = data_linking::graphics_after_link(doc, page, set_id, &linked, above, Linked::ByHand)?;
    Ok(Autolinked { linked, decorated })
}

/// Keep Shape: the shapes `at` `(page, shape)` keep their fields and values, no longer linked, and their conflicts end.
pub(crate) fn keep(doc: &mut Document, set_id: u32, at: &[(u32, u32)]) -> Result<(), Problem> {
    data_linking::release_fields(doc, set_id, at)?;
    data_linking::end_conflicts(data_set_mut(doc, set_id)?, at);
    Ok(())
}

/// Ignore All Conflicts: the links of the shapes `at` go, with the values left in them, and their conflicts end. The rows stay.
pub(crate) fn ignore(doc: &mut Document, set_id: u32, at: &[(u32, u32)]) -> Result<(), Problem> {
    data_linking::unlink(doc, set_id, at)?;
    data_linking::end_conflicts(data_set_mut(doc, set_id)?, at);
    Ok(())
}
