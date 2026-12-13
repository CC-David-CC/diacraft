//! Allow Themes and Remove Theme in the window: the two items at the foot
//! of the Quick Styles menu. Allow Themes is ticked while no shape selected holds a theme lock, and its press sends `shape.allow_themes` the other way. Remove Theme sends
//! `shape.remove_theme` and is greyed where no shape selected has a theme it can lose. The pointer is given to egui as a person's would be, and what is checked is the
//! document the engine's commands changed and what the controls show of it.

use diacraft_doc::{CellAddr, Owner, Resolver, SheetRef};
use diacraft_engine::formatting::look_of;
use egui::accesskit::Toggled;
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::{Value, json};

use crate::editing::edit_window;
use crate::support::{Rest, Window, click, run_command};

const LOCKS: [&str; 6] = ["LockThemeColors", "LockThemeEffects", "LockThemeConnectors", "LockThemeFonts", "LockThemeIndex", "LockVariation"];
const REMOVED: [&str; 8] = [
    "ColorSchemeIndex",
    "ConnectorSchemeIndex",
    "EffectSchemeIndex",
    "EmbellishmentIndex",
    "FontSchemeIndex",
    "ThemeIndex",
    "VariationColorIndex",
    "VariationStyleIndex",
];
const BOXES: [&str; 5] = ["theme_colors", "theme_effects", "theme_connectors", "theme_fonts", "theme_index"];
const GALLERY: &str = "ribbon.Home.ShapeStylesGallery";

fn page_id(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().id
}

fn drop_shape(w: &mut Window, x: f64, y: f64) -> u32 {
    let page = page_id(w);
    let made = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": x, "y": y})).unwrap();
    w.rest();
    made["id"].as_u64().unwrap() as u32
}

fn is_enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

fn drawn(w: &Window, name: &str) -> bool {
    w.state().element(name).is_some()
}

fn click_on(w: &mut Window, name: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, at);
    w.rest();
}

fn toggled(w: &Window, label: &str) -> Option<Toggled> {
    w.get_by_label(label).accesskit_node().toggled()
}

/// Opens the Quick Styles menu unless it is open.
fn open_menu(w: &mut Window) {
    if !drawn(w, "menu.AllowThemes") {
        click_on(w, GALLERY);
    }
    assert!(drawn(w, "menu.AllowThemes"), "the menu holds Allow Themes");
}

fn undo_len(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn next_undo(w: &Window) -> Option<String> {
    w.state().session().history().and_then(|h| h.next_undo_label()).map(str::to_owned)
}

/// The value a cell resolves to on a shape of the page, 0 where nothing holds it.
fn cell(w: &Window, id: u32, name: &str) -> f64 {
    let d = w.state().session().document().unwrap();
    let sheet = SheetRef::Shape(d.find_shape(Owner::Page(page_id(w)), id).unwrap());
    Resolver::new(d).resolve(&sheet, &CellAddr::direct(name)).and_then(|f| f.value.cell?.value.as_ref()?.number()).unwrap_or(0.0)
}

fn holds(w: &Window, id: u32, name: &str) -> bool {
    let d = w.state().session().document().unwrap();
    d.shape(&d.find_shape(Owner::Page(page_id(w)), id).unwrap()).unwrap().sheet.cell(name).is_some()
}

fn colours(w: &Window, id: u32) -> String {
    let look = look_of(w.state().session().document().unwrap(), page_id(w), &[id]).unwrap().remove(0);
    format!("{:?} {:?}", look.fill, look.line)
}

/// A new drawing on the Home tab, wide and tall enough for the menu in full, with Tidepool on its page and two rectangles; the first is selected.
fn themed_window() -> (Window, u32, u32) {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "window.tab", json!({"tab": "Home"}));
    let p1 = drop_shape(&mut w, 3.0, 4.0);
    let p2 = drop_shape(&mut w, 6.0, 4.0);
    run_command(&mut w, "theme.apply", json!({"theme": "tidepool"}));
    w.state_mut().select(&[p1]);
    w.rest();
    (w, p1, p2)
}

/// Through the window: the item is ticked for a shape that follows the theme, a click clears it (one step, "Allow Themes", the five boxes of Protection ticked, the shape
/// drawn as before), and another theme then changes the other shape and not this one.
#[test]
fn the_menu_shows_allow_themes_ticked_and_a_click_clears_it_and_keeps_the_shape_as_it_is() {
    let (mut w, p1, p2) = themed_window();
    open_menu(&mut w);
    assert!(is_enabled(&w, "menu.AllowThemes"), "a shape is selected");
    assert_eq!(toggled(&w, "Allow Themes"), Some(Toggled::True), "ticked: the shape follows the theme");
    assert!(is_enabled(&w, "menu.RemoveTheme"), "the shape has a theme it can lose");
    let (steps, shown) = (undo_len(&w), colours(&w, p1));

    click_on(&mut w, "menu.AllowThemes");
    assert_eq!(undo_len(&w), steps + 1, "one undo step");
    assert_eq!(next_undo(&w).as_deref(), Some("Allow Themes"));
    for lock in LOCKS {
        assert_eq!(cell(&w, p1, lock), 1.0, "{lock}");
    }
    assert!(!holds(&w, p2, "LockThemeColors"), "the other shape is not touched");
    assert_eq!(colours(&w, p1), shown, "the shape looks as it did");

    open_menu(&mut w);
    assert_eq!(toggled(&w, "Allow Themes"), Some(Toggled::False), "cleared now");
    assert!(is_enabled(&w, "menu.AllowThemes"), "and it can be ticked again");
    assert!(!is_enabled(&w, "menu.RemoveTheme"), "a shape whose Allow Themes is cleared keeps its theme");

    // Developer, Protection: the five theme boxes read ticked.
    run_command(&mut w, "window.protection", json!({}));
    w.rest();
    let dialog = w.state().window_state()["protection"].clone();
    for word in BOXES {
        assert_eq!(dialog["locks"][word], Value::Bool(true), "{word}");
    }
    run_command(&mut w, "window.protection", json!({"close": true}));

    // Another theme changes P2 and not P1.
    let other = colours(&w, p2);
    run_command(&mut w, "theme.apply", json!({"theme": "fernwood"}));
    assert_eq!(colours(&w, p1), shown, "P1 does not change with the theme");
    assert_ne!(colours(&w, p2), other, "P2 does");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Clicking it while cleared ticks it again: the shape follows the page's theme.
#[test]
fn a_second_click_ticks_it_again_and_the_shape_follows_the_page() {
    let (mut w, p1, p2) = themed_window();
    open_menu(&mut w);
    click_on(&mut w, "menu.AllowThemes");
    run_command(&mut w, "theme.apply", json!({"theme": "fernwood"}));
    assert_ne!(colours(&w, p1), colours(&w, p2), "P1 is pinned to the first theme");
    let steps = undo_len(&w);
    open_menu(&mut w);
    assert_eq!(toggled(&w, "Allow Themes"), Some(Toggled::False));
    click_on(&mut w, "menu.AllowThemes");
    assert_eq!(undo_len(&w), steps + 1);
    assert_eq!(next_undo(&w).as_deref(), Some("Allow Themes"));
    assert_eq!(colours(&w, p1), colours(&w, p2), "P1 follows the page again");
    for lock in LOCKS {
        assert!(!holds(&w, p1, lock), "{lock} is taken away");
    }
    open_menu(&mut w);
    assert_eq!(toggled(&w, "Allow Themes"), Some(Toggled::True));
    assert!(is_enabled(&w, "menu.RemoveTheme"), "the shape follows the theme again, so it can be removed");
}

/// The window command takes `allow` or, without it, the other state; with nothing selected it is refused in words and the item is greyed.
#[test]
fn the_window_command_takes_allow_or_the_other_state_and_waits_for_a_selection() {
    let (mut w, p1, _) = themed_window();
    assert!(w.state().command_enabled("format.allowThemes").is_ok());
    run_command(&mut w, "format.allowThemes", json!({}));
    assert_eq!(cell(&w, p1, "LockThemeColors"), 1.0, "the press clears it");
    let steps = undo_len(&w);
    run_command(&mut w, "format.allowThemes", json!({"allow": false}));
    assert_eq!(undo_len(&w), steps, "clearing a cleared shape again is no step");
    run_command(&mut w, "format.allowThemes", json!({}));
    assert_eq!(cell(&w, p1, "LockThemeColors"), 0.0, "the press ticks it");
    assert_eq!(undo_len(&w), steps + 1);
    run_command(&mut w, "edit.select", json!({"ids": []}));
    let why = w.state().command_enabled("format.allowThemes").unwrap_err();
    assert!(why.contains("nothing is selected"), "{why}");
    let refused = w.state_mut().execute("format.allowThemes", &json!({})).unwrap_err().to_string();
    assert!(refused.contains("nothing is selected"), "{refused}");
    assert!(!is_enabled(&w, GALLERY), "the Quick Styles control, which holds the item, is greyed with nothing selected");
}

/// A shape locked against formatting is passed over; with every shape named such a one the press is refused.
#[test]
fn a_shape_locked_against_formatting_is_passed_over() {
    let (mut w, p1, _) = themed_window();
    let page = page_id(&w);
    w.state_mut().execute("shape.protect", &json!({"ids": [p1], "page": page, "locks": {"format": true}})).unwrap();
    w.rest();
    let steps = undo_len(&w);
    let refused = w.state_mut().execute("format.allowThemes", &json!({})).unwrap_err().to_string();
    assert!(refused.contains("locked against formatting"), "{refused}");
    assert_eq!(undo_len(&w), steps, "nothing was changed");
}

/// Remove Theme through the window: a click takes the theme off the shape selected in one step "Remove Theme", the shape goes to the look of no theme and the other keeps its own;
/// the item then greys itself while Allow Themes stays ticked, and a theme chosen later brings the shape back.
#[test]
fn remove_theme_takes_the_theme_off_the_shape_selected_and_greys_itself() {
    let (mut w, p1, p2) = themed_window();
    let (teal, other, steps) = (colours(&w, p1), colours(&w, p2), undo_len(&w));
    open_menu(&mut w);
    click_on(&mut w, "menu.RemoveTheme");
    assert_eq!(undo_len(&w), steps + 1, "one undo step");
    assert_eq!(next_undo(&w).as_deref(), Some("Remove Theme"));
    for name in REMOVED {
        assert!(holds(&w, p1, name) && cell(&w, p1, name) == 0.0, "{name}");
        assert!(!holds(&w, p2, name), "{name}: the other shape is not touched");
    }
    assert_ne!(colours(&w, p1), teal, "the shape lost the theme's colours");
    assert_eq!(colours(&w, p2), other);
    open_menu(&mut w);
    assert!(!is_enabled(&w, "menu.RemoveTheme"), "there is no theme left to remove");
    assert_eq!(toggled(&w, "Allow Themes"), Some(Toggled::True), "and Allow Themes stays ticked");
    run_command(&mut w, "theme.apply", json!({"theme": "fernwood"}));
    assert_eq!(colours(&w, p1), colours(&w, p2), "a theme brings the shape back");
    for name in REMOVED {
        assert!(!holds(&w, p1, name), "{name}");
    }
    assert_eq!(w.state().ui_panics(), 0);
}

/// The window command acts on the selection and waits for a shape with a theme it can lose, in words.
#[test]
fn the_window_command_of_remove_theme_waits_for_a_themed_shape() {
    let (mut w, p1, _) = themed_window();
    assert!(w.state().command_enabled("format.removeTheme").is_ok());
    run_command(&mut w, "format.removeTheme", json!({}));
    assert_eq!(next_undo(&w).as_deref(), Some("Remove Theme"));
    assert_eq!(cell(&w, p1, "ThemeIndex"), 0.0);
    let why = w.state().command_enabled("format.removeTheme").unwrap_err();
    assert!(why.contains("no theme to remove"), "{why}");
    let steps = undo_len(&w);
    let refused = w.state_mut().execute("format.removeTheme", &json!({})).unwrap_err().to_string();
    assert!(refused.contains("no theme to remove"), "{refused}");
    assert_eq!(undo_len(&w), steps);
    run_command(&mut w, "edit.select", json!({"ids": []}));
    let why = w.state().command_enabled("format.removeTheme").unwrap_err();
    assert!(why.contains("nothing is selected"), "{why}");
}

/// Pictures of the Quick Styles menu with Allow Themes ticked and then cleared, in each theme, written to the folder `ALLOW_THEMES_DUMP` names. Not a test of anything.
#[test]
#[ignore = "writes pictures of the Quick Styles menu to ALLOW_THEMES_DUMP, for a person to look at"]
fn a_look_at_allow_themes() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("ALLOW_THEMES_DUMP").expect("ALLOW_THEMES_DUMP names the folder to write to"));
    for (theme, width) in [("light", 1280.0_f32), ("dark", 1280.0)] {
        let textures = Textures::default();
        let mut session = diacraft_engine::Session::new();
        session.execute("file.new", &json!({})).unwrap();
        let app = diacraft_ui_egui::DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
        let mut w: Window = egui_kittest::Harness::builder()
            .with_size([width, 900.0])
            .with_pixels_per_point(1.0)
            .with_step_dt(1.0 / 60.0)
            .renderer(textures.clone())
            .build_eframe(|_| app.with_clock(diacraft_ui_egui::clock::Clock::manual()));
        w.rest();
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        run_command(&mut w, "window.tab", json!({"tab": "Home"}));
        let p1 = drop_shape(&mut w, 3.0, 4.0);
        drop_shape(&mut w, 6.0, 4.0);
        run_command(&mut w, "theme.apply", json!({"theme": "tidepool"}));
        w.state_mut().select(&[p1]);
        w.rest();
        open_menu(&mut w);
        save_png(&dir.join(format!("{theme}-{width}-ticked.png")), paint(&w, &textures));
        click_on(&mut w, "menu.AllowThemes");
        open_menu(&mut w);
        save_png(&dir.join(format!("{theme}-{width}-cleared.png")), paint(&w, &textures));
        assert_eq!(toggled(&w, "Allow Themes"), Some(Toggled::False));
        // Ticked again, then Remove Theme: the item greyed, and the shape on the page beside the one that kept its theme.
        click_on(&mut w, "menu.AllowThemes");
        open_menu(&mut w);
        click_on(&mut w, "menu.RemoveTheme");
        open_menu(&mut w);
        save_png(&dir.join(format!("{theme}-{width}-removed.png")), paint(&w, &textures));
        assert!(!is_enabled(&w, "menu.RemoveTheme"));
    }
}
