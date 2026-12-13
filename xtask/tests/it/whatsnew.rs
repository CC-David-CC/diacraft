//! The What's New topic that `cargo xtask help --write` makes from the site's changelog: the notes of the version
//! and the two before it, as Help Markdown, and a stale one refused by `cargo xtask help check`.

use diacraft_help::{Block, parse};
use xtask::help::whatsnew;

use crate::TempDir;

/// A release section of a changelog page, written as the site writes them.
fn section(version: &str, body: &str) -> String {
    let id = version.replace('.', "-");
    format!(
        "        <section id=\"release-{id}\">\n          <h2>New in {version}</h2>\n          <p class=\"release-date\"><time datetime=\"2026-01-01\">1 January 2026</time></p>\n{body}\n        </section>\n"
    )
}

fn page(sections: &[String]) -> String {
    format!(
        "<!doctype html>\n<html><head><title>Changelog</title></head><body><main>\n<h1>Changelog</h1>\n{}</main></body></html>\n",
        sections.concat()
    )
}

/// The newest first, four releases.
fn changelog() -> String {
    page(&[
        section(
            "0.3.1",
            "          <p>Adds <strong>A &amp; B</strong> &#x2192; and <code>x*y</code>. <a href=\"/#download\">Downloads</a></p>\n          <h3>Fixes</h3>\n          <ul>\n            <li><strong>One.</strong> [brackets] and <a data-repo=\"/issues/7\" href=\"https://github.com/intergrado/diacraft/issues/7\">Issue 7</a>.</li>\n            <li>Two <a href=\"https://example.com/\">elsewhere</a>, <em>soft</em> words.</li>\n          </ul>",
        ),
        section("0.3.0", "          <ul>\n            <li>Notes of three zero.</li>\n          </ul>"),
        section("0.2.9", "          <ul>\n            <li>Notes of two nine.</li>\n          </ul>"),
        section("0.2.8", "          <ul>\n            <li>Notes of two eight.</li>\n          </ul>"),
    ])
}

/// The reference product's name as the notes write it. The project's files never spell it out, so it is taken from the brands list.
fn reference_name() -> String {
    let name = xtask::brands::DENY.iter().find(|name| name.starts_with("vis")).expect("the brands list names it");
    let mut letters = name.chars();
    letters.next().map(|first| first.to_uppercase().collect::<String>() + letters.as_str()).unwrap_or_default()
}

fn made(changelog: &str, version: &str) -> String {
    whatsnew::topic(changelog, version).unwrap_or_else(|e| panic!("{e}"))
}

/// The topic reads with no problem, as the program reads it.
fn read(text: &str) -> diacraft_help::Topic {
    let parsed = parse(text).unwrap_or_else(|p| panic!("{p:?}\n{text}"));
    assert!(parsed.problems.is_empty(), "{:?}\n{text}", parsed.problems);
    parsed.topic
}

#[test]
fn it_holds_the_versions_notes_and_the_two_before_and_no_older_ones() {
    let text = made(&changelog(), "0.3.1");
    for held in ["## New in 0.3.1", "## New in 0.3.0", "## New in 0.2.9", "Notes of three zero.", "Notes of two nine."] {
        assert!(text.contains(held), "{held}:\n{text}");
    }
    assert!(!text.contains("0.2.8") && !text.contains("two eight"), "{text}");
    let newest = text.find("## New in 0.3.1").unwrap();
    assert!(newest < text.find("## New in 0.3.0").unwrap(), "newest first");
}

#[test]
fn the_version_that_runs_is_where_it_starts() {
    let text = made(&changelog(), "0.3.0");
    assert!(text.contains("## New in 0.3.0") && text.contains("## New in 0.2.9") && text.contains("## New in 0.2.8"), "{text}");
    assert!(!text.contains("0.3.1"), "not the version that is not out for this build: {text}");
    // A release candidate reads the notes of its version.
    assert!(made(&changelog(), "0.3.0-rc.1").contains("## New in 0.3.0"));
    let error = whatsnew::topic(&changelog(), "9.9.9").unwrap_err();
    assert!(error.contains("9.9.9"), "{error}");
}

#[test]
fn it_is_an_unlisted_topic_of_the_program_that_the_help_pane_can_draw() {
    let text = made(&changelog(), "0.3.1");
    let topic = read(&text);
    assert_eq!(topic.header.id, "whats-new");
    assert_eq!(topic.header.title, "What's New");
    assert!(topic.header.unlisted, "not listed on the help home");
    assert!(!topic.header.site.publish, "the changelog page is the site's");
    assert!(topic.header.summary.contains("0.3.1"), "{}", topic.header.summary);
    let headings = topic.doc.blocks.iter().filter(|b| matches!(b, Block::Heading { .. })).count();
    assert!(headings >= 4, "the releases and their headings: {headings}");
}

#[test]
fn the_markup_becomes_help_markdown_and_links_go_where_help_may_go() {
    let text = made(&changelog(), "0.3.1");
    assert!(text.contains("**A & B** \u{2192} and `x*y`."), "{text}");
    assert!(text.contains("[Downloads](https://diacraft.dev/#download)"), "{text}");
    assert!(text.contains("[Issue 7](https://github.com/intergrado/diacraft/issues/7)"), "{text}");
    assert!(text.contains("\\[brackets\\]"), "{text}");
    assert!(text.contains("Two elsewhere, *soft* words."), "a link elsewhere is its words: {text}");
    assert!(!text.contains("example.com"), "{text}");
    // Every release's date stays on the website: the topic does not change when a date is written at the tag.
    assert!(!text.contains("January"), "{text}");
}

#[test]
fn names_the_window_may_not_say_are_rewritten_and_one_left_over_is_refused() {
    let v = reference_name();
    let names = page(&[section(
        "1.0.0",
        &format!(
            "          <p>Save draw.io diagrams, write draw.io diagrams (.drawio) and paste a diagram copied in draw.io, its desktop app included, from draw.io files.</p>\n          <ul>\n            <li>Glue stays when opened in {v}.</li>\n            <li><strong>{v} and third-party VSDX compatibility.</strong> Resized shapes (for draw.io and others), and {v} warnings.</li>\n          </ul>"
        ),
    )]);
    let text = made(&names, "1.0.0");
    read(&text);
    for name in ["draw.io".to_owned(), v.clone(), v.to_lowercase()] {
        assert!(!text.contains(&name), "{name}:\n{text}");
    }
    assert!(text.contains("Save .drawio diagrams") && text.contains("copied in a .drawio editor"), "{text}");
    assert!(text.contains("opened in other programs") && text.contains("**VSDX compatibility.**"), "{text}");
    for left in [format!("{v} files are read"), "Microsoft Office".to_owned(), "an lucidchart import".to_owned(), "an AWS stencil".to_owned()] {
        let refused = page(&[section("1.0.0", &format!("          <p>{left}.</p>"))]);
        let error = whatsnew::topic(&refused, "1.0.0").unwrap_err();
        assert!(error.contains("names"), "{left}: {error}");
    }
}

#[test]
fn a_character_the_windows_faces_do_not_draw_is_said_in_words_or_refused() {
    let said = made(&page(&[section("1.0.0", "          <p>A character your font lacks, such as \u{2714}, is drawn.</p>")]), "1.0.0");
    assert!(said.contains("such as a check mark,"), "{said}");
    // Quotes, dashes, the ellipsis, the multiplication sign and the arrows are drawn.
    made(&page(&[section("1.0.0", "          <p>File \u{2192} New \u{2019}s \u{201c}quoted\u{201d} \u{2013} 2 \u{d7} 3\u{2026}</p>")]), "1.0.0");
    for odd in ["\u{65e5}\u{672c}", "\u{1f600}", "\u{2603}"] {
        let error = whatsnew::topic(&page(&[section("1.0.0", &format!("          <p>Odd {odd}.</p>"))]), "1.0.0").unwrap_err();
        assert!(error.contains("do not draw") && error.contains("U+"), "{odd}: {error}");
    }
}

#[test]
fn markup_it_does_not_know_is_refused_rather_than_lost() {
    for body in [
        "          <table><tr><td>x</td></tr></table>",
        "          <p>An &unknown; entity.</p>",
        "          <p>Unclosed <strong>bold.</p>",
        "          <p>Half a tag <",
    ] {
        let changelog = page(&[section("1.0.0", body)]);
        assert!(whatsnew::topic(&changelog, "1.0.0").is_err(), "{body}");
    }
    assert!(whatsnew::topic("<section id=\"release-1-0-0\"><h2>New in 1.0.0</h2>", "1.0.0").is_err(), "a section that is not closed");
    assert!(whatsnew::topic("", "1.0.0").is_err());
}

fn root(version: &str, changelog: &str) -> TempDir {
    let dir = TempDir::new("whatsnew");
    dir.write("Cargo.toml", &format!("[workspace.package]\nversion = \"{version}\"\n"));
    dir.write("site/changelog.html", changelog);
    dir
}

#[test]
fn a_whats_new_older_than_the_changelog_is_stale_until_it_is_written_again() {
    let dir = root("0.3.0", &changelog());
    assert!(whatsnew::stale(dir.path()).unwrap().is_some(), "not written yet");
    assert!(whatsnew::write(dir.path()).unwrap(), "written");
    assert_eq!(whatsnew::stale(dir.path()).unwrap(), None);
    assert!(!whatsnew::write(dir.path()).unwrap(), "nothing to change");
    let text = std::fs::read_to_string(dir.path().join(whatsnew::WHATS_NEW)).unwrap();
    assert!(text.contains("## New in 0.3.0"), "{text}");
    // The release has its notes and the version is set to it: what was made for the version before is stale.
    dir.write("Cargo.toml", "[workspace.package]\nversion = \"0.3.1\"\n");
    let stale = whatsnew::stale(dir.path()).unwrap().expect("stale after the version moved");
    assert!(stale.contains("cargo xtask help --write") && stale.contains(whatsnew::WHATS_NEW), "{stale}");
    // So is one whose notes were changed.
    dir.write("Cargo.toml", "[workspace.package]\nversion = \"0.3.0\"\n");
    dir.write("site/changelog.html", &changelog().replace("three zero", "three zero, again"));
    assert!(whatsnew::stale(dir.path()).unwrap().is_some());
}

#[test]
fn the_real_changelog_makes_the_topic_that_is_committed() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    assert_eq!(whatsnew::stale(root).unwrap(), None, "run `cargo xtask help --write`");
}
