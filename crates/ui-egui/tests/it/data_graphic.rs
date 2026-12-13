//! Data > Data Graphics, the gallery, in the window. The pointer and the keyboard
//! are given to egui as a person's would be; what is checked is the drawing the commands changed and what the window drew.

use std::collections::BTreeSet;

use diacraft_engine::draw::data_graphic::definition::ItemType;
use egui::{Event, Key, Modifiers, PointerButton, Rect, Shape as Painted};
use serde_json::{Value as Json, json};

use crate::editing::{edit_window, key, type_text};
use crate::stencils::{Textures, paint, save_png};
use crate::support::{Rest, Window, click, elements_named, fast_window_with, press, run_command};

/// The eleven decorative designs, in the order the menu holds them.
const SAMPLES: [&str; 11] = [
    "reef-beads",
    "lantern-states",
    "salt-horizon",
    "shingle-stack",
    "quill-tally",
    "sedge-flags",
    "pearl-steps",
    "kelp-spark",
    "cove-signal",
    "mica-meter",
    "current-split",
];

/// The icon sets the engine draws since the first wave: the other four wait for the second.
const FIRST_ICON_SETS: [&str; 14] = [
    "boxes",
    "colored-shapes",
    "directions",
    "faces",
    "filled-circles",
    "flags",
    "lights",
    "ratings",
    "status-icons",
    "traffic-signal-1",
    "traffic-signal-2",
    "traffic-signal-3",
    "trend-arrows-1",
    "trend-arrows-2",
];

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

fn click_on(w: &mut Window, name: &str) {
    let pos = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, pos);
    w.rest();
}

fn right_click_on(w: &mut Window, name: &str) {
    let pos = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    for _ in 0..3 {
        crate::support::move_to(w, pos);
    }
    for pressed in [true, false] {
        w.input_mut().events.push(Event::PointerButton { pos, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        w.step();
    }
    w.rest();
}

fn run(w: &mut Window, id: &str, params: Json) -> Json {
    let answer = w.state_mut().execute(id, &params).unwrap_or_else(|e| panic!("{id}: {e}"));
    w.rest();
    answer
}

/// What each shape of page 1 has: `(shape, definition, "type:field:style" of each item)`.
fn hosts(w: &mut Window) -> Vec<(u32, String, Vec<String>)> {
    let listed = run(w, "data_graphic.list", json!({"page": 1}));
    let definitions = listed["definitions"].as_array().unwrap().clone();
    listed["shapes"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|h| h["definition"].is_string())
        .map(|h| {
            let name = h["definition"].as_str().unwrap();
            let items = definitions.iter().find(|d| d["name"] == name).map_or_else(Vec::new, |d| d["items"].as_array().unwrap().clone());
            let items = items
                .iter()
                .map(|i| format!("{}:{}:{}", i["type"].as_str().unwrap(), i["field"].as_str().unwrap(), i["style"].as_str().unwrap_or("")))
                .collect();
            (h["shape"].as_u64().unwrap() as u32, name.to_owned(), items)
        })
        .collect()
}

fn names(w: &mut Window) -> Vec<String> {
    run(w, "data_graphic.list", json!({"page": 1}))["definitions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["name"].as_str().unwrap().to_owned())
        .collect()
}

/// A window on the Data tab with a rectangle that has a text, a number and a second number, and another with a text only. Nothing is selected, and no field is highlighted.
fn window_with_data(size: [f32; 2]) -> (Window, u32, u32) {
    let mut w = edit_window(size);
    let (a, b) = fill_data(&mut w);
    (w, a, b)
}

/// The two rectangles of [`window_with_data`], in a window on any drawing.
fn fill_data(w: &mut Window) -> (u32, u32) {
    let drop =
        |w: &mut Window, x: f64| run(w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": 6.0}))["id"].as_u64().unwrap() as u32;
    let (a, b) = (drop(w, 2.5), drop(w, 6.0));
    run(
        w,
        "shapedata.define",
        json!({"id": a, "fields": [
            {"label": "Owner", "name": "Owner", "type": "string", "value": "Ann", "sort_key": "1"},
            {"label": "Progress", "name": "Progress", "type": "number", "value": "40", "sort_key": "2"},
            {"label": "Load", "name": "Load", "type": "number", "value": "90", "sort_key": "3"}
        ]}),
    );
    run(w, "shapedata.define", json!({"id": b, "fields": [{"label": "Owner", "name": "Owner", "type": "string", "value": "Bo"}]}));
    run_command(w, "window.tab", json!({"tab": "Data"}));
    (a, b)
}

fn select(w: &mut Window, ids: &[u32]) {
    w.state_mut().select(ids);
    w.rest();
}

fn highlight(w: &mut Window, field: &str) {
    run(w, "window.dataField", json!({"field": field}));
}

fn open_gallery(w: &mut Window) {
    if w.state().element("ribbon.Data.DataGraphicCalloutsGallery").is_none() {
        click_on(w, "ribbon.Data.fold.GroupDataGraphics");
    }
    press(w, "ribbon.Data.DataGraphicCalloutsGallery");
    w.rest();
}

fn menu(w: &Window) -> Vec<(String, Rect, bool)> {
    elements_named(w, "menu.datagraphic.")
}

/// The headings of the menu's groups, top to bottom, with where each is: its words with the count in brackets.
fn headings(w: &Window) -> Vec<(String, Rect)> {
    let mut found: Vec<(String, Rect)> = elements_named(w, "menu.datagraphic.heading.")
        .into_iter()
        .map(|(name, rect, _)| (name["menu.datagraphic.heading.".len()..].to_owned(), rect))
        .collect();
    found.sort_by(|a, b| a.1.top().total_cmp(&b.1.top()));
    found
}

/// How many tiles stand under each heading, by the heading's name without its count.
fn tiles_under_headings(w: &Window) -> Vec<(String, usize, usize)> {
    let heads = headings(w);
    let tiles: Vec<Rect> = menu(w)
        .into_iter()
        .filter(|(name, ..)| {
            !name.starts_with("menu.datagraphic.heading.") && !name.starts_with("menu.datagraphic.action.") && name != "menu.datagraphic.new"
        })
        .map(|t| t.1)
        .collect();
    heads
        .iter()
        .enumerate()
        .map(|(n, (text, rect))| {
            let end = heads.get(n + 1).map_or(f32::MAX, |next| next.1.top());
            let held = tiles.iter().filter(|t| t.top() >= rect.bottom() - 1.0 && t.top() < end).count();
            let (title, count) = text.rsplit_once(" (").map_or((text.as_str(), ""), |(t, c)| (t, c.trim_end_matches(')')));
            (title.to_owned(), count.parse().unwrap_or(usize::MAX), held)
        })
        .collect()
}

/// The tiles of the menu that give a style to the highlighted field.
fn style_tiles(w: &Window) -> Vec<(String, Rect, bool)> {
    elements_named(w, "menu.datagraphic.style.")
}

fn used_tiles(w: &Window) -> Vec<String> {
    elements_named(w, "menu.datagraphic.used.").into_iter().map(|t| t.0).collect()
}

/// The tile of the style `style` of `kind` (`kind` as the commands say it).
fn style_tile(kind: &str, style: &str) -> String {
    format!("menu.datagraphic.style.{kind}.{style}")
}

/// A window with three squares that hold a number field Progress, Progress highlighted in Data Graphic Fields and nothing selected: b-data start.
fn three_squares() -> (Window, [u32; 3]) {
    let mut w = edit_window([1400.0, 900.0]);
    let ids = [2.0, 4.5, 7.0].map(|x| {
        let id = run(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": 6.0}))["id"].as_u64().unwrap() as u32;
        run(
            &mut w,
            "shapedata.define",
            json!({"id": id, "fields": [{"label": "Progress", "name": "Progress", "type": "number", "value": "40", "sort_key": "1"}]}),
        );
        id
    });
    run_command(&mut w, "window.tab", json!({"tab": "Data"}));
    highlight(&mut w, "Progress");
    (w, ids)
}

/// The seed's red test: with Progress highlighted and nothing selected, the Progress bar tile gives each of three shapes one item, in one undo step (b-data V9).
#[test]
fn with_progress_highlighted_and_nothing_selected_the_progress_bar_tile_gives_each_of_three_shapes_one_item_in_one_undo_step() {
    let (mut w, ids) = three_squares();
    open_gallery(&mut w);
    assert!(enabled(&w, &style_tile("data_bar", "progress-bar")), "the tile is live");
    let steps = undo_steps(&w);
    click_on(&mut w, &style_tile("data_bar", "progress-bar"));
    assert!(menu(&w).is_empty(), "the menu closes");
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");
    let held = hosts(&mut w);
    assert_eq!(held.iter().map(|h| h.0).collect::<Vec<_>>(), ids, "each of the three");
    assert!(held.iter().all(|h| h.2 == ["data_bar:{Progress}:Progress bar"]), "one item each: {held:?}");
    assert_eq!(w.state().ui_panics(), 0);
    run(&mut w, "edit.undo", json!({}));
    assert!(hosts(&mut w).is_empty(), "one undo takes all three back");
}

/// With no field highlighted, the gallery has only Available Data Graphics, DiaCraft designs and No Data Graphic.
#[test]
fn with_no_field_highlighted_only_available_data_graphics_designs_and_no_data_graphic_are_live() {
    let (mut w, a, _) = window_with_data([1400.0, 900.0]);
    run(&mut w, "data_graphic.define", json!({"name": "Plan", "items": [{"type": "data_bar", "field": "{Progress}"}]}));
    select(&mut w, &[a]);
    run(&mut w, "data_graphic.apply", json!({"design": "reef-beads", "ids": [a]}));
    open_gallery(&mut w);
    assert!(style_tiles(&w).is_empty(), "no type heading and no style tile without a field: {:?}", style_tiles(&w));
    let all = menu(&w);
    let live: BTreeSet<&str> = all.iter().filter(|e| e.2).map(|e| e.0.as_str()).collect();
    let mut want: BTreeSet<String> = SAMPLES.iter().map(|d| format!("menu.datagraphic.{d}")).collect();
    want.insert("menu.datagraphic.graphic.Plan".to_owned());
    want.insert("menu.datagraphic.none".to_owned());
    // Create New Data Graphic opens the dialog, which needs no field.
    want.insert("menu.datagraphic.new".to_owned());
    assert_eq!(live, want.iter().map(String::as_str).collect::<BTreeSet<_>>(), "the live controls");
    let headings: Vec<String> = headings(&w).into_iter().map(|h| h.0).collect();
    assert_eq!(headings, ["This Document (1)", "Available Data Graphics (1)", "DiaCraft designs (11)"], "no heading of a type without a field");
    assert_eq!(w.state().data_graphic_styles_tried(), 0, "no style is tried while no field is highlighted");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The styles are the engine's table's: a tile for each style that draws, and the first wave's are there ((a) and -4 (a)).
#[test]
fn a_highlighted_field_has_a_heading_for_each_type_and_a_tile_for_each_style_the_engine_draws() {
    let (mut w, ..) = window_with_data([1400.0, 900.0]);
    highlight(&mut w, "Progress");
    open_gallery(&mut w);
    let tiles: BTreeSet<String> = style_tiles(&w).into_iter().map(|t| t.0).collect();
    let mut want: BTreeSet<String> = BTreeSet::new();
    want.extend(
        ["text.text-callout", "text.sail-tag", "color_by_value.unique", "color_by_value.range"].map(|n| format!("menu.datagraphic.style.{n}")),
    );
    want.extend(
        ["progress-bar", "estuary-gauge", "ink-reservoir", "tidal-orbit", "harbor-dial"].map(|n| format!("menu.datagraphic.style.data_bar.{n}")),
    );
    want.extend(FIRST_ICON_SETS.map(|n| format!("menu.datagraphic.style.icon_set.{n}")));
    assert!(want.is_subset(&tiles), "missing: {:?}", want.difference(&tiles).collect::<Vec<_>>());
    // Every tile is a style of the engine's table, so that a style built later is offered by the same code.
    for tile in &tiles {
        let rest = tile.strip_prefix("menu.datagraphic.style.").unwrap();
        let (kind, style) = rest.split_once('.').unwrap_or((rest, ""));
        let kind = ItemType::parse(kind).unwrap_or_else(|| panic!("{tile}: the type"));
        let known = kind.styles().iter().any(|s| s.to_lowercase().replace(' ', "-") == style)
            || (kind == ItemType::ColorByValue && matches!(style, "unique" | "range"));
        assert!(known, "{tile} is in the style table");
    }
    // The three cases of the person who asked: a text callout, a traffic light and a check and cross set.
    for case in [
        "menu.datagraphic.style.text.text-callout",
        "menu.datagraphic.style.icon_set.traffic-signal-1",
        "menu.datagraphic.style.icon_set.status-icons",
    ] {
        assert!(enabled(&w, case), "{case}");
    }
    assert!(w.state().data_graphic_pictures_kept() >= 8, "a picture for the tiles of the first types");
    // The census's headings, in its order, each with the number of tiles under it in brackets.
    let under = tiles_under_headings(&w);
    let titles: Vec<&str> = under.iter().map(|h| h.0.as_str()).collect();
    assert_eq!(titles, ["This Document", "Callout", "Icon Set", "Data Bar", "Color by Value", "More styles", "DiaCraft designs"]);
    for (title, said, held) in &under {
        assert_eq!(said, held, "{title}: the heading counts its tiles");
    }
    assert_eq!(under.iter().find(|h| h.0 == "Color by Value").map(|h| h.1), Some(2));
    assert_eq!(under.iter().find(|h| h.0 == "This Document").map(|h| h.1), Some(1), "No Data Graphic alone: no style is in use");
    assert!(w.state().element("menu.datagraphic.none").is_some_and(|e| !e.enabled), "no shape has a data graphic yet");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_two_color_by_value_tiles_pick_the_colours_by_value_or_by_range_and_the_other_tile_starts_again() {
    let (mut w, ids) = three_squares();
    open_gallery(&mut w);
    click_on(&mut w, "menu.datagraphic.style.color_by_value.range");
    let held = hosts(&mut w);
    let item = |w: &mut Window| -> Json {
        let name = hosts(w)[0].1.clone();
        run(w, "data_graphic.list", json!({"page": 1}))["definitions"].as_array().unwrap().iter().find(|d| d["name"] == name.as_str()).unwrap()
            ["items"][0]
            .clone()
    };
    let method = |w: &mut Window| {
        let item = item(w);
        (item["coloring_method"].as_str().unwrap().to_owned(), item["assignments"].as_array().unwrap().len())
    };
    assert_eq!((held.iter().map(|h| h.0).collect::<Vec<_>>(), method(&mut w)), (ids.to_vec(), ("range".to_owned(), 4)));
    assert!(item(&mut w)["assignments"].as_array().unwrap().iter().all(|r| r["fill"].is_null()), "a range row has no fill");
    let steps = undo_steps(&w);
    open_gallery(&mut w);
    click_on(&mut w, "menu.datagraphic.style.color_by_value.range");
    assert_eq!(undo_steps(&w), steps, "the method the item has is no step");
    open_gallery(&mut w);
    click_on(&mut w, "menu.datagraphic.style.color_by_value.unique");
    assert_eq!((undo_steps(&w), method(&mut w)), (steps + 1, ("unique".to_owned(), 1)), "one value: the three shapes hold 40");
    assert_eq!(item(&mut w)["assignments"][0]["fill"], json!("Theme(RGB(191, 64, 64))"), "the tile's first colour is the generator's first");
}

#[test]
fn this_document_holds_no_data_graphic_first_and_then_the_styles_the_drawings_data_graphics_use() {
    let (mut w, ids) = three_squares();
    open_gallery(&mut w);
    click_on(&mut w, &style_tile("data_bar", "progress-bar"));
    run(&mut w, "data_graphic.field", json!({"field": "Progress", "on": true, "ids": [ids[0]], "type": "icon_set", "style": "Flags"}));
    open_gallery(&mut w);
    let under = tiles_under_headings(&w);
    assert_eq!(under[0], ("This Document".to_owned(), 3, 3), "No Data Graphic, Progress bar and Flags: {under:?}");
    assert_eq!(used_tiles(&w), ["menu.datagraphic.used.data_bar.progress-bar", "menu.datagraphic.used.icon_set.flags"]);
    // A style in use is a tile like the others: it gives the field the style.
    key(&mut w, Key::Escape, Modifiers::NONE);
    select(&mut w, &[ids[1]]);
    run(&mut w, "data_graphic.field", json!({"field": "Progress", "on": true, "ids": [ids[1]], "style": "Estuary Gauge"}));
    open_gallery(&mut w);
    click_on(&mut w, "menu.datagraphic.used.icon_set.flags");
    assert!(hosts(&mut w).iter().any(|h| h.0 == ids[1] && h.2.contains(&"icon_set:{Progress}:Flags".to_owned())));
    // No Data Graphic takes the graphic off the shape selected.
    open_gallery(&mut w);
    assert!(enabled(&w, "menu.datagraphic.none"));
    click_on(&mut w, "menu.datagraphic.none");
    assert!(hosts(&mut w).iter().all(|h| h.0 != ids[1]), "the shape has none now");
}

#[test]
fn a_data_bar_tile_waits_for_a_number_field_and_the_other_types_take_any_field() {
    let (mut w, ..) = window_with_data([1400.0, 900.0]);
    highlight(&mut w, "Owner");
    open_gallery(&mut w);
    assert!(!enabled(&w, &style_tile("data_bar", "progress-bar")), "a data bar wants a number");
    assert!(enabled(&w, &style_tile("text", "text-callout")));
    assert!(enabled(&w, &style_tile("icon_set", "boxes")));
    assert!(enabled(&w, "menu.datagraphic.style.color_by_value.unique"));
    assert!(enabled(&w, "menu.datagraphic.style.color_by_value.range"));
}

#[test]
fn a_tile_on_a_selected_shape_gives_only_that_shape_the_style_and_a_second_tile_takes_its_place() {
    let (mut w, a, b) = window_with_data([1400.0, 900.0]);
    // Both shapes hold Owner, a text; only the selected one is given an item.
    highlight(&mut w, "Owner");
    select(&mut w, &[a]);
    open_gallery(&mut w);
    click_on(&mut w, &style_tile("text", "text-callout"));
    assert_eq!(
        hosts(&mut w).iter().map(|h| (h.0, h.2.clone())).collect::<Vec<_>>(),
        [(a, vec!["text:{Owner}:Text callout".to_owned()])],
        "{b} has none"
    );
    // Text callout 3 is another Text style: it takes the place of the callout on the field, and the shape keeps one item.
    open_gallery(&mut w);
    let steps = undo_steps(&w);
    click_on(&mut w, &style_tile("text", "text-callout-3"));
    assert_eq!(hosts(&mut w)[0].2, ["text:{Owner}:Text callout 3"]);
    assert_eq!(undo_steps(&w), steps + 1);
    // The tile of the style it has is not given again: no step.
    open_gallery(&mut w);
    click_on(&mut w, &style_tile("text", "text-callout-3"));
    assert_eq!(undo_steps(&w), steps + 1, "the style it has is no step");
    assert_eq!(w.state().selection(), [a], "the shape stays selected");
}

#[test]
fn a_tile_of_the_drawings_data_graphics_applies_it_and_with_nothing_selected_reaches_the_shapes_that_hold_its_fields() {
    let (mut w, a, b) = window_with_data([1400.0, 900.0]);
    run(&mut w, "data_graphic.define", json!({"name": "Plan", "items": [{"type": "data_bar", "field": "{Progress}"}]}));
    run(&mut w, "data_graphic.define", json!({"name": "Hidden one", "hidden": true, "items": []}));
    open_gallery(&mut w);
    assert!(w.state().element("menu.datagraphic.graphic.Hidden one").is_none(), "a hidden data graphic is not in the gallery");
    let steps = undo_steps(&w);
    click_on(&mut w, "menu.datagraphic.graphic.Plan");
    assert_eq!(undo_steps(&w), steps + 1);
    assert_eq!(hosts(&mut w).iter().map(|h| (h.0, h.1.as_str())).collect::<Vec<_>>(), [(a, "Plan")], "{b} holds no Progress");
    // With a shape selected the tile applies to it alone, and marks the data graphic the shape has.
    select(&mut w, &[b]);
    run(&mut w, "shapedata.define", json!({"id": b, "fields": [{"label": "Progress", "type": "number", "value": "5"}]}));
    open_gallery(&mut w);
    click_on(&mut w, "menu.datagraphic.graphic.Plan");
    assert_eq!(hosts(&mut w).iter().map(|h| h.0).collect::<Vec<_>>(), [a, b]);
}

#[test]
fn the_tile_menu_of_a_data_graphic_edits_renames_duplicates_deletes_and_selects() {
    use egui_kittest::kittest::Queryable;
    let (mut w, a, _) = window_with_data([1400.0, 900.0]);
    run(&mut w, "data_graphic.define", json!({"name": "Plan", "items": [{"type": "data_bar", "field": "{Progress}"}]}));
    run(&mut w, "data_graphic.apply", json!({"graphic": "Plan", "ids": [a]}));
    select(&mut w, &[]);
    open_gallery(&mut w);
    assert!(w.state().element("menu.datagraphic.action.rename").is_none(), "the menu opens on a right click");
    right_click_on(&mut w, "menu.datagraphic.graphic.Plan");
    let rows: Vec<String> = elements_named(&w, "menu.datagraphic.action.").into_iter().map(|e| e.0).collect();
    assert_eq!(
        rows,
        ["edit", "rename", "duplicate", "delete", "select"].map(|r| format!("menu.datagraphic.action.{r}")),
        "the census's entries, in its order"
    );
    for live in ["edit", "rename", "duplicate", "delete", "select"] {
        assert!(enabled(&w, &format!("menu.datagraphic.action.{live}")), "{live}");
    }
    assert!(
        w.state().element("menu.datagraphic.action.quick_access").is_none(),
        "there is no Add Gallery to Quick Access Toolbar: the toolbar takes none"
    );

    // Select Shapes that use this Graphic.
    click_on(&mut w, "menu.datagraphic.action.select");
    assert_eq!(w.state().selection(), [a]);

    // Duplicate: one undo step, a copy with no shape.
    open_gallery(&mut w);
    right_click_on(&mut w, "menu.datagraphic.graphic.Plan");
    let steps = undo_steps(&w);
    click_on(&mut w, "menu.datagraphic.action.duplicate");
    let all = names(&mut w);
    assert_eq!((all.len(), undo_steps(&w)), (2, steps + 1));
    let copy = all[1].clone();
    assert!(copy.starts_with("Plan.") && copy["Plan.".len()..].bytes().all(|b| b.is_ascii_digit()), "the copy is `<name>.<n>`: {copy}");

    // Rename opens the Rename Data Graphic dialog: the box holds the name, selected; OK renames in one step.
    open_gallery(&mut w);
    right_click_on(&mut w, &format!("menu.datagraphic.graphic.{copy}"));
    click_on(&mut w, "menu.datagraphic.action.rename");
    assert!(menu(&w).is_empty(), "the menu closes behind the dialog");
    assert!(w.state().element("dgrename.name").is_some() && w.state().element("dgrename.ok").is_some(), "the dialog is up");
    assert!(w.state().element("dgrename.cancel").is_some(), "with Cancel");
    assert!(w.query_by_label_contains("Rename Data Graphic").is_some(), "titled Rename Data Graphic");
    assert!(w.state().is_modal_open(), "it is modal");
    let steps = undo_steps(&w);
    type_text(&mut w, "Roadmap");
    assert_eq!((names(&mut w), undo_steps(&w)), (all.clone(), steps), "nothing is renamed before OK");
    click_on(&mut w, "dgrename.ok");
    assert!(w.state().element("dgrename.ok").is_none(), "OK closes the dialog");
    assert_eq!((names(&mut w), undo_steps(&w)), (vec!["Plan".to_owned(), "Roadmap".to_owned()], steps + 1), "typing replaced the selected name");
    assert_eq!(w.state().session().history().and_then(|h| h.next_undo_label().map(str::to_owned)).as_deref(), Some("Rename Data Graphic"));

    assert_eq!(w.state().ui_panics(), 0);
}

/// The Rename Data Graphic dialog: Cancel and Escape change nothing, Enter accepts, and a name another master has is refused in words under the box, the dialog staying open.
#[test]
fn the_rename_data_graphic_dialog_accepts_with_ok_or_enter_and_refuses_a_name_in_use_in_words() {
    use egui_kittest::kittest::Queryable;
    let (mut w, a, _) = window_with_data([1400.0, 900.0]);
    run(&mut w, "data_graphic.define", json!({"name": "Plan", "items": [{"type": "data_bar", "field": "{Progress}"}]}));
    run(&mut w, "data_graphic.define", json!({"name": "Other", "items": []}));
    run(&mut w, "data_graphic.apply", json!({"graphic": "Plan", "ids": [a]}));
    let steps = undo_steps(&w);
    assert!(w.state_mut().execute("window.renameDataGraphic", &json!({"name": "Nothing"})).is_err(), "a name the drawing does not have is refused");
    run(&mut w, "window.renameDataGraphic", json!({"name": "plan"}));
    assert!(w.state().element("dgrename.name").is_some());
    type_text(&mut w, "Roadmap");
    click_on(&mut w, "dgrename.cancel");
    assert!(w.state().element("dgrename.name").is_none(), "Cancel closes it");
    assert_eq!((names(&mut w), undo_steps(&w)), (vec!["Plan".to_owned(), "Other".to_owned()], steps), "Cancel changes nothing");

    run(&mut w, "window.renameDataGraphic", json!({"name": "Plan"}));
    type_text(&mut w, "Roadmap");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(w.state().element("dgrename.name").is_none(), "Escape closes it");
    assert_eq!((names(&mut w), undo_steps(&w)), (vec!["Plan".to_owned(), "Other".to_owned()], steps), "Escape changes nothing");

    // A name another master has: refused in words, the dialog stays and nothing is renamed (provisional: the census did not read it).
    run(&mut w, "window.renameDataGraphic", json!({"name": "Plan"}));
    type_text(&mut w, "OTHER");
    click_on(&mut w, "dgrename.ok");
    assert!(w.state().element("dgrename.name").is_some(), "the dialog stays");
    assert!(w.state().element("dgrename.error").is_some(), "the words are under the box");
    assert!(w.query_by_label_contains("already has a master").is_some(), "the engine's words");
    assert_eq!((names(&mut w), undo_steps(&w)), (vec!["Plan".to_owned(), "Other".to_owned()], steps));
    // An empty name is refused the same way.
    for _ in 0.."OTHER".len() {
        key(&mut w, Key::Backspace, Modifiers::NONE);
    }
    click_on(&mut w, "dgrename.ok");
    assert!(w.state().element("dgrename.name").is_some(), "the dialog stays for an empty name");
    assert_eq!((names(&mut w), undo_steps(&w)), (vec!["Plan".to_owned(), "Other".to_owned()], steps));

    // Enter accepts; the shape keeps the data graphic under its new name, and Undo gives the name back.
    type_text(&mut w, "Roadmap");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(w.state().element("dgrename.name").is_none(), "Enter closes the dialog");
    assert_eq!((names(&mut w), undo_steps(&w)), (vec!["Roadmap".to_owned(), "Other".to_owned()], steps + 1));
    assert_eq!(hosts(&mut w)[0].1, "Roadmap");
    run(&mut w, "edit.undo", json!({}));
    assert_eq!((names(&mut w), hosts(&mut w)[0].1.clone()), (vec!["Plan".to_owned(), "Other".to_owned()], "Plan".to_owned()));
    assert_eq!(w.state().ui_panics(), 0);
}

/// Edit... in a tile's menu opens Edit Data Graphic on that data graphic whatever is selected (the dialog, `window.editDataGraphic {name}`): with nothing selected there is no
/// shape for Only selected shapes, and with a shape that has it selected there is one.
#[test]
fn edit_in_the_tile_menu_opens_edit_data_graphic_on_that_graphic_whatever_is_selected() {
    let (mut w, a, _) = window_with_data([1400.0, 900.0]);
    run(&mut w, "data_graphic.define", json!({"name": "Plan", "items": [{"type": "data_bar", "field": "{Progress}"}]}));
    run(&mut w, "data_graphic.apply", json!({"graphic": "Plan", "ids": [a]}));
    select(&mut w, &[]);
    assert!(w.state_mut().execute("window.editDataGraphic", &json!({})).is_err(), "without a name the dialog needs a shape that has a data graphic");
    assert!(w.state_mut().execute("window.editDataGraphic", &json!({"name": "Nothing"})).is_err(), "a name the drawing does not have is refused");
    open_gallery(&mut w);
    right_click_on(&mut w, "menu.datagraphic.graphic.Plan");
    assert!(enabled(&w, "menu.datagraphic.action.edit"), "Edit... is live with nothing selected");
    click_on(&mut w, "menu.datagraphic.action.edit");
    let dialog = w.state().window_state()["dataGraphicEdit"].clone();
    assert_eq!(dialog["title"], "Edit Data Graphic: Plan");
    assert_eq!(
        (dialog["shapes"].clone(), dialog["scopeEnabled"].clone()),
        (json!([]), json!(false)),
        "no shape selected: Only selected shapes waits"
    );
    run(&mut w, "window.editDataGraphic", json!({"close": true}));
    assert!(w.state().window_state()["dataGraphicEdit"].is_null(), "close closes it");
    select(&mut w, &[a]);
    run(&mut w, "window.editDataGraphic", json!({"name": "plan"}));
    let dialog = w.state().window_state()["dataGraphicEdit"].clone();
    assert_eq!(
        (dialog["title"].clone(), dialog["shapes"].clone(), dialog["scopeEnabled"].clone()),
        (json!("Edit Data Graphic: Plan"), json!([a]), json!(true))
    );
    assert_eq!(w.state().ui_panics(), 0);
}

/// The More Data Graphics row of the gallery opens New Data Graphic (`window.newDataGraphic`).
#[test]
fn more_data_graphics_opens_new_data_graphic() {
    let (mut w, _, _) = window_with_data([1400.0, 900.0]);
    select(&mut w, &[]);
    open_gallery(&mut w);
    assert!(enabled(&w, "menu.MoreDataGraphics"), "the row is live");
    click_on(&mut w, "menu.MoreDataGraphics");
    assert_eq!(w.state().window_state()["dataGraphicEdit"]["title"], "New Data Graphic");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Delete in the tile menu: a graphic no shape uses goes at once; one that shapes use asks Yes or No first, No changes nothing, Yes deletes in one step and Undo restores it.
#[test]
fn the_delete_row_of_the_tile_menu_asks_before_it_deletes_a_graphic_that_shapes_use() {
    use egui_kittest::kittest::Queryable;
    let (mut w, a, _) = window_with_data([1400.0, 900.0]);
    run(&mut w, "data_graphic.define", json!({"name": "Plan", "items": [{"type": "data_bar", "field": "{Progress}"}]}));
    run(&mut w, "data_graphic.define", json!({"name": "Roadmap", "items": []}));
    run(&mut w, "data_graphic.apply", json!({"graphic": "Plan", "ids": [a]}));
    select(&mut w, &[]);
    // Delete of a graphic no shape uses: at once, in one step, with no question.
    open_gallery(&mut w);
    right_click_on(&mut w, "menu.datagraphic.graphic.Roadmap");
    let steps = undo_steps(&w);
    click_on(&mut w, "menu.datagraphic.action.delete");
    assert!(w.state().element("dgdelete.yes").is_none(), "no question: no shape has it");
    assert_eq!((names(&mut w), undo_steps(&w)), (vec!["Plan".to_owned()], steps + 1));

    // Delete of a graphic that shapes use asks first, Yes or No.
    open_gallery(&mut w);
    right_click_on(&mut w, "menu.datagraphic.graphic.Plan");
    let steps = undo_steps(&w);
    click_on(&mut w, "menu.datagraphic.action.delete");
    assert!(w.state().element("dgdelete.yes").is_some() && w.state().element("dgdelete.no").is_some(), "a Yes/No question");
    assert!(w.query_by_label_contains("Delete the data graphic \"Plan\"").is_some(), "it names the data graphic");
    assert_eq!((names(&mut w), undo_steps(&w)), (vec!["Plan".to_owned()], steps), "nothing is deleted before the answer");
    click_on(&mut w, "dgdelete.no");
    assert!(w.state().element("dgdelete.no").is_none(), "No closes the question");
    assert_eq!((names(&mut w), undo_steps(&w), hosts(&mut w).len()), (vec!["Plan".to_owned()], steps, 1), "No changes nothing");

    // Yes: the graphic comes off the shapes and out of the drawing, in one step; Undo restores both.
    open_gallery(&mut w);
    right_click_on(&mut w, "menu.datagraphic.graphic.Plan");
    click_on(&mut w, "menu.datagraphic.action.delete");
    click_on(&mut w, "dgdelete.yes");
    assert!(w.state().element("dgdelete.yes").is_none(), "Yes closes the question");
    assert_eq!((names(&mut w), undo_steps(&w)), (Vec::<String>::new(), steps + 1));
    assert!(hosts(&mut w).is_empty(), "no shape has it now");
    assert_eq!(w.state().session().history().and_then(|h| h.next_undo_label().map(str::to_owned)).as_deref(), Some("Delete Data Graphic"));
    run(&mut w, "edit.undo", json!({}));
    assert_eq!((names(&mut w), hosts(&mut w).len()), (vec!["Plan".to_owned()], 1), "Undo brings back the data graphic and puts it on the shape");
    assert_eq!(w.state().ui_panics(), 0);
}

/// `window.deleteDataGraphic` is the command the Delete row sends: it asks before it deletes a data graphic that shapes use, and `close` withdraws the question.
#[test]
fn the_delete_data_graphic_command_asks_before_it_deletes_a_graphic_that_shapes_use() {
    let (mut w, a, _) = window_with_data([1400.0, 900.0]);
    run(&mut w, "data_graphic.define", json!({"name": "Plan", "items": [{"type": "data_bar", "field": "{Progress}"}]}));
    run(&mut w, "data_graphic.apply", json!({"graphic": "Plan", "ids": [a]}));
    let steps = undo_steps(&w);
    assert!(w.state_mut().execute("window.deleteDataGraphic", &json!({"name": "Nothing"})).is_err(), "a name the drawing does not have is refused");
    run(&mut w, "window.deleteDataGraphic", json!({"name": "plan"}));
    assert!(w.state().element("dgdelete.yes").is_some(), "asks first, whatever the case of the name");
    assert!(w.state().is_modal_open(), "the question is modal");
    assert_eq!((names(&mut w), undo_steps(&w)), (vec!["Plan".to_owned()], steps));
    run(&mut w, "window.deleteDataGraphic", json!({"close": true}));
    assert!(w.state().element("dgdelete.yes").is_none(), "close withdraws the question");
    assert_eq!((names(&mut w), undo_steps(&w)), (vec!["Plan".to_owned()], steps));
    run(&mut w, "window.deleteDataGraphic", json!({"name": "Plan"}));
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(w.state().element("dgdelete.yes").is_none(), "Escape answers No");
    assert_eq!((names(&mut w), undo_steps(&w)), (vec!["Plan".to_owned()], steps));
    assert_eq!(w.state().ui_panics(), 0);
}

/// The keyboard alone: Enter on the ribbon button opens the gallery, a tile that has the focus shows it, and Enter applies it.
#[test]
fn the_keyboard_opens_the_gallery_and_applies_the_tile_that_has_the_focus() {
    use egui_kittest::kittest::Queryable;
    let (mut w, a, _) = window_with_data([1400.0, 900.0]);
    highlight(&mut w, "Progress");
    select(&mut w, &[a]);
    if w.state().element("ribbon.Data.DataGraphicCalloutsGallery").is_none() {
        click_on(&mut w, "ribbon.Data.fold.GroupDataGraphics");
    }
    w.get_by_label("Data Graphics").focus();
    w.step();
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(!menu(&w).is_empty(), "Enter opens the gallery");
    w.get_by_label("Text callout").focus();
    w.step();
    w.rest();
    assert_eq!(focused(&w).as_deref(), Some("Text callout"));
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(menu(&w).is_empty(), "Enter applies the tile that has the focus and closes the menu");
    assert_eq!(hosts(&mut w)[0].2, ["text:{Progress}:Text callout"]);
    assert_eq!(w.state().ui_panics(), 0);
}

/// The label of the widget that has the keyboard's focus.
fn focused(w: &Window) -> Option<String> {
    use egui_kittest::kittest::{By, NodeT, Queryable};
    w.query_all(By::new().predicate(|node| node.is_focused())).next().map(|node| node.accesskit_node().label().unwrap_or_default().to_owned())
}

/// The strokes drawn on a rectangle within `tile`: `(width in tenths, colour)` of each.
fn strokes(w: &Window, tile: Rect) -> Vec<(u32, [u8; 4])> {
    fn walk(shape: &Painted, tile: Rect, out: &mut Vec<(u32, [u8; 4])>) {
        match shape {
            Painted::Vec(list) => list.iter().for_each(|s| walk(s, tile, out)),
            Painted::Rect(r) if tile.expand(0.5).contains_rect(r.rect) && r.stroke.width > 0.0 => {
                out.push(((r.stroke.width * 10.0).round() as u32, r.stroke.color.to_array()));
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in &w.output().shapes {
        walk(&clipped.shape, tile, &mut out);
    }
    out
}

#[test]
fn the_tile_of_the_style_a_shape_has_is_marked_and_the_pictures_are_made_once() {
    let (mut w, a, _) = window_with_data([1400.0, 900.0]);
    highlight(&mut w, "Progress");
    select(&mut w, &[a]);
    run(&mut w, "data_graphic.field", json!({"field": "Progress", "on": true, "ids": [a], "style": "Estuary Gauge"}));
    open_gallery(&mut w);
    // The pointer leaves the menu, so no tile is hovered.
    for _ in 0..3 {
        crate::support::move_to(&mut w, egui::pos2(4.0, 890.0));
    }
    w.rest();
    let marked = w.state().element(&style_tile("data_bar", "estuary-gauge")).unwrap().rect;
    let other = w.state().element(&style_tile("data_bar", "progress-bar")).unwrap().rect;
    assert_ne!(strokes(&w, marked), strokes(&w, other), "the style the shape has is marked");
    let (pictures, tried) = (w.state().data_graphic_pictures_kept(), w.state().data_graphic_styles_tried());
    assert!(pictures > 0 && tried > 0);
    key(&mut w, Key::Escape, Modifiers::NONE);
    open_gallery(&mut w);
    assert_eq!((w.state().data_graphic_pictures_kept(), w.state().data_graphic_styles_tried()), (pictures, tried), "kept, not made again");
}

#[test]
fn the_gallery_is_quiet_with_no_drawing() {
    let session = diacraft_engine::Session::new();
    let app = diacraft_ui_egui::DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
    let mut empty = crate::support::fast_window(app, [1400.0, 900.0]);
    empty.rest();
    run_command(&mut empty, "window.tab", json!({"tab": "Data"}));
    let control = empty.state().element("ribbon.Data.DataGraphicCalloutsGallery");
    assert!(control.is_none_or(|e| !e.enabled), "quiet with no drawing");
}

/// Writes the window's frame as `<name>.png` into the folder `DGGALLERY_FRAMES` names. Nothing is asserted on it.
fn look(w: &mut Window, textures: &Textures, dir: &std::path::Path, name: &str) {
    w.advance(std::time::Duration::from_secs(1));
    w.rest();
    save_png(&dir.join(format!("{name}.png")), paint(w, textures));
}

/// The gallery as a person sees it, for a picture to be written out and looked at: nothing is asserted but that it opens, so a run without the folder passes.
#[test]
fn the_gallery_is_drawn_for_a_person_to_look_at() {
    let Some(dir) = std::env::var_os("DGGALLERY_FRAMES") else { return };
    let dir = std::path::PathBuf::from(dir);
    for (name, size) in [("wide", [1400.0, 1900.0]), ("narrow", [640.0, 900.0])] {
        let textures = Textures::default();
        let session = diacraft_testkit::fixtures::landscape_session();
        let app = diacraft_ui_egui::DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
        let mut w = fast_window_with(app, size, textures.clone());
        w.rest();
        run_command(&mut w, "view.zoom", json!({"percent": 100}));
        let (a, _) = fill_data(&mut w);
        run(
            &mut w,
            "data_graphic.define",
            json!({"name": "Plan", "items": [{"type": "data_bar", "field": "{Progress}"}, {"type": "text", "field": "{Owner}"}]}),
        );
        select(&mut w, &[a]);
        open_gallery(&mut w);
        look(&mut w, &textures, &dir, &format!("{name}-no-field"));
        key(&mut w, Key::Escape, Modifiers::NONE);
        highlight(&mut w, "Progress");
        open_gallery(&mut w);
        look(&mut w, &textures, &dir, &format!("{name}-progress"));
        right_click_on(&mut w, "menu.datagraphic.graphic.Plan");
        look(&mut w, &textures, &dir, &format!("{name}-tile-menu"));
    }
}
