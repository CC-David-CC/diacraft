//! The Customize Status Bar menu: a right click anywhere on the status bar opens it, it lists
//! fifteen items in the census's order, each ticked or clear and with its value at the right where it has one, and a click on an
//! item turns it and shows or hides its part, the menu staying open until Escape or a click outside it. The choice is one of the
//! person's settings: it is no step of the drawing, and it outlives the window.
//!
//! R16 also gives the bar's parts: Switch Windows and Presentation Mode are the only view buttons, left of the zoom controls; the Switch
//! Windows button opens a menu of the open drawing windows (one window today); a Pan & Zoom Window button, drawn while its item is
//! ticked, opens and closes the pane; a 1-D shape selected reads its Length and Angle; and the language text names the language
//! gives.
//!
//! Every window here keeps its settings in memory or in a scratch folder (`Location::Dir`, what `DIACRAFT_CONFIG_DIR` names for the program): nothing
//! reads or writes the real settings.

use std::path::Path;
use std::time::Duration;

use diacraft_engine::doc::{Cell, CellAddr, Value as Held};
use diacraft_engine::prefs::{Location, OpenOptions};
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::prefs_host::{LocaleSource, Profile, WindowPrefs};
use diacraft_ui_egui::render_worker::bundled_drawer;
use eframe::App;
use egui::accesskit::{Role, Toggled};
use egui::{Event, Key, Modifiers, PointerButton, Pos2, pos2};
use egui_kittest::kittest::{By, NodeT, Queryable};
use serde_json::{Value, json};

use crate::editing::{drag_tile_to, edit_window, key, shape_ids};
use crate::support::{Rest, TempDir, Window, click, drawing_window, elements_named, fast_window, move_to, run_command, window};

/// The menu's items in the census's order: the key the settings and `window.statusBar` use, the name the menu shows, and whether
/// a first run ticks it (every one but Pan & Zoom Window).
const ITEMS: [(&str, &str, bool); 15] = [
    ("page_number", "Page Number", true),
    ("width", "Width", true),
    ("height", "Height", true),
    ("length", "Length", true),
    ("angle", "Angle", true),
    ("language", "Language", true),
    ("permissions", "Permissions", true),
    ("macro_recording", "Macro Recording", true),
    ("upload_status", "Upload Status", true),
    ("zoom_to_fit", "Zoom to Fit", true),
    ("pan_zoom_window", "Pan & Zoom Window", false),
    ("switch_windows", "Switch Windows", true),
    ("view_shortcuts", "View Shortcuts", true),
    ("zoom_slider", "Zoom Slider", true),
    ("zoom", "Zoom", true),
];

const SIZE: [f32; 2] = [1280.0, 720.0];

/// A right click at `pos`, as a person gives it: the pointer comes, the button goes down and up.
fn right_click(w: &mut Window, pos: Pos2) {
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false] {
        w.input_mut().events.push(Event::PointerButton { pos, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        w.step();
    }
    w.rest();
}

/// A point of the status bar with nothing on it: half way along, in the middle of its height.
fn bar_point(w: &Window) -> Pos2 {
    let canvas = w.state().element("canvas").expect("the drawing area is drawn").rect;
    pos2(SIZE[0] / 2.0, canvas.bottom() + (SIZE[1] - canvas.bottom()) / 2.0 + 6.0)
}

/// Opens the menu with a right click on an empty part of the bar.
fn open_menu(w: &mut Window) {
    let at = bar_point(w);
    right_click(w, at);
    assert!(w.state().element("status.menu.page_number").is_some(), "a right click on the status bar opens Customize Status Bar");
}

/// Clicks the menu's item `key`.
fn choose(w: &mut Window, key: &str) {
    let at = w.state().element(&format!("status.menu.{key}")).unwrap_or_else(|| panic!("the menu has no item {key}")).rect.center();
    click(w, at);
    w.rest();
}

/// Whether the menu's item named `label` is ticked.
fn ticked(w: &Window, label: &str) -> bool {
    w.get_by_role_and_label(Role::CheckBox, label).accesskit_node().toggled() == Some(Toggled::True)
}

/// Whether the part of the bar the window notes as `name` is drawn.
fn drawn(w: &Window, name: &str) -> bool {
    w.state().element(name).is_some()
}

/// The words of the size the bar gives of the shape selected, as its label says them: the label that names a width, a height, a length or an angle.
fn size_text(w: &Window) -> Option<String> {
    w.query_all(By::new().role(Role::Label))
        .filter_map(|n| n.accesskit_node().value())
        .find(|v| ["Width:", "Height:", "Length:", "Angle:"].iter().any(|head| v.contains(head)))
}

/// The value the open menu shows at the right of the item named `label`.
fn menu_value(w: &Window, label: &str) -> Option<String> {
    w.get_by_role_and_label(Role::CheckBox, label).accesskit_node().value()
}

/// The bar's parts, each with its place: what the window notes under `status.`, the menu's rows left out.
fn bar_parts(w: &Window) -> Vec<(String, egui::Rect)> {
    let mut parts: Vec<(String, egui::Rect)> =
        elements_named(w, "status.").into_iter().filter(|(n, ..)| !n.starts_with("status.menu.")).map(|(n, r, _)| (n, r)).collect();
    parts.sort_by(|a, b| a.0.cmp(&b.0));
    parts
}

/// What the window's state says of the bar's items, in order: (key, shown).
fn state_items(w: &Window) -> Vec<(String, bool)> {
    let items = w.state().window_state()["statusBar"].as_array().cloned().unwrap_or_default();
    items.iter().map(|i| (i["item"].as_str().unwrap_or_default().to_owned(), i["shown"].as_bool().unwrap_or_default())).collect()
}

/// The drawing's revision, its undo steps and its unsaved mark.
fn drawing_marks(w: &Window) -> (u64, Option<usize>, Value) {
    (w.state().session().revision(), w.state().session().history().map(|h| h.undo_len()), w.state().window_state()["dirty"].clone())
}

/// A profile whose settings are in the folder `dir`, saved with no quiet period: the program's `DIACRAFT_CONFIG_DIR`.
fn folder_profile(dir: &Path) -> Profile<WindowPrefs> {
    let options = OpenOptions::new(Location::Dir(dir.to_path_buf())).locale(LocaleSource::Fixed(None)).debounce(Duration::ZERO);
    let (profile, report) = Profile::<WindowPrefs>::open_with(options);
    assert!(!report.has_problems(), "{report:?}");
    profile
}

/// A window on a new drawing whose settings are in the folder `dir`.
fn window_on(dir: &Path) -> Window {
    let session = diacraft_testkit::fixtures::landscape_session();
    let mut w = window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()).with_prefs(folder_profile(dir)), SIZE);
    w.rest();
    w
}

/// The rows of the open menu: each item is there and live, in the census's order from the top, ticked as on a first run.
fn assert_rows_in_order(w: &Window) {
    let mut last = f32::NEG_INFINITY;
    for (key, label, first) in ITEMS {
        let row = w.state().element(&format!("status.menu.{key}")).unwrap_or_else(|| panic!("no row for {label}"));
        assert!(row.rect.top() > last, "{label} is below the item before it");
        last = row.rect.top();
        assert!(row.enabled, "{label} is live");
        let node = w.get_by_role_and_label(Role::CheckBox, label);
        assert!(!node.accesskit_node().is_disabled(), "{label} is live");
        assert_eq!(ticked(w, label), first, "{label}: the state of a first run");
    }
}

/// The values at the right of the rows that have one, at 100% with nothing selected.
fn assert_values(w: &Window) {
    let values = [
        ("Page Number", Some("1 of 1".to_owned())),
        ("Language", Some("English (United States)".to_owned())),
        ("Macro Recording", Some("Not Recording".to_owned())),
        ("Permissions", Some("Off".to_owned())),
        ("Zoom", Some("100%".to_owned())),
        ("Width", None),
        ("Length", None),
        ("Upload Status", None),
        ("Zoom Slider", None),
    ];
    for (label, value) in values {
        assert_eq!(menu_value(w, label), value, "{label}");
    }
}

/// A right click on the bar opens Customize Status Bar with the fifteen items in the census's order, the values it
/// shows, and on a new window every item ticked but Pan & Zoom Window.
#[test]
fn the_menu_lists_the_fifteen_items_in_order_with_their_states_on_a_new_window() {
    let mut w = drawing_window(SIZE);
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    assert!(!drawn(&w, "status.menu.page_number"), "the menu is closed until a right click");
    open_menu(&mut w);
    assert_rows_in_order(&w);
    assert_values(&w);
    let keys: Vec<String> = state_items(&w).into_iter().map(|(k, _)| k).collect();
    assert_eq!(keys, ITEMS.map(|(k, _, _)| k.to_owned()).to_vec(), "the window's state lists them in the same order");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The menu opens from a right click anywhere on the bar, a control too, and that click does nothing to the control.
#[test]
fn a_right_click_on_a_control_of_the_bar_opens_the_menu_and_leaves_the_control() {
    let mut w = drawing_window(SIZE);
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    let slider = w.state().element("status.zoom_slider").unwrap().rect;
    right_click(&mut w, slider.right_center() - egui::vec2(10.0, 0.0));
    assert!(drawn(&w, "status.menu.zoom_slider"), "a right click on the slider opens the menu");
    assert_eq!(w.state().window_state()["zoomPercent"], 100.0, "and does not set the zoom");
}

/// The menu opens inside the window, all fifteen rows on the screen, in a narrow window too; in a window too short for it, it starts on the screen and scrolls
/// (`menu_scroll::tall_menu`), its title and first rows in view.
#[test]
fn the_menu_fits_in_the_window() {
    for size in [SIZE, [640.0, 560.0], [640.0, 360.0]] {
        let mut w = drawing_window(size);
        right_click(&mut w, pos2(size[0] - 30.0, size[1] - 15.0));
        let screen = egui::Rect::from_min_size(Pos2::ZERO, size.into());
        let title = w.state().element("status.menu.title").unwrap_or_else(|| panic!("{size:?}: the menu is not open")).rect;
        assert!(screen.contains_rect(title), "{size:?}: the title at {title:?}");
        let short = size[1] < 400.0;
        for (key, label, _) in ITEMS {
            let row = w.state().element(&format!("status.menu.{key}")).unwrap_or_else(|| panic!("{size:?}: no row for {label}")).rect;
            if short {
                assert!(row.top() >= title.bottom() - 0.5, "{size:?}: {label} at {row:?} starts below the title");
            } else {
                assert!(screen.contains_rect(row), "{size:?}: {label} at {row:?}");
            }
        }
        if short {
            let first = w.state().element("status.menu.page_number").unwrap().rect;
            assert!(screen.contains_rect(first), "{size:?}: the first row is in view");
        }
    }
}

/// Clearing Zoom Slider hides the minus button, the slider and the plus button, and ticking it shows them again.
#[test]
fn clearing_zoom_slider_hides_the_slider_and_ticking_it_shows_it_again() {
    let mut w = drawing_window(SIZE);
    let parts = ["status.zoom_out", "status.zoom_slider", "status.zoom_in"];
    assert!(parts.iter().all(|p| drawn(&w, p)));
    open_menu(&mut w);
    choose(&mut w, "zoom_slider");
    assert!(!ticked(&w, "Zoom Slider"));
    for part in parts {
        assert!(!drawn(&w, part), "{part} is hidden with Zoom Slider cleared");
    }
    assert!(drawn(&w, "status.zoom_percent") && drawn(&w, "status.fit"), "the other parts stay");
    choose(&mut w, "zoom_slider");
    assert!(ticked(&w, "Zoom Slider"));
    for part in parts {
        assert!(drawn(&w, part), "{part} is back with Zoom Slider ticked");
    }
}

/// A click on an item turns its mark and its part and leaves the menu open, for Pan & Zoom Window both
/// ways; Escape closes the menu, and so does a click outside it.
#[test]
fn the_menu_stays_open_after_a_choice_until_escape_or_a_click_outside() {
    let mut w = drawing_window(SIZE);
    open_menu(&mut w);
    choose(&mut w, "pan_zoom_window");
    assert!(drawn(&w, "status.menu.pan_zoom_window"), "the menu is still open");
    assert!(ticked(&w, "Pan & Zoom Window"), "the item is ticked");
    assert!(drawn(&w, "status.pan_zoom"), "and the button is drawn at once");
    choose(&mut w, "pan_zoom_window");
    assert!(drawn(&w, "status.menu.pan_zoom_window"), "still open");
    assert!(!ticked(&w, "Pan & Zoom Window") && !drawn(&w, "status.pan_zoom"), "cleared: the button is gone");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(!drawn(&w, "status.menu.pan_zoom_window"), "Escape closes the menu");
    open_menu(&mut w);
    let canvas = w.state().element("canvas").unwrap().rect;
    click(&mut w, canvas.left_top() + egui::vec2(60.0, 60.0));
    w.rest();
    assert!(!drawn(&w, "status.menu.page_number"), "a click outside closes it");
    assert_eq!(w.state().ui_panics(), 0);
}

/// V14 (the owner's ruling): Permissions and Upload Status are live and ticked on a first run; a click clears or ticks
/// the one clicked, and the bar's parts stay as they were, for DiaCraft has nothing to show for either.
#[test]
fn permissions_and_upload_status_are_ticked_and_cleared_and_show_nothing_on_the_bar() {
    let mut w = drawing_window(SIZE);
    let parts = bar_parts(&w);
    open_menu(&mut w);
    for (item, label) in [("permissions", "Permissions"), ("upload_status", "Upload Status")] {
        assert!(w.state().element(&format!("status.menu.{item}")).unwrap().enabled, "{label} is live");
        assert!(ticked(&w, label), "{label} is ticked on a first run");
        choose(&mut w, item);
        assert!(!ticked(&w, label), "{label} cleared");
        assert_eq!(bar_parts(&w), parts, "{label} cleared: nothing on the bar changes");
        choose(&mut w, item);
        assert!(ticked(&w, label), "{label} ticked again");
        assert_eq!(bar_parts(&w), parts, "{label} ticked: nothing on the bar changes");
    }
}

/// Each item that has a part on the bar whatever is selected hides its own part and no other.
#[test]
fn each_item_hides_its_own_part() {
    let mut w = drawing_window(SIZE);
    // Clear on a first run, so ticked first, to show that each item has a part of its own.
    run_command(&mut w, "window.statusBar", json!({"item": "pan_zoom_window", "shown": true}));
    let parts: [(&str, &[&str]); 9] = [
        ("page_number", &["status.page"]),
        ("language", &["status.language"]),
        ("macro_recording", &["status.macro"]),
        ("view_shortcuts", &["status.presentation"]),
        ("zoom", &["status.zoom_percent"]),
        ("zoom_slider", &["status.zoom_out", "status.zoom_slider", "status.zoom_in"]),
        ("zoom_to_fit", &["status.fit"]),
        ("pan_zoom_window", &["status.pan_zoom"]),
        ("switch_windows", &["status.switch_windows"]),
    ];
    let all: Vec<&str> = parts.iter().flat_map(|(_, p)| p.iter().copied()).collect();
    for (item, own) in parts {
        run_command(&mut w, "window.statusBar", json!({"item": item, "shown": false}));
        for part in &all {
            assert_eq!(drawn(&w, part), !own.contains(part), "{item} cleared: {part}");
        }
        run_command(&mut w, "window.statusBar", json!({"item": item, "shown": true}));
        assert!(all.iter().all(|p| drawn(&w, p)), "{item} ticked again");
    }
}

/// R4 under R15: Width, Height and Angle are three items; clearing one takes its words out of the size the bar gives, and clearing all three takes the size away.
#[test]
fn width_height_and_angle_are_three_items() {
    let mut w = edit_window(SIZE);
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    let words = |w: &Window| size_text(w);
    let before = words(&w).unwrap_or_else(|| panic!("one shape selected: its size is on the bar ({:?})", w.state().selection_summary()));
    assert!(before.contains("Width:") && before.contains("Height:") && before.contains("Angle:"), "{before}");
    run_command(&mut w, "window.statusBar", json!({"item": "height", "shown": false}));
    let after = words(&w).expect("Width and Angle stay");
    assert!(after.contains("Width:") && !after.contains("Height:") && after.contains("Angle:"), "{after}");
    run_command(&mut w, "window.statusBar", json!({"item": "width", "shown": false}));
    run_command(&mut w, "window.statusBar", json!({"item": "angle", "shown": false}));
    assert!(!drawn(&w, "status.selection"), "nothing of the size is left to show");
    for item in ["width", "height", "angle"] {
        run_command(&mut w, "window.statusBar", json!({"item": item}));
    }
    assert_eq!(words(&w).as_deref(), Some(before.as_str()), "without `shown` each is turned back on");
}

/// The choice is one of the person's settings: kept in `config.toml` of the settings folder when the window closes, and a new window on that folder shows the bar as it was left.
#[test]
fn the_choice_survives_a_restart_of_the_window() {
    let dir = TempDir::new("status-menu");
    {
        let mut w = window_on(dir.path());
        assert!(drawn(&w, "status.language"));
        open_menu(&mut w);
        choose(&mut w, "language");
        assert!(!drawn(&w, "status.language"), "Language cleared hides the language");
        choose(&mut w, "permissions");
        w.state_mut().on_exit();
    }
    let text = std::fs::read_to_string(dir.file("config.toml")).expect("the settings were saved");
    assert!(text.contains("[interface.status_bar]") && text.contains("language = false") && text.contains("permissions = false"), "{text}");
    let mut w = window_on(dir.path());
    assert!(!drawn(&w, "status.language"), "the next window keeps it hidden");
    open_menu(&mut w);
    assert!(!ticked(&w, "Language") && !ticked(&w, "Permissions"));
    assert!(ticked(&w, "Page Number") && ticked(&w, "Upload Status") && ticked(&w, "Zoom Slider"), "and the others as they were");
}

/// The choice changes nothing in the drawing: no revision, no undo step, no unsaved mark, by the menu or by the command.
#[test]
fn a_choice_is_no_undo_step_and_no_unsaved_mark() {
    let mut w = drawing_window(SIZE);
    let before = drawing_marks(&w);
    open_menu(&mut w);
    choose(&mut w, "zoom");
    assert!(!drawn(&w, "status.zoom_percent"));
    run_command(&mut w, "window.statusBar", json!({"item": "Zoom", "shown": true}));
    assert!(drawn(&w, "status.zoom_percent"), "the command takes the item's name as the menu shows it too");
    assert_eq!(drawing_marks(&w), before, "a setting of the window is no step of the drawing");
}

/// `window.statusBar` refuses a name that is no item of the menu, and changes nothing.
#[test]
fn the_command_refuses_a_name_that_is_no_item() {
    let mut w = drawing_window(SIZE);
    let before = state_items(&w);
    for item in ["ruler", "Width and Height", ""] {
        assert!(w.state_mut().execute("window.statusBar", &json!({"item": item, "shown": true})).is_err(), "{item}");
    }
    assert!(w.state_mut().execute("window.statusBar", &json!({"item": "zoom", "shown": "no"})).is_err(), "`shown` is true or false");
    assert!(w.state_mut().execute("window.statusBar", &json!({})).is_err(), "`item` is needed");
    w.rest();
    assert_eq!(state_items(&w), before);
}

/// The bar's fit button is named Zoom to Fit, and a press fits the page to the window.
#[test]
fn the_fit_button_is_named_zoom_to_fit_and_fits_the_page() {
    let mut w = drawing_window(SIZE);
    run_command(&mut w, "view.zoom", json!({"percent": 400}));
    w.get_by_role_and_label(Role::Button, "Zoom to Fit").click();
    w.step();
    w.step();
    let area = w.state().element("canvas").unwrap().rect;
    assert!(area.contains_rect(w.state().canvas_report().page.unwrap()));
}

/// Clicks the control the window notes as `name`, then lets the window rest.
fn press_bar(w: &mut Window, name: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, at);
    w.rest();
}

/// The names of the status bar's controls that stand at or right of the left edge of the control `from`, left to right.
fn from_the_left_edge_of(w: &Window, from: &str) -> Vec<String> {
    let left = w.state().element(from).unwrap_or_else(|| panic!("{from} is not drawn")).rect.left();
    let mut found: Vec<(f32, String)> =
        elements_named(w, "status.").into_iter().filter(|(_, r, _)| r.left() >= left - 0.5).map(|(n, r, _)| (r.left(), n)).collect();
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found.into_iter().map(|(_, n)| n).collect()
}

/// The words the last frame painted where the bar's language text is.
fn bar_language(w: &Window) -> String {
    let rect = w.state().element("status.language").expect("the language is drawn").rect;
    w.output()
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(t) if (t.pos.x - rect.left()).abs() < 1.0 && rect.y_range().contains(t.pos.y + t.galley.size().y * 0.5) => {
                Some(t.galley.text().to_owned())
            }
            _ => None,
        })
        .unwrap_or_default()
}

/// The value of the menu's Language item, as the window's state gives it.
fn language_value(w: &Window) -> Value {
    let items = w.state().window_state()["statusBar"].as_array().cloned().unwrap_or_default();
    items.into_iter().find(|i| i["item"] == "language").map_or(Value::Null, |i| i["value"].clone())
}

/// The bar and the menu's Language value name `name`.
fn assert_language(w: &Window, name: &str) {
    assert_eq!(bar_language(w), name, "the bar's text");
    assert_eq!(language_value(w), json!(name), "the menu item's value");
}

/// Every text the last frame painted that holds `part`.
fn painted_with(w: &Window, part: &str) -> bool {
    w.output().shapes.iter().any(|clipped| matches!(&clipped.shape, egui::Shape::Text(t) if t.galley.text().contains(part)))
}

/// On a first run the bar's right end reads, left to right, Zoom to Fit, Switch Windows, Presentation Mode,
/// Zoom Out, the slider, Zoom In and the percentage, with no other view button; View Shortcuts cleared takes Presentation Mode away and leaves Switch Windows,
/// and Switch Windows cleared takes its button away.
#[test]
fn the_right_end_is_switch_windows_presentation_mode_the_zoom_controls_and_no_other_view_button() {
    let mut w = drawing_window(SIZE);
    let right_end = [
        "status.fit",
        "status.switch_windows",
        "status.presentation",
        "status.zoom_out",
        "status.zoom_slider",
        "status.zoom_in",
        "status.zoom_percent",
    ];
    assert_eq!(from_the_left_edge_of(&w, "status.fit"), right_end);
    assert!(!drawn(&w, "status.view1") && !drawn(&w, "status.view2"), "the two unnamed view buttons are gone");
    assert!(!drawn(&w, "status.pan_zoom"), "Pan & Zoom Window is clear on a first run");
    for name in ["status.switch_windows", "status.presentation"] {
        assert!(w.state().element(name).unwrap().enabled, "{name} works");
    }
    run_command(&mut w, "window.statusBar", json!({"item": "view_shortcuts", "shown": false}));
    assert!(!drawn(&w, "status.presentation"), "View Shortcuts is Presentation Mode");
    assert!(drawn(&w, "status.switch_windows"), "Switch Windows stays");
    run_command(&mut w, "window.statusBar", json!({"item": "switch_windows", "shown": false}));
    assert!(!drawn(&w, "status.switch_windows"));
    run_command(&mut w, "window.statusBar", json!({"item": "view_shortcuts", "shown": true}));
    assert!(drawn(&w, "status.presentation") && !drawn(&w, "status.switch_windows"));
}

/// With Pan & Zoom Window ticked in a wide window, the bar's right group reads, left to right, Zoom to Fit, Pan &
/// Zoom Window, Switch Windows, Presentation Mode, Zoom Out, the slider, Zoom In and the percentage.
#[test]
fn zoom_to_fit_stands_first_and_pan_and_zoom_next_in_the_right_group() {
    let mut w = drawing_window(SIZE);
    open_menu(&mut w);
    choose(&mut w, "pan_zoom_window");
    key(&mut w, Key::Escape, Modifiers::NONE);
    let right_end = [
        "status.fit",
        "status.pan_zoom",
        "status.switch_windows",
        "status.presentation",
        "status.zoom_out",
        "status.zoom_slider",
        "status.zoom_in",
        "status.zoom_percent",
    ];
    assert_eq!(from_the_left_edge_of(&w, "status.fit"), right_end);
}

/// The Switch Windows button opens a menu holding the one drawing window, marked; Escape closes it and
/// changes nothing else; choosing the window closes it too and does nothing more.
#[test]
fn the_switch_windows_button_opens_a_menu_with_the_drawing_window_marked() {
    let mut w = edit_window(SIZE);
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    let before = (drawing_marks(&w), w.state().selection().to_vec());
    let name = w.state().display_name();
    press_bar(&mut w, "status.switch_windows");
    let entries: Vec<String> = elements_named(&w, "status.switch_windows.").into_iter().map(|(n, ..)| n).collect();
    assert_eq!(entries, ["status.switch_windows.window"], "the one window of the program");
    let entry = w.get_by_role_and_label(Role::CheckBox, &name);
    assert_eq!(entry.accesskit_node().toggled(), Some(Toggled::True), "the active window is marked");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(!drawn(&w, "status.switch_windows.window"), "Escape closes the menu");
    assert_eq!((drawing_marks(&w), w.state().selection().to_vec()), before, "and nothing else changed");
    press_bar(&mut w, "status.switch_windows");
    press_bar(&mut w, "status.switch_windows.window");
    assert!(!drawn(&w, "status.switch_windows.window"), "choosing the window closes the menu");
    assert_eq!((drawing_marks(&w), w.state().selection().to_vec()), before);
    assert_eq!(w.state().ui_panics(), 0);
}

/// On a first run the menu's Pan & Zoom Window item is clear and live, and the bar has no button; ticked, the button is
/// drawn left of Switch Windows, and a click opens the Pan & Zoom pane and a second one closes it, with no undo step and no unsaved mark.
#[test]
fn the_pan_and_zoom_button_is_off_at_first_and_opens_and_closes_the_pane_once_ticked() {
    let mut w = drawing_window(SIZE);
    let before = drawing_marks(&w);
    assert!(!drawn(&w, "status.pan_zoom"), "no button on a first run");
    open_menu(&mut w);
    assert!(w.state().element("status.menu.pan_zoom_window").unwrap().enabled, "the item is live");
    assert!(!ticked(&w, "Pan & Zoom Window"), "and clear");
    choose(&mut w, "pan_zoom_window");
    key(&mut w, Key::Escape, Modifiers::NONE);
    let button = w.state().element("status.pan_zoom").expect("ticked: the button is drawn").clone();
    let switch = w.state().element("status.switch_windows").unwrap().rect;
    assert!(button.enabled && button.rect.right() <= switch.left() + 0.5, "left of Switch Windows: {:?} {switch:?}", button.rect);
    assert!(!drawn(&w, "pane.pan_zoom"));
    press_bar(&mut w, "status.pan_zoom");
    assert!(drawn(&w, "pane.pan_zoom"), "a click opens the pane");
    press_bar(&mut w, "status.pan_zoom");
    assert!(!drawn(&w, "pane.pan_zoom"), "and a second one closes it");
    assert_eq!(drawing_marks(&w), before, "no undo step and no unsaved mark either way");
}

/// A window like [`edit_window`]'s on a drawing whose DocumentSheet says it is in the language `tag`, as a file may say it: no command writes `DocLangID`.
fn window_on_a_drawing_in(tag: &str) -> Window {
    let mut session = diacraft_testkit::fixtures::landscape_session();
    session
        .edit("test: the drawing's language", |doc| {
            let held = Cell::constant(Held::from_text(tag));
            std::sync::Arc::make_mut(&mut doc.sheet).set_cell(&CellAddr::direct("DocLangID"), held).unwrap();
            Ok(())
        })
        .unwrap();
    let mut w = fast_window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), SIZE);
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    w
}

/// The bar and the Language item name the drawing's language, then the selected
/// shape's, and a click on the text opens nothing: its tip says the Language dialog comes later.
#[test]
fn the_language_is_the_drawings_until_a_shape_is_selected() {
    assert_language(&edit_window(SIZE), "English (United States)");
    let mut w = window_on_a_drawing_in("de-DE");
    assert_language(&w, "German (Germany)");
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    let id = shape_ids(&w)[0];
    run_command(&mut w, "shape.set_text", json!({"id": id, "text": "Bonjour"}));
    run_command(&mut w, "text.format", json!({"ids": [id], "language": "fr-FR"}));
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    assert_language(&w, "French (France)");
    run_command(&mut w, "edit.select", json!({"ids": []}));
    assert_language(&w, "German (Germany)");
    assert!(w.state().element("status.language").unwrap().enabled, "drawn as live text, not greyed");
    // The pointer rests on the text first: a click would keep the tip away until the pointer moved again.
    let at = w.state().element("status.language").unwrap().rect.center();
    for _ in 0..120 {
        move_to(&mut w, at);
    }
    assert!(painted_with(&w, "comes later"), "the tip says the dialog comes later");
    let state = w.state().window_state();
    press_bar(&mut w, "status.language");
    assert_eq!(w.state().window_state(), state, "a click opens no dialog and changes nothing");
}

/// While a shape's text is edited, the bar names the language of the run at the caret.
#[test]
fn while_text_is_edited_the_language_is_the_run_at_the_caret() {
    let mut w = edit_window(SIZE);
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    let id = shape_ids(&w)[0];
    run_command(&mut w, "shape.set_text", json!({"id": id, "text": "one two six"}));
    run_command(&mut w, "text.format", json!({"ids": [id], "start": 4, "end": 7, "language": "de-DE"}));
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    assert_language(&w, "English (United States)");
    run_command(&mut w, "window.editText", json!({"id": id}));
    key(&mut w, Key::Home, Modifiers::COMMAND);
    for _ in 0..5 {
        key(&mut w, Key::ArrowRight, Modifiers::NONE);
    }
    assert_eq!(w.state().edited_text_selection(), Some((5, 5)), "the caret stands in the German word");
    assert_language(&w, "German (Germany)");
    key(&mut w, Key::End, Modifiers::COMMAND);
    assert_language(&w, "English (United States)");
    key(&mut w, Key::Escape, Modifiers::NONE);
}

/// V17 (the owner's ruling): a run in no language (`x-none`, `zxx`) reads the drawing's language, with its shape
/// selected and with its text selected in the editor.
#[test]
fn text_in_no_language_reads_the_drawings_language() {
    let mut w = window_on_a_drawing_in("de-DE");
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    let id = shape_ids(&w)[0];
    run_command(&mut w, "shape.set_text", json!({"id": id, "text": "abc"}));
    for language in ["x-none", "zxx"] {
        run_command(&mut w, "text.format", json!({"ids": [id], "language": language}));
        run_command(&mut w, "edit.select", json!({"ids": [id]}));
        assert_language(&w, "German (Germany)");
        run_command(&mut w, "window.editText", json!({"id": id}));
        key(&mut w, Key::A, Modifiers::COMMAND);
        assert_language(&w, "German (Germany)");
        key(&mut w, Key::Escape, Modifiers::NONE);
    }
}

/// A straight line from (1, 1) to (3, 2) in reads Length and Angle between the page number and the language,
/// with no Width and no Height; a rectangle reads Width, Height and Angle, with no Length, and turned to 90 degrees it reads Angle 90 deg; the menu's Length item
/// shows the line's length, and clearing it takes Length off the bar with nothing in its place.
#[test]
fn a_line_selected_reads_its_length_and_angle_in_place_of_width_and_height() {
    let mut w = edit_window(SIZE);
    run_command(&mut w, "shape.draw", json!({"page": 1, "tool": "line", "points": [[1.0, 1.0], [3.0, 2.0]]}));
    run_command(&mut w, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[4.0, 4.0], [5.5625, 5.078]]}));
    let ids = shape_ids(&w);
    let (line, rectangle) = (ids[0], ids[1]);
    let of_the_line = "Length: 2.236 in   Angle: 26.57 deg";
    run_command(&mut w, "edit.select", json!({"ids": [line]}));
    assert_eq!(size_text(&w).as_deref(), Some(of_the_line));
    let left = |w: &Window, name: &str| w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.left();
    assert!(left(&w, "status.page") < left(&w, "status.selection") && left(&w, "status.selection") < left(&w, "status.language"));

    run_command(&mut w, "edit.select", json!({"ids": [rectangle]}));
    assert_eq!(size_text(&w).as_deref(), Some("Width: 1.563 in   Height: 1.078 in   Angle: 0 deg"));
    run_command(&mut w, "shape.rotate", json!({"ids": [rectangle], "by": 90}));
    assert_eq!(size_text(&w).as_deref(), Some("Width: 1.563 in   Height: 1.078 in   Angle: 90 deg"));
    open_menu(&mut w);
    assert_eq!(menu_value(&w, "Length"), None, "a rectangle has no length");
    key(&mut w, Key::Escape, Modifiers::NONE);

    run_command(&mut w, "edit.select", json!({"ids": [line]}));
    open_menu(&mut w);
    assert_eq!(menu_value(&w, "Length").as_deref(), Some("2.236 in"));
    choose(&mut w, "length");
    assert!(!ticked(&w, "Length"), "cleared, the menu still open");
    assert_eq!(size_text(&w).as_deref(), Some("Angle: 26.57 deg"), "no Length, and no Width or Height in its place");
    choose(&mut w, "length");
    assert_eq!(size_text(&w).as_deref(), Some(of_the_line), "Length is back, before Angle");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Pictures of the bar and its menu, written to the folder `STATUS_MENU_DUMP` names, for a person to look at: at 100% and 125% in each theme, in a wide and a
/// narrow window, the menu open, the bar with Zoom Slider, Language and Height cleared and one shape selected, its buttons, and the menu with a line selected.
/// Not a test of anything.
#[test]
#[ignore = "writes pictures of the status bar and its menu to STATUS_MENU_DUMP, for a person to look at"]
fn a_look_at_the_status_menu() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("STATUS_MENU_DUMP").expect("STATUS_MENU_DUMP names the folder to write to"));
    for (ppp, scale) in [(1.0_f32, "100"), (1.25, "125")] {
        for theme in ["light", "dark"] {
            for (size, width) in [(SIZE, "wide"), ([640.0, 420.0], "narrow")] {
                let textures = Textures::default();
                let session = diacraft_testkit::fixtures::landscape_session();
                let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer());
                let mut w = egui_kittest::Harness::builder()
                    .with_size(size)
                    .with_pixels_per_point(ppp)
                    .with_step_dt(1.0 / 60.0)
                    .renderer(textures.clone())
                    .build_eframe(|_| {
                        app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline())
                    });
                w.rest();
                run_command(&mut w, "window.theme", json!({ "theme": theme }));
                run_command(&mut w, "view.zoom", json!({"percent": 100}));
                let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{scale}-{theme}-{width}-{name}.png")), paint(w, &textures));
                let canvas = w.state().element("canvas").unwrap().rect;
                let at = pos2(size[0] * 0.6, canvas.bottom() + (size[1] - canvas.bottom()) / 2.0 + 6.0);
                right_click(&mut w, at);
                shot(&w, "menu");
                // A short window scrolls the menu: the item clicked is one near its top, and the others are cleared by command.
                choose(&mut w, "language");
                key(&mut w, Key::Escape, Modifiers::NONE);
                run_command(&mut w, "window.statusBar", json!({"item": "zoom_slider", "shown": false}));
                run_command(&mut w, "window.statusBar", json!({"item": "height", "shown": false}));
                if width == "wide" {
                    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
                }
                shot(&w, "cleared");
                right_click(&mut w, at);
                shot(&w, "menu-cleared");
                key(&mut w, Key::Escape, Modifiers::NONE);
                run_command(&mut w, "window.statusBar", json!({"item": "pan_zoom_window", "shown": true}));
                run_command(&mut w, "window.statusBar", json!({"item": "language", "shown": true}));
                if width == "wide" {
                    let id = shape_ids(&w)[0];
                    run_command(&mut w, "shape.set_text", json!({"id": id, "text": "Hallo"}));
                    run_command(&mut w, "text.format", json!({"ids": [id], "language": "de-DE"}));
                    run_command(&mut w, "edit.select", json!({"ids": [id]}));
                }
                shot(&w, "buttons");
                if width == "wide" {
                    press_bar(&mut w, "status.switch_windows");
                    shot(&w, "switch-windows");
                    key(&mut w, Key::Escape, Modifiers::NONE);
                    press_bar(&mut w, "status.pan_zoom");
                    shot(&w, "pan-zoom-open");
                    press_bar(&mut w, "status.pan_zoom");
                    run_command(&mut w, "shape.draw", json!({"page": 1, "tool": "line", "points": [[1.0, 1.0], [3.0, 2.0]]}));
                    let line = *shape_ids(&w).last().unwrap();
                    run_command(&mut w, "edit.select", json!({"ids": [line]}));
                    right_click(&mut w, at);
                    shot(&w, "length-menu");
                    key(&mut w, Key::Escape, Modifiers::NONE);
                }
            }
        }
    }
}
