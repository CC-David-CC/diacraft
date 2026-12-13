//! The search of File > New: the templates of the built-in catalogue that have a word starting with each word of a query.
//!
//! The query and a template's name, category, ID, description and keywords are folded and cut into words by the help's own matcher
//! ([`diacraft_help::fold`]), so case, accents and the width of a letter do not count, and a word is a run of letters and digits. A query of
//! no words keeps every template. Nothing outside the catalogue is read.

use diacraft_help::fold::{Casing, fold, starts_word, words};

use super::{TemplateSpec, templates};

/// The longest query, in characters. A longer one is refused and not cut: a word cut off would find more templates, not fewer.
pub const MAX_SEARCH_CHARS: usize = 128;

/// The templates of the built-in catalogue that `query` finds, in the catalogue's order; `None` for a query of more than [`MAX_SEARCH_CHARS`] characters.
pub fn search(query: &str) -> Option<Vec<&'static TemplateSpec>> {
    if query.chars().nth(MAX_SEARCH_CHARS).is_some() {
        return None;
    }
    let folded = fold(query, Casing::Standard);
    let wanted: Vec<&str> = words(&folded).collect();
    Some(templates().iter().filter(|t| wanted.is_empty() || finds(t, &wanted)).collect())
}

/// Whether each of the folded words `wanted` starts a word of the template's name, category, ID, description or keywords.
fn finds(t: &TemplateSpec, wanted: &[&str]) -> bool {
    let text = fold(&[t.name, t.category, t.id, t.description, t.keywords()].join(" "), Casing::Standard);
    wanted.iter().all(|w| words(&text).any(|word| starts_word(word, w)))
}
