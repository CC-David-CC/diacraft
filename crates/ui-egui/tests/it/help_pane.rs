//! The Help pane of the right dock, its history, links, search, keys, the topics the program makes, and the browser version's fetched help
//! Driven frame by frame; nothing here needs a network.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use diacraft_engine::build_info::BuildInfo;
use diacraft_ui_egui::{Asset, AssetHost, Bytes, DiacraftApp, Fetch, UrlOpener};
use egui::os::OperatingSystem;
use egui::{Context, Key, Modifiers, OutputCommand, Rect};
use egui_kittest::kittest::Queryable;
use serde_json::{Value, json};

use crate::editing::{drag_tile_to, edit_window, edit_window_with, key, shape_ids};
use crate::saving::ctrl;
use crate::support::{Rest, Window, click, run_command};

const SIZE: [f32; 2] = [1280.0, 900.0];

// ------------------------------------------------------------------------------------------------ helpers

fn help(w: &Window) -> Value {
    w.state().window_state()["help"].clone()
}

fn drawn(w: &Window, name: &str) -> bool {
    w.state().element(name).is_some()
}

fn rect_of(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

fn click_on(w: &mut Window, name: &str) {
    let at = rect_of(w, name).center();
    click(w, at);
    w.rest();
}

fn open(w: &mut Window, params: Value) {
    run_command(w, "window.help", params);
    w.rest();
}

fn revision(w: &Window) -> u64 {
    w.state().session().revision()
}

fn alt() -> Modifiers {
    Modifiers { alt: true, ..Modifiers::NONE }
}

fn copied(w: &Window) -> Vec<String> {
    w.output().platform_output.commands.iter().filter_map(|c| if let OutputCommand::CopyText(t) = c { Some(t.clone()) } else { None }).collect()
}

type Log = Arc<Mutex<Vec<String>>>;

fn recorder() -> (UrlOpener, Log) {
    let log: Log = Arc::default();
    let seen = Arc::clone(&log);
    let opener: UrlOpener = Arc::new(move |url: &str, _: Option<&str>| {
        seen.lock().unwrap().push(url.to_owned());
        Ok(())
    });
    (opener, log)
}

/// A host of the browser version's assets: it answers what the test put in it for the help file, and counts what the window asked and let go of.
#[derive(Default)]
struct Fake {
    help: Mutex<Option<Fetch>>,
    wanted: Mutex<usize>,
    released: Mutex<usize>,
}

impl Fake {
    fn serving(fetch: Fetch) -> Arc<Fake> {
        let fake = Fake::default();
        *fake.help.lock().unwrap() = Some(fetch);
        Arc::new(fake)
    }

    fn answer(&self, fetch: Fetch) {
        *self.help.lock().unwrap() = Some(fetch);
    }

    fn wanted(&self) -> usize {
        *self.wanted.lock().unwrap()
    }

    fn released(&self) -> usize {
        *self.released.lock().unwrap()
    }
}

fn is_help(asset: Asset) -> bool {
    asset.key() == "help-en"
}

impl AssetHost for Fake {
    fn want(&self, _ctx: &Context, asset: Asset) {
        if is_help(asset) {
            *self.wanted.lock().unwrap() += 1;
        }
    }

    fn state(&self, asset: Asset) -> Fetch {
        if is_help(asset) { self.help.lock().unwrap().clone().unwrap_or(Fetch::Waiting) } else { Fetch::Failed("not served by this test".to_owned()) }
    }

    fn release(&self, asset: Asset) {
        if is_help(asset) {
            *self.released.lock().unwrap() += 1;
        }
    }
}

/// A topic of a test's own, with `header` lines after the id and the title.
fn topic(id: &str, title: &str, header: &str, body: &str) -> (String, String) {
    let site = if header.contains("site:") { "" } else { "site: no\n" };
    (id.to_owned(), format!("---\nid: {id}\ntitle: {title}\nsummary: About {id}.\nkeywords: {id}\n{site}{header}---\n{body}"))
}

fn packed(topics: &[(String, String)]) -> Fetch {
    let listed: Vec<(&str, &str)> = topics.iter().map(|(id, text)| (id.as_str(), text.as_str())).collect();
    Fetch::Ready(Bytes::Shared(Arc::from(diacraft_help::catalog::pack(&listed).into_bytes())))
}

fn home() -> (String, String) {
    topic("home", "Test help", "unlisted: yes\n", "The test home.\n")
}

/// A window whose help is what the host serves.
fn served(fake: &Arc<Fake>, build: impl FnOnce(DiacraftApp) -> DiacraftApp) -> Window {
    let host: Arc<dyn AssetHost> = fake.clone();
    edit_window_with(SIZE, |app| build(app.with_asset_host(host)))
}

// ------------------------------------------------------------------------------------------------ opening

#[test]
fn the_help_button_and_f1_open_the_pane_at_the_home_and_leave_the_drawing_alone() {
    let mut w = edit_window(SIZE);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    let before = (revision(&w), w.state().selection().to_vec());
    run_command(&mut w, "window.tab", json!({"tab": "Help"}));
    w.rest();
    assert!(w.state().element("ribbon.Help.Help").unwrap().enabled, "the Help button runs");
    click_on(&mut w, "ribbon.Help.Help");
    assert_eq!(help(&w)["topic"], "home");
    assert_eq!(help(&w)["title"], "DiaCraft help");
    assert!(drawn(&w, "pane.help") && drawn(&w, "help.title"), "the pane is in the dock with its home");
    assert!(drawn(&w, "help.topic.use-help"), "the home lists the topics of its sections");
    assert_eq!((revision(&w), w.state().selection().to_vec()), before, "the drawing and the selection are as they were");
    // F1 with the pane closed and the pointer still on the Help button: the pane at that control's topic, not the home.
    open(&mut w, json!({"close": true}));
    assert!(help(&w).is_null() && !drawn(&w, "pane.help"));
    key(&mut w, Key::F1, Modifiers::NONE);
    assert_eq!(help(&w)["topic"], "use-help");
    assert!(drawn(&w, "pane.help"));
    assert_eq!((revision(&w), w.state().selection().to_vec()), before);
}

#[test]
fn f1_goes_to_the_topic_of_the_area_from_a_topic_and_works_while_a_shapes_text_is_open_and_leaves_the_edit_open() {
    let mut w = edit_window(SIZE);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    open(&mut w, json!({"topic": "use-help"}));
    assert_eq!(help(&w)["topic"], "use-help");
    let id = shape_ids(&w)[0];
    run_command(&mut w, "window.editText", json!({"id": id}));
    w.rest();
    assert!(w.state().window_state()["editingText"].as_bool().unwrap(), "the text box is open");
    key(&mut w, Key::F1, Modifiers::NONE);
    // The pointer is on the drawing area (F1 takes the topic of what the pointer is on).
    assert_eq!(help(&w)["topic"], "the-window");
    assert!(w.state().window_state()["editingText"].as_bool().unwrap(), "and F1 did not end it");
}

#[test]
fn window_help_takes_one_thing_at_a_time_and_closes_the_pane() {
    let mut w = edit_window(SIZE);
    for params in [
        json!({"topic": "use-help", "search": "x"}),
        json!({"back": true, "forward": true}),
        json!({"anchor": "find"}),
        json!({"topic": 7}),
        json!({"close": "yes"}),
        json!({"nonsense": 1}),
    ] {
        assert!(w.state_mut().execute("window.help", &params).is_err(), "{params} is refused");
    }
    let long = "x".repeat(10_000);
    open(&mut w, json!({"topic": long}));
    assert_eq!(help(&w)["topic"], "home", "an id longer than any of ours is no topic: the home");
    assert!(help(&w)["notFound"].as_str().unwrap().chars().count() <= 80);
    open(&mut w, json!({"close": true}));
    assert!(help(&w).is_null());
    open(&mut w, json!({}));
    assert_eq!(help(&w)["open"], true);
}

#[test]
fn a_search_of_spaces_alone_is_the_home() {
    let mut w = edit_window(SIZE);
    open(&mut w, json!({"search": "   "}));
    assert_eq!(help(&w)["topic"], "home");
    assert!(help(&w)["search"].is_null());
}

#[test]
fn window_pane_opens_the_help_pane_and_it_docks_as_the_others_do() {
    let mut w = edit_window(SIZE);
    run_command(&mut w, "window.pane", json!({"pane": "size_position"}));
    run_command(&mut w, "window.pane", json!({"pane": "help"}));
    w.rest();
    assert_eq!(w.state().window_state()["panes"], json!([["size_position"], ["help"]]));
    run_command(&mut w, "window.paneDock", json!({"pane": "help", "with": "size_position"}));
    w.rest();
    assert_eq!(w.state().window_state()["panes"], json!([["size_position", "help"]]));
    assert!(drawn(&w, "pane.tab.help") && drawn(&w, "help.title"));
    // A tab that is not on top is not drawn, and takes no keys.
    run_command(&mut w, "window.paneTab", json!({"pane": "size_position"}));
    w.rest();
    assert!(!drawn(&w, "help.title"));
}

// ------------------------------------------------------------------------------------------------ the program at the top of the home

/// A percent-encoded text read back.
fn decoded(text: &str) -> String {
    let mut bytes = Vec::new();
    let mut rest = text.bytes();
    while let Some(b) = rest.next() {
        if b == b'%' {
            let hex = [rest.next().unwrap(), rest.next().unwrap()];
            bytes.push(u8::from_str_radix(std::str::from_utf8(&hex).unwrap(), 16).unwrap());
        } else {
            bytes.push(b);
        }
    }
    String::from_utf8(bytes).unwrap()
}

#[test]
fn the_home_names_the_running_version_and_links_to_the_repository_and_to_a_report() {
    let build = BuildInfo::new("v9.8.7-12-gabc1234", "2031");
    let (opener, log) = recorder();
    let mut w = edit_window_with(SIZE, |app| app.with_build_info(build).with_url_opener(opener));
    w.ctx.set_os(OperatingSystem::Nix);
    open(&mut w, json!({}));
    let line = format!("DiaCraft {} (v9.8.7-12-gabc1234)", env!("CARGO_PKG_VERSION"));
    w.get_by_label(&line);
    let (version, links, title) = (rect_of(&w, "help.version"), rect_of(&w, "help.repository"), rect_of(&w, "help.title"));
    assert!(version.bottom() <= links.top() && rect_of(&w, "help.report").bottom() <= title.top(), "the home starts with the line, then the links");
    click_on(&mut w, "help.repository");
    assert_eq!(*log.lock().unwrap(), ["https://github.com/intergrado/diacraft/"]);
    click_on(&mut w, "help.report");
    let urls = log.lock().unwrap().clone();
    assert_eq!(urls.len(), 2, "{urls:?}");
    let (page, body) = urls[1].split_once("?body=").unwrap();
    assert_eq!(page, "https://github.com/intergrado/diacraft/issues/new");
    assert!(body.bytes().all(|b| b.is_ascii_alphanumeric() || b"-._~%".contains(&b)), "{body}");
    assert!(decoded(body).starts_with(&format!("{line}, Linux, English\n\n")), "{}", decoded(body));
    // A topic that is not the home says none of it.
    open(&mut w, json!({"topic": "use-help"}));
    assert!(!drawn(&w, "help.version") && !drawn(&w, "help.report"));
}

// ------------------------------------------------------------------------------------------------ history

#[test]
fn a_link_of_the_home_opens_its_topic_and_alt_left_goes_back_to_the_home() {
    let mut w = edit_window(SIZE);
    open(&mut w, json!({}));
    click_on(&mut w, "help.topic.use-help");
    assert_eq!(help(&w)["topic"], "use-help");
    assert_eq!(help(&w)["title"], "Use help");
    key(&mut w, Key::ArrowLeft, alt());
    assert_eq!(help(&w)["topic"], "home");
    assert!(drawn(&w, "help.topic.use-help"));
}

#[test]
fn back_and_forward_walk_the_places_and_a_new_place_drops_those_ahead() {
    let mut w = edit_window(SIZE);
    open(&mut w, json!({}));
    assert!(!w.state().element("help.back").unwrap().enabled && !w.state().element("help.forward").unwrap().enabled);
    open(&mut w, json!({"topic": "use-help"}));
    open(&mut w, json!({"topic": "get-help"}));
    click_on(&mut w, "help.back");
    assert_eq!(help(&w)["topic"], "use-help");
    assert!(w.state().element("help.forward").unwrap().enabled);
    click_on(&mut w, "help.forward");
    assert_eq!(help(&w)["topic"], "get-help");
    open(&mut w, json!({"back": true}));
    open(&mut w, json!({"topic": "page-setup"}));
    assert_eq!(help(&w)["forward"], false, "the places ahead are dropped");
    click_on(&mut w, "help.home");
    assert_eq!(help(&w)["topic"], "home");
}

#[test]
fn sixty_five_places_keep_sixty_four() {
    let mut w = edit_window(SIZE);
    open(&mut w, json!({}));
    for n in 0..64 {
        let id = if n % 2 == 0 { "use-help" } else { "get-help" };
        w.state_mut().execute("window.help", &json!({"topic": id})).unwrap();
    }
    w.rest();
    assert_eq!(help(&w)["history"], 64);
    for _ in 0..63 {
        assert_eq!(help(&w)["back"], true);
        w.state_mut().execute("window.help", &json!({"back": true})).unwrap();
    }
    w.rest();
    // The home, the first place, was dropped: what is left starts at the second place visited.
    assert_eq!(help(&w)["topic"], "use-help");
    assert_eq!(help(&w)["back"], false);
}

// ------------------------------------------------------------------------------------------------ every topic, and unknown ones

#[test]
fn every_topic_of_the_help_tree_and_the_two_the_program_makes_open_and_are_drawn() {
    let mut w = edit_window(SIZE);
    open(&mut w, json!({}));
    let mut ids: Vec<String> = diacraft_help::embedded().ids().into_iter().map(str::to_owned).collect();
    ids.extend(diacraft_help::host::GENERATED_TOPICS.iter().map(|s| (*s).to_owned()));
    assert!(ids.len() > 20, "the tree is there: {}", ids.len());
    for id in &ids {
        open(&mut w, json!({"topic": id}));
        let answer = help(&w);
        assert_eq!(answer["topic"], *id, "{id}");
        assert!(answer["notFound"].is_null(), "{id} is not found");
        assert!(drawn(&w, "help.title") && !drawn(&w, "help.cannot") && !drawn(&w, "help.notfound"), "{id} is drawn");
    }
}

#[test]
fn a_topic_that_is_not_there_opens_the_home_with_a_line_saying_so() {
    let mut w = edit_window(SIZE);
    open(&mut w, json!({"topic": "no-such-topic"}));
    let answer = help(&w);
    assert_eq!((answer["topic"].as_str(), answer["notFound"].as_str()), (Some("home"), Some("no-such-topic")));
    assert!(drawn(&w, "help.notfound") && drawn(&w, "help.topic.use-help"), "the home, and the line");
}

#[test]
fn a_heading_of_a_topic_is_scrolled_to() {
    let body = format!("{}## Far down {{#far}}\n\nThe end.\n", "A paragraph of the topic.\n\n".repeat(60));
    let fake = Fake::serving(packed(&[home(), topic("long", "Long", "", &body)]));
    let mut w = served(&fake, |app| app);
    open(&mut w, json!({"topic": "long"}));
    let pane = rect_of(&w, "pane.help");
    assert!(rect_of(&w, "help.heading.far").top() > pane.bottom(), "the heading is below the pane");
    open(&mut w, json!({"topic": "long", "anchor": "far"}));
    w.rest();
    assert!(pane.contains(rect_of(&w, "help.heading.far").center()), "the heading is on view");
    // A new place starts at the top.
    open(&mut w, json!({}));
    open(&mut w, json!({"topic": "long"}));
    assert!(pane.contains(rect_of(&w, "help.title").center()));
}

// ------------------------------------------------------------------------------------------------ links

#[test]
fn topic_and_anchor_links_go_there_and_an_unknown_one_opens_the_home() {
    let one = "See [two](topic:two#part), [here](#here) and [gone](topic:gone).\n\n## Here {#here}\n\nHere.\n";
    let fake = Fake::serving(packed(&[home(), topic("one", "One", "", one), topic("two", "Two", "", "## Part {#part}\n\nPart.\n")]));
    let mut w = served(&fake, |app| app);
    open(&mut w, json!({"topic": "one"}));
    click_on(&mut w, "help.link.0");
    assert_eq!((help(&w)["topic"].as_str(), help(&w)["anchor"].as_str()), (Some("two"), Some("part")));
    open(&mut w, json!({"topic": "one"}));
    click_on(&mut w, "help.link.1");
    assert_eq!((help(&w)["topic"].as_str(), help(&w)["anchor"].as_str()), (Some("one"), Some("here")));
    open(&mut w, json!({"topic": "one"}));
    click_on(&mut w, "help.link.2");
    assert_eq!((help(&w)["topic"].as_str(), help(&w)["notFound"].as_str()), (Some("home"), Some("gone")));
}

#[test]
fn only_a_web_address_of_an_allowed_site_is_ever_handed_to_the_browser() {
    let body = "[site](https://diacraft.dev/guides/getting-started) [a](https://diacraft.dev.example/x) [b](https://x@diacraft.dev/) [c](http://diacraft.dev/) [d](file:///etc/passwd)\n";
    let fake = Fake::serving(packed(&[home(), topic("web", "Web", "", body)]));
    let (opener, log) = recorder();
    let mut w = served(&fake, |app| app.with_url_opener(opener));
    open(&mut w, json!({"topic": "web"}));
    assert!(drawn(&w, "help.link.0") && !drawn(&w, "help.link.1"), "the refused four are no links");
    click_on(&mut w, "help.link.0");
    assert_eq!(*log.lock().unwrap(), ["https://diacraft.dev/guides/getting-started"]);
}

#[test]
fn a_link_to_a_control_says_its_label_and_key_and_a_click_shows_it_without_running_it() {
    let body = "[paint](ctl:FormatPainter) and [fit](cmd:view.fitPage) and press [back](key:Alt+Left).\n";
    let fake = Fake::serving(packed(&[home(), topic("ctl", "Controls", "", body)]));
    let mut w = served(&fake, |app| app);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    run_command(&mut w, "window.tab", json!({"tab": "View"}));
    open(&mut w, json!({"topic": "ctl"}));
    w.get_by_label("Format Painter (Ctrl+Shift+P)");
    // The command no control reaches is read with its key and is no link.
    w.get_by_label_contains("Ctrl+Shift+W");
    assert!(!drawn(&w, "help.link.1"));
    let before = revision(&w);
    click_on(&mut w, "help.link.0");
    assert_eq!(w.state().window_state()["tab"], "Home", "the control's tab opened");
    assert!(drawn(&w, "help.outline"), "the control is outlined");
    let outline = rect_of(&w, "help.outline");
    assert!(outline.contains(rect_of(&w, "ribbon.Home.FormatPainter").center()), "around the button");
    assert!(w.state().window_state()["formatPainter"].is_null() || w.state().window_state()["formatPainter"] == json!(false), "nothing ran");
    assert_eq!(revision(&w), before);
    w.advance(Duration::from_millis(1900));
    w.rest();
    assert!(drawn(&w, "help.outline"), "still there before two seconds");
    w.advance(Duration::from_millis(200));
    w.rest();
    assert!(!drawn(&w, "help.outline"), "gone after two");
}

#[test]
fn a_link_to_a_control_whose_tab_is_not_showing_says_so_and_changes_nothing() {
    // A control of the Container Format tab, which shows only while a container is selected.
    let body = "[fit](ctl:FitToContents)\n";
    let fake = Fake::serving(packed(&[home(), topic("ctl", "Controls", "", body)]));
    let mut w = served(&fake, |app| app);
    open(&mut w, json!({"topic": "ctl"}));
    let tab = w.state().window_state()["tab"].clone();
    click_on(&mut w, "help.link.0");
    assert_eq!(w.state().window_state()["tab"], tab);
    assert!(!drawn(&w, "help.outline"));
    let said = w.state().notice().unwrap_or_default().to_owned();
    assert!(said.contains("on the Container Format tab") && said.contains("shows while a container is selected"), "{said}");
}

#[test]
fn on_a_mac_the_link_says_the_macs_key() {
    let fake = Fake::serving(packed(&[home(), topic("ctl", "Controls", "", "[paint](ctl:FormatPainter)\n")]));
    let mut w = served(&fake, |app| app);
    w.ctx.set_os(OperatingSystem::Mac);
    open(&mut w, json!({"topic": "ctl"}));
    // The bundled faces have no Mac signs, so the window writes the words, as its ribbon tips do.
    w.get_by_label("Format Painter (Option+Cmd+C)");
}

// ------------------------------------------------------------------------------------------------ blocks

#[test]
fn a_picture_is_a_caption_a_code_block_copies_and_headings_are_headings() {
    let body = "![The Page Setup dialog](site:page-setup)\n\n```text\ncopy me\n```\n\n## A heading {#a}\n\n- one\n- two\n\n> A note.\n\n| a | b |\n|---|---|\n| 1 | 2 |\n";
    let fake = Fake::serving(packed(&[home(), topic("blocks", "Blocks", "", body)]));
    let mut w = served(&fake, |app| app);
    open(&mut w, json!({"topic": "blocks"}));
    assert!(drawn(&w, "help.caption"), "the alt text is a line, with no picture");
    w.get_by_label("The Page Setup dialog");
    w.get_by_role_and_label(egui::accesskit::Role::Heading, "A heading");
    w.get_by_role_and_label(egui::accesskit::Role::Heading, "Blocks");
    let at = rect_of(&w, "help.copy.0").center();
    click(&mut w, at);
    assert_eq!(copied(&w), ["copy me"]);
}

#[test]
fn a_topic_cut_short_says_so_and_one_too_large_cannot_be_shown() {
    let many = "A line.\n\n".repeat(5_000);
    let huge = "x".repeat(300 * 1024);
    let fake = Fake::serving(packed(&[home(), topic("many", "Many", "", &many), topic("huge", "Huge", "", &huge)]));
    let mut w = served(&fake, |app| app);
    open(&mut w, json!({"topic": "many"}));
    assert!(drawn(&w, "help.cutshort"));
    open(&mut w, json!({"topic": "huge"}));
    assert!(drawn(&w, "help.cannot") && drawn(&w, "pane.help"), "the pane says so and works on");
    open(&mut w, json!({}));
    assert!(drawn(&w, "help.title"));
}

// ------------------------------------------------------------------------------------------------ search

#[test]
fn a_title_match_comes_before_a_body_match_and_back_returns_to_the_results() {
    // Words the two topics the program makes do not hold, which a search reads too.
    let topics =
        [home(), topic("body-only", "Other", "", "The quokka habitat is drawn in one place.\n"), topic("quokka", "Quokka habitat", "", "Text.\n")];
    let fake = Fake::serving(packed(&topics));
    let mut w = served(&fake, |app| app);
    open(&mut w, json!({"search": "quokka habitat"}));
    assert_eq!(help(&w)["results"][0], "quokka");
    assert_eq!(help(&w)["results"][1], "body-only");
    click_on(&mut w, "help.result.1");
    assert_eq!(help(&w)["topic"], "body-only");
    click_on(&mut w, "help.back");
    assert_eq!(help(&w)["search"], "quokka habitat");
    assert!(drawn(&w, "help.result.0"));
}

#[test]
fn typing_in_the_search_box_shows_results_and_enter_opens_the_first() {
    let mut w = edit_window(SIZE);
    open(&mut w, json!({}));
    click_on(&mut w, "help.search");
    for letter in ["u", "s", "e", " ", "h", "e", "l", "p"] {
        crate::editing::type_text(&mut w, letter);
    }
    w.rest();
    assert_eq!(help(&w)["search"], "use help");
    assert_eq!(help(&w)["results"][0], "use-help", "{}", help(&w));
    // One step of the history for the whole search.
    assert_eq!(help(&w)["history"], 2);
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(help(&w)["topic"], "use-help");
    click_on(&mut w, "help.back");
    assert_eq!(help(&w)["search"], "use help");
}

#[test]
fn a_search_that_finds_nothing_says_so_with_a_link_to_the_home() {
    let mut w = edit_window(SIZE);
    open(&mut w, json!({"search": "zzqxzzqx"}));
    assert!(drawn(&w, "help.noresult"));
    click_on(&mut w, "help.result.home");
    assert_eq!(help(&w)["topic"], "home");
}

#[test]
fn a_long_paste_into_the_search_is_cut_to_255_characters() {
    let mut w = edit_window(SIZE);
    open(&mut w, json!({"search": "a".repeat(100_000)}));
    assert_eq!(help(&w)["search"].as_str().unwrap().len(), 255);
    assert!(drawn(&w, "help.noresult") || drawn(&w, "help.result.0"));
}

// ------------------------------------------------------------------------------------------------ the published page

#[test]
fn open_on_the_website_shows_for_a_published_topic_and_only_then() {
    let description = format!("description: {}\n", "d".repeat(150));
    let fake = Fake::serving(packed(&[
        home(),
        topic("page-setup", "Page setup", &format!("site: yes\n{description}"), "Text.\n"),
        topic("secret", "Secret", "", "Text.\n"),
    ]));
    let (opener, log) = recorder();
    let mut w = served(&fake, |app| app.with_url_opener(opener));
    open(&mut w, json!({"topic": "secret"}));
    assert!(!drawn(&w, "help.open_site"));
    open(&mut w, json!({"topic": "page-setup"}));
    click_on(&mut w, "help.open_site");
    assert_eq!(*log.lock().unwrap(), ["https://diacraft.dev/help/page-setup"]);
}

// ------------------------------------------------------------------------------------------------ the keys

#[test]
fn ctrl_p_with_the_pane_focused_shows_the_drawings_print_view() {
    let mut w = edit_window(SIZE);
    open(&mut w, json!({"topic": "use-help"}));
    click_on(&mut w, "help.title");
    assert_eq!(help(&w)["keys"], true);
    key(&mut w, Key::P, ctrl());
    assert_eq!(w.state().window_state()["backstage"], "Print");
}

#[test]
fn while_the_pane_has_the_keyboard_the_arrows_scroll_it_and_leave_the_shapes_alone() {
    let body = "A paragraph of the topic.\n\n".repeat(80);
    let fake = Fake::serving(packed(&[home(), topic("long", "Long", "", &body)]));
    let mut w = served(&fake, |app| app);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    open(&mut w, json!({"topic": "long"}));
    click_on(&mut w, "help.title");
    let (shape, count) = (shape_ids(&w)[0], shape_ids(&w).len());
    let frame = crate::editing::frame_of(&w, shape);
    let top = rect_of(&w, "help.title").top();
    key(&mut w, Key::ArrowDown, Modifiers::NONE);
    assert!(rect_of(&w, "help.title").top() < top, "a line down");
    key(&mut w, Key::PageDown, Modifiers::NONE);
    assert!(rect_of(&w, "help.title").top() < top - 100.0, "a page down");
    key(&mut w, Key::PageUp, Modifiers::NONE);
    key(&mut w, Key::ArrowUp, Modifiers::NONE);
    assert!((rect_of(&w, "help.title").top() - top).abs() < 1.0, "back at the top");
    key(&mut w, Key::Delete, Modifiers::NONE);
    assert_eq!(shape_ids(&w).len(), count, "Delete is not the drawing's while the pane has the keyboard");
    assert_eq!(crate::editing::frame_of(&w, shape), frame, "and the arrows moved no shape");
    // A press on the drawing gives the keyboard back to it.
    let on_page = crate::editing::at(&w, 1.0, 1.0);
    click(&mut w, on_page);
    w.rest();
    assert_eq!(help(&w)["keys"], false);
}

#[test]
fn ctrl_c_with_text_of_the_pane_selected_does_not_copy_the_drawing() {
    let mut w = edit_window(SIZE);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    open(&mut w, json!({"topic": "use-help"}));
    click_on(&mut w, "help.title");
    let clip = |w: &Window| w.state().session().clipboard().is_some_and(|c| !c.is_empty());
    assert!(!clip(&w));
    w.input_mut().events.push(egui::Event::Copy);
    w.step();
    assert!(!clip(&w), "the shape selected was not copied");
}

#[test]
fn text_of_a_topic_can_be_selected_and_copied() {
    let fake = Fake::serving(packed(&[home(), topic("select", "Select", "", "Words to select and copy from the pane.\n")]));
    let mut w = served(&fake, |app| app);
    open(&mut w, json!({"topic": "select"}));
    let title = rect_of(&w, "help.title");
    // A drag across the paragraph under the title.
    let y = title.bottom() + 20.0;
    let from = egui::pos2(title.left(), y);
    crate::support::drag(&mut w, from, egui::vec2(180.0, 0.0));
    w.input_mut().events.push(egui::Event::Copy);
    w.step();
    let said = copied(&w).join("");
    assert!(said.contains("Words"), "the selected words are copied: {said:?}");
}

// ------------------------------------------------------------------------------------------------ the topics the program makes

#[test]
fn the_keyboard_shortcuts_topic_lists_the_windows_keys_for_the_system() {
    for (os, key) in [(OperatingSystem::Nix, "Ctrl+Shift+W"), (OperatingSystem::Mac, "Cmd+0")] {
        let mut w = edit_window(SIZE);
        w.ctx.set_os(os);
        open(&mut w, json!({"topic": "keyboard-shortcuts"}));
        assert_eq!(help(&w)["title"], "Keyboard shortcuts");
        assert!(w.query_all_by_label_contains(key).next().is_some(), "{os:?}: {key} is listed");
    }
}

#[test]
fn the_all_commands_topic_lists_the_ribbons_commands() {
    let mut w = edit_window(SIZE);
    open(&mut w, json!({"topic": "all-commands"}));
    assert_eq!(help(&w)["title"], "All commands");
    w.get_by_role_and_label(egui::accesskit::Role::Heading, "Home");
    assert!(w.query_all_by_label_contains("Format Painter").next().is_some());
}

// ------------------------------------------------------------------------------------------------ the browser version

#[test]
fn the_help_file_is_asked_for_when_help_opens_and_until_it_comes_the_pane_says_so() {
    let fake = Arc::new(Fake::default());
    let mut w = served(&fake, |app| app);
    assert_eq!(fake.wanted(), 0, "nothing is fetched before help is opened");
    open(&mut w, json!({}));
    assert!(fake.wanted() > 0);
    assert!(drawn(&w, "help.loading"));
    fake.answer(packed(&[home()]));
    open(&mut w, json!({}));
    assert!(drawn(&w, "help.title") && !drawn(&w, "help.loading"));
    assert!(drawn(&w, "help.version") && drawn(&w, "help.repository") && drawn(&w, "help.report"), "the browser's home has them too");
    assert!(fake.released() > 0, "the bytes are let go once read");
}

#[test]
fn a_late_missing_damaged_or_oversized_file_is_said_in_words_with_try_again() {
    // Late: nothing comes for thirty seconds.
    let fake = Arc::new(Fake::default());
    let mut w = served(&fake, |app| app);
    open(&mut w, json!({}));
    w.advance(Duration::from_secs(31));
    w.rest();
    assert!(drawn(&w, "help.failed") && drawn(&w, "help.retry"));
    // Missing, wrong digest, wrong size: the host's words.
    for words in [
        "the help could not be fetched (the server answered 404)",
        "the help does not match the digest in the manifest (the download is damaged)",
        "the help came longer than the manifest says (9 bytes, not 8)",
    ] {
        let fake = Fake::serving(Fetch::Failed(words.to_owned()));
        let mut w = served(&fake, |app| app);
        open(&mut w, json!({}));
        assert!(drawn(&w, "help.failed"), "{words}");
        w.get_by_label_contains(words);
        fake.answer(packed(&[home()]));
        click_on(&mut w, "help.retry");
        assert!(fake.released() > 0, "the failed fetch was let go");
        assert!(drawn(&w, "help.title"), "{words}: the second try works");
    }
    // A file that is not a packed help file, and one that is larger than a help file may be.
    for bytes in [b"<html>nonsense</html>".to_vec(), vec![b'x'; 5 << 20]] {
        let fake = Fake::serving(Fetch::Ready(Bytes::Shared(Arc::from(bytes))));
        let mut w = served(&fake, |app| app);
        open(&mut w, json!({}));
        assert!(drawn(&w, "help.failed") && drawn(&w, "help.retry"));
        // The rest of the window works on.
        run_command(&mut w, "view.zoom", json!({"percent": 200}));
    }
}

#[test]
fn english_help_carries_no_translation_line() {
    let mut w = edit_window(SIZE);
    for params in [json!({}), json!({"topic": "use-help"}), json!({"search": "help"})] {
        open(&mut w, params);
        assert!(w.query_all_by_label_contains("Translated with AI").next().is_none());
    }
}
