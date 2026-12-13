//! The Inventory report's own rules: what a shape's kind is, which
//! shapes count, where the shapes with no master's name go and the order of the rows. The walk is the nine's (`scan.rs`, [`super::scan::walk_page`]),
//! and the table and the file are theirs (`table.rs`, `export.rs`); only what a row is differs.
//!
//! **Each rule is one function**, so that the answer of the census about the reference's own Inventory report changes one place. The owner ruled
//! option (a) of each question of part E (Q-INV-KIND, Q-INV-COUNT, Q-INV-NOMASTER, 2026-12-10); what counts and where the shapes with no master go
//! still follow the reference where the census reads it otherwise:
//!
//! * [`kind_name`]: a shape's kind is the `Name` of its master, else its `NameU`, as plain text; none for a shape with no master, a master the
//!   drawing does not hold, or a master whose two names are empty.
//! * [`counts`]: every shape the walk reads counts, members of a group too, but a part of a master's instance.
//! * [`NO_MASTER_NAME`] and [`Tally::rows`]: the shapes with no master's name share one row, with an empty name, after the others.
//! * [`name_order`]: the names from A to Z by their lowercase forms, then by their exact text; a digit is a character.
//!
//! A tally counts by the master's `ID` while the walk reads (no name is copied for each shape) and turns the masters into names once, at the end; masters
//! of one name share a row. It holds at most one entry for each shape read, so the walk's cap bounds it.

use std::cmp::Ordering;
use std::collections::HashMap;

use diacraft_doc::{Document, Shape};

use super::scan::plain_whole;

/// The words of the Master Name cell of the row of the shapes with no master's name: empty.
pub const NO_MASTER_NAME: &str = "";

/// The kind of a shape whose `Master` is `master`: the `Name` of that master of `doc`, else its `NameU`, as plain text (`plain_whole`), or `None`
/// (no master's name) when there is no `Master`, when the drawing holds no master of that `ID`, or when both names are empty.
pub fn kind_name(doc: &Document, master: Option<u32>) -> Option<String> {
    let found = doc.master(master?)?;
    [found.name.as_deref(), found.name_u.as_deref()].into_iter().flatten().map(plain_whole).find(|name| !name.is_empty())
}

/// Whether `shape`, which the walk read, counts: every shape does, top-level shapes and members alike, **but a part of a master's instance**,
/// a shape with `MasterShape` and no `Master`, which stands for a shape of its instance's master (the instance counts once, by its master's name). The
/// walk still goes into such a shape's members, each judged by this rule. Report tables and deleted-member markers are the walk's to pass over, and
/// layers are not looked at.
pub fn counts(shape: &Shape) -> bool {
    shape.master.is_some() || shape.master_shape.is_none()
}

/// The order of two masters' names: by their lowercase forms, each character's Unicode lowercase, and when those are the same, by their exact
/// text, character by character. Names are not read as numbers: "16-Point Star" comes before "5-Point Star".
pub fn name_order(a: &str, b: &str) -> Ordering {
    a.chars().flat_map(char::to_lowercase).cmp(b.chars().flat_map(char::to_lowercase)).then_with(|| a.cmp(b))
}

/// The shapes of a page counted by kind.
#[derive(Clone, Debug, Default)]
pub struct Tally {
    /// How many counted shapes name each master `ID` (a master the drawing does not hold included).
    by_master: HashMap<u32, usize>,
    /// How many counted shapes have no `Master`.
    no_master: usize,
    /// How many shapes were counted in all.
    counted: usize,
}

impl Tally {
    /// Counts `shape`, which [`counts`] let through.
    pub fn add(&mut self, shape: &Shape) {
        self.counted = self.counted.saturating_add(1);
        match shape.master {
            Some(id) => {
                let n = self.by_master.entry(id).or_insert(0);
                *n = n.saturating_add(1);
            }
            None => self.no_master = self.no_master.saturating_add(1),
        }
    }

    /// How many shapes were counted.
    pub fn counted(&self) -> usize {
        self.counted
    }

    /// The rows: each master's name with how many shapes are of it, in [`name_order`], masters of one name in one row, and last the row of the
    /// shapes with no master's name, when there are any. Every row, all of them: a caller keeps as many as its cap lets it.
    pub fn rows(&self, doc: &Document) -> Vec<(String, usize)> {
        let mut by_name: HashMap<String, usize> = HashMap::new();
        let mut nameless = self.no_master;
        for (&id, &n) in &self.by_master {
            match kind_name(doc, Some(id)) {
                Some(name) => {
                    let held = by_name.entry(name).or_insert(0);
                    *held = held.saturating_add(n);
                }
                None => nameless = nameless.saturating_add(n),
            }
        }
        let mut kinds: Vec<(String, usize)> = by_name.into_iter().collect();
        kinds.sort_unstable_by(|a, b| name_order(&a.0, &b.0));
        if nameless > 0 {
            kinds.push((NO_MASTER_NAME.to_owned(), nameless));
        }
        kinds
    }
}

/// The note of a run that keeps fewer rows than there are kinds.
pub fn kinds_note(kept: usize) -> String {
    format!("More than {kept} kinds of shape are on the page: the report keeps the first {kept}.")
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use diacraft_doc::Master;

    use super::*;

    fn order(names: &[&str]) -> Vec<String> {
        let mut v: Vec<String> = names.iter().map(|s| (*s).to_owned()).collect();
        v.sort_by(|a, b| name_order(a, b));
        v
    }

    #[test]
    fn names_go_from_a_to_z_by_their_lowercase_then_by_their_text() {
        assert_eq!(
            order(&["5-Point Star", "rectangle", "Rectangle", "16-Point Star", "24-Point Star"]),
            ["16-Point Star", "24-Point Star", "5-Point Star", "Rectangle", "rectangle"]
        );
        assert_eq!(name_order("Ab", "ab"), Ordering::Less, "an upper-case letter's code is lower");
        assert_eq!(name_order("abc", "ABD"), Ordering::Less, "the lowercase forms decide first");
        assert_eq!(name_order("", "a"), Ordering::Less);
        assert_eq!(name_order("Éclair", "éclair"), Ordering::Less);
        assert_eq!(name_order("x", "x"), Ordering::Equal);
    }

    #[test]
    fn a_kind_is_the_masters_name_else_its_universal_name_and_none_for_no_name() {
        let mut doc: Document = crate::snap::blank_drawing();
        let named = |id: u32, name: Option<&str>, name_u: Option<&str>| Master {
            id,
            name: name.map(Arc::from),
            name_u: name_u.map(Arc::from),
            ..Master::default()
        };
        for m in [
            named(1, Some(" Pump\n"), Some("PumpU")),
            named(2, None, Some("Valve")),
            named(3, Some(" \t"), Some("Tee")),
            named(4, Some("\u{1}"), Some("  ")),
            named(5, None, None),
        ] {
            doc.add_master(m).unwrap();
        }
        assert_eq!(kind_name(&doc, Some(1)).as_deref(), Some("Pump"), "plain text, trimmed");
        assert_eq!(kind_name(&doc, Some(2)).as_deref(), Some("Valve"));
        assert_eq!(kind_name(&doc, Some(3)).as_deref(), Some("Tee"), "a blank Name gives way to NameU");
        assert_eq!(kind_name(&doc, Some(4)), None);
        assert_eq!(kind_name(&doc, Some(5)), None);
        assert_eq!(kind_name(&doc, Some(9)), None, "no master of that ID");
        assert_eq!(kind_name(&doc, None), None);
    }

    #[test]
    fn a_part_of_an_instance_does_not_count_and_everything_else_does() {
        let plain = Shape::new(1);
        let instance = Shape { master: Some(3), master_shape: Some(1), ..Shape::new(2) };
        let part = Shape { master_shape: Some(1), ..Shape::new(3) };
        assert!(counts(&plain));
        assert!(counts(&instance), "Master wins over MasterShape");
        assert!(!counts(&part));
    }

    #[test]
    fn a_tally_merges_masters_of_one_name_and_puts_the_nameless_last() {
        let mut doc: Document = crate::snap::blank_drawing();
        for (id, name) in [(1, "Rectangle"), (2, "Rectangle"), (3, "circle"), (4, "")] {
            doc.add_master(Master { id, name: Some(Arc::from(name)), ..Master::default() }).unwrap();
        }
        let mut tally = Tally::default();
        for master in [Some(1), Some(2), Some(2), Some(3), Some(4), Some(77), None] {
            tally.add(&Shape { master, ..Shape::new(1) });
        }
        assert_eq!(tally.counted(), 7);
        assert_eq!(tally.rows(&doc), [("circle".to_owned(), 1), ("Rectangle".to_owned(), 3), (String::new(), 3)]);
        assert!(Tally::default().rows(&doc).is_empty());
    }
}
