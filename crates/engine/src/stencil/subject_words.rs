//! The subject words of the built-in stencils (to -6): the words a person types for the kind of shape a stencil holds. Every shape of a
//! stencil is searched by its stencil's words as by its own, so `plumbing` finds the shapes of Plumbing, whose names do not hold the word. The name of a stencil is not searched, and a
//! stencil file a person opens has no words here. They are read by the search alone: no drawing and no stencil file is written with them.
//!
//! The words are in `subject_words.tsv`, one stencil to a line, and nowhere else: not in the master tables and not in the stencil index.

use std::collections::HashMap;
use std::sync::LazyLock;

/// The table: a stencil's id, a tab and its words with commas between them; a line that begins with `#` says what the table is.
const TABLE: &str = include_str!("subject_words.tsv");

/// The lines of the table, in its order: each stencil's id and its words.
fn rows() -> impl Iterator<Item = (&'static str, &'static str)> {
    TABLE.lines().filter(|line| !line.starts_with('#')).filter_map(|line| line.split_once('\t'))
}

/// The words of the stencil `stencil` (a built-in stencil's id, or a bundled one's); none for a stencil the table does not have.
pub(super) fn of(stencil: &str) -> &'static str {
    static WORDS: LazyLock<HashMap<&'static str, &'static str>> = LazyLock::new(|| rows().collect());
    WORDS.get(stencil).copied().unwrap_or("")
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::panic)]

    use std::collections::BTreeSet;

    use super::*;

    /// The words no row holds: they name no subject, or only mark one of DiaCraft's titles.
    const NEVER: [&str; 6] = ["shapes", "shape", "stencil", "diagram", "classic", "3d"];

    /// The stencils with no subject words (census): every one of their shapes is found by its own name and search words alone.
    const WITHOUT_WORDS: [&str; 1] = ["arrows"];

    /// Every stencil DiaCraft ships, made in code or bundled as a file, has one line, and no line is another's. A stencil added without words fails here.
    /// Arrow Shapes alone has no line: census read its shapes carrying no subject words.
    #[test]
    fn every_stencil_diacraft_ships_has_one_line_and_no_line_is_another_stencils() {
        let shipped: Vec<&str> = crate::stencil::registered()
            .iter()
            .map(|s| s.id)
            .chain(crate::stencil::bundled_rows::rows().iter().map(|row| row.id))
            .filter(|id| !WITHOUT_WORDS.contains(id))
            .collect();
        let listed: Vec<&str> = rows().map(|(id, _)| id).collect();
        let without: Vec<&&str> = shipped.iter().filter(|id| !listed.contains(id)).collect();
        assert!(without.is_empty(), "stencils with no subject words: {without:?}");
        let unknown: Vec<&&str> = listed.iter().filter(|id| !shipped.contains(id)).collect();
        assert!(unknown.is_empty(), "lines for stencils DiaCraft does not ship: {unknown:?}");
        let mut seen = BTreeSet::new();
        let twice: Vec<&&str> = listed.iter().filter(|id| !seen.insert(**id)).collect();
        assert!(twice.is_empty(), "stencils with two lines: {twice:?}");
        assert!(shipped.iter().all(|id| !of(id).is_empty()));
        for id in WITHOUT_WORDS {
            assert!(!listed.contains(&id), "a stencil without subject words has no line: {id}");
        }
    }

    /// And -3: a line holds one to ten words, each once and in lower case, in at most 100 bytes, and none of the words that name no subject.
    #[test]
    fn a_line_holds_one_to_ten_words_of_its_subject_in_lower_case() {
        let mut wrong = Vec::new();
        let mut count = 0_usize;
        for (id, words) in rows() {
            count += 1;
            let each: Vec<&str> = words.split(", ").collect();
            let different: BTreeSet<&str> = each.iter().copied().collect();
            if !(1..=10).contains(&each.len()) || different.len() != each.len() || words.len() > 100 {
                wrong.push(format!("{id}: {} words in {} bytes: {words}", each.len(), words.len()));
            }
            if words.to_lowercase() != words || each.iter().any(|w| w.is_empty() || w.contains(',') || w.contains(' ')) {
                wrong.push(format!("{id}: not lower case words with a comma and a space between them: {words:?}"));
            }
            let generic: Vec<&&str> = each.iter().filter(|w| NEVER.contains(w)).collect();
            if !generic.is_empty() {
                wrong.push(format!("{id}: holds {generic:?}"));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
        assert!(count > 0, "the table has lines");
    }

    #[test]
    fn a_stencil_the_table_does_not_have_has_no_words() {
        assert_eq!(of("plumbing"), "plumbing");
        for id in ["", "no-such-stencil", "Plumbing", "file-1", "# The subject words of the built-in stencils"] {
            assert_eq!(of(id), "", "{id:?}");
        }
    }
}
