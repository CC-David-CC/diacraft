//! Design > Backgrounds > Backgrounds and Borders & Titles in the window. The pointer is given to egui as a person's would be; what is
//! checked is the drawing the commands changed and what the window drew.

use diacraft_doc::{Shape, TextPart};
use egui::{Key, Modifiers, Rect, Shape as Paint};
use serde_json::json;

use crate::editing::{click_at, edit_window, key, type_text};
use crate::support::{Rest, Window, click, elements_named, press, run_command};

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn click_on(w: &mut Window, name: &str) {
    let pos = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, pos);
    w.rest();
}

/// The page the first page names as its background.
fn background_of_first(w: &Window) -> Option<u32> {
    w.state().session().document().unwrap().page(1).unwrap().back_page
}

/// The shapes of a page and the members of its groups (a design is one group of its pieces).
fn shapes_of(w: &Window, page: u32) -> Vec<Shape> {
    w.state()
        .session()
        .document()
        .unwrap()
        .page(page)
        .unwrap()
        .shapes
        .iter()
        .flat_map(|s| std::iter::once(s.as_ref().clone()).chain(s.children.iter().map(|m| m.as_ref().clone())))
        .collect()
}

fn mark(shape: &Shape) -> String {
    shape
        .sheet
        .sections
        .iter()
        .find(|s| s.name.as_str() == "User")
        .and_then(|s| s.rows.iter().find(|r| r.name.as_deref() == Some("DiaCraftDecor")))
        .and_then(|r| r.cells.get("Value"))
        .and_then(|c| c.value.as_ref())
        .map_or_else(String::new, |v| v.text().to_owned())
}

fn marks(w: &Window) -> Vec<String> {
    background_of_first(w).map_or_else(Vec::new, |back| shapes_of(w, back).iter().map(mark).collect())
}

fn design_window() -> Window {
    let mut w = edit_window([1400.0, 900.0]);
    run_command(&mut w, "window.tab", json!({"tab": "Design"}));
    w
}

fn open_gallery(w: &mut Window, control: &str) {
    let direct = format!("ribbon.Design.{control}");
    if w.state().element(&direct).is_none() {
        press(w, "ribbon.Design.fold.GroupBackgrounds");
        w.rest();
    }
    press(w, &direct);
    w.rest();
}

/// The ids of a family's designs, in gallery order.
fn design_ids(w: &mut Window, family: &str) -> Vec<String> {
    let listed = w.state_mut().execute("page.designs", &json!({})).unwrap();
    listed[family].as_array().unwrap().iter().map(|d| d["id"].as_str().unwrap().to_owned()).collect()
}

/// One press and release of `key`, then the window comes to rest.
fn arrow(w: &mut Window, key: Key, times: usize) {
    for _ in 0..times {
        for pressed in [true, false] {
            w.input_mut().events.push(egui::Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE });
            w.step();
        }
    }
    for _ in 0..30 {
        w.step();
    }
    w.rest();
}

/// The rectangle the keyboard's focus is on.
fn focused_rect(w: &Window) -> Option<Rect> {
    let id = w.ctx.memory(|m| m.focused())?;
    w.ctx.read_response(id).map(|r| r.rect)
}

/// Presses Down until the focus is on the tile called `name`, and gives its rectangle.
fn focus_tile(w: &mut Window, name: &str) -> Rect {
    let target = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect;
    for _ in 0..30 {
        if focused_rect(w) == Some(target) {
            return target;
        }
        arrow(w, Key::ArrowDown, 1);
    }
    panic!("the keyboard did not reach {name}: the focus is on {:?}", focused_rect(w));
}

/// The strokes drawn on the tile at `tile`, inside or on its edge: width in tenths of a point and colour.
fn rings(w: &Window, tile: Rect) -> Vec<(u32, [u8; 4])> {
    fn walk(shape: &Paint, tile: Rect, out: &mut Vec<(u32, [u8; 4])>) {
        match shape {
            Paint::Vec(list) => list.iter().for_each(|s| walk(s, tile, out)),
            Paint::Rect(r) if r.stroke.width > 0.0 && tile.expand(0.5).contains_rect(r.rect) => {
                out.push(((r.stroke.width * 10.0).round() as u32, r.stroke.color.to_array()));
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in &w.output().shapes {
        walk(&clipped.shape, tile, &mut out);
    }
    out.sort_unstable();
    out
}

fn has_width(rings: &[(u32, [u8; 4])], width: u32) -> bool {
    rings.iter().any(|(w, _)| *w == width)
}

#[test]
fn the_backgrounds_gallery_has_a_tile_for_no_background_and_one_for_each_design_and_a_press_applies_it() {
    let mut w = design_window();
    open_gallery(&mut w, "BackgroundsGallery");
    let tiles = elements_named(&w, "menu.design.background.");
    assert_eq!(tiles.len(), 26, "No Background and 25 designs: {tiles:?}");
    assert_eq!(tiles.last().map(|t| t.0.as_str()), Some("menu.design.background.sketch-paper"), "the Sketch Paper is last");
    assert!(tiles.iter().all(|(_, _, enabled)| *enabled), "{tiles:?}");
    // The first row is the blank one, and the designs stand in board order, four across.
    let listed = w.state_mut().execute("page.designs", &json!({})).unwrap();
    let names: Vec<String> =
        listed["backgrounds"].as_array().unwrap().iter().map(|d| format!("menu.design.background.{}", d["id"].as_str().unwrap())).collect();
    assert_eq!(tiles[0].0, "menu.design.background.none");
    assert_eq!(tiles[1..].iter().map(|t| t.0.clone()).collect::<Vec<_>>(), names);
    let steps = undo_steps(&w);
    click_on(&mut w, "menu.design.background.reed-dots");
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");
    assert!(marks(&w).iter().any(|m| m == "background:reed-dots"), "{:?}", marks(&w));
    assert!(elements_named(&w, "menu.design.").is_empty(), "the menu closes");
    // No Background takes it off again.
    open_gallery(&mut w, "BackgroundsGallery");
    click_on(&mut w, "menu.design.background.none");
    assert_eq!(background_of_first(&w), None);
    assert_eq!(undo_steps(&w), steps + 2);
}

#[test]
fn the_borders_gallery_applies_a_border_with_an_editable_title_and_takes_it_off() {
    let mut w = design_window();
    open_gallery(&mut w, "BordersAndTitlesGallery");
    let tiles = elements_named(&w, "menu.design.border.");
    assert_eq!(tiles.len(), 25, "No Border and Title and 24 designs: {tiles:?}");
    assert_eq!(tiles[0].0, "menu.design.border.none");
    click_on(&mut w, "menu.design.border.harbor-docket");
    let back = background_of_first(&w).expect("a design page");
    assert!(marks(&w).iter().any(|m| m == "border:harbor-docket") && marks(&w).iter().any(|m| m == "title:harbor-docket"));

    // The design page is a tab like any other: a double click on the title opens it for typing.
    run_command(&mut w, "page.select", json!({"id": back}));
    run_command(&mut w, "view.zoom", json!({"percent": 50}));
    let title = shapes_of(&w, back).into_iter().find(|s| mark(s) == "title:harbor-docket").unwrap();
    let pin = |name: &str| title.sheet.cell(name).and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap();
    // The window counts clicks close in time as one run (a third is a triple click), so half a second passes after the press on the gallery tile.
    for _ in 0..30 {
        w.step();
    }
    click_at(&mut w, pin("PinX"), pin("PinY"));
    click_at(&mut w, pin("PinX"), pin("PinY"));
    assert!(w.state().window_state()["editingText"].as_bool().unwrap(), "the text box opens: {}", w.state().window_state());
    // The border is one group whose typing goes to its title, the last member: the group is selected.
    let border = shapes_of(&w, back).into_iter().find(|s| mark(s) == "border:harbor-docket" && !s.children.is_empty()).unwrap();
    assert!(border.children.iter().any(|m| m.id == title.id), "the title is a member of the border");
    assert_eq!(w.state().selection(), [border.id], "on the border, whose typing goes to its title");
    type_text(&mut w, "Plan for May");
    key(&mut w, egui::Key::Escape, egui::Modifiers::NONE);
    let words: String = shapes_of(&w, back)
        .into_iter()
        .find(|s| mark(s) == "title:harbor-docket")
        .and_then(|s| s.text.clone())
        .map(|t| {
            t.parts
                .iter()
                .filter_map(|p| match p {
                    TextPart::Chars(c) => Some(c.to_string()),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default();
    assert_eq!(words, "Plan for May");

    run_command(&mut w, "page.select", json!({"id": 1}));
    open_gallery(&mut w, "BordersAndTitlesGallery");
    click_on(&mut w, "menu.design.border.none");
    assert_eq!(background_of_first(&w), None);
}

#[test]
fn the_galleries_are_quiet_with_no_drawing_open() {
    let session = diacraft_engine::Session::new();
    let app = diacraft_ui_egui::DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
    let mut w = crate::support::fast_window(app, [1400.0, 900.0]);
    w.rest();
    run_command(&mut w, "window.tab", json!({"tab": "Design"}));
    for control in ["BackgroundsGallery", "BordersAndTitlesGallery"] {
        let element = w.state().element(&format!("ribbon.Design.{control}"));
        assert!(element.is_none_or(|e| !e.enabled), "{control} is quiet with no drawing");
    }
}

/// The galleries that share `tile()`: the ribbon control, the family of the element names and marks, and the key `page.designs` lists it under.
const GALLERIES: [(&str, &str, &str); 2] = [("BackgroundsGallery", "background", "backgrounds"), ("BordersAndTitlesGallery", "border", "borders")];

#[test]
fn the_keyboard_focus_is_visible_on_the_focused_tile_of_both_galleries_and_enter_applies_it() {
    for (control, family, listed) in GALLERIES {
        let mut w = design_window();
        open_gallery(&mut w, control);
        let ids = design_ids(&mut w, listed);
        let first = format!("menu.design.{family}.{}", ids[0]);
        let second = format!("menu.design.{family}.{}", ids[1]);
        let focused = focus_tile(&mut w, &first);
        let inactive = w.state().element(&second).unwrap().rect;
        let (focused_rings, inactive_rings) = (rings(&w, focused), rings(&w, inactive));
        assert_ne!(
            focused_rings, inactive_rings,
            "{control}: the focused tile is drawn like an inactive one: {focused_rings:?} and {inactive_rings:?}"
        );
        assert!(has_width(&focused_rings, 15), "{control}: the focused tile has the focus ring: {focused_rings:?}");
        assert!(!has_width(&inactive_rings, 15), "{control}: an inactive tile has no focus ring: {inactive_rings:?}");
        arrow(&mut w, Key::Enter, 1);
        let wanted = format!("{family}:{}", ids[0]);
        assert!(marks(&w).contains(&wanted), "{control}: Enter on {first} left {:?}", marks(&w));
        assert!(elements_named(&w, "menu.design.").is_empty(), "{control}: the menu closes");
    }
}

#[test]
fn the_current_design_keeps_its_mark_while_the_keyboard_is_on_another_tile() {
    for (control, family, listed) in GALLERIES {
        let mut w = design_window();
        open_gallery(&mut w, control);
        let ids = design_ids(&mut w, listed);
        let first = format!("menu.design.{family}.{}", ids[0]);
        let second = format!("menu.design.{family}.{}", ids[1]);
        click_on(&mut w, &first);
        assert!(marks(&w).contains(&format!("{family}:{}", ids[0])), "{control}: {first} is the current design");
        open_gallery(&mut w, control);
        let first_rect = focus_tile(&mut w, &first);
        let selected_focused = rings(&w, first_rect);
        assert!(has_width(&selected_focused, 20), "{control}: the current design keeps its mark under the focus: {selected_focused:?}");
        assert!(has_width(&selected_focused, 15), "{control}: the focus ring is visible on the current tile too: {selected_focused:?}");
        let second_rect = focus_tile(&mut w, &second);
        let current = rings(&w, first_rect);
        assert!(has_width(&current, 20), "{control}: the current design keeps its mark: {current:?}");
        assert!(!has_width(&current, 15), "{control}: the focus ring moved off the current design: {current:?}");
        assert_ne!(current, rings(&w, second_rect), "{control}: the focused tile is not drawn like the current one");
        arrow(&mut w, Key::Enter, 1);
        assert!(marks(&w).contains(&format!("{family}:{}", ids[1])), "{control}: Enter applied {second}: {:?}", marks(&w));
    }
}

#[test]
fn the_keyboard_moves_the_small_window_list_to_the_last_design() {
    for (control, family, listed) in GALLERIES {
        let mut w = edit_window([480.0, 420.0]);
        run_command(&mut w, "window.tab", json!({"tab": "Design"}));
        open_gallery(&mut w, control);
        let ids = design_ids(&mut w, listed);
        let last = format!("menu.design.{family}.{}", ids.last().unwrap());
        // The blank tile and then each design: one press each.
        arrow(&mut w, Key::ArrowDown, ids.len() + 1);
        let rect = w.state().element(&last).unwrap_or_else(|| panic!("{last} is not drawn")).rect;
        assert_eq!(focused_rect(&w), Some(rect), "{control}: Down reaches the last design");
        assert!(rect.min.y >= 0.0 && rect.max.y <= 420.0, "{control}: the list scrolled to it: {rect:?}");
        assert!(has_width(&rings(&w, rect), 15), "{control}: the focused last tile has the focus ring");
        arrow(&mut w, Key::Enter, 1);
        assert!(marks(&w).contains(&format!("{family}:{}", ids.last().unwrap())), "{control}: Enter applied the last design: {:?}", marks(&w));
    }
}

// ---- Background Color ----------------------------------------------------------------------------------------------------------------

/// The pointer over the element called `name` for a few frames: a submenu opens beside its row (egui opens one on hover).
fn hover(w: &mut Window, name: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    for _ in 0..3 {
        crate::support::move_to(w, at);
    }
    w.rest();
}

/// The fill the ground of the page's design page shows, as lower-case `#rrggbb`.
fn ground_fill(w: &Window) -> String {
    let back = background_of_first(w).expect("a design page");
    let ground = shapes_of(w, back).into_iter().find(|s| mark(s).starts_with("ground:")).expect("a ground");
    ground.sheet.cell("FillForegnd").and_then(|c| c.value.as_ref()).map(|v| v.text().to_lowercase()).unwrap_or_default()
}

/// R25 (census F340): on a new blank drawing whose page shows no background design, Background Color is drawn greyed with its arrow, the arrow opens nothing, and the command is refused in
/// words that say why.
#[test]
fn background_color_is_quiet_on_a_blank_drawing_and_its_arrow_opens_nothing() {
    let mut w = design_window();
    open_gallery(&mut w, "BackgroundsGallery");
    let row = w.state().element("menu.BackgroundColor").cloned().expect("Background Color is the last row of the Backgrounds menu");
    assert!(!row.enabled, "greyed with no background design on the page");
    let last_tile = elements_named(&w, "menu.design.background.").into_iter().map(|(_, rect, _)| rect.bottom()).fold(f32::MIN, f32::max);
    assert!(row.rect.top() >= last_tile, "under the tiles");
    hover(&mut w, "menu.BackgroundColor");
    click_on(&mut w, "menu.BackgroundColor");
    assert!(elements_named(&w, "palette.background_color.").is_empty(), "the arrow opens no palette");
    let steps = undo_steps(&w);
    let refused = w.state_mut().execute("format.backgroundColor", &json!({"background_color": "#336699"})).unwrap_err();
    assert!(refused.to_string().contains("no background design"), "{refused}");
    assert_eq!(undo_steps(&w), steps);
}

/// With a background design on the page on view the entry is enabled and opens the Fill menu's palette beside its row, with Use Default, the theme columns and their shades, the
/// variant, standard and recent colours and More Colors..., and no No Fill; a swatch paints the ground in one undo step.
#[test]
fn background_color_opens_the_palette_on_a_page_with_a_background_design_and_a_swatch_paints_the_ground() {
    let mut w = design_window();
    run_command(&mut w, "page.design_background", json!({"design": "brackish-lintel", "page": 1}));
    open_gallery(&mut w, "BackgroundsGallery");
    assert!(w.state().element("menu.BackgroundColor").is_some_and(|e| e.enabled), "enabled on a page that shows a background design");
    hover(&mut w, "menu.BackgroundColor");
    let swatches = elements_named(&w, "palette.background_color.");
    assert!(swatches.iter().any(|(n, _, _)| n == "palette.background_color.default"), "Use Default: {swatches:?}");
    assert!(swatches.iter().any(|(n, _, _)| n == "palette.background_color.more"), "More Colors...: {swatches:?}");
    assert!(!swatches.iter().any(|(n, _, _)| n == "palette.background_color.none"), "no No Fill: {swatches:?}");
    let themed = swatches.iter().filter(|(n, _, _)| n.starts_with("palette.background_color.theme:")).count();
    assert_eq!(themed, 60 + 7, "ten theme columns of six and seven variant colours: {swatches:?}");
    assert_eq!(swatches.iter().filter(|(n, _, _)| n.starts_with("palette.background_color.standard.")).count(), 10);
    // The palette lies beside the row, not over the gallery's tiles.
    let row = w.state().element("menu.BackgroundColor").unwrap().rect;
    let more = swatches.iter().find(|(n, _, _)| n == "palette.background_color.more").unwrap().1;
    assert!(more.left() >= row.right() - 1.0 || more.right() <= row.left() + 1.0, "beside its row: {more:?} {row:?}");
    let steps = undo_steps(&w);
    let red = swatches.iter().find(|(n, _, _)| n.starts_with("palette.background_color.standard.")).unwrap().0.clone();
    click_on(&mut w, &red);
    let hex = red.rsplit('.').next().unwrap().to_owned();
    assert_eq!(ground_fill(&w), hex, "the ground took {red}");
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");
    assert_eq!(w.state().session().history().and_then(|h| h.next_undo_label()), Some("Background Color"));
    assert!(elements_named(&w, "palette.background_color.").is_empty(), "the menu closes");
    // Use Default gives the design's own paper back.
    open_gallery(&mut w, "BackgroundsGallery");
    hover(&mut w, "menu.BackgroundColor");
    click_on(&mut w, "palette.background_color.default");
    assert_eq!(ground_fill(&w), "#efe9dc");
}

/// More Colors... opens the Colors dialog for the ground, on the colour it shows, and OK paints it as a fixed colour that enters the Recent Colors.
#[test]
fn more_colors_paints_the_ground_with_the_colour_typed() {
    let mut w = design_window();
    run_command(&mut w, "page.design_background", json!({"design": "estuary-wash", "page": 1}));
    open_gallery(&mut w, "BackgroundsGallery");
    hover(&mut w, "menu.BackgroundColor");
    click_on(&mut w, "palette.background_color.more");
    w.rest();
    let state = w.state().window_state()["colorsDialog"].clone();
    assert_eq!(state["target"], "background_color", "{state}");
    assert_eq!(state["current"], "#c3dcd6", "the dialog opens on the ground's colour: {state}");
    let steps = undo_steps(&w);
    // The Hex box takes the colour, and OK sends it.
    click_on(&mut w, "colors.tab.custom");
    click_on(&mut w, "colors.hex");
    key(&mut w, Key::A, Modifiers::COMMAND);
    type_text(&mut w, "#336699");
    key(&mut w, Key::Enter, Modifiers::NONE);
    click_on(&mut w, "colors.ok");
    assert!(w.state().window_state()["colorsDialog"].is_null(), "OK closes the dialog");
    assert_eq!(ground_fill(&w), "#336699");
    assert_eq!(undo_steps(&w), steps + 1);
    assert_eq!(w.state().recent_colours().first().map(|c| c.hex()), Some("#336699".to_owned()));
    // On a page with no background design the dialog does not open for the ground.
    run_command(&mut w, "page.design_background", json!({"design": "none", "page": 1}));
    let refused = w.state_mut().execute("window.colorsDialog", &json!({"target": "background_color"})).unwrap_err();
    assert!(refused.to_string().contains("no background design"), "{refused}");
    assert!(w.state().window_state()["colorsDialog"].is_null());
}

// ---- The Sketch Paper (`hand-drawn.md`) ------------------------------------------------------------------------------------------------------------------

/// The window command `format.paper` (Add Paper and Remove Paper): `page.design_background` with `sketch-paper` for the page on view, or `none` where the page shows it. One undo step a
/// change, and a call that changes nothing makes none.
#[test]
fn format_paper_adds_the_sketch_paper_to_the_page_on_view_and_takes_it_off_again() {
    let mut w = design_window();
    let second = u32::try_from(w.state_mut().execute("page.add", &json!({})).unwrap()["id"].as_u64().unwrap()).unwrap();
    run_command(&mut w, "page.select", json!({"id": second}));
    assert_eq!(w.state().paper_caption(), "Add Paper");
    let steps = undo_steps(&w);
    run_command(&mut w, "format.paper", json!({}));
    let shown = |w: &Window| diacraft_engine::draw::decor::shown(w.state().session().document().unwrap(), second).background;
    assert_eq!(shown(&w).as_deref(), Some("sketch-paper"), "the page on view");
    assert_eq!(background_of_first(&w), None, "and no other page");
    assert_eq!(undo_steps(&w), steps + 1);
    assert_eq!(w.state().paper_caption(), "Remove Paper");
    // Turned the way it is already: no change and no step.
    run_command(&mut w, "format.paper", json!({"on": true}));
    assert_eq!(undo_steps(&w), steps + 1);
    run_command(&mut w, "format.paper", json!({}));
    assert_eq!(shown(&w), None);
    assert_eq!(undo_steps(&w), steps + 2);
    assert_eq!(w.state().paper_caption(), "Add Paper");
    run_command(&mut w, "format.paper", json!({"on": false}));
    assert_eq!(undo_steps(&w), steps + 2);
}

/// `on` false takes off the Sketch Paper only: another background design stays, and Add Paper puts the paper in its place.
#[test]
fn format_paper_leaves_another_background_design_and_add_paper_replaces_it() {
    let mut w = design_window();
    let page = 1;
    run_command(&mut w, "page.design_background", json!({"design": "reed-dots", "page": page}));
    let steps = undo_steps(&w);
    assert_eq!(w.state().paper_caption(), "Add Paper", "the page shows another design");
    run_command(&mut w, "format.paper", json!({"on": false}));
    assert!(marks(&w).iter().any(|m| m == "background:reed-dots"), "{:?}", marks(&w));
    assert_eq!(undo_steps(&w), steps);
    run_command(&mut w, "format.paper", json!({}));
    assert!(marks(&w).iter().any(|m| m == "background:sketch-paper"), "{:?}", marks(&w));
    assert!(!marks(&w).iter().any(|m| m.ends_with("reed-dots")), "{:?}", marks(&w));
    assert_eq!(undo_steps(&w), steps + 1);
}

#[test]
fn format_paper_needs_a_drawing_and_a_true_or_false() {
    let session = diacraft_engine::Session::new();
    let app = diacraft_ui_egui::DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
    let mut w = crate::support::fast_window(app, [1400.0, 900.0]);
    w.rest();
    assert!(w.state().command_enabled("format.paper").is_err(), "no drawing is open");
    assert!(w.state_mut().execute("format.paper", &json!({})).is_err());
    let mut w = design_window();
    assert_eq!(w.state().command_enabled("format.paper"), Ok(()));
    let steps = undo_steps(&w);
    let said = w.state_mut().execute("format.paper", &json!({"on": "yes"})).unwrap_err();
    assert!(said.to_string().contains("on"), "{said}");
    assert_eq!(undo_steps(&w), steps);
}

/// The window lists the command, so the control channel and the MCP bridge reach it.
#[test]
fn format_paper_is_listed_with_the_commands() {
    let command = diacraft_ui_egui::commands::find_ui_command("format.paper").expect("a window command");
    assert_eq!(command.label, "Add Paper");
    assert_eq!(command.menu, &["Design", "Hand-Drawn"]);
}
