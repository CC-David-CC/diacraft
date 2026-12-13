//! A start that brings recovery copies back (AutoRecover): **an untouched drawing is never kept or offered**, and
//! **a start that brings back drawings shows those and no blank drawing beside them**. Every window here has a store in a folder of its own, a profile in memory and the clock
//! of the tests, so nothing reads or writes the person's settings or copies, and the interval passes when the test says so.

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use diacraft_engine::prefs::RecentStore;
use diacraft_engine::prefs::recent::{TimeZone, Timestamp};
use diacraft_ui_egui::prefs_host::{LocaleSource, Profile, WindowPrefs};
use diacraft_ui_egui::{DiacraftApp, start_session};
use egui::{Key, Modifiers};
use egui_kittest::kittest::Queryable;
use serde_json::json;

use crate::editing::key;
use crate::support::{Rest, TempDir, Window, press, run_command, window};

const SIZE: [f32; 2] = [900.0, 600.0];

/// The default interval of the setting, in minutes.
const INTERVAL: u64 = 10;

/// A window that starts as the program does, on a new blank drawing, with its recovery store in `root`.
fn start(root: &Path) -> Window {
    let prefs = Profile::<WindowPrefs>::in_memory(LocaleSource::Fixed(None));
    let mut w = window(DiacraftApp::new(start_session(), None).with_prefs(prefs).with_recovery(root.to_path_buf()), SIZE);
    w.rest();
    w
}

/// Lets the interval pass and the copy it asks for be written.
fn let_the_interval_pass(w: &mut Window) {
    w.advance(Duration::from_secs(INTERVAL * 60));
    w.rest();
}

/// Leaves one copy in `root` the way a window that ends without saving does: a shape dropped, the interval gone by, the window gone with no close.
fn leave_a_copy(root: &Path) {
    leave_a_copy_from(root, start(root));
}

/// [`leave_a_copy`] from the window `w`, which starts on a new blank drawing with its store in `root`.
fn leave_a_copy_from(root: &Path, mut w: Window) {
    assert_eq!(w.state().window_state()["recovery"]["copies"], 0, "{} starts with no copy", root.display());
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 2.0}));
    // The frames after the drop set the interval's end; the interval then goes by and the copy is written.
    let_the_interval_pass(&mut w);
    assert!(w.state().is_dirty(), "a copy is no save");
}

/// How many folders of copies the store at `root` holds on disk now.
fn copies_on_disk(root: &Path) -> usize {
    std::fs::read_dir(root).unwrap().flatten().filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir())).count()
}

fn copies(w: &Window) -> u64 {
    w.state().window_state()["recovery"]["copies"].as_u64().unwrap()
}

fn card_open(w: &Window) -> bool {
    w.state().window_state()["recovery"]["card"].as_bool().unwrap()
}

fn shapes_on_view(w: &Window) -> usize {
    w.state().session().document().unwrap().first_foreground_page().unwrap().shapes.len()
}

/// A drawing nobody touched is never copied, so a start after hours of it finds nothing to offer and shows no card.
#[test]
fn an_untouched_drawing_is_never_kept_or_offered() {
    let root = TempDir::new("recovery-untouched");
    let mut w = start(root.path());
    for _ in 0..3 {
        let_the_interval_pass(&mut w);
    }
    assert!(!w.state().is_dirty());
    drop(w);
    let again = start(root.path());
    assert_eq!(copies(&again), 0, "nothing was kept for the untouched drawing");
    assert!(!card_open(&again), "and nothing is offered");
    assert_eq!(shapes_on_view(&again), 0, "the start is the new blank drawing");
}

/// A start that finds a copy lists it in a card over the new blank drawing, and **Open puts the copy in the place of that drawing**, so the window holds
/// the recovered drawing, unsaved and with no file, and no blank drawing beside it.
#[test]
fn opening_a_copy_at_start_leaves_no_blank_drawing_beside_it() {
    let root = TempDir::new("recovery-start");
    leave_a_copy(root.path());
    let mut w = start(root.path());
    assert_eq!(copies(&w), 1, "the copy the last window left is listed");
    assert!(card_open(&w), "and offered in a card");
    assert_eq!(shapes_on_view(&w), 0, "over the new blank drawing, which holds nothing");
    assert!(!w.state().is_dirty());
    assert!(w.state().element("recovery.open.0").is_some_and(|e| e.enabled), "an untouched drawing does not stop Open");
    press(&mut w, "recovery.open.0");
    w.rest();
    assert!(!card_open(&w), "Open closes the card");
    assert_eq!(shapes_on_view(&w), 1, "the drawing on view is the recovered one, with the shape that was dropped");
    assert!(w.state().display_name().contains("(Recovered)"), "{}", w.state().display_name());
    assert!(w.state().is_dirty(), "it is unsaved");
    assert!(w.state().session().path().is_none(), "and has no file");
    assert!(w.state().session().document().unwrap().pages.len() == 1, "the new blank drawing's page is not beside it");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Later closes the card and keeps the copy, which File, Recover Drawings (`window.recover`) lists again.
#[test]
fn later_keeps_the_copy_and_recover_drawings_lists_it_again() {
    let root = TempDir::new("recovery-later");
    leave_a_copy(root.path());
    let mut w = start(root.path());
    assert!(card_open(&w));
    press(&mut w, "recovery.later");
    assert!(!card_open(&w));
    assert_eq!(copies(&w), 1, "the copy stays");
    assert_eq!(shapes_on_view(&w), 0, "the blank drawing stays too: nothing was recovered");
    run_command(&mut w, "window.recover", json!({}));
    assert!(card_open(&w), "the list is shown again");
}

/// Discard deletes the copy for good: the list is empty, the card closes, and a window that starts later finds nothing.
#[test]
fn discard_deletes_the_copy() {
    let root = TempDir::new("recovery-discard");
    leave_a_copy(root.path());
    let mut w = start(root.path());
    press(&mut w, "recovery.discard.0");
    w.rest();
    assert_eq!(copies(&w), 0);
    assert!(!card_open(&w));
    drop(w);
    let again = start(root.path());
    assert_eq!(copies(&again), 0, "the copy is gone from the folder");
}

/// Closing a drawing without saving removes its copy before the window's end returns, so that the process may end at once: the folder holds no copy of the
/// drawing that was thrown away (the Options text says closing the drawing on purpose removes its copy), and a window that starts later offers nothing.
#[test]
fn closing_without_saving_leaves_no_copy_under_the_store() {
    let root = TempDir::new("recovery-closed");
    let mut w = start(root.path());
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 2.0}));
    let_the_interval_pass(&mut w);
    assert_eq!(copies_on_disk(root.path()), 1, "the copy was written while the window worked");
    eframe::App::on_exit(w.state_mut());
    assert_eq!(copies_on_disk(root.path()), 0, "no folder of a copy is left when the window's end returns");
    assert_eq!(std::fs::read_dir(root.path()).unwrap().flatten().filter(|entry| entry.file_name() != "recovery.lock").count(), 0, "and no file");
    drop(w);
    let again = start(root.path());
    assert_eq!(copies(&again), 0, "a later start offers nothing");
    assert!(!card_open(&again));
}

/// A drawing with unsaved changes on view is never replaced by Open: the button is greyed, and the card says to save first.
#[test]
fn open_waits_while_the_drawing_on_view_has_unsaved_changes() {
    let root = TempDir::new("recovery-dirty");
    leave_a_copy(root.path());
    let mut w = start(root.path());
    w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 4.0})).unwrap();
    w.rest();
    assert!(card_open(&w));
    assert!(!w.state().element("recovery.open.0").unwrap().enabled, "Open is greyed over unsaved changes");
    assert!(w.state().element("recovery.discard.0").unwrap().enabled, "Discard is not");
}

/// Once Open has put a copy on view, the list no longer holds it: the card would offer an Open and a Discard of the drawing on view, which its own
/// window holds and refuses. With no other copy, File, Recover Drawings is refused in words.
#[test]
fn an_opened_copy_leaves_the_list() {
    let root = TempDir::new("recovery-opened");
    leave_a_copy(root.path());
    let mut w = start(root.path());
    press(&mut w, "recovery.open.0");
    w.rest();
    assert!(w.state().display_name().contains("(Recovered)"), "{}", w.state().display_name());
    assert_eq!(copies(&w), 0, "the copy on view is not listed");
    let refused = w.state_mut().execute("window.recover", &json!({}));
    assert!(refused.as_ref().is_err_and(|e| e.to_string().contains("no recovery copies")), "{refused:?}");
    assert!(!card_open(&w));
}

/// File, Recover Drawings with no copy to list is refused in words, as the File view greys its entry.
#[test]
fn recover_drawings_with_no_copies_is_refused_in_words() {
    let root = TempDir::new("recovery-none");
    let mut w = start(root.path());
    assert_eq!(copies(&w), 0);
    let refused = w.state_mut().execute("window.recover", &json!({}));
    assert!(refused.as_ref().is_err_and(|e| e.to_string().contains("no recovery copies")), "{refused:?}");
    assert!(!card_open(&w));
}

/// The card is a dialog like every other: its help button opens the help of recovery and leaves the card open, and F1 names it.
#[test]
fn the_card_has_its_help_button_and_f1_names_it() {
    let root = TempDir::new("recovery-help");
    leave_a_copy(root.path());
    let mut w = start(root.path());
    assert!(card_open(&w));
    assert!(w.state().element("dialog.help.recovery").is_some(), "the card has its help button");
    key(&mut w, Key::F1, Modifiers::NONE);
    assert_eq!(w.state().window_state()["help"]["context"], "dialog:recovery");
    assert!(card_open(&w), "F1 leaves the card open");
    press(&mut w, "dialog.help.recovery");
    w.rest();
    assert_eq!(w.state().window_state()["help"]["open"], true);
    assert!(card_open(&w), "and so does its help button");
}

/// The card tells when each copy was written as the list of recent drawings tells a time, in the computer's time zone: the time of day for a copy of
/// today. The copy here was written at 09:05 UTC and the card read at noon, in UTC.
#[test]
fn the_card_tells_when_a_copy_was_written_as_the_recent_list_does() {
    let root = TempDir::new("recovery-time");
    let mut session = start_session();
    session.pin_clock(Some(1_797_066_300));
    let prefs = Profile::<WindowPrefs>::in_memory(LocaleSource::Fixed(None));
    let mut first = window(DiacraftApp::new(session, None).with_prefs(prefs).with_recovery(root.path().to_path_buf()), SIZE);
    first.rest();
    leave_a_copy_from(root.path(), first);
    let noon = Timestamp::from_second(1_797_076_800).unwrap();
    let recent = RecentStore::in_memory().with_clock(Arc::new(move || noon)).with_zone(TimeZone::UTC);
    let prefs = Profile::<WindowPrefs>::in_memory(LocaleSource::Fixed(None));
    let mut w = window(DiacraftApp::new(start_session(), None).with_prefs(prefs).with_recent(recent).with_recovery(root.path().to_path_buf()), SIZE);
    w.rest();
    assert!(card_open(&w));
    assert!(w.query_by_label("Never saved — 09:05").is_some(), "the copy's line tells the time of day");
    assert!(w.query_by_label_contains("2026-12-12T").is_none(), "and not the time as the details file writes it");
}

/// Pictures of the Recover drawings card at a start that found a copy, and of the Save page of File, Options, written to the folder `RECOVERY_SHOTS` names,
/// for a person to look at. Not a test of anything.
#[test]
#[ignore = "writes pictures of the Recover drawings card and the Save page to RECOVERY_SHOTS"]
fn a_look_at_the_recover_drawings_card_and_the_save_page() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("RECOVERY_SHOTS").expect("RECOVERY_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    let root = TempDir::new("recovery-look");
    leave_a_copy(root.path());
    let textures = Textures::default();
    let prefs = Profile::<WindowPrefs>::in_memory(LocaleSource::Fixed(None));
    let app = DiacraftApp::new(start_session(), None).with_prefs(prefs).with_recovery(root.path().to_path_buf());
    let mut w = crate::support::fast_window_with(app, SIZE, textures.clone());
    w.rest();
    assert!(card_open(&w));
    save_png(&dir.join("recover-drawings-card.png"), paint(&w, &textures));
    press(&mut w, "recovery.later");
    w.rest();
    run_command(&mut w, "window.options", json!({"tab": "Save"}));
    w.rest();
    save_png(&dir.join("options-save-page.png"), paint(&w, &textures));
    assert_eq!(w.state().ui_panics(), 0);
}

/// The drawing's own title is its file's Title property, which a save writes: Open keeps the title the copy holds, and "(Recovered)" is only the
/// window's name for the drawing until it has a file of its own.
#[test]
fn an_opened_copy_keeps_the_drawing_s_own_title() {
    let root = TempDir::new("recovery-title");
    leave_a_copy(root.path());
    let mut w = start(root.path());
    press(&mut w, "recovery.open.0");
    w.rest();
    assert_eq!(&*w.state().session().document().unwrap().title, "Untitled", "the title a new drawing has, as the copy holds it");
    assert_eq!(w.state().display_name(), "Drawing1 (Recovered)");
    let saved = root.path().join("kept.diacraft");
    run_command(&mut w, "file.save_as", json!({"path": saved}));
    assert_eq!(w.state().display_name(), "kept.diacraft", "a file of its own names it");
    assert_eq!(&*w.state().session().document().unwrap().title, "Untitled", "and the title it saved is the drawing's");
}
