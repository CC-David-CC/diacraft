//! Which row of a shape each field of a shape data set is in (the rules are said in [`super`]).
//!
//! A set names the row of each of its fields, and two sets of one file can name one row for two fields: the reference application numbers its rows (`Row_1`, `Row_2`), so it is the usual case.
//! A set's field is in the row the shape's record says the set put it in. Without a record it is in the row of its own name when that row has its label. A field that is in no row of the shape is
//! given a new one, under its own name or, when that is used, the first of `<name>_2`, `<name>_3` and so on that is free, as a new field of a shape is named.

use std::collections::{BTreeMap, HashMap, HashSet};

use diacraft_doc::ShapeDataSet;

use super::super::shapedata::{Field, MAX_NAME_CHARS, MAX_TEXT_CHARS, free_name, name_of, writable};
use super::{clean, field_of};

/// The longest record that is read or written, in bytes.
pub(super) const MAX_RECORD_BYTES: usize = 256 * 1024;

/// What a shape records of the rows its sets gave it: a set's name, the row name of a field in the set, and the shape's row that field is in. Its text is a JSON object of objects.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Record(BTreeMap<String, BTreeMap<String, String>>);

impl Record {
    /// The record a text holds; a text that is none is an empty record.
    pub(super) fn read(text: &str) -> Record {
        serde_json::from_str(text).map(Record).unwrap_or_default()
    }

    /// The record as text, `None` for an empty one and for one past [`MAX_RECORD_BYTES`] (the labels say where the fields are then).
    pub(super) fn text(&self) -> Option<String> {
        if self.0.is_empty() {
            return None;
        }
        serde_json::to_string(&self.0).ok().filter(|text| text.len() <= MAX_RECORD_BYTES)
    }

    pub(super) fn has(&self, set: &str) -> bool {
        self.0.contains_key(set)
    }

    fn row_of(&self, given: &Given) -> Option<&str> {
        self.0.get(&given.set)?.get(&given.row).map(String::as_str)
    }

    /// Records the rows of the set's fields, in place of what it said of the set; none for a set with no field.
    pub(super) fn put(&mut self, set: &str, places: BTreeMap<String, String>) {
        if places.is_empty() {
            self.0.remove(set);
        } else {
            self.0.insert(set.to_owned(), places);
        }
    }

    pub(super) fn remove(&mut self, set: &str) {
        self.0.remove(set);
    }

    pub(super) fn rename(&mut self, from: &str, to: &str) {
        if let Some(places) = self.0.remove(from) {
            self.0.insert(to.to_owned(), places);
        }
    }

    /// Leaves out the sets `names` does not list and the rows `known` (lower case) does not hold.
    pub(super) fn keep(&mut self, names: &[String], known: &HashSet<String>) {
        self.0.retain(|set, places| {
            places.retain(|_, row| known.contains(&row.to_lowercase()));
            !places.is_empty() && names.contains(set)
        });
    }
}

/// A field of a set, as it goes on a shape.
pub(super) struct Given {
    /// The set's name.
    pub(super) set: String,
    /// The field's row name in the set.
    pub(super) row: String,
    /// The name of the row it makes on a shape: the set's when a formula can use it, else one made of it or of the label.
    pub(super) name: String,
    /// The label it has on a shape: the set's, or the name for a field with none.
    pub(super) label: String,
    pub(super) field: Field,
}

impl Given {
    /// The names a row this field is in can have, in lower case: its own, and the one the record says.
    pub(super) fn row_names(&self, record: &Record) -> Vec<String> {
        [Some(self.row.as_str()), Some(self.name.as_str()), record.row_of(self)].into_iter().flatten().map(str::to_lowercase).collect()
    }

    /// Whether the shape's field has this field's label, in any case. A field with no label shows its row name.
    fn is_labelled(&self, field: &Field) -> bool {
        let label = field.label.trim();
        let shown = if label.is_empty() { field.row.as_str() } else { label };
        shown.to_lowercase() == self.label.to_lowercase()
    }
}

/// The fields `set` gives a shape, in its order; of two with one row name, in any case, the first.
pub(super) fn given_by(set: &ShapeDataSet) -> Vec<Given> {
    let mut seen = HashSet::new();
    set.fields
        .iter()
        .filter(|f| seen.insert(f.row.to_lowercase()))
        .map(|f| {
            let field = field_of(f);
            let label = clean(&field.label, MAX_TEXT_CHARS, false).trim().to_owned();
            let cut: String = f.row.chars().take(MAX_NAME_CHARS).collect();
            let name = if writable(&cut) { cut } else { name_of(&cut) };
            let name = [name, name_of(&label)].into_iter().find(|n| !n.is_empty()).unwrap_or_else(|| "Property1".to_owned());
            let label = if label.is_empty() { name.clone() } else { label };
            Given { set: set.name.to_string(), row: f.row.to_string(), name, label, field }
        })
        .collect()
}

/// The fields of a shape, found by their row names in any case.
pub(super) struct Held<'f> {
    by_name: HashMap<String, &'f Field>,
}

impl<'f> Held<'f> {
    pub(super) fn of(fields: &'f [Field]) -> Held<'f> {
        let mut by_name = HashMap::with_capacity(fields.len());
        for field in fields {
            by_name.entry(field.row.to_lowercase()).or_insert(field);
        }
        Held { by_name }
    }

    fn named(&self, name: &str) -> Option<&'f Field> {
        self.by_name.get(&name.to_lowercase()).copied()
    }

    /// The field of the shape that `given` is: the one in the row the record says its set put it in, whatever its label is now, else the one that has its row name and its label.
    pub(super) fn home(&self, record: &Record, given: &Given) -> Option<&'f Field> {
        record
            .row_of(given)
            .and_then(|row| self.named(row))
            .or_else(|| [&given.row, &given.name].into_iter().filter_map(|name| self.named(name)).find(|f| given.is_labelled(f)))
    }
}

/// Where the fields that are applied to a shape go.
pub(super) struct Places {
    /// The shape's row each field goes to, in the order of the fields: `None` until it is given a new one.
    pub(super) of: Vec<Option<String>>,
    /// For each row of the shape that is written over, the place in the list of the field whose cells it takes.
    pub(super) over: HashMap<String, usize>,
}

impl Places {
    fn put(&mut self, n: usize, field: &Field) {
        if let Some(place) = self.of.get_mut(n) {
            *place = Some(field.row.clone());
        }
    }
}

/// The rows of the shape that the fields `given` are in. Two with one label share a row, and the first gives the cells. A field whose row has another label by now is written over it, unless
/// another field given has that row or one of `staying`, the fields of the shape's other sets, has the row and its label: then it gets a row of its own.
pub(super) fn places(held: &Held<'_>, record: &Record, given: &[Given], staying: &[&Given]) -> Places {
    let mut out = Places { of: vec![None; given.len()], over: HashMap::new() };
    let homes: Vec<Option<(&Field, bool)>> = given.iter().map(|g| held.home(record, g).map(|f| (f, g.is_labelled(f)))).collect();
    for (n, home) in homes.iter().enumerate() {
        if let Some((field, true)) = home {
            out.over.entry(field.row.clone()).or_insert(n);
            out.put(n, field);
        }
    }
    if homes.iter().flatten().all(|(_, same)| *same) {
        return out;
    }
    let others: HashSet<&str> = staying.iter().filter_map(|g| held.home(record, g).filter(|f| g.is_labelled(f))).map(|f| f.row.as_str()).collect();
    for (n, home) in homes.iter().enumerate() {
        if let Some((field, false)) = home
            && !others.contains(field.row.as_str())
            && !out.over.contains_key(&field.row)
        {
            out.over.insert(field.row.clone(), n);
            out.put(n, field);
        }
    }
    out
}

/// Gives each field that has no row yet the name of a new one, which `taken` (the names the shape uses, lower case) holds then too. A field whose own name is free has it, the first of two of one
/// name; the others are numbered after that, so no number takes a name that a set gives. Two fields with one name and one label are one row. → the fields that make a row and their names, in order.
pub(super) fn name_new(given: &[Given], of: &mut [Option<String>], taken: &mut HashSet<String>) -> Vec<(usize, String)> {
    let mut firsts: HashMap<(String, String), usize> = HashMap::new();
    let mut made: Vec<(usize, Option<String>)> = Vec::new();
    let mut follows: Vec<(usize, usize)> = Vec::new();
    for (n, g) in given.iter().enumerate().filter(|(n, _)| of.get(*n).is_some_and(Option::is_none)) {
        let at = *firsts.entry((g.name.to_lowercase(), g.label.to_lowercase())).or_insert_with(|| {
            made.push((n, taken.insert(g.name.to_lowercase()).then(|| g.name.clone())));
            made.len() - 1
        });
        follows.push((n, at));
    }
    let named: Vec<(usize, String)> = made
        .into_iter()
        .map(|(n, name)| {
            let name = name.unwrap_or_else(|| {
                let base = given.get(n).map(|g| g.name.as_str()).unwrap_or_default();
                let free = free_name(base, taken);
                taken.insert(free.to_lowercase());
                free
            });
            (n, name)
        })
        .collect();
    for (n, at) in follows {
        if let (Some(place), Some((_, name))) = (of.get_mut(n), named.get(at)) {
            *place = Some(name.clone());
        }
    }
    named
}
