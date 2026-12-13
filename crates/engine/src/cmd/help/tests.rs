//! What needs a help tree of the test's own: a translated topic from a catalog built here (the engine ships no other language), a published topic's address, and the writing of
//! a topic back into Help Markdown.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use diacraft_help::{Block, Bundle, List, Parts, Topic, embedded, from_parts, parse};
use serde_json::{Value, json};

use super::{topic_answer, topics_found, write_markdown};

const DEMO: &str = "---\nid: demo\ntitle: Demo topic\nsummary: A demonstration topic.\nkeywords: demo, sample\ndescription: A demonstration topic that stands for a real page of the website, written to be long enough for the rule of a description of a published page.\n---\n## Start {#start}\n\nSee [help](topic:use-help) and `code`.\n\n- one\n- two\n";
const GUIDE: &str = "---\nid: guide\ntitle: A guide\nsummary: A guide.\nkeywords: guide\npath: guides/guide\ndescription: A guide that stands for a real guide of the website, written to be long enough for the rule of a description of a published page, so that it passes.\n---\nRead [the demo](topic:demo#start) and [the demo again](topic:demo#start), then [Save](cmd:file.save).\n";
const LOCAL: &str = "---\nid: local\ntitle: Local only\nsummary: Not published.\nkeywords: local\nsite: no\n---\nNot on the website.\n";
const GERMAN: &str = "title\tDemo topic\tBeispielthema\nsummary\tA demonstration topic.\tEin Beispiel.\nkeywords\tdemo, sample\tbeispiel\nheading\tStart\tAnfang\npara\tSee [help](topic:use-help) and `code`.\tSiehe [Hilfe](topic:use-help) und `code`.\nitem\tone\teins\n";

fn bundle() -> Bundle {
    let help = from_parts(&Parts {
        topics: &[("demo.md", DEMO), ("guide.md", GUIDE), ("local.md", LOCAL)],
        tips: "",
        map: "",
        sections: "Get started\tdemo\nGet started\tguide\n",
        catalogs: &[("de", "demo", GERMAN)],
    });
    assert!(help.problems().is_empty(), "{:?}", help.problems());
    help
}

fn titles(rows: &[Value]) -> Vec<&str> {
    rows.iter().map(|r| r["title"].as_str().unwrap()).collect()
}

#[test]
fn a_topic_in_a_language_with_a_catalog_is_translated_segment_by_segment() {
    let help = bundle();
    let german = topic_answer(&help, "demo", "de").unwrap();
    assert_eq!(german["title"], "Beispielthema");
    assert_eq!(german["summary"], "Ein Beispiel.");
    let markdown = german["markdown"].as_str().unwrap();
    assert!(markdown.contains("## Anfang {#start}"), "{markdown}");
    assert!(markdown.contains("Siehe [Hilfe](topic:use-help) und `code`."), "{markdown}");
    // A segment with no row stays English.
    assert!(markdown.contains("- eins\n- two"), "{markdown}");
    assert_eq!(german["links"], json!(["topic:use-help"]));
    // What is written parses as a topic with the same blocks, anchors and links.
    let reread = parse(&format!("---\nid: demo\ntitle: x\nsummary: x\nkeywords: x\nsite: no\n---\n{markdown}")).unwrap();
    assert!(reread.problems.is_empty(), "{:?}", reread.problems);
    assert_eq!(reread.topic.anchors(), ["start"]);

    let english = topic_answer(&help, "demo", "en").unwrap();
    assert_eq!(english["title"], "Demo topic");
    assert!(english["markdown"].as_str().unwrap().starts_with("## Start {#start}"), "{english}");
    // A language with no catalog of this topic, or none at all, is English.
    assert_eq!(topic_answer(&help, "demo", "fr").unwrap(), english);
    assert_eq!(topic_answer(&help, "guide", "de").unwrap(), topic_answer(&help, "guide", "en").unwrap());
}

#[test]
fn a_published_topic_has_the_address_of_its_page_and_a_link_is_listed_once() {
    let help = bundle();
    assert_eq!(topic_answer(&help, "demo", "en").unwrap()["url"], "https://diacraft.dev/help/demo");
    let guide = topic_answer(&help, "guide", "en").unwrap();
    assert_eq!(guide["url"], "https://diacraft.dev/guides/guide");
    assert_eq!(guide["links"], json!(["topic:demo#start", "cmd:file.save"]));
    assert!(topic_answer(&help, "local", "en").unwrap().get("url").is_none());
    let rows = topics_found(&help, "en", "demo", 10);
    assert_eq!(rows.first().map(|r| r["url"].clone()), Some(json!("https://diacraft.dev/help/demo")), "{rows:?}");
}

#[test]
fn the_search_of_a_language_finds_its_words_and_the_english_ones() {
    let help = bundle();
    assert_eq!(titles(&topics_found(&help, "de", "beispiel", 10)), ["Beispielthema"]);
    // A word of the translated text.
    assert_eq!(titles(&topics_found(&help, "de", "eins", 10)), ["Beispielthema"]);
    // The English title still finds it, and the guide, which has no catalog, is found in English.
    assert_eq!(titles(&topics_found(&help, "de", "demo topic", 10)), ["Beispielthema"]);
    assert_eq!(titles(&topics_found(&help, "de", "guide", 10)), ["A guide"]);
    assert!(topics_found(&help, "en", "beispiel", 10).is_empty(), "English holds no German word");
    assert_eq!(topics_found(&help, "en", "the", 1).len(), 1, "the limit");
}

/// The blocks with the line numbers taken out, which the writing of a topic does not keep.
fn without_lines(topic: &Topic) -> Vec<Block> {
    let mut blocks = topic.doc.blocks.clone();
    for block in &mut blocks {
        match block {
            Block::Heading { text, .. } | Block::Para(text) | Block::Note(text) => text.line = 0,
            Block::List(list) => strip_list(list),
            Block::Table { header, rows } => header.iter_mut().chain(rows.iter_mut().flatten()).for_each(|t| t.line = 0),
            Block::Picture { line, .. } => *line = 0,
            Block::Code { .. } => {}
        }
    }
    blocks
}

fn strip_list(list: &mut List) {
    for item in &mut list.items {
        item.text.line = 0;
        if let Some(sub) = &mut item.sub {
            strip_list(sub);
        }
    }
}

fn reread(markdown: &str) -> Topic {
    let parsed = parse(&format!("---\nid: x\ntitle: x\nsummary: x\nkeywords: x\nsite: no\n---\n{markdown}")).unwrap();
    assert!(parsed.problems.is_empty(), "{:?}\n{markdown}", parsed.problems);
    parsed.topic
}

/// Every topic the engine ships, written from its blocks and read again, has the same blocks: headings, lists, notes, code, tables, pictures, links and keys.
#[test]
fn every_embedded_topic_written_from_its_blocks_reads_back_the_same() {
    let help = embedded();
    let ids = help.ids();
    assert!(ids.len() > 50, "the help tree is smaller than it was: {}", ids.len());
    for id in ids {
        let topic = help.topic(id).unwrap();
        let written = write_markdown(topic);
        assert_eq!(without_lines(&reread(&written)), without_lines(topic), "{id}:\n{written}");
    }
}

#[test]
fn the_kinds_no_shipped_topic_has_are_written_too() {
    let source = "---\nid: kinds\ntitle: Kinds\nsummary: Kinds.\nkeywords: kinds\nsite: no\n---\n### Small {#small}\n\n1. first\n  - under\n2. second\n\n> A note with [a link](#small).\n\n```json\n{\"a\": 1}\n\nlast\n```\n\n| A | B |\n|---|---|\n| x \\| y | *z* |\n\n![A \\[bracket\\] picture](site:the-picture)\n";
    let parsed = parse(source).unwrap();
    assert!(parsed.problems.is_empty(), "{:?}", parsed.problems);
    let written = write_markdown(&parsed.topic);
    assert_eq!(without_lines(&reread(&written)), without_lines(&parsed.topic), "{written}");
}
