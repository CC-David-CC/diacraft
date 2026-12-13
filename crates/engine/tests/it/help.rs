//! In-app help design §10: `help.search`, `help.topic` and `help.topics`, the queries agents use to learn what DiaCraft can do. The tests run
//! on the help tree the engine was built with; the translated language is tested beside the commands (`cmd/help.rs`), where a catalog can be built.

use diacraft_engine::{EngineError, Session, command_specs, find_command};
use diacraft_help::{Target, Topic};
use serde_json::{Value, json};

use crate::{blank_session, run, snapshot};

fn search(s: &mut Session, params: Value) -> Value {
    run(s, "help.search", params)
}

fn ids(list: &Value) -> Vec<&str> {
    list.as_array().unwrap().iter().map(|e| e["id"].as_str().unwrap()).collect()
}

fn command<'a>(answer: &'a Value, id: &str) -> &'a Value {
    answer["commands"].as_array().unwrap().iter().find(|c| c["id"] == id).unwrap_or_else(|| panic!("`{id}` is not in {answer}"))
}

/// The refusal of a command's params, in words.
fn refusal(s: &mut Session, id: &str, params: Value) -> String {
    match s.execute(id, &params) {
        Err(e @ EngineError::BadParams { .. }) => e.to_string(),
        other => panic!("{id} {params}: expected a refusal of the params, got {other:?}"),
    }
}

/// A link target written as a topic writes it, the form `help.topic` answers.
fn link_target(target: &Target) -> String {
    match target {
        Target::Topic { id, anchor: Some(anchor) } => format!("topic:{id}#{anchor}"),
        Target::Topic { id, anchor: None } => format!("topic:{id}"),
        Target::Anchor(anchor) => format!("#{anchor}"),
        Target::Control(id) => format!("ctl:{id}"),
        Target::Command(id) => format!("cmd:{id}"),
        Target::Key(chord) => format!("key:{}", chord.canonical()),
        Target::Web(url) => url.clone(),
    }
}

/// The links of a topic as `help.topic` answers them: each target once, in the order the topic first uses it.
fn answered_links(topic: &Topic) -> Vec<String> {
    let mut links = Vec::new();
    for (_, target) in topic.links() {
        let target = link_target(target);
        if !links.contains(&target) {
            links.push(target);
        }
    }
    links
}

#[test]
fn the_three_queries_are_registered_as_queries_with_no_menu() {
    for id in ["help.search", "help.topic", "help.topics"] {
        let spec = find_command(id).unwrap_or_else(|| panic!("`{id}` is not registered"));
        assert!(!spec.journal, "`{id}` is a query: it is not journaled");
        assert!(spec.menu.is_empty(), "`{id}` is for programs, not for a menu");
        assert!(spec.shortcut.is_none(), "{id}");
    }
}

#[test]
fn search_finds_a_command_by_the_start_of_its_label_and_says_how_it_matched() {
    let mut s = blank_session();
    let answer = search(&mut s, json!({"query": "page size"}));
    let first = &answer["commands"][0];
    assert_eq!(first["id"], "page.size", "{answer}");
    assert_eq!(first["label"], "Page Size");
    assert_eq!(first["menu"], json!(["Design", "Page Setup"]));
    assert_eq!(first["shortcut"], Value::Null);
    assert_eq!(first["enabled"], true);
    assert_eq!(first["matched"], "label_start");
    assert!(first.get("disabled_reason").is_none(), "{first}");
}

#[test]
fn search_says_when_a_word_of_the_label_matched_and_when_only_the_menu_or_a_keyword_did() {
    let mut s = blank_session();
    // `Add Page`: the words are in the label but it does not start with them.
    let answer = search(&mut s, json!({"query": "page", "limit": 50}));
    assert_eq!(command(&answer, "page.add")["matched"], "label");
    assert_eq!(command(&answer, "page.size")["matched"], "label_start");
    // `portrait` is a keyword of the Orientation tip and no word of its label or menu.
    let answer = search(&mut s, json!({"query": "portrait", "limit": 50}));
    assert_eq!(command(&answer, "page.orientation")["matched"], "other", "{answer}");
    // The menu path is a place the words may be: `design` is in Page Size's menu and in no label of it.
    let answer = search(&mut s, json!({"query": "design size", "limit": 50}));
    assert_eq!(command(&answer, "page.size")["matched"], "other", "{answer}");
}

#[test]
fn search_orders_label_starts_before_label_words_before_the_rest_and_ties_by_the_registry() {
    let mut s = blank_session();
    let answer = search(&mut s, json!({"query": "page", "limit": 50}));
    let kinds: Vec<&str> = answer["commands"].as_array().unwrap().iter().map(|c| c["matched"].as_str().unwrap()).collect();
    let rank = |k: &str| ["label_start", "label", "other"].iter().position(|x| *x == k).unwrap();
    assert!(kinds.windows(2).all(|w| rank(w[0]) <= rank(w[1])), "{kinds:?}");
    // Within one kind the registry's order holds.
    let registry: Vec<&str> = command_specs().iter().map(|c| c.id).collect();
    let starts: Vec<usize> = answer["commands"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["matched"] == "label_start")
        .map(|c| registry.iter().position(|id| *id == c["id"]).unwrap())
        .collect();
    assert!(starts.len() > 2, "{answer}");
    assert!(starts.windows(2).all(|w| w[0] < w[1]), "{starts:?}");
}

#[test]
fn search_lists_queries_too_and_disabled_commands_with_the_reason() {
    // No drawing is open: the editing commands say why they cannot run, and a query is listed like any command.
    let mut s = Session::isolated();
    let answer = search(&mut s, json!({"query": "page size", "limit": 50}));
    let size = command(&answer, "page.size");
    assert_eq!(size["enabled"], false);
    assert_eq!(size["disabled_reason"], "no document open");
    let answer = search(&mut s, json!({"query": "version"}));
    let version = command(&answer, "app.version");
    assert_eq!(version["enabled"], true, "{answer}");
}

#[test]
fn search_answers_the_topics_that_hold_every_word_with_their_titles_and_summaries() {
    let mut s = blank_session();
    let answer = search(&mut s, json!({"query": "theme colour set"}));
    let first = &answer["topics"][0];
    assert_eq!(first["id"], "theme-colour-sets", "{answer}");
    assert_eq!(first["title"], "Choose a theme colour set");
    assert!(first["summary"].as_str().is_some_and(|t| !t.is_empty()), "{first}");
    // A topic that is not published on the website has no address: none of the topics is published yet.
    assert!(first.get("url").is_none(), "{first}");
    // A word in no topic finds none, and the help answers with an empty list.
    let answer = search(&mut s, json!({"query": "zzqqxxvv"}));
    assert_eq!(answer["topics"], json!([]));
    assert_eq!(answer["commands"], json!([]));
}

#[test]
fn search_keeps_to_the_limit_and_leaves_the_topics_out_when_asked() {
    let mut s = blank_session();
    let answer = search(&mut s, json!({"query": "page"}));
    assert_eq!(answer["commands"].as_array().unwrap().len(), 10, "the default limit is 10");
    assert!(answer["topics"].as_array().unwrap().len() <= 10, "{answer}");
    let answer = search(&mut s, json!({"query": "page", "limit": 1}));
    assert_eq!(answer["commands"].as_array().unwrap().len(), 1);
    assert_eq!(answer["topics"].as_array().unwrap().len(), 1);
    let answer = search(&mut s, json!({"query": "page", "limit": 50}));
    assert!(answer["commands"].as_array().unwrap().len() > 10, "{answer}");
    let answer = search(&mut s, json!({"query": "page", "topics": false}));
    assert_eq!(answer["topics"], json!([]));
    assert!(!answer["commands"].as_array().unwrap().is_empty());
}

#[test]
fn search_refuses_a_limit_outside_1_to_50_and_wrong_types_in_words() {
    let mut s = blank_session();
    let before = snapshot(&s);
    for limit in [json!(0), json!(51), json!(-1), json!(2.5), json!("10"), json!(u64::MAX), json!([10])] {
        let words = refusal(&mut s, "help.search", json!({"query": "page", "limit": limit}));
        assert!(words.contains("`limit` must be a whole number from 1 to 50"), "{limit}: {words}");
    }
    assert!(refusal(&mut s, "help.search", json!({"query": 7})).contains("`query` must be text"));
    assert!(refusal(&mut s, "help.search", json!({})).contains("missing `query`"));
    assert!(refusal(&mut s, "help.search", json!({"query": "x", "topics": 1})).contains("`topics` must be true or false"));
    assert!(refusal(&mut s, "help.search", json!({"query": "x", "lang": 5})).contains("`lang` must be text"));
    assert_eq!(snapshot(&s), before);
}

#[test]
fn a_query_of_spaces_finds_nothing_and_a_huge_one_is_cut() {
    let mut s = blank_session();
    let answer = search(&mut s, json!({"query": "   "}));
    assert_eq!((&answer["commands"], &answer["topics"]), (&json!([]), &json!([])));
    // Over 1 MiB of text: only the first 255 characters are read (design section 13.1), so a word past them does not narrow the search.
    let long = format!("page size{}{}", " ".repeat(300), "zzqq ".repeat(250_000));
    assert_eq!(search(&mut s, json!({"query": long})), search(&mut s, json!({"query": "page size"})));
}

#[test]
fn a_language_with_no_catalog_is_answered_in_english_and_a_tag_too_long_is_refused() {
    let mut s = blank_session();
    let english = run(&mut s, "help.topic", json!({"id": "use-help"}));
    let other = run(&mut s, "help.topic", json!({"id": "use-help", "lang": "de"}));
    assert_eq!(english, other);
    let a = search(&mut s, json!({"query": "theme colour set"}));
    let b = search(&mut s, json!({"query": "theme colour set", "lang": "de-AT"}));
    assert_eq!(a, b);
    let words = refusal(&mut s, "help.topic", json!({"id": "use-help", "lang": "x".repeat(1 << 20)}));
    assert!(words.contains("`lang`") && words.len() < 400, "{words}");
}

#[test]
fn topic_answers_the_help_markdown_as_written_with_its_links() {
    let mut s = Session::isolated();
    let help = diacraft_help::embedded();
    let written = help.topic("use-help").unwrap();
    let topic = run(&mut s, "help.topic", json!({"id": "use-help"}));
    assert_eq!(topic["id"], "use-help");
    assert_eq!(topic["title"].as_str(), Some(written.header.title.as_str()));
    assert_eq!(topic["summary"].as_str(), Some(written.header.summary.as_str()));
    // The body as written, without the header: it keeps its headings, links and keys.
    let markdown = topic["markdown"].as_str().unwrap();
    assert_eq!(markdown, written.body, "{topic}");
    assert!(!markdown.contains(&format!("id: {}", written.header.id)), "{markdown}");
    assert!(topic.get("url").is_none(), "{topic}");
    let links: Vec<&str> = topic["links"].as_array().unwrap().iter().map(|l| l.as_str().unwrap()).collect();
    assert_eq!(links, answered_links(written).iter().map(String::as_str).collect::<Vec<_>>());
    // A topic published on the website is answered the same way, with the address of its page: the help home's page is its folder.
    let home = run(&mut s, "help.topic", json!({"id": "home"}));
    let written = help.topic("home").unwrap();
    assert_eq!(home["markdown"].as_str(), Some(written.body.as_str()), "{home}");
    assert_eq!(home["url"], "https://diacraft.dev/help/", "{home}");
    let links: Vec<&str> = home["links"].as_array().unwrap().iter().map(|l| l.as_str().unwrap()).collect();
    assert_eq!(links, answered_links(written).iter().map(String::as_str).collect::<Vec<_>>());
    // The guides keep their addresses, and their list is the folder's page.
    assert_eq!(run(&mut s, "help.topic", json!({"id": "guides"}))["url"], "https://diacraft.dev/guides/");
    assert_eq!(run(&mut s, "help.topic", json!({"id": "agents"}))["url"], "https://diacraft.dev/guides/agents");
}

#[test]
fn topic_refuses_an_unknown_id_and_a_generated_one_in_words() {
    let mut s = Session::isolated();
    let words = refusal(&mut s, "help.topic", json!({"id": "no-such-topic"}));
    assert!(words.contains("no help topic `no-such-topic`") && words.contains("help.topics"), "{words}");
    // Two topics are made by the app on screen and no file holds them.
    let words = refusal(&mut s, "help.topic", json!({"id": "all-commands"}));
    assert!(words.contains("all-commands") && words.contains("made by the app") && words.contains("help.search"), "{words}");
    assert!(refusal(&mut s, "help.topic", json!({})).contains("missing `id`"));
    assert!(refusal(&mut s, "help.topic", json!({"id": 3})).contains("`id` must be text"));
    // A hostile id comes back escaped and cut, never raw.
    let words = refusal(&mut s, "help.topic", json!({"id": format!("\u{1b}[2J\n{}", "z".repeat(100_000))}));
    assert!(!words.chars().any(char::is_control) && words.len() < 400, "{words}");
}

#[test]
fn topics_lists_every_topic_once_with_its_section_in_the_order_of_the_help_home() {
    let mut s = Session::isolated();
    let topics = run(&mut s, "help.topics", json!({}));
    let list = topics.as_array().unwrap();
    let help = diacraft_help::embedded();
    assert_eq!(list.len(), help.ids().len(), "every topic, once");
    let mut seen: Vec<&str> = ids(&topics);
    seen.sort_unstable();
    assert_eq!(seen, help.ids());
    // Section by section in the order `sections.tsv` first names them, then the topics no section holds, by id. The order is
    // read from the help tree, as the engine reads it, so a topic that moves or a section that is renamed does not pin this test.
    let mut expected: Vec<Value> = Vec::new();
    let mut listed: Vec<&str> = Vec::new();
    for section in help.sections().sections() {
        for id in &section.topics {
            let Some(topic) = help.topic(id) else { continue };
            if listed.contains(&id.as_str()) {
                continue;
            }
            listed.push(id.as_str());
            expected.push(json!({"id": id, "title": topic.header.title, "section": section.title}));
        }
    }
    for id in help.ids() {
        if listed.contains(&id) {
            continue;
        }
        let topic = help.topic(id).unwrap();
        expected.push(json!({"id": id, "title": topic.header.title, "section": Value::Null}));
    }
    assert_eq!(list, &expected);
}

/// The ranked answer of `page size`, the refusals of a limit of 0 or 51 and of an unknown topic, and the English of `page-setup`.
#[test]
fn v47_the_queries_answer_page_size_and_page_setup_and_refuse_in_words() {
    let mut s = blank_session();
    let journaled = s.journal().len();
    let answer = search(&mut s, json!({"query": "page size"}));
    assert!(answer["commands"].as_array().unwrap().len() <= 10 && !answer["topics"].as_array().unwrap().is_empty(), "{answer}");
    assert_eq!(answer["topics"][0]["id"], "page-setup", "{answer}");
    for limit in [0, 51] {
        assert!(refusal(&mut s, "help.search", json!({"query": "page size", "limit": limit})).contains("from 1 to 50"));
    }
    let topic = run(&mut s, "help.topic", json!({"id": "page-setup"}));
    assert!(topic["markdown"].as_str().is_some_and(|m| m.contains("## Choose the page's size {#size}")), "{topic}");
    assert!(refusal(&mut s, "help.topic", json!({"id": "no-such-topic"})).contains("no help topic"));
    assert_eq!(s.journal().len(), journaled);
}

#[test]
fn the_three_queries_change_nothing_and_are_not_journaled() {
    let mut s = blank_session();
    run(&mut s, "page.add", json!({}));
    let before = snapshot(&s);
    let journaled = s.journal().len();
    run(&mut s, "help.search", json!({"query": "page"}));
    run(&mut s, "help.topic", json!({"id": "use-help"}));
    run(&mut s, "help.topics", json!({}));
    assert_eq!(snapshot(&s), before);
    assert_eq!(s.journal().len(), journaled);
}
