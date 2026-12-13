//! The help map covers the window (design §6.3). Every ribbon control that runs a command, every dialog
//! and tab, pane, page of the File view, window area and command no control reaches has a row (a topic, or `none` with a note), or is listed in
//! `help/not-yet-mapped.txt` while the content tasks write the rows; a row or a line for a place that is gone is refused. Every dialog of the window is in
//! `DIALOGS`, has its help button, and F1 in it names the page or tab on view.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use diacraft_engine::doc::data_sets::{Column, NewDataSet};
use diacraft_help::tables::Place;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::ribbon::spec::EMPTY_CANVAS_MENU;
use diacraft_ui_egui::{DIALOGS, DiacraftApp, help_places_there, help_places_to_cover};
use egui::{Key, Modifiers};
use serde_json::{Value, json};

use crate::editing::{edit_window, key, shape_ids};
use crate::saving::ctrl;
use crate::support::{Rest, Window, click, elements_named, fast_window, run_command};

const SIZE: [f32; 2] = [1280.0, 900.0];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The lines of `help/not-yet-mapped.txt`, none when the file is gone.
fn not_yet_mapped() -> Vec<String> {
    let Ok(text) = std::fs::read_to_string(root().join("help/not-yet-mapped.txt")) else { return Vec::new() };
    text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).map(str::to_owned).collect()
}

fn mapped(place: &str) -> bool {
    Place::parse(place).is_some_and(|place| diacraft_help::embedded().map().get(&place).is_some())
}

/// The coverage test of design §6.3: every place that needs a row has one, or is on the list of those not yet mapped.
#[test]
fn every_place_of_the_window_has_a_row_of_the_help_map() {
    let waiting: BTreeSet<String> = not_yet_mapped().into_iter().collect();
    let missing: Vec<String> = help_places_to_cover()
        .into_iter()
        .filter(|need| !need.any_of.iter().any(|place| mapped(place)) && !waiting.contains(need.name()))
        .map(|need| need.name().to_owned())
        .collect();
    assert!(
        missing.is_empty(),
        "these places have no row in help/map.tsv (give each a topic, or `none` with a note that says why):\n  {}",
        missing.join("\n  ")
    );
}

/// A row, or a line of the list of those not yet mapped, for a place that is gone is refused.
#[test]
fn no_row_of_the_help_map_names_a_place_that_is_gone() {
    let there = help_places_there();
    let rows = diacraft_help::embedded().map().rows().iter().map(|row| written(&row.place));
    let gone: Vec<String> = rows.chain(not_yet_mapped()).filter(|place| !there.contains(place)).collect();
    assert!(gone.is_empty(), "these places are gone from the window:\n  {}", gone.join("\n  "));
}

/// The Grid submenu of the menu of a click on no shape is DiaCraft's own, and the submenu and each of its items has a row of the map: the tip of a row of that
/// menu and its F1 look for the row of the control.
#[test]
fn the_grid_submenu_of_the_menu_of_a_click_on_no_shape_and_each_item_of_it_has_a_row_of_the_help_map() {
    let mut missing = Vec::new();
    let mut seen = 0;
    for grid in EMPTY_CANVAS_MENU.iter().filter(|ctl| ctl.id == "CanvasGridMenu") {
        grid.walk(&mut |ctl| {
            seen += 1;
            if !mapped(&format!("ribbon:{}", ctl.id)) {
                missing.push(ctl.id);
            }
        });
    }
    assert_eq!(seen, 4, "the submenu and its three items");
    assert!(missing.is_empty(), "these controls have no row in help/map.tsv: {missing:?}");
}

/// A place as the map writes it.
fn written(place: &Place) -> String {
    match place {
        Place::Ribbon(name) => format!("ribbon:{name}"),
        Place::Group(name) => format!("group:{name}"),
        Place::Tab(name) => format!("tab:{name}"),
        Place::Dialog { id, tab: Some(tab) } => format!("dialog:{id}/{tab}"),
        Place::Dialog { id, tab: None } => format!("dialog:{id}"),
        Place::Pane(name) => format!("pane:{name}"),
        Place::Backstage(name) => format!("backstage:{name}"),
        Place::Window(name) => format!("window:{name}"),
        Place::Command(name) => format!("cmd:{name}"),
    }
}

/// Every `.rs` file under `dir`.
fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|x| x == "rs") {
            out.push(path);
        }
    }
}

/// The string literals that follow `opener` in `text`.
fn literals_after<'a>(text: &'a str, opener: &str) -> Vec<&'a str> {
    text.match_indices(opener)
        .filter_map(|(at, _)| {
            let rest = text.get(at + opener.len()..)?.trim_start().strip_prefix('"')?;
            rest.get(..rest.find('"')?)
        })
        .collect()
}

/// Every modal the window makes is in `DIALOGS`, and every dialog of `DIALOGS` draws a help button: a new dialog with neither fails here.
#[test]
fn every_modal_of_the_window_is_a_dialog_with_a_help_button() {
    let mut files = Vec::new();
    sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut files);
    let listed: BTreeSet<&str> = DIALOGS.iter().map(|d| d.id).collect();
    let mut modals = BTreeSet::new();
    let mut buttons = BTreeSet::new();
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        // The tests of a module make modals of their own.
        let text = text.split("#[cfg(test)]").next().unwrap_or_default();
        for id in literals_after(text, "Modal::new(Id::unique(").into_iter().chain(literals_after(text, "Modal::new(egui::Id::unique(")) {
            modals.insert(id.strip_suffix("_dialog").unwrap_or(id).to_owned());
        }
        // The cards drawn by one function are named where they are made.
        for id in literals_after(text, "id: ").into_iter().filter(|id| id.starts_with("card_")) {
            modals.insert(id.to_owned());
            buttons.insert(id.to_owned());
        }
        for call in ["dialog_help(ui, ", "dialog_help_in(ui, "] {
            buttons.extend(literals_after(text, call).into_iter().map(str::to_owned));
        }
        buttons.extend(literals_after(text, "DrawnDialog { dialog: ").into_iter().map(str::to_owned));
        // The two dialogs of one row builder name themselves where they call it.
        for pair in ["(\"offset\", ", "(\"fit\", "] {
            buttons.extend(literals_after(text, pair).into_iter().map(str::to_owned));
        }
    }
    // The splash is a modal too, and its About panel is a dialog.
    modals.insert("splash".to_owned());
    let unlisted: Vec<&String> = modals.iter().filter(|id| !listed.contains(id.as_str())).collect();
    assert!(unlisted.is_empty(), "add these to DIALOGS (help/context.rs): {unlisted:?}");
    let without: Vec<&&str> = listed.iter().filter(|id| !buttons.contains(**id)).collect();
    assert!(without.is_empty(), "these dialogs draw no help button (widgets::dialog_help): {without:?}");
}

// ------------------------------------------------------------------------------------------------ the dialogs, opened

/// A window with one rectangle on the first page, selected.
fn with_a_shape() -> Window {
    let mut w = edit_window(SIZE);
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 4.0}));
    let ids = shape_ids(&w);
    run_command(&mut w, "edit.select", json!({ "ids": ids }));
    w
}

fn opened_by(command: &str, params: Value) -> Window {
    let mut w = with_a_shape();
    run_command(&mut w, command, params);
    w
}

/// A drawing with one data set, and the window on it.
fn a_data_set_window() -> Window {
    let mut session = diacraft_testkit::fixtures::landscape_session();
    session
        .edit("Import Data", |d| {
            let columns = vec![Column::new("Part", "_VisDM_Part")];
            let new = NewDataSet { name: "Parts".to_owned(), columns, ..NewDataSet::default() };
            Ok(std::sync::Arc::make_mut(&mut d.data_sets).add(new).unwrap())
        })
        .unwrap();
    let mut w = fast_window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), SIZE);
    w.rest();
    w
}

/// Column Settings, open on a drawing with one data set.
fn with_a_data_set() -> Window {
    let mut w = a_data_set_window();
    run_command(&mut w, "window.columnSettings", json!({}));
    w
}

fn press(w: &mut Window, name: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, at);
    w.rest();
}

/// A right-click on the control `name`, as a person makes one.
fn right_press(w: &mut Window, name: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    for _ in 0..3 {
        crate::support::move_to(w, at);
    }
    for pressed in [true, false] {
        w.input_mut().events.push(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: Modifiers::NONE,
        });
        w.step();
    }
    w.rest();
}

/// How the dialog `id` is opened, on its tab `tab` when it has tabs. `None` for a card no command opens by itself (a question of a save, of the File view or of a
/// paste), which the source check above holds to its button.
fn open(id: &str, tab: Option<&str>) -> Option<Window> {
    let label = |tab: Option<&str>, tabs: &[(&str, &str)], first: &str| {
        tab.and_then(|t| tabs.iter().find(|(slug, _)| *slug == t).map(|(_, label)| (*label).to_owned())).unwrap_or_else(|| first.to_owned())
    };
    Some(match id {
        "add_shape_data_set" => opened_by("window.addShapeDataSet", json!({})),
        // OK with the name left blank.
        "card_data_set_name" => {
            let mut w = opened_by("window.addShapeDataSet", json!({}));
            press(&mut w, "setadd.ok");
            w
        }
        "card_break_master" => {
            let mut w = with_a_shape();
            run_command(&mut w, "arrange.convert_to_group", json!({}));
            w
        }
        "card_delete_data_set" => {
            let mut w = with_a_shape();
            run_command(&mut w, "shapedata.set_add", json!({"name": "Asset"}));
            run_command(&mut w, "window.deleteShapeDataSet", json!({"name": "Asset"}));
            w
        }
        "card_shape_data_protected" => {
            let mut w = with_a_shape();
            let id = shape_ids(&w)[0];
            run_command(&mut w, "shapedata.define", json!({"id": id, "fields": [{"label": "Owner", "name": "Owner", "type": "string"}]}));
            run_command(&mut w, "shapedata.set_add", json!({"name": "Asset", "source": "shape", "shape": id}));
            run_command(&mut w, "shapedata.set_apply", json!({"sets": ["Asset"], "ids": [id]}));
            run_command(&mut w, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "LockCustProp", "formula": "1"}));
            run_command(&mut w, "window.deleteShapeDataSet", json!({"name": "Asset"}));
            w
        }
        "rename_data_graphic" => {
            let mut w = with_a_shape();
            run_command(&mut w, "data_graphic.define", json!({"name": "Plan", "items": []}));
            run_command(&mut w, "window.renameDataGraphic", json!({"name": "Plan"}));
            w
        }
        "card_delete_data_graphic" => {
            let mut w = with_a_shape();
            let id = shape_ids(&w)[0];
            run_command(
                &mut w,
                "shapedata.define",
                json!({"id": id, "fields": [{"label": "Progress", "name": "Progress", "type": "number", "value": "40"}]}),
            );
            run_command(&mut w, "data_graphic.define", json!({"name": "Plan", "items": [{"type": "data_bar", "field": "{Progress}"}]}));
            run_command(&mut w, "data_graphic.apply", json!({"graphic": "Plan", "ids": [id]}));
            run_command(&mut w, "window.deleteDataGraphic", json!({"name": "Plan"}));
            w
        }
        "ask_shape_data" => {
            let mut w = with_a_shape();
            let id = shape_ids(&w)[0];
            run_command(&mut w, "shapedata.define", json!({"id": id, "fields": [{"label": "Owner", "value": "Ada", "ask": true}]}));
            run_command(&mut w, "window.askShapeData", json!({"id": id}));
            w
        }
        // On a page with a layer: on a page with none, New Layer opens over the Layer dialog at once and F1 is New Layer's.
        "assign_layer" => {
            let mut w = with_a_shape();
            run_command(&mut w, "layer.add", json!({"name": "Walls"}));
            run_command(&mut w, "window.assignLayer", json!({}));
            w
        }
        "callout_fields" => {
            let mut w = with_a_shape();
            let shape = shape_ids(&w)[0];
            run_command(&mut w, "shapedata.define", json!({"id": shape, "fields": [{"label": "Owner", "value": "Ada"}]}));
            run_command(&mut w, "shape.drop", json!({"master": "callouts.custom-callout-1", "page": 1, "x": 6.0, "y": 6.0}));
            let callout = *shape_ids(&w).iter().find(|id| **id != shape).unwrap();
            run_command(&mut w, "callout.attach", json!({"id": callout, "target": shape}));
            run_command(&mut w, "window.calloutFields", json!({"id": callout}));
            w
        }
        "card_replace_link" => crate::link_data::question_open(),
        // The cards of refreshing and the boxes of Refresh All (`refresh_ui.rs`).
        "card_change_source" => crate::refresh_ui::change_source_open(),
        "card_refresh_error" => crate::refresh_ui::error_open(),
        "card_refresh_trust" => crate::refresh_ui::trust_open(),
        "configure_refresh" => crate::refresh_ui::configure_open(),
        "custom_properties" => opened_by("window.customProperties", json!({})),
        "refresh_data" => crate::refresh_ui::refresh_data_open(),
        "select_matching_row" => crate::refresh_ui::matching_open(),
        // New Data Graphic's question, asked by OK with a shape selected.
        "card_apply_new_graphic" => {
            let mut w = with_a_shape();
            let shape = shape_ids(&w)[0];
            run_command(&mut w, "shapedata.define", json!({"id": shape, "fields": [{"label": "Owner", "value": "Ada"}]}));
            run_command(&mut w, "window.newDataGraphic", json!({}));
            press(&mut w, "dgedit.new_item");
            press(&mut w, "dgitem.ok");
            press(&mut w, "dgedit.ok");
            w
        }
        "card_unsaved" => {
            let mut w = with_a_shape();
            key(&mut w, Key::N, ctrl());
            w
        }
        "colors" => {
            let mut w = opened_by("window.colorsDialog", json!({"target": "fill"}));
            if let Some(t) = tab {
                press(&mut w, &format!("colors.tab.{t}"));
            }
            w
        }
        "column_settings" => with_a_data_set(),
        "compare" => opened_by("window.compareDrawings", json!({})),
        "data_selector" => opened_by("window.dataSelector", json!({})),
        "define_shape_data" => opened_by("window.defineShapeData", json!({})),
        "field" => opened_by("window.field", json!({})),
        "find" => opened_by("window.find", json!({})),
        "fit_curve" => opened_by("operations.fitCurveDialog", json!({})),
        // Sub-address Browse... of the Hyperlinks dialog.
        "hyperlink_target" => {
            let mut w = opened_by("window.hyperlinks", json!({}));
            press(&mut w, "links.sub_address.browse");
            w
        }
        "hyperlinks" => opened_by("window.hyperlinks", json!({})),
        "layer_properties" => opened_by("window.layerProperties", json!({})),
        "licenses_window" => opened_by("app.licenses", json!({})),
        // The Automatic Link wizard and the question before a link takes another's place need a drawing with a data set (`link_data.rs`).
        "link_data" => crate::link_data::wizard_open(),
        // New... of Layer Properties.
        "new_layer" => {
            let mut w = opened_by("window.layerProperties", json!({}));
            press(&mut w, "layers.new");
            w
        }
        "offset" => opened_by("operations.offsetDialog", json!({})),
        "options" => opened_by(
            "window.options",
            json!({"tab": label(tab, &[("general", "General"), ("save", "Save"), ("advanced", "Advanced"), ("customize-ribbon", "Customize Ribbon")], "Advanced")}),
        ),
        "page" => {
            // Presentation Mode, with the system's full screen as it answers, then Go To and Page... of its menu.
            let mut w = with_a_shape();
            key(&mut w, Key::F5, Modifiers::NONE);
            if let Some(viewport) = w.input_mut().viewports.get_mut(&egui::ViewportId::ROOT) {
                viewport.fullscreen = Some(true);
            }
            w.set_size(egui::vec2(1920.0, 1080.0));
            w.rest();
            right_press(&mut w, "presentation");
            press(&mut w, "presentation.menu.goto");
            press(&mut w, "presentation.menu.goto.dialog");
            w
        }
        "page_setup" => {
            let tabs = [
                ("print-setup", "Print Setup"),
                ("page-size", "Page Size"),
                ("drawing-scale", "Drawing Scale"),
                ("page-properties", "Page Properties"),
                ("layout-and-routing", "Layout and Routing"),
                ("alt-text", "Alt Text"),
            ];
            opened_by("window.pageSetup", json!({"tab": label(tab, &tabs, "Print Setup")}))
        }
        "protection" => opened_by("window.protection", json!({})),
        "quick_import" => opened_by("window.quickImport", json!({})),
        "relayout" => opened_by("window.relayoutOptions", json!({})),
        "reorder_pages" => {
            let mut w = with_a_shape();
            run_command(&mut w, "page.add", json!({}));
            run_command(&mut w, "window.reorderPages", json!({}));
            w
        }
        // The tab `run` is the Run Report step.
        "reports" => opened_by("window.shapeReports", if tab == Some("run") { json!({"run": true}) } else { json!({}) }),
        "ruler_grid" => opened_by("window.rulerGrid", json!({})),
        "screen_tip" => opened_by("window.screenTip", json!({})),
        "select_by_type" => opened_by("window.selectByType", json!({})),
        "snap_glue" => opened_by("window.snapGlue", json!({"tab": label(tab, &[("general", "General"), ("advanced", "Advanced")], "General")})),
        "spacing" => opened_by("window.spacingOptions", json!({})),
        "splash" => opened_by("app.about", json!({})),
        "symbol" => opened_by("window.symbols", json!({})),
        "text" => {
            let tabs = [
                ("font", "Font"),
                ("character", "Character"),
                ("paragraph", "Paragraph"),
                ("text-block", "Text Block"),
                ("tabs", "Tabs"),
                ("bullets", "Bullets"),
            ];
            opened_by("window.textDialog", json!({"tab": label(tab, &tabs, "Font")}))
        }
        // New Data Graphic, which Edit Data Graphic is the same dialog as.
        "data_graphic_edit" => opened_by("window.newDataGraphic", json!({})),
        "data_graphic_field" => {
            // More Fields... of the Data field list of a new item.
            let mut w = with_a_shape();
            run_command(&mut w, "data_graphic.define", json!({"name": "Graphic", "items": []}));
            run_command(&mut w, "window.dataGraphicItem", json!({"name": "Graphic"}));
            press(&mut w, "dgitem.field");
            press(&mut w, "dgitem.field.more");
            w
        }
        "data_graphic_item" => {
            // The dialog opens on a data graphic of the drawing.
            let mut w = with_a_shape();
            run_command(&mut w, "data_graphic.define", json!({"name": "Graphic", "items": []}));
            run_command(&mut w, "window.dataGraphicItem", json!({"name": "Graphic"}));
            w
        }
        "theme_colours" => {
            // The dialog opens for a page that has a theme.
            let mut w = with_a_shape();
            run_command(&mut w, "theme.apply", json!({"theme": "tidepool"}));
            run_command(&mut w, "window.themeColors", json!({}));
            w
        }
        // Data Type... of Column Settings.
        "types_and_units" => {
            let mut w = with_a_data_set();
            press(&mut w, "columns.type");
            w
        }
        // Properties... of Data Source in the External Data window.
        "source_properties" => {
            let mut w = a_data_set_window();
            run_command(&mut w, "window.sourceProperties", json!({}));
            w
        }
        "zoom" => opened_by("window.zoomDialog", json!({})),
        "print_header_footer" => opened_by("window.headerFooter", json!({})),
        _ => return None,
    })
}

/// The dialogs `open` cannot open by a command: the questions of a save, of the File view and of a paste, the cards of drops, the browser's, and the Save as
/// Web Page card, which follows the Export dialog's answer (`tests/it/web_page_export.rs` presses its help button and F1). Each draws its button in a function
/// the source check above reads.
const NOT_OPENED_HERE: [&str; 21] = [
    "card_bin",
    "card_bin_copy",
    "card_bin_permanent",
    "card_changed",
    "card_clear_recent",
    "card_loading_stencils",
    "card_macros",
    "card_name",
    "card_opening",
    "card_paste_drawing",
    "card_replace",
    "org_arrange",
    "paste_special",
    // Recover drawings needs a copy that a window left in its store; `tests/it/recovery_start.rs` presses its help button and F1.
    "recovery",
    "repeat_plants",
    "routing_spacing",
    "schedule",
    "sheet_formula_card",
    "sheet_insert_section",
    "template_setup",
    "web_page",
];

/// Every dialog that a command opens has its help button, and F1 names the tab on view; F1 never closes it.
#[test]
fn every_dialog_opened_by_a_command_has_a_help_button_and_f1_names_its_tab() {
    for dialog in DIALOGS {
        let tabs: Vec<Option<&str>> = if dialog.tabs.is_empty() { vec![None] } else { dialog.tabs.iter().map(|t| Some(*t)).collect() };
        for tab in tabs {
            let Some(mut w) = open(dialog.id, tab) else {
                assert!(NOT_OPENED_HERE.contains(&dialog.id), "no way to open `{}` and it is not listed", dialog.id);
                continue;
            };
            let button = format!("dialog.help.{}", dialog.id);
            assert!(w.state().element(&button).is_some(), "{} has no help button; elements: {:?}", dialog.id, elements_named(&w, "dialog."));
            key(&mut w, Key::F1, Modifiers::NONE);
            let expected = match tab {
                Some(tab) => format!("dialog:{}/{tab}", dialog.id),
                None => format!("dialog:{}", dialog.id),
            };
            let context = w.state().window_state()["help"]["context"].as_str().map(str::to_owned);
            // A tab with no row of its own takes the dialog's, which is what it then says.
            assert!(
                context.as_deref() == Some(expected.as_str()) || (tab.is_some() && context.as_deref() == Some(&format!("dialog:{}", dialog.id))),
                "{}: F1 resolved {context:?}, not {expected}",
                dialog.id
            );
            assert!(w.state().element(&button).is_some(), "{}: F1 closed the dialog", dialog.id);
        }
    }
}

/// The Page dialog of Presentation Mode and the About panel have working help buttons.
#[test]
fn the_help_buttons_open_the_pane() {
    for id in ["splash", "page", "find", "zoom"] {
        let mut w = open(id, None).unwrap();
        press(&mut w, &format!("dialog.help.{id}"));
        let help = w.state().window_state()["help"].clone();
        assert_eq!(help["open"], true, "{id}: {help}");
        assert_eq!(help["context"], format!("dialog:{id}"), "{id}: {help}");
        assert!(w.state().element(&format!("dialog.help.{id}")).is_some(), "{id}: the dialog stays");
    }
}

/// Every ribbon control with a command has a place the map covers: what F1 on it would try.
#[test]
fn the_places_to_cover_hold_the_window_and_the_ribbon() {
    let names: BTreeSet<String> = help_places_to_cover().iter().map(|n| n.name().to_owned()).collect();
    for expected in [
        "ribbon:FormatPainter",
        "dialog:snap_glue",
        "dialog:snap_glue/advanced",
        "pane:size_position",
        "backstage:Print",
        "window:shapes",
        "window:search",
        "cmd:window.contextHelp",
    ] {
        assert!(names.contains(expected), "{expected} is not among the places to cover");
    }
}
