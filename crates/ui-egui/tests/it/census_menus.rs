//! The census's Hyperlink... and Add Comment rows of the shape and lane menus.
//! The pointer is given to the window as a person's would be, and what is checked is the
//! dialog or the pane the row opens and the shape it works on.

use diacraft_ui_egui::ribbon::spec::{CANVAS_MENU, CONNECTOR_MENU, EMPTY_CANVAS_MENU, Kind, LANE_MENU, PHASE_MENU};
use egui::accesskit::Toggled;
use egui::{Event, Key, Modifiers, Pos2, Rect};
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::{Value, json};

use crate::editing::{at, click_at, drag_tile_to, edit_window, frame_of, key, legacy_drop, shape_ids, type_text};
use crate::support::{Rest, TempDir, Window, click, elements_named, move_to, press, run_command};

fn right_click(w: &mut Window, pos: Pos2) {
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false] {
        w.input_mut().events.push(Event::PointerButton { pos, button: egui::PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        w.step();
    }
    w.rest();
}

fn is_enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

fn state(w: &Window) -> Value {
    w.state().window_state()
}

/// Every table holds the two rows after Container, running the commands that exist, and no other row moved (the Copy as draw.io Diagram
/// follows Copy). A lane's two Insert rows stand after the clipboard rows in a group of their own, between two dividers; a phase's menu is the
/// same without them, and both keep DiaCraft's own Swimlane submenu.
#[test]
fn the_shape_and_lane_menus_hold_hyperlink_and_add_comment_after_container() {
    let shape: Vec<&str> = CANVAS_MENU.iter().map(|c| c.id).collect();
    assert_eq!(
        shape,
        [
            "CanvasCut",
            "CanvasCopy",
            // Copy as draw.io Diagram, DiaCraft's own row, after Copy.
            "CanvasCopyDrawio",
            "CanvasPaste",
            "CanvasDuplicate",
            "CanvasGroupMenu",
            "CanvasContainer",
            "CanvasHyperlink",
            "CanvasAddComment",
            "CanvasEditText",
            "CanvasConnectionPoints",
            "CanvasData",
            "CanvasFormatShape",
            "CanvasAltText",
        ]
    );
    let lane: Vec<&str> = LANE_MENU.iter().filter(|c| !c.id.starts_with("CanvasSwimlaneDivide")).map(|c| c.id).collect();
    assert_eq!(
        lane,
        [
            "CanvasCut",
            "CanvasCopy",
            // Copy as draw.io Diagram, DiaCraft's own row, after Copy.
            "CanvasCopyDrawio",
            "CanvasPaste",
            "CanvasDuplicate",
            // A lane's own two rows, after the clipboard rows, in a group of their own.
            "CanvasSwimlaneBefore",
            "CanvasSwimlaneAfter",
            "CanvasGroupMenu",
            "CanvasSwimlane",
            "CanvasContainer",
            "CanvasHyperlink",
            "CanvasAddComment",
            "CanvasEditText",
            "CanvasData",
            "CanvasFormatShape",
            "CanvasAltText",
        ]
    );
    let phase: Vec<&str> = PHASE_MENU.iter().map(|c| c.id).collect();
    let without_inserts: Vec<&str> = lane.iter().copied().filter(|id| !matches!(*id, "CanvasSwimlaneBefore" | "CanvasSwimlaneAfter")).collect();
    assert_eq!(phase, without_inserts, "a phase's menu is a lane's without the two Insert rows");
    for menu in [CANVAS_MENU, LANE_MENU, PHASE_MENU] {
        let hyperlink = menu.iter().find(|c| c.id == "CanvasHyperlink").unwrap_or_else(|| panic!("CanvasHyperlink is missing"));
        assert_eq!((hyperlink.label, hyperlink.command), ("Hyperlink...", Some("window.hyperlinks")));
        let comment = menu.iter().find(|c| c.id == "CanvasAddComment").unwrap_or_else(|| panic!("CanvasAddComment is missing"));
        assert_eq!((comment.label, comment.command), ("Add Comment", Some("window.newComment")));
        let at = menu.iter().position(|c| c.id == "CanvasContainer").unwrap_or_else(|| panic!("CanvasContainer is missing"));
        assert_eq!(menu[at + 1].id, "CanvasHyperlink", "Hyperlink... follows Container");
        assert_eq!(menu[at + 2].id, "CanvasAddComment", "Add Comment follows Hyperlink...");
    }
}

/// A right click on a lone rectangle and Hyperlink... opens the Hyperlinks dialog for it.
#[test]
fn the_shape_menu_hyperlink_row_opens_the_dialog_for_the_shape() {
    let mut w = edit_window([1280.0, 900.0]);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    let id = shape_ids(&w)[0];
    let on_shape = at(&w, 4.0, 5.0);
    right_click(&mut w, on_shape);
    assert!(is_enabled(&w, "menu.CanvasHyperlink"), "Hyperlink... is a live row of the shape's menu");
    press(&mut w, "menu.CanvasHyperlink");
    w.rest();
    let state = state(&w);
    assert!(state["hyperlinks"].is_object(), "the Hyperlinks dialog is open: {}", state["hyperlinks"]);
    assert_eq!(state["hyperlinks"]["id"].as_u64(), Some(u64::from(id)), "the dialog is for the shape right-clicked");
    assert!(w.state().element("links.address").is_some(), "the dialog's Address box is drawn");
    assert!(w.state().element("links.ok").is_some(), "and its OK button");
}

/// A right click on a group, and on a picture, gives a live Hyperlink... that opens the dialog for it (R24 (d)).
#[test]
fn the_group_and_picture_menus_hold_a_live_hyperlink_row() {
    let dir = TempDir::new("census-link-picture");
    let png = dir.file("dot.png");
    let mut bytes = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut bytes, 96, 96);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.write_header().unwrap().write_image_data(&vec![160u8; 96 * 96 * 4]).unwrap();
    }
    std::fs::write(&png, bytes).unwrap();
    let mut w = edit_window([1280.0, 900.0]);
    drag_tile_to(&mut w, "Rectangle", 3.0, 5.0);
    drag_tile_to(&mut w, "Rectangle", 6.0, 5.0);
    let two = shape_ids(&w);
    run_command(&mut w, "edit.select", json!({"ids": two}));
    run_command(&mut w, "arrange.group", json!({}));
    w.rest();
    let group = w.state().selection()[0];
    run_command(&mut w, "window.insertPicture", json!({"path": png.to_str().unwrap()}));
    w.rest();
    let picture = w.state().selection()[0];
    assert_ne!(picture, group);
    // The picture goes to the middle of the page, so it is moved clear of the group.
    run_command(&mut w, "shape.move", json!({"ids": [picture], "dx": 0.0, "dy": 3.0}));
    w.rest();
    let doc = w.state().session().document().unwrap();
    let frame = diacraft_engine::draw::shape_frame(doc, 1, picture).unwrap();
    let at_picture = (frame.x + frame.width / 2.0, frame.y + frame.height / 2.0);
    for (id, point) in [(group, (3.0, 5.0)), (picture, at_picture)] {
        run_command(&mut w, "edit.select", json!({"ids": []}));
        w.rest();
        let on_shape = at(&w, point.0, point.1);
        right_click(&mut w, on_shape);
        assert!(is_enabled(&w, "menu.CanvasHyperlink"), "Hyperlink... is a live row of the menu of {id}");
        press(&mut w, "menu.CanvasHyperlink");
        w.rest();
        assert_eq!(state(&w)["hyperlinks"]["id"].as_u64(), Some(u64::from(id)), "{}", state(&w)["hyperlinks"]);
        run_command(&mut w, "window.hyperlinks", json!({"close": true}));
        w.rest();
    }
    assert_eq!(w.state().ui_panics(), 0);
}

/// A right click on a rectangle and Add Comment opens the Comments pane with a box whose comment is on that shape.
#[test]
fn the_shape_menu_add_comment_row_opens_the_pane_for_the_shape() {
    let mut w = edit_window([1280.0, 900.0]);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    let id = shape_ids(&w)[0];
    let on_shape = at(&w, 4.0, 5.0);
    right_click(&mut w, on_shape);
    assert!(is_enabled(&w, "menu.CanvasAddComment"), "Add Comment is a live row of the shape's menu");
    press(&mut w, "menu.CanvasAddComment");
    w.rest();
    assert!(state(&w)["panes"].to_string().contains("comments"), "the Comments pane is open: {}", state(&w)["panes"]);
    assert!(w.state().element("comments.compose").is_some(), "the box a comment is typed in");
    type_text(&mut w, "Check this size");
    w.rest();
    press(&mut w, "comments.post");
    w.rest();
    let doc = w.state().session().document().unwrap();
    let comments: Vec<_> = doc.comments.iter().collect();
    assert_eq!(comments.len(), 1);
    assert_eq!(comments[0].shape, Some(id), "the comment is on the shape right-clicked");
}

/// A click on the row called `name`, and the window comes to rest: a menu row that opens a list opens it as well.
fn click_row(w: &mut Window, name: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, at);
    w.rest();
}

// ----: one Group submenu in the shape and lane menus ----------------------------------------------------------------

/// Both tables hold one Group menu in place of the Group and Ungroup rows, and its items are the Home tab's five.
#[test]
fn the_shape_and_lane_menus_hold_one_group_submenu_in_place_of_group_and_ungroup() {
    for menu in [CANVAS_MENU, LANE_MENU, PHASE_MENU] {
        let group = menu.iter().find(|c| c.id == "CanvasGroupMenu").unwrap_or_else(|| panic!("CanvasGroupMenu is missing"));
        assert_eq!(group.label, "Group");
        assert_eq!(group.kind, Kind::Menu);
        let items: Vec<&str> = group.items.iter().map(|c| c.id).collect();
        assert_eq!(
            items,
            ["ObjectsGroup", "ObjectsUngroup", "ObjectsAddToGroup", "ObjectsRemoveFromGroup", "ObjectsConvertToGroup"],
            "the Home tab's Group menu, item for item"
        );
        assert!(!menu.iter().any(|c| c.id == "CanvasUngroup"), "Ungroup is no row of its own");
        assert!(!menu.iter().any(|c| c.id == "CanvasGroup"), "and neither is Group");
    }
}

/// A right click on one of two selected rectangles, Group, then Group in its list, makes one group.
#[test]
fn the_group_submenu_of_the_shape_menu_groups_the_two_rectangles() {
    let mut w = edit_window([1280.0, 900.0]);
    drag_tile_to(&mut w, "Rectangle", 3.0, 5.0);
    drag_tile_to(&mut w, "Rectangle", 6.0, 5.0);
    let ids = shape_ids(&w);
    assert_eq!(ids.len(), 2);
    run_command(&mut w, "edit.select", json!({"ids": ids}));
    w.rest();
    let on_shape = at(&w, 3.0, 5.0);
    right_click(&mut w, on_shape);
    click_row(&mut w, "menu.CanvasGroupMenu");
    assert!(w.state().element("menu.ObjectsGroup").is_some(), "the Group list is open");
    assert!(is_enabled(&w, "menu.ObjectsGroup"));
    click_row(&mut w, "menu.ObjectsGroup");
    assert_eq!(shape_ids(&w).len(), 1, "two rectangles became one group");
    assert_eq!(w.state().selection().len(), 1, "the group is selected");
    assert!(!ids.contains(&w.state().selection()[0]), "a new shape");
}

// ----: the short menu of a click on no shape ------------------------------------------------------------------------

/// The rows the census read on the menu of a click on no shape, in the census's order.
const CENSUS_EMPTY_PAGE_ROWS: [&str; 6] = ["CanvasCut", "CanvasCopy", "CanvasPaste", "CanvasPasteSpecial", "CanvasHyperlink", "CanvasAddComment"];

/// **DiaCraft's own row.** The Grid submenu stands before the census rows on the menu of a click on no shape. The reference menu has no Grid
/// entry; the owner ruled on 2026-12-12 that the submenu is an addition of ours and a deliberate difference from it.
const OUR_GRID_ROW: &str = "CanvasGridMenu";

/// The menu of a click on no shape is the census's six rows in the census's order, after the one row that is ours: the Grid submenu, whose
/// three items are the View tab's Show Grid and Snap to Grid and the Ruler & Grid dialog.
#[test]
fn the_empty_page_menu_holds_the_census_rows_in_order_after_our_grid_submenu() {
    let ids: Vec<&str> = EMPTY_CANVAS_MENU.iter().map(|c| c.id).collect();
    assert_eq!(ids.first(), Some(&OUR_GRID_ROW), "Grid is the one row that is ours, and it stands first: {ids:?}");
    assert_eq!(ids[1..], CENSUS_EMPTY_PAGE_ROWS, "the census's rows, none lost and none moved: {ids:?}");
    let grid = &EMPTY_CANVAS_MENU[0];
    assert_eq!((grid.label, grid.kind), ("Grid", Kind::Menu));
    let items: Vec<(&str, &str, Option<&str>)> = grid.items.iter().map(|c| (c.id, c.label, c.command)).collect();
    assert_eq!(
        items,
        [
            ("CanvasShowGrid", "Show Grid", Some("view.grid")),
            ("CanvasSnapToGrid", "Snap to Grid", Some("snap.set")),
            ("CanvasGridSettings", "Grid Settings...", Some("window.rulerGrid")),
        ]
    );
    // The captions follow: the census gives those of its own rows, and none of the four that are ours.
    assert!(EMPTY_CANVAS_MENU[1..].iter().all(|c| c.confirmed), "the census confirms the captions of its rows");
    grid.walk(&mut |c| assert!(!c.confirmed, "{}: `{}` is a caption of ours, which no source confirms", c.id, c.label));
}

/// Whether the row of a menu that reads `label` is ticked, as a screen reader is told it.
fn ticked(w: &Window, label: &str) -> Option<Toggled> {
    w.get_by_label(label).accesskit_node().toggled()
}

/// The two ticks of the Grid submenu say what the drawing has when the menu opens, each its own. A press on either is no undo step, as a press on the box of the View
/// tab is none: the history of the drawing holds edits.
#[test]
fn the_ticks_of_the_grid_submenu_are_the_drawings_own_and_a_press_is_no_undo_step() {
    for (shown, snaps) in [(true, false), (false, true)] {
        let mut w = edit_window([1280.0, 900.0]);
        run_command(&mut w, "view.grid", json!({ "on": shown }));
        run_command(&mut w, "snap.set", json!({ "grid": snaps }));
        for (label, row, was) in [("Show Grid", "menu.CanvasShowGrid", shown), ("Snap to Grid", "menu.CanvasSnapToGrid", snaps)] {
            for on in [was, !was] {
                let blank = at(&w, 3.0, 4.0);
                right_click(&mut w, blank);
                click_row(&mut w, "menu.CanvasGridMenu");
                assert_eq!(ticked(&w, label), Some(Toggled::from(on)), "{label}, with the grid shown: {shown}, and snapping to it: {snaps}");
                click_row(&mut w, row);
            }
        }
        assert_eq!(state(&w)["grid"], shown, "two presses bring it back");
        assert_eq!(w.state().session().history().unwrap().undo_len(), 0, "no press is an undo step");
    }
}

/// What a menu of a click on no shape shows, as the window draws it: the Grid row of ours first, then the census rows in order.
fn assert_census_rows_after_our_grid_row(w: &Window) {
    let names = open_names(w);
    let ids: Vec<&str> = names.iter().filter_map(|n| n.strip_prefix("menu.")).collect();
    assert_eq!(ids.first(), Some(&OUR_GRID_ROW), "the Grid submenu of ours stands first: {names:?}");
    assert_eq!(ids[1..], CENSUS_EMPTY_PAGE_ROWS, "the census's rows follow it in the census's order: {names:?}");
}

#[test]
fn the_blank_canvas_grid_menu_uses_the_existing_view_snap_and_page_settings() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "view.grid", json!({"on": true}));
    run_command(&mut w, "snap.set", json!({"snap": false, "grid": true}));
    assert_ne!(w.state().canvas_report().grid_lines, (0, 0), "the grid is drawn at the start");

    let open_grid = |w: &mut Window| {
        let blank = at(w, 3.0, 4.0);
        right_click(w, blank);
        click_row(w, "menu.CanvasGridMenu");
        for name in ["menu.CanvasShowGrid", "menu.CanvasSnapToGrid", "menu.CanvasGridSettings"] {
            assert!(is_enabled(w, name), "{name} is available without the View tab");
        }
    };
    open_grid(&mut w);
    click_row(&mut w, "menu.CanvasShowGrid");
    assert_eq!(state(&w)["grid"], false);
    assert_eq!(w.state().canvas_report().grid_lines, (0, 0));

    open_grid(&mut w);
    click_row(&mut w, "menu.CanvasShowGrid");
    assert_eq!(state(&w)["grid"], true);
    assert_ne!(w.state().canvas_report().grid_lines, (0, 0));

    open_grid(&mut w);
    click_row(&mut w, "menu.CanvasSnapToGrid");
    let snap = w.state_mut().execute("snap.settings", &json!({})).unwrap();
    assert_eq!(snap["grid"], false, "the menu turns off just Snap to Grid");
    assert_eq!(snap["snap"], false, "the master Snap switch is untouched");
    assert_eq!(state(&w)["grid"], true, "the grid stays visible");

    run_command(&mut w, "page.add", json!({"name": "Second"}));
    run_command(&mut w, "page.ruler_grid", json!({"page": 2, "grid_x": "fixed", "min_spacing_x": 0.5}));
    run_command(&mut w, "page.select", json!({"id": 2}));
    open_grid(&mut w);
    click_row(&mut w, "menu.CanvasGridSettings");
    let dialog = state(&w)["rulerGrid"].clone();
    assert_eq!(dialog["page"], 2, "the menu opens the settings of the page on view");
    assert_eq!(dialog["x"]["grid"], "fixed");
}

/// Pictures of the menu of a click on no shape, written to the folder `GRID_MENU_SHOTS` names: the menu with the Grid row first, and the Grid submenu
/// open, in a wide and in a narrow window. Not a test of anything.
#[test]
#[ignore = "writes pictures of the blank-canvas menu and its Grid submenu to GRID_MENU_SHOTS, for a person to look at"]
fn a_look_at_the_blank_canvas_menu_and_its_grid_submenu() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("GRID_MENU_SHOTS").expect("GRID_MENU_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    for (size, tag) in [([1280.0, 900.0], "wide"), ([640.0, 480.0], "narrow")] {
        let textures = Textures::default();
        let app = diacraft_ui_egui::DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None)
            .with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
        let mut w = crate::support::fast_window_with(app, size, textures.clone());
        w.rest();
        run_command(&mut w, "view.zoom", json!({"percent": 100}));
        run_command(&mut w, "view.grid", json!({"on": true}));
        run_command(&mut w, "snap.set", json!({"snap": true, "grid": true}));
        let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{tag}-{name}.png")), paint(w, &textures));
        let middle = drawing_area(&w).center();
        right_click(&mut w, middle);
        assert_census_rows_after_our_grid_row(&w);
        shot(&w, "menu");
        click_row(&mut w, "menu.CanvasGridMenu");
        shot(&w, "grid-submenu");
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// A right click on a blank area of a page with one rectangle, nothing selected, gives the short menu: Copy live, Cut greyed, no
/// Group row; a right click on the rectangle still shows Group.
#[test]
fn a_right_click_on_no_shape_opens_the_short_empty_page_menu() {
    let mut w = edit_window([1280.0, 900.0]);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    run_command(&mut w, "edit.select", json!({"ids": []}));
    w.rest();
    let blank = at(&w, 8.5, 2.5);
    right_click(&mut w, blank);
    assert_census_rows_after_our_grid_row(&w);
    assert!(is_enabled(&w, "menu.CanvasCopy"), "Copy is live: it takes the page's shapes");
    assert!(!is_enabled(&w, "menu.CanvasCut"), "Cut is greyed with nothing selected");
    assert!(!is_enabled(&w, "menu.CanvasPaste"), "Paste is greyed with an empty clipboard");
    assert!(!is_enabled(&w, "menu.CanvasPasteSpecial"), "Paste Special... is greyed");
    assert!(!is_enabled(&w, "menu.CanvasHyperlink"), "Hyperlink... needs one shape");
    assert!(is_enabled(&w, "menu.CanvasAddComment"), "Add Comment is live on the page");
    assert!(
        w.state().element("menu.CanvasGroupMenu").is_none() && w.state().element("menu.CanvasGroup").is_none(),
        "the short menu has no Group row"
    );
    assert!(w.state().element("menu.CanvasContainer").is_none(), "and no Container row");
    key(&mut w, Key::Escape, Modifiers::NONE);
    let on_shape = at(&w, 4.0, 5.0);
    right_click(&mut w, on_shape);
    assert!(w.state().element("menu.CanvasGroupMenu").is_some(), "the rectangle's menu still has Group");
    assert!(w.state().element("menu.CanvasGridMenu").is_none(), "Grid belongs to the blank drawing area's menu");
}

// ----: the ribbon's right-click menu --------------------------------------------------------------------------------

/// A right click on the ribbon's tab row and body opens its menu: the two rows that run work and the two that need a Quick Access Toolbar
/// that can change are greyed. Customize the Ribbon... opens the Options dialog on Customize Ribbon, and Collapse the Ribbon folds the ribbon
/// away to the tab row.
#[test]
fn a_right_click_on_the_ribbon_opens_its_menu_and_its_two_live_rows_work() {
    let mut w = edit_window([1280.0, 900.0]);
    // The tab row: a right click on Home opens the four rows in the order.
    let tab = w.state().element("tab.Home").expect("the Home tab is drawn").rect.center();
    right_click(&mut w, tab);
    let names = ["menu.RibbonAddToQuickAccess", "menu.RibbonCustomize", "menu.RibbonCollapse", "menu.RibbonHideQuickAccess"];
    for name in names {
        assert!(w.state().element(name).is_some(), "{name} is a row of the ribbon's menu");
    }
    let y = |w: &Window, name: &str| w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center().y;
    assert!(y(&w, names[0]) < y(&w, names[1]) && y(&w, names[1]) < y(&w, names[2]) && y(&w, names[2]) < y(&w, names[3]), "the rows are in order");
    assert!(!is_enabled(&w, "menu.RibbonAddToQuickAccess"), "Add to Quick Access Toolbar has no command yet, so it is greyed");
    assert!(is_enabled(&w, "menu.RibbonCustomize"), "Customize the Ribbon... works");
    assert!(is_enabled(&w, "menu.RibbonCollapse"), "Collapse the Ribbon works");
    assert!(!is_enabled(&w, "menu.RibbonHideQuickAccess"), "Hide Quick Access Toolbar has no command yet, so it is greyed");
    key(&mut w, Key::Escape, Modifiers::NONE);

    // The body: Customize the Ribbon... opens Options on Customize Ribbon.
    let caption = w.state().element("ribbon.Home.caption.GroupClipboard").expect("the Home tab's first group has its caption").rect.center();
    right_click(&mut w, caption);
    press(&mut w, "menu.RibbonCustomize");
    w.rest();
    assert_eq!(state(&w)["options"].as_str(), Some("Customize Ribbon"), "the Options dialog is open on Customize Ribbon");
    assert!(w.state().element("options.ok").is_some(), "and the dialog is drawn");
    run_command(&mut w, "window.options", json!({"close": true}));

    // A second right click, and Collapse the Ribbon folds the ribbon to the tab row.
    right_click(&mut w, caption);
    press(&mut w, "menu.RibbonCollapse");
    w.rest();
    assert_eq!(state(&w)["ribbonCollapsed"].as_bool(), Some(true), "the ribbon is folded");
    assert!(w.state().element("ribbon.Home.caption.GroupClipboard").is_none(), "the body is gone");
    assert!(w.state().element("tab.Home").is_some(), "the tab row stays");
}

// ----: the shape menu's connector rows when the selection holds a connector -----------------------------------------

/// The connector menu's four routing rows, in its order: what a shape menu ends with when the selection holds a connector and another shape.
const CONNECTOR_ROWS: [&str; 4] =
    ["ConnectorRightAngleConnector", "ConnectorStraightConnector", "ConnectorCurvedConnector", "ConnectorResetConnector"];

fn page_id(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().id
}

/// A rectangle dropped at `(x, y)` and a connector glued to it, running four inches to its right; both selected. → the two ids.
fn rectangle_with_a_connector(w: &mut Window, x: f64, y: f64) -> (u32, u32) {
    drag_tile_to(w, "Rectangle", x, y);
    let rectangle = shape_ids(w)[0];
    let page = page_id(w);
    let answer = w.state_mut().execute("connector.add", &json!({"from": {"id": rectangle}, "to": {"x": x + 4.0, "y": y}, "page": page})).unwrap();
    w.rest();
    let connector = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    run_command(w, "edit.select", json!({"ids": [rectangle, connector]}));
    w.rest();
    (rectangle, connector)
}

fn row_y(w: &Window, name: &str) -> f32 {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center().y
}

/// A rectangle with its glued connector selected, and a right click on the rectangle, gives the shape menu followed by Right-Angle
/// Connector, Straight Connector, Curved Connector and Reset Connector.
#[test]
fn v10_a_rectangle_and_its_glued_connector_end_the_shape_menu_with_the_four_connector_rows() {
    let mut w = edit_window([1280.0, 900.0]);
    let (rectangle, connector) = rectangle_with_a_connector(&mut w, 4.0, 5.0);
    assert_eq!(w.state().selection(), &[rectangle, connector], "the rectangle and its connector are selected");
    w.rest();
    let on_rectangle = at(&w, 4.0, 5.0);
    right_click(&mut w, on_rectangle);
    for name in ["menu.CanvasCut", "menu.CanvasGroupMenu", "menu.CanvasFormatShape", "menu.CanvasData"] {
        assert!(w.state().element(name).is_some(), "{name} is a row of the shape menu");
    }
    for name in CONNECTOR_ROWS {
        assert!(w.state().element(&format!("menu.{name}")).is_some(), "{name} follows the shape menu's rows");
    }
    let mut above = row_y(&w, "menu.CanvasData");
    for name in CONNECTOR_ROWS {
        let y = row_y(&w, &format!("menu.{name}"));
        assert!(y > above, "{name} is below the row above it: the shape menu ends with the connector rows");
        above = y;
    }
}

/// Two rectangles with no connector give none of the four; the shape menu is still the one shown.
#[test]
fn two_rectangles_with_no_connector_show_none_of_the_four_connector_rows() {
    let mut w = edit_window([1280.0, 900.0]);
    drag_tile_to(&mut w, "Rectangle", 3.0, 5.0);
    drag_tile_to(&mut w, "Rectangle", 6.0, 5.0);
    let ids = shape_ids(&w);
    assert_eq!(ids.len(), 2);
    run_command(&mut w, "edit.select", json!({"ids": ids}));
    w.rest();
    let on_shape = at(&w, 3.0, 5.0);
    right_click(&mut w, on_shape);
    assert!(w.state().element("menu.CanvasCut").is_some(), "the shape menu is shown");
    for name in CONNECTOR_ROWS {
        assert!(w.state().element(&format!("menu.{name}")).is_none(), "{name} needs a connector in the selection");
    }
}

// ----: Data before Format Shape ------------------------------------------------------------------------------------

/// Two selected rectangles and a right click on one put Data immediately before Format Shape, and the lane's menu has the same tail.
/// A selection that holds a connector and another shape still ends with the connector rows, after the shape menu's last row.
#[test]
fn v11_data_sits_immediately_before_format_shape_and_the_connector_rows_still_come_last() {
    let shape: Vec<&str> = CANVAS_MENU.iter().map(|c| c.id).collect();
    let data = shape.iter().position(|id| *id == "CanvasData").unwrap_or_else(|| panic!("CANVAS_MENU has no Data"));
    assert_eq!(shape.get(data + 1), Some(&"CanvasFormatShape"), "Data is immediately before Format Shape");
    let lane: Vec<&str> = LANE_MENU.iter().map(|c| c.id).collect();
    let data = lane.iter().position(|id| *id == "CanvasData").unwrap_or_else(|| panic!("LANE_MENU has no Data"));
    assert_eq!(lane.get(data + 1), Some(&"CanvasFormatShape"), "the lane's Data is immediately before Format Shape");

    let mut w = edit_window([1280.0, 900.0]);
    drag_tile_to(&mut w, "Rectangle", 3.0, 5.0);
    drag_tile_to(&mut w, "Rectangle", 6.0, 5.0);
    let ids = shape_ids(&w);
    assert_eq!(ids.len(), 2);
    run_command(&mut w, "edit.select", json!({"ids": ids}));
    w.rest();
    let on_shape = at(&w, 3.0, 5.0);
    right_click(&mut w, on_shape);
    assert!(w.state().element("menu.CanvasData").is_some(), "Data is a row of the shape menu");
    assert!(w.state().element("menu.CanvasFormatShape").is_some(), "Format Shape is a row of the shape menu");
    assert!(row_y(&w, "menu.CanvasData") < row_y(&w, "menu.CanvasFormatShape"), "Data is drawn above Format Shape");
    key(&mut w, Key::Escape, Modifiers::NONE);

    let mut w = edit_window([1280.0, 900.0]);
    let (rectangle, connector) = rectangle_with_a_connector(&mut w, 3.0, 5.0);
    assert_eq!(w.state().selection(), &[rectangle, connector], "the rectangle and its connector are selected");
    w.rest();
    let on_rectangle = at(&w, 3.0, 5.0);
    right_click(&mut w, on_rectangle);
    let mut above = row_y(&w, "menu.CanvasAltText");
    for name in CONNECTOR_ROWS {
        let y = row_y(&w, &format!("menu.{name}"));
        assert!(y > above, "{name} is below the shape menu's last row: the connector rows still come last");
        above = y;
    }
}

/// A connector alone still gives the connector menu, unchanged, and no shape row.
#[test]
fn a_connector_alone_still_gives_the_connector_menu_unchanged() {
    let mut w = edit_window([1280.0, 900.0]);
    let (_, connector) = rectangle_with_a_connector(&mut w, 4.0, 5.0);
    run_command(&mut w, "edit.select", json!({"ids": [connector]}));
    w.rest();
    let on_connector = at(&w, 6.0, 5.0);
    right_click(&mut w, on_connector);
    let drawn: Vec<&str> = CONNECTOR_MENU.iter().map(|c| c.id).filter(|id| w.state().element(&format!("menu.{id}")).is_some()).collect();
    let want: Vec<&str> = CONNECTOR_MENU.iter().map(|c| c.id).collect();
    assert_eq!(drawn, want, "the connector menu, row for row");
    for name in ["menu.CanvasCut", "menu.CanvasFormatShape", "menu.CanvasData"] {
        assert!(w.state().element(name).is_none(), "{name} is no row of the connector's menu");
    }
}

// ---- Shift+F10 and the Menu key on the drawing ------------------------------------------------------

fn shift_f10(w: &mut Window) {
    key(w, Key::F10, Modifiers::SHIFT);
}

/// The rows of the open menu, top to bottom: each row's name and whether it is live.
fn open_rows(w: &Window) -> Vec<(String, bool)> {
    elements_named(w, "menu.").into_iter().map(|(name, _, enabled)| (name, enabled)).collect()
}

fn open_names(w: &Window) -> Vec<String> {
    open_rows(w).into_iter().map(|(name, _)| name).collect()
}

/// The box that holds every row of the open menu.
fn menu_rect(w: &Window) -> Rect {
    let rows = elements_named(w, "menu.");
    rows.iter().map(|(_, rect, _)| *rect).reduce(Rect::union).unwrap_or_else(|| panic!("no menu is open"))
}

/// The menu stands at `anchor`: its left edge is by it, and its top is by it (it opens below the point) or its bottom is (it opens above when there is no room below).
fn assert_menu_at(w: &Window, anchor: Pos2, what: &str) {
    let menu = menu_rect(w);
    assert!((menu.left() - anchor.x).abs() <= 20.0, "{what}: the menu {menu:?} starts by {anchor:?}");
    assert!((menu.top() - anchor.y).abs() <= 20.0 || (menu.bottom() - anchor.y).abs() <= 20.0, "{what}: the menu {menu:?} hangs from {anchor:?}");
}

/// A window with one rectangle centred at (x, y) of the page, selected. → the window, the rectangle's `ID` and the middle of its box on the screen.
fn selected_rectangle(x: f64, y: f64) -> (Window, u32, Pos2) {
    let mut w = edit_window([1280.0, 900.0]);
    let id = legacy_drop(&mut w, "rectangle", x, y);
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    w.rest();
    let (left, bottom, width, height) = frame_of(&w, id);
    let middle = at(&w, left + width / 2.0, bottom + height / 2.0);
    (w, id, middle)
}

/// The drawing area as the window drew it.
fn drawing_area(w: &Window) -> Rect {
    w.state().element("canvas").unwrap_or_else(|| panic!("the drawing area is not drawn")).rect
}

/// Shift+F10 with the keyboard on the drawing opens the menu a right click on the shape selected opens, row for row and state for state, at the middle of the shape's box.
#[test]
fn shift_f10_opens_the_menu_a_right_click_on_the_selected_shape_opens_at_the_middle_of_its_box() {
    let (mut w, _id, middle) = selected_rectangle(4.0, 6.0);
    right_click(&mut w, middle);
    let by_pointer = open_rows(&w);
    for name in ["menu.CanvasCut", "menu.CanvasFormatShape"] {
        assert!(by_pointer.iter().any(|(n, _)| n == name), "{name} in {by_pointer:?}");
    }
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(open_rows(&w).is_empty(), "Escape closes the right click's menu");

    shift_f10(&mut w);
    assert_eq!(open_rows(&w), by_pointer, "the keyboard opens the same menu");
    assert_menu_at(&w, middle, "the rectangle");
}

/// Escape closes the menu Shift+F10 opened and gives the keyboard back to the drawing: the shape is still selected and an arrow key nudges it.
#[test]
fn escape_closes_the_keyboard_menu_and_gives_the_keyboard_back_to_the_drawing() {
    let (mut w, id, _) = selected_rectangle(4.0, 6.0);
    shift_f10(&mut w);
    assert!(w.state().element("menu.CanvasCut").is_some(), "the menu is open");
    let before = frame_of(&w, id);
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    assert_eq!(frame_of(&w, id), before, "the keys are the menu's while it is open");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(open_rows(&w).is_empty(), "Escape closes it");
    assert_eq!(w.state().selection(), [id], "and the shape stays selected");
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    assert!(frame_of(&w, id).0 > before.0, "the drawing has the keyboard again: the arrow nudges the shape");
}

/// The Menu key (the one beside the right Ctrl) does what Shift+F10 does.
#[test]
fn the_menu_key_opens_the_same_menu_in_the_same_place_as_shift_f10() {
    let (mut w, _, _) = selected_rectangle(4.0, 6.0);
    shift_f10(&mut w);
    let (rows, rect) = (open_rows(&w), menu_rect(&w));
    key(&mut w, Key::Escape, Modifiers::NONE);
    key(&mut w, Key::Menu, Modifiers::NONE);
    assert_eq!(open_rows(&w), rows);
    assert_eq!(menu_rect(&w), rect);
}

/// A lane's menu holds its two Insert rows after the clipboard rows, in a group of their own between two dividers.
#[test]
fn the_lane_menus_two_insert_rows_stand_after_paste_in_a_group_of_their_own() {
    let ids: Vec<&str> = LANE_MENU.iter().map(|c| c.id).collect();
    let at = |id: &str| ids.iter().position(|c| *c == id).unwrap_or_else(|| panic!("LANE_MENU has no {id}: {ids:?}"));
    let (paste, before, after) = (at("CanvasPaste"), at("CanvasSwimlaneBefore"), at("CanvasSwimlaneAfter"));
    assert!(paste < before, "the Insert rows come after Paste: {ids:?}");
    assert_eq!(after, before + 1, "the two Insert rows stand together: {ids:?}");
    let top = before.checked_sub(1).unwrap_or_else(|| panic!("no divider before the Insert rows: {ids:?}"));
    assert_eq!(LANE_MENU[top].id, "CanvasSwimlaneDivideBefore", "a divider before them: {ids:?}");
    assert_eq!(LANE_MENU.get(after + 1).map(|c| c.id), Some("CanvasSwimlaneDivideAfter"), "a divider after them: {ids:?}");
    assert!(after + 1 < at("CanvasGroupMenu"), "the group ends before Group: {ids:?}");
    assert!(!PHASE_MENU.iter().any(|c| c.id.starts_with("CanvasSwimlaneDivide")), "a phase's menu has no dividers of its own");
}

/// With nothing selected, Shift+F10 opens the empty page's menu where the paper was last pressed, 22 logical pixels lower.
#[test]
fn shift_f10_with_nothing_selected_opens_at_the_last_press_on_the_paper_22_pixels_lower() {
    let mut w = edit_window([1280.0, 900.0]);
    legacy_drop(&mut w, "rectangle", 2.0, 6.0);
    run_command(&mut w, "edit.select", json!({"ids": []}));
    w.rest();
    let pressed = at(&w, 8.0, 3.0);
    click_at(&mut w, 8.0, 3.0);
    assert!(w.state().selection().is_empty(), "the press on the paper left nothing selected");
    shift_f10(&mut w);
    assert!(w.state().element("menu.CanvasCut").is_some(), "the empty page's menu is open");
    assert_menu_at(&w, pressed + egui::vec2(0.0, 22.0), "the last press on the paper");
}

/// With nothing selected the keys open the empty page's short menu, in the middle of the drawing window when nothing was pressed on the paper yet, and Paste puts the shapes copied there.
#[test]
fn shift_f10_with_nothing_selected_opens_the_empty_page_menu_in_the_middle_of_the_drawing_window() {
    let (mut w, id, _) = selected_rectangle(2.0, 6.0);
    run_command(&mut w, "clipboard.copy", json!({}));
    run_command(&mut w, "edit.select", json!({"ids": []}));
    w.rest();
    shift_f10(&mut w);
    assert_census_rows_after_our_grid_row(&w);
    let middle = drawing_area(&w).center();
    assert_menu_at(&w, middle, "the page");
    click_row(&mut w, "menu.CanvasPaste");
    let pasted = *shape_ids(&w).iter().find(|other| **other != id).unwrap_or_else(|| panic!("nothing was pasted"));
    let (left, bottom, width, height) = frame_of(&w, pasted);
    let landed = at(&w, left + width / 2.0, bottom + height / 2.0);
    assert!(landed.distance(middle) < 8.0, "Paste puts the copy where the menu was: {landed:?} by {middle:?}");
}

/// With several shapes selected the menu is the first one's, at its middle, and its Edit Text opens that shape's text.
#[test]
fn shift_f10_with_two_shapes_selected_opens_the_menu_of_the_first_one_selected() {
    let mut w = edit_window([1280.0, 900.0]);
    let first = legacy_drop(&mut w, "ellipse", 7.0, 3.0);
    let second = legacy_drop(&mut w, "rectangle", 3.0, 6.0);
    run_command(&mut w, "edit.select", json!({"ids": [first, second]}));
    w.rest();
    assert_eq!(w.state().selection(), [first, second]);
    let (left, bottom, width, height) = frame_of(&w, first);
    let middle = at(&w, left + width / 2.0, bottom + height / 2.0);
    shift_f10(&mut w);
    assert_menu_at(&w, middle, "the first shape selected");
    click_row(&mut w, "menu.CanvasEditText");
    assert_eq!(w.state().edited_text_shape(), Some(first), "the menu is the first shape's");
}

/// The menu stays inside the window, by the drawing's lower right corner and for a shape that is scrolled off the screen.
#[test]
fn the_keyboard_menu_stays_inside_the_window_by_a_corner_and_for_a_shape_off_the_screen() {
    let mut w = edit_window([1280.0, 900.0]);
    let corner = drawing_area(&w).max - egui::vec2(6.0, 6.0);
    let (x, y) = w.state().page_point_at(corner).unwrap_or_else(|| panic!("the page is not drawn"));
    let by_corner = legacy_drop(&mut w, "rectangle", x, y);
    let far_away = legacy_drop(&mut w, "rectangle", 60.0, 40.0);
    let window = Rect::from_min_size(Pos2::ZERO, egui::vec2(1280.0, 900.0));
    for (what, id) in [("by the corner", by_corner), ("off the screen", far_away)] {
        run_command(&mut w, "edit.select", json!({"ids": [id]}));
        w.rest();
        shift_f10(&mut w);
        assert!(w.state().element("menu.CanvasFormatShape").is_some(), "{what}: the shape's menu is open");
        let menu = menu_rect(&w);
        assert!(window.contains_rect(menu), "{what}: {menu:?} is inside {window:?}");
        key(&mut w, Key::Escape, Modifiers::NONE);
    }
}

/// The keys are the drawing's only: with a text box open, or a dialog over the window, Shift+F10 opens no menu.
#[test]
fn shift_f10_opens_no_menu_while_a_text_box_or_a_dialog_has_the_keyboard() {
    let (mut w, id, _) = selected_rectangle(4.0, 6.0);
    key(&mut w, Key::F2, Modifiers::NONE);
    assert_eq!(w.state().edited_text_shape(), Some(id));
    shift_f10(&mut w);
    assert!(open_rows(&w).is_empty(), "the text box has the keyboard");
    assert_eq!(w.state().edited_text_shape(), Some(id), "and it is still open");
    key(&mut w, Key::Escape, Modifiers::NONE);
    run_command(&mut w, "window.zoomDialog", json!({}));
    w.rest();
    shift_f10(&mut w);
    assert!(open_rows(&w).is_empty(), "the Zoom dialog has the keyboard");
}

/// The keyboard's place is the keyboard's alone: the right click after it opens its menu at the pointer.
#[test]
fn a_right_click_after_shift_f10_opens_the_menu_at_the_pointer() {
    let (mut w, _, _) = selected_rectangle(4.0, 6.0);
    shift_f10(&mut w);
    key(&mut w, Key::Escape, Modifiers::NONE);
    run_command(&mut w, "edit.select", json!({"ids": []}));
    w.rest();
    let blank = at(&w, 8.0, 3.0);
    right_click(&mut w, blank);
    assert_menu_at(&w, blank, "the right click");
}

/// A lane selected and Shift+F10 gives the lane's menu, its own two rows after the clipboard rows; a phase gives its menu with no Insert row; the Swimlane List gives the ordinary rows, with no Insert row and
/// no Swimlane submenu.
#[test]
fn v12_shift_f10_gives_a_lane_and_a_phase_their_menus_and_the_swimlane_list_the_ordinary_one() {
    let mut w = edit_window([1400.0, 900.0]);
    let made =
        w.state_mut().execute("swimlane.create", &json!({"x": 1.0, "y": 8.0, "length": 6.0, "thickness": 1.5, "lanes": 2, "phases": 2})).unwrap();
    let info = w.state_mut().execute("swimlane.info", &json!({})).unwrap();
    let id_of = |v: &Value| u32::try_from(v.as_u64().unwrap()).unwrap();
    let (lane, phase, list) = (id_of(&made["lanes"][0]), id_of(&made["phases"][0]), id_of(&info["structures"][0]["lane_list"]));
    let menu_of = |w: &mut Window, id: u32| {
        run_command(w, "edit.select", json!({"ids": [id]}));
        w.rest();
        shift_f10(w);
        let names = open_names(w);
        key(w, Key::Escape, Modifiers::NONE);
        names
    };
    let lanes_menu = menu_of(&mut w, lane);
    let at = |name: &str| lanes_menu.iter().position(|n| n == name).unwrap_or_else(|| panic!("{name} in {lanes_menu:?}"));
    let (paste, before, after) = (at("menu.CanvasPaste"), at("menu.CanvasSwimlaneBefore"), at("menu.CanvasSwimlaneAfter"));
    assert!(paste < before, "the Insert rows come after Paste: {lanes_menu:?}");
    assert_eq!(after, before + 1, "{lanes_menu:?}");
    assert_eq!(lanes_menu[before - 1], "menu.CanvasSwimlaneDivideBefore", "a divider before them: {lanes_menu:?}");
    assert_eq!(lanes_menu[after + 1], "menu.CanvasSwimlaneDivideAfter", "a divider after them: {lanes_menu:?}");
    assert!(lanes_menu.iter().any(|n| n == "menu.CanvasSwimlane"), "DiaCraft's own Swimlane submenu: {lanes_menu:?}");
    let phases_menu = menu_of(&mut w, phase);
    assert!(phases_menu.iter().any(|n| n == "menu.CanvasSwimlane"), "DiaCraft's own Swimlane submenu: {phases_menu:?}");
    assert!(!phases_menu.iter().any(|n| n.starts_with("menu.CanvasSwimlaneBefore") || n.starts_with("menu.CanvasSwimlaneAfter")), "{phases_menu:?}");
    let lists_menu = menu_of(&mut w, list);
    assert!(lists_menu.iter().any(|n| n == "menu.CanvasFormatShape"), "{lists_menu:?}");
    assert!(!lists_menu.iter().any(|n| n.starts_with("menu.CanvasSwimlane")), "no Insert row and no submenu: {lists_menu:?}");
}
