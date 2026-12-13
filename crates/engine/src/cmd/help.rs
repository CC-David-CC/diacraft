//! The help queries agents use (in-app help design section 10): `help.search`, `help.topic` and `help.topics`. They read the help tree this engine was built with
//! (`diacraft_help::embedded()`): the desktop programs hold it whole, so the command line and the MCP server answer with no network. On `wasm32` only the three tables are
//! embedded, so the browser finds commands and no topics.
//!
//! The engine knows its own commands and not the window's, and their labels are English, so a command is found by its English label, menu path and tips keywords. `lang` chooses
//! the language of the topics only: a topic with no catalog in that language is answered in English.

use std::collections::{HashMap, HashSet};

use diacraft_help::fold::Casing;
use diacraft_help::index::{IndexTopic, TopicIndex};
use diacraft_help::rank::{Candidate, MatchKind, rank};
use diacraft_help::tables::Tip;
use diacraft_help::{Block, Bundle, CodeLang, List, Target, Text, Topic, embedded, host};
use serde_json::{Value, json};

use super::params::optional_bool;
use super::{CommandInfo, CommandSpec, always, command_specs, optional_text, required_text};
use crate::Session;
use crate::error::{Result, bad, shown};

#[cfg(test)]
mod tests;

/// The commands and topics `help.search` answers each when no `limit` is given.
const DEFAULT_LIMIT: usize = 10;
/// The most a `limit` may ask for: the most topics a search of the help returns.
const MOST_LIMIT: usize = diacraft_help::MAX_TOPIC_RESULTS;
/// The most characters of a language tag.
const MOST_LANG: usize = 35;
/// The language of the help as it is written.
const ENGLISH: &str = "en";

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            query "help.search",
            "Search Help",
            [],
            None,
            "query: text, the words to look for, each of which must start a word of a command's label, menu or keywords, or of a help topic (the first 255 characters and 16 words are read); \
             limit: whole number from 1 to 50, optional (default 10), the most commands and the most topics answered; \
             topics: true or false, optional (default true), whether to search the help topics too; \
             lang: text, optional, a language tag such as de, the language of the topics where the help has it (default en, English)",
            always,
            search
        ),
        cmd!(
            query "help.topic",
            "Read a Help Topic",
            [],
            None,
            "id: text, the id of a topic, as help.topics and help.search answer it; \
             lang: text, optional, a language tag such as de, the language of the topic where the help has it (default en, English)",
            always,
            topic
        ),
        cmd!(query "help.topics", "List Help Topics", [], None, "none", always, topics),
    ]
}

/// → `{commands, topics}`: the engine commands that match `query` and the help topics that hold its words, best first, at most `limit` of each.
fn search(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "help.search";
    let query = required_text(p, "query", ID)?;
    let limit = limit_of(p, ID)?;
    let with_topics = optional_bool(p, "topics", ID)?.unwrap_or(true);
    let lang = lang_of(p, ID)?;
    let help = embedded();
    let commands = commands_found(s, help, query, limit);
    let topics = if with_topics { topics_found(help, &lang, query, limit) } else { Vec::new() };
    Ok(json!({ "commands": commands, "topics": topics }))
}

/// → `{id, title, summary, markdown, url?, links}`.
fn topic(_: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "help.topic";
    let id = required_text(p, "id", ID)?;
    let lang = lang_of(p, ID)?;
    topic_answer(embedded(), id, &lang)
}

/// → `[{id, title, section}]`, in the order of the help home.
fn topics(_: &mut Session, _: &Value) -> Result<Value> {
    let help = embedded();
    let list: Vec<Value> = home_order(help)
        .into_iter()
        .filter_map(|(id, section)| help.topic(id).map(|t| json!({ "id": id, "title": t.header.title, "section": section })))
        .collect();
    Ok(Value::Array(list))
}

/// The `limit` of `p`: 1 to 50, [`DEFAULT_LIMIT`] when absent.
fn limit_of(p: &Value, cmd: &str) -> Result<usize> {
    match p.get("limit") {
        None | Some(Value::Null) => Ok(DEFAULT_LIMIT),
        Some(v) => v
            .as_u64()
            .and_then(|n| usize::try_from(n).ok())
            .filter(|n| (1..=MOST_LIMIT).contains(n))
            .ok_or_else(|| bad(cmd, format!("`limit` must be a whole number from 1 to {MOST_LIMIT}"))),
    }
}

/// The language tag of `p` in the form of a catalog's folder (`pt-br`), English when absent.
fn lang_of(p: &Value, cmd: &str) -> Result<String> {
    match optional_text(p, "lang", cmd)? {
        None => Ok(ENGLISH.to_owned()),
        Some(tag) if tag.len() <= MOST_LANG => Ok(tag.to_ascii_lowercase().replace('_', "-")),
        Some(_) => Err(bad(cmd, format!("`lang` must be a language tag of at most {MOST_LANG} characters, such as `de` or `pt-br`"))),
    }
}

// ------------------------------------------------------------------------------------------------ commands

/// The commands of the registry that match `query`, ranked as the title bar's search ranks them: a label that starts with the query, then a label that holds
/// every word, then the menu path and the keywords, ties in the registry's order. A command that cannot run now is listed with the reason.
fn commands_found(s: &Session, help: &Bundle, query: &str, limit: usize) -> Vec<Value> {
    let specs = command_specs();
    let tips: HashMap<&str, &Tip> = help.tips().rows().iter().map(|t| (t.key.as_str(), t)).collect();
    let keywords: Vec<Vec<&str>> =
        specs.iter().map(|c| tips.get(c.id).map_or_else(Vec::new, |t| t.keywords.iter().map(String::as_str).collect())).collect();
    let candidates: Vec<Candidate<'_>> = specs
        .iter()
        .zip(&keywords)
        .enumerate()
        .map(|(i, (c, k))| Candidate {
            label: c.label,
            place: c.menu,
            keywords: k,
            english: None,
            order: u32::try_from(i).unwrap_or(u32::MAX),
            recent: None,
        })
        .collect();
    rank(query, &candidates, Casing::Standard, limit)
        .into_iter()
        .filter_map(|hit| specs.get(hit.index).map(|c| command_entry(c.info(s), hit.kind)))
        .collect()
}

/// One command of a search: `{id, label, menu, shortcut, enabled, disabled_reason?, matched}`.
fn command_entry(info: CommandInfo, kind: MatchKind) -> Value {
    let matched = match kind {
        MatchKind::LabelStart => "label_start",
        MatchKind::Label => "label",
        MatchKind::Other => "other",
    };
    let mut entry =
        json!({ "id": info.id, "label": info.label, "menu": info.menu, "shortcut": info.shortcut, "enabled": info.enabled, "matched": matched });
    if let Some(reason) = info.disabled_reason {
        entry["disabled_reason"] = json!(reason);
    }
    entry
}

// ------------------------------------------------------------------------------------------------ topics

/// Every topic of the help once, in the order of the help home: the sections of `sections.tsv` and their topics, then the topics no section holds, by id.
fn home_order(help: &Bundle) -> Vec<(&str, Option<&str>)> {
    let mut seen: HashSet<&str> = HashSet::new();
    let mut out = Vec::new();
    for section in help.sections().sections() {
        for id in &section.topics {
            if help.topic(id).is_some() && seen.insert(id) {
                out.push((id.as_str(), Some(section.title.as_str())));
            }
        }
    }
    out.extend(help.ids().into_iter().filter(|id| !seen.contains(id)).map(|id| (id, None)));
    out
}

/// The topics that hold every word of `query` in `lang`, ranked as the help pane's search ranks them (title, heading, keywords, summary, body, then the words in the body, then
/// the home's order), at most `limit`. A translated topic is found by its English title and keywords too.
fn topics_found(help: &Bundle, lang: &str, query: &str, limit: usize) -> Vec<Value> {
    let shown_topics: Vec<(&str, Topic)> = home_order(help).into_iter().filter_map(|(id, _)| help.translated(id, lang).map(|t| (id, t))).collect();
    let translated = shown_topics.iter().any(|(id, _)| help.catalog(lang, id).is_some());
    let items: Vec<IndexTopic<'_>> = shown_topics
        .iter()
        .enumerate()
        .map(|(i, (id, topic))| IndexTopic {
            topic,
            english: if help.catalog(lang, id).is_some() { help.topic(id) } else { None },
            order: u32::try_from(i).unwrap_or(u32::MAX),
        })
        .collect();
    // The language's own lower case only for words that are in the language: a Turkish rule on English text would hide `I` from `i`.
    let casing = if translated { Casing::for_language(lang) } else { Casing::Standard };
    TopicIndex::build(&items, casing)
        .search(query)
        .into_iter()
        .take(limit)
        .filter_map(|hit| shown_topics.get(hit.index))
        .map(|(id, topic)| {
            let mut row = json!({ "id": id, "title": topic.header.title, "summary": topic.header.summary });
            if let Some(url) = page_url(topic) {
                row["url"] = json!(url);
            }
            row
        })
        .collect()
}

/// The answer of `help.topic`: the topic `id` in `lang` as Help Markdown, English where the help has no translation.
fn topic_answer(help: &Bundle, id: &str, lang: &str) -> Result<Value> {
    const ID: &str = "help.topic";
    let Some(topic) = help.translated(id, lang) else {
        let why = if host::GENERATED_TOPICS.contains(&id) {
            format!("`{}` is a topic made by the app on screen and has no text here: help.search finds the commands", shown(id))
        } else if help.ids().is_empty() {
            "this build of DiaCraft holds no help topics".to_owned()
        } else {
            format!("no help topic `{}`: help.topics lists them", shown(id))
        };
        return Err(bad(ID, why));
    };
    // The English topic is answered as it is written, without its header. A translated one is written again from its blocks.
    let markdown = if help.catalog(lang, id).is_some() { write_markdown(&topic) } else { topic.body.clone() };
    let mut answer = json!({
        "id": id,
        "title": topic.header.title,
        "summary": topic.header.summary,
        "markdown": markdown,
        "links": links_of(&topic),
    });
    if let Some(url) = page_url(&topic) {
        answer["url"] = json!(url);
    }
    Ok(answer)
}

/// The address of the topic's page on the website, for a topic that is published there (`site: yes`).
fn page_url(topic: &Topic) -> Option<String> {
    let site = host::WEB_PREFIXES.first()?;
    topic.header.site.publish.then(|| format!("{site}/{}", topic.header.site.address(&topic.header.id)))
}

/// Where the topic's links go, each once, in the order they first appear, written as a link target is written in a topic (`topic:id#anchor`, `ctl:Id`, `cmd:id`, `key:Cmd+Z`).
fn links_of(topic: &Topic) -> Vec<String> {
    let mut seen = HashSet::new();
    topic.links().into_iter().map(|(_, target)| target_text(target)).filter(|t| seen.insert(t.clone())).collect()
}

fn target_text(target: &Target) -> String {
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

/// The blocks of a topic as Help Markdown again, one block after another with a blank line between. A translated text may hold a line break (a catalog's `\n`), which is a space here.
fn write_markdown(topic: &Topic) -> String {
    let line = |text: &str| text.replace('\n', " ");
    let blocks: Vec<String> = topic
        .doc
        .blocks
        .iter()
        .map(|block| match block {
            Block::Heading { level, text, anchor } => {
                format!("{} {} {{#{anchor}}}", if *level == 3 { "###" } else { "##" }, line(&text.source))
            }
            Block::Para(text) => line(&text.source),
            Block::Note(text) => format!("> {}", line(&text.source)),
            Block::List(list) => {
                let mut lines = Vec::new();
                write_list(list, "", &mut lines);
                lines.join("\n")
            }
            Block::Code { lang, text } => {
                let word = match lang {
                    CodeLang::Text => "text",
                    CodeLang::Sh => "sh",
                    CodeLang::Json => "json",
                };
                format!("```{word}\n{text}\n```")
            }
            Block::Table { header, rows } => {
                let row = |cells: Vec<String>| format!("|{}|", cells.join("|"));
                let cells = |texts: &[Text]| texts.iter().map(|t| format!(" {} ", line(&t.source).replace('|', "\\|"))).collect::<Vec<_>>();
                let mut lines = vec![row(cells(header)), row(header.iter().map(|_| "---".to_owned()).collect())];
                lines.extend(rows.iter().map(|r| row(cells(r))));
                lines.join("\n")
            }
            Block::Picture { alt, name, .. } => {
                let alt = line(alt).replace('\\', "\\\\").replace('[', "\\[").replace(']', "\\]");
                format!("![{alt}](site:{name})")
            }
        })
        .collect();
    let mut out = blocks.join("\n\n");
    out.push('\n');
    out
}

/// The items of a list, and of the list nested in each (two levels).
fn write_list(list: &List, indent: &str, lines: &mut Vec<String>) {
    for (i, item) in list.items.iter().enumerate() {
        let marker = if list.ordered { format!("{}.", i + 1) } else { "-".to_owned() };
        lines.push(format!("{indent}{marker} {}", item.text.source.replace('\n', " ")));
        if let Some(sub) = &item.sub {
            write_list(sub, "  ", lines);
        }
    }
}
