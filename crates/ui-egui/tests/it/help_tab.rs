//! The Help tab's six buttons, Feedback, What's New and the notice after an update.
//! Nothing here needs a network: a recorder stands where the system's browser is.

use std::sync::{Arc, Mutex};

use diacraft_engine::Session;
use diacraft_engine::build_info::BuildInfo;
use diacraft_engine::prefs::SCHEMA_VERSION;
use diacraft_ui_egui::prefs_host::{LocaleSource, MemoryHost, Profile, WindowPrefs};
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::ribbon::spec::all_tabs;
use diacraft_ui_egui::splash::SplashKind;
use diacraft_ui_egui::{DiacraftApp, UrlOpener};
use eframe::App;
use egui::os::OperatingSystem;
use egui::{Key, Modifiers, Pos2};
use egui_kittest::kittest::Queryable;
use serde_json::{Value, json};

use crate::editing::{drag_tile_to, edit_window, edit_window_with};
use crate::keytips::{alt_tap, keys_shown, linux_window, typed};
use crate::splash::PROJECT_URL;
use crate::support::{Rest, Window, call, click, controlled_with, elements_named, run_command, window};

const SIZE: [f32; 2] = [1280.0, 900.0];

/// The version of this build, which Feedback and What's New name.
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The address a new issue of the public repository starts with.
const NEW_ISSUE: &str = "https://github.com/intergrado/diacraft/issues/new?body=";

/// The six buttons of the Help tab, in the order of R40: id and caption.
const BUTTONS: [(&str, &str); 6] = [
    ("Help", "Help"),
    ("ContactUs", "Contact Support"),
    ("OfficeFeedbackHelpTab", "Feedback"),
    ("ShowTraining", "Show Training"),
    ("WhatsNewRecentUpdates", "What's New"),
    ("AboutDiaCraft", "About DiaCraft"),
];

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

fn handed(log: &Log) -> Vec<String> {
    log.lock().unwrap().clone()
}

fn build() -> BuildInfo {
    BuildInfo::new("v9.8.7-12-gabc1234", "2031")
}

/// A window with a drawing, a recorder for the browser and a build of the test's own, on Linux.
fn with_opener() -> (Window, Log) {
    let (opener, log) = recorder();
    let w = edit_window_with(SIZE, |app| app.with_build_info(build()).with_url_opener(opener));
    w.ctx.set_os(OperatingSystem::Nix);
    (w, log)
}

fn help_tab(w: &mut Window) {
    run_command(w, "window.tab", json!({"tab": "Help"}));
}

fn centre(w: &Window, name: &str) -> Pos2 {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn: {:?}", elements_named(w, ""))).rect.center()
}

fn press(w: &mut Window, name: &str) {
    let at = centre(w, name);
    click(w, at);
    w.rest();
}

fn help(w: &Window) -> Value {
    w.state().window_state()["help"].clone()
}

fn revision(w: &Window) -> u64 {
    w.state().session().revision()
}

/// The text a percent-encoded body stands for.
fn decoded(body: &str) -> String {
    let bytes = body.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            out.push(u8::from_str_radix(&body[i + 1..i + 3], 16).unwrap());
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).unwrap()
}

// ------------------------------------------------------------------------------------------------ the tab

#[test]
fn the_help_tab_is_one_group_of_six_buttons_in_the_order_of_the_spec_with_no_feedback_icon() {
    let tab = all_tabs().into_iter().find(|t| t.label == "Help").unwrap();
    let [group] = tab.groups else { panic!("the Help tab has {} groups", tab.groups.len()) };
    assert_eq!((group.id, group.label), ("GroupHelpAndSupport", "Help & Support"));
    let listed: Vec<(&str, &str)> = group.top_level().iter().map(|c| (c.id, c.label)).collect();
    assert_eq!(listed, BUTTONS);
    let mut w = edit_window(SIZE);
    help_tab(&mut w);
    let drawn: Vec<String> = elements_named(&w, "ribbon.Help.group.").into_iter().map(|e| e.0).collect();
    assert_eq!(drawn, ["ribbon.Help.group.Help & Support"]);
    // Left to right and top to bottom is the order of the list: Help alone, then two stacks.
    let mut places: Vec<(&str, Pos2)> = BUTTONS.iter().map(|(id, _)| (*id, centre(&w, &format!("ribbon.Help.{id}")))).collect();
    places.sort_by(|a, b| a.1.x.total_cmp(&b.1.x).then(a.1.y.total_cmp(&b.1.y)));
    assert_eq!(places.iter().map(|p| p.0).collect::<Vec<_>>(), BUTTONS.iter().map(|b| b.0).collect::<Vec<_>>());
    for (id, _) in BUTTONS {
        assert!(w.state().element(&format!("ribbon.Help.{id}")).unwrap().enabled, "{id} runs");
    }
    assert!(w.state().element("ribbon.Help.OfficeFeedbackIcon").is_none(), "no button for the icon");
}

#[test]
fn contact_support_show_training_whats_new_and_help_each_open_the_pane_on_their_topic() {
    let (mut w, log) = with_opener();
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    help_tab(&mut w);
    let before = revision(&w);
    for (id, topic, title) in [
        ("ContactUs", "get-help", "Get help"),
        ("ShowTraining", "learn", "Learn DiaCraft"),
        ("WhatsNewRecentUpdates", "whats-new", "What's New"),
        ("Help", "home", "DiaCraft help"),
    ] {
        press(&mut w, &format!("ribbon.Help.{id}"));
        assert_eq!(help(&w)["topic"], topic, "{id}");
        assert_eq!(help(&w)["title"], title, "{id}");
        assert!(help(&w)["notFound"].is_null(), "{id}: the topic is there");
        assert_eq!(w.state().ui_panics(), 0, "{id}: the frame was cut short (a character no face draws?)");
    }
    assert_eq!(revision(&w), before, "the drawing is as it was");
    assert!(handed(&log).is_empty(), "no button opened a browser where a topic was chosen: {:?}", handed(&log));
}

#[test]
fn about_diacraft_shows_the_about_panel_with_the_version_and_the_release() {
    let (mut w, log) = with_opener();
    help_tab(&mut w);
    let before = revision(&w);
    press(&mut w, "ribbon.Help.AboutDiaCraft");
    assert_eq!(w.state().splash_kind(), Some(SplashKind::About));
    assert_eq!(revision(&w), before);
    assert!(handed(&log).is_empty());
    assert!(help(&w).is_null(), "no pane opened");
}

/// The panel About DiaCraft opens shows this build's version and release, and a GitHub link inside the picture's text zone; a person's click on the link hands the
/// project's repository to the browser and leaves the panel up, with the drawing as it was.
#[test]
fn about_diacraft_shows_a_github_link_that_opens_the_repository() {
    let (mut w, log) = with_opener();
    help_tab(&mut w);
    press(&mut w, "ribbon.Help.AboutDiaCraft");
    assert_eq!(w.state().splash_kind(), Some(SplashKind::About));
    w.get_by_label(&format!("DiaCraft {VERSION}"));
    w.get_by_label_contains("v9.8.7-12-gabc1234");
    w.get_by_label("GitHub");
    let rect = |name: &str| w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect;
    let (zone, link) = (rect("splash.zone"), rect("splash.link.project"));
    assert!(zone.expand(0.6).contains_rect(link), "the GitHub link {link:?} is inside the text zone {zone:?}");
    let before = revision(&w);
    press(&mut w, "splash.link.project");
    assert_eq!(handed(&log), [PROJECT_URL]);
    assert_eq!(w.state().splash_kind(), Some(SplashKind::About), "the link does not dismiss the panel");
    assert_eq!(revision(&w), before, "the drawing is as it was");
}

#[test]
fn alt_e_a_reaches_about_diacraft_from_the_keyboard() {
    let mut w = linux_window([1280.0, 800.0]);
    alt_tap(&mut w);
    typed(&mut w, Key::E, "e");
    assert!(keys_shown(&w).iter().any(|k| k == "A"), "a box for A on the Help tab: {:?}", keys_shown(&w));
    typed(&mut w, Key::A, "a");
    w.rest();
    assert_eq!(w.state().splash_kind(), Some(SplashKind::About));
}

// ------------------------------------------------------------------------------------------------ Feedback

/// The address `app.feedback` answers without opening it.
fn address(w: &mut Window) -> String {
    let answer = w.state_mut().execute("app.feedback", &json!({"open": false})).unwrap();
    assert_eq!(answer["opened"], false, "{answer}");
    answer["url"].as_str().unwrap().to_owned()
}

#[test]
fn app_feedback_answers_a_new_issue_with_the_version_the_release_the_system_and_the_language() {
    let (mut w, log) = with_opener();
    let url = address(&mut w);
    let body = url.strip_prefix(NEW_ISSUE).unwrap_or_else(|| panic!("{url}"));
    assert!(body.len() <= 1_500, "{} bytes", body.len());
    assert!(body.bytes().all(|b| b.is_ascii_alphanumeric() || b"-._~%".contains(&b)), "only unreserved characters and escapes: {body}");
    let words = decoded(body);
    assert!(words.starts_with(&format!("DiaCraft {VERSION} (v9.8.7-12-gabc1234), Linux, English\n\n")), "{words:?}");
    assert!(words.lines().any(|line| line.starts_with("### ")), "a heading for the person's words: {words:?}");
    assert!(words.ends_with('\n'), "the person writes under it");
    w.rest();
    assert!(handed(&log).is_empty(), "open: false opens nothing: {:?}", handed(&log));
}

#[test]
fn app_feedback_with_no_parameters_asks_the_browser_for_that_address_and_nothing_else() {
    let (mut w, log) = with_opener();
    let url = address(&mut w);
    let answer = w.state_mut().execute("app.feedback", &json!({})).unwrap();
    assert_eq!(answer["url"], url.as_str());
    assert_eq!(answer["opened"], true, "{answer}");
    w.rest();
    assert_eq!(handed(&log), [url]);
    for wrong in [json!({"open": "yes"}), json!({"nonsense": true}), json!({"open": 1})] {
        assert!(w.state_mut().execute("app.feedback", &wrong).is_err(), "{wrong} is refused");
    }
}

#[test]
fn the_ribbons_feedback_button_opens_that_address() {
    let (mut w, log) = with_opener();
    let url = address(&mut w);
    help_tab(&mut w);
    press(&mut w, "ribbon.Help.OfficeFeedbackHelpTab");
    assert_eq!(handed(&log), [url]);
}

#[test]
fn the_file_views_rail_has_feedback_between_account_and_options_and_gives_the_same_address() {
    let (mut w, log) = with_opener();
    let url = address(&mut w);
    run_command(&mut w, "window.backstage", json!({"page": "Home"}));
    let (account, feedback, options) = (centre(&w, "backstage.Account"), centre(&w, "backstage.Feedback"), centre(&w, "backstage.Options"));
    assert!(account.y < feedback.y && feedback.y < options.y, "between Account and Options: {account:?} {feedback:?} {options:?}");
    assert!(w.state().element("backstage.Feedback").unwrap().enabled);
    press(&mut w, "backstage.Feedback");
    assert_eq!(handed(&log), [url]);
}

#[test]
fn the_help_homes_report_link_runs_app_feedback() {
    let (mut w, log) = with_opener();
    let url = address(&mut w);
    run_command(&mut w, "window.help", json!({}));
    press(&mut w, "help.report");
    assert_eq!(handed(&log), [url]);
}

#[test]
fn a_programs_call_answers_the_address_and_opens_nothing() {
    let (opener, log) = recorder();
    let (mut w, tx) = controlled_with(|app| app.with_url_opener(opener).with_build_info(build()));
    call(&mut w, &tx, "engine.execute", json!({"command": "file.new"})).unwrap();
    let answer = call(&mut w, &tx, "engine.execute", json!({"command": "app.feedback"})).unwrap();
    assert!(answer["url"].as_str().unwrap().starts_with(NEW_ISSUE), "{answer}");
    assert_eq!(answer["opened"], false, "only a person opens an address: {answer}");
    assert!(answer["note"].as_str().unwrap().contains("person"), "{answer}");
    call(&mut w, &tx, "engine.execute", json!({"command": "window.tab", "params": {"tab": "Help"}})).unwrap();
    w.rest();
    call(&mut w, &tx, "ui.click", json!({"element": "ribbon.Help.OfficeFeedbackHelpTab"})).unwrap();
    w.rest();
    w.rest();
    assert!(handed(&log).is_empty(), "a program's click opens nothing: {:?}", handed(&log));
    assert!(w.state().notice().unwrap_or_default().contains("person"), "{:?}", w.state().notice());
}

// ------------------------------------------------------------------------------------------------ after an update

fn notice_words() -> String {
    format!("DiaCraft was updated to {VERSION}. What's new")
}

/// A window whose settings last recorded `recorded` (`None`: no settings yet), started as the programs start it, with `before` said at the start.
fn started(host: &Arc<MemoryHost>, before: Option<&str>) -> Window {
    let (profile, _) = Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None));
    let session = diacraft_testkit::fixtures::landscape_session();
    let mut app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer());
    if let Some(before) = before {
        app = app.with_notice(before);
    }
    let mut w = window(app.with_prefs(profile).with_update_notice(), SIZE);
    w.rest();
    w
}

fn recorded_host(recorded: Option<&str>) -> Arc<MemoryHost> {
    let host = Arc::new(MemoryHost::default());
    if let Some(version) = recorded {
        host.set_config(&format!("schema_version = {SCHEMA_VERSION}\n[interface]\nlast_seen_version = \"{version}\"\n"));
    }
    host
}

/// What the settings hold once the window has closed.
fn recorded_after(host: &Arc<MemoryHost>, w: &mut Window) -> String {
    w.state_mut().on_exit();
    host.config_text().unwrap_or_default()
}

fn recorded_line(version: &str) -> String {
    format!("last_seen_version = \"{version}\"")
}

#[test]
fn the_first_start_after_an_update_says_so_once_and_its_link_opens_whats_new() {
    let host = recorded_host(Some("0.0.1"));
    let mut w = started(&host, None);
    assert_eq!(w.state().notice(), Some(notice_words().as_str()));
    assert!(help(&w).is_null(), "no pane opens by itself");
    press(&mut w, "status.notice");
    assert_eq!(help(&w)["topic"], "whats-new");
    assert!(recorded_after(&host, &mut w).contains(&recorded_line(VERSION)), "the version is recorded");
    let w = started(&host, None);
    assert_eq!(w.state().notice(), None, "a second start says nothing");
}

/// A first install, where no settings existed, says nothing and records its version, so that the start after it is no update.
#[test]
fn a_first_install_records_the_version_and_says_nothing() {
    let host = recorded_host(None);
    let mut w = started(&host, None);
    assert_eq!(w.state().notice(), None);
    assert!(help(&w).is_null());
    assert!(recorded_after(&host, &mut w).contains(&recorded_line(VERSION)));
    let w = started(&host, None);
    assert_eq!(w.state().notice(), None, "and the start after it says nothing either");
}

#[test]
fn an_older_build_says_nothing_and_leaves_the_newer_version_recorded() {
    let host = recorded_host(Some("999.0.0"));
    let mut w = started(&host, None);
    assert_eq!(w.state().notice(), None);
    assert!(recorded_after(&host, &mut w).contains(&recorded_line("999.0.0")));
}

/// Settings that exist and record no version are an update from an older DiaCraft (the owner's ruling): it says so once and then records its version.
#[test]
fn settings_with_no_recorded_version_count_as_an_update_from_an_older_diacraft() {
    let host = Arc::new(MemoryHost::default());
    host.set_config(&format!("schema_version = {SCHEMA_VERSION}\n[interface]\nrecent_count = 7\n"));
    let mut w = started(&host, None);
    assert_eq!(w.state().notice(), Some(notice_words().as_str()));
    assert!(help(&w).is_null(), "no pane opens by itself");
    let text = recorded_after(&host, &mut w);
    assert!(
        text.contains(&recorded_line(VERSION)) && text.contains("recent_count = 7"),
        "the version is recorded and what the person set stays:\n{text}"
    );
    let w = started(&host, None);
    assert_eq!(w.state().notice(), None, "a second start says nothing");
}

/// A recorded value that is no version is no recorded version: in settings that exist it is the same update.
#[test]
fn a_recorded_version_that_is_not_one_counts_as_none() {
    for nonsense in ["latest", "1.2", "1.2.3.4", "9999999999999999999.0.0", "-1.0.0", ""] {
        let host = recorded_host(Some(nonsense));
        let mut w = started(&host, None);
        assert_eq!(w.state().notice(), Some(notice_words().as_str()), "{nonsense:?}");
        assert!(recorded_after(&host, &mut w).contains(&recorded_line(VERSION)), "{nonsense:?}");
    }
}

#[test]
fn a_start_with_another_notice_keeps_the_update_for_the_next_start() {
    let host = recorded_host(Some("0.0.1"));
    let mut w = started(&host, Some("Something else a person should read"));
    assert_eq!(w.state().notice(), Some("Something else a person should read"));
    assert!(recorded_after(&host, &mut w).contains(&recorded_line("0.0.1")), "not yet said, so not yet recorded");
    let w = started(&host, None);
    assert_eq!(w.state().notice(), Some(notice_words().as_str()));
}

#[test]
fn a_window_with_no_settings_says_nothing_of_updates() {
    let app = DiacraftApp::new(Session::new(), None).with_update_notice();
    let mut w = window(app, SIZE);
    w.step();
    assert_eq!(w.state().notice(), None);
}

#[test]
fn the_notice_goes_with_the_next_thing_done() {
    let host = recorded_host(Some("0.0.1"));
    let mut w = started(&host, None);
    assert!(w.state().notice().is_some());
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    assert_eq!(w.state().notice(), None);
}

#[test]
fn the_key_f1_still_opens_the_home_while_the_notice_is_up() {
    let host = recorded_host(Some("0.0.1"));
    let mut w = started(&host, None);
    crate::editing::key(&mut w, Key::F1, Modifiers::NONE);
    assert_eq!(help(&w)["topic"], "home");
}

/// Pictures of the Help tab, the File view's rail, What's New and the notice after an update, written to the folder `HELP_TAB_DUMP` names, for a person to look at: narrow
/// and wide, in each theme. Not a test of anything.
#[test]
#[ignore = "writes pictures of the Help tab to HELP_TAB_DUMP, for a person to look at"]
fn a_look_at_the_help_tab() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("HELP_TAB_DUMP").expect("HELP_TAB_DUMP names the folder to write to"));
    for (size, width) in [([760.0_f32, 620.0_f32], "narrow"), ([1280.0, 800.0], "wide")] {
        for theme in ["light", "dark"] {
            let textures = Textures::default();
            let host = recorded_host(Some("0.0.1"));
            let (profile, _) = Profile::<WindowPrefs>::open_host(host, LocaleSource::Fixed(None));
            let session = diacraft_testkit::fixtures::landscape_session();
            let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()).with_prefs(profile).with_update_notice();
            let mut w = egui_kittest::Harness::builder().with_size(size).with_step_dt(1.0 / 60.0).renderer(textures.clone()).build_eframe(|_| {
                app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline())
            });
            let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{width}-{theme}-{name}.png")), paint(w, &textures));
            w.rest();
            shot(&w, "1-update-notice");
            run_command(&mut w, "window.theme", json!({ "theme": theme }));
            run_command(&mut w, "window.tab", json!({"tab": "Help"}));
            shot(&w, "2-help-tab");
            press(&mut w, "ribbon.Help.WhatsNewRecentUpdates");
            shot(&w, "3-whats-new");
            press(&mut w, "ribbon.Help.ContactUs");
            shot(&w, "4-get-help");
            press(&mut w, "ribbon.Help.AboutDiaCraft");
            shot(&w, "5-about");
            run_command(&mut w, "app.about", json!({"close": true}));
            run_command(&mut w, "window.backstage", json!({"page": "Home"}));
            shot(&w, "6-file-view");
        }
    }
}
