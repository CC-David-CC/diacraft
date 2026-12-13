//! The topics the program makes, not written: **Keyboard shortcuts**, from the window's own key table for the system it runs on, and **All
//! commands**, from the ribbon and the registries with the key and the description of each. Both are Help Markdown read by the same parser as a written topic, so
//! they are drawn and searched the same way.

use std::collections::{BTreeMap, BTreeSet};

use diacraft_engine::command_specs;
use diacraft_help::{Topic, md::slug};
use diacraft_sort::SharedSort as _;
use egui::os::OperatingSystem;
use serde_json::Value;

use super::links::{command_label, controls_of};
use crate::commands::{UI_COMMANDS, find_ui_command, known};
use crate::ribbon::spec::{self, Ctl, Kind};

/// The title of a topic the program makes.
pub(super) fn title(id: &str) -> Option<&'static str> {
    match id {
        "keyboard-shortcuts" => Some("Keyboard shortcuts"),
        "all-commands" => Some("All commands"),
        _ => None,
    }
}

/// Writes a key of the registry (`Cmd+Shift+Z`) the way the window writes keys.
pub(super) type KeyWriter<'a> = &'a dyn Fn(&str) -> String;

/// The topic `id` on `os` (`web`: in a browser).
pub(super) fn topic(id: &str, os: OperatingSystem, web: bool, write: KeyWriter<'_>) -> Option<Topic> {
    let (summary, keywords, body) = match id {
        "keyboard-shortcuts" => {
            ("Every key of the window on this computer, and what it runs.", "keyboard, shortcuts, keys, hotkeys", shortcuts(os, web, write))
        }
        "all-commands" => {
            ("Every command of the window by tab and group, with its key and what it does.", "commands, ribbon, tools", commands(os, web, write))
        }
        _ => return None,
    };
    let source = format!("---\nid: {id}\ntitle: {}\nsummary: {summary}\nkeywords: {keywords}\nsite: no\n---\n{body}", title(id)?);
    match diacraft_help::parse(&source) {
        Ok(parsed) => {
            for problem in parsed.problems.iter().take(5) {
                log::warn!("help: the topic {id} the program made: {problem}");
            }
            Some(parsed.topic)
        }
        Err(problem) => {
            log::warn!("help: the topic {id} the program made cannot be read: {problem}");
            None
        }
    }
}

/// `text` as Help Markdown reads it back: the marks escaped, control characters as spaces.
fn escaped(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if matches!(c, '\\' | '*' | '[' | ']' | '(' | ')' | '`' | '|' | '<') {
            // `<` has no escape: it is read as HTML where it starts a tag, so it is written as the word.
            if c == '<' {
                out.push_str("less than ");
                continue;
            }
            out.push('\\');
        }
        out.push(if c.is_control() { ' ' } else { c });
    }
    out
}

/// A key written as code, as the window writes it.
fn key_code(write: KeyWriter<'_>, key: &str) -> String {
    let shown = write(key);
    if shown.contains('`') { escaped(&shown) } else { format!("`{shown}`") }
}

fn same_args(a: &str, b: &str) -> bool {
    let read = |text: &str| serde_json::from_str::<Value>(text).ok().filter(|_| !text.is_empty());
    read(a) == read(b)
}

/// The ribbon control that runs `command` with `args`, if one does. A menu's "More ..." row is none: its words are about the menu it ends, not about what a key does.
fn control_running(command: &str, args: &str) -> Option<&'static Ctl> {
    for tab in spec::all_tabs() {
        for group in tab.groups {
            let runs = |c: &Ctl| c.command == Some(command) && c.kind != Kind::Heading && !c.label.starts_with("More ") && same_args(c.args, args);
            if let Some((_, ctl)) = controls_of(group).into_iter().find(|(_, c)| runs(c)) {
                return Some(ctl);
            }
        }
    }
    None
}

/// The name of what a key runs: the ribbon control's caption, else the command's label with the values it is run with.
fn name_of(command: &str, args: &str) -> String {
    if let Some(ctl) = control_running(command, args) {
        return ctl.label.to_owned();
    }
    let label = command_label(command).unwrap_or(command).to_owned();
    let values: Vec<String> = serde_json::from_str::<Value>(args)
        .ok()
        .and_then(|v| v.as_object().cloned())
        .map(|o| o.values().map(|v| v.as_str().map_or_else(|| v.to_string(), |s| s.replace('_', " "))).collect())
        .unwrap_or_default();
    if values.is_empty() { label } else { format!("{label}: {}", values.join(", ")) }
}

/// Where a command sits in the menus: the first word of its menu path.
fn menu_of(command: &str) -> &'static str {
    let menu = match find_ui_command(command) {
        Some(c) => c.menu,
        None => command_specs().iter().find(|c| c.id == command).map_or(&[][..], |c| c.menu),
    };
    menu.first().copied().unwrap_or("Other")
}

fn shortcuts(os: OperatingSystem, web: bool, write: KeyWriter<'_>) -> String {
    let mut by_menu: BTreeMap<&'static str, BTreeMap<String, Vec<String>>> = BTreeMap::new();
    for listed in crate::shortcuts::key_list(os, web) {
        if !known(listed.command) {
            continue;
        }
        let keys = by_menu.entry(menu_of(listed.command)).or_default().entry(name_of(listed.command, listed.params)).or_default();
        let key = key_code(write, listed.key);
        if !keys.contains(&key) {
            keys.push(key);
        }
    }
    let mut out =
        String::from("The keys of this window, as this computer writes them. A key also works where the ribbon or a menu shows its command.\n\n");
    for (menu, names) in by_menu {
        out.push_str(&format!("## {} {{#keys-{}}}\n\n", escaped(menu), slug(menu)));
        for (name, keys) in names {
            out.push_str(&format!("- {}: {}\n", escaped(&name), keys.join(" or ")));
        }
        out.push('\n');
    }
    out
}

/// Whether a command can run with no value typed: it takes nothing, or every key it takes may be left out. The params doc is
/// prose, so a key may be left out where its words say so: "optional", "default", "without it", "left out", or a flag ("true to ...").
pub(super) fn runnable(params: &str) -> bool {
    params == "none"
        || params.split(';').all(|entry| {
            let doc = entry.split_once(':').map_or("", |(_, doc)| doc).to_ascii_lowercase();
            ["optional", "default", "without it", "left out", "omitted", "true to", "pass true"].iter().any(|word| doc.contains(word))
        })
}

/// The description the tips table gives a control, or its command where the control runs it with no values.
fn description(ctl: &Ctl) -> Option<&'static str> {
    let tips = diacraft_help::embedded().tips();
    let by_command = || ctl.command.filter(|_| ctl.args.is_empty()).and_then(|c| tips.get(c));
    tips.get(ctl.id).or_else(by_command).map(|tip| tip.description.as_str())
}

/// The menu inside the menu of `top` that `ctl` is a row of: a row such as "25%" says nothing without the menu's name.
fn submenu_of(top: &'static Ctl, ctl: &Ctl) -> Option<&'static Ctl> {
    top.items.iter().find(|menu| menu.items.iter().any(|row| std::ptr::eq(row, ctl)))
}

fn command_row(write: KeyWriter<'_>, label: &str, key: Option<&str>, describes: Option<&str>) -> String {
    let mut row = format!("- **{}**", escaped(label));
    if let Some(key) = key {
        row.push_str(&format!(" {}", key_code(write, key)));
    }
    if let Some(describes) = describes {
        row.push_str(&format!(": {}", escaped(describes)));
    }
    row.push('\n');
    row
}

/// The commands no control reaches that a person can run: in a menu, not a query, and nothing to type. The id, label, menu path of each.
pub(super) fn unreached() -> Vec<(&'static str, &'static str, &'static [&'static str])> {
    let reached: BTreeSet<&str> = spec::all_tabs()
        .into_iter()
        .flat_map(|tab| tab.groups.iter())
        .flat_map(controls_of)
        .filter_map(|(_, ctl)| ctl.command.filter(|command| known(command) && ctl.kind != Kind::Heading))
        .collect();
    let engine = command_specs().iter().filter(|c| c.journal && !c.menu.is_empty()).map(|c| (c.id, c.label, c.menu, c.params));
    let window = UI_COMMANDS.iter().filter(|c| !c.menu.is_empty()).map(|c| (c.id, c.label, c.menu, c.params));
    engine
        .chain(window)
        .filter(|(id, _, _, params)| !reached.contains(id) && runnable(params))
        .map(|(id, label, menu, _)| (id, label, menu))
        .collect()
}

fn commands(os: OperatingSystem, web: bool, write: KeyWriter<'_>) -> String {
    let mut out = String::from("Every command of the ribbon by tab and group, and after them the commands no control reaches.\n\n");
    for tab in spec::all_tabs() {
        let mut tab_text = String::new();
        for group in tab.groups {
            let mut seen: Vec<(&str, &str)> = Vec::new();
            let mut rows = String::new();
            for (top, ctl) in controls_of(group) {
                let Some(command) = ctl.command.filter(|c| known(c) && ctl.kind != Kind::Heading) else { continue };
                if seen.iter().any(|(c, a)| *c == command && *a == ctl.args) {
                    continue;
                }
                seen.push((command, ctl.args));
                let key = crate::shortcuts::key_for(os, web, command, ctl.args);
                let label = submenu_of(top, ctl).map_or_else(|| ctl.label.to_owned(), |menu| format!("{}: {}", menu.label, ctl.label));
                rows.push_str(&command_row(write, &label, key, description(ctl)));
            }
            if !rows.is_empty() {
                let anchor = slug(&format!("{}-{}", tab.id, group.id));
                tab_text.push_str(&format!("### {} {{#{anchor}}}\n\n{rows}\n", escaped(group.label)));
            }
        }
        if !tab_text.is_empty() {
            out.push_str(&format!("## {} {{#{}}}\n\n{tab_text}", escaped(tab.label), slug(tab.id)));
        }
    }
    let mut others: Vec<(String, String)> = Vec::new();
    for (id, label, menu) in unreached() {
        let key = crate::shortcuts::key_for(os, web, id, "");
        let describes = diacraft_help::embedded().tips().get(id).map(|tip| tip.description.as_str());
        let place = menu.join(", ");
        let row = command_row(write, label, key, describes.or(Some(place.as_str())));
        others.push((label.to_owned(), row));
    }
    others.shared_sort();
    if !others.is_empty() {
        out.push_str("## Other commands {#other-commands}\n\n");
        for (_, row) in others {
            out.push_str(&row);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Keys as the registry writes them: what is checked is which key each system gets, and the window writes it.
    fn plain(key: &str) -> String {
        key.to_owned()
    }

    /// The topic read with no problem: the pane draws what the parser accepts.
    fn read(id: &str, os: OperatingSystem) -> Topic {
        let body = match id {
            "keyboard-shortcuts" => shortcuts(os, false, &plain),
            _ => commands(os, false, &plain),
        };
        let source = format!("---\nid: {id}\ntitle: T\nsummary: S.\nkeywords: k\nsite: no\n---\n{body}");
        let parsed = diacraft_help::parse(&source).expect("a header and a body");
        assert!(parsed.problems.is_empty(), "{id} on {os:?}: {:?}", parsed.problems);
        assert!(!parsed.topic.doc.cut_short);
        assert!(topic(id, os, false, &plain).is_some());
        parsed.topic
    }

    fn lines(topic: &Topic) -> Vec<String> {
        topic.doc.blocks.iter().flat_map(|b| b.texts().into_iter().map(|t| t.source.clone())).collect()
    }

    #[test]
    fn the_shortcuts_topic_reads_cleanly_and_lists_each_systems_own_keys() {
        for (os, fit) in [(OperatingSystem::Nix, "`Cmd+Shift+W`"), (OperatingSystem::Windows, "`Cmd+Shift+W`"), (OperatingSystem::Mac, "`Cmd+0`")] {
            let all = lines(&read("keyboard-shortcuts", os)).join("\n");
            assert!(all.contains(fit), "{os:?}: Fit to Window is {fit}");
            assert!(all.contains("`F1`"), "{os:?}: F1 is listed");
        }
        assert!(!lines(&read("keyboard-shortcuts", OperatingSystem::Mac)).join("\n").contains("`Cmd+Shift+W`"));
        // A key is not named by the "More ..." row of a menu that runs the same thing.
        let all = lines(&read("keyboard-shortcuts", OperatingSystem::Nix)).join("\n");
        assert!(all.contains("Page Setup: `Shift+F5`") && !all.contains("More Page Sizes"), "{all}");
    }

    #[test]
    fn the_all_commands_topic_reads_cleanly_and_holds_what_can_be_run() {
        let all = lines(&read("all-commands", OperatingSystem::Nix)).join("\n");
        assert!(all.contains("Format Painter") && all.contains("`Cmd+Shift+P`"));
        // A row of a menu inside a menu is named with its menu.
        assert!(all.contains("**Weight: 1/4 pt**") && !all.contains("**1/4 pt**"), "the line weights say what they are");
        // A command that needs a value is not listed with the commands no control reaches.
        assert!(!all.contains("**Rename Page**"));
        for id in diacraft_help::host::GENERATED_TOPICS {
            assert!(title(id).is_some(), "{id} has a title");
        }
    }

    #[test]
    fn runnable_means_nothing_has_to_be_typed() {
        assert!(runnable("none"));
        assert!(runnable("on: true or false, and without it the box is toggled"));
        assert!(runnable("close: true, optional; tab: text, optional"));
        assert!(runnable("close: true to close the dialog"));
        assert!(!runnable("name: text, the new name, compared without regard to case"));
        assert!(!runnable("name: text, the new name; id: whole number, optional"));
    }
}
