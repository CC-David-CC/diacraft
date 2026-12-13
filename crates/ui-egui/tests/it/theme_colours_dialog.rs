//! The New Theme Colors dialog and the Custom heading of the Colors menu (driven
//! through the window). The pointer and the keys are given to egui as a person's would be; what is checked is the document the engine's commands changed and what the window drew.

use diacraft_engine::formatting::{Rgb, look_of};
use diacraft_engine::theme::{ThemePick, ThemeSlot, pick_colour};
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::theme::Tokens;
use egui::accesskit::Toggled;
use egui::{Event, Key, Modifiers, PointerButton, Pos2, Rect};
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::{Value, json};

use crate::editing::{edit_window, key, type_text};
use crate::saving::ctrl;
use crate::support::{Rest, Window, click, elements_named, input, move_to, run_command};
use crate::tall_menus::bring_into_view;
use crate::theme_color::{colour_at, design_window};

/// Tall enough for the whole Colors menu, with its custom rows, to be on the screen.
const WIDE: [f32; 2] = [1600.0, 1700.0];

/// The nine colours of vector, in the dialog's order: the six accents, Dark, Light and Background.
const HARBOUR: [(&str, &str); 9] = [
    ("accent1", "#112233"),
    ("accent2", "#223344"),
    ("accent3", "#334455"),
    ("accent4", "#445566"),
    ("accent5", "#556677"),
    ("accent6", "#667788"),
    ("dark", "#000011"),
    ("light", "#ffffee"),
    ("background", "#f0f0f0"),
];

fn harbour_colours() -> Value {
    Value::Object(HARBOUR.iter().map(|(k, v)| ((*k).to_owned(), json!(v))).collect())
}

fn rect_of(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

fn is_enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

fn click_on(w: &mut Window, name: &str) {
    let at = rect_of(w, name).center();
    click(w, at);
    w.rest();
}

fn right_click(w: &mut Window, name: &str) {
    let pos: Pos2 = rect_of(w, name).center();
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false] {
        input(w, Event::PointerButton { pos, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
    }
    w.rest();
}

fn design_tab(size: [f32; 2]) -> Window {
    let mut w = edit_window(size);
    run_command(&mut w, "window.tab", json!({"tab": "Design"}));
    w
}

fn themed_window() -> Window {
    let mut w = design_tab(WIDE);
    run_command(&mut w, "theme.apply", json!({"theme": "tidepool"}));
    w
}

fn page_id(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().id
}

fn theme_list(w: &mut Window) -> Value {
    w.state_mut().execute("theme.list", &json!({})).unwrap()
}

/// The names of the drawing's custom sets, in the order `theme.list` gives them.
fn custom_names(w: &mut Window) -> Vec<String> {
    theme_list(w)["custom_sets"].as_array().unwrap().iter().map(|s| s["name"].as_str().unwrap().to_owned()).collect()
}

fn custom_set(w: &mut Window, name: &str) -> Value {
    theme_list(w)["custom_sets"].as_array().unwrap().iter().find(|s| s["name"] == name).unwrap_or_else(|| panic!("no set {name}")).clone()
}

/// The set's nine colours as the dialog orders them.
fn colours_of_set(set: &Value) -> Vec<String> {
    let c = &set["colours"];
    let mut out: Vec<String> = c["accents"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_owned()).collect();
    out.extend(["dark", "light", "background"].map(|k| c[k].as_str().unwrap().to_owned()));
    out
}

fn dialog(w: &Window) -> Value {
    w.state().window_state()["themeColors"].clone()
}

/// The nine colours the dialog holds, in its order.
fn dialog_colours(w: &Window) -> Vec<String> {
    HARBOUR.iter().map(|(slot, _)| dialog(w)["colors"][*slot].as_str().unwrap().to_owned()).collect()
}

/// Opens the arrow of the Variants gallery and its Colors menu.
fn open_colors(w: &mut Window) {
    click_on(w, "ribbon.Design.ThemeVariantsGallery.more");
    click_on(w, "menu.ThemeColorsGallery");
    assert!(
        w.state().element("menu.ThemeColorsCreateNew").is_some() || w.state().element("menu.colors.builtin").is_some(),
        "the Colors menu is open"
    );
}

/// Variants, Colors, Create New Theme Colors...
fn open_create_new(w: &mut Window) {
    open_colors(w);
    bring_into_view(w, "menu.ThemeColorsCreateNew").expect("the row can be reached");
    assert!(is_enabled(w, "menu.ThemeColorsCreateNew"), "a themed page takes colours of its own");
    click_on(w, "menu.ThemeColorsCreateNew");
    assert!(!dialog(w).is_null(), "the dialog is open");
}

/// Types `text` into the Name box over what it held.
fn type_name(w: &mut Window, text: &str) {
    click_on(w, "themecolors.name");
    key(w, Key::A, ctrl());
    type_text(w, text);
}

/// Picks `hex` for the slot through its colour button, More Colors..., and the Hex box of the Custom tab.
fn set_colour(w: &mut Window, slot: &str, hex: &str) {
    click_on(w, &format!("themecolors.{slot}"));
    click_on(w, &format!("palette.themecolors.{slot}.more"));
    click_on(w, "colors.tab.custom");
    click_on(w, "colors.hex");
    key(w, Key::A, Modifiers::COMMAND);
    type_text(w, hex);
    key(w, Key::Enter, Modifiers::NONE);
    click_on(w, "colors.ok");
    assert!(w.state().window_state()["colorsDialog"].is_null(), "the Colors dialog closed");
    assert!(!dialog(w).is_null(), "the New Theme Colors dialog stays");
}

fn revision(w: &Window) -> u64 {
    w.state().session().revision()
}

/// How many undo steps the drawing has.
fn undo_steps(w: &Window) -> usize {
    w.state().session().history().expect("a drawing is open").undo_len()
}

fn notice(w: &Window) -> String {
    w.state().notice().unwrap_or_default().to_owned()
}

/// A rectangle filled with the theme's third accent.
fn accent3_rectangle(w: &mut Window) -> u32 {
    let page = page_id(w);
    let made = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": 3.0, "y": 4.0})).unwrap();
    let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    run_command(w, "shape.format", json!({"ids": [id], "page": page, "fill": "theme:accent3"}));
    id
}

fn fill_of(w: &Window, id: u32) -> Option<Rgb> {
    look_of(w.state().session().document().unwrap(), page_id(w), &[id]).unwrap().first().expect("the shape").fill
}

/// The set is given to the page by the command, as the dialog's first OK would leave it.
fn make_set(w: &mut Window, name: &str) {
    let page = page_id(w);
    run_command(w, "theme.colors_new", json!({"name": name, "colors": harbour_colours(), "page": page}));
}

// ---- the dialog --------------------------------------------------------------------------------------------------------------------------------

#[test]
fn create_new_opens_the_dialog_with_the_proposed_name_and_the_pages_colours() {
    let mut w = themed_window();
    let before = revision(&w);
    open_create_new(&mut w);
    let state = dialog(&w);
    assert_eq!((state["title"].as_str(), state["name"].as_str()), (Some("New Theme Colors"), Some("Custom Colors 1")));
    // The dialog starts at the nine colours the page has now.
    let page = page_id(&w);
    let doc = w.state().session().document().unwrap();
    let slots = [
        ThemeSlot::Accent(1),
        ThemeSlot::Accent(2),
        ThemeSlot::Accent(3),
        ThemeSlot::Accent(4),
        ThemeSlot::Accent(5),
        ThemeSlot::Accent(6),
        ThemeSlot::Dark,
        ThemeSlot::Light,
        ThemeSlot::Background,
    ];
    let page_colours: Vec<String> =
        slots.iter().map(|slot| pick_colour(doc, page, ThemePick { slot: *slot, tint: 0 }).expect("a themed page answers").hex()).collect();
    assert_eq!(dialog_colours(&w), page_colours);
    assert_eq!(revision(&w), before, "opening is no edit");
    // Nine colour buttons and a preview, and the three buttons.
    for (slot, _) in HARBOUR {
        assert!(w.state().element(&format!("themecolors.{slot}")).is_some(), "a button for {slot}");
    }
    for name in ["themecolors.name", "themecolors.preview", "themecolors.apply", "themecolors.ok", "themecolors.cancel"] {
        assert!(w.state().element(name).is_some(), "{name} is drawn");
    }
    // The keys of the window are not the window's while it is open.
    assert!(w.state().is_modal_open());
}

#[test]
fn the_proposed_name_is_the_least_number_no_set_of_the_drawing_has() {
    let mut w = themed_window();
    make_set(&mut w, "Custom Colors 1");
    make_set(&mut w, "custom colors 3");
    open_create_new(&mut w);
    assert_eq!(dialog(&w)["name"], "Custom Colors 2");
}

#[test]
fn filling_the_dialog_and_pressing_ok_makes_the_set_gives_it_to_the_page_and_lists_it_under_custom() {
    let mut w = themed_window();
    let id = accent3_rectangle(&mut w);
    let before = revision(&w);
    open_create_new(&mut w);
    type_name(&mut w, "Harbour");
    for (slot, hex) in HARBOUR {
        set_colour(&mut w, slot, hex);
    }
    let wanted: Vec<String> = HARBOUR.iter().map(|(_, hex)| (*hex).to_owned()).collect();
    assert_eq!(dialog_colours(&w), wanted, "what was picked is what the dialog holds");
    assert_eq!(revision(&w), before, "nothing is sent until Apply or OK");
    click_on(&mut w, "themecolors.ok");
    assert!(dialog(&w).is_null(), "OK closes the dialog: {}", dialog(&w));
    assert_eq!(revision(&w), before + 1, "one command, one step");
    assert_eq!(custom_names(&mut w), ["Harbour"]);
    assert_eq!(colours_of_set(&custom_set(&mut w, "Harbour")), wanted);
    assert_eq!(theme_list(&mut w)["page"]["custom_colors"], "Harbour");
    assert_eq!(fill_of(&w, id), Some(Rgb(0x33, 0x44, 0x55)), "the Accent 3 shape is drawn in the set's colour");

    // The Colors menu shows it under Custom, above Built-In, and marked as the page's.
    open_colors(&mut w);
    assert!(rect_of(&w, "menu.colors.custom").bottom() <= rect_of(&w, "menu.custom.Harbour").top(), "the heading is over the row");
    assert!(rect_of(&w, "menu.custom.Harbour").bottom() <= rect_of(&w, "menu.colors.builtin").top(), "Custom is above Built-In");
    assert_eq!(w.get_by_label("Harbour").accesskit_node().toggled(), Some(Toggled::True), "the page's set is marked");
    key(&mut w, Key::Escape, Modifiers::NONE);

    run_command(&mut w, "edit.undo", json!({}));
    assert!(custom_names(&mut w).is_empty(), "one undo takes the set back");
}

#[test]
fn apply_gives_the_page_the_set_and_the_dialog_stays_and_cancel_changes_nothing_done_since() {
    let mut w = themed_window();
    let before = revision(&w);
    open_create_new(&mut w);
    type_name(&mut w, "Harbour");
    click_on(&mut w, "themecolors.apply");
    assert!(!dialog(&w).is_null(), "Apply keeps the dialog open");
    assert_eq!(revision(&w), before + 1);
    assert_eq!(theme_list(&mut w)["page"]["custom_colors"], "Harbour");
    // A second Apply with nothing changed is no step.
    click_on(&mut w, "themecolors.apply");
    assert_eq!(revision(&w), before + 1);
    // A later change is an edit of the same set, not a second one.
    set_colour(&mut w, "accent1", "#010203");
    click_on(&mut w, "themecolors.apply");
    assert_eq!(custom_names(&mut w), ["Harbour"]);
    assert_eq!(colours_of_set(&custom_set(&mut w, "Harbour"))[0], "#010203");
    assert_eq!(revision(&w), before + 2);
    set_colour(&mut w, "accent1", "#040506");
    click_on(&mut w, "themecolors.cancel");
    assert!(dialog(&w).is_null());
    assert_eq!(colours_of_set(&custom_set(&mut w, "Harbour"))[0], "#010203", "Cancel keeps what Apply made");
    assert_eq!(revision(&w), before + 2);
}

#[test]
fn escape_closes_the_dialog_and_makes_nothing() {
    let mut w = themed_window();
    let before = revision(&w);
    open_create_new(&mut w);
    type_name(&mut w, "Harbour");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(dialog(&w).is_null(), "Escape is Cancel");
    assert_eq!(revision(&w), before);
    assert!(custom_names(&mut w).is_empty());
}

#[test]
fn an_empty_name_or_another_sets_name_keeps_ok_and_apply_quiet_and_says_why() {
    let mut w = themed_window();
    make_set(&mut w, "Harbour");
    let before = revision(&w);
    open_create_new(&mut w);
    assert!(is_enabled(&w, "themecolors.ok") && is_enabled(&w, "themecolors.apply"), "the proposed name is free");
    for (typed, why) in [("", "name"), ("harbour", "already")] {
        type_name(&mut w, typed);
        if typed.is_empty() {
            key(&mut w, Key::Backspace, Modifiers::NONE);
        }
        assert!(!is_enabled(&w, "themecolors.ok") && !is_enabled(&w, "themecolors.apply"), "{typed:?} keeps OK and Apply quiet");
        let said = dialog(&w)["why"].as_str().unwrap_or_default().to_lowercase();
        assert!(said.contains(why), "{typed:?}: {said:?}");
        click_on(&mut w, "themecolors.ok");
        assert!(!dialog(&w).is_null(), "a quiet OK does nothing");
    }
    assert_eq!(revision(&w), before);
}

#[test]
fn a_swatch_of_the_palette_gives_its_colour_to_the_slot_and_sends_nothing() {
    let mut w = themed_window();
    let before = revision(&w);
    open_create_new(&mut w);
    click_on(&mut w, "themecolors.accent2");
    // The window's palette: theme colours, standard colours and More Colors..., and no Use Default or No Fill.
    assert!(w.state().element("palette.themecolors.accent2.theme:accent4").is_some(), "the theme colours");
    assert!(w.state().element("palette.themecolors.accent2.more").is_some(), "More Colors...");
    assert!(w.state().element("palette.themecolors.accent2.default").is_none() && w.state().element("palette.themecolors.accent2.none").is_none());
    click_on(&mut w, "palette.themecolors.accent2.standard.#e53935");
    assert_eq!(dialog(&w)["colors"]["accent2"], "#e53935");
    assert!(w.state().element("palette.themecolors.accent2.more").is_none(), "the palette closed");
    // A theme swatch gives the colour it shows, as a plain colour.
    let page = page_id(&w);
    let accent4 = pick_colour(w.state().session().document().unwrap(), page, ThemePick { slot: ThemeSlot::Accent(4), tint: 0 }).unwrap().hex();
    click_on(&mut w, "themecolors.accent1");
    click_on(&mut w, "palette.themecolors.accent1.theme:accent4");
    assert_eq!(dialog(&w)["colors"]["accent1"], accent4.as_str());
    assert_eq!(revision(&w), before);
}

#[test]
fn a_page_with_no_theme_offers_no_new_theme_colors_and_the_command_says_why() {
    let mut w = design_tab(WIDE);
    let refused = w.state_mut().execute("window.themeColors", &json!({})).unwrap_err().to_string();
    assert!(refused.contains("has no theme"), "{refused}");
    assert!(dialog(&w).is_null());
    assert!(!is_enabled(&w, "ribbon.Design.ThemeVariantsGallery"), "the menu that holds the row is quiet");
}

#[test]
fn the_colors_dialog_takes_a_theme_slot_only_while_new_theme_colors_is_open() {
    let mut w = themed_window();
    let refused = w.state_mut().execute("window.colorsDialog", &json!({"target": "theme_accent1"})).unwrap_err().to_string();
    assert!(refused.contains("Theme Colors"), "{refused}");
    open_create_new(&mut w);
    run_command(&mut w, "window.colorsDialog", json!({"target": "theme_dark"}));
    assert_eq!(w.state().window_state()["colorsDialog"]["target"], "theme_dark");
    // Closing the New Theme Colors dialog closes the Colors dialog over it.
    run_command(&mut w, "window.themeColors", json!({"close": true}));
    assert!(dialog(&w).is_null());
    assert!(w.state().window_state()["colorsDialog"].is_null());
}

// ---- the Colors menu ---------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_drawing_with_no_set_of_its_own_has_no_custom_heading() {
    let mut w = themed_window();
    open_colors(&mut w);
    assert!(w.state().element("menu.colors.custom").is_none());
    assert!(w.state().element("menu.colors.builtin").is_some());
    assert!(elements_named(&w, "menu.custom.").is_empty());
}

/// How many corners of what is painted within `within` have the colour of a chosen row's ground.
fn chosen_corners(w: &Window, within: Rect) -> usize {
    let ground = Tokens::light().accent_soft;
    let output = w.output();
    w.ctx
        .tessellate(output.shapes.clone(), output.pixels_per_point)
        .into_iter()
        .filter_map(|clipped| match clipped.primitive {
            egui::epaint::Primitive::Mesh(mesh) => Some((mesh, within.intersect(clipped.clip_rect))),
            egui::epaint::Primitive::Callback(_) => None,
        })
        .map(|(mesh, visible)| mesh.vertices.iter().filter(|v| v.color == ground && visible.contains(v.pos)).count())
        .sum()
}

#[test]
fn a_right_click_does_not_mark_the_set_as_the_pages() {
    let mut w = themed_window();
    make_set(&mut w, "Harbour");
    make_set(&mut w, "Quay");
    open_colors(&mut w);
    right_click(&mut w, "menu.custom.Harbour");
    assert!(w.state().element("menu.customaction.edit").is_some(), "its rows are shown");
    move_to(&mut w, egui::pos2(5.0, 5.0));
    w.rest();
    assert!(chosen_corners(&w, rect_of(&w, "menu.custom.Quay").shrink(1.0)) > 0, "the page's set is marked as chosen");
    assert_eq!(chosen_corners(&w, rect_of(&w, "menu.custom.Harbour").shrink(1.0)), 0, "the set right clicked is not");
}

#[test]
fn a_press_on_a_custom_row_gives_the_page_the_set_and_the_pointer_previews_it() {
    // A window whose page and preview pictures can be read, with a rectangle at 3, 4.
    let (mut w, page_last, preview_last, _) = design_window();
    run_command(&mut w, "theme.apply", json!({"theme": "tidepool"}));
    make_set(&mut w, "Harbour");
    run_command(&mut w, "theme.color_set", json!({"set": "fennel_bank"}));
    assert_eq!(theme_list(&mut w)["page"]["custom_colors"], Value::Null);
    w.rest();
    let shown_before = colour_at(&page_last, 3.0, 4.0);
    open_colors(&mut w);
    assert_ne!(w.get_by_label("Harbour").accesskit_node().toggled(), Some(Toggled::True), "not the page's yet");
    let at = rect_of(&w, "menu.custom.Harbour").center();
    for _ in 0..4 {
        move_to(&mut w, at);
    }
    w.rest();
    assert!(w.state().canvas_report().preview, "the page shows the set before the press");
    assert_ne!(colour_at(&preview_last, 3.0, 4.0), shown_before, "in the set's colours");
    let before = revision(&w);
    click_on(&mut w, "menu.custom.Harbour");
    assert_eq!(theme_list(&mut w)["page"]["custom_colors"], "Harbour");
    assert_eq!(revision(&w), before + 1);
    assert!(w.state().element("menu.custom.Harbour").is_none(), "a row chosen closes the menu");
}

#[test]
fn the_right_click_menu_offers_apply_edit_duplicate_and_delete_and_marks_the_current_page() {
    let mut w = themed_window();
    make_set(&mut w, "Harbour");
    open_colors(&mut w);
    assert!(elements_named(&w, "menu.customaction.").is_empty(), "no rows until a right click");
    right_click(&mut w, "menu.custom.Harbour");
    let rows: Vec<String> = elements_named(&w, "menu.customaction.").into_iter().map(|(name, _, _)| name).collect();
    assert_eq!(
        rows,
        [
            "menu.customaction.apply_all",
            "menu.customaction.apply_page",
            "menu.customaction.edit",
            "menu.customaction.duplicate",
            "menu.customaction.delete"
        ]
    );
    assert_eq!(w.get_by_label("Apply to Current Page").accesskit_node().toggled(), Some(Toggled::True), "the page has the set");
}

#[test]
fn delete_of_a_set_in_use_shows_the_commands_refusal_and_after_another_set_it_deletes_in_one_step() {
    let mut w = themed_window();
    make_set(&mut w, "Harbour");
    let before = revision(&w);
    open_colors(&mut w);
    right_click(&mut w, "menu.custom.Harbour");
    bring_into_view(&mut w, "menu.customaction.delete").expect("the row can be reached");
    click_on(&mut w, "menu.customaction.delete");
    let said = notice(&w);
    assert!(said.contains("uses the theme colors `Harbour`"), "{said:?}");
    assert_eq!(revision(&w), before, "nothing changed");
    assert_eq!(custom_names(&mut w), ["Harbour"]);

    run_command(&mut w, "theme.color_set", json!({"set": "fennel_bank"}));
    let before = revision(&w);
    open_colors(&mut w);
    right_click(&mut w, "menu.custom.Harbour");
    bring_into_view(&mut w, "menu.customaction.delete").expect("the row can be reached");
    click_on(&mut w, "menu.customaction.delete");
    assert!(custom_names(&mut w).is_empty());
    assert_eq!(revision(&w), before + 1, "one step");
    open_colors(&mut w);
    assert!(w.state().element("menu.colors.custom").is_none(), "the heading goes with the last set");
    key(&mut w, Key::Escape, Modifiers::NONE);
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(custom_names(&mut w), ["Harbour"]);
}

#[test]
fn duplicate_adds_a_copy_under_the_next_free_name() {
    let mut w = themed_window();
    make_set(&mut w, "Harbour");
    let before = revision(&w);
    open_colors(&mut w);
    right_click(&mut w, "menu.custom.Harbour");
    bring_into_view(&mut w, "menu.customaction.duplicate").expect("the row can be reached");
    click_on(&mut w, "menu.customaction.duplicate");
    assert_eq!(custom_names(&mut w), ["Harbour", "Harbour 2"]);
    assert_eq!(revision(&w), before + 1);
    assert_eq!(theme_list(&mut w)["page"]["custom_colors"], "Harbour", "no page changes");
    open_colors(&mut w);
    assert!(w.state().element("menu.custom.Harbour 2").is_some());
}

#[test]
fn apply_to_current_page_and_apply_to_all_pages_send_the_set() {
    let mut w = themed_window();
    make_set(&mut w, "Harbour");
    run_command(&mut w, "theme.color_set", json!({"set": "fennel_bank"}));
    run_command(&mut w, "page.add", json!({}));
    run_command(&mut w, "theme.apply", json!({"theme": "tidepool", "scope": "all"}));
    run_command(&mut w, "theme.color_set", json!({"set": "fennel_bank", "scope": "all"}));
    let first = page_id(&w);
    run_command(&mut w, "page.select", json!({"id": first}));

    let customs = |w: &mut Window| {
        let pages: Vec<u32> = w.state().session().document().unwrap().pages.iter().map(|p| p.id).collect();
        pages
            .into_iter()
            .map(|id| w.state_mut().execute("theme.list", &json!({"page": id})).unwrap()["page"]["custom_colors"].clone())
            .collect::<Vec<_>>()
    };

    open_colors(&mut w);
    right_click(&mut w, "menu.custom.Harbour");
    bring_into_view(&mut w, "menu.customaction.apply_page").expect("the row can be reached");
    click_on(&mut w, "menu.customaction.apply_page");
    assert_eq!(customs(&mut w), [json!("Harbour"), Value::Null], "the page on view alone");

    open_colors(&mut w);
    right_click(&mut w, "menu.custom.Harbour");
    bring_into_view(&mut w, "menu.customaction.apply_all").expect("the row can be reached");
    click_on(&mut w, "menu.customaction.apply_all");
    assert_eq!(customs(&mut w), [json!("Harbour"), json!("Harbour")]);
}

#[test]
fn edit_opens_the_dialog_on_the_sets_name_and_colours_and_ok_changes_the_set_and_its_pages() {
    let mut w = themed_window();
    let id = accent3_rectangle(&mut w);
    make_set(&mut w, "Harbour");
    run_command(&mut w, "theme.color_set", json!({"set": "fennel_bank"}));
    open_colors(&mut w);
    right_click(&mut w, "menu.custom.Harbour");
    bring_into_view(&mut w, "menu.customaction.edit").expect("the row can be reached");
    click_on(&mut w, "menu.customaction.edit");
    let state = dialog(&w);
    assert_eq!((state["title"].as_str(), state["name"].as_str()), (Some("Edit Theme Colors"), Some("Harbour")));
    assert_eq!(dialog_colours(&w), HARBOUR.map(|(_, hex)| hex.to_owned()));
    let before = undo_steps(&w);
    type_name(&mut w, "Quay");
    set_colour(&mut w, "accent3", "#0a0b0c");
    click_on(&mut w, "themecolors.ok");
    assert!(dialog(&w).is_null(), "{}", dialog(&w));
    assert_eq!(custom_names(&mut w), ["Quay"]);
    assert_eq!(colours_of_set(&custom_set(&mut w, "Quay"))[2], "#0a0b0c");
    // OK gives the page the set, and edit and giving are one step.
    assert_eq!(theme_list(&mut w)["page"]["custom_colors"], "Quay");
    assert_eq!(undo_steps(&w), before + 1);
    assert_eq!(fill_of(&w, id), Some(Rgb(0x0a, 0x0b, 0x0c)));
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(custom_names(&mut w), ["Harbour"]);
    assert_eq!(theme_list(&mut w)["page"]["custom_colors"], Value::Null);
}

#[test]
fn a_refusal_stays_in_the_dialog_in_words() {
    let mut w = themed_window();
    make_set(&mut w, "Harbour");
    run_command(&mut w, "theme.color_set", json!({"set": "fennel_bank"}));
    run_command(&mut w, "window.themeColors", json!({"edit": "Harbour"}));
    // The set is deleted under the dialog, as a program could.
    run_command(&mut w, "theme.colors_delete", json!({"name": "Harbour"}));
    set_colour(&mut w, "accent1", "#010203");
    click_on(&mut w, "themecolors.ok");
    let state = dialog(&w);
    assert!(!state.is_null(), "the dialog stays");
    let said = state["error"].as_str().unwrap_or_default();
    assert!(said.contains("the drawing has no custom theme colors"), "the command's own words: {said:?}");
    assert!(w.state().element("themecolors.error").is_some(), "the words are drawn");
}

#[test]
fn the_dialog_fits_a_narrow_short_window() {
    let mut w = design_tab([560.0, 420.0]);
    run_command(&mut w, "theme.apply", json!({"theme": "tidepool"}));
    run_command(&mut w, "window.themeColors", json!({}));
    let screen = w.ctx.content_rect();
    for name in ["themecolors.ok", "themecolors.apply", "themecolors.cancel", "themecolors.name"] {
        assert!(screen.contains_rect(rect_of(&w, name)), "{name} {:?} is inside {screen:?}", rect_of(&w, name));
    }
}

/// Screens of the dialog and the menu, written to the folder `THEMECOLORS_DUMP` names: not a test of anything, but the pictures a person looks at.
#[test]
#[ignore = "writes the New Theme Colors dialog and the Colors menu to THEMECOLORS_DUMP, for a person to look at"]
fn a_look_at_the_theme_colors_dialog_and_menu() {
    use crate::stencils::{Textures, paint, save_png};
    use crate::support::fast_window_with;
    use diacraft_ui_egui::DiacraftApp;

    let dir = std::path::PathBuf::from(std::env::var_os("THEMECOLORS_DUMP").expect("THEMECOLORS_DUMP names the folder to write to"));
    for (theme, size) in [("light", [1280.0, 900.0]), ("dark", [1280.0, 900.0]), ("light", [640.0, 520.0])] {
        let textures = Textures::default();
        let session = diacraft_testkit::fixtures::landscape_session();
        let mut w = fast_window_with(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), size, textures.clone());
        w.rest();
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        run_command(&mut w, "window.tab", json!({"tab": "Design"}));
        run_command(&mut w, "theme.apply", json!({"theme": "tidepool"}));
        make_set(&mut w, "Harbour");
        make_set(&mut w, "A set of theme colors with a very long name to see the elision");
        run_command(&mut w, "window.themeColors", json!({}));
        let tag = format!("{theme}-{}", size[0] as u32);
        save_png(&dir.join(format!("dialog-{tag}.png")), paint(&w, &textures));
        if size[0] > 1000.0 {
            click_on(&mut w, "themecolors.accent1");
            save_png(&dir.join(format!("dialog-palette-{tag}.png")), paint(&w, &textures));
            key(&mut w, Key::Escape, Modifiers::NONE);
        }
        run_command(&mut w, "window.themeColors", json!({"close": true}));
        if size[0] > 1000.0 {
            open_colors(&mut w);
            right_click(&mut w, "menu.custom.Harbour");
            save_png(&dir.join(format!("menu-{tag}.png")), paint(&w, &textures));
        }
    }
}
