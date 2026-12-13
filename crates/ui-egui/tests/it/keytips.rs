//! Ribbon KeyTips: the letter boxes that Alt or F10 puts over the ribbon, the first
//! level and the Home tab. A person's keys are given to egui as the desktop gives them (a bare Alt is a key of its own, with the modifiers egui is told of beside it), and
//! what is checked is the boxes the window drew (`keytip.<key>` among its elements, quiet where its control cannot be used) and what the keys did to the drawing.

use std::sync::{Arc, Mutex};

use diacraft_engine::formatting::look_of;
use diacraft_ui_egui::SavePicker;
use egui::os::OperatingSystem;
use egui::{Event, Key, Modifiers, Rect};
use serde_json::json;

use crate::editing::{edit_window_with, frame_of, key, shape_ids, three_shapes};
use crate::saving::ctrl;
use crate::support::{Rest, TempDir, Window, call, click, controlled_with, elements_named, run_command};

/// Wide enough that no group of the Home tab folds.
pub(crate) const WIDE: [f32; 2] = [1920.0, 900.0];
const NARROW: [f32; 2] = [900.0, 700.0];

const ALT: Modifiers = Modifiers { alt: true, ctrl: false, shift: false, mac_cmd: false, command: false };
const SHIFT: Modifiers = Modifiers::SHIFT;
/// Ctrl (also the command key off the Mac) and Alt: a way some systems report AltGr.
const CTRL_ALT: Modifiers = Modifiers { alt: true, ctrl: true, shift: false, mac_cmd: false, command: true };

/// The first level in a blank drawing with Developer off, in a window wide enough for Share.
pub(crate) const FIRST: &[&str] = &["F", "H", "N", "JI", "G", "A", "P", "R", "W", "E", "1", "2", "3", "Q", "ZP", "ZR", "ZS"];

/// The File view's boxes: its rail's entries and the account in the title bar, G.
pub(crate) const FILE_VIEW: &[&str] = &["H", "N", "O", "I", "S", "A", "P", "E", "D", "B", "T", "G"];

/// The Home tab's keys, each with the control it stands on.
pub(crate) const HOME: &[(&str, &str)] = &[
    ("V", "PasteMenu"),
    ("X", "Cut"),
    ("C", "Copy"),
    ("FP", "FormatPainter"),
    ("FF", "Font"),
    ("FS", "FontSize"),
    ("FG", "FontSizeIncrease"),
    ("FK", "FontSizeDecrease"),
    ("1", "Bold"),
    ("2", "Italic"),
    ("3", "Underline"),
    ("4", "Strikethrough"),
    ("5", "ChangeCaseDialogClassic"),
    ("FC", "FontColorGallery"),
    ("FN", "FontDialog"),
    ("AT", "TextAlignTop"),
    ("AM", "TextAlignMiddle"),
    ("AB", "TextAlignBottom"),
    ("U", "Bullets"),
    ("R", "TextRotate90Degrees"),
    ("AD", "TextDirectionLeftToRight"),
    ("AK", "TextDirectionRightToLeft"),
    ("AL", "AlignLeft"),
    ("AC", "AlignCenter"),
    ("AR", "AlignRight"),
    ("AJ", "AlignJustify"),
    ("AV", "TextDirectionVertical"),
    ("AO", "IndentDecreaseWord"),
    ("AI", "IndentIncreaseWord"),
    ("G", "ParagraphDialog"),
    ("P", "PointerTool"),
    ("H", "ConnectorTool"),
    ("T", "TextTool"),
    ("D", "DrawingToolsMenu"),
    ("K", "ConnectionPointTool"),
    ("B", "TextBlockTool"),
    ("SS", "ShapeStylesGallery"),
    ("I", "FillColorGallery"),
    ("L", "LineColorGallery"),
    ("SE", "ShapeEffectsMenu"),
    ("SP", "ObjectFormatDialog"),
    ("AS", "AlignGallery"),
    ("O", "PositionMenu"),
    ("AF", "ObjectBringToFrontMenu"),
    ("AE", "ObjectSendToBackMenu"),
    ("AG", "ObjectsGroupMenu"),
    ("N", "ReplaceShape"),
    ("FD", "FindMenu"),
    ("M", "LayersMenu"),
    ("E", "SelectMenu"),
];

pub(crate) fn linux_window_with(size: [f32; 2], build: impl FnOnce(diacraft_ui_egui::DiacraftApp) -> diacraft_ui_egui::DiacraftApp) -> Window {
    let mut w = edit_window_with(size, build);
    w.ctx.set_os(OperatingSystem::Nix);
    w.rest();
    w
}

pub(crate) fn linux_window(size: [f32; 2]) -> Window {
    linux_window_with(size, |app| app)
}

/// A window with the three shapes of the editing tests, the ellipse (the last) selected.
pub(crate) fn with_shapes() -> (Window, Vec<u32>) {
    let mut w = linux_window(WIDE);
    let ids = three_shapes(&mut w);
    w.rest();
    (w, ids)
}

fn event(key: Key, pressed: bool, modifiers: Modifiers) -> Event {
    Event::Key { key, physical_key: None, pressed, repeat: false, modifiers }
}

/// A tap of Alt as Linux reports it: the key first, then the modifiers, both ways.
pub(crate) fn alt_tap(w: &mut Window) {
    w.input_mut().events.push(event(Key::AltLeft, true, Modifiers::NONE));
    w.input_mut().events.push(Event::ModifiersChanged(ALT));
    w.step();
    w.input_mut().events.push(event(Key::AltLeft, false, ALT));
    w.input_mut().events.push(Event::ModifiersChanged(Modifiers::NONE));
    w.step();
    w.rest();
}

/// A tap of Alt as Windows reports it: the modifiers first, then the key, both ways.
fn alt_tap_windows(w: &mut Window) {
    w.input_mut().events.push(Event::ModifiersChanged(ALT));
    w.input_mut().events.push(event(Key::AltLeft, true, ALT));
    w.step();
    w.input_mut().events.push(Event::ModifiersChanged(Modifiers::NONE));
    w.input_mut().events.push(event(Key::AltLeft, false, Modifiers::NONE));
    w.step();
    w.rest();
}

/// A key typed with nothing held, as a person's keyboard gives it: the press, the character in the same frame, then the release.
pub(crate) fn typed(w: &mut Window, k: Key, text: &str) {
    w.input_mut().events.push(event(k, true, Modifiers::NONE));
    if !text.is_empty() {
        w.input_mut().events.push(Event::Text(text.to_owned()));
    }
    w.step();
    w.input_mut().events.push(event(k, false, Modifiers::NONE));
    w.step();
    w.rest();
}

/// The boxes drawn: each key, and whether it is not greyed; in the order they were drawn.
pub(crate) fn boxes(w: &Window) -> Vec<(String, bool)> {
    elements_named(w, "keytip.").into_iter().map(|(name, _, on)| (name.trim_start_matches("keytip.").to_owned(), on)).collect()
}

pub(crate) fn keys_shown(w: &Window) -> Vec<String> {
    let mut keys: Vec<String> = boxes(w).into_iter().map(|(k, _)| k).collect();
    keys.sort();
    keys
}

pub(crate) fn sorted(keys: &[&str]) -> Vec<String> {
    let mut keys: Vec<String> = keys.iter().map(|k| (*k).to_owned()).collect();
    keys.sort();
    keys
}

pub(crate) fn greyed(w: &Window, key: &str) -> bool {
    let found: Vec<bool> = boxes(w).into_iter().filter(|(k, _)| k == key).map(|(_, on)| on).collect();
    assert_eq!(found.len(), 1, "one box for {key}: {:?}", boxes(w));
    !found[0]
}

pub(crate) fn assert_first_level(w: &Window, what: &str) {
    assert_eq!(keys_shown(w), sorted(FIRST), "{what}: the first level");
}

pub(crate) fn assert_none(w: &Window, what: &str) {
    assert!(boxes(w).is_empty(), "{what}: {:?}", boxes(w));
}

fn page_id(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().id
}

pub(crate) fn bold(w: &Window, id: u32) -> bool {
    look_of(w.state().session().document().unwrap(), page_id(w), &[id]).unwrap().remove(0).bold
}

fn size_of(w: &Window, id: u32) -> f64 {
    look_of(w.state().session().document().unwrap(), page_id(w), &[id]).unwrap().remove(0).size
}

pub(crate) fn selection(w: &Window) -> Vec<u32> {
    w.state().window_state()["selection"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u32).collect()
}

pub(crate) fn element_rect(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

// ---- showing and hiding: -----------------------------------------------------------------------------------------------

/// A tap of Alt shows the first level, in the order Linux reports it, in the order Windows does, and all in one frame.
#[test]
fn a_tap_of_alt_shows_the_first_level_however_it_arrives() {
    let mut w = linux_window(WIDE);
    assert_none(&w, "before any key");
    alt_tap(&mut w);
    assert_first_level(&w, "Linux");
    alt_tap(&mut w);
    assert_none(&w, "Alt again hides");
    alt_tap_windows(&mut w);
    assert_first_level(&w, "Windows");
    alt_tap_windows(&mut w);
    assert_none(&w, "Alt again hides, as Windows reports it");
    for e in [event(Key::AltLeft, true, Modifiers::NONE), Event::ModifiersChanged(ALT), event(Key::AltLeft, false, ALT)] {
        w.input_mut().events.push(e);
    }
    w.input_mut().events.push(Event::ModifiersChanged(Modifiers::NONE));
    w.rest();
    assert_first_level(&w, "a tap inside one frame");
    assert_eq!(w.state().ui_panics(), 0);
}

/// F10 alone shows the same set, and F10 again hides it; Shift+F10 and Ctrl+F10 show no box.
#[test]
fn f10_alone_shows_the_same_set_and_hides_it_and_a_chord_with_f10_shows_none() {
    let mut w = linux_window(WIDE);
    key(&mut w, Key::F10, SHIFT);
    assert_none(&w, "Shift+F10 is the shortcut menu's");
    // The shortcut menu is open now, and F10 shows no box over a menu: Escape closes it first.
    key(&mut w, Key::Escape, Modifiers::NONE);
    key(&mut w, Key::F10, ctrl());
    assert_none(&w, "Ctrl+F10 maximizes");
    key(&mut w, Key::F10, Modifiers::NONE);
    assert_first_level(&w, "F10");
    key(&mut w, Key::F10, Modifiers::NONE);
    assert_none(&w, "F10 again hides");
}

/// AltGr shows no box, with no modifier (as Linux and the Windows desktop report it) or with Ctrl and Alt; Alt+Tab, Alt+F7 and a click with Alt held show none either.
#[test]
fn altgr_alt_tab_and_a_click_with_alt_show_no_box() {
    let mut w = linux_window(WIDE);
    // Linux and the Windows desktop: the AltGr key is the right Alt key by position, and no Alt modifier goes with it.
    w.input_mut().events.push(event(Key::AltRight, true, Modifiers::NONE));
    w.step();
    w.input_mut().events.push(event(Key::AltRight, false, Modifiers::NONE));
    w.rest();
    assert_none(&w, "AltGr with no modifier");
    // Ctrl first, then the right Alt key, and the modifiers are Ctrl and Alt.
    for e in [
        Event::ModifiersChanged(ctrl()),
        event(Key::ControlLeft, true, ctrl()),
        Event::ModifiersChanged(CTRL_ALT),
        event(Key::AltRight, true, CTRL_ALT),
    ] {
        w.input_mut().events.push(e);
    }
    w.step();
    for e in [event(Key::AltRight, false, CTRL_ALT), event(Key::ControlLeft, false, CTRL_ALT), Event::ModifiersChanged(Modifiers::NONE)] {
        w.input_mut().events.push(e);
    }
    w.rest();
    assert_none(&w, "AltGr as Ctrl and Alt");
    // Alt+Tab to another window and back: the desktop may take Tab, and the window loses the focus before the release.
    w.input_mut().events.push(event(Key::AltLeft, true, Modifiers::NONE));
    w.input_mut().events.push(Event::ModifiersChanged(ALT));
    w.step();
    w.input_mut().events.push(Event::WindowFocused(false));
    w.step();
    w.input_mut().events.push(Event::WindowFocused(true));
    w.input_mut().events.push(event(Key::AltLeft, false, Modifiers::NONE));
    w.rest();
    assert_none(&w, "Alt+Tab");
    // Alt held while F7 is pressed runs that key's command or nothing, and shows no box.
    alt_chord(&mut w, Key::F7);
    assert_none(&w, "Alt+F7");
    // A click with Alt held.
    w.input_mut().events.push(event(Key::AltLeft, true, Modifiers::NONE));
    w.input_mut().events.push(Event::ModifiersChanged(ALT));
    w.step();
    let at = element_rect(&w, "tab.Home").center();
    click(&mut w, at);
    w.input_mut().events.push(event(Key::AltLeft, false, ALT));
    w.input_mut().events.push(Event::ModifiersChanged(Modifiers::NONE));
    w.rest();
    assert_none(&w, "a click with Alt held");
}

/// Alt held while a key goes down and up, then Alt let go.
fn alt_chord(w: &mut Window, k: Key) {
    w.input_mut().events.push(event(Key::AltLeft, true, Modifiers::NONE));
    w.input_mut().events.push(Event::ModifiersChanged(ALT));
    w.step();
    w.input_mut().events.push(event(k, true, ALT));
    w.step();
    w.input_mut().events.push(event(k, false, ALT));
    w.input_mut().events.push(event(Key::AltLeft, false, ALT));
    w.input_mut().events.push(Event::ModifiersChanged(Modifiers::NONE));
    w.rest();
}

/// A click, the window losing the focus, a dialog opening and Presentation Mode close the boxes.
#[test]
fn a_click_focus_loss_a_dialog_and_presentation_close_the_boxes() {
    let (mut w, ids) = with_shapes();
    alt_tap(&mut w);
    w.input_mut().events.push(Event::WindowFocused(false));
    w.rest();
    assert_none(&w, "focus loss");
    w.input_mut().events.push(Event::WindowFocused(true));
    w.rest();
    alt_tap(&mut w);
    run_command(&mut w, "window.textDialog", json!({"tab": "Font"}));
    assert_none(&w, "a dialog opened");
    run_command(&mut w, "window.textDialog", json!({"close": true}));
    alt_tap(&mut w);
    assert_first_level(&w, "after the dialog is gone");
    run_command(&mut w, "window.presentation", json!({"on": true}));
    assert_none(&w, "Presentation Mode");
    run_command(&mut w, "window.presentation", json!({"on": false}));
    assert_none(&w, "and not back with the window");
    // A click closes the boxes and still acts.
    alt_tap(&mut w);
    typed(&mut w, Key::H, "h");
    assert!(!boxes(&w).is_empty());
    let at = w.state().screen_point_at((3.0, 6.0)).unwrap();
    click(&mut w, at);
    w.rest();
    assert_none(&w, "a click");
    assert_eq!(selection(&w), vec![ids[0]], "and the click selected the rectangle");
}

/// A dialog open takes Alt and F10: they show nothing over it.
#[test]
fn alt_and_f10_show_nothing_over_a_dialog() {
    let mut w = linux_window(WIDE);
    run_command(&mut w, "window.zoomDialog", json!({}));
    alt_tap(&mut w);
    assert_none(&w, "over the Zoom dialog");
    key(&mut w, Key::F10, Modifiers::NONE);
    assert_none(&w, "over the Zoom dialog, F10");
    let refused = w.state_mut().execute("window.keyTips", &json!({"show": true}));
    assert!(refused.is_err(), "the command is refused: {refused:?}");
}

/// Over a File view opened by a click, a tap of Alt (as Linux and as Windows report it), and separately F10, show the rail's boxes and the
/// account's greyed G, as Alt, F does; the same key hides them again, and so does the window command. G does nothing. Alt held with a letter takes nothing there.
#[test]
fn alt_and_f10_over_a_clicked_file_view_show_the_rails_boxes() {
    let mut w = linux_window(WIDE);
    let at = element_rect(&w, "tab.File").center();
    click(&mut w, at);
    w.rest();
    assert_eq!(w.state().window_state()["backstage"], "Home", "the File view, opened by a click");
    assert_none(&w, "no key yet");
    alt_tap(&mut w);
    assert_eq!(keys_shown(&w), sorted(FILE_VIEW), "Alt");
    assert!(greyed(&w, "G"), "the account does nothing yet");
    assert_eq!(w.state().window_state()["keyTips"], json!({"level": "File", "typed": ""}));
    let account = element_rect(&w, "titlebar.account");
    let g = element_rect(&w, "keytip.G");
    assert!((g.center().x - account.center().x).abs() < 20.0 && (g.center().y - account.bottom()).abs() < 20.0, "on the account: {g:?} {account:?}");
    typed(&mut w, Key::G, "g");
    assert_eq!(keys_shown(&w), sorted(FILE_VIEW), "G does nothing");
    alt_tap(&mut w);
    assert_none(&w, "Alt hides them");
    alt_tap_windows(&mut w);
    assert_eq!(keys_shown(&w), sorted(FILE_VIEW), "Alt as Windows reports it");
    alt_tap_windows(&mut w);
    assert_none(&w, "and hides");
    key(&mut w, Key::F10, Modifiers::NONE);
    assert_eq!(keys_shown(&w), sorted(FILE_VIEW), "F10");
    key(&mut w, Key::F10, Modifiers::NONE);
    assert_none(&w, "F10 hides them");
    run_command(&mut w, "window.keyTips", json!({"show": true}));
    assert_eq!(keys_shown(&w), sorted(FILE_VIEW), "window.keyTips");
    run_command(&mut w, "window.keyTips", json!({"show": false}));
    assert_none(&w, "window.keyTips false");
    alt_chord(&mut w, Key::F);
    assert_none(&w, "Alt held with F");
    assert_eq!(w.state().window_state()["backstage"], "Home", "the File view stays");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A Mac desktop with the setting as it starts, off: no boxes (what the Options row turns on is `keytips_platforms.rs`).
#[test]
fn a_mac_shows_no_boxes_while_they_are_off() {
    let mut w = linux_window(WIDE);
    w.ctx.set_os(OperatingSystem::Mac);
    w.rest();
    alt_tap(&mut w);
    assert_none(&w, "Option on a Mac");
    key(&mut w, Key::F10, Modifiers::NONE);
    assert_none(&w, "F10 on a Mac");
    let refused = w.state_mut().execute("window.keyTips", &json!({"show": true}));
    assert!(refused.is_err(), "the command is refused: {refused:?}");
}

// ---- the first level: ---------------------------------------------------------------------------------------

/// A box sits on its control: its middle is not far from the control's own.
fn on_its_control(w: &Window, key: &str, element: &str) {
    let tip = element_rect(w, &format!("keytip.{key}"));
    let control = element_rect(w, element);
    assert!(
        (tip.center().x - control.center().x).abs() < 40.0 && (tip.center().y - control.center().y).abs() < 40.0,
        "{key} on {element}: {tip:?} {control:?}"
    );
}

/// ZP on the account, ZR on the arrow that folds the ribbon away and ZS on Share are greyed and do nothing. While the ribbon is folded away
/// the arrow is not drawn, so ZR has no box; where the tab row is too narrow for Share, ZS has none.
#[test]
fn the_right_end_keys_zp_zr_zs_are_greyed_and_do_nothing() {
    let mut w = linux_window(WIDE);
    alt_tap(&mut w);
    for (key, element) in [("ZP", "titlebar.account"), ("ZR", "ribbon.collapse"), ("ZS", "tab_end.Share")] {
        assert!(greyed(&w, key), "{key} is greyed");
        on_its_control(&w, key, element);
    }
    let revision = w.state().session().revision();
    for second in [(Key::P, "p"), (Key::R, "r"), (Key::S, "s")] {
        typed(&mut w, Key::Z, "z");
        assert_eq!(keys_shown(&w), sorted(&["ZP", "ZR", "ZS"]), "Z narrows to the right end");
        typed(&mut w, second.0, second.1);
        assert_eq!(keys_shown(&w), sorted(&["ZP", "ZR", "ZS"]), "Z{} does nothing", second.1);
        typed(&mut w, Key::Escape, "");
        assert_first_level(&w, "Escape takes the Z back");
    }
    assert_eq!(w.state().window_state()["ribbonCollapsed"], false, "ZR folded nothing");
    assert_eq!(w.state().session().revision(), revision);
    assert_eq!(w.state().window_state()["editingText"], false);
    alt_tap(&mut w);
    run_command(&mut w, "window.ribbon", json!({"collapsed": true}));
    alt_tap(&mut w);
    assert!(!keys_shown(&w).contains(&"ZR".to_owned()), "no arrow while the ribbon is folded away: {:?}", keys_shown(&w));
    assert!(greyed(&w, "ZP") && greyed(&w, "ZS"));
    let mut narrow = linux_window([700.0, 700.0]);
    alt_tap(&mut narrow);
    assert!(narrow.state().element("tab_end.Share").is_none(), "the row hides Share");
    assert!(!keys_shown(&narrow).contains(&"ZS".to_owned()), "{:?}", keys_shown(&narrow));
    assert!(keys_shown(&narrow).contains(&"ZR".to_owned()), "{:?}", keys_shown(&narrow));
}

/// 2's box is greyed (the undo list is not built) and does nothing; Q's is not, and goes to Search; Developer on adds L.
#[test]
fn the_toolbars_2_is_greyed_q_goes_to_search_and_developer_adds_l() {
    let (mut w, ids) = with_shapes();
    alt_tap(&mut w);
    assert!(greyed(&w, "2"), "Undo has no list yet");
    assert!(!greyed(&w, "Q"), "Search is built");
    assert!(!greyed(&w, "H") && !greyed(&w, "F"));
    assert_eq!(!greyed(&w, "1"), w.state().element("qat.Save").unwrap().enabled);
    let revision = w.state().session().revision();
    typed(&mut w, Key::Num2, "2");
    assert_eq!(w.state().session().revision(), revision, "2 undid nothing");
    assert_eq!(shape_ids(&w), ids);
    assert_first_level(&w, "after 2");
    // Q opens Search with its box active, types nothing into it and takes the boxes away.
    typed(&mut w, Key::Q, "q");
    assert_none(&w, "after Q");
    assert_eq!(w.state().window_state()["search"]["open"], true);
    assert_eq!(w.state().window_state()["search"]["query"], "", "no `q` typed");
    assert_eq!(w.state().window_state()["editingText"], false);
    assert_eq!(w.state().session().revision(), revision);
    typed(&mut w, Key::Escape, "");
    typed(&mut w, Key::Escape, "");
    run_command(&mut w, "window.developer", json!({"on": true}));
    alt_tap(&mut w);
    let mut with_l: Vec<&str> = FIRST.to_vec();
    with_l.push("L");
    assert_eq!(keys_shown(&w), sorted(&with_l), "Developer on adds L");
}

/// A wrong key does nothing and the boxes stay; the right key still works after it.
#[test]
fn a_wrong_key_does_nothing_and_the_boxes_stay() {
    let (mut w, ids) = with_shapes();
    let revision = w.state().session().revision();
    alt_tap(&mut w);
    typed(&mut w, Key::K, "k");
    assert_first_level(&w, "K at the first level");
    assert_eq!(w.state().session().revision(), revision, "K typed nothing into the drawing");
    assert_eq!(w.state().window_state()["editingText"], false);
    assert_eq!(selection(&w), vec![ids[2]]);
    typed(&mut w, Key::H, "h");
    assert_eq!(w.state().window_state()["tab"], "Home");
    assert_eq!(boxes(&w).len(), HOME.len(), "{:?}", boxes(&w));
}

/// 3 redoes, and 1 does what the Save button does on a drawing that has no file: asks for one.
#[test]
fn toolbar_keys_1_and_3_save_and_redo() {
    let dir = TempDir::new("keytips-save");
    let target = dir.file("keys.vsdx");
    let asked = Arc::new(Mutex::new(Vec::new()));
    let remember = Arc::clone(&asked);
    let picked = target.clone();
    let picker: SavePicker = Arc::new(move |request| {
        remember.lock().unwrap().push(request.name);
        Some(picked.clone())
    });
    let mut w = linux_window_with(WIDE, |app| app.with_save_picker(picker));
    three_shapes(&mut w);
    key(&mut w, Key::Z, ctrl());
    assert_eq!(shape_ids(&w).len(), 2);
    alt_tap(&mut w);
    assert!(!greyed(&w, "3"));
    typed(&mut w, Key::Num3, "3");
    assert_eq!(shape_ids(&w).len(), 3, "3 redid the drop");
    assert_none(&w, "after 3");
    alt_tap(&mut w);
    assert!(greyed(&w, "3"), "nothing is left to redo");
    typed(&mut w, Key::Num1, "1");
    w.rest();
    assert_eq!(asked.lock().unwrap().len(), 1, "1 asked for a file, as the Save button does");
    assert!(target.exists());
    assert_none(&w, "after 1");
}

// ---- the Home tab: -----------------------------------------------------------------------------------------------

/// Home: Alt, H opens Home and shows every control's key; the first level's boxes are gone.
#[test]
fn alt_h_opens_home_with_every_key_of_its_table() {
    let mut w = linux_window(WIDE);
    run_command(&mut w, "window.tab", json!({"tab": "View"}));
    alt_tap(&mut w);
    typed(&mut w, Key::H, "h");
    assert_eq!(w.state().window_state()["tab"], "Home");
    let expected: Vec<&str> = HOME.iter().map(|(k, _)| *k).collect();
    assert_eq!(keys_shown(&w), sorted(&expected));
    for key in ["JI", "W", "Q", "F"] {
        assert!(!keys_shown(&w).contains(&key.to_owned()), "{key} belongs to the first level");
    }
}

/// With nothing selected Cut's box is greyed; X runs nothing and the boxes stay.
#[test]
fn a_disabled_control_keeps_a_greyed_box_that_does_nothing() {
    let mut w = linux_window(WIDE);
    alt_tap(&mut w);
    typed(&mut w, Key::H, "h");
    assert!(greyed(&w, "X"), "nothing is selected: Cut");
    assert!(greyed(&w, "AS"), "nothing is selected: Align");
    assert!(!greyed(&w, "P"), "the Pointer Tool can be picked");
    let before = boxes(&w);
    let revision = w.state().session().revision();
    typed(&mut w, Key::X, "x");
    assert_eq!(w.state().session().revision(), revision);
    assert_eq!(boxes(&w), before, "the boxes stay");
}

/// Esc goes up one level and then hides; the keys are the drawing's again after it.
#[test]
fn escape_goes_up_a_level_and_then_hides_and_the_arrows_nudge_again() {
    let (mut w, ids) = with_shapes();
    alt_tap(&mut w);
    typed(&mut w, Key::H, "h");
    typed(&mut w, Key::Escape, "");
    assert_first_level(&w, "after one Esc");
    assert_eq!(w.state().window_state()["tab"], "Home", "Home stays open");
    assert_eq!(selection(&w), vec![ids[2]], "Esc did not clear the selection");
    typed(&mut w, Key::Escape, "");
    assert_none(&w, "after the second Esc");
    assert_eq!(selection(&w), vec![ids[2]]);
    let before = frame_of(&w, ids[2]);
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    assert!(frame_of(&w, ids[2]).0 > before.0, "the arrow nudged the shape");
}

/// Alt, H, 1 bolds the selected shape's text and the boxes go.
#[test]
fn alt_h_1_makes_the_selected_shapes_text_bold_and_the_boxes_go() {
    let (mut w, ids) = with_shapes();
    assert!(!bold(&w, ids[2]));
    alt_tap(&mut w);
    typed(&mut w, Key::H, "h");
    typed(&mut w, Key::Num1, "1");
    assert!(bold(&w, ids[2]), "bold");
    assert_none(&w, "after the command");
    assert_eq!(w.state().window_state()["editingText"], false, "the 1 opened no text box");
}

/// Enter, Tab and the arrow keys close the boxes and do nothing else.
#[test]
fn enter_tab_and_the_arrows_close_the_boxes_and_do_nothing_else() {
    let (mut w, ids) = with_shapes();
    let frame = frame_of(&w, ids[2]);
    for k in [Key::Enter, Key::Tab, Key::ArrowLeft, Key::ArrowRight, Key::ArrowUp, Key::ArrowDown] {
        alt_tap(&mut w);
        assert_first_level(&w, "shown");
        typed(&mut w, k, "");
        assert_none(&w, &format!("{k:?}"));
        assert_eq!(frame_of(&w, ids[2]), frame, "{k:?} moved nothing");
        assert_eq!(w.state().window_state()["editingText"], false, "{k:?}");
    }
}

/// After F only the keys that start with F are left; Esc gives the level back; S puts the keyboard in the Font Size box.
#[test]
fn two_character_keys_narrow_and_fs_puts_the_keyboard_in_the_font_size_box() {
    let (mut w, ids) = with_shapes();
    alt_tap(&mut w);
    typed(&mut w, Key::H, "h");
    typed(&mut w, Key::F, "f");
    assert_eq!(keys_shown(&w), sorted(&["FF", "FS", "FG", "FK", "FP", "FN", "FC", "FD"]));
    typed(&mut w, Key::Backspace, "");
    assert_eq!(boxes(&w).len(), 8, "Backspace does nothing");
    typed(&mut w, Key::Escape, "");
    assert_eq!(boxes(&w).len(), HOME.len(), "Esc after the first character shows the whole level");
    typed(&mut w, Key::F, "f");
    typed(&mut w, Key::S, "s");
    assert_none(&w, "after FS");
    assert!(w.state().element("size.input").is_some(), "the Size box is open");
    crate::editing::type_text(&mut w, "24");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!((size_of(&w, ids[2]) - 24.0).abs() < 0.01, "{}", size_of(&w, ids[2]));
}

/// A split button's key opens its menu and runs nothing; a menu's key opens its menu; a launcher's opens its dialog; a box's key puts the keyboard in the box.
#[test]
fn split_menu_launcher_and_box_keys_open_what_a_click_opens() {
    let (mut w, ids) = with_shapes();
    key(&mut w, Key::C, ctrl());
    let count = shape_ids(&w).len();
    alt_tap(&mut w);
    typed(&mut w, Key::H, "h");
    typed(&mut w, Key::V, "v");
    assert_eq!(shape_ids(&w).len(), count, "V pasted nothing");
    assert!(w.state().element("menu.Paste").is_some(), "Paste's menu is open");
    assert_eq!(keys_shown(&w), sorted(&["P", "S", "H", "L"]), "with a box on each of Paste's items");
    typed(&mut w, Key::Escape, "");
    assert!(w.state().element("menu.Paste").is_none(), "Esc closes the menu");
    typed(&mut w, Key::M, "m");
    assert!(w.state().element("menu.LayerPropertiesDialog").is_some(), "Layers' menu is open");
    typed(&mut w, Key::Escape, "");
    typed(&mut w, Key::F, "f");
    typed(&mut w, Key::N, "n");
    assert!(!w.state().window_state()["textDialog"].is_null(), "FN opens the Font dialog");
    run_command(&mut w, "window.textDialog", json!({"close": true}));
    alt_tap(&mut w);
    typed(&mut w, Key::H, "h");
    typed(&mut w, Key::F, "f");
    typed(&mut w, Key::F, "f");
    assert!(w.state().element("font.filter").is_some(), "FF puts the keyboard in the Font box");
    typed(&mut w, Key::Escape, "");
    assert_eq!(shape_ids(&w).len(), count);
    assert!(!bold(&w, ids[2]));
    assert_eq!(w.state().ui_panics(), 0);
}

// ---- Alt held with a key -----------------------------------------------------------------------------------------------------

#[test]
fn alt_held_with_h_opens_home_with_boxes_with_f_the_file_view_and_with_q_search() {
    let mut w = linux_window(WIDE);
    run_command(&mut w, "window.tab", json!({"tab": "View"}));
    // Alt held while H is pressed: the character the system may type with it goes too.
    w.input_mut().events.push(event(Key::AltLeft, true, Modifiers::NONE));
    w.input_mut().events.push(Event::ModifiersChanged(ALT));
    w.step();
    w.input_mut().events.push(event(Key::H, true, ALT));
    w.input_mut().events.push(Event::Text("h".to_owned()));
    w.step();
    w.input_mut().events.push(event(Key::H, false, ALT));
    w.input_mut().events.push(event(Key::AltLeft, false, ALT));
    w.input_mut().events.push(Event::ModifiersChanged(Modifiers::NONE));
    w.rest();
    assert_eq!(w.state().window_state()["tab"], "Home");
    assert_eq!(boxes(&w).len(), HOME.len(), "Home's boxes show, as after Alt, H");
    alt_tap(&mut w);
    assert_none(&w, "Alt hides them");
    alt_chord(&mut w, Key::Q);
    assert_none(&w, "Alt+Q goes to Search and shows no boxes");
    assert_eq!(w.state().window_state()["search"]["open"], true);
    assert_eq!(w.state().window_state()["editingText"], false);
    assert!(w.state().window_state()["backstage"].is_null());
    typed(&mut w, Key::Escape, "");
    typed(&mut w, Key::Escape, "");
    alt_chord(&mut w, Key::F);
    assert_eq!(w.state().window_state()["backstage"], "Home", "Alt+F opens the File view");
    assert!(keys_shown(&w).contains(&"A".to_owned()), "with its rail's boxes: {:?}", boxes(&w));
}

/// F at the first level opens the File view; a tab's key opens that tab with its boxes, and J narrows to the keys that start with it.
#[test]
fn f_opens_the_file_view_and_a_tabs_key_opens_that_tab() {
    let mut w = linux_window(WIDE);
    alt_tap(&mut w);
    typed(&mut w, Key::N, "n");
    assert_eq!(w.state().window_state()["tab"], "Insert");
    assert!(keys_shown(&w).contains(&"N1".to_owned()), "{:?}", boxes(&w));
    alt_tap(&mut w);
    alt_tap(&mut w);
    typed(&mut w, Key::J, "j");
    assert_eq!(keys_shown(&w), vec!["JI".to_owned()]);
    typed(&mut w, Key::I, "i");
    assert_eq!(w.state().window_state()["tab"], "Draw");
    assert!(keys_shown(&w).contains(&"T1".to_owned()), "{:?}", boxes(&w));
    alt_tap(&mut w);
    alt_tap(&mut w);
    typed(&mut w, Key::F, "f");
    assert_eq!(w.state().window_state()["backstage"], "Home");
    assert!(keys_shown(&w).contains(&"S".to_owned()), "the File view's rail: {:?}", boxes(&w));
}

// ---- text editing -----------------------------------------------------------------------------------------------------------------

/// While a shape's text is open, Alt shows the boxes, Alt, H, 1 bolds the selected characters, and Esc at the first level gives the keyboard back to the editor.
#[test]
fn keytips_work_while_a_shapes_text_is_edited() {
    let (mut w, ids) = with_shapes();
    run_command(&mut w, "shape.set_text", json!({"id": ids[2], "text": "words"}));
    key(&mut w, Key::F2, Modifiers::NONE);
    assert_eq!(w.state().window_state()["editingText"], true);
    key(&mut w, Key::A, ctrl());
    alt_tap(&mut w);
    assert_first_level(&w, "while editing");
    typed(&mut w, Key::H, "h");
    typed(&mut w, Key::Escape, "");
    typed(&mut w, Key::Escape, "");
    assert_none(&w, "hidden again");
    assert_eq!(w.state().window_state()["editingText"], true, "the editor is still open");
    crate::editing::type_text(&mut w, "X");
    alt_tap(&mut w);
    typed(&mut w, Key::H, "h");
    key(&mut w, Key::Escape, Modifiers::NONE);
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(w.state().window_state()["editingText"], true);
    key(&mut w, Key::A, ctrl());
    alt_tap(&mut w);
    typed(&mut w, Key::H, "h");
    typed(&mut w, Key::Num1, "1");
    assert_none(&w, "after Bold");
    assert!(bold(&w, ids[2]), "the selected text is bold");
}

// ---- the window command ---------------------------------------------------------------------------------------------------------------------

#[test]
fn the_window_command_shows_and_hides_the_first_level_and_window_state_says_so() {
    let mut w = linux_window(WIDE);
    assert!(w.state().window_state()["keyTips"].is_null());
    run_command(&mut w, "window.keyTips", json!({"show": true}));
    assert_first_level(&w, "window.keyTips");
    assert_eq!(w.state().window_state()["keyTips"]["level"], "first");
    typed(&mut w, Key::H, "h");
    assert_eq!(w.state().window_state()["keyTips"]["level"], "Home");
    typed(&mut w, Key::F, "f");
    assert_eq!(w.state().window_state()["keyTips"]["typed"], "F");
    run_command(&mut w, "window.keyTips", json!({"show": false}));
    assert_none(&w, "hidden");
    run_command(&mut w, "window.keyTips", json!({}));
    assert_first_level(&w, "turned on");
    run_command(&mut w, "window.keyTips", json!({}));
    assert_none(&w, "turned off");
    assert!(w.state_mut().execute("window.keyTips", &json!({"show": 3})).is_err());
}

// ---- the look -----------------------------------------------------------------------------------------------------------------------

fn tip_rects(w: &Window) -> Vec<(String, Rect)> {
    elements_named(w, "keytip.").into_iter().map(|(n, r, _)| (n, r)).collect()
}

pub(crate) fn assert_apart_and_inside(w: &Window, size: [f32; 2], what: &str) {
    let rects = tip_rects(w);
    assert!(!rects.is_empty(), "{what}");
    let window = Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(size[0], size[1]));
    for (i, (name, r)) in rects.iter().enumerate() {
        assert!(window.contains_rect(*r), "{what}: {name} {r:?} is off the window");
        for (other, o) in rects.iter().skip(i + 1) {
            let cross = r.intersect(*o);
            assert!(cross.width() <= 0.01 || cross.height() <= 0.01, "{what}: {name} covers {other} ({r:?}, {o:?})");
        }
    }
}

/// No box covers another and none leaves the window, at a wide window, a narrow one and in the dark theme.
#[test]
fn boxes_never_cover_each_other_and_stay_in_the_window() {
    for (size, theme) in [(WIDE, "light"), (NARROW, "light"), ([1280.0, 800.0], "dark"), ([640.0, 480.0], "light")] {
        let mut w = linux_window(size);
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        alt_tap(&mut w);
        assert_apart_and_inside(&w, size, &format!("first level {size:?} {theme}"));
        typed(&mut w, Key::H, "h");
        if !boxes(&w).is_empty() {
            assert_apart_and_inside(&w, size, &format!("Home {size:?} {theme}"));
        }
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// A folded group shows no box on its controls (they are not drawn): its fold button shows the group's Z key instead.
#[test]
fn a_folded_group_shows_no_box_for_its_controls() {
    // Narrow enough that groups fold into one button: at 900 points they only lose their captions.
    let mut w = linux_window([640.0, 700.0]);
    run_command(&mut w, "window.tab", json!({"tab": "Home"}));
    let folded: Vec<String> = elements_named(&w, "ribbon.Home.fold.").into_iter().map(|(n, ..)| n).collect();
    assert!(!folded.is_empty(), "a narrow window folds groups");
    alt_tap(&mut w);
    typed(&mut w, Key::H, "h");
    for (key, id) in HOME {
        let drawn = w.state().element(&format!("ribbon.Home.{id}")).is_some();
        assert_eq!(keys_shown(&w).contains(&(*key).to_owned()), drawn, "{key} on {id}: a box only where the control is drawn");
    }
    let z = keys_shown(&w).iter().filter(|k| k.starts_with('Z')).count();
    assert_eq!(z, folded.len(), "one group key on each fold button: {:?}", boxes(&w));
}

/// A large button's box sits at its bottom middle, a small one's over its lower half under the icon, a box's under its lower edge, a tab's under the caption.
#[test]
fn each_kind_of_control_places_its_box_where_the_rule_says() {
    let mut w = linux_window(WIDE);
    alt_tap(&mut w);
    let tab = element_rect(&w, "tab.Insert");
    let tip = element_rect(&w, "keytip.N");
    assert!((tip.center().x - tab.center().x).abs() < 1.0, "under the caption, centred: {tip:?} {tab:?}");
    assert!(tip.center().y > tab.center().y, "in the lower part of the tab: {tip:?} {tab:?}");
    typed(&mut w, Key::H, "h");
    let paste = element_rect(&w, "ribbon.Home.PasteMenu");
    let v = element_rect(&w, "keytip.V");
    assert!((v.center().x - paste.center().x).abs() < 1.0, "bottom middle: {v:?} {paste:?}");
    assert!(v.center().y > paste.center().y + paste.height() / 4.0, "bottom middle: {v:?} {paste:?}");
    let cut = element_rect(&w, "ribbon.Home.Cut");
    let x = element_rect(&w, "keytip.X");
    assert!(x.center().y > cut.center().y, "over the lower half: {x:?} {cut:?}");
    assert!(x.center().x < cut.left() + 30.0, "centred under the icon: {x:?} {cut:?}");
    let font = element_rect(&w, "ribbon.Home.Font");
    let ff = element_rect(&w, "keytip.FF");
    assert!(ff.center().y > font.bottom() - 4.0 && ff.top() > font.center().y, "under the lower edge: {ff:?} {font:?}");
}

/// The control channel's keys reach the KeyTips as a person's do: `ui.key` for a tap of Alt, a letter and Escape.
#[test]
fn the_control_channels_keys_work_the_keytips() {
    let (mut w, tx) = controlled_with(|app| app);
    w.ctx.set_os(OperatingSystem::Nix);
    w.rest();
    let press = |w: &mut Window, params: serde_json::Value| {
        call(w, &tx, "ui.key", params).unwrap();
        w.rest();
    };
    press(&mut w, json!({"key": "AltLeft", "alt": true}));
    assert_first_level(&w, "ui.key AltLeft");
    press(&mut w, json!({"key": "H"}));
    assert_eq!(w.state().window_state()["keyTips"], json!({"level": "Home", "typed": ""}));
    press(&mut w, json!({"key": "Escape"}));
    press(&mut w, json!({"key": "Escape"}));
    assert_none(&w, "two Escapes");
}

/// Pictures of the KeyTips in each theme, written to the folder `KEYTIPS_DUMP` names, for a person to look at: the first level, the Home tab with a shape selected,
/// the keys that start with F, every other tab, the File view, a folded group's card, a menu and the collapsed ribbon, wide and narrow. Not a test of anything.
#[test]
#[ignore = "writes pictures of the ribbon's KeyTips to KEYTIPS_DUMP, for a person to look at"]
fn a_look_at_keytips() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("KEYTIPS_DUMP").expect("KEYTIPS_DUMP names the folder to write to"));
    for (theme, width, height) in [("light", 1920.0, 900.0), ("dark", 1920.0, 900.0), ("light", 1100.0, 700.0), ("dark", 420.0, 600.0)] {
        let textures = Textures::default();
        let mut session = diacraft_engine::Session::new();
        session.execute("file.new", &json!({})).unwrap();
        let app = diacraft_ui_egui::DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
        let mut w: Window = egui_kittest::Harness::builder()
            .with_size([width, height])
            .with_pixels_per_point(1.0)
            .with_step_dt(1.0 / 60.0)
            .renderer(textures.clone())
            .build_eframe(|_| app.with_clock(diacraft_ui_egui::clock::Clock::manual()));
        w.ctx.set_os(OperatingSystem::Nix);
        w.rest();
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        let shot = |w: &Window, what: &str| save_png(&dir.join(format!("{theme}-{width}-{what}.png")), paint(w, &textures));
        alt_tap(&mut w);
        shot(&w, "first");
        typed(&mut w, Key::H, "h");
        shot(&w, "home-nothing-selected");
        key(&mut w, Key::Escape, Modifiers::NONE);
        key(&mut w, Key::Escape, Modifiers::NONE);
        let shape = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 6.0})).unwrap();
        run_command(&mut w, "edit.select", json!({"ids": [shape["id"]]}));
        w.rest();
        alt_tap(&mut w);
        typed(&mut w, Key::H, "h");
        shot(&w, "home-selected");
        typed(&mut w, Key::F, "f");
        shot(&w, "home-after-f");
        run_command(&mut w, "window.developer", json!({"on": true}));
        for (keys, name) in [
            ("N", "insert"),
            ("JI", "draw"),
            ("G", "design"),
            ("A", "data"),
            ("P", "process"),
            ("R", "review"),
            ("W", "view"),
            ("L", "developer"),
            ("E", "help"),
        ] {
            run_command(&mut w, "window.keyTips", json!({"show": true}));
            letters(&mut w, keys);
            shot(&w, name);
        }
        run_command(&mut w, "window.keyTips", json!({"show": true}));
        letters(&mut w, "F");
        shot(&w, "file");
        key(&mut w, Key::Escape, Modifiers::NONE);
        run_command(&mut w, "window.ribbon", json!({"collapsed": true}));
        alt_tap(&mut w);
        letters(&mut w, "H");
        shot(&w, "collapsed-home");
        letters(&mut w, "O");
        shot(&w, "collapsed-menu");
        key(&mut w, Key::Escape, Modifiers::NONE);
        alt_tap(&mut w);
        run_command(&mut w, "window.ribbon", json!({"collapsed": false}));
        let folded = elements_named(&w, "ribbon.Home.fold.");
        if !folded.is_empty() {
            run_command(&mut w, "window.tab", json!({"tab": "Home"}));
            alt_tap(&mut w);
            letters(&mut w, "H");
            shot(&w, "folded-home");
            letters(&mut w, "ZF");
            shot(&w, "folded-font-card");
        }
        // The contextual tabs, each with what it stands for. The Escapes leave the card, the tab's level and the first level.
        for _ in 0..3 {
            key(&mut w, Key::Escape, Modifiers::NONE);
        }
        let container = w.state_mut().execute("container.add", &json!({"x": 4.25, "y": 5.5, "width": 4.0, "height": 3.0})).unwrap();
        run_command(&mut w, "edit.select", json!({"ids": [container["id"]]}));
        w.rest();
        run_command(&mut w, "window.keyTips", json!({"show": true}));
        letters(&mut w, "JC");
        shot(&w, "container-format");
        run_command(&mut w, "window.keyTips", json!({"show": false}));
        run_command(&mut w, "window.shapesheet", json!({"of": "shape", "id": shape["id"], "page": 1}));
        run_command(&mut w, "window.keyTips", json!({"show": true}));
        letters(&mut w, "JS");
        shot(&w, "shapesheet-design");
    }
}

/// The letters of `keys` typed one after the other.
fn letters(w: &mut Window, keys: &str) {
    for c in keys.chars() {
        let Some(k) = Key::from_name(&c.to_string()) else { continue };
        typed(w, k, &c.to_lowercase().to_string());
    }
}
