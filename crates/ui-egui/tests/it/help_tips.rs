//! Supertips, the tip settings and the tips' coverage. Driven frame by
//! frame. A tip is found by what the frame paints: its texts are the ones that were not there before the pointer came to rest.

use std::collections::BTreeSet;
use std::sync::Arc;

use diacraft_help::tables::{MapTarget, Place};
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::commands::UI_COMMANDS;
use diacraft_ui_egui::prefs_host::{LocaleSource, MemoryHost, Profile, WindowPrefs};
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::ribbon::spec;
use egui::{Key, Pos2, Rect, Role, Vec2, pos2};
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::{Value, json};

use crate::editing::{drag_tile_to, edit_window, edit_window_with, key_without_waiting, shape_ids};
use crate::support::{Rest, Window, click, move_to, press, run_command, stepped_window};

const SIZE: [f32; 2] = [1400.0, 900.0];

// ------------------------------------------------------------------------------------------------ helpers

/// Every text the last frame painted, with where its galley starts.
fn painted(w: &Window) -> Vec<(String, Pos2)> {
    fn walk(shape: &egui::Shape, out: &mut Vec<(String, Pos2)>) {
        match shape {
            egui::Shape::Text(t) => out.push((t.galley.text().to_owned(), t.pos)),
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| walk(s, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in &w.output().shapes {
        walk(&clipped.shape, &mut out);
    }
    out
}

fn shows(w: &Window, words: &str) -> bool {
    painted(w).iter().any(|(t, _)| t == words)
}

fn shows_part(w: &Window, words: &str) -> bool {
    painted(w).iter().any(|(t, _)| t.contains(words))
}

fn place_of(w: &Window, words: &str) -> Pos2 {
    painted(w).iter().find(|(t, _)| t == words).unwrap_or_else(|| panic!("`{words}` is not painted")).1
}

fn rect_of(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

/// A window at 1/60 s a frame, with the drawing a test edits.
fn window() -> Window {
    edit_window(SIZE)
}

/// Where the pointer is out of the way: the middle of the page, where no tip is.
fn away(w: &mut Window) {
    move_to(w, pos2(SIZE[0] / 2.0, SIZE[1] / 2.0 + 150.0));
    for _ in 0..3 {
        w.step();
    }
}

/// The pointer comes to rest on `at` from the page, long enough for a tip (about two seconds of the test's frames).
fn rest_at(w: &mut Window, at: Pos2) {
    away(w);
    move_to(w, at);
    for _ in 0..120 {
        w.step();
    }
}

fn rest_on(w: &mut Window, name: &str) {
    let at = rect_of(w, name).center();
    rest_at(w, at);
}

fn tab(w: &mut Window, name: &str) {
    run_command(w, "window.tab", json!({ "tab": name }));
}

fn style(w: &mut Window, word: &str) {
    run_command(w, "window.screentipStyle", json!({ "style": word }));
}

fn description(key: &str) -> String {
    diacraft_help::embedded().tips().get(key).unwrap_or_else(|| panic!("the tips table has no row for {key}")).description.clone()
}

/// Whether the help map gives a ribbon control a topic: the first of its own row, its group's and its command's (when it fixes no parameters) that the map has
/// decides, and a row that says `none` is no topic.
fn has_topic(control: &spec::Ctl, group: &str) -> bool {
    let map = diacraft_help::embedded().map();
    let mut places = vec![Place::Ribbon(control.id.to_owned()), Place::Group(group.to_owned())];
    if control.args.is_empty() {
        places.extend(control.command.map(|c| Place::Command(c.to_owned())));
    }
    places.iter().find_map(|place| map.get(place)).is_some_and(|target| matches!(target, MapTarget::Topic { .. }))
}

// ------------------------------------------------------------------------------------------------ V12: what a tip holds, and the settings

/// A ribbon control's tip is its name with its key, and its description; the style and Show shortcut keys change it.
#[test]
fn v12_a_tip_is_the_name_the_key_and_the_description_and_the_settings_change_it() {
    let mut w = window();
    let words = description("Bold");
    rest_on(&mut w, "ribbon.Home.Bold");
    assert!(shows(&w, "Bold (Ctrl+B)"), "{:?}", painted(&w));
    assert!(shows(&w, &words), "the description");
    style(&mut w, "names");
    rest_on(&mut w, "ribbon.Home.Bold");
    assert!(shows(&w, "Bold (Ctrl+B)"), "the title stays");
    assert!(!shows(&w, &words), "Don't show feature descriptions");
    style(&mut w, "descriptions");
    run_command(&mut w, "window.tipKeys", json!({ "shown": false }));
    rest_on(&mut w, "ribbon.Home.Bold");
    assert!(!shows_part(&w, "(Ctrl+B)"), "no brackets with the keys off");
    assert!(shows(&w, &words));
    run_command(&mut w, "window.tipKeys", json!({ "shown": true }));
    style(&mut w, "none");
    rest_on(&mut w, "ribbon.Home.Bold");
    assert!(!shows(&w, "Bold (Ctrl+B)") && !shows(&w, &words), "Don't show ScreenTips");
}

/// The own control: the Snap & Glue launcher's title carries Alt+F9.
#[test]
fn v12_the_snap_and_glue_launcher_says_its_key() {
    let mut w = window();
    tab(&mut w, "View");
    rest_on(&mut w, "ribbon.View.SnapAndGlueDialog");
    assert!(shows(&w, "Snap & Glue (Alt+F9)"), "{:?}", painted(&w));
    // The description comes from the table's row, when the content tasks have written it.
    if let Some(row) = diacraft_help::embedded().tips().get("SnapAndGlueDialog") {
        assert!(shows(&w, &row.description));
    }
    run_command(&mut w, "window.tipKeys", json!({ "shown": false }));
    rest_on(&mut w, "ribbon.View.SnapAndGlueDialog");
    assert!(shows(&w, "Snap & Glue") && !shows_part(&w, "Alt+F9"));
    style(&mut w, "none");
    rest_on(&mut w, "ribbon.View.SnapAndGlueDialog");
    assert!(!shows(&w, "Snap & Glue"), "no tip");
}

/// The Quick Access Toolbar and the File view's rail are governed by the style list too.
#[test]
fn the_toolbar_and_the_file_view_obey_the_style_and_show_the_table_s_words() {
    let mut w = window();
    let words = description("file.save");
    rest_on(&mut w, "qat.Save");
    assert!(shows(&w, "Save (Ctrl+S)") && shows(&w, &words), "{:?}", painted(&w));
    style(&mut w, "none");
    rest_on(&mut w, "qat.Save");
    assert!(!shows(&w, "Save (Ctrl+S)"), "no tip on the toolbar");
    style(&mut w, "descriptions");
    run_command(&mut w, "window.backstage", json!({ "page": "Home" }));
    let export = description("file.export");
    rest_on(&mut w, "backstage.Export");
    assert!(shows(&w, &export), "the rail's own tip: {:?}", painted(&w));
    style(&mut w, "names");
    rest_on(&mut w, "backstage.Export");
    assert!(!shows(&w, &export), "the File view obeys the style too");
}

// ------------------------------------------------------------------------------------------------ the reason

/// A control that is off says why, in the engine's words with a capital, or that it is not built.
#[test]
fn a_control_that_is_off_says_why() {
    let mut w = window();
    rest_on(&mut w, "qat.Undo");
    let why = w.state().command_enabled("edit.undo").unwrap_err();
    let mut capital = why.chars();
    let why: String = capital.next().map(|c| c.to_uppercase().chain(capital).collect()).unwrap_or_default();
    assert!(shows(&w, &why), "{why}: {:?}", painted(&w));
    run_command(&mut w, "window.developer", json!({ "on": true }));
    tab(&mut w, "Developer");
    rest_on(&mut w, "ribbon.Developer.MacroSecurity");
    assert!(shows(&w, "Macro Security") && shows(&w, "Not available yet"), "{:?}", painted(&w));
}

// ------------------------------------------------------------------------------------------------: Learn more

/// A control whose place has a topic ends its tip in Learn more, which opens that topic in the Help pane. Under the style without descriptions there is no link.
#[test]
fn v13_learn_more_opens_the_topic_of_the_place_in_the_help_pane() {
    let mut w = window();
    tab(&mut w, "View");
    rest_on(&mut w, "ribbon.View.ZoomDialog");
    assert!(shows(&w, "Learn more"), "{:?}", painted(&w));
    // A tip with the link stays while the pointer moves into it.
    let link = place_of(&w, "Learn more") + Vec2::new(4.0, 6.0);
    let from = rect_of(&w, "ribbon.View.ZoomDialog").center();
    let half = from + (link - from) / 2.0;
    for at in [half, link] {
        move_to(&mut w, at);
        for _ in 0..4 {
            w.step();
        }
        assert!(shows(&w, "Learn more"), "the tip stays on the way to the link, at {at:?}");
    }
    click(&mut w, link);
    w.rest();
    let help = w.state().window_state()["help"].clone();
    assert_eq!(
        (help["open"].clone(), help["topic"].clone(), help["anchor"].clone()),
        (json!(true), json!("zoom-and-pan"), json!("dialog")),
        "{help}"
    );
    assert!(!shows(&w, "Learn more"), "the tip closed on the click");
    style(&mut w, "names");
    rest_on(&mut w, "ribbon.View.ZoomDialog");
    assert!(!shows(&w, "Learn more"), "no link without descriptions");
}

/// A control with no topic has no link, not a link to the help home. The control is found among the ribbon's drawn controls by what the help map says; while every
/// control has a topic there is none to look at.
#[test]
fn e7_a_control_with_no_topic_has_no_link() {
    let mut w = window();
    run_command(&mut w, "window.developer", json!({ "on": true }));
    let mut without = None;
    'tabs: for tab in spec::all_tabs() {
        if w.state_mut().execute("window.tab", &json!({ "tab": tab.label })).is_err() {
            continue;
        }
        w.rest();
        for group in tab.groups {
            for control in group.top_level() {
                let name = format!("ribbon.{}.{}", tab.label, control.id);
                if !has_topic(control, group.id) && w.state().element(&name).is_some_and(|e| e.enabled) {
                    without = Some(name);
                    break 'tabs;
                }
            }
        }
    }
    let Some(name) = without else { return };
    away(&mut w);
    let before = painted(&w).len();
    rest_on(&mut w, &name);
    assert!(painted(&w).len() > before, "{name}: its tip is up");
    assert!(!shows(&w, "Learn more"), "{name} has no topic and shows no link");
}

/// A control that runs no command is not built and has no link, though its group has a topic; and a dialog that opens takes a tip of the window away.
#[test]
fn a_control_that_runs_nothing_has_no_link_and_a_dialog_takes_the_tip_away() {
    let mut w = window();
    run_command(&mut w, "window.developer", json!({ "on": true }));
    tab(&mut w, "Developer");
    let tab = spec::tab_by_label("Developer").unwrap();
    let quiet = tab
        .groups
        .iter()
        .flat_map(|group| group.top_level())
        .find(|c| c.command.is_none() && c.items.is_empty() && w.state().element(&format!("ribbon.Developer.{}", c.id)).is_some())
        .expect("a control of the Developer tab runs nothing");
    rest_on(&mut w, &format!("ribbon.Developer.{}", quiet.id));
    assert!(shows(&w, "Not available yet") && !shows(&w, "Learn more"), "{}: {:?}", quiet.id, painted(&w));
    // A tip with a link is up, and a dialog opens over it.
    tab_view(&mut w);
    rest_on(&mut w, "ribbon.View.ZoomDialog");
    assert!(shows(&w, "Learn more"));
    run_command(&mut w, "window.options", json!({ "tab": "General" }));
    for _ in 0..10 {
        w.step();
    }
    assert!(!shows(&w, "Learn more"), "the dialog has the window: {:?}", painted(&w));
}

fn tab_view(w: &mut Window) {
    tab(w, "View");
}

// ------------------------------------------------------------------------------------------------ where and when

/// A ribbon control's tip opens just below the ribbon, a menu row's at the right of the menu.
#[test]
fn r20_a_ribbon_tip_is_below_the_ribbon_and_a_menu_row_s_tip_is_beside_the_menu() {
    let mut w = window();
    rest_on(&mut w, "ribbon.Home.Bold");
    let title = place_of(&w, "Bold (Ctrl+B)");
    let ribbon = rect_of(&w, "ribbon.Home.group.Font");
    assert!(title.y >= ribbon.bottom() - 1.0, "below the ribbon: {title:?} under {ribbon:?}");
    // Two shapes selected: Operations is live.
    drag_tile_to(&mut w, "Rectangle", 3.0, 4.0);
    drag_tile_to(&mut w, "Rectangle", 3.5, 4.5);
    let ids = shape_ids(&w);
    run_command(&mut w, "edit.select", json!({ "ids": ids }));
    run_command(&mut w, "window.developer", json!({ "on": true }));
    tab(&mut w, "Developer");
    away(&mut w);
    press(&mut w, "ribbon.Developer.OperationsMenu");
    let row = rect_of(&w, "menu.ShapesObjectUpdateAlignmentBox");
    rest_at(&mut w, row.center());
    let title = place_of(&w, "Update Alignment Box");
    // The row's own label is painted at its left; the tip's title is the other one, at the right of the menu.
    let titles: Vec<Pos2> = painted(&w).iter().filter(|(t, _)| t == "Update Alignment Box").map(|(_, p)| *p).collect();
    assert!(titles.iter().any(|p| p.x >= row.right()), "beside the menu: {titles:?} against {row:?} (first {title:?})");
    assert!(shows(&w, "Not available yet"));
}

/// After a rest of 0.6 s, one at a time, gone when the pointer leaves, on a click, on Escape and after 30 s.
#[test]
fn help_tip_1_the_delay_one_at_a_time_and_how_a_tip_goes() {
    let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None).with_inline_pictures(bundled_drawer());
    let mut w = stepped_window(app, SIZE, 0.1);
    w.rest();
    let bold = rect_of(&w, "ribbon.Home.Bold").center();
    let italic = rect_of(&w, "ribbon.Home.Italic").center();
    away(&mut w);
    move_to(&mut w, bold);
    for _ in 0..3 {
        w.step();
    }
    assert!(!shows(&w, "Bold (Ctrl+B)"), "not before the pointer has rested");
    for _ in 0..6 {
        w.step();
    }
    assert!(shows(&w, "Bold (Ctrl+B)"), "after 0.6 s");
    move_to(&mut w, italic);
    for _ in 0..12 {
        w.step();
    }
    assert!(shows(&w, "Italic (Ctrl+I)") && !shows(&w, "Bold (Ctrl+B)"), "one tip at a time: {:?}", painted(&w));
    away(&mut w);
    assert!(!shows(&w, "Italic (Ctrl+I)"), "gone when the pointer leaves");
    // Escape closes it, and it stays closed while the pointer stays.
    rest_at(&mut w, bold);
    assert!(shows(&w, "Bold (Ctrl+B)"));
    key_without_waiting(&mut w, Key::Escape, egui::Modifiers::NONE);
    for _ in 0..20 {
        w.step();
    }
    assert!(!shows(&w, "Bold (Ctrl+B)"), "Escape");
    // 30 s.
    rest_at(&mut w, italic);
    assert!(shows(&w, "Italic (Ctrl+I)"));
    for _ in 0..320 {
        w.step();
    }
    assert!(!shows(&w, "Italic (Ctrl+I)"), "gone after 30 s");
    // A click closes it.
    rest_at(&mut w, bold);
    assert!(shows(&w, "Bold (Ctrl+B)"));
    click(&mut w, bold);
    for _ in 0..20 {
        w.step();
    }
    assert!(!shows(&w, "Bold (Ctrl+B)"), "a click");
}

/// At once when the keyboard reaches a ribbon control, and the tip never takes the keyboard.
#[test]
fn help_tip_1_the_keyboard_on_a_ribbon_control_shows_its_tip_at_once() {
    let mut w = window();
    w.get_by_role_and_label(Role::Button, "Bold").focus();
    for _ in 0..4 {
        w.step();
    }
    assert!(shows(&w, "Bold (Ctrl+B)"), "{:?}", painted(&w));
    let focused = w.ctx.memory(|m| m.focused());
    for _ in 0..4 {
        w.step();
    }
    assert_eq!(w.ctx.memory(|m| m.focused()), focused, "the tip took nothing from the keyboard");
}

// ------------------------------------------------------------------------------------------------ E8: the accessible description

/// The tip's words are the control's accessible description, with tips off too.
#[test]
fn e8_the_tip_is_the_accessible_description_even_with_tips_off() {
    let mut w = window();
    style(&mut w, "none");
    let node = w.get_by_role_and_label(Role::Button, "Bold");
    let said = node.accesskit_node().description().unwrap_or_default().to_string();
    assert!(said.contains("Bold (Ctrl+B)") && said.contains(&description("Bold")), "{said}");
}

// ------------------------------------------------------------------------------------------------: the other tips and the Shapes window's

/// V18 (a Shape Data field's prompt stands in for a shape's tip): Show other ScreenTips governs it and the style list does not.
#[test]
fn v18_a_shape_data_prompt_obeys_show_other_screentips_and_not_the_style() {
    let mut w = edit_window([1280.0, 900.0]);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    let id = shape_ids(&w)[0];
    run_command(&mut w, "shapedata.define", json!({"id": id, "fields": [{"label": "Owner", "name": "Owner", "type": "string", "prompt": "Pump 3"}]}));
    run_command(&mut w, "window.pane", json!({"pane": "shape_data", "shown": true}));
    rest_on(&mut w, "pane.data.Owner");
    assert!(shows(&w, "Owner: Pump 3"), "{:?}", painted(&w));
    run_command(&mut w, "window.otherTips", json!({ "shown": false }));
    rest_on(&mut w, "pane.data.Owner");
    assert!(!shows(&w, "Owner: Pump 3"), "Show other ScreenTips off");
    style(&mut w, "none");
    run_command(&mut w, "window.otherTips", json!({ "shown": true }));
    rest_on(&mut w, "pane.data.Owner");
    assert!(shows(&w, "Owner: Pump 3"), "the style list does not govern it");
}

/// Show Shapes window ScreenTips governs the masters' tips alone.
#[test]
fn r21_the_shapes_window_tips_are_apart_from_the_other_two() {
    let mut w = window();
    style(&mut w, "none");
    run_command(&mut w, "window.otherTips", json!({ "shown": false }));
    let tile = "shapes.tile.Rectangle";
    rest_on(&mut w, tile);
    let name_tips = painted(&w).iter().filter(|(t, _)| t == "Rectangle").count();
    assert!(name_tips >= 1, "the tile's tip: {name_tips}");
    run_command(&mut w, "window.shapesTips", json!({ "shown": false }));
    rest_on(&mut w, tile);
    assert_eq!(painted(&w).iter().filter(|(t, _)| t == "Rectangle").count(), name_tips - 1, "the tip is gone");
    // The other way round: other tips off, masters on, and a status bar button has none.
    run_command(&mut w, "window.shapesTips", json!({ "shown": true }));
    rest_on(&mut w, "status.zoom_out");
    assert!(!shows(&w, "Zoom Out"), "a status bar tip is an other tip");
    run_command(&mut w, "window.otherTips", json!({ "shown": true }));
    rest_on(&mut w, "status.zoom_out");
    assert!(shows(&w, "Zoom Out"));
}

// ------------------------------------------------------------------------------------------------ the settings

fn profile(host: &Arc<MemoryHost>) -> Profile<WindowPrefs> {
    Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None)).0
}

fn tips_state(w: &Window) -> Value {
    let s = w.state().window_state();
    json!({"style": s["screentipStyle"], "other": s["otherTips"], "keys": s["tipKeys"], "shapes": s["shapesTips"]})
}

/// The settings are window commands, in the window state, kept in the settings store, and refused in words when they are not understood.
#[test]
fn the_tip_settings_are_commands_in_the_window_state_and_kept_in_the_store() {
    let host = Arc::new(MemoryHost::default());
    let mut w = edit_window_with(SIZE, |app| app.with_prefs(profile(&host)));
    assert_eq!(tips_state(&w), json!({"style": "descriptions", "other": true, "keys": true, "shapes": true}));
    style(&mut w, "names");
    run_command(&mut w, "window.otherTips", json!({ "shown": false }));
    run_command(&mut w, "window.tipKeys", json!({}));
    assert_eq!(tips_state(&w), json!({"style": "names", "other": false, "keys": false, "shapes": true}));
    w.step();
    let text = host.config_text().unwrap();
    for line in ["screentip_style = \"names\"", "other_tips = false", "tip_keys = false"] {
        assert!(text.contains(line), "{line} in\n{text}");
    }
    let said = w.state_mut().execute("window.screentipStyle", &json!({"style": "loud"})).unwrap_err().to_string();
    assert!(said.contains("`style` must be descriptions, names or none"), "{said}");
    let said = w.state_mut().execute("window.otherTips", &json!({"shown": "yes"})).unwrap_err().to_string();
    assert!(said.contains("`shown` must be true or false"), "{said}");
}

/// The settings are kept between runs; a word in the file that is no style reads as the descriptions, and the person is told.
#[test]
fn the_tip_settings_come_back_with_the_next_window_and_a_bad_word_is_brought_into_range() {
    let host = Arc::new(MemoryHost::default());
    host.set_config("[interface]\nscreentip_style = \"none\"\nother_tips = false\ntip_keys = false\n");
    let w = edit_window_with(SIZE, |app| app.with_prefs(profile(&host)));
    assert_eq!(tips_state(&w), json!({"style": "none", "other": false, "keys": false, "shapes": true}));
    let host = Arc::new(MemoryHost::default());
    host.set_config("[interface]\nscreentip_style = \"loud\"\n");
    let (profile, report) = Profile::<WindowPrefs>::open_host(host, LocaleSource::Fixed(None));
    assert!(report.notes.iter().any(|n| n.contains("interface.screentip_style")), "{:?}", report.notes);
    let w = edit_window_with(SIZE, |app| app.with_prefs(profile));
    assert_eq!(tips_state(&w)["style"], "descriptions");
}

fn open_options(w: &mut Window, tab: &str) {
    run_command(w, "window.options", json!({ "tab": tab }));
}

/// Options, General holds the ScreenTip style and Advanced's Display the three boxes; OK applies what was changed and Cancel nothing.
#[test]
fn options_general_and_advanced_apply_the_tip_settings_on_ok_only() {
    let mut w = window();
    open_options(&mut w, "General");
    assert_eq!(w.state().options_dialog_tab(), Some("General"));
    press(&mut w, "options.screentip.none");
    press(&mut w, "options.cancel");
    assert_eq!(tips_state(&w)["style"], "descriptions", "Cancel sends nothing");
    open_options(&mut w, "General");
    press(&mut w, "options.screentip.names");
    press(&mut w, "options.ok");
    assert_eq!(tips_state(&w)["style"], "names", "OK sends the style");
    open_options(&mut w, "Advanced");
    press(&mut w, "options.otherTips");
    press(&mut w, "options.tipKeys");
    press(&mut w, "options.ok");
    let state = tips_state(&w);
    assert_eq!((state["other"].clone(), state["keys"].clone(), state["style"].clone()), (json!(false), json!(false), json!("names")));
}

// ------------------------------------------------------------------------------------------------ coverage

/// A command a person can run from a list of commands: it has a label and a menu path, it takes nothing it must be given, and it is not a query
/// A key of a params doc is optional when it says so, or says what happens without it.
fn runnable(menu: &[&str], params: &str) -> bool {
    !menu.is_empty()
        && (params.trim() == "none"
            || params
                .split(';')
                .filter(|part| part.contains(':'))
                .all(|part| part.contains("optional") || part.contains("without it") || part.contains("default")))
}

/// The commands the Quick Access Toolbar and the File view's rail run: those controls have no control id, so their rows are keyed by the command.
const OUTSIDE_THE_RIBBON: [&str; 10] = [
    "file.save",
    "edit.undo",
    "edit.redo",
    "file.new",
    "window.openView",
    "file.save_as",
    "print.start",
    "file.export",
    "app.about",
    "window.options",
];

/// The keys the table must describe: every built ribbon control that runs a command (menu rows and launchers too), the Quick Access Toolbar's and the File view's
/// commands, and every runnable command no control reaches. A key is the control's id where the control fixes parameters, else its id or its command's.
fn wanted() -> Vec<(String, Vec<String>)> {
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    let mut reached: BTreeSet<&str> = BTreeSet::new();
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    for tab in spec::all_tabs() {
        for group in tab.groups {
            group.walk(&mut |c| {
                let Some(command) = c.command else { return };
                reached.insert(command);
                if !seen.insert(c.id) {
                    return;
                }
                let mut keys = vec![c.id.to_owned()];
                if c.args.is_empty() {
                    keys.push(command.to_owned());
                }
                out.push((c.id.to_owned(), keys));
            });
        }
    }
    for command in OUTSIDE_THE_RIBBON {
        if reached.insert(command) {
            out.push((command.to_owned(), vec![command.to_owned()]));
        }
    }
    let engine = diacraft_engine::command_specs().iter().filter(|c| c.journal && runnable(c.menu, c.params)).map(|c| c.id);
    let window = UI_COMMANDS.iter().filter(|c| runnable(c.menu, c.params)).map(|c| c.id);
    for id in engine.chain(window) {
        if reached.insert(id) {
            out.push((id.to_owned(), vec![id.to_owned()]));
        }
    }
    out
}

/// The keys listed in `help/not-yet-described.txt`.
fn listed() -> BTreeSet<String> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../help/not-yet-described.txt");
    std::fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(str::to_owned)
        .collect()
}

/// Every built control and runnable command has a tips row or stands on the list, and the list holds nothing that has a row or is no longer there.
#[test]
fn every_built_control_and_runnable_command_has_a_tips_row_or_is_listed() {
    let tips = diacraft_help::embedded().tips();
    let wanted = wanted();
    assert!(wanted.len() > 300, "the walk finds the controls and the commands: {}", wanted.len());
    let list = listed();
    let missing: Vec<&str> =
        wanted.iter().filter(|(key, keys)| !keys.iter().any(|k| tips.get(k).is_some()) && !list.contains(key)).map(|(key, _)| key.as_str()).collect();
    assert!(missing.is_empty(), "no tips row and not on help/not-yet-described.txt: {missing:?}");
    let described: Vec<&String> =
        list.iter().filter(|key| wanted.iter().any(|(k, keys)| k == *key && keys.iter().any(|k| tips.get(k).is_some()))).collect();
    assert!(described.is_empty(), "these have a row now: take them off help/not-yet-described.txt: {described:?}");
    let stale: Vec<&String> = list.iter().filter(|key| !wanted.iter().any(|(k, _)| k == *key)).collect();
    assert!(stale.is_empty(), "no control or command of that name is left: take it off the list: {stale:?}");
}
