//! What the website, the help, the README and the web app's page of the docs say about the data of the browser version, held to what the code does: nothing says that the program keeps or sends nothing, the three pages
//! about the browser version begin with where the data is, the window writes its settings text and no other thing, and the program has one way to the network, which ends in its own folder.
//!
//! The pages are read for facts and not for sentences, so that anybody can improve a sentence.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use diacraft_browser::page::{new_app, with_prefs_in_browser};
use diacraft_browser::prefs::{CONFIG_KEY, StorageHost, WEB_PREFS_BYTES};

use crate::prefs::Map;

/// The phrases no text may hold. The browser version writes the settings a person changes, so it does not keep nothing, and no text may promise that nothing is reported when a request fails.
const REFUSED_PHRASES: &[&str] = &[
    "stores nothing",
    "store nothing",
    "stored nothing",
    "keeps nothing",
    "sends nothing anywhere",
    "nothing is stored",
    "nothing is kept",
    "nothing is uploaded or stored",
    "no local storage",
    "no error report",
];

/// What the first words about the browser version say, on each page that has them.
const BEGINNING: &str = "everything stays on your own computer";

/// Each command that changes a setting the window keeps: its id, its params and the line the settings text then holds.
const SETTING_COMMANDS: &[(&str, &str, &str)] = &[
    ("window.connectionMinGap", r#"{"inches": 0.25}"#, "connection_min_gap = 0.25"),
    ("window.shapesTips", r#"{"shown": false}"#, "shapes_window_tips = false"),
    ("window.recentNumber", r#"{"count": 7}"#, "recent_count = 7"),
    ("window.newScreenOnLaunch", r#"{"on": true}"#, "new_screen_on_launch = true"),
    ("window.developerMode", r#"{"on": true}"#, "developer_mode = true"),
    ("window.statusBar", r#"{"item": "zoom", "shown": false}"#, "zoom = false"),
    ("window.externalData", r#"{"dock": "right"}"#, "external_data_dock = \"right\""),
];

/// The calls that write a word list or another file of the settings. No code of the window, the engine or the web app has one.
const WRITES_OF_OTHER_FILES: &[&str] = &[".add_word(", ".save_change(", ".write_file(", ".update_file("];

/// How a file of the window reaches the settings to change them.
const WAYS_TO_CHANGE_SETTINGS: &[&str] = &["prefs_mut(", ".prefs.as_mut()"];

/// The files of `crates/ui-egui/src` that reach the settings to change them, in name order: where the way is made, and each place that changes a kept setting.
const FILES_THAT_CHANGE_SETTINGS: &[&str] = &[
    // File, Options, Advanced: the minimum distance between doubled connection points.
    "edit/conn_edges.rs",
    // The External Data window's header menu: where it docks.
    "external_data/mod.rs",
    // The title bar's Search box: the ids of the last five commands run from it, newest first. The words typed are not kept.
    "help/search.rs",
    // File, Options, General and Advanced: the ScreenTip style, Show other ScreenTips and Show shortcut keys in ScreenTips.
    "help/tips.rs",
    // The version last started, so that the status bar says once that DiaCraft was updated. The browser version records it only where settings are stored already.
    "help/update.rs",
    // File, Options, Advanced: Show New screen on launch.
    "launch.rs",
    // Where the way is made.
    "prefs_host.rs",
    // File, Options, Advanced: the number of recent drawings.
    "recent_menu.rs",
    // File, Options, Save on the desktop: how many minutes pass between the recovery copies. The browser version has no such page and writes no copies.
    "recovery.rs",
    // File, Options, Advanced on a Mac desktop: the key that shows KeyTips. The browser version cannot change it.
    "ribbon/keytips.rs",
    // File, Options, Advanced: the Shapes window's tips.
    "shapes_window.rs",
    // The status bar's menu.
    "status_menu.rs",
];

/// Names of other ways out of the page, and of other places to keep things, that the web app's sources must not hold.
const OTHER_WAYS_OUT: &[&str] =
    &["sendBeacon", "send_beacon", "XmlHttpRequest", "fetch_with_request", "WebSocket", "EventSource", "session_storage", "indexed_db", "cookie"];

/// The top of the repository.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn text_of(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// Every file under `dir` whose extension is `extension`, in name order.
fn files_under(dir: &Path, extension: &str) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut folders = vec![dir.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).unwrap_or_else(|e| panic!("{}: {e}", folder.display())) {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|e| e == extension) {
                found.push(path);
            }
        }
    }
    found.sort();
    found
}

/// The name of `path` from `top`, with `/` between its parts.
fn name_from(top: &Path, path: &Path) -> String {
    path.strip_prefix(top).unwrap().to_string_lossy().replace('\\', "/")
}

/// The pages, the help topics, the README and the web app's page of the docs, each as its name and its text. The docs page is read up to its revision history, which tells what was true on a day.
fn public_texts() -> Vec<(String, String)> {
    let mut files = files_under(&root().join("site"), "html");
    files.extend(files_under(&root().join("help/topics"), "md"));
    files.push(root().join("README.md"));
    let mut texts: Vec<(String, String)> = files.iter().map(|path| (name_from(&root(), path), text_of(path))).collect();
    let website = text_of(&root().join("docs/website.md"));
    let (current, _) = website.split_once("\n## Revision history").expect("docs/website.md has a revision history, which is not read");
    texts.push(("docs/website.md".to_owned(), current.to_owned()));
    texts
}

/// `text` as a person reads it: the tags taken out, the entities of the pages put back, a straight apostrophe, single spaces, lower case.
fn plain(text: &str) -> String {
    let mut kept = String::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('<') {
        let Some((_, behind)) = after.split_once('>') else { break };
        kept.push_str(before);
        rest = behind;
    }
    kept.push_str(rest);
    let said = kept.replace("&lt;", "<").replace("&gt;", ">").replace("&nbsp;", " ").replace("&rsquo;", "'").replace("&amp;", "&").replace('’', "'");
    said.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

/// The sentences of one line: its [`plain`] text, cut after a full stop, a semicolon or a colon that a space follows. A sentence on these pages never runs over a line.
fn sentences(line: &str) -> Vec<String> {
    let text = plain(line).replace(". ", ".\n").replace("; ", ";\n").replace(": ", ":\n");
    text.lines().map(str::to_owned).collect()
}

/// The values of the `content` attributes of a line's `meta` tags: the words a search result and a shared link show, which taking the tags out would drop.
fn descriptions(line: &str) -> impl Iterator<Item = &str> {
    line.split("<meta ").skip(1).filter_map(|tag| tag.split_once("content=\"")?.1.split_once('"')).map(|(value, _)| value)
}

/// Where each `tag` element of `html` begins.
fn openings<'a>(html: &'a str, tag: &str) -> impl Iterator<Item = usize> + 'a {
    let open = format!("<{tag}");
    let length = open.len();
    let found: Vec<usize> = html.match_indices(&open).map(|(at, _)| at).filter(|at| html[at + length..].starts_with(['>', ' '])).collect();
    found.into_iter()
}

/// The element of `html` that begins at `at`, from its opening tag to its closing tag (not included). The pages do not put an element inside one of its own name where this is used.
fn element_at<'a>(html: &'a str, at: usize, tag: &str) -> &'a str {
    html[at..].split_once(&format!("</{tag}>")).unwrap_or_else(|| panic!("a <{tag}> is not closed")).0
}

/// The `tag` element whose `id` is `id`.
fn element_by_id<'a>(html: &'a str, tag: &str, id: &str) -> &'a str {
    let attribute = format!(" id=\"{id}\"");
    let at = openings(html, tag)
        .find(|at| html[*at..].split_once('>').is_some_and(|(opening, _)| opening.contains(&attribute)))
        .unwrap_or_else(|| panic!("no <{tag} id=\"{id}\">"));
    element_at(html, at, tag)
}

fn first_element<'a>(html: &'a str, tag: &str) -> &'a str {
    let at = openings(html, tag).next().unwrap_or_else(|| panic!("no <{tag}>"));
    element_at(html, at, tag)
}

/// The host of the browser version, as `site/site.json` names its address.
fn app_host() -> String {
    let settings: serde_json::Value = serde_json::from_str(&text_of(&root().join("site/site.json"))).unwrap();
    let url = settings["app_url"].as_str().expect("site/site.json has app_url");
    let rest = url.strip_prefix("https://").expect("the address of the browser version is https");
    rest.split('/').next().unwrap_or(rest).to_lowercase()
}

/// The most the settings take, in the words of the privacy page. A size that is no whole number of mebibytes needs new words.
fn size_words(bytes: usize) -> String {
    assert!(
        bytes >= 1 << 20 && bytes.is_multiple_of(1 << 20),
        "say the new size ({bytes} bytes) in site/privacy.html (browser-storage), and then here"
    );
    format!("{} mib", bytes >> 20)
}

/// The Rust sources under `dir` (a path from the top of the repository), each as its name from `dir` and its text.
fn sources(dir: &str) -> Vec<(String, String)> {
    let top = root().join(dir);
    let found: Vec<(String, String)> = files_under(&top, "rs").iter().map(|path| (name_from(&top, path), text_of(path))).collect();
    assert!(!found.is_empty(), "no sources under {dir}");
    found
}

fn no_code_writes_another_file_of_the_settings() {
    let mut found = Vec::new();
    for dir in ["crates/ui-egui/src", "crates/engine/src", "apps/diacraft-web/src"] {
        for (file, text) in sources(dir) {
            found.extend(WRITES_OF_OTHER_FILES.iter().filter(|call| text.contains(*call)).map(|call| format!("{dir}/{file}: {call}")));
        }
    }
    assert!(
        found.is_empty(),
        "the program now writes word lists or other files of the settings: say so in site/privacy.html (browser-storage), site/browser.html, site/features.html and docs/website.md, and then change this list\n{}",
        found.join("\n")
    );
}

fn only_the_known_places_change_a_setting() {
    let found: BTreeSet<String> = sources("crates/ui-egui/src")
        .into_iter()
        .filter(|(_, text)| WAYS_TO_CHANGE_SETTINGS.iter().any(|way| text.contains(way)))
        .map(|(file, _)| file)
        .collect();
    let known: BTreeSet<String> = FILES_THAT_CHANGE_SETTINGS.iter().map(|file| (*file).to_owned()).collect();
    assert_eq!(
        found, known,
        "another place changes a kept setting: is it File, Options (General or Advanced) or the status bar's menu? If not, the privacy page must name it"
    );
}

#[test]
fn no_text_says_that_the_browser_version_keeps_or_sends_nothing() {
    let texts = public_texts();
    assert!(texts.len() > 50, "only {} files were read: a folder is wrong", texts.len());
    let mut found = Vec::new();
    for (file, text) in &texts {
        for (number, line) in (1_usize..).zip(text.lines()) {
            for sentence in std::iter::once(line).chain(descriptions(line)).flat_map(sentences) {
                let held = REFUSED_PHRASES.iter().filter(|phrase| sentence.contains(*phrase));
                found.extend(held.map(|phrase| format!("{file}:{number}: \"{phrase}\"")));
            }
        }
    }
    assert!(found.is_empty(), "{} places say that nothing is kept, sent or reported, which is not so:\n{}", found.len(), found.join("\n"));
}

#[test]
fn each_page_about_the_browser_begins_with_where_the_data_is() {
    let mut wrong = Vec::new();
    let privacy = text_of(&root().join("site/privacy.html"));
    let section = element_by_id(&privacy, "section", "browser");
    let first = first_element(section, "li");
    if !first.starts_with("<li id=\"browser-storage\">") {
        wrong.push("site/privacy.html: the first bullet of the browser section is not browser-storage".to_owned());
    } else {
        let storage = plain(element_by_id(section, "li", "browser-storage"));
        let host = app_host();
        let size = size_words(WEB_PREFS_BYTES);
        let facts = ["local storage", host.as_str(), "no drawing", "no account", size.as_str()];
        wrong.extend(
            facts.iter().filter(|fact| !storage.contains(*fact)).map(|fact| format!("site/privacy.html: browser-storage does not say \"{fact}\"")),
        );
        if !storage.starts_with(BEGINNING) {
            wrong.push(format!("site/privacy.html: browser-storage does not begin with \"{BEGINNING}\""));
        }
    }
    // The limit of the claim stays: the page still asks its own address for a few files.
    if !plain(&section[first.len()..]).contains("makes no network request but for a few files of its own") {
        wrong.push("site/privacy.html: the browser section no longer says what the page asks for".to_owned());
    }
    for (page, id, tag) in [("site/browser.html", "on-your-computer", "p"), ("site/features.html", "browser", "li")] {
        let html = text_of(&root().join(page));
        let said = plain(first_element(element_by_id(&html, "section", id), tag));
        if !(said.starts_with(BEGINNING) && said.contains("local storage")) {
            wrong.push(format!("{page}: the first <{tag}> of the section {id} does not begin with \"{BEGINNING}\" and name local storage: {said}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn the_window_writes_its_settings_text_and_nothing_else() {
    let map = Map::default();
    let mut app = with_prefs_in_browser(new_app(), Arc::new(StorageHost::new(map.clone())));
    assert_eq!(map.names(), Vec::<String>::new(), "opening writes nothing");
    let mut written = vec!["status_bar", "editing"];
    for (id, params, line) in SETTING_COMMANDS {
        app.execute(id, &serde_json::from_str(params).unwrap()).unwrap_or_else(|e| panic!("{id}: {e}"));
        written.push(line);
    }
    app.prefs_mut().expect("the window has its settings").flush().unwrap();
    assert_eq!(map.names(), [CONFIG_KEY], "the window wrote another thing than its settings text: the pages must say so");
    let text = map.value(CONFIG_KEY).unwrap();
    for line in written {
        assert!(text.contains(line), "the settings text does not hold {line}:\n{text}");
    }
    no_code_writes_another_file_of_the_settings();
    only_the_known_places_change_a_setting();
}

#[test]
fn the_program_has_one_way_to_the_network_and_it_is_its_own_folder() {
    let web = sources("apps/diacraft-web/src");
    let requests: Vec<(&str, usize)> =
        web.iter().map(|(file, text)| (file.as_str(), text.matches("fetch_with_str").count())).filter(|(_, count)| *count > 0).collect();
    // Two requests: the files the module does not carry, and the stencil files a person opens, both of the page's own folder.
    assert_eq!(requests, [("web_assets.rs", 1), ("web_stencils.rs", 1)], "the program has two requests");
    let stencils = &web.iter().find(|(file, _)| file == "web_stencils.rs").unwrap().1;
    assert!(stencils.contains("fetch_with_str(&format!(\"./{address}\"))"), "the stencil request is not for a file of the page's own folder");
    let named = &web.iter().find(|(file, _)| file == "stencils.rs").unwrap().1;
    assert!(
        named.contains("pub const STENCIL_DIR: &str = \"stencils/\";") && named.contains("format!(\"{STENCIL_DIR}{}\", want.name)"),
        "the stencil address is not `stencils/<name>` of the page's own folder"
    );
    let assets = &web.iter().find(|(file, _)| file == "web_assets.rs").unwrap().1;
    let (before, _) = assets.split_once("fetch_with_str(&url)").expect("the request asks for `url`");
    let (_, address) = before.rsplit_once("let url = ").expect("`url` is made before it is asked for");
    assert!(address.starts_with("format!(\"./"), "the request is not for a file of the page's own folder");
    for (file, text) in &web {
        for name in OTHER_WAYS_OUT {
            assert!(!text.contains(name), "apps/diacraft-web/src/{file} holds {name}: say on the pages what it does, and then change this list");
        }
    }
    let headers = crate::read("_headers");
    let policy = headers.lines().map(str::trim).find(|line| line.starts_with("Content-Security-Policy:")).expect("_headers has a policy");
    assert!(policy.contains("connect-src 'self';"), "the policy allows a connection to another address: {policy}");
}
