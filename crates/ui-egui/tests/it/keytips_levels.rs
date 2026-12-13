//! KeyTips past the first level and the Home tab: every tab, the File view, folded groups, menus and the collapsed ribbon.

use std::sync::{Arc, Mutex};

use diacraft_engine::prefs::RecentStore;
use diacraft_ui_egui::{FilePicker, SavePicker};
use egui::{Key, Modifiers, Rect};
use serde_json::{Value, json};

use crate::editing::{key, shape_ids, three_shapes};
use crate::keytips::{
    FILE_VIEW, HOME, WIDE, alt_tap, assert_apart_and_inside, assert_first_level, assert_none, bold, boxes, element_rect, greyed, keys_shown,
    linux_window, linux_window_with, selection, sorted, typed, with_shapes,
};
use crate::open::step_until;
use crate::saving::ctrl;
use crate::support::{Rest, TempDir, Window, click, elements_named, run_command};

/// Narrow enough that the Home tab's Font group is folded into one button.
const FOLDING: [f32; 2] = [420.0, 700.0];

/// The letters of `keys` typed one after the other, as a person types a two-character key.
fn letters(w: &mut Window, keys: &str) {
    for c in keys.chars() {
        let k = Key::from_name(&c.to_string()).unwrap_or_else(|| panic!("no key named {c}"));
        typed(w, k, &c.to_lowercase().to_string());
    }
}

/// A tap of Alt, then the letters.
fn open_keys(w: &mut Window, keys: &str) {
    alt_tap(w);
    letters(w, keys);
}

fn tips_state(w: &Window) -> Value {
    w.state().window_state()["keyTips"].clone()
}

fn present(w: &Window, name: &str) -> bool {
    w.state().element(name).is_some()
}

fn focused_rect(w: &Window) -> Option<Rect> {
    let id = w.ctx.memory(|m| m.focused())?;
    w.ctx.read_response(id).map(|r| r.rect)
}

fn has(w: &Window, key: &str) -> bool {
    keys_shown(w).iter().any(|k| k == key)
}

fn assert_holds(w: &Window, keys: &[&str], what: &str) {
    for k in keys {
        assert!(has(w, k), "{what}: no box for {k}: {:?}", keys_shown(w));
    }
}

fn page(w: &Window) -> Rect {
    element_rect(w, "canvas")
}

// ---- every tab ------------------------------------------------------------------------------------------------------------

/// Each tab's first-level key opens the tab and puts a box on its controls; the spot checks. Developer has no boxes (its own test below), and the tabs
/// that show only with their object have their own tests.
#[test]
fn every_tab_opens_with_the_keys_of_its_table() {
    let mut w = linux_window(WIDE);
    for (keys, tab, spot) in [
        ("N", "Insert", &["N1", "P", "NS", "C", "D", "O", "A", "Q", "H", "X", "S", "J", "T", "U"][..]),
        ("JI", "Draw", &["P", "W", "E", "L", "G", "C", "T1", "S", "A", "I", "T2", "O"][..]),
        ("G", "Design", &["O", "SZ", "A", "SP", "H", "V", "B", "D", "SB", "R", "C", "LR"][..]),
        ("A", "Data", &["C3", "Q", "I1", "R", "D1", "Y", "C1", "S", "I2", "H", "E", "F", "C2", "D2"][..]),
        ("P", "Process", &["N", "L", "S", "D", "I", "W", "P", "E", "T", "O", "R"][..]),
        ("R", "Review", &["S", "R", "E", "A", "T", "U", "C", "P", "O", "D"][..]),
        (
            "W",
            "View",
            &["PI", "PP", "S", "U", "R", "G", "B", "H", "V", "L", "Q", "F", "I", "D", "C", "T", "M", "X", "K", "N", "A", "E", "W", "PM", "O"][..],
        ),
        ("E", "Help", &["H", "C", "K", "S", "W", "A"][..]),
    ] {
        open_keys(&mut w, keys);
        assert_eq!(w.state().window_state()["tab"], tab, "{keys}");
        assert_eq!(tips_state(&w), json!({"level": tab, "typed": ""}), "{keys}");
        assert_holds(&w, spot, tab);
        assert_eq!(boxes(&w).len(), spot.len(), "{tab}: {:?}", keys_shown(&w));
        assert_apart_and_inside(&w, WIDE, tab);
        alt_tap(&mut w);
        assert_none(&w, "hidden");
    }
    assert_eq!(w.state().ui_panics(), 0);
}

/// Alt, L opens the Developer tab and ends KeyTips, with no box; the next letter reaches the drawing as it would with no KeyTips: with one
/// shape selected, H starts typing into it (and opens no menu of Show ShapeSheet).
#[test]
fn alt_l_opens_developer_and_ends_keytips() {
    let (mut w, ids) = with_shapes();
    run_command(&mut w, "window.developer", json!({"on": true}));
    run_command(&mut w, "window.tab", json!({"tab": "Home"}));
    open_keys(&mut w, "L");
    assert_eq!(w.state().window_state()["tab"], "Developer");
    assert_none(&w, "no box on Developer");
    assert!(tips_state(&w).is_null(), "{}", tips_state(&w));
    assert_eq!(w.state().window_state()["editingText"], false, "the L itself typed nothing");
    assert_eq!(selection(&w), vec![ids[2]]);
    typed(&mut w, Key::H, "h");
    assert_eq!(w.state().window_state()["editingText"], true, "H went to the drawing and started typing into the shape");
    assert!(!present(&w, "menu.ShowShapeSheetShape"), "no menu of Show ShapeSheet");
    typed(&mut w, Key::Escape, "");
    // With two shapes selected, a letter does with no KeyTips what it does after them.
    run_command(&mut w, "edit.select", json!({"ids": [ids[0], ids[1]]}));
    let revision = w.state().session().revision();
    open_keys(&mut w, "L");
    assert_none(&w, "no box on Developer again");
    typed(&mut w, Key::H, "h");
    assert_eq!(w.state().session().revision(), revision);
    assert_eq!(selection(&w).len(), 2);
    assert_eq!(w.state().ui_panics(), 0);
}

/// O is on the first level while the drawing holds an org chart and opens Org Chart with its keys; S while the page has swimlanes, and opens
/// Cross-Functional Flowchart.
#[test]
fn an_org_charts_position_adds_o_and_a_swimlane_adds_s() {
    let mut w = linux_window(WIDE);
    alt_tap(&mut w);
    assert!(!has(&w, "O") && !has(&w, "S"), "{:?}", keys_shown(&w));
    alt_tap(&mut w);
    let boss =
        w.state_mut().execute("shape.drop", &json!({"master": "orgchart.executive", "page": 1, "x": 4.0, "y": 8.0})).unwrap()["id"].as_u64().unwrap();
    run_command(&mut w, "edit.select", json!({"ids": [boss]}));
    w.rest();
    alt_tap(&mut w);
    assert!(has(&w, "O") && !has(&w, "S"), "{:?}", keys_shown(&w));
    letters(&mut w, "O");
    assert_eq!(w.state().window_state()["tab"], "Org Chart");
    assert_eq!(keys_shown(&w), sorted(&["V", "R", "B", "Y", "LA", "P", "O", "Q", "W", "U", "T", "C", "N", "I", "A", "D", "SX", "M", "X", "E"]));
    assert_apart_and_inside(&w, WIDE, "Org Chart");

    let mut w = linux_window(WIDE);
    let made = w.state_mut().execute("swimlane.create", &json!({"x": 1.0, "y": 8.0, "lanes": 2, "phases": 1})).unwrap();
    run_command(&mut w, "edit.select", json!({"ids": [made["lanes"][0]]}));
    w.rest();
    alt_tap(&mut w);
    assert!(has(&w, "S") && !has(&w, "O"), "{:?}", keys_shown(&w));
    letters(&mut w, "S");
    assert_eq!(w.state().window_state()["tab"], "Cross-Functional Flowchart");
    assert_eq!(keys_shown(&w), sorted(&["Y1", "H", "P", "O", "D", "M", "E", "L", "R", "T"]));
    assert_apart_and_inside(&w, WIDE, "Cross-Functional Flowchart");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A tab's control key does what a click on the control does: Design's SB opens Page Setup on its Page Properties tab.
#[test]
fn a_tabs_key_presses_its_control() {
    let mut w = linux_window(WIDE);
    open_keys(&mut w, "G");
    letters(&mut w, "SB");
    assert_none(&w, "after SB");
    assert!(!w.state().window_state()["pageSetup"].is_null(), "Page Setup is open");
}

// ---- contextual tabs -----------------------------------------------------------------------------------------------

/// A window with a container, selected.
fn with_a_container() -> (Window, u32) {
    let mut w = linux_window(WIDE);
    let id =
        w.state_mut().execute("container.add", &json!({"x": 4.25, "y": 5.5, "width": 4.0, "height": 3.0})).unwrap()["id"].as_u64().unwrap() as u32;
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    w.rest();
    (w, id)
}

/// JC is on the first level only while a container is selected, and J, C opens Container Format with the boxes.
#[test]
fn a_selected_container_adds_jc_and_its_tab_shows_its_keys() {
    let (mut w, _) = with_a_container();
    alt_tap(&mut w);
    assert_holds(&w, &["JC", "JI"], "a container selected");
    for k in ["JS", "L", "JP"] {
        assert!(!has(&w, k), "{k}");
    }
    letters(&mut w, "JC");
    assert_eq!(w.state().window_state()["tab"], "Container Format");
    assert_eq!(keys_shown(&w), sorted(&["M", "F", "A", "S", "H", "L", "C", "D"]));
    alt_tap(&mut w);
    run_command(&mut w, "edit.select", json!({"ids": []}));
    alt_tap(&mut w);
    assert!(!has(&w, "JC"), "nothing is selected: {:?}", keys_shown(&w));
    assert_first_level(&w, "nothing selected");
}

/// The ShapeSheet window in focus adds JS, and J, S opens ShapeSheet Design; its Rows keys are N and C.
#[test]
fn the_shapesheet_window_in_focus_adds_js() {
    let (mut w, ids) = with_shapes();
    alt_tap(&mut w);
    assert!(!has(&w, "JS"));
    alt_tap(&mut w);
    run_command(&mut w, "window.shapesheet", json!({"of": "shape", "id": ids[2], "page": 1}));
    alt_tap(&mut w);
    assert!(has(&w, "JS"), "{:?}", keys_shown(&w));
    letters(&mut w, "JS");
    assert_eq!(w.state().window_state()["tab"], "ShapeSheet Design");
    assert_holds(&w, &["F", "V", "S", "L", "I", "X", "N", "C", "E", "D", "H", "A", "W", "P", "T", "B", "O"], "ShapeSheet Design");
    assert_eq!(boxes(&w).len(), 17, "{:?}", keys_shown(&w));
}

/// When the object a contextual tab stands for stops being selected while the boxes show, they close.
#[test]
fn the_boxes_close_when_the_selected_object_goes() {
    let (mut w, id) = with_a_container();
    alt_tap(&mut w);
    assert!(has(&w, "JC"));
    run_command(&mut w, "edit.select", json!({"ids": []}));
    assert_none(&w, "the first level, once the container is deselected");
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    open_keys(&mut w, "JC");
    assert!(!boxes(&w).is_empty());
    run_command(&mut w, "edit.select", json!({"ids": []}));
    assert_none(&w, "the Container Format level, once the container is deselected");
    assert_eq!(w.state().window_state()["tab"], "Home");
}

// ---- folded groups ------------------------------------------------------------------------------------------------------------------

/// With Home's Font group folded, Alt, H shows ZF on the fold button, Z, F opens the group's card with the keys of its controls, Esc closes the card.
#[test]
fn a_folded_groups_z_key_opens_its_card_with_its_controls_keys() {
    let mut w = linux_window(FOLDING);
    run_command(&mut w, "window.tab", json!({"tab": "Home"}));
    assert!(present(&w, "ribbon.Home.fold.GroupFont"), "the Font group is folded: {:?}", elements_named(&w, "ribbon.Home.fold."));
    open_keys(&mut w, "H");
    assert!(has(&w, "ZF"), "{:?}", keys_shown(&w));
    assert!(!has(&w, "FS"), "a folded control has no box: {:?}", keys_shown(&w));
    letters(&mut w, "ZF");
    assert!(present(&w, "ribbon.Home.FontSize"), "the card shows the group's controls");
    assert_eq!(keys_shown(&w), sorted(&["FF", "FS", "FG", "FK", "1", "2", "3", "4", "5", "FC", "FN"]));
    assert_eq!(tips_state(&w), json!({"level": "Home", "typed": "", "card": "GroupFont"}));
    assert_apart_and_inside(&w, FOLDING, "the Font card");
    typed(&mut w, Key::Escape, "");
    assert!(!present(&w, "ribbon.Home.FontSize"), "Esc closed the card");
    assert!(has(&w, "ZF"), "back at the tab's level: {:?}", keys_shown(&w));
    assert_eq!(w.state().ui_panics(), 0);
}

/// A control of a card does what its key says; the card closes as a click's does. A key that is two characters narrows inside the card.
#[test]
fn a_key_inside_a_card_presses_its_control() {
    let mut w = linux_window(FOLDING);
    let ids = three_shapes(&mut w);
    w.rest();
    run_command(&mut w, "window.tab", json!({"tab": "Home"}));
    open_keys(&mut w, "HZF");
    letters(&mut w, "F");
    assert_holds(&w, &["FF", "FS", "FG", "FK", "FC", "FN"], "after F");
    assert_eq!(boxes(&w).len(), 6, "{:?}", keys_shown(&w));
    typed(&mut w, Key::Escape, "");
    assert_eq!(boxes(&w).len(), 11, "Esc after the first character shows the card's whole level");
    letters(&mut w, "1");
    assert!(bold(&w, ids[2]), "bold");
    assert_none(&w, "after the command");
    assert!(!present(&w, "ribbon.Home.FontSize"), "the card closed, as after a click");
}

/// At full width no group is folded, so no Z key shows (F209).
#[test]
fn a_wide_window_shows_no_group_keys() {
    let mut w = linux_window(WIDE);
    open_keys(&mut w, "H");
    assert!(keys_shown(&w).iter().all(|k| !k.starts_with('Z')), "{:?}", keys_shown(&w));
}

// ---- menus ----------------------------------------------------------------------------------------------------------------------------

/// With a shape copied, Alt, H, V opens Paste's menu and pastes nothing, with boxes P, S, H and L on its items; a letter no item has does nothing;
/// Esc closes the menu and shows Home's boxes.
#[test]
fn alt_h_v_opens_pastes_menu_and_escape_goes_back_to_homes_boxes() {
    let (mut w, _) = with_shapes();
    key(&mut w, Key::C, ctrl());
    let count = shape_ids(&w).len();
    open_keys(&mut w, "HV");
    assert_eq!(shape_ids(&w).len(), count, "V pasted nothing");
    assert!(present(&w, "menu.Paste"), "Paste's menu is open");
    assert_eq!(keys_shown(&w), sorted(&["P", "S", "H", "L"]));
    assert_eq!(tips_state(&w), json!({"level": "Home", "typed": "", "menu": "PasteMenu"}));
    typed(&mut w, Key::V, "v");
    assert!(present(&w, "menu.Paste"), "no item has V: nothing happens");
    assert_eq!(shape_ids(&w).len(), count);
    typed(&mut w, Key::Escape, "");
    assert!(!present(&w, "menu.Paste"), "Esc closes the menu");
    assert_eq!(boxes(&w).len(), HOME.len(), "and shows Home's boxes: {:?}", keys_shown(&w));
    assert_eq!(selection(&w).len(), 1);
}

/// Alt (and F10) while a key's menu is open closes the menu and the boxes.
#[test]
fn alt_closes_a_menu_a_key_opened_and_hides_the_boxes() {
    let (mut w, _) = with_shapes();
    open_keys(&mut w, "HM");
    assert!(present(&w, "menu.LayerPropertiesDialog"));
    alt_tap(&mut w);
    assert!(!present(&w, "menu.LayerPropertiesDialog"), "Alt closed the menu");
    assert_none(&w, "and the boxes");
}

/// In a menu a key opened, the arrow keys reach every item that can be used, and Space or Enter runs the one reached.
#[test]
fn the_arrows_reach_every_item_of_a_menu_a_key_opened() {
    for keys in ["V", "D", "AS", "O", "AF", "AE", "AG", "FD", "M", "E", "SE", "SS", "I", "L", "FC"] {
        let (mut w, ids) = with_shapes();
        run_command(&mut w, "edit.select", json!({"ids": [ids[0], ids[1]]}));
        run_command(&mut w, "window.tab", json!({"tab": "Home"}));
        // Quick Styles has styles only on a page with a theme.
        run_command(&mut w, "theme.apply", json!({"theme": "tidepool"}));
        key(&mut w, Key::C, ctrl());
        open_keys(&mut w, "H");
        letters(&mut w, keys);
        assert!(tips_state(&w)["menu"].is_string(), "{keys}: the key opened a menu: {}", tips_state(&w));
        let rows: Vec<(String, Rect)> = elements_named(&w, "menu.").into_iter().filter(|(.., on)| *on).map(|(n, r, _)| (n, r)).collect();
        let mut seen: Vec<Rect> = Vec::new();
        for _ in 0..300 {
            typed(&mut w, Key::ArrowDown, "");
            let Some(at) = focused_rect(&w) else { break };
            if seen.contains(&at) {
                break;
            }
            seen.push(at);
        }
        assert!(!seen.is_empty(), "{keys}: Down reached nothing");
        for (name, r) in &rows {
            assert!(seen.iter().any(|s| s.intersects(*r)), "{keys}: the arrows did not reach {name} ({r:?}); they reached {seen:?}");
        }
        assert_eq!(w.state().ui_panics(), 0, "{keys}");
    }
}

/// Enter, and Space, run the item the arrows reached: Select's first row is Select All.
#[test]
fn enter_and_space_run_the_item_the_arrows_reached() {
    for run in [Key::Enter, Key::Space] {
        let (mut w, ids) = with_shapes();
        open_keys(&mut w, "HE");
        typed(&mut w, Key::ArrowDown, "");
        assert_eq!(focused_rect(&w), Some(element_rect(&w, "menu.SelectAll")), "{run:?}: Down focuses the first row");
        typed(&mut w, run, if run == Key::Space { " " } else { "" });
        assert_eq!(selection(&w).len(), ids.len(), "{run:?} ran Select All");
        assert_none(&w, "after the item");
        assert!(!present(&w, "menu.SelectAll"), "and the menu closed");
    }
}

/// The arrows move in the menu, not in the text, while a shape's text is edited.
#[test]
fn a_menu_a_key_opens_while_text_is_edited_takes_the_arrows() {
    let (mut w, ids) = with_shapes();
    run_command(&mut w, "shape.set_text", json!({"id": ids[2], "text": "words"}));
    key(&mut w, Key::F2, Modifiers::NONE);
    assert_eq!(w.state().window_state()["editingText"], true);
    open_keys(&mut w, "HE");
    typed(&mut w, Key::ArrowDown, "");
    assert_eq!(focused_rect(&w), Some(element_rect(&w, "menu.SelectAll")), "Down focuses the menu's first row, not the text");
    typed(&mut w, Key::Escape, "");
    assert_eq!(boxes(&w).len(), HOME.len(), "back to Home's boxes");
    assert_eq!(w.state().window_state()["editingText"], true, "the editor is still open");
}

// ---- the keys inside the menus -----------------------------------------------------------------------------------------------------------

/// The box `key` sits on the row the window drew as `element`.
fn on_its_row(w: &Window, key: &str, element: &str) {
    let row = element_rect(w, element);
    let tip = element_rect(w, &format!("keytip.{key}"));
    assert!(row.contains(tip.center()), "{key} on {element}: {tip:?} is not on {row:?}");
}

/// The cell `name` of shape `id` as a number.
fn number(w: &mut Window, id: u32, name: &str) -> f64 {
    let page = w.state().session().document().unwrap().pages.get(0).unwrap().id;
    let cell = w.state_mut().execute("sheet.cell", &json!({"id": id, "page": page, "cell": name})).unwrap_or_else(|e| panic!("{name}: {e}"));
    cell["value"].as_f64().unwrap_or_else(|| panic!("{name} has no number: {cell}"))
}

/// A window with three shapes, one of them copied and two selected.
fn with_a_copy_and_two_selected() -> (Window, Vec<u32>) {
    let (mut w, ids) = with_shapes();
    key(&mut w, Key::C, ctrl());
    run_command(&mut w, "edit.select", json!({"ids": [ids[0], ids[1]]}));
    w.rest();
    (w, ids)
}

/// Alt, H, V shows P, S, H and L on Paste's items and pastes nothing yet; L then does what a click on its Duplicate does.
#[test]
fn a_menus_items_show_their_keys_and_a_key_runs_its_item() {
    let by_key = {
        let (mut w, ids) = with_a_copy_and_two_selected();
        open_keys(&mut w, "HV");
        assert_eq!(keys_shown(&w), sorted(&["P", "S", "H", "L"]));
        for (k, row) in [("P", "menu.Paste"), ("S", "menu.PasteSpecialDialog"), ("H", "menu.PasteAsHyperlink"), ("L", "menu.PasteDuplicate")] {
            on_its_row(&w, k, row);
        }
        assert_eq!(shape_ids(&w).len(), ids.len(), "nothing pasted yet");
        letters(&mut w, "L");
        assert_none(&w, "after the item");
        assert!(!present(&w, "menu.PasteDuplicate"), "and the menu closed");
        assert_eq!(w.state().window_state()["editingText"], false, "the L typed nothing");
        assert_eq!(w.state().ui_panics(), 0);
        (shape_ids(&w).len(), selection(&w).len())
    };
    let by_click = {
        let (mut w, _) = with_a_copy_and_two_selected();
        run_command(&mut w, "window.tab", json!({"tab": "Home"}));
        let arrow = element_rect(&w, "ribbon.Home.PasteMenu.menu").center();
        click(&mut w, arrow);
        w.rest();
        let row = element_rect(&w, "menu.PasteDuplicate").center();
        click(&mut w, row);
        w.rest();
        (shape_ids(&w).len(), selection(&w).len())
    };
    assert_eq!(by_key, by_click, "L does what a click on Duplicate does");
    assert_eq!(by_key.0, 5, "the two selected shapes were duplicated");
}

/// A key of a row with a sub-menu opens it as a level of its own: Alt, H, SE, G opens Glow with G on Glow Options... and no box on its presets;
/// G then opens the pane at Glow.
#[test]
fn a_sub_menus_key_opens_it_with_its_own_boxes() {
    let (mut w, _) = with_shapes();
    open_keys(&mut w, "HSE");
    assert_eq!(keys_shown(&w), sorted(&["S", "R", "G", "E", "B", "D"]));
    on_its_row(&w, "G", "menu.ObjectEffectGlowGallery");
    letters(&mut w, "G");
    assert!(present(&w, "menu.GlowNone"), "Glow's sub-menu is open");
    assert_eq!(keys_shown(&w), sorted(&["G"]), "only Glow Options... has a key there: {:?}", boxes(&w));
    on_its_row(&w, "G", "menu.GlowsMoreOptions");
    assert_eq!(tips_state(&w), json!({"level": "Home", "typed": "", "menu": "ShapeEffectsMenu"}));
    letters(&mut w, "G");
    assert_none(&w, "after Glow Options...");
    assert!(!present(&w, "menu.GlowNone"), "the menus closed");
    assert!(present(&w, "pane.format.effects.2.body"), "the pane is open at Glow");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Line's own items take DiaCraft's keys, T and E, beside the reference's U, N, M, W, D, A and L. Under Arrows the two-character keys DB and DE
/// narrow as on a tab, and a sub-menu whose rows are all pictures has no box.
#[test]
fn lines_own_items_take_their_project_keys() {
    let (mut w, _) = with_shapes();
    open_keys(&mut w, "HL");
    assert_eq!(keys_shown(&w), sorted(&["U", "N", "M", "W", "D", "A", "L", "T", "E"]));
    for (k, row) in
        [("T", "menu.LineTransparencyMenu"), ("E", "menu.DecorativeDashMenu"), ("W", "menu.LineWeightGallery"), ("D", "menu.LinePatternGallery")]
    {
        on_its_row(&w, k, row);
    }
    letters(&mut w, "A");
    assert!(present(&w, "menu.BeginArrowMenu"), "Arrows' sub-menu is open");
    assert_eq!(keys_shown(&w), sorted(&["M", "B", "E", "DB", "DE"]));
    letters(&mut w, "D");
    assert_eq!(keys_shown(&w), sorted(&["DB", "DE"]), "D narrows to the two keys that start with it");
    typed(&mut w, Key::Escape, "");
    assert_eq!(keys_shown(&w), sorted(&["M", "B", "E", "DB", "DE"]), "Esc after the first character shows the sub-menu's boxes again");
    letters(&mut w, "DB");
    assert!(present(&w, "menu.BeginMarker0"), "Decorative Begin's sub-menu is open");
    assert_none(&w, "its line ends have no box");
    assert_eq!(tips_state(&w)["menu"], "LineColorGallery");
    typed(&mut w, Key::Escape, "");
    assert!(!present(&w, "menu.BeginMarker0") && !present(&w, "menu.LineDialog"), "Esc closes the whole menu");
    assert_eq!(boxes(&w).len(), HOME.len(), "and shows Home's boxes");
}

/// A palette's Use Default U, No Fill N and More Colors M take keys and its swatches none; N takes the fill away, as a click on No Fill does.
#[test]
fn a_palettes_rows_take_their_keys_and_the_swatches_none() {
    let (mut w, ids) = with_shapes();
    open_keys(&mut w, "HI");
    assert_eq!(keys_shown(&w), sorted(&["U", "N", "M", "F", "G", "P", "T"]), "{:?}", boxes(&w));
    for (k, row) in [("U", "palette.fill.default"), ("N", "palette.fill.none"), ("M", "palette.fill.more"), ("F", "menu.FillDialog")] {
        on_its_row(&w, k, row);
    }
    letters(&mut w, "N");
    assert_none(&w, "after No Fill");
    assert_eq!(number(&mut w, ids[2], "FillPattern"), 0.0, "No Fill");
    // Font Color has Use Default and More Colors only.
    open_keys(&mut w, "HFC");
    assert_eq!(keys_shown(&w), sorted(&["U", "M"]), "{:?}", boxes(&w));
}

/// A disabled item keeps its box, greyed, and its key does nothing. Group takes one shape, so with one selected G is live and Ungroup is not.
#[test]
fn a_disabled_item_keeps_a_greyed_box_that_does_nothing() {
    let (mut w, _) = with_shapes();
    open_keys(&mut w, "HAG");
    assert_eq!(keys_shown(&w), sorted(&["G", "U", "A", "R", "C"]));
    assert!(greyed(&w, "U"), "nothing selected is a group");
    assert!(!greyed(&w, "G"), "one shape can be grouped");
    let revision = w.state().session().revision();
    letters(&mut w, "U");
    assert_eq!(w.state().session().revision(), revision);
    assert!(present(&w, "menu.ObjectsUngroup"), "the menu stays");
    letters(&mut w, "G");
    assert!(w.state().session().revision() > revision, "G grouped");
    assert_none(&w, "after Group");
}

/// A sub-menu that is a list is a level of its own with no box: Process, Check Diagram's Import Rules From opens the rule sets, which take no key.
#[test]
fn a_sub_menu_that_is_a_list_has_no_boxes() {
    let mut w = linux_window(WIDE);
    open_keys(&mut w, "PD");
    assert_eq!(keys_shown(&w), sorted(&["R", "M"]), "Check Diagram itself has no key");
    letters(&mut w, "M");
    assert!(present(&w, "menu.RulesImportFrom.flowchart"), "the sources of rules are listed");
    assert_none(&w, "a list takes no box");
    typed(&mut w, Key::Escape, "");
    assert!(!present(&w, "menu.RulesImportFrom.flowchart"), "Esc closes the whole menu");
    assert_eq!(tips_state(&w), json!({"level": "Process", "typed": ""}));
}

/// On another tab: Insert's New Page opens its menu with B and D (Blank Page has none) and adds no page.
#[test]
fn inserts_new_page_menu_takes_b_and_d() {
    let mut w = linux_window(WIDE);
    let pages = w.state().session().document().unwrap().pages.len();
    open_keys(&mut w, "NN1");
    assert!(present(&w, "menu.BlankPageInsert"), "the menu is open");
    assert_eq!(keys_shown(&w), sorted(&["B", "D"]));
    assert_eq!(w.state().session().document().unwrap().pages.len(), pages, "N1 added no page");
    letters(&mut w, "D");
    assert_eq!(w.state().session().document().unwrap().pages.len(), pages + 1, "D duplicated the page");
}

// ---- the File view --------------------------------------------------------------------------------------------------------

/// A window whose Save As asks a picker that cancels, with the names it was asked for.
fn with_a_cancelling_picker() -> (Window, Arc<Mutex<Vec<String>>>) {
    let asked = Arc::new(Mutex::new(Vec::new()));
    let remember = Arc::clone(&asked);
    let picker: SavePicker = Arc::new(move |request| {
        remember.lock().unwrap().push(request.name);
        None
    });
    (linux_window_with(WIDE, |app| app.with_save_picker(picker)), asked)
}

/// Alt, F opens the File view with a box on each entry of its rail, A does what a click on Save As does, Esc leaves the File view.
#[test]
fn alt_f_a_does_what_save_as_does_and_escape_leaves_the_file_view() {
    let (mut w, asked) = with_a_cancelling_picker();
    open_keys(&mut w, "F");
    assert_eq!(w.state().window_state()["backstage"], "Home");
    assert_eq!(keys_shown(&w), sorted(FILE_VIEW));
    assert_eq!(tips_state(&w), json!({"level": "File", "typed": ""}));
    assert!(greyed(&w, "D"), "Account does nothing yet");
    assert!(greyed(&w, "G"), "nor does the account in the title bar");
    for k in ["C", "Z"] {
        assert!(!has(&w, k), "{k} is the reference's, with no entry here");
    }
    assert_apart_and_inside(&w, WIDE, "the File view");
    letters(&mut w, "A");
    w.rest();
    assert_eq!(asked.lock().unwrap().len(), 1, "A asked for a file, as a click on Save As does");
    assert_none(&w, "after A");
    typed(&mut w, Key::Escape, "");
    assert!(w.state().window_state()["backstage"].is_null(), "Esc leaves the File view");
}

/// Esc with the boxes showing leaves the File view at once. Alt, F10 and the window command hide the rail's boxes as they hide any level's.
#[test]
fn escape_leaves_the_file_view_with_its_boxes_and_alt_hides_them() {
    let mut w = linux_window(WIDE);
    open_keys(&mut w, "F");
    typed(&mut w, Key::Escape, "");
    assert!(w.state().window_state()["backstage"].is_null(), "Esc leaves the File view");
    assert_none(&w, "after Esc");
    for hide in 0..3 {
        open_keys(&mut w, "F");
        assert_eq!(keys_shown(&w), sorted(FILE_VIEW));
        match hide {
            0 => alt_tap(&mut w),
            1 => key(&mut w, Key::F10, Modifiers::NONE),
            _ => run_command(&mut w, "window.keyTips", json!({"show": false})),
        }
        assert_none(&w, "hidden");
        assert_eq!(w.state().window_state()["backstage"], "Home", "the File view stays");
        run_command(&mut w, "window.backstage", json!({"page": "close"}));
    }
}

/// Alt, F opens the File view with the boxes; the File view is then closed, so that each key is typed from the same place.
fn file_key(w: &mut Window, k: &str) {
    run_command(w, "window.backstage", json!({"page": "close"}));
    open_keys(w, "F");
    letters(w, k);
}

/// An entry's key opens its page, whose boxes take the place of the rail's, or does what its click does. The Home page has no boxes. A page's own key may
/// be a letter of the rail too (New's S is its search box), so the rail's going is seen by Save As, About and Options, which no page has.
#[test]
fn the_file_views_keys_open_pages_and_boxes() {
    let mut w = linux_window(WIDE);
    for (key, page, own) in [("N", "New", "D"), ("O", "Open", "R"), ("P", "Print", "W")] {
        file_key(&mut w, key);
        assert_eq!(w.state().window_state()["backstage"], page);
        assert!(has(&w, own), "{page}'s own boxes: {:?}", keys_shown(&w));
        assert!(!["A", "B", "T"].iter().any(|rail| has(&w, rail)), "the rail's boxes went: {:?}", keys_shown(&w));
    }
    file_key(&mut w, "H");
    assert_eq!(w.state().window_state()["backstage"], "Home");
    assert_none(&w, "the Home page has no boxes");
    file_key(&mut w, "B");
    assert_eq!(w.state().window_state()["splash"], "about", "B opens About");
    run_command(&mut w, "app.about", json!({"close": true}));
    file_key(&mut w, "T");
    assert!(w.state().window_state()["backstage"].is_null(), "Options closes the File view");
    assert!(!w.state().window_state()["options"].is_null(), "T opens Options");
}

// ---- the keys inside the File view's pages ------------------------------------------------------------------------------------------

/// A window with `count` recent drawings, newest first (`drawing-<count - 1>` on top), whose Open dialog is a picker that answers nothing, with how often it was asked.
fn with_recent_drawings(count: usize) -> (Window, Arc<Mutex<usize>>, TempDir) {
    let dir = TempDir::new("keytips-pages");
    let mut store = RecentStore::in_memory();
    for n in 0..count {
        let path = dir.file(&format!("drawing-{n}.vsdx"));
        std::fs::write(&path, b"a drawing").unwrap();
        store.add(&path).unwrap();
    }
    let asked = Arc::new(Mutex::new(0));
    let counted = Arc::clone(&asked);
    let picker: FilePicker = Arc::new(move || {
        *counted.lock().unwrap() += 1;
        None
    });
    let w = linux_window_with(WIDE, |app| app.with_recent(store).with_file_picker(picker));
    (w, asked, dir)
}

/// On Open: Alt, F, O shows R, C, O and Y1 and Y3 to Y9 on the first seven drawings (an eighth has none) in the place of the rail's boxes; Esc shows the
/// rail's again; O does what a click on Browse does.
#[test]
fn the_open_page_shows_its_keys_and_o_browses() {
    let (mut w, asked, _dir) = with_recent_drawings(9);
    open_keys(&mut w, "FO");
    assert_eq!(w.state().window_state()["backstage"], "Open");
    assert_eq!(tips_state(&w), json!({"level": "File", "typed": "", "page": "Open"}));
    assert_eq!(keys_shown(&w), sorted(&["R", "C", "O", "Y1", "Y3", "Y4", "Y5", "Y6", "Y7", "Y8", "Y9"]));
    for (k, element) in [
        ("R", "open.place.Recent"),
        ("C", "open.place.ThisPC"),
        ("O", "open.place.Browse"),
        ("Y1", "open.tab.Drawings"),
        ("Y3", "open.recent.row.0"),
        ("Y9", "open.recent.row.6"),
    ] {
        on_its_row(&w, k, element);
    }
    assert_apart_and_inside(&w, WIDE, "the Open page");
    typed(&mut w, Key::Escape, "");
    assert_eq!(keys_shown(&w), sorted(FILE_VIEW), "Esc shows the rail's boxes again");
    assert_eq!(w.state().window_state()["backstage"], "Open", "and the page stays");
    letters(&mut w, "O");
    letters(&mut w, "O");
    assert_none(&w, "after Browse");
    step_until(&mut w, 30, "the dialog to answer", |w| !w.state().open_dialog_open());
    assert_eq!(*asked.lock().unwrap(), 1, "O asked for a file, as a click on Browse does");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The favourites are listed first, so Y3 is the first of them.
#[test]
fn a_favourite_takes_the_first_row_key() {
    let (mut w, _, dir) = with_recent_drawings(2);
    let favourite = dir.file("drawing-0.vsdx").to_str().unwrap().to_owned();
    w.state_mut().recent_mut().set_favorite(&favourite, true).unwrap();
    open_keys(&mut w, "FO");
    on_its_row(&w, "Y3", "open.favorites.row.0");
    on_its_row(&w, "Y4", "open.recent.row.0");
}

/// On New: Alt, F, N shows D on the Blank drawing tile, L on Basic Diagram's and M1 to M8 on the next eight Featured tiles; L opens the template, as its
/// click does.
#[test]
fn the_new_page_shows_its_keys_on_the_featured_tiles() {
    let mut w = linux_window(WIDE);
    open_keys(&mut w, "FN");
    assert_eq!(w.state().window_state()["backstage"], "New");
    assert_eq!(keys_shown(&w), sorted(&["D", "L", "M1", "M2", "M3", "M4", "M5", "M6", "M7", "M8", "S", "G"]));
    for (k, element) in [
        ("S", "backstage.template.search"),
        ("G", "backstage.template.search_button"),
        ("D", "backstage.tile.blank"),
        ("L", "backstage.tile.template.basic_diagram"),
        ("M1", "backstage.tile.template.basic_flowchart"),
        ("M2", "backstage.tile.template.organization_chart"),
        ("M8", "backstage.tile.template.basic_network"),
    ] {
        on_its_row(&w, k, element);
    }
    assert!(element_rect(&w, "backstage.tile.template.uml_class").width() > 0.0, "a ninth tile, with no key");
    typed(&mut w, Key::Escape, "");
    assert_eq!(keys_shown(&w), sorted(FILE_VIEW));
    letters(&mut w, "N");
    letters(&mut w, "L");
    assert_none(&w, "after the tile");
    assert!(present(&w, "backstage.detail"), "Basic Diagram is open");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The owner's ruling of 2026-12-12: the New page's search box and its magnifier are the twins of the reference's "Search for online templates" S and "Start searching" G. S
/// puts the keyboard in the box; G does what a click on the magnifier does.
#[test]
fn the_new_pages_s_and_g_reach_the_search_box_and_its_magnifier() {
    use crate::editing::type_text;

    let mut w = linux_window(WIDE);
    open_keys(&mut w, "FN");
    letters(&mut w, "S");
    assert_none(&w, "after S");
    assert_eq!(focused_rect(&w), Some(element_rect(&w, "backstage.template.search")), "the keyboard is in the box");
    type_text(&mut w, "gantt");
    assert!(present(&w, "backstage.tile.template.gantt_chart") && !present(&w, "backstage.tile.blank"), "what is typed searches");
    let at = element_rect(&w, "backstage.heading.Featured").center();
    click(&mut w, at);
    w.rest();
    alt_tap(&mut w);
    letters(&mut w, "NG");
    assert_none(&w, "after G");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(present(&w, "backstage.detail.create"), "G went to the first result and Enter opened it");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The New page's other headings have no keys.
#[test]
fn the_new_pages_other_headings_have_no_keys() {
    let mut w = linux_window(WIDE);
    run_command(&mut w, "window.backstage", json!({"page": "New"}));
    let at = element_rect(&w, "backstage.heading.Templates").center();
    click(&mut w, at);
    w.rest();
    alt_tap(&mut w);
    assert_eq!(keys_shown(&w), sorted(FILE_VIEW), "Alt over the clicked page shows the rail's");
    letters(&mut w, "N");
    assert_none(&w, "the Templates heading has no keys");
}

/// On Print: Alt, F, P shows P, N, I, H, J, C, G, W and E, and no box on Cancel, Refresh, Two-sided printing, Color or the sheet map. J puts the
/// keyboard on the button that raises the last page, or at the highest page on the one that lowers it, and Enter or Space changes the number; G opens Page Setup
/// and E opens Edit Header & Footer, as their clicks do.
#[test]
fn the_print_page_shows_its_keys() {
    let size = [1920.0, 1200.0];
    let mut w = linux_window(size);
    run_command(&mut w, "page.add", json!({}));
    file_key(&mut w, "P");
    assert_eq!(w.state().window_state()["backstage"], "Print");
    assert_eq!(keys_shown(&w), sorted(&["P", "N", "I", "H", "J", "C", "G", "W", "E"]));
    assert!(!greyed(&w, "E"), "Edit Header & Footer is live");
    for (k, element) in [
        ("P", "print.start"),
        ("N", "print.copies"),
        ("I", "print.printer"),
        ("H", "print.from"),
        ("J", "print.to"),
        ("C", "print.collate"),
        ("G", "print.page_setup"),
        ("E", "print.headerFooter"),
        ("W", "print.fit"),
    ] {
        on_its_row(&w, k, element);
    }
    assert_apart_and_inside(&w, size, "the Print page");
    letters(&mut w, "E");
    assert_none(&w, "after E");
    assert!(w.state().is_modal_open(), "E opened Edit Header & Footer");
    run_command(&mut w, "window.headerFooter", json!({"close": true}));
    assert!(!w.state().is_modal_open());
    alt_tap(&mut w);
    letters(&mut w, "P");
    letters(&mut w, "J");
    assert_none(&w, "after J");
    assert_eq!(focused_rect(&w), Some(element_rect(&w, "print.to.up")), "the keyboard is on the button that raises the last page");
    typed(&mut w, Key::Enter, "");
    assert_eq!(w.state().window_state()["print"]["to"], 2, "Enter raised it to the last of the two pages");
    alt_tap(&mut w);
    letters(&mut w, "PJ");
    assert_eq!(focused_rect(&w), Some(element_rect(&w, "print.to.down")), "at the highest page the keyboard is on the button that lowers it");
    typed(&mut w, Key::Space, " ");
    assert_eq!(w.state().window_state()["print"]["to"], 1, "Space lowered it");
    file_key(&mut w, "P");
    letters(&mut w, "G");
    assert_none(&w, "after G");
    assert!(!w.state().window_state()["pageSetup"].is_null(), "G opened Page Setup");
    assert_eq!(w.state().ui_panics(), 0);
}

// ---- the collapsed ribbon ---------------------------------------------------------------------------------------------------------------------

/// With the ribbon collapsed, a tab's key shows that tab's body over the page with its boxes; the body folds away when the KeyTips close.
#[test]
fn a_collapsed_ribbons_tab_key_shows_the_body_over_the_page() {
    let (mut w, ids) = with_shapes();
    run_command(&mut w, "window.ribbon", json!({"collapsed": true}));
    let before = page(&w);
    assert!(!present(&w, "ribbon.Home.Cut"));
    open_keys(&mut w, "H");
    assert!(present(&w, "ribbon.Home.Cut"), "the body shows");
    assert_eq!(boxes(&w).len(), HOME.len(), "with its boxes: {:?}", keys_shown(&w));
    assert_eq!(page(&w), before, "over the page, not pushing it down");
    assert_eq!(w.state().window_state()["ribbonCollapsed"], true, "the ribbon stays collapsed");
    letters(&mut w, "1");
    assert!(bold(&w, ids[2]), "bold");
    assert_none(&w, "after the command");
    assert!(!present(&w, "ribbon.Home.Cut"), "the body folded away");
    assert_eq!(w.state().window_state()["ribbonCollapsed"], true);
}

/// The overlay folds away when the keys are hidden, and a menu opens over it.
#[test]
fn the_overlay_folds_away_when_the_boxes_hide_and_menus_open_over_it() {
    let (mut w, _) = with_shapes();
    run_command(&mut w, "window.ribbon", json!({"collapsed": true}));
    open_keys(&mut w, "H");
    alt_tap(&mut w);
    assert!(!present(&w, "ribbon.Home.Cut"), "Alt hides the boxes and the body");
    open_keys(&mut w, "HE");
    assert!(present(&w, "menu.SelectAll"), "the menu opens from the overlay");
    assert!(present(&w, "ribbon.Home.Cut"), "the body stays while its menu is open");
    typed(&mut w, Key::ArrowDown, "");
    assert_eq!(focused_rect(&w), Some(element_rect(&w, "menu.SelectAll")));
    typed(&mut w, Key::Enter, "");
    assert_eq!(selection(&w).len(), 3, "Select All ran");
    assert!(!present(&w, "ribbon.Home.Cut"), "and the body folded away");
}

/// A click on a control of the overlay does what it does and the body folds away; a click on the page folds it away.
#[test]
fn a_click_in_the_overlay_works_and_a_click_on_the_page_folds_it_away() {
    let (mut w, ids) = with_shapes();
    run_command(&mut w, "window.ribbon", json!({"collapsed": true}));
    open_keys(&mut w, "H");
    let at = element_rect(&w, "ribbon.Home.Bold").center();
    click(&mut w, at);
    w.rest();
    assert!(bold(&w, ids[2]), "the click bolded");
    assert_none(&w, "and closed the boxes");
    assert!(!present(&w, "ribbon.Home.Cut"), "and the body folded away");
    open_keys(&mut w, "H");
    let at = w.state().screen_point_at((3.0, 6.0)).unwrap();
    click(&mut w, at);
    w.rest();
    assert!(!present(&w, "ribbon.Home.Cut"), "a click on the page");
}

/// Pictures of the boxes inside menus and the File view's pages, written to the folder `KEYTIPS_DUMP` names, for a person to look at. Not a test of anything.
#[test]
#[ignore = "writes pictures of the KeyTips in menus and on the File view's pages to KEYTIPS_DUMP, for a person to look at"]
fn a_look_at_menus_and_pages() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("KEYTIPS_DUMP").expect("KEYTIPS_DUMP names the folder to write to"));
    for (theme, width, height) in [("light", 1920.0, 1200.0), ("dark", 1100.0, 800.0)] {
        let textures = Textures::default();
        let mut session = diacraft_engine::Session::new();
        session.execute("file.new", &json!({})).unwrap();
        let mut store = RecentStore::in_memory();
        let files = TempDir::new("keytips-look");
        for name in ["Office plan.vsdx", "Network.vsdx", "Flowchart.vsdx", "Org chart.odg"] {
            let path = files.file(name);
            std::fs::write(&path, b"a drawing").unwrap();
            store.add(&path).unwrap();
        }
        let app = diacraft_ui_egui::DiacraftApp::new(session, None)
            .with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer())
            .with_recent(store);
        let mut w: Window = egui_kittest::Harness::builder()
            .with_size([width, height])
            .with_pixels_per_point(1.0)
            .with_step_dt(1.0 / 60.0)
            .renderer(textures.clone())
            .build_eframe(|_| app.with_clock(diacraft_ui_egui::clock::Clock::manual()));
        w.ctx.set_os(egui::os::OperatingSystem::Nix);
        w.rest();
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        let ids = three_shapes(&mut w);
        run_command(&mut w, "edit.select", json!({"ids": [ids[0], ids[1]]}));
        key(&mut w, Key::C, ctrl());
        let shot = |w: &Window, what: &str| save_png(&dir.join(format!("{theme}-{width}-{what}.png")), paint(w, &textures));
        for (keys, name) in [
            ("HV", "paste-menu"),
            ("HI", "fill-menu"),
            ("HL", "line-menu"),
            ("HLA", "line-arrows"),
            ("HSEG", "effects-glow"),
            ("HAG", "group-menu"),
            ("GC", "connectors-menu"),
        ] {
            run_command(&mut w, "window.tab", json!({"tab": "Home"}));
            open_keys(&mut w, keys);
            shot(&w, name);
            key(&mut w, Key::Escape, Modifiers::NONE);
            run_command(&mut w, "window.keyTips", json!({"show": false}));
        }
        for (keys, name) in [("N", "page-new"), ("O", "page-open"), ("P", "page-print")] {
            file_key(&mut w, keys);
            shot(&w, name);
            run_command(&mut w, "window.keyTips", json!({"show": false}));
        }
    }
}
