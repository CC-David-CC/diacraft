//! The Reflection, Glow and Soft Edges sections of the Format Shape pane's Effects tab.
//! The pointer and the keyboard are given to egui as a person's would be; what is checked is the cells the commands
//! wrote, the undo history and the elements the window drew.

use egui::{Key, Modifiers, Pos2, Rect, vec2};
use egui_kittest::kittest::Queryable;
use serde_json::{Value, json};

use crate::editing::{drag_tile_to, edit_window, key, shape_ids, type_text};
use crate::saving::ctrl;
use crate::support::{Rest, Window, button, click, drag, elements_named, move_to, run_command};

const WIDE: [f32; 2] = [1280.0, 900.0];

/// The three sections this task adds: the section's number among the six, the pane's name of its controls, its heading, the item of its sub-menu that takes the effect away
/// as the Presets button names it, and the engine's command.
const SECTIONS: [(usize, &str, &str, &str, &str); 3] = [
    (1, "reflection", "Reflection", "No Reflection", "shape.reflection"),
    (2, "glow", "Glow", "No Glow", "shape.glow"),
    (3, "soft_edges", "Soft Edges", "No Soft Edges", "shape.soft_edges"),
];

pub(crate) fn page_id(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().id
}

pub(crate) fn rect_of(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

pub(crate) fn drawn(w: &Window, name: &str) -> bool {
    w.state().element(name).is_some()
}

pub(crate) fn is_enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

pub(crate) fn click_on(w: &mut Window, name: &str) {
    let at = rect_of(w, name).center();
    click(w, at);
    w.rest();
}

/// Types `text` in the field `name` and ends it with Enter: one value, as a person types it.
pub(crate) fn type_in(w: &mut Window, name: &str, text: &str) {
    click_on(w, name);
    key(w, Key::A, ctrl());
    type_text(w, text);
    key(w, Key::Enter, Modifiers::NONE);
}

pub(crate) fn shown_in(w: &Window, name: &str) -> String {
    w.state().pane_field_text(name).unwrap_or_else(|| panic!("{name} was not drawn")).to_owned()
}

pub(crate) fn steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

pub(crate) fn cell(w: &mut Window, id: u32, name: &str) -> Value {
    let page = page_id(w);
    w.state_mut().execute("sheet.cell", &json!({"id": id, "page": page, "cell": name})).unwrap_or_else(|e| panic!("{name}: {e}"))
}

pub(crate) fn number(w: &mut Window, id: u32, name: &str) -> f64 {
    cell(w, id, name)["value"].as_f64().unwrap_or_else(|| panic!("{name} has no number"))
}

/// What `shape.formatting` says of shape `id` now.
pub(crate) fn look(w: &mut Window, id: u32) -> Value {
    let page = page_id(w);
    w.state_mut().execute("shape.formatting", &json!({"ids": [id], "page": page})).unwrap()["shapes"][0].clone()
}

pub(crate) fn assert_near(got: f64, want: f64, what: &str) {
    assert!((got - want).abs() < 1.0e-6, "{what}: {got} is not {want}");
}

/// A rectangle dropped at (4, 5) and selected, with the Format Shape pane on its Effects tab.
pub(crate) fn window_with_a_shape() -> (Window, u32) {
    let mut w = edit_window(WIDE);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    let id = shape_ids(&w)[0];
    run_command(&mut w, "format.options", json!({"tab": "Effects"}));
    w.rest();
    (w, id)
}

/// Two rectangles selected, the Effects tab on view.
pub(crate) fn window_with_two_shapes() -> (Window, u32, u32) {
    let (mut w, first) = window_with_a_shape();
    drag_tile_to(&mut w, "Rectangle", 6.0, 5.0);
    let second = shape_ids(&w).into_iter().find(|id| *id != first).unwrap();
    run_command(&mut w, "edit.select", json!({"ids": [first, second]}));
    w.rest();
    (w, first, second)
}

/// Closes Shadow, so that the section opened after it is near the top of the pane, and opens section `place`.
pub(crate) fn open_section(w: &mut Window, place: usize) {
    if drawn(w, "pane.format.effects.0.body") {
        click_on(w, "pane.format.effects.0");
    }
    if !drawn(w, &format!("pane.format.effects.{place}.body")) {
        click_on(w, &format!("pane.format.effects.{place}"));
    }
    assert!(drawn(w, &format!("pane.format.effects.{place}.body")), "section {place} is open");
}

/// Presses at the left end of the slider `name`, goes along it by each share of its width of `path` (0 is the left end), and lets go at the last.
fn drag_along(w: &mut Window, name: &str, path: &[f32]) {
    let rail = rect_of(w, name);
    // A share of 0 or less is a little past the left end, where the slider holds the least it can say.
    let at = |share: f32| Pos2::new(if share > 0.0 { rail.left() + rail.width() * share } else { rail.left() - 8.0 }, rail.center().y);
    let from = rail.left_center() + vec2(2.0, 0.0);
    for _ in 0..3 {
        move_to(w, from);
    }
    button(w, from, true);
    for share in path {
        move_to(w, at(*share));
        move_to(w, at(*share));
    }
    button(w, at(*path.last().unwrap_or(&0.0)), false);
    w.rest();
}

// ---- the sections and the options items ----------------------------------------------------------------------------

#[test]
fn the_effects_tab_has_the_three_sections_closed_and_a_press_on_a_heading_opens_one() {
    let (mut w, _) = window_with_a_shape();
    for (place, ..) in SECTIONS {
        assert!(drawn(&w, &format!("pane.format.effects.{place}")), "section {place} has a heading");
        assert!(!drawn(&w, &format!("pane.format.effects.{place}.body")), "section {place} starts closed");
    }
    assert!(drawn(&w, "pane.format.effects.0.body"), "Shadow starts open");
    let names: Vec<String> =
        elements_named(&w, "pane.format.effects.").into_iter().map(|(name, ..)| name).filter(|n| !n.ends_with(".body")).collect();
    assert_eq!(
        names,
        [
            "pane.format.effects.0",
            "pane.format.effects.1",
            "pane.format.effects.2",
            "pane.format.effects.3",
            "pane.format.effects.4",
            "pane.format.effects.5"
        ]
    );
    let tops: Vec<f32> = names.iter().map(|n| rect_of(&w, n).top()).collect();
    assert!(tops.windows(2).all(|p| p[0] < p[1]), "Shadow, Reflection, Glow, Soft Edges, 3-D Format, 3-D Rotation, top to bottom: {tops:?}");
    open_section(&mut w, 2);
    assert!(drawn(&w, "pane.format.glow.size"));
    click_on(&mut w, "pane.format.effects.2");
    assert!(!drawn(&w, "pane.format.glow.size"), "a second press closes it");
}

#[test]
fn each_of_the_three_options_items_opens_the_pane_at_its_section() {
    let mut w = edit_window(WIDE);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    run_command(&mut w, "window.tab", json!({"tab": "Home"}));
    w.rest();
    for (place, parent, item, control) in [
        (1, "ReflectionGallery", "ReflectionsMoreOptions", "pane.format.reflection.presets"),
        (2, "ObjectEffectGlowGallery", "GlowsMoreOptions", "pane.format.glow.presets"),
        (3, "ObjectEffectSoftEdgesGallery", "SoftEdgesMoreOptions", "pane.format.soft_edges.presets"),
    ] {
        run_command(&mut w, "window.pane", json!({"pane": "format_shape", "shown": false}));
        w.rest();
        click_on(&mut w, "ribbon.Home.ShapeEffectsMenu");
        click_on(&mut w, &format!("menu.{parent}"));
        assert!(is_enabled(&w, &format!("menu.{item}")), "{item} is not greyed");
        click_on(&mut w, &format!("menu.{item}"));
        assert!(drawn(&w, "pane.format.tab.effects"), "{item}: the pane is open on Effects");
        assert!(drawn(&w, &format!("pane.format.effects.{place}.body")) && drawn(&w, control), "{item}: section {place} is open");
        assert!(drawn(&w, "pane.format.effects.0.body"), "{item}: Shadow stays as it was");
    }
    // A section the tab does not have is refused in words, and the refusal lists those it has.
    let words = w.state_mut().execute("format.options", &json!({"section": "Sparkle"})).unwrap_err().to_string();
    assert!(words.contains("Shadow, Reflection, Glow, Soft Edges, 3-D Format, 3-D Rotation"), "{words}");
}

// ---- the controls -------------------------------------------------------------------------------------------------

#[test]
fn each_section_has_the_specs_controls_in_order_and_they_work_on_a_shape_with_no_effect() {
    let (mut w, id) = window_with_a_shape();
    for (place, name, controls) in [
        (1, "reflection", &["presets", "transparency", "size", "blur", "distance"][..]),
        (2, "glow", &["presets", "colour", "size", "transparency"][..]),
        (3, "soft_edges", &["presets", "size"][..]),
    ] {
        open_section(&mut w, place);
        let mut last = f32::NEG_INFINITY;
        for control in controls {
            let element = format!("pane.format.{name}.{control}");
            assert!(is_enabled(&w, &element), "{element} works on a shape with no effect");
            let top = rect_of(&w, &element).top();
            assert!(top > last, "{element} is below the control before it");
            last = top;
        }
        // Every field has a slider and a spinner's two buttons.
        for control in controls.iter().filter(|c| !matches!(**c, "presets" | "colour")) {
            for part in ["slider", "down", "up"] {
                let element = format!("pane.format.{name}.{control}.{part}");
                assert!(drawn(&w, &element), "{element}");
            }
        }
        click_on(&mut w, &format!("pane.format.effects.{place}"));
    }
    assert!(look(&mut w, id)["glow"].is_null(), "opening and reading changes nothing");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The fields of a shape with no effect show none, in the units.
#[test]
fn a_shape_with_no_effect_shows_zero_in_every_field() {
    let (mut w, _) = window_with_a_shape();
    open_section(&mut w, 1);
    assert_eq!(shown_in(&w, "pane.format.reflection.transparency"), "0%");
    assert_eq!(shown_in(&w, "pane.format.reflection.size"), "0%");
    assert_eq!(shown_in(&w, "pane.format.reflection.blur"), "0 pt");
    assert_eq!(shown_in(&w, "pane.format.reflection.distance"), "0 pt");
    open_section(&mut w, 2);
    assert_eq!(shown_in(&w, "pane.format.glow.size"), "0 pt");
    assert_eq!(shown_in(&w, "pane.format.glow.transparency"), "0%");
    open_section(&mut w, 3);
    assert_eq!(shown_in(&w, "pane.format.soft_edges.size"), "0 pt");
}

/// Through the pane: a size past the range is held to it, and the box shows what was written.
#[test]
fn typing_200_in_glow_size_shows_150_pt_and_writes_150_pt() {
    let (mut w, id) = window_with_a_shape();
    open_section(&mut w, 2);
    let before = steps(&w);
    type_in(&mut w, "pane.format.glow.size", "200");
    assert_near(number(&mut w, id, "GlowSize"), 150.0 / 72.0, "GlowSize");
    assert_eq!(shown_in(&w, "pane.format.glow.size"), "150 pt");
    assert_eq!(steps(&w), before + 1, "one undo step");
    assert!(w.state().pane_field_refusal("pane.format.glow.size").is_none(), "held, not refused");
    // Typed again it changes nothing: no step.
    type_in(&mut w, "pane.format.glow.size", "999");
    assert_eq!(steps(&w), before + 1, "a call that changes nothing makes no step");
}

/// Every field holds to its cell's range.
#[test]
fn every_field_is_held_to_the_range_of_its_cell() {
    let (mut w, id) = window_with_a_shape();
    for (place, field, typed, cell_name, value, shown) in [
        (1, "reflection.transparency", "150", "ReflectionTrans", 1.0, "100%"),
        (1, "reflection.size", "150", "ReflectionSize", 1.0, "100%"),
        (1, "reflection.blur", "101", "ReflectionBlur", 100.0 / 72.0, "100 pt"),
        (1, "reflection.distance", "400 pt", "ReflectionDist", 100.0 / 72.0, "100 pt"),
        (2, "glow.transparency", "120%", "GlowColorTrans", 1.0, "100%"),
        (3, "soft_edges.size", "150", "SoftEdgesSize", 100.0 / 72.0, "100 pt"),
    ] {
        open_section(&mut w, place);
        let name = format!("pane.format.{field}");
        type_in(&mut w, &name, typed);
        assert_near(number(&mut w, id, cell_name), value, cell_name);
        assert_eq!(shown_in(&w, &name), shown, "{name}");
        click_on(&mut w, &format!("pane.format.effects.{place}"));
    }
    // Below the range is held to its start.
    open_section(&mut w, 1);
    type_in(&mut w, "pane.format.reflection.blur", "-5");
    assert_near(number(&mut w, id, "ReflectionBlur"), 0.0, "ReflectionBlur");
    assert_eq!(shown_in(&w, "pane.format.reflection.blur"), "0 pt");
}

/// A length may be typed with its unit, and the box shows it in points.
#[test]
fn a_length_typed_with_its_unit_is_taken_in_points() {
    let (mut w, id) = window_with_a_shape();
    open_section(&mut w, 2);
    type_in(&mut w, "pane.format.glow.size", "0.5 in");
    assert_near(number(&mut w, id, "GlowSize"), 0.5, "GlowSize");
    assert_eq!(shown_in(&w, "pane.format.glow.size"), "36 pt");
}

/// A screen reader hears what the swatch is for, not the key of the parameter it sends.
#[test]
fn the_glow_colour_swatch_is_named_for_the_glow() {
    let (mut w, _) = window_with_a_shape();
    open_section(&mut w, 2);
    w.get_by_label("Color of the glow");
}

/// Text that is no number is refused in words, and nothing is written.
#[test]
fn a_value_that_is_no_number_is_refused_in_words() {
    let (mut w, id) = window_with_a_shape();
    open_section(&mut w, 2);
    let before = steps(&w);
    for (field, typed) in [("glow.size", "wide"), ("glow.size", "nan"), ("glow.transparency", "inf")] {
        let name = format!("pane.format.{field}");
        type_in(&mut w, &name, typed);
        assert!(w.state().pane_field_refusal(&name).is_some(), "{name} `{typed}` is refused");
    }
    assert_eq!(steps(&w), before);
    assert!(look(&mut w, id)["glow"].is_null());
    assert_eq!(w.state().ui_panics(), 0);
}

/// A field of an effect that is off writes its cell and nothing else, and the pane shows it.
#[test]
fn a_field_of_an_effect_that_is_off_writes_its_cell_and_shows_it() {
    let (mut w, id) = window_with_a_shape();
    open_section(&mut w, 2);
    type_in(&mut w, "pane.format.glow.transparency", "40");
    assert_near(number(&mut w, id, "GlowColorTrans"), 0.4, "GlowColorTrans");
    assert_eq!(shown_in(&w, "pane.format.glow.transparency"), "40%");
    assert_eq!(shown_in(&w, "pane.format.glow.size"), "0 pt", "the size is untouched");
    assert!(look(&mut w, id)["glow"].is_null(), "no glow shows");
}

/// The Color swatch is the Shadow section's picker: a Standard colour is a fixed colour, More Colors opens the Colors dialog for the glow.
#[test]
fn the_glow_colour_is_picked_from_the_palette_and_the_colors_dialog() {
    let (mut w, id) = window_with_a_shape();
    open_section(&mut w, 2);
    let before = steps(&w);
    click_on(&mut w, "pane.format.glow.colour");
    let swatch = elements_named(&w, "palette.glow_colour.standard.").into_iter().next().expect("the palette has standard colours").0;
    let hex = swatch.rsplit('.').next().unwrap().to_owned();
    click_on(&mut w, &swatch);
    let formula = cell(&mut w, id, "GlowColor")["formula"].as_str().unwrap_or_default().to_ascii_uppercase();
    let (r, g, b) =
        (u8::from_str_radix(&hex[1..3], 16).unwrap(), u8::from_str_radix(&hex[3..5], 16).unwrap(), u8::from_str_radix(&hex[5..7], 16).unwrap());
    assert_eq!(formula, format!("RGB({r},{g},{b})"), "the swatch wrote its colour");
    assert_eq!(steps(&w), before + 1, "one undo step");
    // The dialog takes the glow as a target and is on its colour.
    run_command(&mut w, "window.colorsDialog", json!({"target": "glow_colour"}));
    let state = w.state().window_state()["colorsDialog"].clone();
    assert_eq!(state["target"], "glow_colour", "{state}");
    assert_eq!(state["current"].as_str().map(str::to_ascii_lowercase), Some(hex.to_ascii_lowercase()), "{state}");
}

#[test]
fn a_preset_button_says_no_effect_or_custom_and_its_no_tile_takes_the_effect_away() {
    let (mut w, id) = window_with_a_shape();
    for (place, name, _, none, command) in SECTIONS {
        open_section(&mut w, place);
        let presets = format!("pane.format.{name}.presets");
        let tile = format!("{presets}.0");
        assert_eq!(shown_in(&w, &presets), none, "{name}: no effect");
        run_command(&mut w, command, json!({"ids": [id], "size": 8}));
        w.rest();
        assert_eq!(shown_in(&w, &presets), "Custom", "{name}: an effect that matches no tile");
        let before = steps(&w);
        click_on(&mut w, &presets);
        assert!(drawn(&w, &tile), "{name}: the gallery has its No tile");
        assert!(!drawn(&w, &format!("{presets}.1")), "{name}: and no other until the tiles are measured");
        click_on(&mut w, &tile);
        assert_eq!(steps(&w), before + 1, "{name}: one undo step");
        assert_eq!(shown_in(&w, &presets), none, "{name}");
        click_on(&mut w, &format!("pane.format.effects.{place}"));
    }
}

#[test]
fn a_spinner_button_steps_one_and_stops_at_the_ends_of_the_range() {
    let (mut w, id) = window_with_a_shape();
    open_section(&mut w, 2);
    assert!(!is_enabled(&w, "pane.format.glow.size.down"), "no step below none");
    click_on(&mut w, "pane.format.glow.size.up");
    assert_near(number(&mut w, id, "GlowSize"), 1.0 / 72.0, "GlowSize");
    assert_eq!(shown_in(&w, "pane.format.glow.size"), "1 pt");
    type_in(&mut w, "pane.format.glow.size", "150");
    assert!(!is_enabled(&w, "pane.format.glow.size.up"), "no step past 150");
    click_on(&mut w, "pane.format.glow.size.down");
    assert_near(number(&mut w, id, "GlowSize"), 149.0 / 72.0, "GlowSize");
    click_on(&mut w, "pane.format.glow.transparency.up");
    assert_near(number(&mut w, id, "GlowColorTrans"), 0.01, "GlowColorTrans");
}

// ---- sliders ---------------------------------------------------------------------------------------------------------

/// A slider drag shows its value on the page as it goes and is one undo step.
#[test]
fn a_slider_drag_is_one_undo_step_that_shows_as_it_goes() {
    let (mut w, id) = window_with_a_shape();
    open_section(&mut w, 2);
    let before = steps(&w);
    let rail = rect_of(&w, "pane.format.glow.size.slider");
    for _ in 0..3 {
        move_to(&mut w, rail.left_center() + vec2(2.0, 0.0));
    }
    button(&mut w, rail.left_center() + vec2(2.0, 0.0), true);
    move_to(&mut w, rail.center());
    move_to(&mut w, rail.center());
    let during = number(&mut w, id, "GlowSize") * 72.0;
    assert!(during > 40.0 && during < 110.0, "the value shows on the page during the drag: {during}");
    move_to(&mut w, rail.left_center() + vec2(rail.width() * 0.75, 0.0));
    button(&mut w, rail.left_center() + vec2(rail.width() * 0.75, 0.0), false);
    w.rest();
    let after = number(&mut w, id, "GlowSize") * 72.0;
    assert!(after > during, "the value followed the pointer: {after}");
    assert_eq!(steps(&w), before + 1, "the whole drag is one step");
    run_command(&mut w, "edit.undo", json!({}));
    assert!(look(&mut w, id)["glow"].is_null(), "one undo takes the whole drag back");
}

#[test]
fn every_slider_covers_the_range_of_its_cell() {
    let (mut w, id) = window_with_a_shape();
    for (place, field, cell_name, end) in [
        (1, "reflection.transparency", "ReflectionTrans", 1.0),
        (1, "reflection.size", "ReflectionSize", 1.0),
        (1, "reflection.blur", "ReflectionBlur", 100.0 / 72.0),
        (1, "reflection.distance", "ReflectionDist", 100.0 / 72.0),
        (2, "glow.size", "GlowSize", 150.0 / 72.0),
        (2, "glow.transparency", "GlowColorTrans", 1.0),
        (3, "soft_edges.size", "SoftEdgesSize", 100.0 / 72.0),
    ] {
        open_section(&mut w, place);
        let name = format!("pane.format.{field}.slider");
        let rail = rect_of(&w, &name);
        let before = steps(&w);
        drag(&mut w, rail.left_center() + vec2(2.0, 0.0), vec2(rail.width() + 60.0, 0.0));
        w.rest();
        assert_near(number(&mut w, id, cell_name), end, cell_name);
        assert_eq!(steps(&w), before + 1, "{name}: one step");
        click_on(&mut w, &format!("pane.format.effects.{place}"));
    }
}

/// A drag that comes back to where it began and goes on takes back only its own steps: an earlier change stays.
#[test]
fn a_drag_back_to_the_start_takes_no_earlier_step_back() {
    let (mut w, id) = window_with_a_shape();
    let page = page_id(&w);
    run_command(&mut w, "shape.glow", json!({"ids": [id], "size": 0}));
    run_command(&mut w, "shape.format", json!({"ids": [id], "page": page, "fill": "#ff0000"}));
    let before = steps(&w);
    open_section(&mut w, 2);
    drag_along(&mut w, "pane.format.glow.size.slider", &[0.5, 0.0, 0.5]);
    assert_eq!(look(&mut w, id)["fill"], json!("#ff0000"), "the fill set before the drag is kept");
    assert!(number(&mut w, id, "GlowSize") > 0.0, "the glow is where the pointer ended");
    assert_eq!(steps(&w), before + 1, "and the drag is one step");
}

// ---- several shapes --------------------------------------------------------------------------------------------------------

/// Two shapes with different glow sizes show a blank Size, and a value typed then writes both.
#[test]
fn two_shapes_with_different_glow_sizes_show_a_blank_size() {
    let (mut w, first, second) = window_with_two_shapes();
    run_command(&mut w, "shape.glow", json!({"ids": [first], "size": 8, "transparency": 25}));
    run_command(&mut w, "shape.glow", json!({"ids": [second], "size": 18, "transparency": 25}));
    w.rest();
    open_section(&mut w, 2);
    assert_eq!(shown_in(&w, "pane.format.glow.size"), "", "the sizes differ");
    assert_eq!(shown_in(&w, "pane.format.glow.transparency"), "25%", "the transparencies agree");
    assert_eq!(shown_in(&w, "pane.format.glow.presets"), "", "no tile is marked");
    assert!(!is_enabled(&w, "pane.format.glow.size.up"), "there is no value to step from");
    let before = steps(&w);
    type_in(&mut w, "pane.format.glow.size", "11");
    assert_near(number(&mut w, first, "GlowSize"), 11.0 / 72.0, "first");
    assert_near(number(&mut w, second, "GlowSize"), 11.0 / 72.0, "second");
    assert_eq!(steps(&w), before + 1, "one step for both");
}

// ---- looking writes nothing ----------------------------------------------------------------------------------------------------------

/// A value a slider's steps cannot say (a half, from a program or a file) is left alone while the pane only shows it.
#[test]
fn showing_a_value_between_the_sliders_steps_writes_nothing() {
    let (mut w, id) = window_with_a_shape();
    run_command(&mut w, "shape.glow", json!({"ids": [id], "size": 8.5, "transparency": 33.5}));
    run_command(&mut w, "shape.soft_edges", json!({"ids": [id], "size": 2.5}));
    run_command(&mut w, "shape.reflection", json!({"ids": [id], "size": 50.5, "transparency": 10.5, "blur": 0.5, "distance": 4.5}));
    let before = steps(&w);
    for (place, ..) in SECTIONS {
        open_section(&mut w, place);
        for _ in 0..4 {
            w.step();
        }
        click_on(&mut w, &format!("pane.format.effects.{place}"));
    }
    assert_eq!(steps(&w), before, "the pane sent nothing");
    assert_near(number(&mut w, id, "GlowSize"), 8.5 / 72.0, "GlowSize");
    assert_near(number(&mut w, id, "GlowColorTrans"), 0.335, "GlowColorTrans");
    assert_near(number(&mut w, id, "ReflectionDist"), 4.5 / 72.0, "ReflectionDist");
}

/// With nothing selected every control is quiet.
#[test]
fn the_controls_are_quiet_with_nothing_selected() {
    let (mut w, _) = window_with_a_shape();
    open_section(&mut w, 2);
    w.state_mut().select(&[]);
    w.rest();
    for control in ["presets", "colour", "size", "size.slider", "size.down", "size.up", "transparency", "transparency.slider"] {
        let name = format!("pane.format.glow.{control}");
        assert!(!is_enabled(&w, &name), "{name} is quiet");
    }
}

// ---- pictures ------------------------------------------------------------------------------------------------------------------------

/// Pictures of the three sections with an effect on, at 100 and 150 percent, light and dark, written to the folder `EFFECTS_DUMP` names, for a person to look at. Not a test
/// of anything.
#[test]
#[ignore = "writes pictures of the Reflection, Glow and Soft Edges sections to EFFECTS_DUMP, for a person to look at"]
fn a_look_at_the_three_effect_sections() {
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
            run_command(&mut w, "edit.select", json!({"ids": [id]}));
            run_command(&mut w, "shape.format", json!({"ids": [id], "page": page, "fill": "#4a86c8"}));
            run_command(&mut w, "format.options", json!({"tab": "Effects"}));
            let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{scale}-{theme}-{width}-{name}.png")), paint(w, &textures));
            click_on(&mut w, "pane.format.effects.0");
            run_command(&mut w, "shape.glow", json!({"ids": [id], "size": 11, "colour": "#e8741c", "transparency": 20}));
            run_command(&mut w, "format.options", json!({"section": "Glow"}));
            w.rest();
            shot(&w, "glow");
            run_command(&mut w, "shape.glow", json!({"ids": [id], "preset": "none"}));
            run_command(&mut w, "shape.soft_edges", json!({"ids": [id], "size": 12}));
            click_on(&mut w, "pane.format.effects.2");
            run_command(&mut w, "format.options", json!({"section": "Soft Edges"}));
            w.rest();
            shot(&w, "soft-edges");
            run_command(&mut w, "shape.soft_edges", json!({"ids": [id], "preset": "none"}));
            run_command(&mut w, "shape.reflection", json!({"ids": [id], "size": 55, "transparency": 40, "distance": 4, "blur": 1}));
            click_on(&mut w, "pane.format.effects.3");
            run_command(&mut w, "format.options", json!({"section": "Reflection"}));
            w.rest();
            shot(&w, "reflection");
            // All three open, and two shapes that differ.
            click_on(&mut w, "pane.format.effects.2");
            click_on(&mut w, "pane.format.effects.3");
            w.rest();
            shot(&w, "all-open");
            let other = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": 7.0, "y": 5.0})).unwrap();
            let other = other["id"].as_u64().unwrap();
            run_command(&mut w, "shape.glow", json!({"ids": [other], "size": 18}));
            run_command(&mut w, "edit.select", json!({"ids": [id, other]}));
            run_command(&mut w, "format.options", json!({"section": "Glow"}));
            w.rest();
            shot(&w, "mixed");
            click_on(&mut w, "pane.format.glow.colour");
            shot(&w, "colour-menu");
        }
    }
}
