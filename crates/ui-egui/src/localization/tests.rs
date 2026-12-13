//! The shipped catalogs, the English fallback and the language a setting names.

use craft_i18n::Lang;

use super::{CATALOGS, COMMENTS, EXPAND, I18N, MORE_TABS, SHARE, catalogs, label, language_of};
use crate::ribbon::spec;

/// Every shipped catalog parses with no problem and has one row for each label the tab row looks up, and no other: the File tab, every tab of any
/// context, and the four controls.
#[test]
fn every_shipped_catalog_covers_the_ribbon_row() {
    let (i18n, problems) = catalogs();
    assert!(problems.is_empty(), "{problems:?}");
    let problems = i18n.check_all();
    assert!(problems.is_empty(), "{problems:?}");

    let tab_ids = spec::all_tabs().into_iter().map(|tab| tab.id);
    let ids: Vec<_> = std::iter::once(spec::FILE_TAB_ID).chain(tab_ids).chain([MORE_TABS, EXPAND, COMMENTS, SHARE]).collect();
    for &(code, _, rows) in CATALOGS {
        let language = i18n.from_code(code).expect("the compiled locale is offered");
        assert_eq!(rows.lines().count(), ids.len(), "{code}: one row per ribbon label");
        for id in &ids {
            assert!(i18n.get(language, "@id", id).is_some_and(|text| !text.trim().is_empty()), "{code}: missing {id}");
        }
    }
}

#[test]
fn untranslated_labels_fall_back_to_english() {
    let german = I18N.match_tag("de-DE").expect("German is offered");
    assert_eq!(label(german, "ribbon.not-translated", "Untranslated"), "Untranslated");
    assert_eq!(label(Lang::EN, spec::FILE_TAB_ID, spec::FILE_TAB), "File");
    assert_eq!(label(german, spec::FILE_TAB_ID, spec::FILE_TAB), "Datei");
}

/// `en` is English and `auto` (in any case, with blanks around it) the system's language, which is asked for nothing else. A code is the offered language
/// that fits it, with or without a region or an encoding; a code with no catalog, the C locale, the test locale, a blank and an empty text are English.
#[test]
fn a_setting_names_english_the_systems_language_or_the_language_that_fits_its_code() {
    let swedish = I18N.from_code("sv").expect("Swedish is offered");
    let german = I18N.from_code("de").expect("German is offered");
    let never = || -> Lang { panic!("the system's language is asked for auto only") };
    assert!(language_of("en", never) == Lang::EN);
    assert!(language_of(" en ", never) == Lang::EN);
    for auto in ["auto", "AUTO", " Auto "] {
        assert!(language_of(auto, || swedish) == swedish, "{auto}");
    }
    for code in ["de", "DE", "de-DE", "de_AT.UTF-8", " de-CH "] {
        assert!(language_of(code, never) == german, "{code}");
    }
    for code in ["pt", "pt-BR", "zz", "C", "POSIX", "pseudo", "", "  ", "en-GB"] {
        assert!(language_of(code, never) == Lang::EN, "{code:?}");
    }
    for &(code, _, _) in CATALOGS {
        let language = language_of(code, never);
        assert!(language != Lang::EN && I18N.code(language) == code, "{code}");
    }
}
