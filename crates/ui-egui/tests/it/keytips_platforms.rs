//! KeyTips in the browser version and on a Mac. A person's keys are given to egui as the two give them: **the web runner sends
//! a key's character before the key itself**, and a Mac sends the modifiers it is told of beside a modifier's own key. Nothing here needs a browser or a Mac: the window is told its system, and a page's
//! side is a host of the test's own (`page_host.rs`).

use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_ui_egui::prefs_host::{LocaleSource, MemoryHost, Profile, WindowPrefs};
use diacraft_ui_egui::shortcuts::{KeyTaker, is_alt_or_f10_alone};
use diacraft_ui_egui::{ALT_KEYS_SAFE, Browser, DiacraftApp, PageHost, WindowKind, alt_keys_safe_in};
use egui::os::OperatingSystem;
use egui::{Event, Key, Modifiers};
use serde_json::{Value, json};

use crate::editing::{edit_window_with, key, three_shapes};
use crate::keytips::{WIDE, assert_first_level, assert_none};
use crate::page_host::Page;
use crate::stencils::{Textures, paint, save_png};
use crate::support::{Rest, Window, press, run_command};

const NONE: Modifiers = Modifiers::NONE;
const ALT: Modifiers = Modifiers { alt: true, ctrl: false, shift: false, mac_cmd: false, command: false };
const SHIFT: Modifiers = Modifiers::SHIFT;
const SHIFT_ALT: Modifiers = Modifiers { alt: true, ctrl: false, shift: true, mac_cmd: false, command: false };
/// Control as the web runner reports it on every system: its `command` is `ctrlKey || metaKey`.
const WEB_CTRL: Modifiers = Modifiers { alt: false, ctrl: true, shift: false, mac_cmd: false, command: true };
/// Command held on a Mac.
const MAC_CMD: Modifiers = Modifiers { alt: false, ctrl: false, shift: false, mac_cmd: true, command: true };

const CHROME_LINUX: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/158.0.0.0 Safari/537.36";
const CHROME_WINDOWS: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/158.0.0.0 Safari/537.36";
const SAFARI_MAC: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Safari/605.1.15";

fn event(key: Key, pressed: bool, modifiers: Modifiers) -> Event {
    Event::Key { key, physical_key: Some(key), pressed, repeat: false, modifiers }
}

/// One frame with these events, as one animation frame of a browser or one pass of the desktop's event loop holds them.
fn frame(w: &mut Window, events: Vec<Event>) {
    w.input_mut().events.extend(events);
    w.step();
}

fn editing(w: &Window) -> bool {
    w.state().window_state()["editingText"] == Value::Bool(true)
}

fn revision(w: &Window) -> u64 {
    w.state().session().revision()
}

/// A window in a page of `browser` on the system `os`, with three shapes and the last selected, so that a character typed would open its text.
fn browser_window(page: &Arc<Page>, os: OperatingSystem) -> Window {
    let host: Arc<dyn PageHost> = page.clone();
    let mut w = edit_window_with(WIDE, |app| app.with_page_host(host));
    w.ctx.set_os(os);
    w.rest();
    three_shapes(&mut w);
    w.rest();
    w
}

/// A chord of the web runner: the modifier's own key, then the period key (its character first, when the runner gives one), then the releases.
fn web_chord(w: &mut Window, held: Key, modifiers: Modifiers, character: Option<&str>) {
    frame(w, vec![Event::ModifiersChanged(modifiers), event(held, true, modifiers)]);
    let mut events = Vec::new();
    events.extend(character.map(|c| Event::Text(c.to_owned())));
    events.push(event(Key::Period, true, modifiers));
    frame(w, events);
    frame(w, vec![event(Key::Period, false, modifiers)]);
    frame(w, vec![Event::ModifiersChanged(NONE), event(held, false, NONE)]);
    w.rest();
}

fn alt_period(w: &mut Window) {
    web_chord(w, Key::AltLeft, ALT, Some("."));
}

/// The web runner gives Control+Period no character.
fn control_period(w: &mut Window) {
    web_chord(w, Key::ControlLeft, WEB_CTRL, None);
}

/// A chord pressed and let go within one frame: the modifiers are no longer held when the window reads what was typed.
fn quick_alt_period(w: &mut Window) {
    frame(
        w,
        vec![
            Event::ModifiersChanged(ALT),
            event(Key::AltLeft, true, ALT),
            Event::Text(".".to_owned()),
            event(Key::Period, true, ALT),
            event(Key::Period, false, ALT),
            Event::ModifiersChanged(NONE),
            event(Key::AltLeft, false, NONE),
        ],
    );
    w.rest();
}

/// A tap of a modifier's own key as winit gives it on a Mac and on Linux: the key first, then the modifiers it makes.
fn tap(w: &mut Window, k: Key, during: Modifiers) {
    frame(w, vec![event(k, true, NONE), Event::ModifiersChanged(during)]);
    frame(w, vec![event(k, false, during), Event::ModifiersChanged(NONE)]);
    w.rest();
}

fn option_tap(w: &mut Window) {
    tap(w, Key::AltLeft, ALT);
}

/// Shift held, then Option pressed and released, then Shift released.
fn shift_option_tap(w: &mut Window) {
    frame(w, vec![event(Key::ShiftLeft, true, NONE), Event::ModifiersChanged(SHIFT)]);
    frame(w, vec![event(Key::AltLeft, true, SHIFT), Event::ModifiersChanged(SHIFT_ALT)]);
    frame(w, vec![event(Key::AltLeft, false, SHIFT_ALT), Event::ModifiersChanged(SHIFT)]);
    frame(w, vec![event(Key::ShiftLeft, false, SHIFT), Event::ModifiersChanged(NONE)]);
    w.rest();
}

/// Option held first, then Shift pressed, then Option released first.
fn option_shift_tap(w: &mut Window) {
    frame(w, vec![event(Key::AltRight, true, NONE), Event::ModifiersChanged(ALT)]);
    frame(w, vec![event(Key::ShiftRight, true, ALT), Event::ModifiersChanged(SHIFT_ALT)]);
    frame(w, vec![event(Key::ShiftRight, false, SHIFT_ALT), Event::ModifiersChanged(ALT)]);
    frame(w, vec![event(Key::AltRight, false, ALT), Event::ModifiersChanged(NONE)]);
    w.rest();
}

fn f10(w: &mut Window) {
    key(w, Key::F10, NONE);
}

fn escape(w: &mut Window) {
    key(w, Key::Escape, NONE);
}

// ------------------------------------------------------------------------------------------------------------------------- the browser version

/// The check below means something: a period typed with the same shape selected, in one frame, opens its text.
#[test]
fn a_period_typed_with_a_shape_selected_opens_its_text() {
    let page = Page::new(Browser::Chromium);
    let mut w = browser_window(&page, OperatingSystem::Windows);
    frame(&mut w, vec![Event::Text(".".to_owned()), event(Key::Period, true, NONE), event(Key::Period, false, NONE)]);
    w.rest();
    assert!(editing(&w), "a typed period opens the selected shape's text");
}

/// In the browser version on Windows and Linux, Alt+Period shows the first level, again hides it, and Esc hides it. No period is typed.
#[test]
fn v5_17_alt_period_shows_the_first_level_and_types_no_period() {
    for os in [OperatingSystem::Windows, OperatingSystem::Nix] {
        let page = Page::new(Browser::Chromium);
        let mut w = browser_window(&page, os);
        let before = revision(&w);
        alt_period(&mut w);
        assert_first_level(&w, "Alt+Period");
        assert!(!editing(&w), "{os:?}: no period typed");
        alt_period(&mut w);
        assert_none(&w, "Alt+Period again");
        alt_period(&mut w);
        assert_first_level(&w, "Alt+Period a third time");
        escape(&mut w);
        assert_none(&w, "Escape");
        quick_alt_period(&mut w);
        assert_first_level(&w, "a quick Alt+Period");
        assert!(!editing(&w), "{os:?}: no period typed by a quick press");
        assert_eq!(revision(&w), before, "{os:?}: nothing changed in the drawing");
        escape(&mut w);
        assert!(!editing(&w));
    }
}

/// A key held down repeats its press: the boxes stay as the first press left them.
#[test]
fn a_held_alt_period_does_not_turn_the_boxes_on_and_off() {
    let page = Page::new(Browser::Chromium);
    let mut w = browser_window(&page, OperatingSystem::Windows);
    frame(&mut w, vec![Event::ModifiersChanged(ALT), event(Key::AltLeft, true, ALT)]);
    for _ in 0..3 {
        frame(&mut w, vec![Event::Text(".".to_owned()), event(Key::Period, true, ALT)]);
    }
    w.rest();
    assert_first_level(&w, "three repeats of one press");
    assert!(!editing(&w));
    frame(&mut w, vec![event(Key::Period, false, ALT), Event::ModifiersChanged(NONE), event(Key::AltLeft, false, NONE)]);
    w.rest();
    alt_period(&mut w);
    assert_none(&w, "the next press hides them");
}

/// The letters work as on the desktop after Alt+Period, with Alt still held too.
#[test]
fn the_letters_follow_alt_period() {
    let page = Page::new(Browser::Chromium);
    let mut w = browser_window(&page, OperatingSystem::Nix);
    alt_period(&mut w);
    frame(&mut w, vec![Event::Text("h".to_owned()), event(Key::H, true, NONE)]);
    frame(&mut w, vec![event(Key::H, false, NONE)]);
    w.rest();
    assert_eq!(w.state().window_state()["keyTips"], json!({"level": "Home", "typed": ""}));
    assert!(!editing(&w));
    // With Alt still down from the chord: a letter is still the boxes'.
    alt_period(&mut w);
    assert_none(&w, "Alt+Period hides the boxes of any level");
    frame(&mut w, vec![Event::ModifiersChanged(ALT), event(Key::AltLeft, true, ALT)]);
    frame(&mut w, vec![Event::Text(".".to_owned()), event(Key::Period, true, ALT)]);
    frame(&mut w, vec![event(Key::Period, false, ALT), Event::Text("n".to_owned()), event(Key::N, true, ALT)]);
    frame(&mut w, vec![event(Key::N, false, ALT), Event::ModifiersChanged(NONE), event(Key::AltLeft, false, NONE)]);
    w.rest();
    assert_eq!(w.state().window_state()["keyTips"], json!({"level": "Insert", "typed": ""}));
}

/// The browser on a Mac takes Control+Period, and no other chord. Control+Period again hides the boxes: Control's own press does nothing to them.
#[test]
fn v5_17_the_browser_on_a_mac_takes_control_period() {
    let page = Page::new(Browser::Safari);
    let mut w = browser_window(&page, OperatingSystem::Mac);
    let before = revision(&w);
    control_period(&mut w);
    assert_first_level(&w, "Control+Period");
    control_period(&mut w);
    assert_none(&w, "Control+Period again");
    control_period(&mut w);
    assert_first_level(&w, "Control+Period a third time");
    escape(&mut w);
    assert_none(&w, "Escape");
    assert!(!editing(&w));
    assert_eq!(revision(&w), before);
    // Option+Period types a character on a Mac, and is no key of the boxes.
    web_chord(&mut w, Key::AltLeft, ALT, Some("≥"));
    assert_none(&w, "Option+Period on a Mac");
}

/// Off a Mac, Control+Period is no key of the boxes; on a Mac, Command+Period is none either.
#[test]
fn the_other_systems_chord_shows_nothing() {
    let page = Page::new(Browser::Chromium);
    let mut w = browser_window(&page, OperatingSystem::Windows);
    control_period(&mut w);
    assert_none(&w, "Control+Period on Windows");
    let page = Page::new(Browser::Chromium);
    let mut w = browser_window(&page, OperatingSystem::Mac);
    web_chord(&mut w, Key::SuperLeft, MAC_CMD, None);
    assert_none(&w, "Command+Period on a Mac");
    // The chord does show them there: the case above is not a window that shows nothing.
    control_period(&mut w);
    assert_first_level(&w, "Control+Period on a Mac");
}

/// "before the browser measurement": Alt alone and F10 show nothing in any browser, in a tab or a window of its own, on any system. Alt+Period works in the same window.
#[test]
fn v5_17_before_the_measurement_alt_and_f10_show_nothing_in_any_browser() {
    for browser in [Browser::Chromium, Browser::Safari, Browser::Firefox, Browser::Other] {
        for own_window in [false, true] {
            let page = Page::new(browser);
            page.set_own_window(own_window);
            let os = if browser == Browser::Safari { OperatingSystem::Mac } else { OperatingSystem::Windows };
            let mut w = browser_window(&page, os);
            let what = format!("{browser:?}, own window {own_window}");
            tap(&mut w, Key::AltLeft, ALT);
            assert_none(&w, &format!("{what}: Alt"));
            tap(&mut w, Key::AltRight, ALT);
            assert_none(&w, &format!("{what}: the right Alt"));
            f10(&mut w);
            assert_none(&w, &format!("{what}: F10"));
            if os == OperatingSystem::Mac {
                control_period(&mut w)
            } else {
                alt_period(&mut w)
            }
            assert_first_level(&w, &format!("{what}: the period key"));
        }
    }
}

/// Where a browser and window kind are measured safe, a tap of Alt and F10 show KeyTips as on the desktop. Alt held with a letter is not taken there (only the two the measurement covers).
#[test]
fn a_measured_browser_takes_alt_and_f10_as_the_desktop_does() {
    let page = Page::new(Browser::Chromium);
    page.measured_safe(true);
    let mut w = browser_window(&page, OperatingSystem::Windows);
    tap(&mut w, Key::AltLeft, ALT);
    assert_first_level(&w, "Alt");
    tap(&mut w, Key::AltLeft, ALT);
    assert_none(&w, "Alt again");
    f10(&mut w);
    assert_first_level(&w, "F10");
    f10(&mut w);
    assert_none(&w, "F10 again");
    alt_period(&mut w);
    assert_first_level(&w, "Alt+Period still works");
    escape(&mut w);
    frame(&mut w, vec![Event::ModifiersChanged(ALT), event(Key::AltLeft, true, ALT)]);
    frame(&mut w, vec![event(Key::H, true, ALT)]);
    frame(&mut w, vec![event(Key::H, false, ALT), Event::ModifiersChanged(NONE), event(Key::AltLeft, false, NONE)]);
    w.rest();
    assert_none(&w, "Alt+H in a browser");
}

/// The safe list is data: a row names a browser and a window kind, and only that pair. It has no rows until the measurement.
#[test]
fn the_safe_list_is_one_row_per_browser_and_window_kind() {
    let rows = [(Browser::Chromium, WindowKind::Tab), (Browser::Firefox, WindowKind::OwnWindow)];
    for (browser, own_window, safe) in [
        (Browser::Chromium, false, true),
        (Browser::Chromium, true, false),
        (Browser::Firefox, true, true),
        (Browser::Firefox, false, false),
        (Browser::Safari, false, false),
        (Browser::Safari, true, false),
        (Browser::Other, false, false),
    ] {
        assert_eq!(alt_keys_safe_in(&rows, browser, own_window), safe, "{browser:?}, own window {own_window}");
        assert!(!alt_keys_safe_in(ALT_KEYS_SAFE, browser, own_window), "no row is measured yet");
    }
}

/// `window.keyTips` runs in the browser version too.
#[test]
fn the_window_command_shows_the_boxes_in_the_browser() {
    let page = Page::new(Browser::Firefox);
    let mut w = browser_window(&page, OperatingSystem::Nix);
    run_command(&mut w, "window.keyTips", json!({"show": true}));
    assert_first_level(&w, "window.keyTips");
    run_command(&mut w, "window.keyTips", json!({"show": false}));
    assert_none(&w, "window.keyTips false");
}

/// What the page's handler takes from the browser, by the key's position: Alt+Period (a US and a German keyboard type `.` there, a browser may call the key `Unidentified`, and AZERTY types `:` there), or
/// Control+Period on a Mac.
#[test]
fn the_page_takes_the_period_chord_by_the_keys_position() {
    for agent in [CHROME_LINUX, CHROME_WINDOWS] {
        let page = KeyTaker::for_user_agent(agent);
        for (key, code) in [(".", "Period"), ("Unidentified", "Period"), (":", "Period")] {
            assert!(page.takes(key, code, false, false, false, true), "Alt+{key} at {code}");
        }
        assert!(page.takes(".", "Period", false, false, true, true), "a layout that needs Shift for the key");
        // German: the key right of `.` is `-` at Slash, and the key left of it `,` at Comma.
        assert!(!page.takes("-", "Slash", false, false, false, true), "German: Alt and `-`");
        assert!(!page.takes(",", "Comma", false, false, false, true), "Alt+comma");
        assert!(!page.takes(".", "Period", false, false, false, false), "a period alone");
        assert!(!page.takes(".", "Period", true, false, false, true), "AltGr+Period is a character");
        assert!(!page.takes(".", "Period", false, true, false, true), "with the Windows key");
        assert!(!page.takes(".", "Period", true, false, false, false), "Control+Period off a Mac");
    }
    let mac = KeyTaker::for_user_agent(SAFARI_MAC);
    for (key, code) in [(".", "Period"), ("Unidentified", "Period")] {
        assert!(mac.takes(key, code, true, false, false, false), "Control+{key} at {code}");
    }
    assert!(!mac.takes("≥", "Period", false, false, false, true), "Option+Period on a Mac");
    assert!(!mac.takes(".", "Period", false, false, false, false), "a period alone");
}

/// Which events are Alt or F10 alone, the ones a measured browser lets the page take: no AltGr, no chord.
#[test]
fn alt_and_f10_alone_are_those_with_nothing_else_held() {
    assert!(is_alt_or_f10_alone("Alt", "AltLeft", false, false, false));
    assert!(is_alt_or_f10_alone("Alt", "AltRight", false, false, false));
    assert!(is_alt_or_f10_alone("F10", "F10", false, false, false));
    assert!(!is_alt_or_f10_alone("AltGraph", "AltRight", false, false, false), "AltGr types");
    assert!(!is_alt_or_f10_alone("Alt", "AltLeft", true, false, false), "with Control");
    assert!(!is_alt_or_f10_alone("Alt", "AltLeft", false, true, false), "with the Windows or Command key");
    assert!(!is_alt_or_f10_alone("Alt", "AltLeft", false, false, true), "with Shift");
    assert!(!is_alt_or_f10_alone("F10", "F10", false, false, true), "Shift+F10 is the shortcut menu");
    assert!(!is_alt_or_f10_alone("h", "KeyH", false, false, false), "no other key");
}

// ------------------------------------------------------------------------------------------------------------------------------- the Mac

fn profile(host: &Arc<MemoryHost>) -> Profile<WindowPrefs> {
    Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None)).0
}

/// A window on a Mac with its settings in memory, three shapes and the last selected.
fn mac_window(host: &Arc<MemoryHost>) -> Window {
    let settings = profile(host);
    let mut w = edit_window_with(WIDE, |app| app.with_prefs(settings));
    w.ctx.set_os(OperatingSystem::Mac);
    w.rest();
    three_shapes(&mut w);
    w.rest();
    w
}

fn setting(w: &Window) -> Value {
    w.state().window_state()["macKeyTips"].clone()
}

/// File, Options, Advanced, the row of Mac KeyTips: chooses `choice` and presses OK.
fn choose_in_options(w: &mut Window, choice: &str) {
    run_command(w, "window.options", json!({"tab": "Advanced"}));
    press(w, &format!("options.macKeyTips.{choice}"));
    press(w, "options.ok");
    w.rest();
}

/// The default: Option, Shift+Option and F10 show nothing, nothing is typed, and the command is refused with where to turn them on.
#[test]
fn v5_18_a_mac_shows_no_boxes_until_they_are_turned_on() {
    let mut w = mac_window(&Arc::new(MemoryHost::default()));
    assert_eq!(setting(&w), "off", "off at first");
    let before = revision(&w);
    option_tap(&mut w);
    assert_none(&w, "Option with the setting off");
    shift_option_tap(&mut w);
    assert_none(&w, "Shift+Option with the setting off");
    option_shift_tap(&mut w);
    assert_none(&w, "Option then Shift with the setting off");
    f10(&mut w);
    assert_none(&w, "F10 on a Mac");
    assert!(!editing(&w));
    assert_eq!(revision(&w), before);
    let why = w.state_mut().execute("window.keyTips", &json!({"show": true})).unwrap_err().to_string();
    assert!(why.contains("Options"), "{why}");
}

/// The Options row turns them on with Option, then with Shift+Option, then off again.
#[test]
fn v5_18_the_options_row_chooses_option_or_shift_option() {
    let host = Arc::new(MemoryHost::default());
    let mut w = mac_window(&host);
    let before = revision(&w);
    choose_in_options(&mut w, "option");
    assert_eq!(setting(&w), "option");
    option_tap(&mut w);
    assert_first_level(&w, "Option");
    escape(&mut w);
    assert_none(&w, "Escape");
    option_tap(&mut w);
    option_tap(&mut w);
    assert_none(&w, "Option again hides them");
    shift_option_tap(&mut w);
    assert_none(&w, "Shift+Option is not the key chosen");
    f10(&mut w);
    assert_none(&w, "F10 shows nothing on a Mac");
    tap(&mut w, Key::AltRight, ALT);
    assert_first_level(&w, "the right Option");
    escape(&mut w);

    choose_in_options(&mut w, "shift_option");
    assert_eq!(setting(&w), "shift_option");
    option_tap(&mut w);
    assert_none(&w, "Option alone shows nothing now");
    shift_option_tap(&mut w);
    assert_first_level(&w, "Shift, then Option");
    shift_option_tap(&mut w);
    assert_none(&w, "Shift+Option again hides them");
    option_shift_tap(&mut w);
    assert_first_level(&w, "Option, then Shift");
    option_tap(&mut w);
    assert_first_level(&w, "Option alone does not hide them");
    option_shift_tap(&mut w);
    assert_none(&w, "Option+Shift hides them");
    shift_option_tap(&mut w);
    escape(&mut w);
    assert_none(&w, "Escape");
    f10(&mut w);
    assert_none(&w, "F10 shows nothing on a Mac");

    choose_in_options(&mut w, "off");
    assert_eq!(setting(&w), "off");
    option_tap(&mut w);
    shift_option_tap(&mut w);
    assert_none(&w, "off again");
    assert!(!editing(&w), "no character typed by any of these");
    assert_eq!(revision(&w), before, "and nothing of the drawing changed");
}

/// A letter, a click or Command between the press and the release makes no tap of the key, and the letters work while the boxes show.
#[test]
fn a_mac_tap_with_something_else_is_no_tap_and_the_letters_work() {
    let mut w = mac_window(&Arc::new(MemoryHost::default()));
    run_command(&mut w, "window.macKeyTips", json!({"key": "option"}));
    // Option+H types ˙ on a Mac: not the desktop's Alt+H.
    frame(&mut w, vec![event(Key::AltLeft, true, NONE), Event::ModifiersChanged(ALT)]);
    frame(&mut w, vec![event(Key::H, true, ALT)]);
    frame(&mut w, vec![event(Key::H, false, ALT), Event::ModifiersChanged(NONE), event(Key::AltLeft, false, NONE)]);
    w.rest();
    assert_none(&w, "Option+H");
    frame(&mut w, vec![event(Key::SuperLeft, true, NONE), Event::ModifiersChanged(MAC_CMD)]);
    frame(&mut w, vec![event(Key::AltLeft, true, MAC_CMD)]);
    frame(&mut w, vec![event(Key::AltLeft, false, MAC_CMD)]);
    frame(&mut w, vec![event(Key::SuperLeft, false, MAC_CMD), Event::ModifiersChanged(NONE)]);
    w.rest();
    assert_none(&w, "Command+Option");
    option_tap(&mut w);
    assert_first_level(&w, "Option alone");
    frame(&mut w, vec![event(Key::H, true, NONE), Event::Text("h".to_owned())]);
    frame(&mut w, vec![event(Key::H, false, NONE)]);
    w.rest();
    assert_eq!(w.state().window_state()["keyTips"], json!({"level": "Home", "typed": ""}));
    assert!(!editing(&w));
}

/// The choice is one of the person's settings: saved, and the next window on the same settings has it. A value it does not know reads as off, and says so.
#[test]
fn the_choice_is_kept_with_the_persons_settings() {
    let host = Arc::new(MemoryHost::default());
    let mut w = mac_window(&host);
    run_command(&mut w, "window.macKeyTips", json!({"key": "shift_option"}));
    w.state_mut().prefs_mut().unwrap().flush().unwrap();
    let text = host.config_text().unwrap();
    assert!(text.contains("mac_keytips = \"shift_option\""), "{text}");
    let mut again = mac_window(&host);
    assert_eq!(setting(&again), "shift_option");
    shift_option_tap(&mut again);
    assert_first_level(&again, "the next window");

    let broken = Arc::new(MemoryHost::default());
    broken.set_config("schema_version = 1\n\n[interface]\nmac_keytips = \"hyper\"\n");
    let (settings, report) = Profile::<WindowPrefs>::open_host(broken.clone(), LocaleSource::Fixed(None));
    assert!(report.notes.iter().any(|n| n.contains("interface.mac_keytips")), "{:?}", report.notes);
    let app = DiacraftApp::new(Session::new(), None).with_prefs(settings);
    assert_eq!(app.window_state()["macKeyTips"], "off");
}

/// `window.macKeyTips {key}` takes one of the three words, and is refused anywhere but DiaCraft on a Mac.
#[test]
fn the_mac_command_takes_three_words_on_a_mac_only() {
    let mut w = mac_window(&Arc::new(MemoryHost::default()));
    for word in ["option", "shift_option", "off"] {
        run_command(&mut w, "window.macKeyTips", json!({"key": word}));
        assert_eq!(setting(&w), word);
    }
    for bad in [json!({}), json!({"key": "alt"}), json!({"key": 1}), json!({"key": ""})] {
        assert!(w.state_mut().execute("window.macKeyTips", &bad).is_err(), "{bad}");
    }
    w.ctx.set_os(OperatingSystem::Windows);
    w.rest();
    let why = w.state_mut().execute("window.macKeyTips", &json!({"key": "option"})).unwrap_err().to_string();
    assert!(why.contains("Mac"), "{why}");
    let page = Page::new(Browser::Safari);
    let mut web = browser_window(&page, OperatingSystem::Mac);
    assert!(web.state_mut().execute("window.macKeyTips", &json!({"key": "option"})).is_err(), "the browser on a Mac has no such setting");
}

/// The Options row is DiaCraft on a Mac's: not on Windows or Linux, nor in a browser.
#[test]
fn the_options_row_is_the_macs_alone() {
    let mut w = mac_window(&Arc::new(MemoryHost::default()));
    run_command(&mut w, "window.options", json!({"tab": "Advanced"}));
    for choice in ["off", "option", "shift_option"] {
        assert!(w.state().element(&format!("options.macKeyTips.{choice}")).is_some(), "{choice}");
    }
    run_command(&mut w, "window.options", json!({"close": true}));
    w.ctx.set_os(OperatingSystem::Nix);
    w.rest();
    run_command(&mut w, "window.options", json!({"tab": "Advanced"}));
    assert!(w.state().element("options.macKeyTips.off").is_none(), "not on Linux");
    let page = Page::new(Browser::Safari);
    let mut web = browser_window(&page, OperatingSystem::Mac);
    run_command(&mut web, "window.options", json!({"tab": "Advanced"}));
    assert!(web.state().element("options.macKeyTips.off").is_none(), "not in the browser on a Mac");
}

/// The browser on a Mac follows the browser's rule, whatever the desktop's setting says.
#[test]
fn the_browser_on_a_mac_ignores_the_desktop_setting() {
    let host = Arc::new(MemoryHost::default());
    host.set_config("schema_version = 1\n\n[interface]\nmac_keytips = \"option\"\n");
    let page = Page::new(Browser::Safari);
    let host_page: Arc<dyn PageHost> = page.clone();
    let settings = profile(&host);
    let mut w = edit_window_with(WIDE, |app| app.with_page_host(host_page).with_prefs(settings));
    w.ctx.set_os(OperatingSystem::Mac);
    w.rest();
    option_tap(&mut w);
    assert_none(&w, "Option in the browser");
    control_period(&mut w);
    assert_first_level(&w, "Control+Period");
}

/// The three buttons of the Mac's row stand apart: the dialog's body packs its pieces with no room between them, and a button that touches the words before it reads as theirs.
#[test]
fn the_buttons_of_the_options_row_stand_apart() {
    let mut w = mac_window(&Arc::new(MemoryHost::default()));
    run_command(&mut w, "window.options", json!({"tab": "Advanced"}));
    w.rest();
    let rect = |choice: &str| w.state().element(&format!("options.macKeyTips.{choice}")).expect("drawn").rect;
    let (off, option, shift_option) = (rect("off"), rect("option"), rect("shift_option"));
    for (before, after) in [(off, option), (option, shift_option)] {
        assert!(after.left() - before.right() >= 8.0, "{before:?} then {after:?}");
    }
}

/// Pictures for a person to look at, written to the folder `KEYTIPS_PLATFORM_SHOTS` names: the Mac's Options row, the boxes of a Mac with Option chosen, and the browser's boxes after Alt+Period.
#[test]
#[ignore = "writes pictures of the Mac's Options row and of the boxes to KEYTIPS_PLATFORM_SHOTS, for a person to look at"]
fn a_look_at_the_options_row_and_the_boxes() {
    let dir = std::path::PathBuf::from(std::env::var_os("KEYTIPS_PLATFORM_SHOTS").expect("KEYTIPS_PLATFORM_SHOTS names the folder to write to"));
    let textures = Textures::default();
    let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None);
    let mut mac = painted(app, &textures, OperatingSystem::Mac);
    run_command(&mut mac, "window.options", json!({"tab": "Advanced"}));
    press(&mut mac, "options.macKeyTips.shift_option");
    mac.rest();
    save_png(&dir.join("mac-options.png"), paint(&mac, &textures));
    press(&mut mac, "options.ok");
    shift_option_tap(&mut mac);
    mac.rest();
    save_png(&dir.join("mac-boxes.png"), paint(&mac, &textures));

    let textures = Textures::default();
    let host: Arc<dyn PageHost> = Page::new(Browser::Chromium);
    let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None).with_page_host(host);
    let mut web = painted(app, &textures, OperatingSystem::Windows);
    alt_period(&mut web);
    web.rest();
    save_png(&dir.join("browser-boxes.png"), paint(&web, &textures));
}

/// A window that keeps what is painted, on the system `os`.
fn painted(app: DiacraftApp, textures: &Textures, os: OperatingSystem) -> Window {
    let mut w = egui_kittest::Harness::builder()
        .with_size(WIDE)
        .with_pixels_per_point(1.0)
        .renderer(textures.clone())
        .build_eframe(|_| app.with_clock(diacraft_ui_egui::clock::Clock::manual()));
    w.ctx.set_os(os);
    w.rest();
    w
}
