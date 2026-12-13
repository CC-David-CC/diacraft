//! The effect and connector schemes the Variants menu offers: **catalogue data**, an entry
//! for each scheme. `theme.effects` and `theme.connectors` take an entry's id, so that a new scheme is a new entry and no code of a command.
//!
//! There are two kinds: the lists of each theme of the catalogue, and the schemes that are no themes (`scheme_catalogue.rs`;  the design of the theme schemes),
//! which `theme.apply` refuses.

use std::sync::{Arc, OnceLock};

use super::catalogue::catalogue;
use super::scheme_catalogue;
use crate::error::shown;

/// A scheme a page can take its effects or its connectors from.
pub struct OfferedScheme {
    /// The id the commands take: lower case letters.
    pub id: &'static str,
    /// The name the menu shows.
    pub name: &'static str,
    /// The `schemeEnum` of its effect lists and of its connector lists.
    pub number: u32,
    /// What it is: `theme` for the lists of one of the themes, `scheme` for a scheme that is no theme.
    pub kind: &'static str,
    /// A theme part that holds the scheme's lists under its number: what the copy of a page's part takes them from.
    pub(super) part: Arc<[u8]>,
}

impl OfferedScheme {
    /// The theme part that holds the scheme's lists under its number.
    pub fn part_bytes(&self) -> &[u8] {
        &self.part
    }
}

/// The schemes in the order the menus list them: the themes', in the catalogue's order, then the schemes that are no themes, in the order of their
/// numbers. Made once.
pub fn offered_schemes() -> &'static [OfferedScheme] {
    static SCHEMES: OnceLock<Vec<OfferedScheme>> = OnceLock::new();
    SCHEMES.get_or_init(|| {
        catalogue()
            .iter()
            .map(|t| OfferedScheme { id: t.id, name: t.name, number: t.scheme(), kind: "theme", part: Arc::clone(&t.bytes) })
            .chain(scheme_catalogue::offered())
            .collect()
    })
}

/// The scheme with this id, matched without regard to case.
pub fn find_scheme(id: &str) -> Option<&'static OfferedScheme> {
    offered_schemes().iter().find(|s| s.id.eq_ignore_ascii_case(id))
}

/// The scheme whose lists carry this number.
pub(super) fn scheme_by_number(number: u32) -> Option<&'static OfferedScheme> {
    offered_schemes().iter().find(|s| s.number == number)
}

/// The words that refuse `word` where a theme is asked for and none has that id: a scheme that is no theme says so.
pub(crate) fn theme_refusal(word: &str) -> String {
    match find_scheme(word) {
        Some(s) if s.kind != "theme" => {
            format!("{} is an effect and connector scheme, not a theme: use theme.effects or theme.connectors", s.name)
        }
        _ => format!("no theme `{}` (see theme.list)", shown(word)),
    }
}
