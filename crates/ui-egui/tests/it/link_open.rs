//! Opening a web or mail address from the window. The pointer is given to egui as a person's would be,
//! and what a program does goes through the control channel. **No test opens a browser**: the window is given an opener that writes down what it is handed.

use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

use diacraft_engine::Session;
use diacraft_engine::prefs::{Location, OpenOptions};
use diacraft_ui_egui::prefs_host::{LocaleSource, Profile, WindowPrefs};
use diacraft_ui_egui::splash::{APACHE_URL, MIT_URL, SplashKind};
use diacraft_ui_egui::{ActivationTokens, DiacraftApp, OpenError, UrlOpener};
use egui::{Modifiers, OutputCommand, Pos2};
use egui_kittest::kittest::Queryable;
use serde_json::{Value as Json, json};

use crate::editing::{at, click_with, edit_window_with, hold};
use crate::splash::PROJECT_URL;
use crate::support::{Rest, TempDir, Window, button, call, controlled_with, move_to, run_command, window};

/// The addresses an opener was handed, in order.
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

fn state(w: &Window) -> Json {
    w.state().window_state()
}

fn notice(w: &Window) -> String {
    w.state().notice().unwrap_or_default().to_owned()
}

/// The text the last frame asked the system to put on its clipboard.
fn copied(w: &Window) -> Vec<String> {
    w.output().platform_output.commands.iter().filter_map(|c| if let OutputCommand::CopyText(t) = c { Some(t.clone()) } else { None }).collect()
}

/// Whether the last frame asked egui to open an address, which a window with an opener never does.
fn asked_egui_to_open(w: &Window) -> bool {
    w.output().platform_output.commands.iter().any(|c| matches!(c, OutputCommand::OpenUrl(_)))
}

fn drop_rectangle(w: &mut Window, x: f64, y: f64) -> u32 {
    let id = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": x, "y": y})).unwrap()["id"].as_u64().unwrap();
    u32::try_from(id).unwrap()
}

/// Gives shape `id` this one link, and clears the selection, so that a Ctrl+click follows it.
fn link(w: &mut Window, id: u32, address: &str) {
    w.state_mut().execute("hyperlink.set", &json!({"id": id, "links": [{"address": address}]})).unwrap();
    w.state_mut().execute("edit.select", &json!({"ids": []})).unwrap();
    w.rest();
}

/// A window with an opener that writes down, and one rectangle at (3, 6) with the link `address`.
fn linked(address: &str) -> (Window, Log, u32) {
    linked_with(address, |app| app)
}

fn linked_with(address: &str, build: impl FnOnce(DiacraftApp) -> DiacraftApp) -> (Window, Log, u32) {
    let (opener, log) = recorder();
    let mut w = edit_window_with([1400.0, 900.0], |app| build(app.with_url_opener(opener)));
    let id = drop_rectangle(&mut w, 3.0, 6.0);
    link(&mut w, id, address);
    (w, log, id)
}

/// Hands the queued synthetic input to the window a frame at a time, as the desktop app does, until none is left.
fn pump(w: &mut Window) {
    for _ in 0..40 {
        let events = w.state_mut().next_input_frame();
        let idle = events.is_empty();
        w.input_mut().events.extend(events);
        w.step();
        if idle && w.state().pending_input() == 0 {
            break;
        }
    }
    w.rest();
}

/// A window whose control channel the test feeds, with a new drawing, and one rectangle at (3, 3) with the link `address`.
fn controlled_linked(
    address: &str,
    build: impl FnOnce(DiacraftApp) -> DiacraftApp,
) -> (Window, mpsc::Sender<diacraft_ui_egui::ControlRequest>, Log, u32) {
    let (opener, log) = recorder();
    let (mut w, tx) = controlled_with(|app| build(app.with_url_opener(opener)));
    call(&mut w, &tx, "engine.execute", json!({"command": "file.new", "params": {}})).unwrap();
    w.rest();
    let id = drop_rectangle(&mut w, 3.0, 3.0);
    link(&mut w, id, address);
    (w, tx, log, id)
}

fn follow_by_channel(w: &mut Window, tx: &mpsc::Sender<diacraft_ui_egui::ControlRequest>, id: u32) -> Result<Json, String> {
    let answer = call(w, tx, "engine.execute", json!({"command": "window.followLink", "params": {"id": id}}));
    pump(w);
    answer
}

// ---- the person's click -------------------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_ctrl_click_hands_each_listed_scheme_to_the_system_as_the_engine_wrote_it() {
    let (mut w, log, id) = linked("https://example.org/a");
    for (address, written) in [
        ("http://example.org/a b", "http://example.org/a%20b"),
        ("https://example.org/a", "https://example.org/a"),
        ("ftp://files.example.org/pub", "ftp://files.example.org/pub"),
        ("ftps://files.example.org/pub", "ftps://files.example.org/pub"),
        ("ftp://anonymous@files.example.org/pub", "ftp://anonymous@files.example.org/pub"),
        ("mailto:a@example.org?subject=hi there", "mailto:a@example.org?subject=hi%20there"),
        ("HtTpS://Example.org/M", "HtTpS://Example.org/M"),
        ("MailTo:a@example.org", "mailto:a@example.org"),
    ] {
        log.lock().unwrap().clear();
        link(&mut w, id, address);
        click_with(&mut w, (3.0, 6.0), Modifiers::COMMAND);
        assert_eq!(handed(&log), [written], "{address}");
        assert_eq!(state(&w)["openedUrl"], written, "{address}");
        assert!(!asked_egui_to_open(&w));
    }
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_ctrl_click_on_an_address_a_click_does_not_open_hands_nothing_over_and_says_why() {
    let (mut w, log, id) = linked("https://example.org/a");
    for address in [
        "file:///etc/hosts",
        "FiLe:///etc/hosts",
        "\\\\server\\share\\x",
        "javascript:alert(1)",
        "JaVaScRiPt:alert(1)",
        "data:text/html,x",
        "vbscript:msgbox(1)",
        "ms-msdt:/id",
        "smb://server/share",
        "-https://example.org/",
        "https://example.com@evil.example/",
        "http://user:secret@evil.example/",
        "https:\\\\host\\share",
        "https://host\\..\\x",
        "https://@example.org/",
    ] {
        link(&mut w, id, address);
        click_with(&mut w, (3.0, 6.0), Modifiers::COMMAND);
        assert!(handed(&log).is_empty(), "{address}: {:?}", handed(&log));
        assert!(state(&w)["openedUrl"].is_null(), "{address}");
        assert!(!asked_egui_to_open(&w), "{address}");
        assert!(notice(&w).contains("not followed"), "{address}: {}", notice(&w));
    }
    assert_eq!(w.state().ui_panics(), 0);
}

/// An address the engine writes but the window's last check refuses (a very long one: 3,000 spaces are 9,000 bytes once written) is refused in words.
#[test]
fn the_last_check_refuses_in_words_what_a_follow_wrote() {
    let long = format!("https://example.org/{}x", " ".repeat(3000));
    let (mut w, log, _) = linked(&long);
    click_with(&mut w, (3.0, 6.0), Modifiers::COMMAND);
    assert!(handed(&log).is_empty());
    assert!(state(&w)["openedUrl"].is_null());
    assert!(notice(&w).contains("not opened") && notice(&w).contains("8192"), "{}", notice(&w));
}

#[test]
fn a_person_opens_a_licence_name_of_the_splash_and_a_programs_click_does_not() {
    for (name, url) in [("splash.link.mit", MIT_URL), ("splash.link.apache", APACHE_URL)] {
        let (opener, log) = recorder();
        let mut w = window(DiacraftApp::new(Session::new(), None).with_start_splash().with_url_opener(opener), [1280.0, 800.0]);
        w.rest();
        let at = w.state().element(name).unwrap().rect.center();
        crate::support::click(&mut w, at);
        w.rest();
        assert_eq!(handed(&log), [url], "{name}");

        let (opener, log) = recorder();
        let (mut w, tx) = controlled_with(|app| app.with_start_splash().with_url_opener(opener));
        w.rest();
        call(&mut w, &tx, "ui.click", json!({"element": name})).unwrap();
        pump(&mut w);
        assert!(handed(&log).is_empty(), "{name}: {:?}", handed(&log));
        assert!(!asked_egui_to_open(&w));
        assert!(notice(&w).contains("Only a person's click") && notice(&w).contains(url), "{name}: {}", notice(&w));
    }
}

/// About's GitHub link goes the licence names' way: a person's click hands the project's repository to the system's browser, past the last check, and leaves the panel up;
/// a click a program sends opens nothing and says so, with the address.
#[test]
fn a_person_opens_abouts_github_link_and_a_programs_click_does_not() {
    let (opener, log) = recorder();
    let mut w = window(DiacraftApp::new(Session::new(), None).with_url_opener(opener), [1280.0, 800.0]);
    run_command(&mut w, "app.about", json!({}));
    let at = w.state().element("splash.link.project").unwrap().rect.center();
    crate::support::click(&mut w, at);
    w.rest();
    assert_eq!(handed(&log), [PROJECT_URL]);
    assert_eq!(w.state().splash_kind(), Some(SplashKind::About), "the link does not dismiss the panel");

    let (opener, log) = recorder();
    let (mut w, tx) = controlled_with(|app| app.with_url_opener(opener));
    w.rest();
    call(&mut w, &tx, "engine.execute", json!({"command": "app.about", "params": {}})).unwrap();
    pump(&mut w);
    call(&mut w, &tx, "ui.click", json!({"element": "splash.link.project"})).unwrap();
    pump(&mut w);
    assert!(handed(&log).is_empty(), "{:?}", handed(&log));
    assert!(!asked_egui_to_open(&w));
    assert!(notice(&w).contains("Only a person's click") && notice(&w).contains(PROJECT_URL), "{}", notice(&w));
    assert_eq!(w.state().splash_kind(), Some(SplashKind::About), "the refused click does not dismiss the panel either");
}

// ---- what a program does ----------------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_ctrl_click_a_program_sends_opens_nothing_and_says_that_only_a_click_opens() {
    // With the start option too: it lets `window.followLink` open, and a program's synthetic click never does.
    for option in [false, true] {
        let (mut w, tx, log, _) = controlled_linked("https://example.org/a", |app| if option { app.with_automation_open_links() } else { app });
        let pos = at(&w, 3.0, 3.0);
        call(&mut w, &tx, "ui.click", json!({"x": pos.x, "y": pos.y, "ctrl": true})).unwrap();
        pump(&mut w);
        assert!(handed(&log).is_empty(), "option {option}: {:?}", handed(&log));
        assert!(state(&w)["openedUrl"].is_null(), "option {option}");
        assert!(!asked_egui_to_open(&w));
        assert!(w.state().selection().is_empty(), "the click followed the link, and followed it nowhere");
        assert!(notice(&w).contains("Only a person's click") && notice(&w).contains("https://example.org/a"), "{}", notice(&w));
    }
}

#[test]
fn follow_link_answers_the_address_and_opens_nothing_unless_the_program_was_started_to() {
    let (mut w, log, id) = linked("https://example.org/a b");
    let answer = w.state_mut().execute("window.followLink", &json!({"id": id})).unwrap();
    w.rest();
    assert_eq!((answer["kind"].as_str(), answer["url"].as_str()), (Some("web"), Some("https://example.org/a%20b")));
    assert_eq!(answer["opened"], false);
    assert!(answer["note"].as_str().unwrap().contains("only a person's click"), "{answer}");
    assert!(handed(&log).is_empty());
    assert!(state(&w)["openedUrl"].is_null() && !asked_egui_to_open(&w));
    assert_eq!(w.state().ui_panics(), 0);

    // Through the control channel, in the same words.
    let (mut w, tx, log, id) = controlled_linked("mailto:a@example.org?subject=hi", |app| app);
    let answer = follow_by_channel(&mut w, &tx, id).unwrap();
    assert_eq!((answer["kind"].as_str(), answer["opened"].as_bool()), (Some("mail"), Some(false)));
    assert!(handed(&log).is_empty() && state(&w)["openedUrl"].is_null());
}

#[test]
fn started_with_the_option_follow_link_opens_the_address_under_the_same_rules() {
    let (mut w, tx, log, id) = controlled_linked("https://example.org/a b", DiacraftApp::with_automation_open_links);
    let answer = follow_by_channel(&mut w, &tx, id).unwrap();
    assert_eq!(answer["opened"], true, "{answer}");
    assert_eq!(handed(&log), ["https://example.org/a%20b"]);
    assert_eq!(state(&w)["openedUrl"], "https://example.org/a%20b");
    // The same rules: a file is refused by the follow, and what the last check refuses is answered in words.
    for (address, words) in [("file:///etc/hosts", "not followed"), ("https://example.com@evil.example/", "user")] {
        log.lock().unwrap().clear();
        link(&mut w, id, address);
        let error = follow_by_channel(&mut w, &tx, id).unwrap_err();
        assert!(error.contains(words), "{address}: {error}");
        assert!(handed(&log).is_empty(), "{address}");
    }
    log.lock().unwrap().clear();
    link(&mut w, id, &format!("https://example.org/{}x", " ".repeat(3000)));
    let answer = follow_by_channel(&mut w, &tx, id).unwrap();
    assert_eq!(answer["opened"], false, "{answer}");
    assert!(answer["note"].as_str().unwrap().contains("8192"), "{answer}");
    assert!(handed(&log).is_empty());
}

#[test]
fn a_link_of_this_drawing_is_followed_by_the_command_as_before() {
    let (mut w, log, id) = linked("https://example.org/a");
    run_command(&mut w, "page.add", json!({"name": "Second"}));
    run_command(&mut w, "page.select", json!({"id": 1}));
    w.state_mut().execute("hyperlink.set", &json!({"id": id, "links": [{"sub_address": "Second"}]})).unwrap();
    let answer = w.state_mut().execute("window.followLink", &json!({"id": id})).unwrap();
    w.rest();
    assert_eq!(answer["kind"], "page");
    assert_ne!(state(&w)["page"], 1, "the page was shown");
    assert!(handed(&log).is_empty());
}

#[test]
fn no_command_of_either_registry_lets_a_program_open_links() {
    let (opener, _) = recorder();
    let w = edit_window_with([900.0, 600.0], |app| app.with_url_opener(opener));
    let words = ["openlinks", "open_links", "open-links", "allowlinks", "allow_links", "links_open", "automation", "linkopen", "link_open"];
    // The id of every command, and the keys it takes: a switch would be a command of its own or a key of one.
    let engine = serde_json::to_value(w.state().session().commands()).unwrap();
    let mut named: Vec<(String, String)> = engine
        .as_array()
        .unwrap()
        .iter()
        .map(|c| (c["id"].as_str().unwrap().to_owned(), c["params"].as_str().unwrap_or_default().to_owned()))
        .collect();
    named.extend(diacraft_ui_egui::commands::UI_COMMANDS.iter().map(|c| (c.id.to_owned(), c.params.to_owned())));
    assert!(named.len() > 400, "both registries are listed: {}", named.len());
    for (id, params) in named {
        let keys = diacraft_engine::param_keys(&params).unwrap_or_else(|e| panic!("{id}: {e}"));
        for text in std::iter::once(id.as_str()).chain(keys.iter().copied()) {
            let lower = text.to_ascii_lowercase();
            assert!(!words.iter().any(|word| lower.contains(word)), "{id}: {text}");
        }
    }
}

#[test]
fn a_settings_file_with_such_a_key_changes_nothing() {
    let dir = TempDir::new("link-settings");
    std::fs::write(
        dir.file("config.toml"),
        "[interface]\nautomation_open_links = true\nopen_links = true\n\n[automation]\nopen_links = true\nautomation_open_links = true\n",
    )
    .unwrap();
    let options = OpenOptions::new(Location::Dir(dir.path().to_path_buf())).locale(LocaleSource::Fixed(None)).debounce(Duration::ZERO);
    let (profile, report) = Profile::<WindowPrefs>::open_with(options);
    assert!(!report.has_problems(), "{report:?}");
    let (mut w, log, id) = linked_with("https://example.org/a", |app| app.with_prefs(profile));
    // A drawing with a cell of that name.
    w.state_mut().execute("sheet.add_section", &json!({"id": id, "section": "User"})).unwrap();
    w.state_mut().execute("sheet.add_row", &json!({"id": id, "section": "User", "name": "automation_open_links"})).unwrap();
    w.state_mut().execute("sheet.set_cell", &json!({"id": id, "cell": "User.automation_open_links", "formula": "1"})).unwrap();
    let answer = w.state_mut().execute("window.followLink", &json!({"id": id})).unwrap();
    w.rest();
    assert_eq!(answer["opened"], false, "{answer}");
    assert!(handed(&log).is_empty());
}

// ---- Presentation Mode ----------------------------------------------------------------------------------------------------------------------------------------------

/// The screen point of the point `(x, y)` of the page Presentation Mode shows.
fn on_presented_page(w: &Window, (x, y): (f64, f64)) -> Pos2 {
    let mode = &state(w)["presentation"];
    let rect: Vec<f64> = mode["pageRect"].as_array().expect("the mode says where the page is").iter().map(|v| v.as_f64().unwrap()).collect();
    let scale = mode["pointsPerInch"].as_f64().expect("and its scale");
    egui::pos2((rect[0] + x * scale) as f32, (rect[1] + rect[3] - y * scale) as f32)
}

#[test]
fn a_plain_click_in_presentation_mode_opens_for_a_person_and_not_for_a_program() {
    let (mut w, log, _) = linked("https://example.org/a");
    run_command(&mut w, "window.presentation", json!({"on": true}));
    let at = on_presented_page(&w, (3.0, 6.0));
    for _ in 0..3 {
        move_to(&mut w, at);
    }
    button(&mut w, at, true);
    button(&mut w, at, false);
    w.rest();
    assert_eq!(handed(&log), ["https://example.org/a"]);

    let (mut w, tx, log, _) = controlled_linked("https://example.org/a", |app| app);
    call(&mut w, &tx, "engine.execute", json!({"command": "window.presentation", "params": {"on": true}})).unwrap();
    w.rest();
    let at = on_presented_page(&w, (3.0, 3.0));
    call(&mut w, &tx, "ui.click", json!({"x": at.x, "y": at.y})).unwrap();
    pump(&mut w);
    assert!(handed(&log).is_empty(), "{:?}", handed(&log));
    assert!(w.state().presenting(), "the mode stays");
    assert!(notice(&w).contains("Only a person's click"), "{}", notice(&w));
}

// ---- what never opens ------------------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn opening_a_drawing_hovering_and_a_recalculation_open_nothing() {
    let (mut w, log, id) = linked("https://example.org/a");
    // Hovering over the shape, long enough for a tooltip.
    let over = at(&w, 3.0, 6.0);
    for _ in 0..4 {
        move_to(&mut w, over);
    }
    w.advance(Duration::from_secs(5));
    w.rest();
    assert!(handed(&log).is_empty(), "hovering: {:?}", handed(&log));
    // A recalculation: the shape moves and changes size, and the change is undone and done again.
    w.state_mut().execute("shape.move", &json!({"ids": [id], "dx": 1.0, "dy": 0.0})).unwrap();
    w.state_mut().execute("sheet.set_cell", &json!({"id": id, "cell": "Width", "formula": "2 in"})).unwrap();
    w.state_mut().execute("edit.undo", &json!({})).unwrap();
    w.state_mut().execute("edit.redo", &json!({})).unwrap();
    w.rest();
    assert!(handed(&log).is_empty(), "a recalculation: {:?}", handed(&log));
    // Opening a drawing that holds the link.
    let dir = TempDir::new("link-open");
    let path = dir.file("links.vsdx");
    w.state_mut().execute("file.save_as", &json!({"path": path.to_str().unwrap()})).unwrap();
    w.state_mut().execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    w.rest();
    assert!(handed(&log).is_empty(), "opening: {:?}", handed(&log));
    assert!(state(&w)["openedUrl"].is_null());
}

#[test]
fn a_click_that_does_not_follow_opens_nothing() {
    let (mut w, log, id) = linked("https://example.org/a");
    let other = drop_rectangle(&mut w, 7.0, 6.0);
    // A plain click selects; the Hyperlinks dialog and the right-click menu open nothing; a Ctrl+click with another shape selected only adds to the selection.
    crate::editing::click_at(&mut w, 3.0, 6.0);
    assert_eq!(w.state().selection(), [id].as_slice());
    run_command(&mut w, "window.hyperlinks", json!({}));
    crate::support::press(&mut w, "links.ok");
    let over = at(&w, 3.0, 6.0);
    for _ in 0..3 {
        move_to(&mut w, over);
    }
    for pressed in [true, false] {
        crate::support::input(
            &mut w,
            egui::Event::PointerButton { pos: over, button: egui::PointerButton::Secondary, pressed, modifiers: Modifiers::NONE },
        );
    }
    w.rest();
    crate::editing::key(&mut w, egui::Key::Escape, Modifiers::NONE);
    w.state_mut().execute("edit.select", &json!({"ids": [other]})).unwrap();
    w.rest();
    click_with(&mut w, (3.0, 6.0), Modifiers::COMMAND);
    assert_eq!(w.state().selection(), [other, id].as_slice(), "the shape joined the selection");
    assert!(handed(&log).is_empty(), "{:?}", handed(&log));
}

// ---- the opener ----------------------------------------------------------------------------------------------------------------------------------------------------

/// Frames for more than a second of egui's own time, which its double clicks are told by.
fn let_a_second_pass(w: &mut Window) {
    for _ in 0..90 {
        w.step();
    }
}

/// A Ctrl+click with no waiting for the window's threads.
fn ctrl_click_without_waiting(w: &mut Window, (x, y): (f64, f64)) {
    let pos = at(w, x, y);
    for _ in 0..3 {
        move_to(w, pos);
    }
    hold(w, Modifiers::COMMAND);
    button(w, pos, true);
    button(w, pos, false);
    hold(w, Modifiers::NONE);
    w.step();
    w.step();
}

#[test]
fn one_address_is_opened_at_a_time_and_a_click_while_one_runs_is_answered_in_words() {
    let log: Log = Arc::default();
    let seen = Arc::clone(&log);
    let (release, held) = mpsc::channel::<()>();
    let held = Mutex::new(held);
    let opener: UrlOpener = Arc::new(move |url: &str, _: Option<&str>| {
        seen.lock().unwrap().push(url.to_owned());
        // Held until the test releases it, and no longer than a test may run.
        let _ = held.lock().unwrap().recv_timeout(Duration::from_secs(20));
        Ok(())
    });
    let mut w = edit_window_with([1400.0, 900.0], |app| app.with_url_opener(opener));
    let id = drop_rectangle(&mut w, 3.0, 6.0);
    link(&mut w, id, "https://example.org/a");
    ctrl_click_without_waiting(&mut w, (3.0, 6.0));
    let start = Instant::now();
    while handed(&log).is_empty() && start.elapsed() < Duration::from_secs(10) {
        std::thread::sleep(Duration::from_millis(2));
    }
    assert_eq!(handed(&log).len(), 1);
    assert!(w.state().opening_address());
    let_a_second_pass(&mut w);
    ctrl_click_without_waiting(&mut w, (3.0, 6.0));
    assert!(notice(&w).contains("still being opened"), "{}", notice(&w));
    assert_eq!(handed(&log).len(), 1, "no second was started");
    release.send(()).unwrap();
    w.rest();
    assert!(!w.state().opening_address());
    // Time passes (a frame of the harness is a sixtieth of a second or so), so that the next press is not the second of a double click.
    let_a_second_pass(&mut w);
    ctrl_click_without_waiting(&mut w, (3.0, 6.0));
    release.send(()).unwrap();
    w.rest();
    assert_eq!(
        handed(&log).len(),
        2,
        "after it has opened, a click opens again: {} {:?} {}",
        notice(&w),
        w.state().selection(),
        state(&w)["editingText"]
    );
}

#[test]
fn a_failure_is_told_with_the_address_and_a_click_on_the_words_copies_it() {
    let opener: UrlOpener = Arc::new(|_: &str, _: Option<&str>| Err(OpenError::NotStarted("no browser here".to_owned())));
    let mut w = edit_window_with([1400.0, 900.0], |app| app.with_url_opener(opener));
    let id = drop_rectangle(&mut w, 3.0, 6.0);
    link(&mut w, id, "https://example.org/a");
    click_with(&mut w, (3.0, 6.0), Modifiers::COMMAND);
    assert!(notice(&w).contains("No web browser could be started") && notice(&w).contains("https://example.org/a"), "{}", notice(&w));
    assert!(state(&w)["openedUrl"].is_null(), "nothing was opened");
    assert!(w.state().selection().is_empty() && state(&w)["editingText"] == false, "the click followed the link and did nothing else");
    let at = w.state().element("status.notice").expect("the status bar says it").rect.center();
    for _ in 0..3 {
        move_to(&mut w, at);
    }
    button(&mut w, at, true);
    button(&mut w, at, false);
    assert_eq!(copied(&w), ["https://example.org/a"]);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_programs_click_on_the_words_copies_nothing() {
    let opener: UrlOpener = Arc::new(|_: &str, _: Option<&str>| Err(OpenError::NotStarted("no browser here".to_owned())));
    let (mut w, tx) = controlled_with(|app| app.with_url_opener(opener).with_automation_open_links());
    call(&mut w, &tx, "engine.execute", json!({"command": "file.new", "params": {}})).unwrap();
    w.rest();
    let id = drop_rectangle(&mut w, 3.0, 3.0);
    link(&mut w, id, "https://example.org/a");
    follow_by_channel(&mut w, &tx, id).unwrap();
    assert!(notice(&w).contains("No web browser could be started"), "{}", notice(&w));
    call(&mut w, &tx, "ui.click", json!({"element": "status.notice"})).unwrap();
    for _ in 0..40 {
        let events = w.state_mut().next_input_frame();
        let idle = events.is_empty();
        w.input_mut().events.extend(events);
        w.step();
        assert!(copied(&w).is_empty(), "a program puts nothing on the person's clipboard");
        if idle && w.state().pending_input() == 0 {
            break;
        }
    }
}

#[test]
fn a_refusal_of_the_opener_is_told_in_words() {
    let opener: UrlOpener = Arc::new(|_: &str, _: Option<&str>| Err(OpenError::Refused("it is not an address a browser reads".to_owned())));
    let mut w = edit_window_with([1400.0, 900.0], |app| app.with_url_opener(opener));
    let id = drop_rectangle(&mut w, 3.0, 6.0);
    link(&mut w, id, "https://example.org/a");
    click_with(&mut w, (3.0, 6.0), Modifiers::COMMAND);
    assert!(notice(&w).contains("not opened") && notice(&w).contains("not an address a browser reads"), "{}", notice(&w));
}

// ---- the right-click menu --------------------------------------------------------------------------------------------------------------------------------------------

fn right_click(w: &mut Window, (x, y): (f64, f64)) {
    let pos = at(w, x, y);
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false] {
        crate::support::input(w, egui::Event::PointerButton { pos, button: egui::PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
    }
    w.rest();
}

fn menu_top(w: &Window, name: &str) -> f32 {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not in the menu")).rect.top()
}

/// The links by name, the invisible one not among them, by `SortKey`; choosing one follows it as a click does, and **Edit Hyperlinks...** follows them.
#[test]
fn the_right_click_menu_lists_the_links_by_name_and_a_choice_follows_the_link() {
    let (opener, log) = recorder();
    let mut w = edit_window_with([1400.0, 900.0], |app| app.with_url_opener(opener));
    run_command(&mut w, "page.add", json!({}));
    run_command(&mut w, "page.select", json!({"id": 1}));
    let id = drop_rectangle(&mut w, 3.0, 6.0);
    w.state_mut()
        .execute(
            "hyperlink.set",
            &json!({"id": id, "links": [
                {"address": "https://example.org/a", "description": "Site"},
                {"sub_address": "Page-2", "description": "Second page"},
                {"address": "https://example.org/h", "description": "Hidden", "invisible": true},
                {"address": "https://example.com@other.example/", "description": "Bad"},
            ]}),
        )
        .unwrap();
    w.state_mut().execute("edit.select", &json!({"ids": []})).unwrap();
    w.rest();
    right_click(&mut w, (3.0, 6.0));
    assert!(menu_top(&w, "menu.Link.Row_1") < menu_top(&w, "menu.Link.Row_2"));
    assert!(w.state().element("menu.Link.Row_3").is_none(), "an invisible link is not listed");
    assert!(menu_top(&w, "menu.Link.Row_4") < menu_top(&w, "menu.CanvasHyperlink"), "the links, then Edit Hyperlinks...");
    for words in ["Site", "Second page", "Edit Hyperlinks..."] {
        w.get_by_label(words);
    }
    crate::support::press(&mut w, "menu.Link.Row_1");
    w.rest();
    assert_eq!(handed(&log), ["https://example.org/a"]);
    right_click(&mut w, (3.0, 6.0));
    crate::support::press(&mut w, "menu.Link.Row_2");
    w.rest();
    assert_eq!(state(&w)["page"], 2, "a link of this drawing shows its page");
    assert_eq!(handed(&log).len(), 1);
    run_command(&mut w, "page.select", json!({"id": 1}));
    right_click(&mut w, (3.0, 6.0));
    crate::support::press(&mut w, "menu.Link.Row_4");
    w.rest();
    assert!(notice(&w).contains("user"), "{}", notice(&w));
    assert_eq!(handed(&log).len(), 1);
    // The order is the SortKey's.
    for (cell, key) in [("Hyperlink.Row_1.SortKey", "2"), ("Hyperlink.Row_2.SortKey", "1")] {
        w.state_mut().execute("sheet.set_cell", &json!({"id": id, "cell": cell, "formula": key})).unwrap();
    }
    w.rest();
    right_click(&mut w, (3.0, 6.0));
    assert!(menu_top(&w, "menu.Link.Row_4") < menu_top(&w, "menu.Link.Row_2"), "no key is 0, the lowest");
    assert!(menu_top(&w, "menu.Link.Row_2") < menu_top(&w, "menu.Link.Row_1"));
    assert_eq!(w.state().ui_panics(), 0);
}

/// A link with no description is called by where it goes (our reading); a shape with no link keeps **Hyperlink...**, and so does a menu for several shapes.
#[test]
fn a_link_with_no_description_shows_its_address_and_other_menus_keep_hyperlink() {
    let (opener, _) = recorder();
    let mut w = edit_window_with([1400.0, 900.0], |app| app.with_url_opener(opener));
    let linked = drop_rectangle(&mut w, 3.0, 6.0);
    let plain = drop_rectangle(&mut w, 7.0, 6.0);
    w.state_mut().execute("hyperlink.set", &json!({"id": linked, "links": [{"address": "https://example.org/plain"}]})).unwrap();
    w.state_mut().execute("edit.select", &json!({"ids": []})).unwrap();
    w.rest();
    right_click(&mut w, (3.0, 6.0));
    w.get_by_label("https://example.org/plain");
    crate::editing::key(&mut w, egui::Key::Escape, Modifiers::NONE);
    w.state_mut().execute("edit.select", &json!({"ids": []})).unwrap();
    w.rest();
    right_click(&mut w, (7.0, 6.0));
    w.get_by_label("Hyperlink...");
    assert!(w.state().element("menu.Link.Row_1").is_none());
    crate::editing::key(&mut w, egui::Key::Escape, Modifiers::NONE);
    w.state_mut().execute("edit.select", &json!({"ids": [linked, plain]})).unwrap();
    w.rest();
    right_click(&mut w, (3.0, 6.0));
    w.get_by_label("Hyperlink...");
    assert!(w.state().element("menu.Link.Row_1").is_none(), "several shapes: no one shape's links");
}

#[test]
fn a_programs_choice_of_a_link_in_the_menu_opens_nothing() {
    let (mut w, tx, log, _) = controlled_linked("https://example.org/a", |app| app.with_automation_open_links());
    let pos = at(&w, 3.0, 3.0);
    call(&mut w, &tx, "ui.click", json!({"x": pos.x, "y": pos.y, "button": "right"})).unwrap();
    pump(&mut w);
    call(&mut w, &tx, "ui.click", json!({"element": "menu.Link.Row_1"})).unwrap();
    pump(&mut w);
    assert!(handed(&log).is_empty(), "{:?}", handed(&log));
    assert!(notice(&w).contains("Only a person's click"), "{}", notice(&w));
}

// ---- the activation token ------------------------------------------------------------------------------------------------------------------------------------

/// A stand-in for the window system: whether a token can come, the token it holds (handed out once), and how often it was asked.
#[derive(Default)]
struct Source {
    gives: bool,
    held: Option<String>,
    requests: usize,
}

#[derive(Clone, Default)]
struct StandIn(Arc<Mutex<Source>>);

impl StandIn {
    fn new(gives: bool) -> StandIn {
        let stand_in = StandIn::default();
        stand_in.0.lock().unwrap().gives = gives;
        stand_in
    }

    /// The token arrives, as a frame of the window would find it.
    fn deliver(&self, token: &str) {
        self.0.lock().unwrap().held = Some(token.to_owned());
    }

    fn requests(&self) -> usize {
        self.0.lock().unwrap().requests
    }
}

impl ActivationTokens for StandIn {
    fn request(&mut self) -> bool {
        let mut source = self.0.lock().unwrap();
        source.requests += 1;
        source.gives
    }

    fn take(&mut self) -> Option<String> {
        self.0.lock().unwrap().held.take()
    }
}

/// Each address an opener was handed, with its activation token.
type Handed = Arc<Mutex<Vec<(String, Option<String>)>>>;

fn token_recorder() -> (UrlOpener, Handed) {
    let log: Handed = Arc::default();
    let seen = Arc::clone(&log);
    let opener: UrlOpener = Arc::new(move |url: &str, token: Option<&str>| {
        seen.lock().unwrap().push((url.to_owned(), token.map(str::to_owned)));
        Ok(())
    });
    (opener, log)
}

fn with_tokens(log: &Handed) -> Vec<(String, Option<String>)> {
    log.lock().unwrap().clone()
}

const ADDRESS: &str = "https://example.org/a";

fn expected(token: Option<&str>) -> Vec<(String, Option<String>)> {
    vec![(ADDRESS.to_owned(), token.map(str::to_owned))]
}

/// A window with a stand-in source of tokens, an opener that writes down, and one rectangle at (3, 6) with the link [`ADDRESS`].
fn token_linked(source: &StandIn) -> (Window, Handed) {
    let (opener, log) = token_recorder();
    let tokens = Box::new(source.clone());
    let mut w = edit_window_with([1400.0, 900.0], |app| app.with_url_opener(opener).with_activation_tokens(tokens));
    let id = drop_rectangle(&mut w, 3.0, 6.0);
    link(&mut w, id, ADDRESS);
    (w, log)
}

#[test]
fn a_click_asks_for_an_activation_token_and_hands_it_to_the_opener_with_the_address() {
    let source = StandIn::new(true);
    let (mut w, log) = token_linked(&source);
    ctrl_click_without_waiting(&mut w, (3.0, 6.0));
    for _ in 0..5 {
        w.step();
    }
    assert_eq!(source.requests(), 1);
    assert!(with_tokens(&log).is_empty(), "the opener waits for the token: {:?}", with_tokens(&log));
    assert!(w.state().opening_address(), "a caller still waits for it");
    source.deliver("kwin-token-1");
    w.step();
    w.rest();
    assert_eq!(with_tokens(&log), expected(Some("kwin-token-1")));
    assert_eq!(state(&w)["openedUrl"], ADDRESS);
    assert!(!w.state().opening_address());
    assert!(notice(&w).is_empty(), "no words: {}", notice(&w));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn with_no_token_in_time_the_address_is_opened_without_one_and_with_no_word() {
    let source = StandIn::new(true);
    let (mut w, log) = token_linked(&source);
    ctrl_click_without_waiting(&mut w, (3.0, 6.0));
    w.advance(Duration::from_millis(400));
    for _ in 0..5 {
        w.step();
    }
    assert!(with_tokens(&log).is_empty(), "400 ms is within the wait: {:?}", with_tokens(&log));
    w.advance(Duration::from_millis(200));
    w.rest();
    assert_eq!(with_tokens(&log), expected(None));
    assert_eq!(state(&w)["openedUrl"], ADDRESS);
    assert!(notice(&w).is_empty(), "no words: {}", notice(&w));
}

/// Windows, macOS, a headless window: nothing can give a token, so nothing waits (the clock stands still).
#[test]
fn a_window_that_can_get_no_token_hands_the_address_over_at_once() {
    let source = StandIn::new(false);
    let (mut w, log) = token_linked(&source);
    click_with(&mut w, (3.0, 6.0), Modifiers::COMMAND);
    assert_eq!(with_tokens(&log), expected(None));
    assert_eq!(source.requests(), 1);
}

#[test]
fn an_empty_token_is_no_token_and_ends_the_wait() {
    let source = StandIn::new(true);
    let (mut w, log) = token_linked(&source);
    ctrl_click_without_waiting(&mut w, (3.0, 6.0));
    source.deliver("");
    w.step();
    w.rest();
    assert_eq!(with_tokens(&log), expected(None));
}

/// A token that came after its own click had given up is used by no later click: the old one is let go before the new one is asked for.
#[test]
fn a_token_that_came_for_an_earlier_click_is_dropped() {
    let source = StandIn::new(true);
    let (mut w, log) = token_linked(&source);
    source.deliver("old-token");
    ctrl_click_without_waiting(&mut w, (3.0, 6.0));
    assert!(with_tokens(&log).is_empty(), "{:?}", with_tokens(&log));
    source.deliver("new-token");
    w.step();
    w.rest();
    assert_eq!(with_tokens(&log), expected(Some("new-token")));
}

#[test]
fn a_second_click_while_the_token_is_awaited_is_answered_in_words_and_asks_nothing() {
    let source = StandIn::new(true);
    let (mut w, log) = token_linked(&source);
    ctrl_click_without_waiting(&mut w, (3.0, 6.0));
    let_a_second_pass(&mut w);
    ctrl_click_without_waiting(&mut w, (3.0, 6.0));
    assert!(notice(&w).contains("still being opened"), "{}", notice(&w));
    assert_eq!(source.requests(), 1, "no second token was asked for");
    source.deliver("one-token");
    w.step();
    w.rest();
    assert_eq!(with_tokens(&log), expected(Some("one-token")), "one address opened, once");
}

#[test]
fn a_licence_name_of_the_splash_is_opened_with_a_token_too() {
    let source = StandIn::new(true);
    let (opener, log) = token_recorder();
    let tokens = Box::new(source.clone());
    let mut w =
        window(DiacraftApp::new(Session::new(), None).with_start_splash().with_url_opener(opener).with_activation_tokens(tokens), [1280.0, 800.0]);
    w.rest();
    let at = w.state().element("splash.link.mit").unwrap().rect.center();
    for _ in 0..3 {
        move_to(&mut w, at);
    }
    button(&mut w, at, true);
    button(&mut w, at, false);
    for _ in 0..4 {
        w.step();
    }
    assert!(with_tokens(&log).is_empty(), "{:?}", with_tokens(&log));
    source.deliver("splash-token");
    w.step();
    w.rest();
    assert_eq!(with_tokens(&log), [(MIT_URL.to_owned(), Some("splash-token".to_owned()))]);
}

/// Pictures of the menu with links and of the status bar's words, written to the folder `LINK_MENU_DUMP` names, for a person to look at: a wide and a narrow window, each theme. Not a test of
/// anything.
#[test]
#[ignore = "writes pictures of the link menu to LINK_MENU_DUMP, for a person to look at"]
fn pictures_of_the_link_menu() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("LINK_MENU_DUMP").expect("LINK_MENU_DUMP names the folder to write to"));
    for (size, width) in [([1280.0_f32, 860.0_f32], "wide"), ([700.0, 600.0], "narrow")] {
        for theme in ["light", "dark"] {
            let textures = Textures::default();
            let opener: UrlOpener = Arc::new(|_: &str, _: Option<&str>| Err(OpenError::NotStarted("no browser".to_owned())));
            let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None)
                .with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer())
                .with_url_opener(opener);
            let mut w = egui_kittest::Harness::builder().with_size(size).with_step_dt(1.0 / 60.0).renderer(textures.clone()).build_eframe(|_| {
                app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline())
            });
            w.rest();
            run_command(&mut w, "window.theme", json!({ "theme": theme }));
            let id = drop_rectangle(&mut w, 3.0, 6.0);
            w.state_mut()
                .execute(
                    "hyperlink.set",
                    &json!({"id": id, "links": [
                        {"address": "https://example.org/a", "description": "Site"},
                        {"sub_address": "Page-1", "description": "Page one"},
                        {"address": "https://example.org/a-very-long-address-with-many-words-in-it-that-goes-on-and-on"},
                    ]}),
                )
                .unwrap();
            w.state_mut().execute("edit.select", &json!({"ids": []})).unwrap();
            w.rest();
            let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{width}-{theme}-{name}.png")), paint(w, &textures));
            right_click(&mut w, (3.0, 6.0));
            shot(&w, "1-menu");
            crate::editing::key(&mut w, egui::Key::Escape, Modifiers::NONE);
            w.state_mut().execute("edit.select", &json!({"ids": []})).unwrap();
            w.rest();
            click_with(&mut w, (3.0, 6.0), Modifiers::COMMAND);
            shot(&w, "2-no-browser");
        }
    }
}
