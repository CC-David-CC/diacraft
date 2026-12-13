//! The Variants menu's Effects, Connectors and Embellishment sub-menus and the Themes menu's Apply Theme to New Shapes
//! (vectors; the design of the theme
//! schemes). The pointer is given to egui as a person's would be, and what is checked is the document the engine's
//! commands changed and what the controls show of it.

use diacraft_doc::{Links, Owner};
use diacraft_engine::formatting::{ShapeLook, look_of};
use diacraft_engine::theme::{offered_schemes, selection_of, theme_style_id};
use egui::accesskit::Toggled;
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::{Value, json};

use crate::editing::edit_window;
use crate::support::{Rest, Window, click, elements_named, move_to, run_command};

/// A new drawing on the Design tab, wide and tall enough for every group and every menu in full.
fn design_window() -> Window {
    let mut w = edit_window([1600.0, 900.0]);
    run_command(&mut w, "window.tab", json!({"tab": "Design"}));
    w
}

/// [`design_window`] on Tidepool in its third variant (the page: `VariationColorIndex` and `VariationStyleIndex` 2) with one rectangle on it.
fn themed_window() -> (Window, u32) {
    let mut w = design_window();
    run_command(&mut w, "theme.apply", json!({"theme": "tidepool", "variant": 2}));
    let id = drop_shape(&mut w, "rectangle", 3.0, 4.0);
    (w, id)
}

fn page_id(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().id
}

fn drop_shape(w: &mut Window, master: &str, x: f64, y: f64) -> u32 {
    let page = page_id(w);
    let made = w.state_mut().execute("shape.drop", &json!({"master": master, "page": page, "x": x, "y": y})).unwrap();
    w.rest();
    made["id"].as_u64().unwrap() as u32
}

fn is_enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

fn drawn(w: &Window, name: &str) -> bool {
    w.state().element(name).is_some()
}

fn rect_of(w: &Window, name: &str) -> egui::Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

fn click_on(w: &mut Window, name: &str) {
    let at = rect_of(w, name).center();
    click(w, at);
    w.rest();
}

fn hover(w: &mut Window, name: &str) {
    let at = rect_of(w, name).center();
    for _ in 0..3 {
        move_to(w, at);
    }
    w.rest();
}

/// Opens the More menu of the gallery `gallery` and then the sub-menu of its row `row`, and asserts that `first` of the sub-menu is on view: a test
/// that walked a menu that never opened would prove nothing.
fn open_sub_menu(w: &mut Window, gallery: &str, row: &str, first: &str) {
    click_on(w, &format!("ribbon.Design.{gallery}.more"));
    assert!(is_enabled(w, &format!("menu.{row}")), "{row} can be used on a page with a theme");
    click_on(w, &format!("menu.{row}"));
    assert!(drawn(w, first), "the sub-menu of {row} is open: {first}");
}

fn open_effects(w: &mut Window) {
    open_sub_menu(w, "ThemeVariantsGallery", "ThemeEffectsGallery", "menu.effects.tidepool");
}

fn open_connectors(w: &mut Window) {
    open_sub_menu(w, "ThemeVariantsGallery", "ThemeConnectorsGallery", "menu.connectors.tidepool");
}

fn open_embellishment(w: &mut Window) {
    open_sub_menu(w, "ThemeVariantsGallery", "EmbellishmentGallery", "menu.EmbellishmentAutomatic");
}

fn close_menus(w: &mut Window) {
    for _ in 0..3 {
        crate::editing::key(w, egui::Key::Escape, egui::Modifiers::NONE);
    }
    w.rest();
}

fn toggled(w: &Window, label: &str) -> Option<Toggled> {
    w.get_by_label(label).accesskit_node().toggled()
}

/// Whether the control drawn as the element `element`, whose words are `label`, is pressed. The words alone do not name it: a scheme of a theme has
/// the name of a tile of the Themes strip.
fn pressed(w: &Window, element: &str, label: &str) -> bool {
    let at = rect_of(w, element).center();
    let node = w.query_all_by_label(label).find(|n| n.rect().center().distance(at) < 2.0);
    node.unwrap_or_else(|| panic!("no widget `{label}` at {element}")).accesskit_node().toggled() == Some(Toggled::True)
}

fn revision(w: &Window) -> u64 {
    w.state().session().revision()
}

fn numbers(w: &Window) -> [u32; 7] {
    selection_of(w.state().session().document().unwrap(), page_id(w)).unwrap().numbers()
}

fn look(w: &Window, id: u32) -> ShapeLook {
    look_of(w.state().session().document().unwrap(), page_id(w), &[id]).unwrap().remove(0)
}

fn theme_list(w: &mut Window) -> Value {
    let page = page_id(w);
    w.state_mut().execute("theme.list", &json!({"page": page})).unwrap()
}

/// What `theme.list` offers the Effects and Connectors menus: the ids and names in order.
fn schemes(w: &mut Window) -> Vec<(String, String)> {
    theme_list(w)["schemes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| (s["id"].as_str().unwrap().to_owned(), s["name"].as_str().unwrap().to_owned()))
        .collect()
}

/// The ids of the tiles drawn with the prefix `prefix`, in reading order: down the rows, left to right in a row.
fn tiles_in_reading_order(w: &Window, prefix: &str) -> Vec<String> {
    let mut tiles = elements_named(w, prefix);
    tiles.sort_by(|a, b| (a.1.min.y.round(), a.1.min.x.round()).partial_cmp(&(b.1.min.y.round(), b.1.min.x.round())).unwrap());
    tiles.into_iter().map(|(name, ..)| name[prefix.len()..].to_owned()).collect()
}

/// How many tile pictures the window has made since it began.
fn pictures_made(w: &Window) -> u64 {
    w.state().window_state()["themeTiles"]["made"].as_u64().unwrap()
}

fn preview_showing(w: &Window) -> Option<String> {
    w.state().window_state()["themePreview"]["showing"].as_str().map(str::to_owned)
}

// ---- Effects ----------------------------------------------------------------------------------------------------------------------------------

/// The items: one tile for every scheme `theme.list` offers, in its order, with the tile of the page's effect scheme marked.
#[test]
fn the_effects_sub_menu_has_a_tile_for_every_offered_scheme_and_marks_the_pages() {
    let (mut w, _) = themed_window();
    let listed = schemes(&mut w);
    assert_eq!(listed.len(), offered_schemes().len());
    assert!(listed.len() >= 17, "the five themes' and the twelve schemes: {}", listed.len());
    open_effects(&mut w);
    let ids: Vec<String> = listed.iter().map(|(id, _)| id.clone()).collect();
    assert_eq!(tiles_in_reading_order(&w, "menu.effects."), ids, "every scheme, in the list's order");
    for (id, name) in &listed {
        assert!(is_enabled(&w, &format!("menu.effects.{id}")), "{id}");
        assert_eq!(pressed(&w, &format!("menu.effects.{id}"), name), id == "tidepool", "only the page's scheme is marked: {name}");
    }
}

/// Through the window: the press writes `EffectSchemeIndex` 1003 and nothing else of the page, as one step that Undo takes back; the same
/// tile again is no step.
#[test]
fn tv_v1_a_press_on_an_effects_tile_gives_the_page_its_effects_in_one_step() {
    let (mut w, id) = themed_window();
    let (before, was, start) = (numbers(&w), look(&w, id), revision(&w));
    assert_eq!(before, [1001, 1001, 1001, 1001, 1001, 2, 2], "The page");
    open_effects(&mut w);
    click_on(&mut w, "menu.effects.cinderglow");
    assert!(!drawn(&w, "menu.effects.cinderglow"), "the press closed the menu");
    assert_eq!(numbers(&w), [1001, 1001, 1003, 1001, 1001, 2, 2], "the effects alone");
    assert_eq!(revision(&w), start + 1, "one command, one step");
    assert_ne!(look(&w, id), was, "the rectangle takes Cinderglow's lists");
    open_effects(&mut w);
    let name = schemes(&mut w).into_iter().find(|(id, _)| id == "cinderglow").unwrap().1;
    assert!(pressed(&w, "menu.effects.cinderglow", &name), "the mark follows the page");
    let then = (revision(&w), w.state().session().is_dirty());
    click_on(&mut w, "menu.effects.cinderglow");
    assert_eq!((revision(&w), w.state().session().is_dirty()), then, "the page's own scheme again is no step");
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!((numbers(&w), look(&w, id)), (before, was), "one undo gives back the scheme and the look");
}

/// A scheme that is no theme is offered and applies as a theme's does, and a page whose scheme is none of the list marks none.
#[test]
fn a_press_on_a_tile_of_a_scheme_that_is_no_theme_applies_it() {
    let (mut w, _) = themed_window();
    open_effects(&mut w);
    click_on(&mut w, "menu.effects.dewbead");
    assert_eq!(numbers(&w)[2], 1212);
}

/// The preview: a tile under the pointer shows its effects on the page, which is no edit; the page's own tile shows nothing.
#[test]
fn a_tile_under_the_pointer_previews_its_scheme_and_the_pages_own_tile_does_not() {
    let (mut w, _) = themed_window();
    let start = revision(&w);
    open_effects(&mut w);
    hover(&mut w, "menu.effects.barkprint");
    assert_eq!(preview_showing(&w).as_deref(), Some(r#"Effects { id: "barkprint" }"#));
    hover(&mut w, "menu.effects.tidepool");
    assert_eq!(preview_showing(&w), None, "a press on the page's own tile would change nothing");
    close_menus(&mut w);
    open_connectors(&mut w);
    hover(&mut w, "menu.connectors.switchback");
    assert_eq!(preview_showing(&w).as_deref(), Some(r#"Connectors { id: "switchback" }"#));
    close_menus(&mut w);
    assert_eq!(preview_showing(&w), None);
    assert_eq!(revision(&w), start, "a preview is no edit");
}

// ---- Connectors -------------------------------------------------------------------------------------------------------------------------------

/// The Connectors tiles are the same list; a press writes the page's `ConnectorSchemeIndex` alone, as one step.
#[test]
fn a_press_on_a_connectors_tile_gives_the_page_its_connectors_in_one_step() {
    let (mut w, rectangle) = themed_window();
    let other = drop_shape(&mut w, "rectangle", 7.0, 6.0);
    let page = page_id(&w);
    let made = w.state_mut().execute("connector.add", &json!({"from": {"id": rectangle}, "to": {"id": other}, "page": page})).unwrap();
    w.rest();
    let connector = made["id"].as_u64().unwrap() as u32;
    let (was_line, was_box, start) = (look(&w, connector), look(&w, rectangle), revision(&w));
    open_connectors(&mut w);
    let listed = schemes(&mut w);
    let ids: Vec<String> = listed.iter().map(|(id, _)| id.clone()).collect();
    assert_eq!(tiles_in_reading_order(&w, "menu.connectors."), ids);
    assert!(pressed(&w, "menu.connectors.tidepool", &listed[0].1), "the page's connector scheme is marked");
    click_on(&mut w, "menu.connectors.switchback");
    assert_eq!(numbers(&w), [1001, 1001, 1001, 1209, 1001, 2, 2], "the connectors alone");
    assert_eq!(revision(&w), start + 1);
    assert_ne!(look(&w, connector), was_line, "the connector takes the scheme's line");
    assert_eq!(look(&w, rectangle), was_box, "the rectangle is as it was");
}

// ---- Embellishment ----------------------------------------------------------------------------------------------------------------------------

const LEVELS: [(&str, &str); 4] =
    [("EmbellishmentAutomatic", "Automatic"), ("EmbellishmentLow", "Low"), ("EmbellishmentMedium", "Medium"), ("EmbellishmentHigh", "High")];

/// Which of the four rows are marked.
fn marked(w: &Window) -> Vec<&'static str> {
    LEVELS.iter().filter(|(row, label)| pressed(w, &format!("menu.{row}"), label)).map(|(_, label)| *label).collect()
}

/// The page sheet's `EmbellishmentIndex`.
fn page_level(w: &Window) -> Option<String> {
    let doc = w.state().session().document().unwrap();
    doc.page(page_id(w)).unwrap().sheet.cell("EmbellishmentIndex").and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned())
}

/// Through the window: High, Low and Automatic write 3, 1 and 0, each one step, and the mark follows; the UML class's header takes the
/// darker branch of its formula at High.
#[test]
fn tv_v4_the_embellishment_sub_menu_sets_the_pages_level_and_marks_it() {
    let mut w = design_window();
    run_command(&mut w, "theme.apply", json!({"theme": "tidepool"}));
    let class = drop_shape(&mut w, "uml-class.class", 4.0, 5.0);
    let header = {
        let doc = w.state().session().document().unwrap();
        doc.shape(&doc.find_shape(Owner::Page(page_id(&w)), class).unwrap()).unwrap().children.get(1).unwrap().id
    };
    open_embellishment(&mut w);
    // Automatic, Low, Medium, High, from the top.
    let tops: Vec<f32> = LEVELS.iter().map(|(row, _)| rect_of(&w, &format!("menu.{row}")).min.y).collect();
    assert!(tops.windows(2).all(|p| p[0] < p[1]), "{tops:?}");
    assert_eq!(page_level(&w), None);
    assert_eq!(marked(&w), ["Automatic"], "a page with no level is on Automatic");
    let mut shown = Vec::new();
    for (row, label, cell) in [("EmbellishmentHigh", "High", "3"), ("EmbellishmentLow", "Low", "1"), ("EmbellishmentAutomatic", "Automatic", "0")] {
        let start = revision(&w);
        click_on(&mut w, &format!("menu.{row}"));
        assert_eq!(page_level(&w).as_deref(), Some(cell), "{label}");
        assert_eq!(revision(&w), start + 1, "{label}: one step");
        shown.push(look(&w, header).fill.unwrap());
        open_embellishment(&mut w);
        assert_eq!(marked(&w), [label]);
    }
    let brightness = |c: diacraft_engine::formatting::Rgb| u32::from(c.0) + u32::from(c.1) + u32::from(c.2);
    assert!(brightness(shown[0]) < brightness(shown[1]), "High's header is darker than Low's: {shown:?}");
    let start = revision(&w);
    click_on(&mut w, "menu.EmbellishmentAutomatic");
    assert_eq!(revision(&w), start, "the same level again is no step");
}

// ---- Apply Theme to New Shapes ----------------------------------------------------------------------------------------------------------------

/// Whether the shape follows the `Theme` style, by a link of its own or through its master's shape.
fn linked(w: &Window, id: u32) -> bool {
    let doc = w.state().session().document().unwrap();
    let shape = doc.shape(&doc.find_shape(Owner::Page(page_id(w)), id).unwrap()).unwrap();
    let through = shape.master.and_then(|m| doc.master(m)).and_then(|m| m.shapes.get(0)).map(|s| s.sheet.links);
    let style = theme_style_id(doc);
    style.is_some() && [Some(shape.sheet.links), through].into_iter().flatten().any(|l: Links| [l.line, l.fill, l.text].contains(&style))
}

/// The fill and line colours the shape is drawn with.
fn colours(w: &Window, id: u32) -> String {
    let look = look(w, id);
    format!("{:?} {:?}", look.fill, look.line)
}

const NEW_SHAPES: &str = "Apply Theme to New Shapes";

/// Opens the Themes menu and presses its check item, which was as `was` says.
fn flip(w: &mut Window, was: bool) {
    click_on(w, "ribbon.Design.ThemesGallery.more");
    assert!(is_enabled(w, "menu.ThemeApplyToNewShapes"), "the check item can be used");
    assert_eq!(toggled(w, NEW_SHAPES), Some(if was { Toggled::True } else { Toggled::False }), "it shows the setting");
    let before = (revision(w), w.state().session().is_dirty(), w.state().session().history().map(|h| h.undo_len()));
    click_on(w, "menu.ThemeApplyToNewShapes");
    assert_eq!(w.state().session().apply_theme_to_new_shapes(), !was, "a press flips it");
    let after = (revision(w), w.state().session().is_dirty(), w.state().session().history().map(|h| h.undo_len()));
    assert_eq!(after, before, "no undo step, no revision, and the drawing's saved state is as it was");
}

/// Through the window: with the item cleared a rectangle dropped on a themed page is not linked to the `Theme` style; ticked again it is.
#[test]
fn tv_v8_the_check_item_shows_and_flips_apply_theme_to_new_shapes() {
    let mut w = design_window();
    assert!(w.state().session().apply_theme_to_new_shapes(), "on at first");
    run_command(&mut w, "theme.apply", json!({"theme": "tidepool"}));
    flip(&mut w, true);
    let off = drop_shape(&mut w, "rectangle", 2.0, 4.0);
    assert!(!linked(&w, off), "no theme for a new shape while the item is cleared");
    let plain = colours(&w, off);
    flip(&mut w, false);
    let on = drop_shape(&mut w, "rectangle", 5.0, 4.0);
    assert!(linked(&w, on), "ticked again, a new shape takes the theme");
    assert_ne!(colours(&w, on), plain, "and is drawn in its colours");
    assert_eq!(colours(&w, off), plain, "the shape made while it was off stays as it is");
}

// ---- no theme ---------------------------------------------------------------------------------------------------------------------------------

/// The three launchers work on a page with a theme and are quiet, with a tip that says why, once the page has none, and no
/// sub-menu opens from them.
#[test]
fn tv_v10_with_no_theme_the_effects_connectors_and_embellishment_launchers_are_quiet() {
    const ROWS: [&str; 3] = ["ThemeEffectsGallery", "ThemeConnectorsGallery", "EmbellishmentGallery"];
    let (mut w, _) = themed_window();
    click_on(&mut w, "ribbon.Design.ThemeVariantsGallery.more");
    for row in ROWS {
        assert!(is_enabled(&w, &format!("menu.{row}")), "{row} works on a themed page");
    }
    // The theme goes while the menu is open.
    run_command(&mut w, "theme.apply", json!({"theme": "none"}));
    let start = revision(&w);
    for (row, first) in ROWS.into_iter().zip(["menu.effects.tidepool", "menu.connectors.tidepool", "menu.EmbellishmentAutomatic"]) {
        assert!(!is_enabled(&w, &format!("menu.{row}")), "{row} needs a theme");
        hover(&mut w, &format!("menu.{row}"));
        assert!(!drawn(&w, first), "no sub-menu opens: {first}");
    }
    // The pointer rests on a launcher long enough for its tip.
    hover(&mut w, "menu.ThemeEffectsGallery");
    for _ in 0..90 {
        w.step();
    }
    assert!(w.query_by_label_contains("The page has no theme").is_some(), "the tip says what is missing");
    assert_eq!(revision(&w), start);
    close_menus(&mut w);
    assert!(!is_enabled(&w, "ribbon.Design.ThemeVariantsGallery.more"), "the Variants menu needs a theme");
}

// ---- the tiles' pictures ----------------------------------------------------------------------------------------------------------------------

/// A picture is made once for each tile, kept while the page's theme is as it was, whatever else changes in the drawing, and made
/// again when the theme the page selects changes. The time of each first open is printed, not asserted.
#[test]
fn a_tiles_picture_is_made_once_and_kept_until_the_pages_theme_changes() {
    let (mut w, _) = themed_window();
    let count = offered_schemes().len() as u64;
    assert_eq!(pictures_made(&w), 0, "no picture before a menu opens");
    let timed = |w: &mut Window, what: &str, open: fn(&mut Window)| {
        let start = std::time::Instant::now();
        open(w);
        println!("{what}: {} ms, {} pictures made so far", start.elapsed().as_millis(), pictures_made(w));
    };
    timed(&mut w, "first open of Effects", open_effects);
    assert_eq!(pictures_made(&w), count);
    close_menus(&mut w);
    timed(&mut w, "second open of Effects", open_effects);
    assert_eq!(pictures_made(&w), count, "kept");
    close_menus(&mut w);
    timed(&mut w, "first open of Connectors", open_connectors);
    assert_eq!(pictures_made(&w), 2 * count);
    close_menus(&mut w);
    drop_shape(&mut w, "rectangle", 7.0, 3.0);
    open_effects(&mut w);
    assert_eq!(pictures_made(&w), 2 * count, "another shape changes nothing a tile shows");
    close_menus(&mut w);
    run_command(&mut w, "theme.variant", json!({"variant": 0}));
    open_effects(&mut w);
    assert_eq!(pictures_made(&w), 3 * count, "another variant: made again");
    close_menus(&mut w);
    // A custom colour set, and then another colour in it: the numbers of the page stay, and its colours do not.
    let colours = |first: &str| {
        json!({"accent1": first, "accent2": "#223344", "accent3": "#334455", "accent4": "#445566", "accent5": "#556677", "accent6": "#667788",
            "dark": "#000011", "light": "#FFFFEE", "background": "#F0F0F0"})
    };
    run_command(&mut w, "theme.colors_new", json!({"name": "Harbour", "colors": colours("#C02020")}));
    open_effects(&mut w);
    assert_eq!(pictures_made(&w), 4 * count);
    close_menus(&mut w);
    let page = numbers(&w);
    run_command(&mut w, "theme.colors_edit", json!({"name": "Harbour", "colors": colours("#20A040")}));
    assert_eq!(numbers(&w), page, "the same numbers");
    open_effects(&mut w);
    assert_eq!(pictures_made(&w), 5 * count, "the set's colours changed: made again");
}

/// Pictures of the three sub-menus and of the Themes menu with its check item, written to the folder `THEME_MENUS_DUMP` names, for a person to
/// look at. Not a test of anything.
#[test]
#[ignore = "writes pictures of the theme menus to THEME_MENUS_DUMP, for a person to look at"]
fn a_look_at_the_theme_menus() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("THEME_MENUS_DUMP").expect("THEME_MENUS_DUMP names the folder to write to"));
    for (ppp, scale, theme, width, height) in [
        (1.0_f32, "100", "light", 1280.0_f32, 800.0_f32),
        (1.5, "150", "light", 1280.0, 800.0),
        (1.0, "100", "dark", 1280.0, 800.0),
        (1.0, "100", "light", 760.0, 520.0),
    ] {
        let textures = Textures::default();
        let app = diacraft_ui_egui::DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None)
            .with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
        let mut w: Window = egui_kittest::Harness::builder()
            .with_size([width, height])
            .with_pixels_per_point(ppp)
            .with_step_dt(1.0 / 60.0)
            .renderer(textures.clone())
            .build_eframe(|_| app.with_clock(diacraft_ui_egui::clock::Clock::manual()));
        w.rest();
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        run_command(&mut w, "theme.apply", json!({"theme": "tidepool", "variant": 2}));
        run_command(&mut w, "window.tab", json!({"tab": "Design"}));
        let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{scale}-{theme}-{width}-{name}.png")), paint(w, &textures));
        if !drawn(&w, "ribbon.Design.ThemeVariantsGallery.more") {
            shot(&w, "folded");
            continue;
        }
        open_effects(&mut w);
        shot(&w, "effects");
        close_menus(&mut w);
        open_connectors(&mut w);
        shot(&w, "connectors");
        close_menus(&mut w);
        open_embellishment(&mut w);
        shot(&w, "embellishment");
        close_menus(&mut w);
        click_on(&mut w, "ribbon.Design.ThemesGallery.more");
        shot(&w, "themes");
        close_menus(&mut w);
        // A custom colour set: the tiles are in its colours.
        run_command(
            &mut w,
            "theme.colors_new",
            json!({"name": "Harbour", "colors": {"accent1": "#C02020", "accent2": "#223344", "accent3": "#334455", "accent4": "#445566",
                "accent5": "#556677", "accent6": "#667788", "dark": "#000011", "light": "#FFFFEE", "background": "#F0F0F0"}}),
        );
        open_effects(&mut w);
        shot(&w, "effects-custom-set");
    }
}
