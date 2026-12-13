//! AutoRecover's setting in File, Options: the **Save** page and its row "Save AutoRecover information every [n] minutes":
//! a check box, on at first, and a box of minutes from 1 to 120, 10 at first. Clearing the box turns the copies off. The window command `window.recoveryInterval {minutes}` is what OK
//! sends, with 0 for off. The setting is one of the person's settings (`[interface] recovery_minutes`), saved when OK closes the dialog with it changed. Every profile is in a memory host.

use std::sync::Arc;

use diacraft_ui_egui::prefs_host::{LocaleSource, MemoryHost, Profile, WindowPrefs};
use diacraft_ui_egui::{DiacraftApp, start_session};
use egui::accesskit::Toggled;
use egui::{Key, Modifiers};
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::json;

use crate::connector_fill::hit;
use crate::editing::{key, type_text};
use crate::support::{Rest, Window, press, run_command, window};

/// The caption of the check box.
const CAPTION: &str = "Save AutoRecover information every";
const SIZE: [f32; 2] = [900.0, 600.0];

/// The window of a start with the person's settings in `host`.
fn open(host: &Arc<MemoryHost>) -> Window {
    let (profile, _) = Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None));
    let mut w = window(DiacraftApp::new(start_session(), None).with_prefs(profile), SIZE);
    w.rest();
    w
}

/// The minutes between copies as the window state says them (0: off).
fn interval(w: &Window) -> u64 {
    w.state().window_state()["recovery"]["interval"].as_u64().unwrap()
}

/// Whether the check box of the open Save page is ticked.
fn ticked(w: &Window) -> bool {
    w.get_by_label(CAPTION).accesskit_node().toggled() == Some(Toggled::True)
}

/// Opens File, Options on the Save page.
fn save_page(w: &mut Window) {
    run_command(w, "window.options", json!({"tab": "Save"}));
}

/// Replaces what the minutes box holds.
fn type_minutes(w: &mut Window, text: &str) {
    hit(w, "options.recoveryMinutes");
    key(w, Key::A, Modifiers::COMMAND);
    if text.is_empty() {
        key(w, Key::Backspace, Modifiers::NONE);
    } else {
        type_text(w, text);
    }
}

/// The Save section is in the list and works; its page holds the row, ticked and showing 10 for a new profile, and the Advanced page holds no box for it.
#[test]
fn the_save_page_holds_the_row_ticked_with_ten_minutes() {
    let host = Arc::new(MemoryHost::default());
    let mut w = open(&host);
    assert_eq!(interval(&w), 10, "a new profile copies every ten minutes");
    save_page(&mut w);
    assert_eq!(w.state().options_dialog_tab(), Some("Save"));
    assert!(w.state().element("options.section.Save").unwrap().enabled, "the section works");
    assert!(w.state().element("options.recovery").unwrap().enabled);
    assert!(w.state().element("options.recoveryMinutes").unwrap().enabled);
    assert!(ticked(&w));
    assert_eq!(w.state().options_dialog_recovery(), Some((true, "10".to_owned())));
    run_command(&mut w, "window.options", json!({"tab": "Advanced"}));
    assert!(w.state().element("options.recoveryMinutes").is_none(), "the Advanced page holds no box for it");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Clearing the check box and OK turns the copies off and the profile keeps it; a new window shows the box clear, with the minutes box greyed, and ticking it again gives ten.
#[test]
fn clearing_the_box_turns_the_copies_off_and_the_profile_keeps_it() {
    let host = Arc::new(MemoryHost::default());
    let mut w = open(&host);
    save_page(&mut w);
    press(&mut w, "options.recovery");
    assert!(!ticked(&w));
    assert!(!w.state().element("options.recoveryMinutes").unwrap().enabled, "the minutes box is greyed while the check box is clear");
    assert_eq!(interval(&w), 10, "nothing is set until OK");
    press(&mut w, "options.ok");
    w.rest();
    assert!(w.state().options_dialog_tab().is_none());
    assert_eq!(interval(&w), 0);
    w.state_mut().prefs_mut().unwrap().flush().unwrap();
    let text = host.config_text().unwrap();
    assert!(text.contains("recovery_minutes = 0"), "{text}");

    let mut again = open(&host);
    assert_eq!(interval(&again), 0, "the next window starts with the copies off");
    save_page(&mut again);
    assert!(!ticked(&again));
    press(&mut again, "options.recovery");
    assert!(ticked(&again));
    assert_eq!(again.state().options_dialog_recovery(), Some((true, "10".to_owned())), "ticked again, the box shows ten");
    press(&mut again, "options.ok");
    again.rest();
    assert_eq!(interval(&again), 10);
}

/// The minutes box takes a whole number from 1 to 120; OK sends it, and it is saved with the settings.
#[test]
fn the_minutes_box_takes_one_to_a_hundred_and_twenty() {
    let host = Arc::new(MemoryHost::default());
    let mut w = open(&host);
    for (typed, kept) in [("45", 45), ("1", 1), ("120", 120), ("007", 7)] {
        save_page(&mut w);
        type_minutes(&mut w, typed);
        press(&mut w, "options.ok");
        w.rest();
        assert!(w.state().options_dialog_tab().is_none(), "{typed}: OK closed the dialog");
        assert_eq!(interval(&w), kept, "{typed}");
    }
    w.state_mut().prefs_mut().unwrap().flush().unwrap();
    assert!(host.config_text().unwrap().contains("recovery_minutes = 7"));
}

/// A box that holds no whole number from 1 to 120 is refused in words under the box: the dialog stays open on the Save page and nothing is sent.
#[test]
fn a_number_out_of_range_is_refused_in_words_and_the_dialog_stays_open() {
    let host = Arc::new(MemoryHost::default());
    let mut w = open(&host);
    for refused in ["0", "121", "1000", "ten", "1.5", "-3", ""] {
        run_command(&mut w, "window.options", json!({"tab": "Save"}));
        type_minutes(&mut w, refused);
        press(&mut w, "options.ok");
        assert_eq!(w.state().options_dialog_tab(), Some("Save"), "{refused:?}: the dialog stays open");
        assert_eq!(w.state().options_dialog_error(), Some("Type a whole number from 1 to 120."), "{refused:?}");
        assert!(w.state().element("options.recoveryMinutes.error").is_some(), "{refused:?}: the words are under the box");
        assert_eq!(interval(&w), 10, "{refused:?} changed nothing");
    }
    // OK pressed on another page brings the Save page back, where the words are.
    press(&mut w, "options.section.Advanced");
    assert_eq!(w.state().options_dialog_tab(), Some("Advanced"));
    press(&mut w, "options.ok");
    assert_eq!(w.state().options_dialog_tab(), Some("Save"), "the page that shows the refusal opens");
    assert_eq!(interval(&w), 10);
    assert_eq!(w.state().ui_panics(), 0);
}

/// A box left unticked is not read: text a person left in it does not stop OK, and the copies are off.
#[test]
fn a_clear_box_does_not_read_the_minutes_box() {
    let host = Arc::new(MemoryHost::default());
    let mut w = open(&host);
    save_page(&mut w);
    type_minutes(&mut w, "nonsense");
    press(&mut w, "options.recovery");
    press(&mut w, "options.ok");
    w.rest();
    assert!(w.state().options_dialog_tab().is_none(), "OK closed the dialog");
    assert_eq!(interval(&w), 0);
}

/// Cancel and Escape send nothing, and an OK with nothing changed sends nothing.
#[test]
fn cancel_and_an_ok_with_nothing_changed_leave_the_setting_alone() {
    let host = Arc::new(MemoryHost::default());
    let mut w = open(&host);
    save_page(&mut w);
    type_minutes(&mut w, "30");
    press(&mut w, "options.recovery");
    press(&mut w, "options.cancel");
    w.rest();
    assert_eq!(interval(&w), 10, "Cancel sends nothing");
    save_page(&mut w);
    assert!(ticked(&w), "the box shows the setting, not what was cancelled");
    assert_eq!(w.state().options_dialog_recovery(), Some((true, "10".to_owned())));
    press(&mut w, "options.ok");
    w.rest();
    assert_eq!(interval(&w), 10, "an OK with nothing changed sends nothing");
}

/// What OK sends is what the dialog's own choice changed: an interval that `window.recoveryInterval` set while Options was open is not turned back by an OK on a
/// Save page nobody edited (the row compares with what the window had when the dialog opened).
#[test]
fn an_ok_on_an_untouched_save_page_keeps_what_was_set_while_options_was_open() {
    let host = Arc::new(MemoryHost::default());
    let mut w = open(&host);
    save_page(&mut w);
    run_command(&mut w, "window.recoveryInterval", json!({"minutes": 0}));
    assert_eq!(interval(&w), 0);
    press(&mut w, "options.ok");
    w.rest();
    assert_eq!(interval(&w), 0, "the copies stay off");
}

/// The window command does what the box does, with no dialog: 0 to 120 minutes, 0 off; anything else is refused in words.
#[test]
fn the_command_takes_zero_to_a_hundred_and_twenty_without_the_dialog() {
    let host = Arc::new(MemoryHost::default());
    let mut w = open(&host);
    for minutes in [0, 1, 60, 120] {
        run_command(&mut w, "window.recoveryInterval", json!({"minutes": minutes}));
        assert_eq!(interval(&w), minutes);
        assert!(w.state().options_dialog_tab().is_none(), "no dialog");
    }
    for refused in [json!({"minutes": 121}), json!({"minutes": -1}), json!({"minutes": "ten"}), json!({"minutes": 2.5}), json!({})] {
        let said = w.state_mut().execute("window.recoveryInterval", &refused).unwrap_err().to_string();
        assert!(said.contains("whole number from 0 to 120"), "{refused}: {said}");
        assert_eq!(interval(&w), 120, "{refused} changed nothing");
    }
    assert_eq!(w.state().ui_panics(), 0);
}

/// A window with no profile keeps the setting for its run, as the other options do.
#[test]
fn a_window_with_no_profile_keeps_the_setting_for_its_run() {
    let mut w = window(DiacraftApp::new(start_session(), None), SIZE);
    w.rest();
    assert_eq!(interval(&w), 10);
    run_command(&mut w, "window.recoveryInterval", json!({"minutes": 25}));
    assert_eq!(interval(&w), 25);
    save_page(&mut w);
    assert_eq!(w.state().options_dialog_recovery(), Some((true, "25".to_owned())));
}

/// A settings file that holds a number past 120 reads as 120, and says so; a number of 0 reads as off.
#[test]
fn a_number_past_the_range_in_the_settings_file_comes_into_it() {
    let host = Arc::new(MemoryHost::default());
    host.set_config("[interface]\nrecovery_minutes = 500\n");
    let (profile, report) = Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None));
    assert!(report.notes.iter().any(|note| note.contains("AutoRecover") && note.contains("120")), "{:?}", report.notes);
    let mut w = window(DiacraftApp::new(start_session(), None).with_prefs(profile), SIZE);
    w.rest();
    assert_eq!(interval(&w), 120);
    let zero = Arc::new(MemoryHost::default());
    zero.set_config("[interface]\nrecovery_minutes = 0\n");
    assert_eq!(interval(&open(&zero)), 0);
}

/// The settings file holds the AutoRecover interval beside the language of the window's words (`[interface] display_language`): a change of either one,
/// saved, keeps the other as the file had it, and the next window reads both.
#[test]
fn the_interval_and_the_window_s_language_are_saved_side_by_side() {
    let host = Arc::new(MemoryHost::default());
    host.set_config("schema_version = 1\n[interface]\ndisplay_language = \"de\"\nrecovery_minutes = 25\n");
    let mut w = open(&host);
    assert_eq!(interval(&w), 25);
    run_command(&mut w, "window.recoveryInterval", json!({"minutes": 7}));
    let profile = w.state_mut().prefs_mut().unwrap();
    profile.flush().unwrap();
    let text = host.config_text().unwrap();
    assert!(text.contains("recovery_minutes = 7") && text.contains("display_language = \"de\""), "{text}");

    profile.update(|prefs| prefs.interface.display_language = "pt-BR".to_owned());
    profile.flush().unwrap();
    let text = host.config_text().unwrap();
    assert!(text.contains("recovery_minutes = 7") && text.contains("display_language = \"pt-BR\""), "{text}");

    let again = open(&host);
    assert_eq!(interval(&again), 7);
    assert_eq!(again.state().prefs().unwrap().get().interface.display_language, "pt-BR");
}
