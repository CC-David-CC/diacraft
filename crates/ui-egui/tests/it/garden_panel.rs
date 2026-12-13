//! The window's part of the Raised Bed Garden and the Residential Electrical Panel (0.2.6; the design's section "The window"): the card of Repeat Plants, the
//! notice of what the follow rules say (`follow_notes`), the pictures of the two templates, and, on the real parts, the box table's `W` tests. The pointer and the keyboard are given to
//! egui as a person's would be, and what is checked is the drawing the window's commands changed and what the window says.

use std::cell::RefCell;

use diacraft_doc::Document;
use diacraft_engine::Session;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::edit::autoconnect::ARROWS_DELAY;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::template_art::{Subject, subject_for};
use egui::{Event, Key, Modifiers, PointerButton, Pos2};
use serde_json::{Value as Json, json};

use crate::autoconnect::{arrow, glide, rectangle_at, rest_at, show_arrows};
use crate::editing::{at, drag_tile_to, drag_with, edit_window, key, shape_ids, type_text};
use crate::saving::ctrl;
use crate::stencil_files::rows;
use crate::support::{Rest, Window, button, elements_named, fast_window, move_to, press, run_command};

const WIDE: [f32; 2] = [1280.0, 900.0];

/// What a follow rule says, as the design writes it.
const SPACE_NOTE: &str = "Space 5 is taken by Studio equipment. The breaker went to space 9.";

fn state(w: &Window) -> Json {
    w.state().window_state()
}

fn repeat_card(w: &Window) -> Json {
    state(w)["repeatPlants"].clone()
}

fn run(w: &mut Window, command: &str, params: Json) -> Json {
    let answer = w.state_mut().execute(command, &params).unwrap_or_else(|e| panic!("{command}: {e}"));
    w.rest();
    answer
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

/// A right click of the pointer at a place of the window, as a person gives it.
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

/// Types `text` over what the field named `name` holds.
fn retype(w: &mut Window, name: &str, text: &str) {
    press(w, name);
    w.rest();
    key(w, Key::A, ctrl());
    type_text(w, text);
}

/// Makes the shape `id` a plant of as far as the window reads it: the marker, the Shape Data `Variety` and `Spacing` (`spacing`, "0 IN" for none) and the menu row.
fn make_plant(w: &mut Window, id: u64, spacing: &str) {
    run(w, "sheet.add_section", json!({"id": id, "section": "User"}));
    run(w, "sheet.add_row", json!({"id": id, "section": "User", "name": "DiaCraftPart"}));
    run(w, "sheet.set_cell", json!({"id": id, "cell": "User.DiaCraftPart", "formula": "\"plant\""}));
    run(w, "sheet.add_section", json!({"id": id, "section": "Prop"}));
    for (row, label, kind, format, value) in [("Variety", "Variety", "0", "\"\"", "\"Carrot\""), ("Spacing", "Spacing", "2", "\"0.## u\"", spacing)] {
        run(w, "sheet.add_row", json!({"id": id, "section": "Prop", "name": row}));
        for (cell, formula) in
            [("Label", format!("\"{label}\"")), ("Type", kind.to_owned()), ("Format", format.to_owned()), ("Value", value.to_owned())]
        {
            run(w, "sheet.set_cell", json!({"id": id, "cell": format!("Prop.{row}.{cell}"), "formula": formula}));
        }
    }
    run(w, "sheet.add_section", json!({"id": id, "section": "Actions"}));
    run(w, "sheet.add_row", json!({"id": id, "section": "Actions", "name": "RepeatPlants"}));
    run(w, "sheet.set_cell", json!({"id": id, "cell": "Actions.RepeatPlants.Menu", "formula": "\"Repeat Plants...\""}));
}

/// A window on a landscape drawing with one plant at (2, 6), `spacing` apart in its Shape Data, and its right-click menu's Repeat Plants chosen.
fn window_with_repeat_card(spacing: &str) -> (Window, u64) {
    let mut w = edit_window(WIDE);
    let id = run(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 6.0}))["id"].as_u64().unwrap();
    make_plant(&mut w, id, spacing);
    let on_plant = at(&w, 2.0, 6.0);
    right_click(&mut w, on_plant);
    press(&mut w, "menu.ShapeAction.RepeatPlants");
    w.rest();
    (w, id)
}

#[test]
fn repeat_plants_card_says_how_many_and_how_far_apart() {
    let (mut w, id) = window_with_repeat_card("2 IN");
    let card = repeat_card(&w);
    assert_eq!((&card["id"], &card["rows"], &card["columns"]), (&json!(id), &json!("1"), &json!("5")), "1 by 5 as they come up: {card}");
    assert_eq!(card["line"], "5 plants, centers 2 in. apart");
    assert_eq!(card["error"], Json::Null);
    assert!(w.state().is_modal_open(), "the card takes the keys and the pointer");
    for name in ["repeat.rows", "repeat.columns", "repeat.line", "repeat.ok", "repeat.cancel"] {
        assert!(w.state().element(name).is_some(), "{name}");
    }

    retype(&mut w, "repeat.rows", "2");
    assert_eq!(repeat_card(&w)["line"], "10 plants in 2 rows of 5, centers 2 in. apart");
    retype(&mut w, "repeat.columns", "1");
    assert_eq!(repeat_card(&w)["line"], "2 plants in 2 rows of 1, centers 2 in. apart");
    retype(&mut w, "repeat.rows", "1");
    assert_eq!(repeat_card(&w)["line"], "1 plant, centers 2 in. apart");

    retype(&mut w, "repeat.rows", "0");
    assert_eq!(repeat_card(&w)["line"], "Rows and columns are whole numbers from 1 to 50.");
    retype(&mut w, "repeat.rows", "51");
    assert_eq!(repeat_card(&w)["line"], "Rows and columns are whole numbers from 1 to 50.");
    retype(&mut w, "repeat.rows", "abc");
    assert_eq!(repeat_card(&w)["line"], "Rows and columns are whole numbers from 1 to 50.");
    retype(&mut w, "repeat.rows", "50");
    retype(&mut w, "repeat.columns", "50");
    assert_eq!(repeat_card(&w)["line"], "A block holds at most 400 plants, not 2500.");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn repeat_plants_card_with_no_spacing_says_so() {
    let (w, _) = window_with_repeat_card("0 IN");
    assert_eq!(repeat_card(&w)["line"], "5 plants. This plant has no spacing: set Spacing in its Shape Data first.");
}

#[test]
fn repeat_plants_card_keeps_a_refusal_and_cancel_changes_nothing() {
    // A plant with no spacing: the command refuses it, in its words.
    let (mut w, _) = window_with_repeat_card("0 IN");
    let before = (w.state().session().document().cloned(), undo_steps(&w));

    // The engine's words stay in the card, which stays; nothing is changed.
    press(&mut w, "repeat.ok");
    let card = repeat_card(&w);
    assert!(card["error"].as_str().is_some_and(|e| !e.is_empty()), "{card}");
    assert!(w.state().element("repeat.error").is_some());

    // Changing a count ends the refusal. Counts the card cannot send leave OK off, and its line says why.
    retype(&mut w, "repeat.rows", "x");
    assert_eq!(repeat_card(&w)["error"], Json::Null);
    assert!(!w.state().element("repeat.ok").unwrap().enabled);
    press(&mut w, "repeat.ok");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(!repeat_card(&w).is_null(), "neither OK nor Enter closes it");
    retype(&mut w, "repeat.rows", "50");
    retype(&mut w, "repeat.columns", "50");
    assert!(!w.state().element("repeat.ok").unwrap().enabled, "a block of 2500 is past the limit");
    retype(&mut w, "repeat.columns", "4");
    assert!(w.state().element("repeat.ok").unwrap().enabled);

    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(repeat_card(&w).is_null(), "Escape closes it");
    assert!(!w.state().is_modal_open());

    let on_plant = at(&w, 2.0, 6.0);
    right_click(&mut w, on_plant);
    press(&mut w, "menu.ShapeAction.RepeatPlants");
    w.rest();
    assert_eq!(repeat_card(&w)["rows"], "1", "it comes up as 1 by 5 again");
    press(&mut w, "repeat.cancel");
    assert!(repeat_card(&w).is_null(), "Cancel closes it");
    assert_eq!((w.state().session().document().cloned(), undo_steps(&w)), before, "neither changed the drawing");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A card of a drawing that is gone closes, so that a program that opens another drawing never has the card's `ID` used in it.
#[test]
fn repeat_plants_card_closes_with_its_drawing() {
    let (mut w, _) = window_with_repeat_card("2 IN");
    run_command(&mut w, "file.new", json!({}));
    w.rest();
    assert!(repeat_card(&w).is_null(), "{:?}", repeat_card(&w));
    assert!(!w.state().is_modal_open());
    assert_eq!(w.state().ui_panics(), 0);
}

/// P2 and C3 (the box table): the card's OK places the block that `garden.repeat` makes, the plant the first, in one undo step.
#[test]
fn repeat_plants_card() {
    let (mut w, id) = window_with_repeat_card("2 IN");
    let before = undo_steps(&w);
    retype(&mut w, "repeat.rows", "2");
    press(&mut w, "repeat.ok");
    w.rest();
    assert!(repeat_card(&w).is_null(), "OK closes it: {:?}", repeat_card(&w));
    let ids = shape_ids(&w);
    assert_eq!(ids.len(), 10, "2 rows of 5, the plant the first of them");
    assert_eq!(undo_steps(&w), before + 1, "the whole block is one step");
    let (x0, y0) = centre(&w, u32::try_from(id).unwrap());
    let mut places: Vec<(i64, i64)> =
        ids.iter().map(|id| centre(&w, *id)).map(|(x, y)| (((x - x0) / 2.0).round() as i64, ((y0 - y) / 2.0).round() as i64)).collect();
    for (x, y) in ids.iter().map(|id| centre(&w, *id)) {
        let (column, row) = ((x - x0) / 2.0, (y0 - y) / 2.0);
        assert!(
            (column - column.round()).abs() < 1e-3 && (row - row.round()).abs() < 1e-3,
            "the plant at ({x}, {y}) stands on a 2 in. grid: ({column}, {row})"
        );
    }
    places.sort_unstable();
    let wanted: Vec<(i64, i64)> = (0..5).flat_map(|c| (0..2).map(move |r| (c, r))).collect();
    assert_eq!(places, wanted, "centers 2 in. apart, the columns to the right and the rows down");
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(shape_ids(&w).len(), 1, "one undo takes the block back");
}

/// The middle of the box of the shape `id` of the first page, in inches.
fn centre(w: &Window, id: u32) -> (f64, f64) {
    let (x, y, width, height) = crate::editing::frame_of(w, id);
    (x + width / 2.0, y + height / 2.0)
}

thread_local! {
    /// What the follow rules of the sessions of this test say of every edit.
    static SAYS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

fn says(_after: &mut Document, _before: &Document) -> Result<Vec<String>, String> {
    Ok(SAYS.with(|s| s.borrow().clone()))
}

fn rules_say(notes: &[String]) {
    SAYS.with(|s| *s.borrow_mut() = notes.to_vec());
}

/// A window on a drawing with a rectangle at (3, 6) whose follow rules say `notes` of every edit.
fn window_that_follows(notes: &[String]) -> Window {
    let mut session: Session = diacraft_testkit::fixtures::landscape_session();
    session.set_follow_double(Some(says));
    rules_say(notes);
    let mut w = fast_window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), WIDE);
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    run(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 6.0}));
    w
}

#[test]
fn the_follow_notes_of_an_edit_are_the_notice() {
    let note = [SPACE_NOTE.to_owned()];
    let mut w = window_that_follows(&note);
    assert_eq!(w.state().notice(), Some(SPACE_NOTE), "the drop said it");

    // A query leaves the notice, and a change of which the rules say nothing takes it away.
    run(&mut w, "stencil.list", json!({}));
    assert_eq!(w.state().notice(), Some(SPACE_NOTE));
    rules_say(&[]);
    run(&mut w, "shape.move", json!({"ids": [1], "dx": 0.5, "dy": 0}));
    assert_eq!(w.state().notice(), None);

    // A drag of the pointer says it too.
    rules_say(&note);
    drag_with(&mut w, (3.5, 6.0), (5.0, 5.0), Modifiers::NONE);
    assert_eq!(w.state().notice(), Some(SPACE_NOTE));

    // A window command that runs an engine edit takes its own notice away at its end, and the rules' words stay.
    run(&mut w, "edit.select", json!({"ids": [1]}));
    run(&mut w, "arrange.flip", json!({"axis": "horizontal"}));
    assert_eq!(w.state().notice(), Some(SPACE_NOTE));
    assert!(w.state().element("status.notice").is_some(), "it is drawn in the status bar");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn many_follow_notes_are_joined_and_the_rest_counted() {
    let notes: Vec<String> = (1..=9).map(|n| format!("Note {n} of the rules.")).collect();
    let mut w = window_that_follows(&notes);
    let said = w.state().notice().expect("a notice").to_owned();
    assert!(said.starts_with("Note 1 of the rules. Note 2 of the rules."), "{said}");
    assert!(said.contains("and 5 more"), "the notes past the first four are counted: {said}");
    assert!(said.chars().count() <= 399, "{said}");

    // A note too long for the notice is cut, never the count after it.
    rules_say(&["x".repeat(512), "y".repeat(512)]);
    run(&mut w, "shape.move", json!({"ids": [1], "dx": 0.5, "dy": 0}));
    let said = w.state().notice().expect("a notice").to_owned();
    assert!(said.chars().count() <= 399, "{}", said.chars().count());
    assert!(said.contains("and 1 more"), "{said}");
}

/// P1 and P6: the two templates have a picture of their own in the Quayside Folio frame (the painter's checks of both are in `template_frame.rs`).
#[test]
fn the_two_templates_have_a_picture_of_their_own() {
    assert_eq!(subject_for("raised_bed_garden", "Maps and Floor Plans"), Some(Subject::RaisedBed));
    assert_eq!(subject_for("residential_electrical_panel", "Engineering"), Some(Subject::ElectricalPanel));
}

// ------------------------------------------------------------------------------------------------- the box table's tests on the real parts

/// A window tall and wide enough to show every tile of File > New at once.
const ALL_TILES: [f32; 2] = [1500.0, 3400.0];

/// The parts of the stencil `residential-equipment`, by their display names, the enclosures last.
const PARTS: [&str; 11] = [
    "Single-Pole Breaker",
    "Test-Button Breaker",
    "Double-Pole Breaker",
    "Filler Plate",
    "Single-Pole Breaker Symbol",
    "Double-Pole Breaker Symbol",
    "Load",
    "Panel Directory",
    "Panel Enclosure, 8 Spaces",
    "Panel Enclosure, 12 Spaces",
    "Panel Enclosure, 24 Spaces",
];

/// The pointer's click on the element `name`, then the window comes to rest.
fn hit(w: &mut Window, name: &str) {
    press(w, name);
    w.rest();
}

/// File > New, the tile of the template `id`, Create, with US units: as a person reaches it.
fn window_from_template(id: &str) -> Window {
    window_from_template_in(id, "us")
}

/// [`window_from_template`] with the units a person chooses on the tile's details: `us` or `metric`.
fn window_from_template_in(id: &str, units: &str) -> Window {
    let mut w = edit_window(ALL_TILES);
    run_command(&mut w, "window.backstage", json!({"page": "New"}));
    hit(&mut w, "backstage.heading.Templates");
    hit(&mut w, &format!("backstage.tile.template.{id}"));
    hit(&mut w, &format!("backstage.detail.units.{units}"));
    hit(&mut w, "backstage.detail.create");
    w
}

/// The rows the card of the drop asks for, or `null` when no card is open.
fn asked(w: &Window) -> Json {
    state(w)["shapeData"]["ask"].clone()
}

/// More Shapes, each folder of `path` in turn, then the row `title`: a folder's menu that does not fit the window scrolls, and a row out of sight takes no click, so the wheel
/// brings it into view first.
fn open_from_more(w: &mut Window, path: &[&str], title: &str) {
    hit(w, "shapes.more");
    for folder in path {
        hit(w, &format!("shapes.category.{folder}"));
    }
    let menu = format!("shapes.submenuOf.{}", path.last().copied().unwrap_or_default());
    let row = format!("shapes.more.{title}");
    for _ in 0..40 {
        let inside = w.state().element(&menu).expect("the folder's menu").rect;
        let at = w.state().element(&row).expect("the row is listed").rect;
        if inside.expand(1.0).contains_rect(at) {
            break;
        }
        let down = if at.center().y > inside.center().y { -120.0 } else { 120.0 };
        w.input_mut().events.push(Event::PointerMoved(inside.center()));
        w.input_mut().events.push(Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, down),
            phase: egui::TouchPhase::Move,
            modifiers: Modifiers::NONE,
            source: egui::MouseWheelSource::Unknown,
        });
        for _ in 0..30 {
            w.step();
        }
    }
    hit(w, &row);
    // More Shapes stays open after the choice: Escape closes it, so that what follows reaches the gallery and the drawing.
    key(w, Key::Escape, Modifiers::NONE);
}

/// What the card of the drop holds of each field it asks: its row and its value.
fn asked_fields(w: &Window) -> Vec<(String, String)> {
    let text = |f: &Json, key: &str| f[key].as_str().unwrap_or_default().to_owned();
    asked(w)["fields"].as_array().map(|fields| fields.iter().map(|f| (text(f, "row"), text(f, "value"))).collect()).unwrap_or_default()
}

fn asked_rows(w: &Window) -> Vec<String> {
    asked_fields(w).into_iter().map(|(row, _)| row).collect()
}

/// Closes the card of a drop, if one is open, which keeps the shape.
fn close_card(w: &mut Window) {
    if !asked(w).is_null() {
        hit(w, "ask.cancel");
    }
}

/// Drags the tile named `tile` to the point of the page and closes its card. → the `ID` of the shape made.
fn drop_tile(w: &mut Window, tile: &str, x: f64, y: f64) -> u32 {
    let before = shape_ids(w);
    drag_tile_to(w, tile, x, y);
    close_card(w);
    let made: Vec<u32> = shape_ids(w).into_iter().filter(|id| !before.contains(id)).collect();
    assert_eq!(made.len(), 1, "{tile}: one shape for one drop");
    made[0]
}

fn word_of(w: &mut Window, id: u32) -> String {
    run(w, "sheet.cell", json!({"id": id, "cell": "User.DiaCraftPart"}))["value"].as_str().unwrap_or_default().to_owned()
}

/// P1 and C2: Raised Bed Garden from File > New, its stencils, a Raised Bed whose card asks for its length and width, and 8 ft by 4 ft. Waits for the template opens Garden Planning, Vegetables and Flowers.
#[test]
fn raised_bed_from_file_new_takes_8_by_4() {
    let mut w = window_from_template("raised_bed_garden");
    assert_eq!(rows(&mut w), ["Garden Planning", "Vegetables", "Flowers"], "the template opens its stencils");
    drag_tile_to(&mut w, "Raised Bed", 5.5, 4.25);
    assert_eq!(asked_rows(&w), ["BedLength", "BedWidth"], "a person's drop asks the bed's size: {}", asked(&w));
    let shown: Vec<String> = asked_fields(&w).into_iter().map(|(_, value)| value).collect();
    assert_eq!(shown, ["6 ft.", "3 ft."], "the starting size");
    retype(&mut w, "ask.BedLength", "8 ft");
    retype(&mut w, "ask.BedWidth", "4 ft");
    hit(&mut w, "ask.ok");
    assert!(asked(&w).is_null());
    let bed = shape_ids(&w)[0];
    let (_, _, width, height) = crate::editing::frame_of(&w, bed);
    assert!((width - 96.0).abs() < 1.0e-6 && (height - 48.0).abs() < 1.0e-6, "8 ft by 4 ft in the drawing's inches: {width} by {height}");
    // A program's drop opens nothing.
    run(&mut w, "shape.drop", json!({"master": "garden-planning.raised-bed", "page": 1, "x": 5.5, "y": 4.25}));
    assert!(asked(&w).is_null());
    assert_eq!(w.state().ui_panics(), 0);
}

/// P6 and C6: Residential Electrical Panel from File > New opens its stencil and its three enclosures drop. Waits.
#[test]
fn residential_panel_from_file_new() {
    let mut w = window_from_template("residential_electrical_panel");
    assert_eq!(rows(&mut w), ["Residential Equipment"], "the template opens its stencil");
    for (n, tile) in PARTS.iter().enumerate().skip(8) {
        let id = drop_tile(&mut w, tile, 1.8 + 3.6 * (n - 8) as f64, 4.25);
        assert!(word_of(&mut w, id).starts_with("enclosure-"), "{tile}");
    }
    assert_eq!(w.state().ui_panics(), 0);
}

/// P6: More Shapes lists the garden and panel stencils from a blank drawing too, each once, in their folders. Waits.
#[test]
fn residential_equipment_in_more_shapes_from_blank() {
    let mut w = edit_window(WIDE);
    for (folder, titles) in [
        (&["Engineering", "Electrical Engineering"][..], &["Residential Equipment", "Residential Electrical Clipart"][..]),
        (&["Maps and Floor Plans"][..], &["Garden Planning", "Flowers", "Field and Fibre Crops", "Kitchen Garden", "Vegetables", "Fruit"][..]),
    ] {
        for title in titles {
            hit(&mut w, "shapes.more");
            for step in folder {
                hit(&mut w, &format!("shapes.category.{step}"));
            }
            assert_eq!(crate::support::elements_named(&w, &format!("shapes.more.{title}")).len(), 1, "{title}: once in {folder:?}");
            for _ in 0..4 {
                key(&mut w, Key::Escape, Modifiers::NONE);
            }
            open_from_more(&mut w, folder, title);
            let list = run(&mut w, "stencil.list", json!({}));
            let open = list["stencils"].as_array().unwrap().iter().find(|s| s["name"] == *title).and_then(|s| s["id"].as_str().map(str::to_owned));
            assert_eq!(w.state_mut().current_stencil(), open, "{title} opens and is the stencil on view");
        }
    }
    assert_eq!(w.state().ui_panics(), 0);
}

/// P7: every part drops from its tile as one part, and is moved, duplicated and deleted as one. Waits.
#[test]
fn each_tile_drops_one_part() {
    let mut w = window_from_template("residential_electrical_panel");
    let mut dropped = Vec::new();
    for (n, tile) in PARTS.iter().enumerate() {
        let (x, y) = (1.5 + 2.4 * (n % 4) as f64, 7.0 - 2.2 * (n / 4) as f64);
        dropped.push(drop_tile(&mut w, tile, x, y));
    }
    assert_eq!(shape_ids(&w).len(), PARTS.len());
    let breaker = dropped[0];
    assert_eq!(word_of(&mut w, breaker), "breaker-1");
    run(&mut w, "edit.select", json!({"ids": [breaker]}));
    key(&mut w, Key::D, ctrl());
    assert_eq!(shape_ids(&w).len(), PARTS.len() + 1, "Ctrl+D makes one more part");
    key(&mut w, Key::Delete, Modifiers::NONE);
    assert_eq!(shape_ids(&w).len(), PARTS.len(), "Delete takes the copy away as one");
    assert_eq!(w.state().ui_panics(), 0);
}

/// C6: the tiles are distinct front views. Waits.
#[test]
fn the_tiles_of_the_parts_are_distinct() {
    let mut session = Session::new();
    session.execute("stencil.open", &json!({"id": "residential-equipment"})).unwrap();
    let stencils = diacraft_ui_egui::stencils::parse(&session.execute("stencil.list", &json!({})).unwrap());
    let masters = &stencils.iter().find(|s| s.id == "residential-equipment").expect("the stencil is open").masters;
    assert_eq!(masters.len(), PARTS.len());
    let figures: Vec<_> = masters.iter().map(|m| (m.name.clone(), diacraft_ui_egui::stencils::figure_of(m).expect(&m.name))).collect();
    for (a, (name, figure)) in figures.iter().enumerate() {
        for (other, same) in figures.iter().skip(a + 1) {
            assert_ne!(figure, same, "{name} and {other} look the same");
        }
    }
}

/// P7 and P9: a drop of a breaker or of a symbol asks for its circuit, and a closed card keeps the shape. Waits.
#[test]
fn a_drop_of_a_breaker_or_a_symbol_asks_for_its_circuit() {
    let mut w = window_from_template("residential_electrical_panel");
    for (n, tile) in ["Single-Pole Breaker", "Double-Pole Breaker", "Single-Pole Breaker Symbol", "Double-Pole Breaker Symbol"].iter().enumerate() {
        let count = shape_ids(&w).len();
        drag_tile_to(&mut w, tile, 1.5 + 2.4 * n as f64, 4.0);
        assert_eq!(asked_rows(&w), ["Circuit"], "{tile}: {}", asked(&w));
        close_card(&mut w);
        assert_eq!(shape_ids(&w).len(), count + 1, "{tile}: the shape is kept");
    }
    // A load and a filler ask for nothing.
    for (n, tile) in ["Load", "Filler Plate"].iter().enumerate() {
        drag_tile_to(&mut w, tile, 1.5 + 2.4 * n as f64, 1.5);
        assert!(asked(&w).is_null(), "{tile}: {}", asked(&w));
    }
}

/// P8 and C9: a breaker dragged onto a taken space goes to the nearest free one, and the notice names the space it found taken and the one it went to. Waits.
#[test]
fn the_notice_names_the_space_and_where_it_went() {
    let mut w = window_from_template("residential_electrical_panel");
    drop_tile(&mut w, "Panel Enclosure, 12 Spaces", 3.0, 4.25);
    let (x5, y5) = space_of_twelve(5);
    let first = drop_tile(&mut w, "Single-Pole Breaker", x5, y5);
    run(&mut w, "shapedata.set", json!({"id": first, "row": "Circuit", "value": "Studio equipment"}));
    // The second one is dropped clear of the enclosure and dragged to just above the taken space 5: the nearest free space is 3.
    let second = drop_tile(&mut w, "Single-Pole Breaker", 8.0, 4.0);
    let steps = undo_steps(&w);
    drag_with(&mut w, (8.0, 4.0), (x5, y5 + 0.05), Modifiers::ALT);
    assert_eq!(w.state().notice(), Some("Space 5 is taken by Studio equipment. The breaker went to space 3."));
    let found = run(&mut w, "panel.inspect", json!({}));
    let used: Vec<(u64, u64)> =
        found["enclosures"][0]["used"].as_array().unwrap().iter().map(|u| (u["space"].as_u64().unwrap(), u["part"].as_u64().unwrap())).collect();
    assert!(used.contains(&(3, u64::from(second))) && used.contains(&(5, u64::from(first))), "{used:?}");
    assert_eq!(undo_steps(&w), steps + 1, "the drag and the move are one step");
    assert_eq!(w.state().ui_panics(), 0);
}

/// And C13: a clipart master dropped from More Shapes shows its credit in Shape Data: the artist, the licence, the source and what was changed, and for a CC BY piece the link
/// to its licence.
#[test]
fn the_clipart_masters_show_their_credit_in_shape_data() {
    let mut w = edit_window(WIDE);
    open_from_more(&mut w, &["Engineering", "Electrical Engineering"], "Residential Electrical Clipart");
    let list = run(&mut w, "stencil.list", json!({}));
    let masters: Vec<String> = list["stencils"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["id"] == "residential-electrical-clipart")
        .and_then(|s| s["masters"].as_array())
        .map(|m| m.iter().filter_map(|m| m["name"].as_str().map(str::to_owned)).collect())
        .unwrap_or_default();
    assert_eq!(masters.len(), 11, "the clipart holds its masters: {masters:?}");
    run(&mut w, "window.pane", json!({"pane": "shape_data", "shown": true}));
    // The board, a second piece of the download's and a breaker symbol, the one kind whose licence asks for its link.
    let symbol = masters.iter().find(|name| name.contains("breaker symbol")).expect("a breaker symbol");
    for (n, name) in [&masters[0], &masters[1], symbol].into_iter().enumerate() {
        let id = drop_tile(&mut w, name, 2.0 + 2.5 * n as f64, 5.0);
        run(&mut w, "edit.select", json!({"ids": [id]}));
        let fields = run(&mut w, "shapedata.list", json!({"id": id}))["fields"].clone();
        let value = |row: &str| {
            fields.as_array().unwrap().iter().find(|f| f["row"] == row).and_then(|f| f["shown"].as_str()).filter(|v| !v.is_empty()).map(str::to_owned)
        };
        let licence = value("Licence").unwrap_or_default();
        // The board and the faces are a public-domain dedication, which asks for no link, and hold no row of one; a CC BY piece holds the link to its licence.
        let mut rows = vec!["Artist", "Licence", "Source", "Adaptation"];
        if licence.contains("CC BY 4.0") {
            rows.push("LicenceURL");
            assert!(value("LicenceURL").is_some_and(|link| link.contains("creativecommons.org/licenses/by/4.0")), "{name}: {fields}");
        }
        for row in rows {
            assert!(value(row).is_some(), "{name}: {row} in {fields}");
            assert!(w.state().element(&format!("pane.data.{row}")).is_some(), "{name}: {row} is in the Shape Data window");
        }
        if name == symbol {
            assert!(licence.contains("CC BY 4.0"), "{name}: {licence}");
        }
    }
    assert_eq!(w.state().ui_panics(), 0);
}

/// The crop stencils of the program, which the garden's plants come from.
fn crop_stencil_ids() -> Vec<&'static str> {
    diacraft_engine::stencil::bundled_rows::rows().iter().map(|row| row.id).filter(|id| id.starts_with("crops-")).collect()
}

/// Opens and shows the stencil `id`, and answers the name of its first master, which the pane shows without scrolling.
fn show_crops(w: &mut Window, id: &str) -> String {
    run(w, "stencil.open", json!({"id": id}));
    assert!(w.state_mut().show_stencil(id), "{id}");
    w.rest();
    let list = run(w, "stencil.list", json!({}));
    let first = list["stencils"].as_array().unwrap().iter().find(|s| s["id"] == id).and_then(|s| s["masters"][0]["name"].as_str().map(str::to_owned));
    first.unwrap_or_else(|| panic!("{id}: the crops are listed"))
}

/// P2: a person's drop of a plant of each of the five crop stencils asks its five rows. Waits.
#[test]
fn a_plant_drop_asks_its_five_rows() {
    let crops = crop_stencil_ids();
    assert_eq!(crops.len(), 5, "{crops:?}");
    for id in crops {
        let mut w = edit_window(WIDE);
        let first = show_crops(&mut w, id);
        drag_tile_to(&mut w, &first, 3.0, 5.0);
        assert_eq!(asked_rows(&w), ["Variety", "Spacing", "Sown", "GermMin", "GermMax"], "{id} {first}: {}", asked(&w));
        close_card(&mut w);
        assert_eq!(shape_ids(&w).len(), 1, "{id}: a closed card keeps the plant");
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// A person's drop of a plant in a metric garden shows its spacing in centimetres on the card, and in a US garden in inches.
#[test]
fn a_plant_card_shows_the_spacing_in_the_units_of_the_garden() {
    for (units, shown) in [("metric", "0 cm."), ("us", "0 in.")] {
        let mut w = window_from_template_in("raised_bed_garden", units);
        let first = show_crops(&mut w, "crops-vegetables");
        drag_tile_to(&mut w, &first, 3.0, 4.0);
        let spacing = asked_fields(&w).into_iter().find(|(row, _)| row == "Spacing").map(|(_, value)| value);
        assert_eq!(spacing.as_deref(), Some(shown), "{units}: {}", asked(&w));
        close_card(&mut w);
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// The laid-out texts of the last frame.
fn galleys(w: &Window) -> Vec<std::sync::Arc<egui::Galley>> {
    fn walk(shape: &egui::Shape, out: &mut Vec<std::sync::Arc<egui::Galley>>) {
        match shape {
            egui::Shape::Text(t) => out.push(t.galley.clone()),
            egui::Shape::Vec(inner) => inner.iter().for_each(|s| walk(s, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in &w.output().shapes {
        walk(&clipped.shape, &mut out);
    }
    out
}

/// The Shape Data pane at its first width (280 points) shows a plant's two germination labels whole, on two lines each, so that a person tells them apart.
#[test]
fn the_shape_data_pane_shows_both_germination_labels_whole() {
    let mut w = window_from_template_in("raised_bed_garden", "metric");
    let first = show_crops(&mut w, "crops-vegetables");
    let plant = drop_tile(&mut w, &first, 3.0, 4.0);
    run_command(&mut w, "edit.select", json!({"ids": [plant]}));
    run_command(&mut w, "window.pane", json!({"pane": "shape_data", "shown": true}));
    for words in ["Germination from (days)", "Germination to (days)"] {
        let drawn = galleys(&w).into_iter().find(|g| g.job.text == words).unwrap_or_else(|| panic!("{words} is not drawn whole"));
        assert!(!drawn.elided && drawn.rows.len() >= 2, "{words}: {} rows, cut {}", drawn.rows.len(), drawn.elided);
    }
    assert_eq!(w.state().ui_panics(), 0);
}

/// Drags the tile `name` over the shape at `over` until its arrows show, on to its arrow `side`, and lets go there.
fn tile_onto_arrow(w: &mut Window, name: &str, over: Pos2, side: &str) {
    let start = w.state().element(&format!("shapes.tile.{name}")).expect("the tile is drawn").rect.center();
    rest_at(w, start);
    button(w, start, true);
    glide(w, start, over);
    w.advance(ARROWS_DELAY);
    w.step();
    let target = arrow(w, side);
    glide(w, over, target);
    button(w, target, false);
    w.rest();
}

/// A Raised Bed shows no AutoConnect arrows: not to the pointer, not to Alt with an arrow key, and a drag from another shape's arrow takes no bed. The rectangle beside it keeps its arrows.
#[test]
fn a_raised_bed_has_no_autoconnect_arrows() {
    let mut w = window_from_template("raised_bed_garden");
    // The page is at 1 inch to 1 foot: the bed is 6 by 3 inches of paper.
    let bed = drop_tile(&mut w, "Raised Bed", 4.0, 4.0);
    rectangle_at(&mut w, 9.5, 4.0);
    run_command(&mut w, "edit.select", json!({"ids": []}));
    let on_bed = at(&w, 4.0, 4.0);
    show_arrows(&mut w, on_bed);
    assert!(elements_named(&w, "autoconnect.arrow.").is_empty(), "no arrows over a bed");
    run_command(&mut w, "edit.select", json!({"ids": [bed]}));
    show_arrows(&mut w, on_bed);
    assert!(elements_named(&w, "autoconnect.arrow.").is_empty(), "nor over a selected one");
    let before = shape_ids(&w);
    key(&mut w, Key::ArrowRight, Modifiers::ALT);
    assert_eq!(shape_ids(&w), before, "Alt+Right takes no arrow of a bed");
    run_command(&mut w, "edit.select", json!({"ids": []}));
    let on_rect = at(&w, 9.5, 4.0);
    show_arrows(&mut w, on_rect);
    let from = arrow(&w, "left");
    rest_at(&mut w, from);
    button(&mut w, from, true);
    glide(&mut w, from, on_bed);
    assert_eq!(w.state().autoconnect_drag_target(), None, "a bed is no target of a drag");
    button(&mut w, on_bed, false);
    w.rest();
    assert_eq!(shape_ids(&w), before, "and no connector was made");
    // A bed tile let go on the rectangle's arrow is dropped there as any drop of it is, and joined to nothing.
    tile_onto_arrow(&mut w, "Raised Bed", on_rect, "down");
    close_card(&mut w);
    let after = shape_ids(&w);
    assert_eq!(after.len(), before.len() + 1, "the bed alone, with no connector: {after:?}");
    assert!(w.state().session().document().unwrap().pages.get(0).unwrap().connects.is_empty(), "nothing is glued");
    assert_eq!(w.state().ui_panics(), 0);
}

/// P3 and C1: the Planting Key's tile drops the group the rule builds, and asks nothing. Waits.
#[test]
fn the_planting_key_tile_drops_the_key() {
    let mut w = edit_window(WIDE);
    run(&mut w, "stencil.open", json!({"id": "garden-planning"}));
    assert!(w.state_mut().show_stencil("garden-planning"));
    w.rest();
    let id = drop_tile(&mut w, "Planting Key", 4.0, 5.0);
    assert!(asked(&w).is_null());
    assert_eq!(word_of(&mut w, id), "planting-key");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A window of `size` in `theme` whose frames a software painter can read (`stencils::paint`).
fn painted_window(app: DiacraftApp, size: [f32; 2], theme: &str, textures: &crate::stencils::Textures) -> Window {
    let mut w =
        egui_kittest::Harness::builder().with_size(size).with_pixels_per_point(1.0).with_step_dt(1.0 / 60.0).renderer(textures.clone()).build_eframe(
            |_| app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline()),
        );
    w.rest();
    run_command(&mut w, "window.theme", json!({ "theme": theme }));
    w
}

/// Pictures of the Repeat Plants card, of the notice and of the two templates' pictures, written to the folder `GP_WINDOW_SHOTS` names, for a person to look at. Not a test of anything.
#[test]
#[ignore = "writes pictures of the card, the notice and the template pictures to GP_WINDOW_SHOTS, for a person to look at"]
fn a_look_at_the_card_the_notice_and_the_pictures() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("GP_WINDOW_SHOTS").expect("GP_WINDOW_SHOTS names the folder to write to"));
    let note = "Space 5 is taken by Studio equipment. The breaker went to space 9.".to_owned();
    for theme in ["light", "dark"] {
        for (size, name) in [(WIDE, "wide"), ([480.0, 480.0], "narrow")] {
            let textures = Textures::default();
            let mut session = diacraft_testkit::fixtures::landscape_session();
            session.set_follow_double(Some(says));
            rules_say(&[]);
            let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer());
            let mut w = painted_window(app, size, theme, &textures);
            run_command(&mut w, "view.zoom", json!({"percent": 100}));
            let id = run(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 5.0, "y": 4.0}))["id"].as_u64().unwrap();
            make_plant(&mut w, id, "6 IN");
            rules_say(std::slice::from_ref(&note));
            run(&mut w, "shape.move", json!({"ids": [id], "dx": 0.25, "dy": 0}));
            save_png(&dir.join(format!("{theme}-{name}-notice.png")), paint(&w, &textures));
            rules_say(&[]);
            let on_plant = at(&w, 5.25, 4.0);
            right_click(&mut w, on_plant);
            if w.state().element("menu.ShapeAction.RepeatPlants").is_some() {
                press(&mut w, "menu.ShapeAction.RepeatPlants");
                w.rest();
                save_png(&dir.join(format!("{theme}-{name}-card.png")), paint(&w, &textures));
                retype(&mut w, "repeat.rows", "50");
                retype(&mut w, "repeat.columns", "50");
                press(&mut w, "repeat.ok");
                w.rest();
                save_png(&dir.join(format!("{theme}-{name}-card-refused.png")), paint(&w, &textures));
            }
        }
    }
    // The two pictures of the templates at a gallery tile's size and a detail's, side by side.
    for (size, name) in [(egui::vec2(128.0, 96.0), "tile"), (egui::vec2(400.0, 300.0), "detail")] {
        let textures = Textures::default();
        let width = size.x * 2.0 + 30.0;
        let mut harness =
            egui_kittest::Harness::builder().with_size([width, size.y + 20.0]).with_pixels_per_point(1.0).renderer(textures.clone()).build_ui(
                move |ui| {
                    for (n, subject) in [Subject::RaisedBed, Subject::ElectricalPanel].into_iter().enumerate() {
                        let at = egui::pos2(10.0 + n as f32 * (size.x + 10.0), 10.0);
                        diacraft_ui_egui::template_art::paint(ui.painter(), egui::Rect::from_min_size(at, size), subject);
                    }
                },
            );
        // Two frames: the first lays the shapes out and hands the renderer its textures.
        harness.step();
        harness.step();
        save_png(&dir.join(format!("pictures-{name}.png")), paint(&harness, &textures));
    }
}

/// Pictures of a plant's card in a metric garden, of its Shape Data pane and of a bed with the pointer on it, written to the folder `GP_WINDOW_SHOTS` names, for a person to look at.
/// Not a test of anything.
#[test]
#[ignore = "writes pictures of a metric plant's card and pane and of a bed to GP_WINDOW_SHOTS, for a person to look at"]
fn a_look_at_the_metric_plant_and_the_bed() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("GP_WINDOW_SHOTS").expect("GP_WINDOW_SHOTS names the folder to write to"));
    for theme in ["light", "dark"] {
        let textures = Textures::default();
        let session = diacraft_testkit::fixtures::landscape_session();
        let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer());
        let mut w = painted_window(app, [1280.0, 900.0], theme, &textures);
        run_command(&mut w, "window.backstage", json!({"page": "New"}));
        run_command(&mut w, "window.templateDetail", json!({"template": "raised_bed_garden"}));
        w.rest();
        hit(&mut w, "backstage.detail.units.metric");
        hit(&mut w, "backstage.detail.create");
        let bed = drop_tile(&mut w, "Raised Bed", 4.0, 4.0);
        let first = show_crops(&mut w, "crops-vegetables");
        drag_tile_to(&mut w, &first, 3.0, 4.0);
        save_png(&dir.join(format!("{theme}-metric-plant-card.png")), paint(&w, &textures));
        close_card(&mut w);
        let plant = *shape_ids(&w).last().unwrap();
        run_command(&mut w, "edit.select", json!({"ids": [plant]}));
        run_command(&mut w, "window.pane", json!({"pane": "shape_data", "shown": true}));
        w.rest();
        save_png(&dir.join(format!("{theme}-metric-plant-pane.png")), paint(&w, &textures));
        run_command(&mut w, "window.pane", json!({"pane": "shape_data", "shown": false}));
        run_command(&mut w, "edit.select", json!({"ids": [bed]}));
        let on_bed = at(&w, 5.5, 4.0);
        show_arrows(&mut w, on_bed);
        save_png(&dir.join(format!("{theme}-metric-bed-hover.png")), paint(&w, &textures));
    }
}

/// The point of the page, in inches, at the middle of space `n` of a 12-space enclosure dropped at (3, 4.25): 3.4 by 4.32 inches, odd spaces on the left, one row of two every
/// 0.52 inch, the first 1.06 below the top.
fn space_of_twelve(n: u32) -> (f64, f64) {
    let (column, row) = (f64::from((n - 1) % 2), f64::from((n - 1) / 2));
    (3.0 - 1.7 + 1.06 + 1.28 * column, 4.25 + 2.16 - 1.06 - 0.52 * row)
}

/// Pictures of the two templates' details and of drawings made with the real parts, written to the folder `GP_WINDOW_SHOTS` names, for a person to look at. Not a test of anything.
#[test]
#[ignore = "writes pictures of the real parts to GP_WINDOW_SHOTS, for a person to look at"]
fn a_look_at_the_real_parts() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("GP_WINDOW_SHOTS").expect("GP_WINDOW_SHOTS names the folder to write to"));
    for template in ["raised_bed_garden", "residential_electrical_panel"] {
        let textures = Textures::default();
        let session = diacraft_testkit::fixtures::landscape_session();
        let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer());
        let mut w = painted_window(app, [1280.0, 900.0], "light", &textures);
        run_command(&mut w, "window.backstage", json!({"page": "New"}));
        run_command(&mut w, "window.templateDetail", json!({"template": template}));
        w.rest();
        save_png(&dir.join(format!("{template}-detail.png")), paint(&w, &textures));
        hit(&mut w, "backstage.detail.units.us");
        hit(&mut w, "backstage.detail.create");
        if template == "raised_bed_garden" {
            drag_tile_to(&mut w, "Raised Bed", 4.5, 4.0);
            save_png(&dir.join("garden-bed-card.png"), paint(&w, &textures));
            retype(&mut w, "ask.BedLength", "8 ft");
            retype(&mut w, "ask.BedWidth", "4 ft");
            hit(&mut w, "ask.ok");
            let first = show_crops(&mut w, "crops-vegetables");
            drag_tile_to(&mut w, &first, 2.0, 5.0);
            save_png(&dir.join("garden-plant-card.png"), paint(&w, &textures));
            close_card(&mut w);
            let plant = *shape_ids(&w).last().unwrap();
            for (row, value) in [("Spacing", "12 in"), ("Sown", "2027-05-01"), ("GermMin", "7"), ("GermMax", "10")] {
                run(&mut w, "shapedata.set", json!({"id": plant, "row": row, "value": value}));
            }
            let on_plant = at(&w, 2.0, 5.0);
            right_click(&mut w, on_plant);
            press(&mut w, "menu.ShapeAction.RepeatPlants");
            w.rest();
            retype(&mut w, "repeat.rows", "3");
            save_png(&dir.join("garden-repeat-card.png"), paint(&w, &textures));
            hit(&mut w, "repeat.ok");
            run(&mut w, "stencil.open", json!({"id": "garden-planning"}));
            assert!(w.state_mut().show_stencil("garden-planning"));
            w.rest();
            drop_tile(&mut w, "Planting Key", 9.6, 4.5);
            save_png(&dir.join("garden-drawing.png"), paint(&w, &textures));
        } else {
            drop_tile(&mut w, "Panel Enclosure, 12 Spaces", 3.0, 4.25);
            for (space, name) in [(5, "Studio equipment"), (7, "Kitchen outlets")] {
                let (x, y) = space_of_twelve(space);
                let id = drop_tile(&mut w, "Single-Pole Breaker", x, y);
                run(&mut w, "shapedata.set", json!({"id": id, "row": "Circuit", "value": name}));
            }
            drop_tile(&mut w, "Single-Pole Breaker", 8.0, 4.0);
            let (x, y) = space_of_twelve(5);
            drag_with(&mut w, (8.0, 4.0), (x, y + 0.05), Modifiers::ALT);
            let symbol = drop_tile(&mut w, "Single-Pole Breaker Symbol", 6.5, 6.5);
            run(&mut w, "shapedata.set", json!({"id": symbol, "row": "Circuit", "value": "Studio equipment"}));
            drop_tile(&mut w, "Load", 9.0, 6.5);
            drop_tile(&mut w, "Panel Directory", 8.5, 2.8);
            save_png(&dir.join("panel-drawing.png"), paint(&w, &textures));
            drag_tile_to(&mut w, "Single-Pole Breaker", x, y + 0.05);
            save_png(&dir.join("panel-drop-on-taken.png"), paint(&w, &textures));
        }
    }
}
