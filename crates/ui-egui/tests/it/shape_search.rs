//! Search for shapes and Quick Shapes in the Shapes window.
//!
//! The box at the top of the window narrows the stencil on view as words are typed, and Enter or the magnifier searches every stencil: the results are a stencil of their own, each
//! stencil's matches under its name, the headings and their shapes in the order of the names, four shapes to a heading until More results shows more, and Stop search in the
//! magnifier's place while they are on view (to -6). The Quick Shapes of each stencil stand above a thin divider, the Quick Shapes
//! stencil gathers them, a master is added or taken away with its right-click menu or by dragging it across the divider, and the AutoConnect flyout offers them.

use diacraft_ui_egui::edit::autoconnect::{ARROWS_DELAY, FLYOUT_DELAY};
use diacraft_ui_egui::theme::Tokens;
use egui::accesskit::Role;
use egui::epaint::{ClippedPrimitive, Primitive, Vertex};
use egui::{Event, Key, Modifiers, MouseWheelSource, MouseWheelUnit, PointerButton, Pos2, Rect, Shape, TouchPhase, vec2};
use egui_kittest::kittest::{By, Queryable};
use serde_json::{Value, json};

use crate::editing::{drag_tile_to, edit_window, key, type_text};
use crate::support::{Rest, TempDir, Window, click, drag, elements_named, input, move_to, run_command};

fn window() -> Window {
    edit_window([1280.0, 900.0])
}

fn tile_names(w: &Window) -> Vec<String> {
    let mut tiles = elements_named(w, "shapes.tile.");
    tiles.sort_by(|a, b| a.1.min.y.total_cmp(&b.1.min.y).then(a.1.min.x.total_cmp(&b.1.min.x)));
    tiles.into_iter().map(|(n, ..)| n.trim_start_matches("shapes.tile.").to_owned()).collect()
}

fn rect_of(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

/// Every tile of the list by its master's name, in reading order. The window notes a tile under its master's name (`shapes.tile.<name>`) when the name is the only one of the list, and
/// under its master's key (`shapes.tileId.<key>`) when two masters of the list share it (the results keep both): such a tile is read here by the name of the master its key
/// names, so that a name two stencils share is listed once for each.
fn every_tile_name(w: &Window) -> Vec<String> {
    let mut tiles: Vec<(String, Rect)> =
        elements_named(w, "shapes.tile.").into_iter().map(|(n, r, _)| (n.trim_start_matches("shapes.tile.").to_owned(), r)).collect();
    tiles.extend(elements_named(w, "shapes.tileId.").into_iter().filter_map(|(n, r, _)| {
        let id = n.trim_start_matches("shapes.tileId.").rsplit(['\u{1}', '\u{2}']).next()?;
        diacraft_engine::stencil::find_master(id).map(|m| (m.name.to_owned(), r))
    }));
    tiles.sort_by(|a, b| a.1.min.y.total_cmp(&b.1.min.y).then(a.1.min.x.total_cmp(&b.1.min.x)));
    tiles.into_iter().map(|(name, _)| name).collect()
}

fn headings(w: &Window) -> Vec<String> {
    let mut found = elements_named(w, "shapes.group.");
    found.sort_by(|a, b| a.1.min.y.total_cmp(&b.1.min.y));
    found.into_iter().map(|(n, ..)| n.trim_start_matches("shapes.group.").to_owned()).collect()
}

fn state(w: &Window) -> Value {
    w.state().window_state()
}

/// A click in the box, the words typed, and Enter.
fn search_for(w: &mut Window, words: &str) {
    let at = rect_of(w, "shapes.filter").center();
    click(w, at);
    w.rest();
    type_text(w, words);
    key(w, Key::Enter, Modifiers::NONE);
}

fn right_click(w: &mut Window, pos: Pos2) {
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false] {
        input(w, Event::PointerButton { pos, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
    }
    w.step();
    w.step();
}

/// Basic Shapes' default Quick Shapes, the eight above the reference's divider.
const BASIC_QUICK: [&str; 8] = ["Rectangle", "Square", "Circle", "Ellipse", "Right Triangle", "Triangle", "Rotated Triangle", "Pentagon"];

/// [`BASIC_QUICK`] with `name` put in at `at`.
fn quick_with(at: usize, name: &'static str) -> Vec<&'static str> {
    let mut all = BASIC_QUICK.to_vec();
    all.insert(at, name);
    all
}

fn quick_names(w: &mut Window, stencil: &str) -> Vec<String> {
    let v = w.state_mut().execute("stencil.quick", &json!({ "stencil": stencil })).unwrap();
    v["stencils"][0]["masters"].as_array().unwrap().iter().map(|m| m["name"].as_str().unwrap().to_owned()).collect()
}

// ------------------------------------------------------------------------------------------------------------------------------- search

/// Typing narrows the stencil on view as before; Enter searches every stencil, and the results are a stencil of their own, each stencil's matches under its name: the headings in
/// the order of the names, four shapes under each until More results shows more.
#[test]
fn enter_in_the_box_searches_every_stencil_and_shows_the_results_under_the_stencils_names() {
    let mut w = window();
    assert!(w.state().element("shapes.search.button").is_some(), "the box has its magnifier");
    let at = rect_of(&w, "shapes.filter").center();
    click(&mut w, at);
    w.rest();
    type_text(&mut w, "arrow");
    // Typing alone narrows the stencil on view by name: Basic Shapes has no shape with "arrow" in its name.
    assert_eq!(state(&w)["stencil"], "basic");
    assert_eq!(state(&w)["shapeFilterCount"], 0);
    assert!(state(&w)["shapeSearch"].is_null());
    key(&mut w, Key::Enter, Modifiers::NONE);
    let s = state(&w);
    assert_eq!(s["stencil"], "search", "{s}");
    assert_eq!((s["shapeSearch"]["text"].as_str(), s["shapeSearch"]["mode"].as_str()), (Some("arrow"), Some("all")));
    assert_eq!(s["shapeFilter"], "arrow", "the box keeps the words");
    // The headings stand in the order of the stencils' names, whether or not a stencil is open.
    let first =
        ["Annotations", "Arrow Shapes", "Basic Flowchart", "Basic Shapes", "Blocks", "Blocks Raised", "Blocks With Perspective", "BPMN Shapes"]
            .map(str::to_owned);
    assert!(headings(&w).starts_with(&first), "{:?}", headings(&w));
    // Under a heading, its first four shapes in the order of their names.
    let tiles = every_tile_name(&w);
    for name in ["North arrow 1", "North arrow 4", "Arced Line Arrow", "Bent Arrow", "Off-Page Reference"] {
        assert!(tiles.contains(&name.to_owned()), "{name} in {tiles:?}");
    }
    for past in ["Rectangle", "Right Arrow"] {
        assert!(!tiles.contains(&past.to_owned()), "{past} in {tiles:?}");
    }
    assert!(rect_of(&w, "shapes.group.Basic Flowchart").min.y < rect_of(&w, "shapes.tile.Off-Page Reference").min.y);
    assert!(rect_of(&w, "shapes.tile.Off-Page Reference").max.y < rect_of(&w, "shapes.group.Basic Shapes").min.y);
    // A heading that holds more than four has More results under its tiles, and one that holds fewer has none.
    let more = rect_of(&w, "shapes.moreResults.arrows");
    assert!(rect_of(&w, "shapes.tile.Bent Arrow").max.y <= more.min.y + 1.0);
    assert!(more.max.y <= rect_of(&w, "shapes.group.Basic Flowchart").min.y + 1.0);
    assert!(w.state().element("shapes.moreResults.flowchart").is_none());
    // A master of the results drops as any does.
    drag_tile_to(&mut w, "Bent Arrow", 4.0, 4.0);
    let doc = w.state().session().document().unwrap();
    let page = doc.pages.get(0).unwrap();
    assert_eq!(page.shapes.len(), 1);
    assert_eq!(doc.master(page.shapes.get(0).unwrap().master.unwrap()).unwrap().name.as_deref(), Some("Bent Arrow"));
}

#[test]
fn the_magnifier_searches_too_and_the_words_are_whole_words() {
    let mut w = window();
    let at = rect_of(&w, "shapes.filter").center();
    click(&mut w, at);
    // "Rect" is a whole word of Furniture's "Rect. table": the part of a word is one no master holds whole.
    type_text(&mut w, "rectang");
    let go = rect_of(&w, "shapes.search.button").center();
    click(&mut w, go);
    w.rest();
    assert_eq!(state(&w)["stencil"], "search");
    assert!(tile_names(&w).is_empty(), "a part of a word is not a word");
    assert!(state(&w)["shapeSearch"]["matches"] == 0);
    assert!(w.state().element("shapes.empty").is_some(), "the window says so");
    // The whole word finds it, with the box left as it is and searched again.
    run_command(&mut w, "shapes.search", json!({"text": "rectangle"}));
    // The stencils in the order of their names, four shapes under each in the order of theirs. Basic Shapes' Rectangle shares its name with Drawing Tool Shapes' and Marketing
    // Diagrams': tiles of one name are each named by their key.
    let keyed: Vec<String> = elements_named(&w, "shapes.tileId.").into_iter().map(|(name, ..)| name).collect();
    assert!(keyed.iter().any(|k| k == "shapes.tileId.rectangle") && keyed.iter().any(|k| k == "shapes.tileId.marketing.rectangle"), "{keyed:?}");
    assert_eq!(
        tile_names(&w),
        [
            "Reference rectangle",
            "Rounded Rectangle Banner 1",
            "Rounded Rectangle Banner 2",
            "Process",
            "Round Corner Rectangle",
            "Round Diagonal Corner Rectangle",
            "Round Same Side Corner Rectangle",
            "Chamfered rectangle",
            "Diagonal rectangle",
            "Rounded rectangle",
            "Bordered rectangle",
            "Data store 3",
            "Framed rectangle",
            "Open rectangle",
        ]
    );
    // Basic Shapes holds twelve: a press of its More results shows them all.
    assert!(w.state().element("shapes.moreResults.basic").is_some());
    run_command(&mut w, "shapes.moreResults", json!({"stencil": "basic"}));
    assert!(w.state().element("shapes.moreResults.basic").is_none());
    assert!(tile_names(&w).contains(&"Snip Corner Rectangle".to_owned()));
}

#[test]
fn the_other_names_of_a_shape_find_it_through_its_search_words() {
    let mut w = window();
    run_command(&mut w, "shapes.search", json!({"text": "rhombus"}));
    assert_eq!(tile_names(&w), ["Diamond"]);
    assert_eq!(headings(&w), ["Basic Shapes"]);
}

#[test]
fn a_master_two_open_stencils_share_is_listed_for_each_as_a_tile_of_its_own() {
    // Blocks lists Connectors' Dynamic connector as its own member, with a drop of its own.
    let mut w = window();
    for stencil in ["connectors", "blocks"] {
        run_command(&mut w, "stencil.open", json!({"id": stencil}));
    }
    run_command(&mut w, "shapes.search", json!({"text": "dynamic connector"}));
    let tiles: Vec<String> = elements_named(&w, "shapes.tileId.")
        .into_iter()
        .map(|(name, ..)| name)
        .filter(|name| name.ends_with("connectors.dynamic-connector"))
        .collect();
    assert_eq!(tiles.len(), 2, "{tiles:?}");
    assert_ne!(tiles[0], tiles[1]);
}

/// Two masters of one name in two stencils are two results (each stencil's matches under its name): Basic Flowchart's Decision and UML Activity's are both listed, each
/// under its stencil's heading and noted by its own key, as the window notes a name two tiles share.
#[test]
fn two_masters_of_one_name_in_two_stencils_are_both_listed_under_their_stencils() {
    let mut w = window();
    run_command(&mut w, "shapes.search", json!({"text": "decision"}));
    let flowchart = w.state().element("shapes.tileId.decision").map(|e| e.rect);
    let activity = w.state().element("shapes.tileId.uml-activity.decision").map(|e| e.rect);
    assert!(flowchart.is_some() && activity.is_some(), "both Decisions are tiles: {:?}", every_tile_name(&w));
    assert_ne!(flowchart, activity, "each a tile of its own");
    assert!(w.state().element("shapes.tile.Decision").is_none(), "a name two tiles share names neither");
    let shown = headings(&w);
    assert!(shown.contains(&"Basic Flowchart".to_owned()) && shown.contains(&"UML Activity".to_owned()), "{shown:?}");
    // Audit's and Process Improvement's Decision share the name too: four in all.
    assert!(every_tile_name(&w).iter().filter(|t| *t == "Decision").count() == 4, "{:?}", every_tile_name(&w));
}

#[test]
fn all_of_the_words_is_the_default_and_any_is_a_mode() {
    let mut w = window();
    run_command(&mut w, "shapes.search", json!({"text": "arrow decision"}));
    assert!(every_tile_name(&w).is_empty(), "no master is both");
    run_command(&mut w, "shapes.search", json!({"mode": "any"}));
    // Right Arrow is past the first four of Arrow Shapes' heading: two presses of its More results show all of them.
    for _ in 0..2 {
        run_command(&mut w, "shapes.moreResults", json!({"stencil": "arrows"}));
    }
    // Basic Flowchart's Decision and UML Activity's, Audit's and Process Improvement's share the name: all are found, each a
    // tile of its own, noted by its master key when its name repeats.
    let tiles = every_tile_name(&w);
    assert!(tiles.iter().filter(|t| *t == "Decision").count() >= 2 && tiles.contains(&"Right Arrow".to_owned()), "{tiles:?}");
    assert_eq!(state(&w)["shapeSearch"]["mode"], "any");
    run_command(&mut w, "shapes.search", json!({"mode": "all"}));
    assert!(every_tile_name(&w).is_empty());
    let e = w.state_mut().execute("shapes.search", &json!({"mode": "some"})).unwrap_err().to_string();
    assert!(e.contains("`mode` must be `all` or `any`"), "{e}");
}

#[test]
fn clearing_the_words_clears_the_search_and_the_stencil_before_it_is_shown_again() {
    let mut w = window();
    run_command(&mut w, "window.stencil", json!({"stencil": "flowchart"}));
    search_for(&mut w, "arrow");
    assert_eq!(state(&w)["stencil"], "search");
    // Taking the words out of the box, so that its prompt shows, resets the search (the box has no cross of its own while Stop search shows).
    let at = rect_of(&w, "shapes.filter").center();
    click(&mut w, at);
    w.rest();
    key(&mut w, Key::A, Modifiers::COMMAND);
    key(&mut w, Key::Backspace, Modifiers::NONE);
    let s = state(&w);
    assert!(s["shapeSearch"].is_null(), "{s}");
    assert_eq!(s["stencil"], "flowchart", "the stencil that was shown before the search");
    assert_eq!(s["shapeFilter"], "");
    // Blank text through the command does the same, and a search that is not there is no error.
    run_command(&mut w, "shapes.search", json!({"text": "arrow"}));
    run_command(&mut w, "shapes.search", json!({"text": "  "}));
    assert!(state(&w)["shapeSearch"].is_null());
    assert_eq!(state(&w)["stencil"], "flowchart");
    run_command(&mut w, "shapes.search", json!({"text": ""}));
}

/// Census, owner ruling (a): the results are no stencil among the others. Putting another stencil on view (a command, More Shapes opening one, a template
/// that opens others) ends the search; nothing leaves the results in the title list or lets a stencil be on view beside them.
#[test]
fn another_stencil_put_on_view_ends_the_search_and_the_results_have_no_title_row() {
    let mut w = window();
    run_command(&mut w, "shapes.search", json!({"text": "arrow"}));
    assert!(w.state().element("shapes.stencil.Search Results").is_none(), "no Search Results title row");
    assert_eq!(state(&w)["stencil"], "search");
    run_command(&mut w, "window.stencil", json!({"stencil": "basic"}));
    let s = state(&w);
    assert!(s["shapeSearch"].is_null(), "another stencil on view ends the search: {s}");
    assert_eq!((s["stencil"].as_str(), s["shapeFilter"].as_str()), (Some("basic"), Some("")));
    assert!(w.state().element("shapes.stencil.Search Results").is_none());
    assert!(w.state().element("shapes.stencil.Basic Shapes").is_some(), "the title list is back");
    // What More Shapes does for a stencil that is not open: opens it and shows it.
    run_command(&mut w, "shapes.search", json!({"text": "arrow"}));
    run_command(&mut w, "stencil.open", json!({"id": "plumbing"}));
    run_command(&mut w, "window.stencil", json!({"stencil": "plumbing"}));
    let s = state(&w);
    assert!(s["shapeSearch"].is_null(), "{s}");
    assert_eq!((s["stencil"].as_str(), s["shapeFilter"].as_str()), (Some("plumbing"), Some("")));
    // A template that opens other stencils shows the first of them, and a search before it is over.
    run_command(&mut w, "shapes.search", json!({"text": "arrow"}));
    run_command(&mut w, "file.new", json!({"template": "c4_diagram"}));
    assert!(state(&w)["shapeSearch"].is_null());
    assert_ne!(state(&w)["stencil"], "search");
}

#[test]
fn a_query_that_is_refused_says_so_in_the_status_bar_and_the_results_stay() {
    let mut w = window();
    run_command(&mut w, "shapes.search", json!({"text": "arrow"}));
    let many: Vec<String> = (0..20).map(|i| format!("w{i}")).collect();
    search_for(&mut w, &many.join(" "));
    // The box holds the 20 words (the Enter searched them), the engine refused, and the results are the ones of "arrow".
    let notice = w.state().notice().unwrap_or_default().to_owned();
    assert!(notice.contains("at most 16 different words"), "{notice}");
    assert_eq!(state(&w)["shapeSearch"]["text"], "arrow");
    let e = w.state_mut().execute("shapes.search", &json!({"text": "x".repeat(70)})).unwrap_err().to_string();
    assert!(e.contains("at most 64 characters"), "{e}");
    let e = w.state_mut().execute("shapes.search", &json!({"text": 5})).unwrap_err().to_string();
    assert!(e.contains("`text` must be text"), "{e}");
}

#[test]
fn the_results_are_in_the_order_of_the_names_whichever_stencils_are_open() {
    let mut w = window();
    run_command(&mut w, "shapes.search", json!({"text": "process"}));
    let first = ["Audit Diagram Shapes", "Basic Flowchart", "Basic Shapes", "BPMN Shapes"].map(str::to_owned);
    assert!(headings(&w).starts_with(&first), "{:?} {:?}", headings(&w), tile_names(&w));
    // A template that closes the flowchart still finds it, in the same place: a stencil DiaCraft ships is searched whether or not it is open.
    run_command(&mut w, "file.new", json!({"template": "c4_diagram"}));
    run_command(&mut w, "shapes.search", json!({"text": "process"}));
    assert!(headings(&w).starts_with(&first), "{:?}", headings(&w));
}

// ------------------------------------------------------------------------------------------------------------------------- More results and Stop search

/// A stencil file of a master for each of `names`, written in `dir` and opened in the window.
fn open_stencil_of(w: &mut Window, dir: &TempDir, file: &str, names: &[String]) {
    let path = dir.file(file);
    std::fs::write(&path, crate::stencil_files::masters_named(names)).unwrap();
    run_command(w, "stencil.open", json!({"path": path.to_str().unwrap()}));
}

/// A click in the middle of the element, and the window settled.
fn hit(w: &mut Window, name: &str) {
    let at = rect_of(w, name).center();
    click(w, at);
    w.rest();
}

/// Whether the window has a button of that accessible name.
fn has_button(w: &Window, label: &'static str) -> bool {
    w.query_all(By::new().role(Role::Button).label(label)).next().is_some()
}

/// A shape of a stencil that is not open is found by its own search words, under its stencil's name (public issue #40): Plumbing's Pump is a `circulator`.
#[test]
fn a_word_of_a_shapes_own_finds_it_under_its_stencils_name() {
    let mut w = window();
    search_for(&mut w, "circulator");
    let s = state(&w);
    assert_eq!(s["stencil"], "search", "{s}");
    assert_eq!(s["shapeSearch"]["matches"], 3, "{s}");
    assert_eq!(headings(&w), ["Plumbing", "VHF-UHF-SHF"]);
    assert_eq!(tile_names(&w), ["Pump", "Circulator fixed", "Circulator reversible"]);
    // A shape of them drops as any does.
    drag_tile_to(&mut w, "Pump", 4.0, 4.0);
    let doc = w.state().session().document().unwrap();
    let page = doc.pages.get(0).unwrap();
    assert_eq!(page.shapes.len(), 1);
    assert_eq!(doc.master(page.shapes.get(0).unwrap().master.unwrap()).unwrap().name.as_deref(), Some("Pump"));
}

/// A shape of a bundled stencil that is closed (a crop, the electrical clipart) is found by its own name, listed under its stencil's heading with its own picture, and dragged to the
/// page. The stencil stays closed.
#[test]
fn a_shape_of_a_closed_bundled_stencil_has_its_picture_and_drops() {
    let mut w = window();
    search_for(&mut w, "borage");
    let s = state(&w);
    assert_eq!(s["shapeSearch"]["matches"], 1, "{s}");
    assert_eq!(headings(&w), ["Flowers"]);
    assert_eq!(tile_names(&w), ["Borage"]);
    let master = {
        let found = w.state_mut().execute("stencil.search", &json!({"text": "borage"})).unwrap();
        found["results"][0]["masters"][0]["id"].as_str().unwrap().to_owned()
    };
    w.rest();
    assert_eq!(w.state().tile_art(Some("crops-flowers"), &master), Some("icon"), "the picture is the file's own");
    drag_tile_to(&mut w, "Borage", 4.0, 4.0);
    let doc = w.state().session().document().unwrap();
    let page = doc.pages.get(0).unwrap();
    assert_eq!(page.shapes.len(), 1);
    assert_eq!(doc.master(page.shapes.get(0).unwrap().master.unwrap()).unwrap().name.as_deref(), Some("Borage"));
    let stencils = w.state().session().stencils();
    assert!(stencils.bundled_open("crops-flowers").is_none(), "the drop opened no stencil");
    assert!(!stencils.open_builtins().contains(&"crops-flowers"));
}

/// `flower` finds the Flowers shapes before the stencil is opened.
#[test]
fn flower_lists_the_flowers_stencil_while_it_is_closed() {
    let mut w = edit_window([1280.0, 1600.0]);
    search_for(&mut w, "flower");
    assert!(headings(&w).contains(&"Flowers".to_owned()), "{:?}", headings(&w));
    assert!(tile_names(&w).contains(&"Borage".to_owned()), "{:?}", tile_names(&w));
    assert!(w.state().session().stencils().bundled_open("crops-flowers").is_none());
}

/// Public issue #40: `plumbing` finds the shapes of Plumbing, none of which says the word in its name, by the stencil's subject words: one heading with its first
/// four shapes, twenty after a press of More results and all twenty-two after a second.
#[test]
fn a_stencils_subject_word_finds_its_shapes_under_its_heading() {
    let mut w = edit_window([1280.0, 1600.0]);
    search_for(&mut w, "plumbing");
    let s = state(&w);
    assert_eq!(s["shapeSearch"]["matches"], 22, "{s}");
    assert_eq!(headings(&w), ["Plumbing"]);
    let four = ["Basin", "Basin(side)", "Bath", "Bath (side)"];
    assert_eq!(tile_names(&w), four);
    hit(&mut w, "shapes.moreResults.plumbing");
    let twenty = tile_names(&w);
    assert_eq!((twenty.len(), twenty.last().map(String::as_str)), (20, Some("Toilet 2")), "{twenty:?}");
    assert_eq!(&twenty[..4], four, "the first four keep their places");
    hit(&mut w, "shapes.moreResults.plumbing");
    let all = tile_names(&w);
    assert_eq!(all.len(), 22, "{all:?}");
    assert_eq!(&all[20..], ["Towel rail", "Water surface"]);
    assert!(w.state().element("shapes.moreResults.plumbing").is_none());
}

/// The window's half: the headings stand in the order of the names, whatever order the person has put the stencils in.
#[test]
fn a_stencil_moved_to_the_top_of_the_titles_stands_in_its_place_by_name() {
    let mut w = window();
    run_command(&mut w, "stencil.open", json!({"id": "plumbing"}));
    run_command(&mut w, "shapes.moveStencil", json!({"id": "plumbing", "to": 0}));
    run_command(&mut w, "shapes.search", json!({"text": "circulator vessel", "mode": "any"}));
    assert_eq!(headings(&w), ["Equipment - Heat Exchangers", "Equipment - Vessels", "HVAC Equipment", "Plumbing", "VHF-UHF-SHF"]);
    assert!(rect_of(&w, "shapes.group.Equipment - Vessels").min.y < rect_of(&w, "shapes.group.Plumbing").min.y);
}

/// Four shapes to a heading, More results where it holds more, twenty after a press and all after a second; a new search starts every heading at four.
#[test]
fn more_results_shows_twenty_then_the_rest_and_a_new_search_starts_at_four() {
    let dir = TempDir::new("search-more");
    let mut w = edit_window([1280.0, 1600.0]);
    open_stencil_of(&mut w, &dir, "gadgets.vssx", &(1..=30).map(|n| format!("Gadget {n}")).collect::<Vec<_>>());
    open_stencil_of(&mut w, &dir, "widgets.vssx", &(1..=4).map(|n| format!("Widget {n}")).collect::<Vec<_>>());
    run_command(&mut w, "shapes.search", json!({"text": "gadget widget", "mode": "any"}));
    // Conceptual Web Site Shapes' Page element is a widget by its search words.
    assert_eq!(headings(&w), ["Conceptual Web Site Shapes", "gadgets", "widgets"]);
    let named = |w: &Window, start: &str| tile_names(w).into_iter().filter(|name| name.starts_with(start)).collect::<Vec<_>>();
    let four = ["Gadget 1", "Gadget 10", "Gadget 11", "Gadget 12"];
    assert_eq!(named(&w, "Gadget"), four);
    assert_eq!(named(&w, "Widget"), ["Widget 1", "Widget 2", "Widget 3", "Widget 4"]);
    assert!(w.state().element("shapes.moreResults.file-1").is_some());
    assert!(w.state().element("shapes.moreResults.file-2").is_none(), "a heading of four has no More results");
    hit(&mut w, "shapes.moreResults.file-1");
    let twenty = named(&w, "Gadget");
    assert_eq!(twenty.len(), 20, "{twenty:?}");
    assert_eq!(&twenty[..4], four, "the first four keep their places");
    assert!(w.state().element("shapes.moreResults.file-1").is_some());
    hit(&mut w, "shapes.moreResults.file-1");
    assert_eq!(named(&w, "Gadget").len(), 30);
    assert!(w.state().element("shapes.moreResults.file-1").is_none());
    // A program is told in words when a heading has nothing more, or is no heading.
    let e = w.state_mut().execute("shapes.moreResults", &json!({"stencil": "file-2"})).unwrap_err().to_string();
    assert!(e.contains("every search result"), "{e}");
    let e = w.state_mut().execute("shapes.moreResults", &json!({"stencil": "nothing"})).unwrap_err().to_string();
    assert!(e.contains("no search results are under"), "{e}");
    let e = w.state_mut().execute("shapes.moreResults", &json!({})).unwrap_err().to_string();
    assert!(e.contains("stencil"), "{e}");
    // A change of mode and a new search start at four again.
    run_command(&mut w, "shapes.search", json!({"mode": "any"}));
    assert_eq!(named(&w, "Gadget"), four);
    run_command(&mut w, "shapes.moreResults", json!({"stencil": "file-1"}));
    run_command(&mut w, "shapes.search", json!({"text": "gadget widget"}));
    assert_eq!(named(&w, "Gadget"), four);
    run_command(&mut w, "shapes.search", json!({"text": ""}));
    assert!(w.state().command_enabled("shapes.moreResults").is_err(), "no search, no more results");
}

/// More results takes the keyboard in the Tab order, and Enter and Space press it. Where the row goes with the press, the keyboard moves to the first shape it showed.
#[test]
fn more_results_takes_the_keyboard_and_enter_and_space_press_it() {
    let dir = TempDir::new("search-more-keys");
    let mut w = edit_window([1280.0, 1600.0]);
    open_stencil_of(&mut w, &dir, "gadgets.vssx", &(1..=30).map(|n| format!("Gadget {n}")).collect::<Vec<_>>());
    search_for(&mut w, "gadget");
    hit(&mut w, "shapes.tile.Gadget 1");
    key(&mut w, Key::Tab, Modifiers::NONE);
    assert_eq!(state(&w)["shapesFocus"], "moreResults:file-1");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(tile_names(&w).len(), 20);
    assert_eq!(state(&w)["shapesFocus"], "moreResults:file-1", "the row stays and keeps the keyboard");
    key(&mut w, Key::Space, Modifiers::NONE);
    w.rest();
    assert_eq!(tile_names(&w).len(), 30);
    // In the order of the names the twenty-first is Gadget 28.
    assert_eq!(state(&w)["shapesFocus"], "tile:28", "the first shape the press showed");
    assert!(w.state().session().document().unwrap().pages.get(0).unwrap().shapes.is_empty(), "no key reached the drawing");
}

/// While the results are on view the magnifier is Stop search and the box has no cross; a press takes the results away, empties the box and shows the stencil
/// that was on view. Nothing found says No matches.
#[test]
fn stop_search_takes_the_results_away_and_nothing_found_says_no_matches() {
    let mut w = window();
    assert!(has_button(&w, "Start search") && !has_button(&w, "Stop search"));
    search_for(&mut w, "arrow");
    assert!(has_button(&w, "Stop search") && !has_button(&w, "Start search"));
    assert!(w.state().element("shapes.filter.clear").is_none(), "the box has no cross while Stop search shows");
    hit(&mut w, "shapes.search.button");
    let s = state(&w);
    assert!(s["shapeSearch"].is_null(), "{s}");
    assert_eq!((s["stencil"].as_str(), s["shapeFilter"].as_str()), (Some("basic"), Some("")));
    assert!(texts(&w).iter().any(|(text, _)| text == "Search shapes"), "the box shows its prompt again");
    assert!(has_button(&w, "Start search"));
    search_for(&mut w, "zzzz");
    let words = texts(&w);
    let line = |wanted: &str| words.iter().find(|(text, _)| text == wanted).map(|(_, r)| r.min.y).unwrap_or_else(|| panic!("{wanted}: {words:?}"));
    assert!(line("No matches") < line("Try fewer words, or the other spelling of one."));
    assert!(has_button(&w, "Stop search"));
}

/// The box empties and the magnifier is back with the search: no other stencil can be on view while the results are, so the box never holds the words of a search over another stencil.
#[test]
fn the_box_is_empty_and_has_its_magnifier_once_another_stencil_ended_the_search() {
    let mut w = window();
    search_for(&mut w, "arrow");
    assert!(has_button(&w, "Stop search") && w.state().element("shapes.filter.clear").is_none());
    run_command(&mut w, "window.stencil", json!({"stencil": "basic"}));
    assert!(state(&w)["shapeSearch"].is_null(), "the search is over");
    assert_eq!((has_button(&w, "Stop search"), has_button(&w, "Start search")), (false, true));
    assert_eq!(state(&w)["shapeFilter"], "");
    assert!(w.state().element("shapes.filter.clear").is_none(), "the box is empty");
    // Words typed narrow the stencil, and the box has its clear cross again.
    run_command(&mut w, "window.shapeFilter", json!({"query": "tri"}));
    assert!(w.state().element("shapes.filter.clear").is_some());
    assert!(state(&w)["shapeSearch"].is_null());
}

// ------------------------------------------------------------------------------------------------------------------------- the results take the list's place

/// The title rows as the window lists them, from the top: the Quick Shapes row, then each stencil's.
fn title_rows(w: &Window) -> Vec<String> {
    let mut rows = elements_named(w, "shapes.stencil.");
    rows.sort_by(|a, b| a.1.min.y.total_cmp(&b.1.min.y));
    rows.into_iter().map(|(n, ..)| n.trim_start_matches("shapes.stencil.").to_owned()).collect()
}

/// Census, owner ruling (a): while a search is on, the results stand where the title list and the open stencil's tiles stood. No title row (the open
/// stencil's, Quick Shapes', or a Search Results one) is drawn, nor the divider that sizes the list; a stencil is on view only as the heading of its results.
#[test]
fn a_search_takes_the_place_of_the_stencil_list_and_shows_no_title_row() {
    let mut w = window();
    run_command(&mut w, "stencil.open", json!({"id": "plumbing"}));
    run_command(&mut w, "window.stencil", json!({"stencil": "flowchart"}));
    let before = title_rows(&w);
    assert!(
        before.len() >= 4 && before.contains(&"Quick Shapes".to_owned()) && before.contains(&"Basic Shapes".to_owned()),
        "the list holds several stencils: {before:?}"
    );
    let more = rect_of(&w, "shapes.more");
    search_for(&mut w, "arrow");
    assert_eq!(state(&w)["stencil"], "search");
    assert!(title_rows(&w).is_empty(), "no title row while the search is on: {:?}", title_rows(&w));
    for gone in ["shapes.titles", "shapes.divider", "shapes.stencil.Search Results", "shapes.stencil.Quick Shapes", "shapes.stencil.Basic Shapes"] {
        assert!(w.state().element(gone).is_none(), "{gone} is not drawn during a search");
    }
    // Basic Shapes shows only as a heading of its results, and the box and More Shapes stay where they were.
    assert!(headings(&w).contains(&"Basic Shapes".to_owned()), "{:?}", headings(&w));
    assert_eq!(rect_of(&w, "shapes.more"), more, "More Shapes stays");
    assert!(w.state().element("shapes.filter").is_some());
    // The results begin where the title list began: under More Shapes, with the gallery's own padding and no list between.
    let first = headings(&w).into_iter().next().expect("a heading");
    let top = rect_of(&w, &format!("shapes.group.{first}")).min.y;
    assert!(top - more.max.y < 40.0, "the first heading ({top}) stands under More Shapes ({}) with no list between", more.max.y);
}

/// Stop search brings the list back as it was: the same title rows in the same order, the same stencil on view, its tiles, and the box empty, at a wide window and a narrow one.
#[test]
fn stop_search_brings_back_the_same_title_rows_and_the_same_stencil() {
    for size in [[1280.0, 900.0], [640.0, 520.0]] {
        let mut w = edit_window(size);
        run_command(&mut w, "stencil.open", json!({"id": "plumbing"}));
        run_command(&mut w, "window.stencil", json!({"stencil": "flowchart"}));
        w.rest();
        let (rows, tiles, shown) = (title_rows(&w), every_tile_name(&w), state(&w)["stencil"].clone());
        assert!(rows.len() >= 3, "{size:?}: {rows:?}");
        assert_eq!(shown, "flowchart");
        search_for(&mut w, "arrow");
        assert!(title_rows(&w).is_empty(), "{size:?}: {:?}", title_rows(&w));
        hit(&mut w, "shapes.search.button");
        let s = state(&w);
        assert!(s["shapeSearch"].is_null(), "{size:?}: {s}");
        assert_eq!((s["stencil"].clone(), s["shapeFilter"].as_str()), (shown, Some("")), "{size:?}");
        assert_eq!(title_rows(&w), rows, "{size:?}: the same title rows in the same order");
        assert_eq!(every_tile_name(&w), tiles, "{size:?}: the same tiles");
        assert!(w.state().element("shapes.titles").is_some() && w.state().element("shapes.divider").is_some());
        assert!(has_button(&w, "Start search") && !has_button(&w, "Stop search"));
    }
}

/// Census: a shape dragged out of the results is one shape on the page, the results stay on view, and its stencil gains no title row, during the search or after Stop search.
#[test]
fn a_drop_from_the_results_keeps_them_on_view_and_adds_no_title_row() {
    let mut w = window();
    let before = title_rows(&w);
    search_for(&mut w, "arrow");
    drag_tile_to(&mut w, "Bent Arrow", 4.0, 4.0);
    let doc = w.state().session().document().unwrap();
    assert_eq!(doc.pages.get(0).unwrap().shapes.len(), 1, "one shape dropped");
    assert!(!state(&w)["shapeSearch"].is_null(), "the results stay on view");
    assert_eq!(state(&w)["stencil"], "search");
    assert!(title_rows(&w).is_empty(), "no title row appeared during the search: {:?}", title_rows(&w));
    assert!(w.state().element("shapes.tile.Bent Arrow").is_some(), "its tile is still in the results");
    hit(&mut w, "shapes.search.button");
    assert_eq!(title_rows(&w), before, "the stencil of the shape has no title row after Stop search either");
}

/// Pictures of the Shapes window before a search, while it is on and after Stop search, at a wide and a narrow window, written to the folder `SEARCHVIEW_SHOTS` names. Not a test of anything.
#[test]
#[ignore = "writes pictures of the Shapes window to SEARCHVIEW_SHOTS, for a person to look at"]
fn a_look_at_the_search_view() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("SEARCHVIEW_SHOTS").expect("SEARCHVIEW_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    for (tag, size) in [("wide", [1280.0_f32, 900.0]), ("narrow", [640.0, 520.0])] {
        let textures = Textures::default();
        let app = diacraft_ui_egui::DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None)
            .with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
        let mut w = crate::support::fast_window_with(app, size, textures.clone());
        w.rest();
        run_command(&mut w, "view.zoom", json!({"percent": 100}));
        run_command(&mut w, "stencil.open", json!({"id": "plumbing"}));
        run_command(&mut w, "window.stencil", json!({"stencil": "flowchart"}));
        w.rest();
        save_png(&dir.join(format!("{tag}-1-before.png")), paint(&w, &textures));
        search_for(&mut w, "arrow");
        w.rest();
        save_png(&dir.join(format!("{tag}-2-during.png")), paint(&w, &textures));
        hit(&mut w, "shapes.search.button");
        save_png(&dir.join(format!("{tag}-3-after.png")), paint(&w, &textures));
        assert_eq!(w.state().ui_panics(), 0);
    }
}

// ------------------------------------------------------------------------------------------------------------------------- Quick Shapes

/// A stencil's Quick Shapes stand first, above a thin divider, and the rest below it.
#[test]
fn a_stencil_shows_its_quick_shapes_above_a_divider() {
    let mut w = window();
    run_command(&mut w, "stencil.add_quick", json!({"stencil": "basic", "master": "hexagon", "at": 0}));
    let tiles = tile_names(&w);
    assert_eq!(&tiles[..9], quick_with(0, "Hexagon").as_slice(), "{tiles:?}");
    assert_eq!(tiles.len(), 58, "every master is there once");
    let divider = rect_of(&w, "shapes.quickDivider");
    assert!(rect_of(&w, "shapes.tile.Pentagon").max.y <= divider.min.y + 1.0, "the group is above the divider");
    assert!(divider.max.y <= rect_of(&w, "shapes.tile.Semi Circle").min.y + 1.0, "the rest is below it");
    // A stencil with none customised shows its eight above it by default.
    run_command(&mut w, "stencil.reset", json!({"stencil": "basic"}));
    let tiles = tile_names(&w);
    assert_eq!(&tiles[..8], BASIC_QUICK);
    assert!(w.state().element("shapes.quickDivider").is_some());
}

#[test]
fn the_right_click_menu_of_a_tile_adds_and_takes_away_a_quick_shape() {
    let mut w = window();
    // The first master below the divider, in view.
    let semi = rect_of(&w, "shapes.tile.Semi Circle").center();
    right_click(&mut w, semi);
    let add = rect_of(&w, "shapes.tileMenu.add");
    assert!(w.state().element("shapes.tileMenu.remove").is_none(), "a master below the divider is added, not removed");
    click(&mut w, add.center());
    w.rest();
    assert_eq!(quick_names(&mut w, "basic"), quick_with(8, "Semi Circle"));
    assert_eq!(tile_names(&w)[8], "Semi Circle", "the tile moved above the divider");
    // Now it is above it, and the menu takes it away.
    let semi = rect_of(&w, "shapes.tile.Semi Circle").center();
    right_click(&mut w, semi);
    assert!(w.state().element("shapes.tileMenu.add").is_none());
    let remove = rect_of(&w, "shapes.tileMenu.remove");
    click(&mut w, remove.center());
    w.rest();
    assert_eq!(quick_names(&mut w, "basic"), BASIC_QUICK);
    assert_eq!(tile_names(&w)[8], "Semi Circle");
    // The choice is the drawing's and no undo step.
    assert!(w.state().session().is_dirty());
    assert!(w.state().command_enabled("edit.undo").is_err(), "nothing to undo");
}

#[test]
fn dragging_a_tile_across_the_divider_changes_its_group() {
    let mut w = window();
    // Down onto the group: the tile becomes a Quick Shape, at the tile it was let go on.
    let from = rect_of(&w, "shapes.tile.Semi Circle").center();
    let onto = rect_of(&w, "shapes.tile.Square").center();
    drag(&mut w, from, onto - from);
    w.rest();
    assert_eq!(quick_names(&mut w, "basic"), quick_with(1, "Semi Circle"), "let go on the second tile, it takes its place");
    assert!(w.state().session().document().unwrap().pages.get(0).unwrap().shapes.is_empty(), "nothing was dropped on the page");
    // Out of the group, onto the part below the divider: one no more.
    let from = rect_of(&w, "shapes.tile.Semi Circle").center();
    let below = rect_of(&w, "shapes.tile.Semi Ellipse").center();
    drag(&mut w, from, below - from);
    w.rest();
    assert_eq!(quick_names(&mut w, "basic"), BASIC_QUICK);
    assert!(w.state().session().document().unwrap().pages.get(0).unwrap().shapes.is_empty());
}

#[test]
fn an_empty_group_shows_its_hint_and_reset_stencil_gives_the_stencil_its_own_back() {
    let mut w = window();
    for m in BASIC_QUICK {
        run_command(&mut w, "stencil.remove_quick", json!({"stencil": "basic", "master": m}));
    }
    assert!(w.state().element("shapes.quickHint").is_some(), "Drop Quick Shapes here");
    assert_eq!(tile_names(&w).len(), 58);
    // Reset Stencil, on the stencil title's menu.
    crate::stencil_files::title_menu(&mut w, "Basic Shapes", "reset");
    assert_eq!(quick_names(&mut w, "basic"), BASIC_QUICK);
    assert!(w.state().element("shapes.quickHint").is_none());
}

#[test]
fn the_quick_shapes_stencil_gathers_every_open_stencils_group_under_its_name() {
    let mut w = window();
    run_command(&mut w, "window.stencil", json!({"stencil": "quick"}));
    assert_eq!(state(&w)["stencil"], "quick");
    assert_eq!(
        headings(&w),
        [
            "Basic Shapes",
            "Basic Flowchart",
            "Decorative Shapes",
            "Arrow Shapes",
            "Gane-Sarson",
            "Cross-Functional Flowchart Shapes",
            "Outline - Organization Chart Shapes"
        ]
    );
    let tiles = tile_names(&w);
    // (Two masters are called Process, so their tiles are named by id.)
    let all = elements_named(&w, "shapes.tile.").len() + elements_named(&w, "shapes.tileId.").len();
    assert_eq!(
        all,
        8 + 6 + 2 + 2 + 3 + 4 + 6,
        "eight in Basic Shapes, six in Basic Flowchart and two in Arrow Shapes, two in Decorative Shapes, three in Gane-Sarson (its connector is not one), the four of the Cross-Functional Flowchart Shapes (a Swimlane and a Separator each way) and the six positions of the Outline - Organization Chart Shapes: {tiles:?}"
    );
    assert_eq!(&tiles[..8], BASIC_QUICK);
    // A template with fewer stencils gathers fewer, and then one group is not named.
    run_command(&mut w, "file.new", json!({"template": "basic_flowchart"}));
    run_command(&mut w, "window.stencil", json!({"stencil": "quick"}));
    assert_eq!(headings(&w), ["Basic Flowchart", "Cross-Functional Flowchart Shapes"]);
    // The menu of a master here takes it out of its stencil's group.
    let process = rect_of(&w, "shapes.tile.Process").center();
    right_click(&mut w, process);
    let remove = rect_of(&w, "shapes.tileMenu.remove");
    click(&mut w, remove.center());
    w.rest();
    assert_eq!(quick_names(&mut w, "flowchart"), ["Decision", "Subprocess", "Start/End", "Document", "Data"]);
    assert!(!tile_names(&w).contains(&"Process".to_owned()));
    // Its title row leads the stack.
    assert!(rect_of(&w, "shapes.stencil.Quick Shapes").min.y < rect_of(&w, "shapes.stencil.Basic Flowchart").min.y);
}

#[test]
fn the_filter_narrows_the_quick_shapes_stencil_by_name() {
    let mut w = window();
    run_command(&mut w, "window.stencil", json!({"stencil": "quick"}));
    run_command(&mut w, "window.shapeFilter", json!({"query": "circle"}));
    assert_eq!(tile_names(&w), ["Circle"]);
    assert_eq!(headings(&w), ["Basic Shapes"], "the groups that have a match, still named: there are several stencils");
}

// --------------------------------------------------------------------------------------------------------------------------- the flyout

fn shown_flyout(w: &Window) -> Vec<String> {
    let mut f: Vec<(String, Rect)> =
        w.state().elements().iter().filter(|e| e.name.starts_with("autoconnect.flyout.")).map(|e| (e.name.clone(), e.rect)).collect();
    f.sort_by(|a, b| a.0.cmp(&b.0));
    f.into_iter().map(|(n, _)| n).collect()
}

/// What the flyout offers, by master name.
fn offered(w: &Window) -> Vec<String> {
    w.state().autoconnect_flyout().map(|(_, names)| names).unwrap_or_default()
}

fn open_flyout(w: &mut Window) {
    run_command(w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 5.0, "y": 4.0}));
    w.rest();
    let shape = w.state().screen_point_at((5.0, 4.0)).unwrap();
    for _ in 0..3 {
        move_to(w, shape);
    }
    w.advance(ARROWS_DELAY);
    w.step();
    let arrow = w.state().element("autoconnect.arrow.right").expect("the arrows are drawn").rect.center();
    for _ in 0..3 {
        move_to(w, arrow);
    }
    w.advance(FLYOUT_DELAY);
    w.step();
    w.step();
}

#[test]
fn the_flyout_offers_the_first_four_quick_shapes_of_the_stencil_on_view() {
    let mut w = window();
    run_command(&mut w, "stencil.add_quick", json!({"stencil": "basic", "master": "hexagon", "at": 0}));
    run_command(&mut w, "stencil.remove_quick", json!({"stencil": "basic", "master": "square"}));
    open_flyout(&mut w);
    assert_eq!(shown_flyout(&w).len(), 4, "{:?}", shown_flyout(&w));
    assert_eq!(offered(&w), ["Hexagon", "Rectangle", "Circle", "Ellipse"], "the Quick Shapes, as set");
    // The strip follows the stencil on view: another stencil, and the Quick Shapes stencil.
    run_command(&mut w, "window.stencil", json!({"stencil": "flowchart"}));
    run_command(&mut w, "window.stencil", json!({"stencil": "basic"}));
    key(&mut w, Key::Escape, Modifiers::NONE);
}

/// The window's strip is what `stencil.quick` says it is: the same four, for the stencil on view, whatever has been set.
#[test]
fn the_flyout_agrees_with_what_the_engine_offers() {
    let mut w = window();
    let sets: Vec<Vec<Value>> = vec![
        vec![],
        vec![json!({"c": "add", "stencil": "basic", "master": "hexagon", "at": 0})],
        vec![
            json!({"c": "remove", "stencil": "basic", "master": "rectangle"}),
            json!({"c": "remove", "stencil": "basic", "master": "square"}),
            json!({"c": "remove", "stencil": "basic", "master": "ellipse"}),
            json!({"c": "remove", "stencil": "basic", "master": "circle"}),
        ],
        vec![
            json!({"c": "add", "stencil": "basic", "master": "triangle", "at": 1}),
            json!({"c": "add", "stencil": "gane-sarson", "master": "data-flow", "at": 0}),
        ],
    ];
    for set in sets {
        for step in set {
            let command = if step["c"] == "add" { "stencil.add_quick" } else { "stencil.remove_quick" };
            let mut params = step.clone();
            params.as_object_mut().unwrap().remove("c");
            run_command(&mut w, command, params);
        }
        for stencil in ["basic", "gane-sarson", "flowchart"] {
            run_command(&mut w, "window.stencil", json!({ "stencil": stencil }));
            let engine = w.state_mut().execute("stencil.quick", &json!({ "stencil": stencil })).unwrap();
            let names: Vec<String> = engine["offer"]["masters"].as_array().unwrap().iter().map(|m| m["name"].as_str().unwrap().to_owned()).collect();
            let list = w.state_mut().stencil_list();
            let window_offer: Vec<String> = list.iter().find(|s| s.id == stencil).unwrap().offer().into_iter().map(|m| m.name.clone()).collect();
            assert_eq!(window_offer, names, "{stencil}");
        }
    }
}

/// A Swimlane and a Separator are put in a list when dropped and are no shape to join, and Arrow Shapes does not feed the strip
/// With either stencil on view the flyout offers what the first open stencil that feeds it offers, as the engine says.
#[test]
fn the_flyout_offers_no_swimlane_or_separator_and_nothing_of_arrow_shapes_and_agrees_with_the_engine() {
    for stencil in ["cross-functional", "arrows"] {
        let mut w = window();
        run_command(&mut w, "window.stencil", json!({ "stencil": stencil }));
        open_flyout(&mut w);
        let got = offered(&w);
        let engine = w.state_mut().execute("stencil.quick", &json!({ "stencil": stencil })).unwrap();
        let want: Vec<String> = engine["offer"]["masters"].as_array().unwrap().iter().map(|m| m["name"].as_str().unwrap().to_owned()).collect();
        assert_eq!(got, want, "{stencil}: {engine}");
        assert_eq!(got.len(), 4, "{stencil}: the next stencil's four");
        assert!(got.iter().all(|n| n != "Swimlane" && n != "Separator" && !n.contains("Arrow")), "{stencil}: {got:?}");
        assert_eq!(w.state_mut().autoconnect_offer().into_iter().map(|m| m.name).collect::<Vec<_>>(), want, "{stencil}: the window's own reading");
        key(&mut w, Key::Escape, Modifiers::NONE);
    }
}

// ----------------------------------------------------------------------------------------------------------------------- the box's own look

/// What the window's last frame drew at `pos`, in software: the flat-coloured triangles of the frame, in the order they were painted, each only inside its own clip rectangle (text and
/// pictures take their colours from a texture, and are left out). Colours are premultiplied, as the frame's are.
fn colour_at(w: &Window, pos: Pos2) -> [f32; 4] {
    let output = w.output();
    let mut seen = [0.0_f32; 4];
    for ClippedPrimitive { clip_rect, primitive } in w.ctx.tessellate(output.shapes.clone(), output.pixels_per_point) {
        let Primitive::Mesh(mesh) = primitive else { continue };
        if !clip_rect.contains(pos) {
            continue;
        }
        for corners in mesh.indices.as_chunks::<3>().0 {
            let v: Vec<Vertex> = corners.iter().filter_map(|i| mesh.vertices.get(*i as usize).copied()).collect();
            if v.len() != 3 || v[0].uv != v[1].uv || v[1].uv != v[2].uv {
                continue;
            }
            let (a, b, c) = (v[0].pos, v[1].pos, v[2].pos);
            let det = (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
            if det.abs() < 1.0e-9 {
                continue;
            }
            let wa = ((b.x - pos.x) * (c.y - pos.y) - (b.y - pos.y) * (c.x - pos.x)) / det;
            let wb = ((c.x - pos.x) * (a.y - pos.y) - (c.y - pos.y) * (a.x - pos.x)) / det;
            let wc = 1.0 - wa - wb;
            if wa < -1.0e-4 || wb < -1.0e-4 || wc < -1.0e-4 {
                continue;
            }
            let colour = |k: usize| v[k].color.to_array().map(|n| f32::from(n) / 255.0);
            let (ca, cb, cc) = (colour(0), colour(1), colour(2));
            let src: Vec<f32> = (0..4).map(|k| wa * ca[k] + wb * cb[k] + wc * cc[k]).collect();
            for k in 0..4 {
                seen[k] = src[k] + seen[k] * (1.0 - src[3]);
            }
        }
    }
    seen
}

/// The lines of text the last frame laid out: the words, and the rectangle of the line.
fn texts(w: &Window) -> Vec<(String, Rect)> {
    fn walk(shape: &Shape, out: &mut Vec<(String, Rect)>) {
        match shape {
            Shape::Text(t) => out.push((t.galley.job.text.clone(), t.galley.rect.translate(t.pos.to_vec2()))),
            Shape::Vec(inner) => inner.iter().for_each(|s| walk(s, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in &w.output().shapes {
        walk(&clipped.shape, &mut out);
    }
    out
}

/// The wheel turned over `at`, down the tiles by `by` points (up, for a number below 0).
fn wheel(w: &mut Window, at: Pos2, by: f32) {
    move_to(w, at);
    w.input_mut().events.push(Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta: vec2(0.0, -by),
        phase: TouchPhase::Move,
        modifiers: Modifiers::NONE,
        source: MouseWheelSource::Unknown,
    });
    // The wheel is smoothed over a few frames.
    for _ in 0..30 {
        w.step();
    }
    w.rest();
}

/// A window of `size` points at `ppp` pixels to the point, in the `theme` (`light` or `dark`), on a stencil that has more tiles than the window can show at once.
fn crowded_window(size: [f32; 2], ppp: f32, theme: &str) -> Window {
    // The harness's size is in the points of the screen before the scale: the window is that much smaller in its own points at a larger scale.
    let mut w = edit_window([size[0] * ppp, size[1] * ppp]);
    w.set_pixels_per_point(ppp);
    run_command(&mut w, "window.theme", json!({ "theme": theme }));
    let list = w.state_mut().stencil_list();
    let most = list.iter().filter(|s| !s.is_gathered()).max_by_key(|s| s.masters.len()).expect("a stencil is open").id.clone();
    run_command(&mut w, "window.stencil", json!({ "stencil": most }));
    w
}

/// Scrolls the tiles so that the first of them stands across the line of the divider above the gallery, and returns where to look: a point of the line,
/// inside a tile that stands across it. The tile is under the line, so whatever of it is painted at that point shows in the frame.
fn scroll_a_tile_under_the_divider(w: &mut Window) -> Pos2 {
    let (divider, gallery) = (rect_of(w, "shapes.divider"), rect_of(w, "shapes.gallery"));
    let tiles = elements_named(w, "shapes.tile");
    let first =
        tiles.iter().map(|t| t.1).min_by(|a, b| a.min.y.total_cmp(&b.min.y).then(a.min.x.total_cmp(&b.min.x))).expect("the stencil has tiles");
    let edge = divider.center().y;
    wheel(w, gallery.center(), first.min.y - (edge - 20.0));
    let under = elements_named(w, "shapes.tile").into_iter().map(|t| t.1).find(|t| t.min.y < edge && t.max.y > edge);
    let under =
        under.unwrap_or_else(|| panic!("no tile stands across the divider ({edge}) after the scroll: {:?}", elements_named(w, "shapes.tile")));
    Pos2::new(under.center().x, edge)
}

/// A narrow window and a wide one, at each scale, in each theme.
const LOOKS: [([f32; 2], f32, &str); 5] = [
    ([800.0, 520.0], 1.0, "light"),
    ([800.0, 520.0], 1.5, "dark"),
    ([1600.0, 640.0], 2.0, "light"),
    ([1280.0, 560.0], 1.0, "dark"),
    ([1600.0, 900.0], 1.5, "light"),
];

/// The area the tiles are drawn and clipped in begins where the box ends: nothing of a tile can reach the box's edge.
#[test]
fn the_tiles_area_begins_where_the_search_box_ends() {
    for (size, ppp, theme) in LOOKS {
        let w = crowded_window(size, ppp, theme);
        let (search, gallery) = (rect_of(&w, "shapes.search"), rect_of(&w, "shapes.gallery"));
        assert!(
            gallery.min.y >= search.max.y - 0.01,
            "{size:?} {ppp} {theme}: the tiles' area ({gallery:?}) begins above the box's bottom edge ({search:?})"
        );
    }
}

/// The tiles scroll under the divider, and what is above the gallery is not theirs to paint: the divider's line is as it was before the scroll, in each
/// theme, at each scale, in a narrow window and in a wide one, and nothing above the gallery moves.
#[test]
fn scrolled_tiles_do_not_paint_over_what_is_above_them() {
    for (size, ppp, theme) in LOOKS {
        let mut w = crowded_window(size, ppp, theme);
        let t = Tokens::get(&w.ctx);
        let (search, divider, gallery) = (rect_of(&w, "shapes.search"), rect_of(&w, "shapes.divider"), rect_of(&w, "shapes.gallery"));
        let first_before = elements_named(&w, "shapes.tile").into_iter().map(|t| t.1.min.y).fold(f32::MAX, f32::min);
        // The divider's line, over the tile that will come to stand across it.
        let probe_x = elements_named(&w, "shapes.tile").into_iter().map(|t| t.1.center().x).fold(f32::MAX, f32::min);
        let before = colour_at(&w, Pos2::new(probe_x, divider.center().y));
        let fill = t.panel_fill.to_array().map(|n| f32::from(n) / 255.0);
        assert!((0..3).any(|k| (before[k] - fill[k]).abs() > 0.02), "{size:?} {ppp} {theme}: the probe sees no line: {before:?}");
        let at = scroll_a_tile_under_the_divider(&mut w);
        let first_after = elements_named(&w, "shapes.tile").into_iter().map(|t| t.1.min.y).fold(f32::MAX, f32::min);
        assert!(first_after < first_before - 1.0, "{size:?} {ppp} {theme}: the tiles did not scroll ({first_before} to {first_after})");
        assert!(first_after < divider.center().y, "{size:?} {ppp} {theme}: the tiles are not under the divider");
        let after = colour_at(&w, Pos2::new(probe_x, at.y));
        for k in 0..4 {
            assert!(
                (after[k] - before[k]).abs() < 0.02,
                "{size:?} {ppp} {theme}: a tile painted over the divider: {before:?} became {after:?} at {at:?}"
            );
        }
        let (search_after, gallery_after) = (rect_of(&w, "shapes.search"), rect_of(&w, "shapes.gallery"));
        assert_eq!(search_after, search, "scrolling the tiles moves nothing above them");
        assert_eq!(rect_of(&w, "shapes.divider"), divider);
        assert_eq!(gallery_after, gallery, "the tiles' area stays where it was");
    }
}

/// The words in the box, the prompt and the words typed, stand in the middle of the box from top to bottom, as the text of any field does.
#[test]
fn the_words_in_the_search_box_are_centred_in_it_from_top_to_bottom() {
    for (ppp, theme) in [(1.0, "light"), (1.5, "dark"), (2.0, "light")] {
        let mut w = crowded_window([1280.0, 700.0], ppp, theme);
        let search = rect_of(&w, "shapes.search");
        let line = |w: &Window, words: &str| {
            texts(w).into_iter().find(|(text, _)| text == words).map(|(_, r)| r).unwrap_or_else(|| panic!("{words:?} is not drawn: {:?}", texts(w)))
        };
        let prompt = line(&w, "Search shapes");
        assert!(
            (prompt.center().y - search.center().y).abs() <= 1.0,
            "{ppp} {theme}: the prompt ({prompt:?}) is not in the middle of the box ({search:?})"
        );
        let at = rect_of(&w, "shapes.filter").center();
        click(&mut w, at);
        w.rest();
        type_text(&mut w, "Ag");
        let typed = line(&w, "Ag");
        assert!(
            (typed.center().y - search.center().y).abs() <= 1.0,
            "{ppp} {theme}: the words typed ({typed:?}) are not in the middle of the box ({search:?})"
        );
        // The words and the prompt stand at the same height.
        assert!((typed.center().y - prompt.center().y).abs() <= 1.0, "{ppp} {theme}: {typed:?} and {prompt:?} differ in height");
    }
}
