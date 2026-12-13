//! Home, Shape Styles, Effects: the six sub-menus with their "No ..." items,
//! their gallery group headings (empty until the tiles are measured) and their options items, which open the pane's section of the effect (all six sections).
//! The pointer and the keyboard are given to egui as a person's would be; what is checked is the cells the commands wrote and the elements the window drew.

use egui::{Key, Rect};
use serde_json::{Value, json};

use crate::editing::{drag_tile_to, edit_window, key, shape_ids};
use crate::keytips::{alt_tap, keys_shown, typed};
use crate::support::{Rest, Window, click, elements_named, run_command};

const WIDE: [f32; 2] = [1280.0, 900.0];

/// The six sub-menus, top to bottom: the id of the row that opens each, and the rows it holds, top to bottom, as `(id, label)`.
type SubMenu = (&'static str, &'static str, &'static [(&'static str, &'static str)]);

const SUB_MENUS: [SubMenu; 6] = [
    (
        "ObjectEffectShadowGallery",
        "Shadow",
        &[
            ("ShadowNone", "No Shadow"),
            ("ShadowOuterGroup", "Outer"),
            ("ShadowBottomRight", "Offset Bottom Right"),
            ("ShadowBottom", "Offset Bottom"),
            ("ShadowBottomLeft", "Offset Bottom Left"),
            ("ShadowRight", "Offset Right"),
            ("ShadowCenter", "Centered"),
            ("ShadowLeft", "Offset Left"),
            ("ShadowTopRight", "Offset Top Right"),
            ("ShadowTop", "Offset Top"),
            ("ShadowTopLeft", "Offset Top Left"),
            ("ShadowInnerGroup", "Inner"),
            ("ShadowPerspectiveGroup", "Perspective"),
            ("ShadowOptionsDialog", "Shadow Options..."),
        ],
    ),
    (
        "ReflectionGallery",
        "Reflection",
        &[
            ("ReflectionNone", "No Reflection"),
            ("ReflectionVariationsGroup", "Reflection Variations"),
            ("ReflectionsMoreOptions", "Reflection Options..."),
        ],
    ),
    (
        "ObjectEffectGlowGallery",
        "Glow",
        &[("GlowNone", "No Glow"), ("GlowVariationsGroup", "Glow Variations"), ("GlowsMoreOptions", "Glow Options...")],
    ),
    (
        "ObjectEffectSoftEdgesGallery",
        "Soft Edges",
        &[("SoftEdgesNone", "No Soft Edges"), ("SoftEdgeVariationsGroup", "Soft Edge Variations"), ("SoftEdgesMoreOptions", "Soft Edges Options...")],
    ),
    ("BevelShapeGallery", "Bevel", &[("BevelNone", "No Bevel"), ("_3DBevelOptionsDialog", "3-D Options...")]),
    (
        "_3DRotationGallery",
        "3-D Rotation",
        &[
            ("RotationNone", "No Rotation"),
            ("RotationParallelGroup", "Parallel"),
            ("RotationPerspectiveGroup", "Perspective"),
            ("RotationObliqueGroup", "Oblique"),
            ("_3DRotationOptionsDialog", "3-D Rotation Options..."),
        ],
    ),
];

fn page_id(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().id
}

fn rect_of(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

fn drawn(w: &Window, name: &str) -> bool {
    w.state().element(name).is_some()
}

fn click_on(w: &mut Window, name: &str) {
    let at = rect_of(w, name).center();
    click(w, at);
    w.rest();
}

fn steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

/// The cell `name` of shape `id`, as `sheet.cell` answers it.
fn cell(w: &mut Window, id: u32, name: &str) -> Value {
    let page = page_id(w);
    w.state_mut().execute("sheet.cell", &json!({"id": id, "page": page, "cell": name})).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn number(w: &mut Window, id: u32, name: &str) -> f64 {
    cell(w, id, name)["value"].as_f64().unwrap_or_else(|| panic!("{name} has no number"))
}

/// A rectangle dropped at (4, 5) and selected, with the Format Shape pane open.
fn window_with_a_shape() -> (Window, u32) {
    let mut w = edit_window(WIDE);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    let id = shape_ids(&w)[0];
    run_command(&mut w, "window.pane", json!({"pane": "format_shape", "shown": true}));
    run_command(&mut w, "window.tab", json!({"tab": "Home"}));
    w.rest();
    (w, id)
}

/// Opens Home, Shape Styles, Effects, then the sub-menu `parent`.
fn open_sub_menu(w: &mut Window, parent: &str) {
    click_on(w, "ribbon.Home.ShapeEffectsMenu");
    click_on(w, &format!("menu.{parent}"));
}

/// Closes whatever menu is open.
fn close_menus(w: &mut Window) {
    for _ in 0..3 {
        if elements_named(w, "menu.").is_empty() {
            return;
        }
        key(w, Key::Escape, egui::Modifiers::NONE);
        w.rest();
    }
    assert!(elements_named(w, "menu.").is_empty(), "the menus close");
}

fn shadow_is_open(w: &Window) -> bool {
    drawn(w, "pane.format.effects.0.body")
}

// ---- the menu -------------------------------------------------------------------------------------------------------

#[test]
fn the_effects_menu_holds_six_sub_menus_and_each_shows_its_items_in_order() {
    let (mut w, _) = window_with_a_shape();
    click_on(&mut w, "ribbon.Home.ShapeEffectsMenu");
    let mut tops = Vec::new();
    for (id, label, _) in SUB_MENUS {
        let at = rect_of(&w, &format!("menu.{id}"));
        tops.push(at.top());
        assert!(w.state().element(&format!("menu.{id}")).unwrap().enabled, "{label} opens");
    }
    assert!(tops.windows(2).all(|p| p[0] < p[1]), "Shadow, Reflection, Glow, Soft Edges, Bevel, 3-D Rotation, top to bottom: {tops:?}");
    close_menus(&mut w);

    for (parent, label, rows) in SUB_MENUS {
        open_sub_menu(&mut w, parent);
        let mut last = f32::NEG_INFINITY;
        for (id, _) in rows {
            let at = rect_of(&w, &format!("menu.{id}"));
            assert!(at.top() > last, "{label}: {id} is below the row before it");
            last = at.top();
        }
        // Nothing else is in the sub-menu: the gallery groups are headings with no tile under them (Shadow keeps DiaCraft's own nine presets).
        let sub: Vec<String> = elements_named(&w, "menu.")
            .into_iter()
            .map(|(name, ..)| name)
            .filter(|name| !SUB_MENUS.iter().any(|(id, ..)| name == &format!("menu.{id}")))
            .collect();
        assert_eq!(sub.len(), rows.len(), "{label} holds its rows and no more: {sub:?}");
        close_menus(&mut w);
    }
    assert_eq!(w.state().ui_panics(), 0);
}

/// The captions are the reference's, in the table the window draws from.
#[test]
fn the_effects_menu_captions_are_the_specs_and_the_group_headings_hold_nothing() {
    use diacraft_ui_egui::ribbon::spec::{self, Kind};
    let home = spec::tab_by_label("Home").unwrap();
    let mut menu = None;
    for group in home.groups {
        group.walk(&mut |c| {
            if c.id == "ShapeEffectsMenu" {
                menu = Some(*c);
            }
        });
    }
    let menu = menu.expect("the Effects menu");
    assert_eq!(menu.items.len(), 6);
    for (item, (id, label, rows)) in menu.items.iter().zip(SUB_MENUS) {
        assert_eq!((item.id, item.label), (id, label));
        assert_eq!(item.items.iter().map(|c| (c.id, c.label)).collect::<Vec<_>>(), rows.to_vec(), "{label}");
        for row in item.items {
            if row.kind == Kind::Heading {
                assert!(row.command.is_none() && row.items.is_empty(), "{}: a heading does nothing", row.id);
            } else {
                assert!(row.command.is_some(), "{}: any other row does something", row.id);
            }
        }
    }
    let headings: Vec<&str> = menu.items.iter().flat_map(|m| m.items).filter(|c| c.kind == Kind::Heading).map(|c| c.label).collect();
    assert_eq!(
        headings,
        ["Outer", "Inner", "Perspective", "Reflection Variations", "Glow Variations", "Soft Edge Variations", "Parallel", "Perspective", "Oblique"]
    );
}

/// With nothing selected every row is quiet, and so is the menu.
#[test]
fn the_effects_menu_is_quiet_with_nothing_selected() {
    let mut w = edit_window(WIDE);
    run_command(&mut w, "window.tab", json!({"tab": "Home"}));
    w.rest();
    assert!(!w.state().element("ribbon.Home.ShapeEffectsMenu").unwrap().enabled);
    for (command, params) in [
        ("format.reflection", json!({"preset": "none"})),
        ("format.glow", json!({"preset": "none"})),
        ("format.softEdges", json!({"preset": "none"})),
        ("format.bevel", json!({"top": "none", "bottom": "none"})),
        ("format.rotation3d", json!({"preset": "none"})),
    ] {
        let words = w.state_mut().execute(command, &params).unwrap_err().to_string();
        assert!(words.contains("nothing is selected"), "{command}: {words}");
    }
}

// ---- the "No ..." items (through the window) -------------------------------------------------------------------------

/// Through the window: a red glow of 8 pt, No Glow: `GlowSize` 0 local, the colour kept, one undo step.
#[test]
fn no_glow_takes_the_glow_away_in_one_undo_step_and_keeps_its_colour() {
    let (mut w, id) = window_with_a_shape();
    run_command(&mut w, "shape.glow", json!({"ids": [id], "size": 8, "colour": "#ff0000"}));
    let colour = cell(&mut w, id, "GlowColor")["formula"].clone();
    assert!((number(&mut w, id, "GlowSize") - 8.0 / 72.0).abs() < 1.0e-6, "the glow was set");
    let before = steps(&w);
    open_sub_menu(&mut w, "ObjectEffectGlowGallery");
    click_on(&mut w, "menu.GlowNone");
    let size = cell(&mut w, id, "GlowSize");
    assert_eq!((size["value"].as_f64(), size["origin"].as_str()), (Some(0.0), Some("local")), "{size}");
    assert_eq!(cell(&mut w, id, "GlowColor")["formula"], colour, "the colour stays, so a later glow brings it back");
    assert_eq!(steps(&w), before + 1, "one undo step");
}

#[test]
fn each_no_item_calls_its_command_with_none() {
    let (mut w, id) = window_with_a_shape();
    run_command(&mut w, "shape.reflection", json!({"ids": [id], "size": 50}));
    run_command(&mut w, "shape.soft_edges", json!({"ids": [id], "size": 5}));
    run_command(&mut w, "shape.bevel", json!({"ids": [id], "top": "round", "bottom": "round"}));
    run_command(&mut w, "shape.rotation_3d", json!({"ids": [id], "x": 30, "perspective": 20}));
    run_command(&mut w, "shape.shadow", json!({"ids": [id], "preset": "bottom_right"}));
    let steps_before = steps(&w);
    for (parent, item) in [
        ("ReflectionGallery", "ReflectionNone"),
        ("ObjectEffectSoftEdgesGallery", "SoftEdgesNone"),
        ("BevelShapeGallery", "BevelNone"),
        ("_3DRotationGallery", "RotationNone"),
        ("ObjectEffectShadowGallery", "ShadowNone"),
    ] {
        let before = steps(&w);
        open_sub_menu(&mut w, parent);
        click_on(&mut w, &format!("menu.{item}"));
        assert_eq!(steps(&w), before + 1, "{item}: one undo step");
    }
    assert_eq!(steps(&w), steps_before + 5);
    for name in ["ReflectionSize", "SoftEdgesSize", "BevelTopType", "BevelBottomType", "RotationType", "RotationXAngle", "Perspective", "ShdwPattern"]
    {
        assert_eq!(number(&mut w, id, name), 0.0, "{name}");
    }
    assert_eq!(w.state().ui_panics(), 0);
}

/// The owner's ruling on locks, through the window: a shape locked against formatting keeps its glow and the status bar says so, the other loses it.
#[test]
fn a_locked_shape_keeps_its_effect_and_the_window_says_so() {
    let (mut w, first) = window_with_a_shape();
    drag_tile_to(&mut w, "Rectangle", 6.0, 5.0);
    let second = shape_ids(&w).into_iter().find(|id| *id != first).unwrap();
    run_command(&mut w, "shape.glow", json!({"ids": [first, second], "size": 8}));
    let page = page_id(&w);
    run_command(&mut w, "sheet.set_cell", json!({"id": first, "page": page, "cell": "LockFormat", "formula": "1"}));
    run_command(&mut w, "edit.select", json!({"ids": [first, second]}));
    open_sub_menu(&mut w, "ObjectEffectGlowGallery");
    click_on(&mut w, "menu.GlowNone");
    assert!(number(&mut w, first, "GlowSize") > 0.0, "the locked shape keeps its glow");
    assert_eq!(number(&mut w, second, "GlowSize"), 0.0);
    let said = w.state().notice().unwrap_or_default().to_owned();
    assert!(said.contains("locked against formatting"), "{said:?}");
}

/// The window commands pass the engine's own words through, so a program gets the same refusal.
#[test]
fn the_window_commands_hand_their_keys_to_the_engine() {
    let (mut w, id) = window_with_a_shape();
    run_command(&mut w, "format.glow", json!({"size": 200, "colour": "#00ff00"}));
    assert!((number(&mut w, id, "GlowSize") - 150.0 / 72.0).abs() < 1.0e-6, "held to 150 pt");
    run_command(&mut w, "format.softEdges", json!({"size": 5}));
    run_command(&mut w, "format.reflection", json!({"size": 40}));
    run_command(&mut w, "format.bevel", json!({"top": "round"}));
    run_command(&mut w, "format.rotation3d", json!({"x": 30, "perspective": 10}));
    assert!((number(&mut w, id, "SoftEdgesSize") - 5.0 / 72.0).abs() < 1.0e-6);
    assert!((number(&mut w, id, "ReflectionSize") - 0.4).abs() < 1.0e-6);
    assert!(number(&mut w, id, "BevelTopType") > 0.0 && number(&mut w, id, "RotationType") == 2.0);
    let words = w.state_mut().execute("format.glow", &json!({"preset": "everywhere"})).unwrap_err().to_string();
    assert!(words.contains("preset"), "{words}");
}

// ---- the options items and the pane ----------------------------------------------------

#[test]
fn shadow_options_opens_the_pane_with_the_shadow_section_expanded() {
    let (mut w, _) = window_with_a_shape();
    run_command(&mut w, "format.options", json!({"tab": "Effects"}));
    assert!(shadow_is_open(&w), "Shadow starts open");
    click_on(&mut w, "pane.format.effects.0");
    assert!(!shadow_is_open(&w), "a press on the heading closes it");
    run_command(&mut w, "window.pane", json!({"pane": "format_shape", "shown": false}));
    w.rest();
    open_sub_menu(&mut w, "ObjectEffectShadowGallery");
    assert!(w.state().element("menu.ShadowOptionsDialog").unwrap().enabled);
    click_on(&mut w, "menu.ShadowOptionsDialog");
    assert!(drawn(&w, "pane.format.tab.effects"), "the pane is open");
    assert!(shadow_is_open(&w), "with Shadow expanded");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The tab holds the six sections, top to bottom, each under its heading.
#[test]
fn the_effects_tab_holds_the_six_sections() {
    let (mut w, _) = window_with_a_shape();
    run_command(&mut w, "format.options", json!({"tab": "Effects"}));
    assert!(drawn(&w, "pane.format.shadow.presets"));
    let names: Vec<String> = elements_named(&w, "pane.format.effects.").into_iter().map(|(name, ..)| name).collect();
    assert_eq!(
        names,
        [
            "pane.format.effects.0",
            "pane.format.effects.0.body",
            "pane.format.effects.1",
            "pane.format.effects.2",
            "pane.format.effects.3",
            "pane.format.effects.4",
            "pane.format.effects.5"
        ]
    );
    click_on(&mut w, "pane.format.effects.0");
    assert!(!drawn(&w, "pane.format.shadow.presets"), "a closed section draws nothing of its own");
    click_on(&mut w, "pane.format.effects.0");
    assert!(drawn(&w, "pane.format.shadow.presets"), "a second press opens it again");
}

/// Whether a section is open is kept by the program, not by the drawing: a new drawing shows it as it was left.
#[test]
fn a_new_drawing_keeps_the_section_as_it_was_left() {
    let (mut w, _) = window_with_a_shape();
    run_command(&mut w, "format.options", json!({"tab": "Effects"}));
    assert!(shadow_is_open(&w), "open at first");
    click_on(&mut w, "pane.format.effects.0");
    assert!(!shadow_is_open(&w), "closed by hand");
    run_command(&mut w, "window.pane", json!({"pane": "format_shape", "shown": false}));
    run_command(&mut w, "file.new", json!({}));
    w.rest();
    let page = page_id(&w);
    let shape = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": 3.0, "y": 4.0})).unwrap();
    run_command(&mut w, "edit.select", json!({"ids": [shape["id"]]}));
    run_command(&mut w, "format.options", json!({"tab": "Effects"}));
    assert!(drawn(&w, "pane.format.effects.0") && !shadow_is_open(&w), "still closed");
}

/// `format.options`' `section` is for the Effects tab and for a section it has: anything else is refused in words.
#[test]
fn format_options_takes_a_section_the_effects_tab_has() {
    let (mut w, _) = window_with_a_shape();
    for (params, part) in [
        (json!({"tab": "Fill & Line", "section": "Shadow"}), "Effects"),
        (json!({"section": "Sparkle"}), "no section `Sparkle`"),
        (json!({"section": 3}), "`section` must be text"),
    ] {
        let words = w.state_mut().execute("format.options", &params).unwrap_err().to_string();
        assert!(words.contains(part), "{params}: {words}");
    }
    // Any case, and no tab named: the Effects tab.
    run_command(&mut w, "format.options", json!({"section": "shadow"}));
    assert!(drawn(&w, "pane.format.tab.effects") && shadow_is_open(&w));
    for (section, place) in [("3-d format", 4), ("3-D Rotation", 5)] {
        run_command(&mut w, "format.options", json!({"section": section}));
        w.rest();
        assert!(drawn(&w, &format!("pane.format.effects.{place}.body")), "{section} is open");
    }
}

// ---- the keyboard ----------------------------------------------------------------

/// The widget that has the keyboard, as the words of a failure show it: the name of the menu row it is on, else its rectangle.
fn focused_row(w: &Window) -> String {
    let Some(rect) = w.ctx.memory(|m| m.focused()).and_then(|id| w.ctx.read_response(id)).map(|r| r.rect) else {
        return "nothing".to_owned();
    };
    elements_named(w, "menu.").into_iter().find(|(_, row, _)| row.contains(rect.center())).map_or_else(|| format!("{rect:?}"), |(name, ..)| name)
}

/// The Effects menu keeps its key SE; its rows and its sub-menus' Options rows carry keys, the presets none, and the arrow keys with Enter reach every row
/// past the headings.
#[test]
fn the_keyboard_reaches_the_items_of_a_sub_menu_whose_options_row_has_a_key() {
    let (mut w, id) = window_with_a_shape();
    run_command(&mut w, "shape.glow", json!({"ids": [id], "size": 8}));
    alt_tap(&mut w);
    typed(&mut w, Key::H, "h");
    typed(&mut w, Key::S, "s");
    typed(&mut w, Key::E, "e");
    assert!(drawn(&w, "menu.ObjectEffectGlowGallery"), "SE opened the menu");
    let mut trail = vec![format!("open: {}", focused_row(&w))];
    let mut press = |w: &mut Window, k: Key| {
        typed(w, k, "");
        trail.push(format!("{k:?}: {}", focused_row(w)));
        focused_row(w)
    };
    // Down until the row of Glow, then the arrow that points to its sub-menu: it opens on the side of the menu that has room, which is the left one here.
    let mut at = String::new();
    for _ in 0..8 {
        at = press(&mut w, Key::ArrowDown);
        if at == "menu.ObjectEffectGlowGallery" {
            break;
        }
    }
    assert_eq!(at, "menu.ObjectEffectGlowGallery", "Down reaches Glow");
    assert!(drawn(&w, "menu.GlowNone"), "Glow's sub-menu is open");
    let into = if rect_of(&w, "menu.GlowNone").center().x < rect_of(&w, "menu.ObjectEffectGlowGallery").center().x {
        Key::ArrowLeft
    } else {
        Key::ArrowRight
    };
    let inside = press(&mut w, into);
    assert_eq!(keys_shown(&w), ["G"], "Glow Options... has a box and the presets have none");
    let down = press(&mut w, Key::ArrowDown);
    let up = press(&mut w, Key::ArrowUp);
    press(&mut w, Key::Enter);
    assert_eq!(
        (inside.as_str(), down.as_str(), up.as_str(), number(&mut w, id, "GlowSize")),
        ("menu.GlowNone", "menu.GlowsMoreOptions", "menu.GlowNone", 0.0),
        "the arrow enters on No Glow, Down reaches Glow Options... past the headings, Up goes back, and Enter runs No Glow; the way went {trail:#?}"
    );
}

// ---- pictures -------------------------------------------------------------------------------------------------------------------------

/// Pictures of the Effects sub-menus and of the pane's Effects tab, at 100 and 150 percent, light and dark, wide and narrow, written to the folder
/// `EFFECTS_DUMP` names, for a person to look at. Not a test of anything.
#[test]
#[ignore = "writes pictures of the Effects menu and pane to EFFECTS_DUMP, for a person to look at"]
fn a_look_at_the_effects_menu_and_pane() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("EFFECTS_DUMP").expect("EFFECTS_DUMP names the folder to write to"));
    for (ppp, scale) in [(1.0_f32, "100"), (1.5, "150")] {
        for (theme, width, height) in [("light", 1280.0_f32, 800.0_f32), ("dark", 1280.0, 800.0), ("light", 760.0, 520.0)] {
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
            let page = page_id(&w);
            let shape = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": 3.0, "y": 4.0})).unwrap();
            run_command(&mut w, "edit.select", json!({"ids": [shape["id"]]}));
            run_command(&mut w, "window.tab", json!({"tab": "Home"}));
            let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{scale}-{theme}-{width}-{name}.png")), paint(w, &textures));
            run_command(&mut w, "format.options", json!({"tab": "Effects"}));
            shot(&w, "pane-open");
            click_on(&mut w, "pane.format.effects.0");
            shot(&w, "pane-closed");
            click_on(&mut w, "pane.format.effects.0");
            for parent in ["ObjectEffectShadowGallery", "ObjectEffectGlowGallery", "BevelShapeGallery", "_3DRotationGallery"] {
                if drawn(&w, "ribbon.Home.ShapeEffectsMenu") {
                    open_sub_menu(&mut w, parent);
                    shot(&w, parent);
                    close_menus(&mut w);
                }
            }
        }
    }
}
