//! The masters a drawing's formulas name by `USE`.
//!
//! A master so named has no `Master` attribute pointing at it: a line or fill pattern, a data graphic's definition, a style master no page draws. So what goes with a page, or with a copy of
//! shapes, is not told by `Master` alone.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Cells, Document, FormulaSlot, Master, Page, ShapeList, Sheet};

/// The longest a name in braces is, in bytes, before it is not read as one: a GUID is 38.
const MAX_BRACED: usize = 64;

/// The names the `USE()` calls of `formula` give: a quoted name (`""` is a quote in it) or a `{GUID}`. They are read from the text, so a formula that does not parse still names its masters.
/// One pass over the text: a name is not searched again for calls.
fn use_names(formula: &str, found: &mut BTreeSet<String>) {
    let bytes = formula.as_bytes();
    let mut at = 0_usize;
    while let Some(next) = bytes.get(at..).and_then(|rest| rest.windows(4).position(|w| w.eq_ignore_ascii_case(b"USE("))) {
        let start = at.saturating_add(next);
        at = start.saturating_add(4);
        if start.checked_sub(1).and_then(|before| bytes.get(before)).is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'_') {
            continue;
        }
        let Some(rest) = formula.get(at..).map(str::trim_start) else { continue };
        let begins = formula.len().saturating_sub(rest.len());
        if let Some(quoted) = rest.strip_prefix('"') {
            let mut name = String::new();
            let mut read = quoted.len();
            let mut chars = quoted.char_indices().peekable();
            while let Some((i, c)) = chars.next() {
                if c == '"' && chars.next_if(|(_, after)| *after == '"').is_none() {
                    read = i.saturating_add(1);
                    break;
                }
                name.push(c);
            }
            found.insert(name);
            at = begins.saturating_add(1).saturating_add(read);
        } else if rest.starts_with('{')
            && let Some(end) = rest.bytes().take(MAX_BRACED).position(|b| b == b'}')
            && let Some(guid) = rest.get(..=end)
        {
            found.insert(guid.to_owned());
            at = begins.saturating_add(guid.len());
        }
    }
}

/// The names the formulas of `sheet` give `USE`: those of its own cells, of its sections' and of their rows'.
pub fn sheet_use_names(sheet: &Sheet, found: &mut BTreeSet<String>) {
    let mut read = |cells: &Cells| {
        for (_, cell) in cells {
            if let FormulaSlot::Local(formula) = &cell.formula {
                use_names(&formula.source, found);
            }
        }
    };
    read(&sheet.cells);
    for section in &sheet.sections {
        read(&section.cells);
        for row in &section.rows {
            read(&row.cells);
        }
    }
}

/// The masters of a drawing by what a `USE` can call them, found **without letter case**. Of two masters with one name, the first is the one the name finds.
pub struct MasterNames<'d> {
    /// By `UniqueID`, in capitals.
    ids: HashMap<String, &'d Arc<Master>>,
    /// By `NameU` as written.
    written: HashMap<&'d str, &'d Arc<Master>>,
    /// By `NameU`, in small letters.
    universal: HashMap<String, &'d Arc<Master>>,
    /// By `Name`, in small letters.
    local: HashMap<String, &'d Arc<Master>>,
}

impl<'d> MasterNames<'d> {
    /// The names of `masters`.
    pub fn of(masters: impl IntoIterator<Item = &'d Arc<Master>>) -> MasterNames<'d> {
        let mut out = MasterNames { ids: HashMap::new(), written: HashMap::new(), universal: HashMap::new(), local: HashMap::new() };
        for master in masters {
            if let Some(id) = &master.unique_id {
                out.ids.entry(id.trim().to_ascii_uppercase()).or_insert(master);
            }
            if let Some(name) = master.name_u.as_deref() {
                out.written.entry(name).or_insert(master);
                out.universal.entry(name.to_lowercase()).or_insert(master);
            }
            if let Some(name) = master.name.as_deref() {
                out.local.entry(name.to_lowercase()).or_insert(master);
            }
        }
        out
    }

    /// The master `used` names: by its `UniqueID` when `used` is in braces; else by its `NameU` as written, then its `NameU` and then its `Name` in any letter case.
    pub fn find(&self, used: &str) -> Option<&'d Arc<Master>> {
        let by_id = || self.ids.get(&used.to_ascii_uppercase()).copied();
        let by_name = || {
            let small = used.to_lowercase();
            self.written.get(used).or_else(|| self.universal.get(&small)).or_else(|| self.local.get(&small)).copied()
        };
        if used.starts_with('{') { by_id().or_else(by_name) } else { by_name().or_else(by_id) }
    }
}

/// The `ID`s of the masters the formulas of `page` name by `USE`: those of its sheet and of its shapes, however deep.
pub(crate) fn named_by_page(doc: &Document, page: &Page) -> HashSet<u32> {
    let mut called = BTreeSet::new();
    sheet_use_names(&page.sheet, &mut called);
    let mut stack: Vec<&ShapeList> = vec![&page.shapes];
    while let Some(shapes) = stack.pop() {
        for shape in shapes.iter() {
            sheet_use_names(&shape.sheet, &mut called);
            if !shape.children.is_empty() {
                stack.push(&shape.children);
            }
        }
    }
    if called.is_empty() {
        return HashSet::new();
    }
    let names = MasterNames::of(doc.masters.iter());
    called.iter().filter_map(|used| names.find(used)).map(|master| master.id).collect()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::sync::Arc;

    use diacraft_doc::Master;

    use super::{MasterNames, use_names};

    fn names(formula: &str) -> Vec<String> {
        let mut found = BTreeSet::new();
        use_names(formula, &mut found);
        found.into_iter().collect()
    }

    #[test]
    fn a_use_names_a_master_by_a_quoted_name_or_a_guid_in_braces() {
        assert_eq!(names(r#"USE("Progress bar")"#), ["Progress bar"]);
        assert_eq!(names(r#"use ( "x" )"#), Vec::<String>::new(), "a call is the word and its bracket");
        assert_eq!(names(r#"Use( "x" )+65281"#), ["x"]);
        assert_eq!(names(r#"USE("a ""b"" c")"#), [r#"a "b" c"#]);
        assert_eq!(names("USE({abcdef01-2345-6789-abcd-ef0123456789})"), ["{abcdef01-2345-6789-abcd-ef0123456789}"]);
        assert_eq!(names(r#"IF(1,USE("a"),USE("b"))"#), ["a", "b"]);
        assert_eq!(names(r#"REUSE("a")+MY_USE("b")+USE(User.c)+USE(1)"#), Vec::<String>::new());
    }

    #[test]
    fn a_formula_that_is_cut_short_or_hostile_is_read_once() {
        assert_eq!(names(r#"USE("no end"#), ["no end"]);
        assert_eq!(names("USE({no end"), Vec::<String>::new());
        assert_eq!(names("USE("), Vec::<String>::new());
        // A name that holds the word is one name.
        assert_eq!(names(r#"USE("USE(""x"")")"#), [r#"USE("x")"#]);
        assert_eq!(names(&"USE({".repeat(10_000)), Vec::<String>::new());
        assert_eq!(names(&format!("USE(\"{}\")", "é".repeat(100))), ["é".repeat(100)]);
    }

    fn master(id: u32, name_u: &str, name: &str, unique_id: Option<&str>) -> Arc<Master> {
        Arc::new(Master {
            id,
            name_u: Some(Arc::from(name_u)),
            name: Some(Arc::from(name)),
            unique_id: unique_id.map(Arc::from),
            ..Master::default()
        })
    }

    #[test]
    fn a_name_finds_a_master_in_any_letter_case_and_a_name_as_written_wins() {
        let held = [
            master(1, "Data Graphic", "Datengrafik", Some("{ABCDEF01-2345-6789-ABCD-EF0123456789}")),
            master(2, "Arrow", "Arrow", None),
            master(3, "arrow", "Pfeil", None),
            master(4, "Éclair", "Éclair", None),
        ];
        let found = MasterNames::of(held.iter());
        let id = |used: &str| found.find(used).map(|m| m.id);
        assert_eq!(id("{abcdef01-2345-6789-abcd-ef0123456789}"), Some(1));
        assert_eq!(id("{ABCDEF01-2345-6789-ABCD-EF0123456789}"), Some(1));
        assert_eq!(id("data graphic"), Some(1));
        assert_eq!(id("DATENGRAFIK"), Some(1), "the local name, when no universal name is it");
        assert_eq!((id("Arrow"), id("arrow"), id("ARROW")), (Some(2), Some(3), Some(2)));
        assert_eq!(id("pfeil"), Some(3));
        assert_eq!(id("éclair"), Some(4));
        assert_eq!((id("{00000000-0000-0000-0000-000000000000}"), id("Nothing"), id("")), (None, None, None));
    }
}
