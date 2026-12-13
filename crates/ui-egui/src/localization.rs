//! Interface labels translated by stable ID, with the original English label as fallback.
//!
//! The person picks the language in the settings file (`[interface] display_language`): `en`, `auto` for the system's, or a language code. The
//! catalogs are `i18n/ui/<code>/ribbon.tsv`, built into the program; a label with no row in the chosen catalog shows in English.

use std::sync::LazyLock;

use craft_i18n::{Embedded, I18n, Lang};

use crate::app::DiacraftApp;

/// The id of the overflow menu's label on the tab row.
pub(crate) const MORE_TABS: &str = "ribbon.more-tabs";
/// The id of the label of the control that unfolds a folded ribbon.
pub(crate) const EXPAND: &str = "ribbon.expand";
/// The id of the label of Comments at the right end of the tab row.
pub(crate) const COMMENTS: &str = "ribbon.comments";
/// The id of the label of Share at the right end of the tab row.
pub(crate) const SHARE: &str = "ribbon.share";

const CATALOGS: &Embedded = &[
    ("da", "", include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../i18n/ui/da/ribbon.tsv"))),
    ("de", "", include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../i18n/ui/de/ribbon.tsv"))),
    ("es", "", include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../i18n/ui/es/ribbon.tsv"))),
    ("fr", "", include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../i18n/ui/fr/ribbon.tsv"))),
    ("it", "", include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../i18n/ui/it/ribbon.tsv"))),
    ("sv", "", include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../i18n/ui/sv/ribbon.tsv"))),
];

fn catalogs() -> (I18n, Vec<String>) {
    let offered: Vec<_> = CATALOGS.iter().map(|(locale, _, _)| *locale).collect();
    I18n::new(CATALOGS, &offered)
}

static I18N: LazyLock<I18n> = LazyLock::new(|| {
    let (i18n, problems) = catalogs();
    for problem in problems {
        log::warn!("interface translation catalog: {problem}");
    }
    i18n
});

impl DiacraftApp {
    /// The language of the window's words, from the person's settings (English for a window with none). Read each frame: the settings keep the text a
    /// short tag ([`names_a_language`]).
    pub(crate) fn display_language(&self) -> Lang {
        language_of(self.prefs().map_or("en", |p| p.get().interface.display_language.as_str()), || I18N.system_lang())
    }
}

/// The language a `display_language` setting names: English for `en`; the system's for `auto`, in any case (`system`, asked only then); otherwise the
/// offered language that fits the code best (`de-DE` is German), and English when none does.
fn language_of(setting: &str, system: impl FnOnce() -> Lang) -> Lang {
    let setting = setting.trim();
    if setting == "en" {
        Lang::EN
    } else if setting.eq_ignore_ascii_case("auto") {
        system()
    } else {
        I18N.match_tag(setting).unwrap_or(Lang::EN)
    }
}

/// The label with this `id` in `language`, or `english` when its catalog has no row for it.
pub(crate) fn label(language: Lang, id: &str, english: &'static str) -> &'static str {
    I18N.tid(language, id, english)
}

/// The longest `display_language` read as a tag, in bytes: the language matcher's own limit, so that a tag it can read is never set aside and the setting
/// costs no more than a short text each frame.
const MOST_TAG_BYTES: usize = 128;

/// Whether a `display_language` setting names a language: `auto`, or a tag of ASCII letters and digits joined by `-`, `_`, `.` or `@` (`de`, `pt-BR`,
/// `fr_CA.UTF-8`, `sr_RS@latin`), of at most [`MOST_TAG_BYTES`] bytes. Blanks around it count as nothing. A tag with no labels names a language too: its
/// labels show in English.
pub(crate) fn names_a_language(setting: &str) -> bool {
    is_tag(setting.trim().as_bytes())
}

/// Whether `bytes` are one to [`MOST_TAG_BYTES`] ASCII letters, digits, `-`, `_`, `.` and `@`.
fn is_tag(bytes: &[u8]) -> bool {
    !bytes.is_empty() && bytes.len() <= MOST_TAG_BYTES && bytes.iter().all(|&b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'@'))
}

#[cfg(test)]
mod tests;

#[cfg(kani)]
mod kani_proofs;
