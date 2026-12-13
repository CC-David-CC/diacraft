//! A refresh of linked data (part E): what the rows a file holds now are to the rows a data set holds,
//! and what a session remembers of the files it may read. The commands are `cmd/data_refresh.rs`, the writes to the drawing [`crate::draw::data_refresh`], and the file
//! is read by [`crate::data_import::reread`].

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;

use diacraft_doc::data_sets::{Cell, DataSet, DataSetError, Key, KeyValue, Row};

/// Most files a session remembers as ones it may read. Past it a file is asked for again, which is safe.
const MAX_TRUSTED_FILES: usize = 4_096;

/// Most data sets whose last try a session remembers, over all the drawings it has had.
const MAX_TRIES: usize = 4_096;

/// What a session remembers about the files of data sets. It is no part of a drawing: nothing of it is saved, and Undo changes none of it.
#[derive(Debug, Default)]
pub(crate) struct FileMemory {
    /// The paths the person picked in this session (an import, Change Data Source) or said to read.
    trusted: HashSet<Box<str>>,
    /// When a data set was last read or failed to be read, in seconds since 1970, by the drawing and the data set: one that failed is not due again at once.
    tries: HashMap<(u64, u32), i64>,
}

impl FileMemory {
    /// Notes that the person said this file may be read for the rest of the session.
    pub(crate) fn trust(&mut self, path: &str) {
        if self.trusted.len() < MAX_TRUSTED_FILES {
            self.trusted.insert(Box::from(path));
        }
    }

    /// Whether the file at `path` may be read without asking.
    pub(crate) fn trusts(&self, path: &str) -> bool {
        self.trusted.contains(path)
    }

    pub(crate) fn note_try(&mut self, drawing: u64, set: u32, now: i64) {
        if self.tries.len() >= MAX_TRIES && !self.tries.contains_key(&(drawing, set)) {
            self.tries.clear();
        }
        self.tries.insert((drawing, set), now);
    }

    pub(crate) fn last_try(&self, drawing: u64, set: u32) -> Option<i64> {
        self.tries.get(&(drawing, set)).copied()
    }
}

/// Seconds since 1970 of a time as a data set keeps it, `YYYY-MM-DDThh:mm:ss` in UTC; `None` for anything else.
pub(crate) fn seconds_of(time: &str) -> Option<i64> {
    let at: jiff::civil::DateTime = time.parse().ok()?;
    Some(at.duration_since(jiff::civil::DateTime::constant(1970, 1, 1, 0, 0, 0, 0)).as_secs())
}

/// Whether a data set that refreshes every `minutes` is due at `now`, when it was last read or tried at `last`. 0 minutes is never due, one never read is due at once.
pub(crate) fn is_due(minutes: u32, last: Option<i64>, now: i64) -> bool {
    if minutes == 0 {
        return false;
    }
    last.is_none_or(|last| now.saturating_sub(last) >= i64::from(minutes).saturating_mul(60))
}

/// A row's value in a key column from the text `rows_left_out` keeps: a blank cell is kept as the empty text.
fn left_out_value(set: &DataSet, identity: &str, text: &str) -> KeyValue {
    let cell: Cell = (!text.is_empty()).then(|| Box::from(text));
    set.column(identity).map_or(KeyValue::Blank, |column| KeyValue::of(column.kind, &cell))
}

/// Whether each of `rows`, the data rows of a file in the order of the set's columns, was left out at import: by its key values, or by its place for a set keyed by row
/// order. A row the file did not have then is kept.
pub(crate) fn left_out(set: &DataSet, entries: &[Vec<Arc<str>>], rows: &[Vec<Cell>]) -> Vec<bool> {
    if entries.is_empty() {
        return vec![false; rows.len()];
    }
    match set.key() {
        Key::RowOrder => {
            let places: HashSet<usize> = entries.iter().filter_map(|e| e.first()?.parse().ok()).collect();
            (1..=rows.len()).map(|place| places.contains(&place)).collect()
        }
        Key::Columns(named) => {
            let gone: HashSet<Vec<KeyValue>> = entries
                .iter()
                .filter(|entry| entry.len() == named.len())
                .map(|entry| named.iter().zip(entry).map(|(identity, text)| left_out_value(set, identity, text)).collect())
                .collect();
            rows.iter().map(|row| set.key_values(row).is_some_and(|key| gone.contains(&key))).collect()
        }
    }
}

/// The first column of the set's key that the file no longer has, if there is one.
///
/// **A refresh of such a set changes nothing and says so** (owner's question: the census first, and this meanwhile): without the column no row could be told apart, and every
/// link would be lost.
pub(crate) fn missing_key_column<'a>(set: &'a DataSet, gone: &[Arc<str>]) -> Option<&'a str> {
    let Key::Columns(named) = set.key() else { return None };
    named.iter().find(|identity| gone.contains(identity)).map(|identity| &**identity)
}

/// The rows a refresh gives a data set.
#[derive(Debug)]
pub(crate) struct Matched {
    /// The new rows, in the order of the file, each with its id.
    pub rows: Vec<Row>,
    /// The ids of the rows that match none the set had.
    pub added: Vec<u32>,
    /// How many rows of the set matched none of the file's.
    pub removed: usize,
    /// The rows whose key another row has too, which a shape linked to one cannot tell from the other.
    pub repeated: HashSet<u32>,
}

/// What the rows `new` of the file, each with one value for each column, are to the rows of the set.
///
/// With row order, the n-th row is row id n. With key columns, a row whose key values equal an old row's keeps that row's id, the first old row of a key going to the first new row of
/// it, and the others get the next ids. **A row id is never given again** to a row of a key set.
pub(crate) fn match_rows(set: &DataSet, new: Vec<Vec<Cell>>) -> Result<Matched, DataSetError> {
    match set.key() {
        Key::RowOrder => by_place(set, new),
        Key::Columns(_) => by_key(set, new),
    }
}

fn by_place(set: &DataSet, new: Vec<Vec<Cell>>) -> Result<Matched, DataSetError> {
    let old: HashSet<u32> = set.rows().iter().map(|r| r.id).collect();
    let mut rows = Vec::with_capacity(new.len());
    let mut added = Vec::new();
    let mut kept = 0_usize;
    for (place, values) in new.into_iter().enumerate() {
        let id = u32::try_from(place).ok().and_then(|p| p.checked_add(1)).ok_or(DataSetError::IdsExhausted)?;
        if old.contains(&id) {
            kept = kept.saturating_add(1);
        } else {
            added.push(id);
        }
        rows.push(Row { id, values: values.into_boxed_slice() });
    }
    Ok(Matched { rows, added, removed: old.len().saturating_sub(kept), repeated: HashSet::new() })
}

fn by_key(set: &DataSet, new: Vec<Vec<Cell>>) -> Result<Matched, DataSetError> {
    let mut old: HashMap<Vec<KeyValue>, VecDeque<u32>> = HashMap::with_capacity(set.rows().len());
    for row in set.rows().iter() {
        old.entry(set.key_values(&row.values).unwrap_or_default()).or_default().push_back(row.id);
    }
    let mut next = set.next_row_id();
    let mut rows = Vec::with_capacity(new.len());
    let mut added = Vec::new();
    let mut kept = 0_usize;
    // The ids that have each key among the new rows.
    let mut of_key: HashMap<Vec<KeyValue>, Vec<u32>> = HashMap::with_capacity(new.len());
    for values in new {
        let key = set.key_values(&values).unwrap_or_default();
        let id = match old.get_mut(&key).and_then(VecDeque::pop_front) {
            Some(id) => {
                kept = kept.saturating_add(1);
                id
            }
            None => {
                let id = next;
                next = next.checked_add(1).ok_or(DataSetError::IdsExhausted)?;
                added.push(id);
                id
            }
        };
        of_key.entry(key).or_default().push(id);
        rows.push(Row { id, values: values.into_boxed_slice() });
    }
    let repeated = of_key.into_values().filter(|ids| ids.len() > 1).flatten().collect();
    Ok(Matched { rows, added, removed: set.rows().len().saturating_sub(kept), repeated })
}

/// The rows of a data set that have each key, worked out once for a list of many shapes in conflict: the key of a row is read once, whatever the number of the conflicts, of which a file may
/// hold many thousands.
#[derive(Debug, Default)]
pub(crate) struct RowsByKey {
    /// Where each row's group is in `groups`, by the row's id.
    group_of: HashMap<u32, usize>,
    groups: Vec<Vec<u32>>,
}

impl RowsByKey {
    /// The rows of `set` by their keys; nothing for a set keyed by row order, whose rows are told apart by their place.
    pub(crate) fn of(set: &DataSet) -> RowsByKey {
        let mut made = RowsByKey::default();
        let mut places: HashMap<Vec<KeyValue>, usize> = HashMap::new();
        for row in set.rows().iter() {
            let Some(key) = set.key_values(&row.values) else { return RowsByKey::default() };
            let at = *places.entry(key).or_insert(made.groups.len());
            match made.groups.get_mut(at) {
                Some(group) => group.push(row.id),
                None => made.groups.push(vec![row.id]),
            }
            made.group_of.insert(row.id, at);
        }
        made
    }

    /// The rows with the key of row `row`, which [`same_key`] gives for one row: none when the set has no such row.
    pub(crate) fn like(&self, row: u32) -> &[u32] {
        self.group_of.get(&row).and_then(|at| self.groups.get(*at)).map_or(&[], Vec::as_slice)
    }
}

/// The rows of the set whose key values are those of row `row`, which are the rows a shape in conflict could be linked to: none when the set has no such row, or is
/// keyed by row order.
pub(crate) fn same_key(set: &DataSet, row: u32) -> Vec<u32> {
    let Some(wanted) = set.row(row).and_then(|r| set.key_values(&r.values)) else { return Vec::new() };
    set.rows().iter().filter(|r| set.key_values(&r.values).as_ref() == Some(&wanted)).map(|r| r.id).collect()
}

#[cfg(kani)]
mod kani_proofs {
    //! Kani harness of when a data set is due for a refresh by the clock: [`is_due`], for every interval, last time and time now.
    //!
    //! **Not proved here** (out of Kani's reach, or holding by reading): [`match_rows`] through `by_place` and `by_key`, which keep their rows in a `HashSet` and a `HashMap`
    //! of `VecDeque`s. By reading, a new row id comes from `checked_add` (refused, never wrapped), and the kept, added and removed counts add up because each new row is either
    //! kept or added, once.

    use super::is_due;

    /// [`is_due`] for **every** interval, last time and time now: it never overflows or panics; 0 minutes is never due; a set never read is due at once; otherwise it is due
    /// exactly when at least the interval has passed, the time passed taken as an exact number (so a clock set back is never due, and no difference is cut short); and a set
    /// due at one time is due at every later time.
    #[kani::proof]
    fn a_set_is_due_exactly_when_its_minutes_have_passed_since_its_last_read() {
        let minutes: u32 = kani::any();
        let last: Option<i64> = kani::any();
        let now: i64 = kani::any();
        let due = is_due(minutes, last, now);
        // The interval in seconds, exactly: a u32 of minutes times 60 is below 2^38.
        let interval = i128::from(minutes) * 60;
        if minutes == 0 {
            assert!(!due);
        } else if let Some(at) = last {
            let passed = i128::from(now) - i128::from(at);
            assert_eq!(due, passed >= interval);
        } else {
            assert!(due);
        }
        let later: i64 = kani::any();
        kani::assume(later >= now);
        if due {
            assert!(is_due(minutes, last, later));
        }
        kani::cover!(due & last.is_some(), "due after its interval");
        kani::cover!(!due & (minutes > 0) & last.is_some(), "not due yet");
        kani::cover!(last.is_some_and(|at| now < at) & (minutes > 0), "a clock set back");
        kani::cover!(last.is_some_and(|at| now.checked_sub(at).is_none()) & due, "a difference past i64 that is due");
        kani::cover!((minutes == u32::MAX) & due & last.is_some(), "the longest interval, passed");
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    #[test]
    fn a_set_is_due_after_its_minutes_and_never_when_it_has_none() {
        assert!(!is_due(0, None, 1_000));
        assert!(is_due(1, None, 1_000));
        assert!(!is_due(1, Some(1_000), 1_059));
        assert!(is_due(1, Some(1_000), 1_060));
        // A clock set back does not make it due.
        assert!(!is_due(1, Some(1_000), 0));
        assert!(!is_due(u32::MAX, Some(0), 1_000));
        assert!(!is_due(u32::MAX, Some(i64::MAX), i64::MIN));
    }

    #[test]
    fn a_time_is_read_as_the_seconds_it_was_written_from() {
        assert_eq!(seconds_of("1970-01-01T00:00:00"), Some(0));
        assert_eq!(seconds_of("1970-01-02T00:00:01"), Some(86_401));
        assert_eq!(seconds_of("soon"), None);
        assert_eq!(seconds_of(""), None);
    }

    #[test]
    fn the_session_forgets_its_tries_when_it_has_too_many_of_them() {
        let mut memory = FileMemory::default();
        for set in 0..u32::try_from(MAX_TRIES).unwrap() {
            memory.note_try(1, set, 5);
        }
        assert_eq!(memory.last_try(1, 0), Some(5));
        memory.note_try(2, 1, 9);
        assert_eq!(memory.last_try(1, 0), None);
        assert_eq!(memory.last_try(2, 1), Some(9));
    }
}
