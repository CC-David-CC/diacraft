//! The locale dates are written in: on Linux and the other Unix systems `LC_ALL`, then `LC_TIME`, then the system's own locale; `C` and `POSIX` are no
//! locale. The date picker takes its first day of the week from it (`diacraft_doc::lang::first_weekday`).

use diacraft_prefs::LocaleSource;

/// A system whose own locale is `locale`.
fn system(locale: &str) -> LocaleSource {
    LocaleSource::Fixed(Some(locale.to_owned()))
}

/// The variables `pairs` give.
fn variables(pairs: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> {
    move |name| pairs.iter().find(|(key, _)| *key == name).map(|(_, value)| (*value).to_owned())
}

#[test]
fn lc_time_names_the_locale_of_dates_before_the_systems_own() {
    let found = system("en_US.UTF-8").date_tag_with(variables(&[("LC_TIME", "en_GB.UTF-8"), ("LANG", "en_US.UTF-8")]));
    assert_eq!(found.as_deref(), Some("en-GB"));
}

#[test]
fn lc_all_comes_before_lc_time() {
    let found = system("en_US.UTF-8").date_tag_with(variables(&[("LC_ALL", "de_DE.UTF-8"), ("LC_TIME", "en_GB.UTF-8")]));
    assert_eq!(found.as_deref(), Some("de-DE"));
}

#[test]
fn a_variable_that_is_empty_is_not_set() {
    let found = system("fr_FR.UTF-8").date_tag_with(variables(&[("LC_ALL", ""), ("LC_TIME", "")]));
    assert_eq!(found.as_deref(), Some("fr-FR"));
    let found = system("fr_FR.UTF-8").date_tag_with(variables(&[("LC_ALL", ""), ("LC_TIME", "pt_PT")]));
    assert_eq!(found.as_deref(), Some("pt-PT"));
}

#[test]
fn the_c_locale_in_a_variable_is_no_locale_and_nothing_after_it_is_read() {
    // `LC_ALL=C` says the dates are written in no language, whatever `LC_TIME` or the system say. Naive: the system's locale taken instead.
    for pairs in [
        &[("LC_ALL", "C"), ("LC_TIME", "en_GB")][..],
        &[("LC_ALL", "POSIX")][..],
        &[("LC_ALL", "C.UTF-8")][..],
        &[("LC_TIME", "C")][..],
        &[("LC_TIME", "c.utf8")][..],
    ] {
        let found = system("en_GB.UTF-8").date_tag_with(variables(pairs));
        assert_eq!(found, None, "{pairs:?}");
    }
}

#[test]
fn with_no_variable_the_systems_locale_is_the_locale_of_dates() {
    for (locale, tag) in [
        ("en_GB.UTF-8", Some("en-GB")),
        ("de", Some("de")),
        ("en-US", Some("en-US")),
        ("sr_RS@latin", Some("sr-RS")),
        ("C", None),
        ("POSIX", None),
        ("", None),
    ] {
        assert_eq!(system(locale).date_tag_with(|_| None).as_deref(), tag, "{locale:?}");
    }
    assert_eq!(LocaleSource::Fixed(None).date_tag_with(|_| None), None);
}

#[test]
fn the_unicode_keyword_of_the_systems_tag_is_kept() {
    // The browser's language may name the first day of the week (`en-US-u-fw-mon`): the keyword reaches the reader. The case of a subtag says nothing.
    let found = system("en-US-u-fw-mon").date_tag_with(|_| None);
    assert!(found.as_deref().is_some_and(|tag| tag.eq_ignore_ascii_case("en-US-u-fw-mon")), "{found:?}");
}

#[test]
fn a_fixed_source_reads_no_variable_of_the_machine() {
    // The tests run with `LC_ALL=C` on the build host, and a fixed source still says what the test said.
    assert_eq!(system("en_GB.UTF-8").date_tag().as_deref(), Some("en-GB"));
    assert_eq!(LocaleSource::Fixed(None).date_tag(), None);
}
