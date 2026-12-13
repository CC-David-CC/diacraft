//! The title bar's search box.
//! The keyboard and the pointer are given to egui as a person's would be; the rows are
//! read from `window.search`'s answer and from the elements the window drew. Nothing here needs a display, a network or the person's files.

use std::sync::Arc;

use diacraft_engine::prefs::recent::RecentStore;
use diacraft_help::tables::{MapTarget, Place};
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::prefs_host::{LocaleSource, MemoryHost, Profile, WindowPrefs};
use diacraft_ui_egui::shortcuts::KeyTaker;
use eframe::App;
use egui::accesskit::Role;
use egui::os::OperatingSystem;
use egui::{Event, Key, Modifiers, Pos2};
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::{Value, json};

use crate::editing::{click_at, edit_window_with, key, legacy_drop, shape_ids, three_shapes, type_text};
use crate::keytips::{alt_tap, linux_window, linux_window_with, typed};
use crate::sheet_window::sheet;
use crate::support::{Rest, TempDir, Window, click, run_command};

const WIDE: [f32; 2] = [1280.0, 800.0];
/// A window too narrow for the box (its smallest width is 110 points).
const NARROW: f32 = 380.0;

fn alt() -> Modifiers {
    Modifiers { alt: true, ..Modifiers::NONE }
}

fn mac_find() -> Modifiers {
    Modifiers { alt: true, mac_cmd: true, command: true, ..Modifiers::NONE }
}

/// Alt+Q as a platform gives it: the key press, and the letter some platforms type with it, in one frame.
fn alt_q(w: &mut Window) {
    w.input_mut().events.push(Event::Key { key: Key::Q, physical_key: None, pressed: true, repeat: false, modifiers: alt() });
    w.input_mut().events.push(Event::Text("q".to_owned()));
    w.step();
    w.input_mut().events.push(Event::Key { key: Key::Q, physical_key: None, pressed: false, repeat: false, modifiers: alt() });
    w.step();
    w.rest();
}

fn state(w: &Window) -> Value {
    w.state().window_state()["search"].clone()
}

fn is_open(w: &Window) -> bool {
    state(w)["open"] == json!(true)
}

fn in_box(w: &Window) -> bool {
    state(w)["focused"] == json!(true)
}

fn query(w: &Window) -> String {
    state(w)["query"].as_str().unwrap_or_default().to_owned()
}

fn reached(w: &Window) -> Value {
    state(w)["reached"].clone()
}

/// The rows the box shows, through `window.search` (which keeps the box as it is when it is open).
fn rows(w: &mut Window) -> Vec<Value> {
    assert!(is_open(w), "the list is open");
    let answer = w.state_mut().execute("window.search", &json!({})).unwrap();
    w.rest();
    answer["rows"].as_array().unwrap().clone()
}

fn labels(w: &mut Window) -> Vec<String> {
    rows(w).iter().map(|r| r["label"].as_str().unwrap().to_owned()).collect()
}

fn kinds(w: &mut Window) -> Vec<String> {
    rows(w).iter().map(|r| r["kind"].as_str().unwrap().to_owned()).collect()
}

fn ids(w: &mut Window) -> Vec<String> {
    rows(w).iter().map(|r| r["id"].as_str().unwrap_or_default().to_owned()).collect()
}

fn row_with(w: &mut Window, id: &str) -> usize {
    let all = ids(w);
    all.iter().position(|i| i == id).unwrap_or_else(|| panic!("no row {id} in {all:?}"))
}

fn row(w: &mut Window, id: &str) -> Value {
    let n = row_with(w, id);
    rows(w)[n].clone()
}

fn open_with(w: &mut Window, words: &str) {
    alt_q(w);
    assert!(in_box(w), "the keyboard is in the box");
    if !words.is_empty() {
        type_text(w, words);
    }
}

fn press(w: &mut Window, k: Key) {
    key(w, k, Modifiers::NONE);
}

/// Types `words`, moves down to the row `id` and presses Enter.
fn run_from_search(w: &mut Window, words: &str, id: &str) {
    open_with(w, words);
    let n = row_with(w, id);
    for _ in 0..=n {
        press(w, Key::ArrowDown);
    }
    assert_eq!(reached(w), json!(n), "Down reached the row {id}");
    press(w, Key::Enter);
}

fn drawn(w: &Window, name: &str) -> bool {
    w.state().element(name).is_some()
}

fn click_on(w: &mut Window, name: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, at);
    w.rest();
}

fn revision(w: &Window) -> u64 {
    w.state().session().revision()
}

fn selected(w: &Window) -> Vec<u32> {
    w.state().selection().to_vec()
}

/// A window with one rectangle, selected, as the vectors take it.
fn rectangle() -> (Window, u32) {
    let mut w = linux_window(WIDE);
    let id = legacy_drop(&mut w, "rectangle", 4.0, 5.0);
    w.state_mut().select(&[id]);
    w.rest();
    (w, id)
}

fn page_of(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().id
}

// ---------------------------------------------------------------------------------------------- opening and closing

/// Alt+Q from the page puts the keyboard in the box and opens the list; the letter is not typed, KeyTips do not show and the drawing is as it was.
#[test]
fn alt_q_focuses_the_box_and_opens_the_list() {
    let (mut w, id) = rectangle();
    let before = revision(&w);
    alt_q(&mut w);
    assert!(is_open(&w) && in_box(&w));
    assert_eq!(query(&w), "", "Alt+Q types no q");
    assert!(drawn(&w, "search.list"));
    assert!(w.state().window_state()["keytips"].is_null() || w.state().elements().iter().all(|e| !e.name.starts_with("keytip.")), "no boxes");
    assert_eq!((revision(&w), selected(&w)), (before, vec![id]));
}

/// KeyTips: Q on the first level opens Search, and the boxes go.
#[test]
fn the_key_tip_q_opens_search_and_closes_the_boxes() {
    let (mut w, _) = rectangle();
    alt_tap(&mut w);
    assert!(drawn(&w, "keytip.Q"));
    assert!(w.state().element("keytip.Q").unwrap().enabled, "Q's box is not greyed");
    typed(&mut w, Key::Q, "q");
    assert!(is_open(&w) && in_box(&w));
    assert_eq!(query(&w), "", "the key's letter is not typed into the box");
    assert!(w.state().elements().iter().all(|e| !e.name.starts_with("keytip.")));
}

/// On a Mac the key is Option+Command+F, and Alt+Q does not open the box.
#[test]
fn a_mac_opens_search_with_option_command_f_and_not_with_alt_q() {
    let (mut w, _) = rectangle();
    w.ctx.set_os(OperatingSystem::Mac);
    w.rest();
    alt_q(&mut w);
    assert!(!is_open(&w), "Alt+Q is not the Mac's key");
    w.input_mut().events.push(Event::Key { key: Key::F, physical_key: None, pressed: true, repeat: false, modifiers: mac_find() });
    // With Command held a Mac types nothing, so no letter comes with the press.
    w.step();
    w.rest();
    assert!(is_open(&w) && in_box(&w));
    assert_eq!(query(&w), "", "no f is typed");
}

/// The browser page takes Alt+Q, F1 and, on a Mac, Option+Command+F from the browser.
#[test]
fn the_browser_page_takes_the_search_and_help_keys() {
    let linux = KeyTaker::for_user_agent("Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 Chrome/140.0 Safari/537.36");
    assert!(linux.takes("q", "KeyQ", false, false, false, true), "Alt+Q");
    assert!(linux.takes("F1", "F1", false, false, false, false), "F1");
    assert!(!linux.takes("q", "KeyQ", false, false, false, false), "a plain q is typed");
    let mac = KeyTaker::for_user_agent("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 Chrome/140.0 Safari/537.36");
    assert!(mac.takes("ƒ", "KeyF", false, true, false, true), "Option+Command+F");
    assert!(mac.takes("F1", "F1", false, false, false, false), "F1");
}

/// In a modal dialog the key does nothing, and the command is refused in words.
#[test]
fn a_dialog_keeps_the_search_closed() {
    let (mut w, _) = rectangle();
    run_command(&mut w, "window.zoomDialog", json!({}));
    alt_q(&mut w);
    assert!(!is_open(&w));
    let refused = w.state_mut().execute("window.search", &json!({"query": "zoom"})).unwrap_err().to_string();
    assert!(refused.contains("dialog"), "{refused}");
}

/// Escape closes the list and keeps the text; a second Escape empties the box and gives the keyboard back, and the
/// selection is still there. Nothing runs.
#[test]
fn escape_closes_the_list_then_empties_the_box() {
    let (mut w, id) = rectangle();
    let zoom = w.state().zoom();
    let before = revision(&w);
    open_with(&mut w, "zoom");
    press(&mut w, Key::ArrowDown);
    press(&mut w, Key::ArrowDown);
    press(&mut w, Key::Escape);
    assert!(!is_open(&w), "the list is closed");
    assert_eq!(query(&w), "zoom", "the text is kept");
    assert!(!drawn(&w, "search.list"));
    press(&mut w, Key::Escape);
    assert_eq!(query(&w), "");
    assert!(!in_box(&w), "the keyboard is back on the page");
    assert_eq!((selected(&w), revision(&w)), (vec![id], before));
    assert_eq!(w.state().zoom(), zoom, "nothing ran");
    // The page has the keyboard: an arrow nudges the rectangle again.
    press(&mut w, Key::ArrowRight);
    assert!(revision(&w) > before);
}

/// A click outside closes the list and runs nothing.
#[test]
fn a_click_outside_closes_the_list() {
    let (mut w, _) = rectangle();
    let before = revision(&w);
    open_with(&mut w, "bold");
    let at = w.state().element("search.list").unwrap().rect;
    click(&mut w, Pos2::new(60.0, at.bottom() + 120.0));
    w.rest();
    assert!(!is_open(&w));
    assert_eq!(revision(&w), before);
}

/// Tab leaves the box for the next control in the window's order, which is the tab row (the box is drawn after Comments), and Shift+Tab for the one before.
#[test]
fn tab_leaves_the_box_for_the_next_control() {
    let (mut w, _) = rectangle();
    open_with(&mut w, "bold");
    press(&mut w, Key::Tab);
    assert!(!is_open(&w) && !in_box(&w));
    assert!(w.query_all(egui_kittest::kittest::By::new().predicate(|node| node.is_focused())).next().is_some(), "the keyboard is on another control");
    open_with(&mut w, "bold");
    key(&mut w, Key::Tab, Modifiers::SHIFT);
    assert!(!is_open(&w) && !in_box(&w));
}

// ---------------------------------------------------------------------------------------------- the rows

/// `print` gives at most five command rows with Print first and the help row after them, in DiaCraft's words; Enter shows the print view.
#[test]
fn print_is_first_and_the_help_row_follows() {
    let (mut w, _) = rectangle();
    open_with(&mut w, "print");
    let all = rows(&mut w);
    assert_eq!(all[0]["label"], "Print", "{all:?}");
    let commands = all.iter().filter(|r| r["kind"] == "command" || r["kind"] == "menu").count();
    assert!(commands <= 5, "{all:?}");
    let help = all.iter().position(|r| r["kind"] == "help").expect("the help row");
    assert_eq!(help, commands, "after the commands: {all:?}");
    assert_eq!(all[help]["label"], "Search help for \"print\"");
    assert!(all.iter().all(|r| !r["label"].as_str().unwrap().contains("Get Help on")));
    press(&mut w, Key::Enter);
    assert_eq!(w.state().window_state()["backstage"], "Print");
    assert!(!is_open(&w));
}

/// The keywords find Pictures though its label holds neither word.
#[test]
fn keywords_find_what_the_label_does_not_say() {
    let (mut w, _) = rectangle();
    open_with(&mut w, "add image");
    let found = row(&mut w, "PictureInsertFromFile");
    assert_eq!(found["label"], "Pictures");
    assert!(found["place"].as_str().unwrap().starts_with("Insert"), "{found}");
}

/// Text of spaces only is empty; emptied again, the list shows the recent commands as before.
#[test]
fn spaces_are_empty() {
    let (mut w, _) = rectangle();
    open_with(&mut w, "   ");
    assert!(rows(&mut w).is_empty(), "no command was run from search yet, and no help row");
    type_text(&mut w, "bold");
    assert!(!rows(&mut w).is_empty());
}

/// 100,000 characters pasted keep 255, the list shows in the frame and nothing breaks.
#[test]
fn a_huge_paste_is_cut() {
    let (mut w, _) = rectangle();
    open_with(&mut w, "");
    w.input_mut().events.push(Event::Paste("ab cd ".repeat(20_000)));
    w.step();
    w.rest();
    assert_eq!(query(&w).chars().count(), 255);
    assert!(is_open(&w));
    assert!(rows(&mut w).len() <= 11);
}

/// A query that matches no command shows the help row alone, with no line saying nothing matched; Enter searches the help pane.
#[test]
fn no_command_leaves_only_the_help_row() {
    let (mut w, _) = rectangle();
    open_with(&mut w, "zzqx");
    assert_eq!(labels(&mut w), vec!["Search help for \"zzqx\""]);
    assert_eq!(kinds(&mut w), vec!["help"]);
    press(&mut w, Key::Enter);
    assert!(!is_open(&w));
    let help = w.state().window_state()["help"].clone();
    assert_eq!(help["open"], true);
    assert_eq!(help["search"], "zzqx");
}

/// Group with nothing selected is listed greyed with the engine's reason; Enter on it runs nothing and the list stays.
#[test]
fn a_disabled_row_is_listed_with_its_reason_and_not_run() {
    let (mut w, _) = rectangle();
    click_at(&mut w, 9.0, 2.0);
    assert!(selected(&w).is_empty());
    let before = revision(&w);
    open_with(&mut w, "group");
    let first = rows(&mut w)[0].clone();
    assert_eq!(first["label"], "Group", "{first}");
    assert_eq!(first["enabled"], false);
    assert_eq!(first["reason"], "Nothing is selected", "the engine's reason, capitalised: {first}");
    press(&mut w, Key::ArrowDown);
    press(&mut w, Key::Enter);
    assert!(is_open(&w), "the list is still open");
    assert_eq!(revision(&w), before);
}

/// The empty box lists the five commands last run from search, newest first; a run from the ribbon is not counted.
#[test]
fn the_empty_box_lists_the_five_last_run_from_search() {
    let mut w = linux_window(WIDE);
    let three = three_shapes(&mut w);
    w.state_mut().select(&three);
    w.rest();
    run_from_search(&mut w, "bold", "Bold");
    run_from_search(&mut w, "print", "file.print");
    run_command(&mut w, "window.backstage", json!({"page": "close"}));
    w.state_mut().select(&three[..2]);
    w.rest();
    run_from_search(&mut w, "group", "ObjectsGroup");
    let group = selected(&w)[0];
    w.state_mut().select(&[group, three[2]]);
    w.rest();
    run_from_search(&mut w, "align center", "AlignShapesCenter");
    w.state_mut().select(&[group]);
    w.rest();
    run_from_search(&mut w, "bring to front", "ObjectBringToFront");
    run_from_search(&mut w, "rotate right", "ShapesRotateRight");
    run_command(&mut w, "edit.undo", json!({}));
    open_with(&mut w, "");
    assert_eq!(ids(&mut w), vec!["ShapesRotateRight", "ObjectBringToFront", "AlignShapesCenter", "ObjectsGroup", "file.print"]);
    assert_eq!(kinds(&mut w), vec!["command"; 5]);
}

/// The five are a key of the person's settings; an id the window does not know is dropped when read, and so is one over 64 bytes.
#[test]
fn the_recent_list_is_kept_in_the_settings() {
    let host = Arc::new(MemoryHost::default());
    let long = "x".repeat(65);
    host.set_config(&format!("[interface]\nrecent_search = [\"gone.command\", \"Bold\", \"{long}\", \"Italic\"]\n"));
    let profile = Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None)).0;
    let mut w = linux_window_with(WIDE, |app| app.with_prefs(profile));
    let id = legacy_drop(&mut w, "rectangle", 4.0, 5.0);
    w.state_mut().select(&[id]);
    w.rest();
    open_with(&mut w, "");
    assert_eq!(ids(&mut w), vec!["Bold", "Italic"]);
    press(&mut w, Key::Escape);
    press(&mut w, Key::Escape);
    run_from_search(&mut w, "underline", "Underline");
    w.state_mut().on_exit();
    let text = host.config_text().unwrap();
    assert!(text.contains("recent_search = [\"Underline\", \"Bold\", \"Italic\"]"), "{text}");
}

/// Quiet controls, queries and commands that need a value are not listed; hidden tabs are; Align's moves are rows of their own.
#[test]
fn the_candidates_are_what_a_person_can_run() {
    let (mut w, _) = rectangle();
    open_with(&mut w, "visual basic");
    assert_eq!(kinds(&mut w), vec!["help"], "a quiet control is not listed");
    press(&mut w, Key::Escape);
    press(&mut w, Key::Escape);
    open_with(&mut w, "inspect");
    assert!(ids(&mut w).iter().all(|i| i != "document.inspect"), "a query is not listed");
    press(&mut w, Key::Escape);
    press(&mut w, Key::Escape);
    open_with(&mut w, "rename");
    assert!(ids(&mut w).iter().all(|i| i != "page.rename"), "a command that needs a value is not listed");
    press(&mut w, Key::Escape);
    press(&mut w, Key::Escape);
    open_with(&mut w, "align cent");
    assert!(ids(&mut w).contains(&"AlignShapesCenter".to_owned()));
    press(&mut w, Key::Escape);
    press(&mut w, Key::Escape);
    open_with(&mut w, "shapesheet");
    assert_eq!(rows(&mut w)[0]["id"], "ShowShapeSheet", "the Developer tab is off and its button is listed");
}

/// A command of a contextual tab that is not showing is listed greyed, never hidden.
#[test]
fn a_contextual_command_is_listed_greyed() {
    let (mut w, _) = rectangle();
    open_with(&mut w, "fit to contents");
    let first = rows(&mut w)[0].clone();
    assert_eq!(first["label"], "Fit to Contents", "{first}");
    assert_eq!(first["enabled"], false);
}

/// Enter runs the first result, a split button's own command: the sheet of the rectangle opens, though the Developer tab is off.
#[test]
fn enter_opens_the_shapesheet_of_the_selected_shape() {
    let (mut w, id) = rectangle();
    open_with(&mut w, "shapesheet");
    press(&mut w, Key::Enter);
    assert_eq!(sheet(&w)["tabs"][0]["sheet"], json!({"kind": "shape", "page": 1, "id": id}));
}

/// Nothing of the drawing is listed; the recent drawings whose names hold the words follow the help row.
#[test]
fn nothing_of_the_drawing_is_listed_and_recent_drawings_follow() {
    let dir = TempDir::new("search-recent");
    let mut store = RecentStore::in_memory();
    for name in ["pump-room.vsdx", "valve.vsdx"] {
        let path = dir.file(name);
        std::fs::write(&path, b"x").unwrap();
        store.add(&path).unwrap();
    }
    let mut w = linux_window_with(WIDE, |app| app.with_recent(store));
    let id = legacy_drop(&mut w, "rectangle", 4.0, 5.0);
    let page = page_of(&w);
    run_command(&mut w, "shape.set_text", json!({"id": id, "page": page, "text": "pump"}));
    open_with(&mut w, "pump");
    assert_eq!(labels(&mut w), vec!["Search help for \"pump\"", "pump-room.vsdx"]);
    assert_eq!(kinds(&mut w), vec!["help", "drawing"]);
    press(&mut w, Key::Escape);
    press(&mut w, Key::Escape);
    open_with(&mut w, "");
    assert_eq!(kinds(&mut w), vec!["drawing", "drawing"], "before typing the newest recent drawings are listed");
    assert_eq!(labels(&mut w), vec!["valve.vsdx", "pump-room.vsdx"]);
}

// ---------------------------------------------------------------------------------------------- menus, galleries, keys

/// Right opens a menu row's side list, Left and Escape close it, and a row of it runs.
#[test]
fn a_menu_row_opens_a_side_list() {
    let mut w = linux_window(WIDE);
    let three = three_shapes(&mut w);
    w.state_mut().select(&three[..2]);
    w.rest();
    open_with(&mut w, "group");
    assert_eq!(rows(&mut w)[0]["kind"], "menu");
    press(&mut w, Key::ArrowDown);
    press(&mut w, Key::ArrowRight);
    assert!(drawn(&w, "search.side.0.0"), "the side list is drawn");
    press(&mut w, Key::ArrowLeft);
    assert!(!drawn(&w, "search.side.0.0"));
    assert!(is_open(&w));
    press(&mut w, Key::Enter);
    assert!(drawn(&w, "search.side.0.0"), "Enter opens it too");
    press(&mut w, Key::Escape);
    assert!(!drawn(&w, "search.side.0.0") && is_open(&w), "Escape closes the side list only");
    press(&mut w, Key::ArrowRight);
    let before = shape_ids(&w).len();
    press(&mut w, Key::Enter);
    assert!(!is_open(&w));
    assert_eq!(shape_ids(&w).len(), before - 1, "Group ran, two shapes became one: {:?}", w.state().notice());
}

/// A gallery row opens its tab and drops its gallery there, and applies nothing.
#[test]
fn a_gallery_row_opens_its_tab_and_drops_it() {
    let (mut w, _) = rectangle();
    let before = revision(&w);
    open_with(&mut w, "themes");
    let themes = rows(&mut w)[0].clone();
    assert_eq!(themes["label"], "Themes", "{themes}");
    press(&mut w, Key::Enter);
    w.rest();
    assert!(!is_open(&w));
    assert_eq!(w.state().window_state()["tab"], "Design");
    assert!(egui::Popup::is_any_open(&w.ctx), "the gallery is dropped");
    assert_eq!(revision(&w), before, "nothing is applied");
}

/// F1 on a reached row opens its topic; the list stays open with the row reached.
#[test]
fn f1_on_a_row_opens_its_topic() {
    let (mut w, _) = rectangle();
    open_with(&mut w, "zoom");
    press(&mut w, Key::ArrowDown);
    let at = reached(&w);
    let id = rows(&mut w)[0]["id"].as_str().unwrap().to_owned();
    let target = diacraft_help::embedded().map().get(&Place::Ribbon(id.clone())).cloned();
    let Some(MapTarget::Topic { id: topic, .. }) = target else { panic!("the row {id} has a topic in the map") };
    assert_ne!(topic, "home", "the row's topic is not the window's");
    press(&mut w, Key::F1);
    let help = w.state().window_state()["help"].clone();
    assert_eq!(help["open"], true);
    assert_eq!(help["topic"], json!(topic), "the row's topic, not the window's context topic: {help}");
    assert!(is_open(&w), "the list stays");
    assert_eq!(reached(&w), at);
}

/// With a word of a shape's text selected, Bold from search makes only that word bold, and the edit goes on with the word selected.
#[test]
fn bold_from_search_applies_to_the_selected_characters() {
    let (mut w, id) = rectangle();
    let page = page_of(&w);
    run_command(&mut w, "shape.set_text", json!({"id": id, "page": page, "text": "Total sum"}));
    w.state_mut().select(&[id]);
    w.rest();
    press(&mut w, Key::F2);
    press(&mut w, Key::Home);
    for _ in 0..5 {
        key(&mut w, Key::ArrowRight, Modifiers::SHIFT);
    }
    assert_eq!(w.state().edited_text_selection(), Some((0, 5)));
    open_with(&mut w, "bold");
    assert!(w.state().window_state()["editingText"].as_bool().unwrap(), "the edit stays open");
    press(&mut w, Key::Enter);
    assert!(w.state().window_state()["editingText"].as_bool().unwrap(), "the edit goes on");
    assert_eq!(w.state().edited_text_selection(), Some((0, 5)));
    let said = |w: &mut Window, a: usize, b: usize| {
        let mut answer = w.state_mut().execute("shape.formatting", &json!({"ids": [id], "page": page, "start": a, "end": b})).unwrap();
        answer["shapes"][0].take()
    };
    assert_eq!(said(&mut w, 0, 5)["bold"], true);
    assert_eq!(said(&mut w, 6, 9)["bold"], false, "the rest is as it was");
    // Escape twice goes back into the text with the selection where it was.
    open_with(&mut w, "ital");
    press(&mut w, Key::Escape);
    press(&mut w, Key::Escape);
    assert!(w.state().window_state()["editingText"].as_bool().unwrap());
    assert_eq!(w.state().edited_text_selection(), Some((0, 5)));
    type_text(&mut w, "Sum");
    press(&mut w, Key::Escape);
    let text = diacraft_engine::draw::shown_text_view(w.state().session().document().unwrap(), page, id).unwrap();
    assert_eq!(text.chars, "Sum sum", "typing went on into the text");
}

/// The pointer runs a row.
#[test]
fn a_click_runs_a_row() {
    let (mut w, id) = rectangle();
    let before = revision(&w);
    open_with(&mut w, "bold");
    click_on(&mut w, "search.row.0");
    assert!(!is_open(&w));
    assert!(revision(&w) > before, "Bold ran");
    assert_eq!(selected(&w), vec![id], "and the selection stays");
}

// ---------------------------------------------------------------------------------------------- collapsed and narrow

fn collapsed_profile() -> Profile<WindowPrefs> {
    let host = Arc::new(MemoryHost::default());
    host.set_config("[interface]\ncollapse_search = true\n");
    Profile::<WindowPrefs>::open_host(host, LocaleSource::Fixed(None)).0
}

/// Collapsed, a magnifier stands at the right of the title bar; the key and a click open the full box over the bar, and it
/// shrinks again when the list closes.
#[test]
fn collapsed_the_box_is_a_magnifier() {
    let mut w = edit_window_with(WIDE, |app: DiacraftApp| app.with_prefs(collapsed_profile()));
    w.ctx.set_os(OperatingSystem::Nix);
    w.rest();
    assert!(drawn(&w, "titlebar.magnifier"));
    assert!(!drawn(&w, "titlebar.search"));
    let magnifier = w.state().element("titlebar.magnifier").unwrap().rect;
    let account = w.state().element("titlebar.account").unwrap().rect;
    assert!(magnifier.right() <= account.left() && account.left() - magnifier.right() < 60.0, "at the right end: {magnifier:?} {account:?}");
    alt_q(&mut w);
    assert!(drawn(&w, "titlebar.search") && in_box(&w));
    press(&mut w, Key::Escape);
    press(&mut w, Key::Escape);
    assert!(!drawn(&w, "titlebar.search"), "it shrinks again");
    click_on(&mut w, "titlebar.magnifier");
    assert!(drawn(&w, "titlebar.search") && in_box(&w));
}

/// A window too narrow for the box shows the magnifier, never nothing.
#[test]
fn a_narrow_window_shows_the_magnifier() {
    let mut w = linux_window([NARROW, 600.0]);
    assert!(drawn(&w, "titlebar.magnifier"), "search is never missing");
    assert!(!drawn(&w, "titlebar.search"));
    alt_q(&mut w);
    assert!(drawn(&w, "titlebar.search") && in_box(&w));
    let search = w.state().element("titlebar.search").unwrap().rect;
    assert!(search.left() >= 0.0 && search.right() <= NARROW, "{search:?}");
    type_text(&mut w, "zoom");
    let list = w.state().element("search.list").unwrap().rect;
    assert!(list.left() >= 0.0 && list.right() <= NARROW + 0.5, "the list stays in the window: {list:?}");
}

// ---------------------------------------------------------------------------------------------- accessibility

/// The box is a combo box named Search; a disabled row reached says so, is the active descendant, and the list says how many results.
#[test]
fn the_box_and_its_rows_are_named_for_a_screen_reader() {
    let (mut w, _) = rectangle();
    click_at(&mut w, 9.0, 2.0);
    open_with(&mut w, "group");
    press(&mut w, Key::ArrowDown);
    let count = rows(&mut w).len();
    let combo = w.get_by_role_and_label(Role::EditableComboBox, "Search");
    let node = combo.accesskit_node();
    assert_eq!(node.description().as_deref(), Some(format!("{count} results").as_str()));
    let active = node.active_descendant().expect("the reached row");
    assert_eq!(active.label().as_deref(), Some("Group"));
    assert!(active.is_disabled(), "a disabled row is read as unavailable");
    assert!(active.description().unwrap_or_default().starts_with("menu"), "{:?}", active.description());
}

// ---------------------------------------------------------------------------------------------- window.search

/// `window.search` fills the box and answers the rows as the box shows them; `run` runs the row as Enter would and `close` closes the list.
#[test]
fn window_search_answers_the_rows_and_runs_one() {
    let (mut w, _) = rectangle();
    let answer = w.state_mut().execute("window.search", &json!({"query": "bold"})).unwrap();
    w.rest();
    assert_eq!(answer["open"], true);
    assert_eq!(answer["query"], "bold");
    let first = answer["rows"][0].clone();
    assert_eq!(first["kind"], "command");
    assert_eq!(first["label"], "Bold");
    assert_eq!(first["place"], "Home \u{203a} Font");
    assert_eq!(first["enabled"], true);
    assert!(is_open(&w) && in_box(&w));
    let before = revision(&w);
    w.state_mut().execute("window.search", &json!({"run": 0})).unwrap();
    w.rest();
    assert!(revision(&w) > before, "Bold ran");
    assert!(!is_open(&w));
    open_with(&mut w, "zoom");
    w.state_mut().execute("window.search", &json!({"close": true})).unwrap();
    w.rest();
    assert!(!is_open(&w) && !in_box(&w));
    let refused = w.state_mut().execute("window.search", &json!({"query": "bold", "run": 99})).unwrap_err().to_string();
    assert!(refused.contains("row"), "{refused}");
}

// ---- the pictures a person looks at -----------------------------------------------------------------------------------------------------------------------------

/// Pictures of the closed bar, the list for "group" (a menu row, and the list at its side), the same row greyed with nothing selected, the help row, and a narrow window's magnifier and
/// its open box, in each theme, written to the folder `HELPSEARCH_DUMP` names. Not a test of anything.
#[test]
#[ignore = "writes pictures of the search box to HELPSEARCH_DUMP, for a person to look at"]
fn a_look_at_the_search() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("HELPSEARCH_DUMP").expect("HELPSEARCH_DUMP names the folder to write to"));
    for theme in ["light", "dark"] {
        let textures = Textures::default();
        let window = |size: [f32; 2]| {
            let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None)
                .with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
            let mut w = crate::support::fast_window_with(app, size, textures.clone());
            w.ctx.set_os(OperatingSystem::Nix);
            w.rest();
            run_command(&mut w, "view.zoom", json!({"percent": 100}));
            run_command(&mut w, "window.theme", json!({"theme": theme}));
            w
        };
        let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{theme}-{name}.png")), paint(w, &textures));
        let mut w = window(WIDE);
        let three = three_shapes(&mut w);
        w.state_mut().select(&three[..2]);
        w.rest();
        shot(&w, "closed");
        open_with(&mut w, "");
        shot(&w, "empty");
        type_text(&mut w, "group");
        press(&mut w, Key::ArrowDown);
        shot(&w, "group");
        press(&mut w, Key::ArrowRight);
        shot(&w, "group-side");
        press(&mut w, Key::Escape);
        press(&mut w, Key::Escape);
        press(&mut w, Key::Escape);
        click_at(&mut w, 9.0, 2.0);
        open_with(&mut w, "group");
        press(&mut w, Key::ArrowDown);
        shot(&w, "group-greyed");
        press(&mut w, Key::Escape);
        press(&mut w, Key::Escape);
        open_with(&mut w, "zzqx");
        shot(&w, "help-row");
        let mut narrow = window([NARROW, 800.0]);
        shot(&narrow, "narrow-closed");
        open_with(&mut narrow, "bold");
        shot(&narrow, "narrow-open");
    }
}
