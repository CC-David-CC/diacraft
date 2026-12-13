//! The 3-D Format and 3-D Rotation sections of the Format Shape pane's Effects tab.
//! The pointer and the keyboard are given to egui as a person's would be; what is checked is
//! the cells the commands wrote, the undo history and the elements the window drew. What the cells draw is the renderer's own tests', so a test here reads cells, not pixels.

use egui_kittest::kittest::Queryable;
use serde_json::json;

use crate::editing::{drag_tile_to, edit_window, shape_ids};
use crate::effects_pane::{
    assert_near, cell, click_on, drawn, is_enabled, look, number, open_section, page_id, rect_of, shown_in, steps, type_in, window_with_a_shape,
    window_with_two_shapes,
};
use crate::support::{Rest, Window, elements_named, run_command};

/// The places of the two sections among the six (`pane.format.effects.{n}`).
const FORMAT_3D: usize = 4;
const ROTATION_3D: usize = 5;

/// The tile words of a bevel gallery, in the order it shows them: No Bevel, then the ten bevels whose numbers are known. Cutout and Round Convex wait to be read.
const BEVEL_WORDS: [&str; 11] = ["none", "round", "relaxed_inset", "cross", "slant", "angle", "soft_round", "convex", "divot", "riblet", "hard_edge"];
/// The names of the same tiles.
const BEVEL_NAMES: [&str; 11] =
    ["No Bevel", "Round", "Relaxed Inset", "Cross", "Slant", "Angle", "Soft Round", "Convex", "Divot", "Riblet", "Hard Edge"];

/// The material gallery's groups with their tiles, `(word, name)`.
const MATERIAL_GROUPS: [(&str, &[(&str, &str)]); 3] = [
    ("Standard", &[("matte", "Matte"), ("warm_matte", "Warm Matte"), ("plastic", "Plastic"), ("metal", "Metal")]),
    ("Special Effect", &[("dark_edge", "Dark Edge"), ("flat", "Flat"), ("soft_edge", "Soft Edge"), ("wireframe", "Wireframe")]),
    ("Translucent", &[("powder", "Powder"), ("translucent_powder", "Translucent Powder"), ("clear", "Clear")]),
];

/// The lighting gallery's groups with their tiles.
const LIGHTING_GROUPS: [(&str, &[(&str, &str)]); 4] = [
    (
        "Neutral",
        &[
            ("three_point", "Three Point"),
            ("balance", "Balance"),
            ("soft", "Soft"),
            ("harsh", "Harsh"),
            ("flood", "Flood"),
            ("contrasting", "Contrasting"),
        ],
    ),
    ("Warm", &[("morning", "Morning"), ("sunrise", "Sunrise"), ("sunset", "Sunset")]),
    ("Cool", &[("chilly", "Chilly"), ("freezing", "Freezing")]),
    ("Special", &[("flat", "Flat"), ("two_point", "Two Point"), ("glow", "Glow"), ("bright_room", "Bright Room")]),
];

/// `sheet.cell` answers a cell that holds an angle in degrees, whatever the cell stores.
fn assert_degrees(w: &mut Window, id: u32, name: &str, want: f64) {
    let got = number(w, id, name);
    assert!((got - want).abs() < 1.0e-4, "{name}: {got} degrees is not {want}");
}

/// The formula of a colour cell, upper case.
fn colour_formula(w: &mut Window, id: u32, name: &str) -> String {
    cell(w, id, name)["formula"].as_str().unwrap_or_default().to_ascii_uppercase()
}

/// Writes a cell as the ShapeSheet window does.
fn set_cell(w: &mut Window, id: u32, name: &str, formula: &str) {
    let page = page_id(w);
    run_command(w, "sheet.set_cell", json!({"id": id, "page": page, "cell": name, "formula": formula}));
    w.rest();
}

/// A window with a rectangle selected and `section` open, the others closed. The start state is asserted: the pane is on Effects and the controls act on the shape.
fn window_in(section: usize) -> (Window, u32) {
    let (mut w, id) = window_with_a_shape();
    assert!(drawn(&w, "pane.format.tab.effects"), "the pane is open on Effects");
    assert!(is_enabled(&w, "pane.format.shadow.presets"), "a shape is selected");
    open_section(&mut w, section);
    (w, id)
}

fn click_menu_item(w: &mut Window, parent: &str, item: &str) {
    click_on(w, "ribbon.Home.ShapeEffectsMenu");
    click_on(w, &format!("menu.{parent}"));
    assert!(is_enabled(w, &format!("menu.{item}")), "{item} is not greyed");
    click_on(w, &format!("menu.{item}"));
}

// ---- the options items -------------------------------------------------------------------------------------------------------

#[test]
fn the_two_3d_options_items_open_the_pane_at_their_section() {
    let mut w = edit_window([1280.0, 900.0]);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    assert!(!shape_ids(&w).is_empty());
    run_command(&mut w, "window.tab", json!({"tab": "Home"}));
    w.rest();
    for (place, parent, item, control) in [
        (FORMAT_3D, "BevelShapeGallery", "_3DBevelOptionsDialog", "pane.format.bevel.top.presets"),
        (ROTATION_3D, "_3DRotationGallery", "_3DRotationOptionsDialog", "pane.format.rotation.presets"),
    ] {
        run_command(&mut w, "window.pane", json!({"pane": "format_shape", "shown": false}));
        w.rest();
        assert!(!drawn(&w, "pane.format.tab.effects"), "the pane is shut");
        click_menu_item(&mut w, parent, item);
        assert!(drawn(&w, "pane.format.tab.effects"), "{item}: the pane is open on Effects");
        assert!(drawn(&w, &format!("pane.format.effects.{place}.body")) && drawn(&w, control), "{item}: section {place} is open");
        assert!(drawn(&w, "pane.format.effects.0.body"), "{item}: Shadow stays as it was");
    }
    assert_eq!(w.state().ui_panics(), 0);
}

// ---- the controls --------------------------------------------------------------------------------------------------

/// Whether each of `controls` is drawn, enabled and below the one before it.
fn assert_in_order(w: &Window, controls: &[&str]) {
    let mut last = f32::NEG_INFINITY;
    for name in controls {
        let element = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn"));
        assert!(element.enabled, "{name} works on a shape with no effect");
        assert!(element.rect.top() > last, "{name} is below the control before it");
        last = element.rect.top();
    }
}

#[test]
fn the_3d_format_section_holds_the_specs_controls_in_order() {
    let (mut w, id) = window_in(FORMAT_3D);
    assert_in_order(
        &w,
        &[
            "pane.format.bevel.top.presets",
            "pane.format.bevel.top.width",
            "pane.format.bevel.top.height",
            "pane.format.bevel.bottom.presets",
            "pane.format.bevel.bottom.width",
            "pane.format.bevel.bottom.height",
            "pane.format.bevel.depth.colour",
            "pane.format.bevel.depth.size",
            "pane.format.bevel.contour.colour",
            "pane.format.bevel.contour.size",
            "pane.format.bevel.material",
            "pane.format.bevel.lighting",
            "pane.format.bevel.angle",
            "pane.format.bevel.reset",
        ],
    );
    // Every number has two buttons.
    for field in ["top.width", "top.height", "bottom.width", "bottom.height", "depth.size", "contour.size", "angle"] {
        for part in ["down", "up"] {
            assert!(drawn(&w, &format!("pane.format.bevel.{field}.{part}")), "{field}.{part}");
        }
    }
    for caption in ["Depth", "Contour"] {
        w.get_by_label(caption);
    }
    for name in ["pane.format.bevel.top.presets", "pane.format.bevel.bottom.presets"] {
        assert_eq!(shown_in(&w, name), "No Bevel", "{name}");
    }
    assert_eq!(shown_in(&w, "pane.format.bevel.material"), "None");
    assert_eq!(shown_in(&w, "pane.format.bevel.lighting"), "None");
    assert_eq!(shown_in(&w, "pane.format.bevel.top.width"), "0 pt");
    assert_eq!(shown_in(&w, "pane.format.bevel.depth.size"), "0 pt");
    assert_eq!(shown_in(&w, "pane.format.bevel.angle"), "0 deg");
    assert!(look(&mut w, id)["bevel"].is_null(), "opening and reading changes nothing");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_3d_rotation_section_holds_the_specs_controls_in_order() {
    let (mut w, id) = window_in(ROTATION_3D);
    assert_in_order(
        &w,
        &[
            "pane.format.rotation.presets",
            "pane.format.rotation.x",
            "pane.format.rotation.y",
            "pane.format.rotation.z",
            "pane.format.rotation.perspective",
            "pane.format.rotation.keep_text_flat",
            "pane.format.rotation.ground",
            "pane.format.rotation.reset",
        ],
    );
    for button in [
        "x.left",
        "x.right",
        "y.up",
        "y.down",
        "z.counterclockwise",
        "z.clockwise",
        "perspective.narrow",
        "perspective.widen",
        "ground.down",
        "ground.up",
    ] {
        assert!(drawn(&w, &format!("pane.format.rotation.{button}")), "{button}");
    }
    // The nudge buttons are named as the specification names them.
    for label in ["Counter-clockwise", "Clockwise", "Narrow field of view", "Widen field of view", "Keep text flat", "Distance from ground"] {
        assert!(w.query_all_by_label(label).next().is_some(), "`{label}`");
    }
    assert_eq!(shown_in(&w, "pane.format.rotation.presets"), "No Rotation");
    for name in ["x", "y", "z", "perspective"] {
        assert_eq!(shown_in(&w, &format!("pane.format.rotation.{name}")), "0 deg", "{name}");
    }
    assert_eq!(shown_in(&w, "pane.format.rotation.ground"), "0 pt");
    assert!(look(&mut w, id)["rotation_3d"].is_null(), "opening and reading changes nothing");
    assert_eq!(w.state().ui_panics(), 0);
}

// ---- the nudge buttons -------------------------------------------------------------------------------------------------------

/// Until the reference's step is read, a nudge button steps 10 degrees: Left once from 0 gives X Rotation 10 degrees.
#[test]
fn left_once_from_0_gives_x_rotation_10_degrees() {
    let (mut w, id) = window_in(ROTATION_3D);
    assert_eq!(shown_in(&w, "pane.format.rotation.x"), "0 deg");
    let before = steps(&w);
    click_on(&mut w, "pane.format.rotation.x.left");
    assert_degrees(&mut w, id, "RotationXAngle", 10.0);
    assert_eq!(shown_in(&w, "pane.format.rotation.x"), "10 deg");
    assert_eq!(steps(&w), before + 1, "one undo step");
    // The button writes its own cell: no rotation type is given to the shape by it.
    assert_eq!(cell(&mut w, id, "RotationType")["value"].as_f64().unwrap_or(0.0), 0.0);
}

/// An angle goes round the circle: a step back from 0 is 350, and a step on from 350 is 0.
#[test]
fn each_nudge_button_turns_its_own_angle_by_10_degrees_and_goes_round() {
    let (mut w, id) = window_in(ROTATION_3D);
    for (button, cell_name, want) in [
        ("x.right", "RotationXAngle", 350.0),
        ("x.left", "RotationXAngle", 0.0),
        ("y.up", "RotationYAngle", 10.0),
        ("y.down", "RotationYAngle", 0.0),
        ("y.down", "RotationYAngle", 350.0),
        ("z.counterclockwise", "RotationZAngle", 10.0),
        ("z.clockwise", "RotationZAngle", 0.0),
        ("z.clockwise", "RotationZAngle", 350.0),
    ] {
        let name = format!("pane.format.rotation.{button}");
        assert!(is_enabled(&w, &name), "{name}");
        let before = steps(&w);
        click_on(&mut w, &name);
        assert_degrees(&mut w, id, cell_name, want);
        assert_eq!(steps(&w), before + 1, "{button}: one step");
    }
    assert_degrees(&mut w, id, "RotationXAngle", 0.0);
}

#[test]
fn narrow_and_widen_step_the_field_of_view_by_10_degrees_within_its_range() {
    let (mut w, id) = window_in(ROTATION_3D);
    assert!(!is_enabled(&w, "pane.format.rotation.perspective.narrow"), "no field of view below none");
    click_on(&mut w, "pane.format.rotation.perspective.widen");
    assert_degrees(&mut w, id, "Perspective", 10.0);
    assert_near(number(&mut w, id, "RotationType"), 2.0, "a field of view makes the rotation a perspective one");
    click_on(&mut w, "pane.format.rotation.perspective.narrow");
    assert_degrees(&mut w, id, "Perspective", 0.0);
    assert_near(number(&mut w, id, "RotationType"), 2.0, "a field of view of none changes no type");
    type_in(&mut w, "pane.format.rotation.perspective", "120");
    assert!(!is_enabled(&w, "pane.format.rotation.perspective.widen"), "no step past 120");
    type_in(&mut w, "pane.format.rotation.perspective", "500");
    assert_eq!(shown_in(&w, "pane.format.rotation.perspective"), "120 deg", "held to 120");
}

/// Through the pane.
#[test]
fn typing_perspective_30_with_a_parallel_rotation_makes_it_a_perspective_one() {
    let (mut w, id) = window_in(ROTATION_3D);
    for kind in [1.0, 4.0] {
        set_cell(&mut w, id, "RotationType", &format!("{kind}"));
        set_cell(&mut w, id, "Perspective", "0");
        assert_near(number(&mut w, id, "RotationType"), kind, "the start");
        let before = steps(&w);
        type_in(&mut w, "pane.format.rotation.perspective", "30");
        assert_near(number(&mut w, id, "RotationType"), 2.0, "RotationType");
        assert_degrees(&mut w, id, "Perspective", 30.0);
        assert_eq!(steps(&w), before + 1, "one step");
    }
    // A field of view of none keeps the type.
    set_cell(&mut w, id, "RotationType", "4");
    set_cell(&mut w, id, "Perspective", "0.2");
    type_in(&mut w, "pane.format.rotation.perspective", "0");
    assert_near(number(&mut w, id, "RotationType"), 4.0, "kept");
    assert_near(number(&mut w, id, "Perspective"), 0.0, "none");
}

// ---- Reset ------------------------------------------------------------------------------------------------------------------

#[test]
fn a_3d_format_reset_writes_the_specs_cells_in_one_step() {
    let (mut w, id) = window_in(FORMAT_3D);
    run_command(
        &mut w,
        "format.bevel",
        json!({"top": "round", "top_width": 6, "top_height": 5, "bottom": "angle", "bottom_width": 4, "bottom_height": 3,
               "depth_colour": "#102030", "depth_size": 12, "contour_colour": "#a0b0c0", "contour_size": 2,
               "material": "plastic", "lighting": "sunrise", "lighting_angle": 45}),
    );
    run_command(&mut w, "format.rotation3d", json!({"x": 30}));
    w.rest();
    assert_near(number(&mut w, id, "BevelTopType"), 1.0, "the start");
    let before = steps(&w);
    click_on(&mut w, "pane.format.bevel.reset");
    assert_eq!(steps(&w), before + 1, "one undo step");
    for name in [
        "BevelTopType",
        "BevelTopWidth",
        "BevelTopHeight",
        "BevelBottomType",
        "BevelBottomWidth",
        "BevelBottomHeight",
        "BevelDepthSize",
        "BevelContourSize",
        "BevelMaterialType",
        "BevelLightingType",
        "BevelLightingAngle",
    ] {
        assert_near(number(&mut w, id, name), 0.0, name);
    }
    assert_eq!(colour_formula(&mut w, id, "BevelDepthColor"), "RGB(255,255,255)", "depth white");
    assert_eq!(colour_formula(&mut w, id, "BevelContourColor"), "RGB(0,0,0)", "contour black");
    assert_degrees(&mut w, id, "RotationXAngle", 30.0);
    run_command(&mut w, "edit.undo", json!({}));
    assert_near(number(&mut w, id, "BevelDepthSize"), 12.0 / 72.0, "one undo takes the whole Reset back");
    assert_near(number(&mut w, id, "BevelTopType"), 1.0, "BevelTopType");
}

#[test]
fn a_3d_rotation_reset_writes_the_seven_cells_in_one_step() {
    let (mut w, id) = window_in(ROTATION_3D);
    run_command(
        &mut w,
        "format.rotation3d",
        json!({"x": 30, "y": 20, "z": 10, "perspective": 40, "keep_text_flat": true, "distance_from_ground": -5}),
    );
    run_command(&mut w, "format.bevel", json!({"depth_size": 9}));
    w.rest();
    assert_near(number(&mut w, id, "RotationType"), 2.0, "the start");
    let before = steps(&w);
    click_on(&mut w, "pane.format.rotation.reset");
    assert_eq!(steps(&w), before + 1, "one undo step");
    for name in ["RotationType", "RotationXAngle", "RotationYAngle", "RotationZAngle", "Perspective", "KeepTextFlat", "DistanceFromGround"] {
        assert_near(number(&mut w, id, name), 0.0, name);
    }
    assert_near(number(&mut w, id, "BevelDepthSize"), 9.0 / 72.0, "3-D Format is left alone");
    run_command(&mut w, "edit.undo", json!({}));
    assert_degrees(&mut w, id, "RotationYAngle", 20.0);
}

// ---- the galleries ---------------------------------------------------------------------------------------------------------------------

/// The tiles of the gallery `gallery` that is open, by their words, in the order drawn.
fn tiles(w: &Window, gallery: &str) -> Vec<String> {
    let prefix = format!("{gallery}.");
    elements_named(w, &prefix).into_iter().map(|(name, ..)| name.trim_start_matches(&prefix).to_owned()).collect()
}

#[test]
fn a_bevel_gallery_offers_no_bevel_and_the_ten_bevels_whose_numbers_are_known() {
    let (mut w, id) = window_in(FORMAT_3D);
    let top = "pane.format.bevel.top.presets";
    click_on(&mut w, top);
    assert_eq!(tiles(&w, top), BEVEL_WORDS, "No Bevel and the ten, no Cutout and no Round Convex");
    for name in BEVEL_NAMES {
        assert!(w.query_all_by_label(name).next().is_some(), "a screen reader hears `{name}`");
    }
    assert!(w.query_by_label("Cutout").is_none() && w.query_by_label("Round Convex").is_none());
    let width = cell(&mut w, id, "BevelTopWidth")["value"].clone();
    let before = steps(&w);
    click_on(&mut w, &format!("{top}.round"));
    assert_near(number(&mut w, id, "BevelTopType"), 1.0, "Round is 1");
    assert_eq!(steps(&w), before + 1, "one undo step");
    assert_eq!(cell(&mut w, id, "BevelTopWidth")["value"], width, "no size is made up for a bevel");
    assert_eq!(cell(&mut w, id, "BevelBottomType")["value"].as_f64().unwrap_or(0.0), 0.0, "the bottom bevel is left alone");
    assert_eq!(shown_in(&w, top), "Round");

    let bottom = "pane.format.bevel.bottom.presets";
    click_on(&mut w, bottom);
    assert_eq!(tiles(&w, bottom), BEVEL_WORDS);
    click_on(&mut w, &format!("{bottom}.divot"));
    assert_near(number(&mut w, id, "BevelBottomType"), 9.0, "Divot is 9");
    assert_near(number(&mut w, id, "BevelTopType"), 1.0, "the top bevel is left alone");
    assert_eq!(shown_in(&w, bottom), "Divot");

    click_on(&mut w, top);
    click_on(&mut w, &format!("{top}.none"));
    assert_near(number(&mut w, id, "BevelTopType"), 0.0, "No Bevel on top");
    assert_near(number(&mut w, id, "BevelBottomType"), 9.0, "and the bottom one stays");
    assert_eq!(shown_in(&w, top), "No Bevel");
}

/// A number that is 8 or 12 is Cutout or Round Convex, which of the two no source says: the button says Custom.
#[test]
fn a_bevel_the_table_has_no_name_for_reads_custom() {
    let (mut w, id) = window_in(FORMAT_3D);
    set_cell(&mut w, id, "BevelTopType", "8");
    assert_eq!(shown_in(&w, "pane.format.bevel.top.presets"), "Custom");
    set_cell(&mut w, id, "BevelMaterialType", "99");
    assert_eq!(shown_in(&w, "pane.format.bevel.material"), "Custom");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_material_gallery_shows_its_three_groups_and_writes_the_number() {
    let (mut w, id) = window_in(FORMAT_3D);
    let gallery = "pane.format.bevel.material";
    click_on(&mut w, gallery);
    let words: Vec<&str> = MATERIAL_GROUPS.iter().flat_map(|(_, tiles)| tiles.iter().map(|(word, _)| *word)).collect();
    assert_eq!(tiles(&w, gallery), words, "Standard, Special Effect, Translucent in order");
    for (group, tiles) in MATERIAL_GROUPS {
        assert!(w.query_all_by_label(group).next().is_some(), "heading `{group}`");
        for (_, name) in tiles {
            assert!(w.query_all_by_label(name).next().is_some(), "tile `{name}`");
        }
    }
    let before = steps(&w);
    click_on(&mut w, &format!("{gallery}.metal"));
    assert_near(number(&mut w, id, "BevelMaterialType"), 4.0, "Metal is 4");
    assert_eq!(steps(&w), before + 1, "one undo step");
    assert_eq!(shown_in(&w, gallery), "Metal");
    click_on(&mut w, gallery);
    click_on(&mut w, &format!("{gallery}.flat"));
    assert_near(number(&mut w, id, "BevelMaterialType"), 7.0, "Flat is 7");
}

#[test]
fn the_lighting_gallery_shows_its_four_groups_and_writes_the_number() {
    let (mut w, id) = window_in(FORMAT_3D);
    let gallery = "pane.format.bevel.lighting";
    click_on(&mut w, gallery);
    let words: Vec<&str> = LIGHTING_GROUPS.iter().flat_map(|(_, tiles)| tiles.iter().map(|(word, _)| *word)).collect();
    assert_eq!(tiles(&w, gallery), words, "Neutral, Warm, Cool, Special in order");
    for (group, tiles) in LIGHTING_GROUPS {
        assert!(w.query_all_by_label(group).next().is_some(), "heading `{group}`");
        for (_, name) in tiles {
            assert!(w.query_all_by_label(name).next().is_some(), "tile `{name}`");
        }
    }
    click_on(&mut w, &format!("{gallery}.sunset"));
    assert_near(number(&mut w, id, "BevelLightingType"), 9.0, "Sunset is 9");
    assert_eq!(shown_in(&w, gallery), "Sunset");
    click_on(&mut w, gallery);
    click_on(&mut w, &format!("{gallery}.bright_room"));
    assert_near(number(&mut w, id, "BevelLightingType"), 15.0, "Bright Room is 15");
}

#[test]
fn the_depth_and_contour_colours_are_picked_from_the_palette_and_the_colors_dialog() {
    let (mut w, id) = window_in(FORMAT_3D);
    for (key, name, cell_name, spoken) in [
        ("depth_colour", "pane.format.bevel.depth.colour", "BevelDepthColor", "Color of the depth"),
        ("contour_colour", "pane.format.bevel.contour.colour", "BevelContourColor", "Color of the contour"),
    ] {
        w.get_by_label(spoken);
        let before = steps(&w);
        click_on(&mut w, name);
        let swatch = elements_named(&w, &format!("palette.{key}.standard.")).into_iter().next().expect("standard colours").0;
        let hex = swatch.rsplit('.').next().unwrap().to_owned();
        click_on(&mut w, &swatch);
        let (r, g, b) =
            (u8::from_str_radix(&hex[1..3], 16).unwrap(), u8::from_str_radix(&hex[3..5], 16).unwrap(), u8::from_str_radix(&hex[5..7], 16).unwrap());
        assert_eq!(colour_formula(&mut w, id, cell_name), format!("RGB({r},{g},{b})"), "{key} wrote its colour");
        assert_eq!(steps(&w), before + 1, "one undo step");
        run_command(&mut w, "window.colorsDialog", json!({"target": key}));
        let state = w.state().window_state()["colorsDialog"].clone();
        assert_eq!(state["target"], key, "{state}");
        assert_eq!(state["current"].as_str().map(str::to_ascii_lowercase), Some(hex.to_ascii_lowercase()), "{state}");
        run_command(&mut w, "window.colorsDialog", json!({"close": true}));
        w.rest();
    }
}

// ---- typed numbers ---------------------------------------------------------------------------------------------------------------------

#[test]
fn typed_3d_numbers_write_their_own_cell_and_are_held_to_their_ranges() {
    let (mut w, id) = window_in(FORMAT_3D);
    for (field, typed, cell_name, value, shown) in [
        ("pane.format.bevel.top.width", "6", "BevelTopWidth", 6.0 / 72.0, "6 pt"),
        ("pane.format.bevel.top.height", "0.5 in", "BevelTopHeight", 0.5, "36 pt"),
        ("pane.format.bevel.bottom.width", "2000", "BevelBottomWidth", 1584.0 / 72.0, "1584 pt"),
        ("pane.format.bevel.bottom.height", "-3", "BevelBottomHeight", 0.0, "0 pt"),
        ("pane.format.bevel.depth.size", "12 pt", "BevelDepthSize", 12.0 / 72.0, "12 pt"),
        ("pane.format.bevel.contour.size", "3.5", "BevelContourSize", 3.5 / 72.0, "3.5 pt"),
        ("pane.format.bevel.angle", "45 deg", "BevelLightingAngle", 45.0, "45 deg"),
        ("pane.format.bevel.angle", "400", "BevelLightingAngle", 359.9, "359.9 deg"),
    ] {
        type_in(&mut w, field, typed);
        assert_near(number(&mut w, id, cell_name), value, cell_name);
        assert_eq!(shown_in(&w, field), shown, "{field} `{typed}`");
        assert!(w.state().pane_field_refusal(field).is_none(), "{field} `{typed}` is held, not refused");
    }
    assert!(look(&mut w, id)["bevel"].is_null(), "no bevel type, so no bevel shows");
}

#[test]
fn typed_rotation_numbers_write_their_own_cell_and_are_held_to_their_ranges() {
    let (mut w, id) = window_in(ROTATION_3D);
    for (field, typed, cell_name, value, shown) in [
        ("pane.format.rotation.x", "45", "RotationXAngle", 45.0, "45 deg"),
        ("pane.format.rotation.y", "90 deg", "RotationYAngle", 90.0, "90 deg"),
        ("pane.format.rotation.z", "400", "RotationZAngle", 359.9, "359.9 deg"),
        ("pane.format.rotation.ground", "-5000", "DistanceFromGround", -4000.0 / 72.0, "-4000 pt"),
        ("pane.format.rotation.ground", "1 in", "DistanceFromGround", 1.0, "72 pt"),
    ] {
        type_in(&mut w, field, typed);
        assert_near(number(&mut w, id, cell_name), value, cell_name);
        assert_eq!(shown_in(&w, field), shown, "{field} `{typed}`");
    }
    assert_eq!(cell(&mut w, id, "RotationType")["value"].as_f64().unwrap_or(0.0), 0.0, "an angle or a distance gives no type");
}

#[test]
fn a_3d_value_that_is_no_number_is_refused_in_words() {
    let (mut w, id) = window_in(FORMAT_3D);
    let before = steps(&w);
    for field in ["pane.format.bevel.top.width", "pane.format.bevel.angle"] {
        for typed in ["wide", "nan", "inf"] {
            type_in(&mut w, field, typed);
            assert!(w.state().pane_field_refusal(field).is_some(), "{field} `{typed}` is refused");
        }
    }
    click_on(&mut w, &format!("pane.format.effects.{FORMAT_3D}"));
    open_section(&mut w, ROTATION_3D);
    for field in ["pane.format.rotation.x", "pane.format.rotation.perspective", "pane.format.rotation.ground"] {
        type_in(&mut w, field, "north");
        assert!(w.state().pane_field_refusal(field).is_some(), "{field} is refused");
    }
    assert_eq!(steps(&w), before, "nothing was written");
    assert!(look(&mut w, id)["bevel"].is_null());
    assert_eq!(w.state().ui_panics(), 0);
}

// ---- the spinner buttons and the check box ----------------------------------------------------------------------------------------------

#[test]
fn a_spinner_button_steps_by_one_point_and_stops_at_the_ends_of_the_range() {
    let (mut w, id) = window_in(FORMAT_3D);
    let (down, up) = ("pane.format.bevel.top.width.down", "pane.format.bevel.top.width.up");
    assert!(!is_enabled(&w, down), "no step below none");
    click_on(&mut w, up);
    assert_near(number(&mut w, id, "BevelTopWidth"), 1.0 / 72.0, "BevelTopWidth");
    type_in(&mut w, "pane.format.bevel.top.width", "1584");
    assert!(!is_enabled(&w, up), "no step past 1584");
    click_on(&mut w, down);
    assert_near(number(&mut w, id, "BevelTopWidth"), 1583.0 / 72.0, "BevelTopWidth");
    // The lighting angle steps 10 degrees and goes round.
    click_on(&mut w, "pane.format.bevel.angle.down");
    assert_near(number(&mut w, id, "BevelLightingAngle"), 350.0, "BevelLightingAngle");
    click_on(&mut w, "pane.format.bevel.angle.up");
    assert_near(number(&mut w, id, "BevelLightingAngle"), 0.0, "BevelLightingAngle");
}

#[test]
fn the_distance_from_the_ground_steps_both_ways() {
    let (mut w, id) = window_in(ROTATION_3D);
    click_on(&mut w, "pane.format.rotation.ground.down");
    assert_near(number(&mut w, id, "DistanceFromGround"), -1.0 / 72.0, "DistanceFromGround");
    click_on(&mut w, "pane.format.rotation.ground.up");
    click_on(&mut w, "pane.format.rotation.ground.up");
    assert_near(number(&mut w, id, "DistanceFromGround"), 1.0 / 72.0, "DistanceFromGround");
}

#[test]
fn keep_text_flat_is_a_check_box_that_writes_its_cell() {
    let (mut w, id) = window_in(ROTATION_3D);
    let name = "pane.format.rotation.keep_text_flat";
    let before = steps(&w);
    click_on(&mut w, name);
    assert_near(number(&mut w, id, "KeepTextFlat"), 1.0, "KeepTextFlat");
    click_on(&mut w, name);
    assert_near(number(&mut w, id, "KeepTextFlat"), 0.0, "KeepTextFlat");
    assert_eq!(steps(&w), before + 2);
}

/// With shapes that differ the number is blank, the buttons are quiet, no tile is marked and a value given then writes both.
#[test]
fn two_shapes_that_differ_show_a_blank_field_and_a_value_writes_both() {
    let (mut w, first, second) = window_with_two_shapes();
    run_command(&mut w, "shape.bevel", json!({"ids": [first], "top": "round", "top_width": 6, "material": "matte"}));
    run_command(&mut w, "shape.bevel", json!({"ids": [second], "top": "angle", "top_width": 9, "material": "matte"}));
    run_command(&mut w, "shape.rotation_3d", json!({"ids": [first], "x": 20, "keep_text_flat": true}));
    w.rest();
    open_section(&mut w, FORMAT_3D);
    assert_eq!(shown_in(&w, "pane.format.bevel.top.width"), "");
    assert_eq!(shown_in(&w, "pane.format.bevel.top.presets"), "", "no tile is marked");
    assert_eq!(shown_in(&w, "pane.format.bevel.material"), "Matte", "the materials agree");
    assert!(!is_enabled(&w, "pane.format.bevel.top.width.up"), "there is no value to step from");
    let before = steps(&w);
    type_in(&mut w, "pane.format.bevel.top.width", "11");
    assert_near(number(&mut w, first, "BevelTopWidth"), 11.0 / 72.0, "first");
    assert_near(number(&mut w, second, "BevelTopWidth"), 11.0 / 72.0, "second");
    assert_eq!(steps(&w), before + 1, "one step for both");
    click_on(&mut w, &format!("pane.format.effects.{FORMAT_3D}"));
    open_section(&mut w, ROTATION_3D);
    assert_eq!(shown_in(&w, "pane.format.rotation.x"), "");
    assert!(!is_enabled(&w, "pane.format.rotation.x.left"), "there is no value to step from");
    let before = steps(&w);
    click_on(&mut w, "pane.format.rotation.keep_text_flat");
    assert_near(number(&mut w, first, "KeepTextFlat"), 1.0, "first");
    assert_near(number(&mut w, second, "KeepTextFlat"), 1.0, "second: the mixed box turns on for all");
    assert_eq!(steps(&w), before + 1, "one step for both");
}

#[test]
fn the_rotation_presets_button_says_no_rotation_or_custom_and_its_tile_takes_the_turn_away() {
    let (mut w, id) = window_in(ROTATION_3D);
    let presets = "pane.format.rotation.presets";
    run_command(&mut w, "format.rotation3d", json!({"x": 30, "perspective": 20, "keep_text_flat": true}));
    w.rest();
    assert_eq!(shown_in(&w, presets), "Custom");
    click_on(&mut w, presets);
    assert!(drawn(&w, &format!("{presets}.0")), "the gallery has its No tile");
    assert!(!drawn(&w, &format!("{presets}.1")), "and no other until the tiles are measured");
    let before = steps(&w);
    click_on(&mut w, &format!("{presets}.0"));
    assert_eq!(steps(&w), before + 1, "one undo step");
    for name in ["RotationType", "RotationXAngle", "Perspective"] {
        assert_near(number(&mut w, id, name), 0.0, name);
    }
    assert_near(number(&mut w, id, "KeepTextFlat"), 1.0, "No Rotation leaves the rest");
    assert_eq!(shown_in(&w, presets), "No Rotation");
}

// ---- looking writes nothing, and nothing selected ---------------------------------------------------------------------------------------

#[test]
fn showing_the_two_sections_writes_nothing() {
    let (mut w, id) = window_with_a_shape();
    run_command(
        &mut w,
        "shape.bevel",
        json!({"ids": [id], "top": "round", "top_width": 6.5, "depth_size": 2.5, "lighting_angle": 33.5, "material": "metal"}),
    );
    run_command(&mut w, "shape.rotation_3d", json!({"ids": [id], "x": 33.5, "y": 0.5, "perspective": 10.5, "distance_from_ground": -2.5}));
    let before = steps(&w);
    for place in [FORMAT_3D, ROTATION_3D] {
        open_section(&mut w, place);
        for _ in 0..4 {
            w.step();
        }
        click_on(&mut w, &format!("pane.format.effects.{place}"));
    }
    assert_eq!(steps(&w), before, "the pane sent nothing");
    assert_near(number(&mut w, id, "BevelTopWidth"), 6.5 / 72.0, "BevelTopWidth");
    assert_near(number(&mut w, id, "BevelLightingAngle"), 33.5, "BevelLightingAngle");
    assert_degrees(&mut w, id, "RotationYAngle", 0.5);
}

#[test]
fn the_3d_controls_are_quiet_with_nothing_selected() {
    let (mut w, _) = window_with_a_shape();
    open_section(&mut w, FORMAT_3D);
    w.state_mut().select(&[]);
    w.rest();
    for control in [
        "top.presets",
        "top.width",
        "top.width.up",
        "bottom.presets",
        "depth.colour",
        "contour.size",
        "material",
        "lighting",
        "angle",
        "angle.up",
        "reset",
    ] {
        let name = format!("pane.format.bevel.{control}");
        assert!(!is_enabled(&w, &name), "{name} is quiet");
    }
    click_on(&mut w, &format!("pane.format.effects.{FORMAT_3D}"));
    open_section(&mut w, ROTATION_3D);
    for control in ["presets", "x", "x.left", "perspective.widen", "keep_text_flat", "ground", "reset"] {
        let name = format!("pane.format.rotation.{control}");
        assert!(!is_enabled(&w, &name), "{name} is quiet");
    }
}

// ---- pictures ---------------------------------------------------------------------------------------------------------------------------

/// Pictures of the two sections and of their galleries, at 100 and 150 percent, light and dark, wide and narrow, written to the folder `EFFECTS_DUMP` names, for a person
/// to look at. Not a test of anything.
#[test]
#[ignore = "writes pictures of the 3-D Format and 3-D Rotation sections to EFFECTS_DUMP, for a person to look at"]
fn a_look_at_the_3d_sections() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("EFFECTS_DUMP").expect("EFFECTS_DUMP names the folder to write to"));
    for (ppp, scale) in [(1.0_f32, "100"), (1.5, "150")] {
        for (theme, width, height) in [("light", 1280.0_f32, 900.0_f32), ("dark", 1280.0, 900.0), ("light", 760.0, 560.0)] {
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
            let shape = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": 4.0, "y": 5.0})).unwrap();
            let id = shape["id"].as_u64().unwrap();
            w.rest();
            run_command(&mut w, "edit.select", json!({"ids": [id]}));
            run_command(&mut w, "shape.format", json!({"ids": [id], "page": page, "fill": "#4a86c8"}));
            run_command(&mut w, "format.options", json!({"tab": "Effects"}));
            let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{scale}-{theme}-{width}-{name}.png")), paint(w, &textures));
            click_on(&mut w, "pane.format.effects.0");
            run_command(&mut w, "format.options", json!({"section": "3-D Format"}));
            w.rest();
            shot(&w, "format-start");
            run_command(
                &mut w,
                "shape.bevel",
                json!({"ids": [id], "top": "round", "top_width": 6, "top_height": 5, "bottom": "angle", "depth_colour": "#305080",
                       "depth_size": 12, "contour_colour": "#e8741c", "contour_size": 2, "material": "plastic", "lighting": "sunrise", "lighting_angle": 45}),
            );
            w.rest();
            shot(&w, "format-set");
            for gallery in ["top.presets", "material", "lighting"] {
                let name = format!("pane.format.bevel.{gallery}");
                // A gallery below the foot of a small window is not opened: a press there would land on something else.
                if drawn(&w, &name) && rect_of(&w, &name).bottom() < height - 30.0 {
                    click_on(&mut w, &name);
                    shot(&w, &format!("gallery-{}", gallery.replace('.', "-")));
                    crate::editing::key(&mut w, egui::Key::Escape, egui::Modifiers::NONE);
                    w.rest();
                }
            }
            // The Escape that shut the last gallery may have dropped the selection.
            run_command(&mut w, "edit.select", json!({"ids": [id]}));
            click_on(&mut w, &format!("pane.format.effects.{FORMAT_3D}"));
            run_command(&mut w, "format.options", json!({"section": "3-D Rotation"}));
            w.rest();
            shot(&w, "rotation-start");
            run_command(&mut w, "shape.rotation_3d", json!({"ids": [id], "x": 30, "y": 340, "z": 10, "perspective": 45, "keep_text_flat": true}));
            w.rest();
            shot(&w, "rotation-set");
            let other = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": 7.0, "y": 5.0})).unwrap();
            let other = other["id"].as_u64().unwrap();
            run_command(&mut w, "edit.select", json!({"ids": [id, other]}));
            run_command(&mut w, "format.options", json!({"section": "3-D Rotation"}));
            w.rest();
            shot(&w, "rotation-mixed");
        }
    }
}
