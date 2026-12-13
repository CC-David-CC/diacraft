//! In the window: the Cross-Functional Flowchart tab shows while the page on view has swimlanes (after Help, before Container Format) and goes when it has none, its controls send the
//! engine's commands (Swimlane, Separator, Orientation, Move Earlier and Later, Rotate Lane Label), a right click on a lane has its two Insert rows and DiaCraft's own Swimlane row, and the
//! window state tells what the tab knows. The pointer is given to egui as a person's would be; what is checked is the drawing the commands changed and what the window showed.

use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::{Value as Json, json};

use crate::editing::edit_window;
use crate::support::{Rest, Window, elements_named, press, run_command};

const TAB: &str = "Cross-Functional Flowchart";

fn tabs(w: &Window) -> Vec<String> {
    diacraft_ui_egui::ribbon::spec::tab_names(w.state().tab_context()).iter().map(|s| (*s).to_owned()).collect()
}

fn enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

fn select(w: &mut Window, ids: &[u32]) {
    run_command(w, "edit.select", json!({"ids": ids}));
}

/// Makes the window draw a frame after the session was changed behind its back, so that it reads the page again.
fn settled(w: &mut Window) {
    select(w, &[]);
    w.rest();
}

fn info(w: &mut Window) -> Json {
    w.state_mut().execute("swimlane.info", &json!({})).unwrap()["structures"][0].clone()
}

fn lane_ids(w: &mut Window) -> Vec<u32> {
    info(w)["lanes"].as_array().unwrap().iter().map(|l| l["id"].as_u64().unwrap() as u32).collect()
}

/// A window with a structure of two lanes and two phases. → the window and the answer of `swimlane.create`.
fn with_lanes() -> (Window, Json) {
    let mut w = edit_window([1400.0, 900.0]);
    let made =
        w.state_mut().execute("swimlane.create", &json!({"x": 1.0, "y": 8.0, "length": 6.0, "thickness": 1.5, "lanes": 2, "phases": 2})).unwrap();
    // The window reads the structure when the ribbon is drawn.
    settled(&mut w);
    (w, made)
}

fn ids(v: &Json) -> Vec<u32> {
    v.as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as u32).collect()
}

#[test]
fn the_tab_shows_while_the_page_has_swimlanes_after_help_and_goes_when_it_has_none() {
    let mut w = edit_window([1400.0, 900.0]);
    assert!(!tabs(&w).iter().any(|t| t == TAB), "a page with no lanes has no tab: {:?}", tabs(&w));
    let made = w.state_mut().execute("swimlane.create", &json!({"x": 1.0, "y": 8.0, "lanes": 2, "phases": 1})).unwrap();
    settled(&mut w);
    let names = tabs(&w);
    assert_eq!(names.last().map(String::as_str), Some(TAB), "the template's tab is at the right end of the row: {names:?}");
    assert!(names.iter().position(|t| t == "Help") < names.iter().position(|t| t == TAB));
    // With a lane selected, Container Format does not show (the lane holds `User.msvSDContainerNoRibbon` TRUE); with a container of ours selected, it comes after the template's tab
    // (a template tab, then Container Format).
    let lanes = ids(&made["lanes"]);
    select(&mut w, &[lanes[0]]);
    w.rest();
    assert_eq!(tabs(&w).last().map(String::as_str), Some(TAB), "a lane brings no Container Format tab: {:?}", tabs(&w));
    let plain = w.state_mut().execute("container.add", &json!({"x": 12.0, "y": 2.0})).unwrap()["id"].as_u64().unwrap() as u32;
    select(&mut w, &[plain]);
    w.rest();
    let names = tabs(&w);
    assert_eq!(names[names.len() - 2..], [TAB.to_owned(), "Container Format".to_owned()], "{names:?}");
    // One undo takes the container back and one the structure, and the tab goes.
    select(&mut w, &[]);
    run_command(&mut w, "edit.undo", json!({}));
    run_command(&mut w, "edit.undo", json!({}));
    settled(&mut w);
    assert!(!tabs(&w).iter().any(|t| t == TAB));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_swimlane_button_inserts_a_lane_after_the_lane_selected_and_selects_it() {
    let (mut w, made) = with_lanes();
    let lanes = ids(&made["lanes"]);
    select(&mut w, &[lanes[0]]);
    run_command(&mut w, "window.tab", json!({"tab": TAB}));
    w.rest();
    assert!(enabled(&w, &format!("ribbon.{TAB}.InsertSwimlane")), "Swimlane is live");
    press(&mut w, &format!("ribbon.{TAB}.InsertSwimlane"));
    w.rest();
    let now = lane_ids(&mut w);
    assert_eq!(now.len(), 3);
    assert_eq!(now[0], lanes[0]);
    assert_eq!(now[2], lanes[1], "the new lane went after the lane that was selected: {now:?}");
    let state = w.state().window_state();
    assert_eq!(state["selection"], json!([now[1]]), "the new lane is selected");
    assert_eq!(state["swimlane"]["present"], true);
    assert_eq!(state["swimlane"]["selected"][0]["role"], "lane");
    // The command of the window says it in words when there are no swimlanes.
    let mut plain = edit_window([1400.0, 900.0]);
    let e = plain.state_mut().execute("window.swimlaneDo", &json!({"op": "insert"})).unwrap_err();
    assert!(e.to_string().contains("no swimlanes"), "{e}");
}

#[test]
fn the_swimlane_menu_inserts_before_and_the_separator_button_splits_the_phase_selected() {
    let (mut w, made) = with_lanes();
    let (lanes, phases) = (ids(&made["lanes"]), ids(&made["phases"]));
    select(&mut w, &[lanes[1]]);
    run_command(&mut w, "window.tab", json!({"tab": TAB}));
    w.rest();
    run_command(&mut w, "window.swimlaneDo", json!({"op": "insert", "value": "before"}));
    let now = lane_ids(&mut w);
    assert_eq!(now[0], lanes[0]);
    assert_eq!(now[2], lanes[1], "before the lane selected: {now:?}");
    select(&mut w, &[phases[0]]);
    w.rest();
    press(&mut w, &format!("ribbon.{TAB}.InsertSeparator"));
    w.rest();
    assert_eq!(info(&mut w)["phases"].as_array().unwrap().len(), 3);
    // A value that is neither is refused in words.
    let e = w.state_mut().execute("window.swimlaneDo", &json!({"op": "insert", "value": "beside"})).unwrap_err();
    assert!(e.to_string().contains("before or after"), "{e}");
}

#[test]
fn rotate_lane_label_turns_the_labels_of_the_lanes_selected_or_of_all_when_none_is() {
    let (mut w, made) = with_lanes();
    let lanes = ids(&made["lanes"]);
    run_command(&mut w, "window.tab", json!({"tab": TAB}));
    select(&mut w, &[lanes[0]]);
    w.rest();
    press(&mut w, &format!("ribbon.{TAB}.RotateLaneLabel"));
    w.rest();
    let st = info(&mut w);
    assert_eq!((st["lanes"][0]["heading"].as_str(), st["lanes"][1]["heading"].as_str()), (Some("top"), Some("left")));
    // With nothing selected, every lane of the page's structure.
    select(&mut w, &[]);
    w.rest();
    run_command(&mut w, "window.swimlaneDo", json!({"op": "rotate_label"}));
    let st = info(&mut w);
    assert_eq!((st["lanes"][0]["heading"].as_str(), st["lanes"][1]["heading"].as_str()), (Some("left"), Some("top")));
}

#[test]
fn the_orientation_menu_turns_the_structure_and_marks_the_one_it_has_and_move_later_moves_the_lane() {
    let (mut w, made) = with_lanes();
    let lanes = ids(&made["lanes"]);
    run_command(&mut w, "window.tab", json!({"tab": TAB}));
    w.rest();
    run_command(&mut w, "window.swimlaneDo", json!({"op": "orientation", "value": "vertical"}));
    w.rest();
    assert_eq!(info(&mut w)["orientation"], "vertical");
    assert_eq!(w.state().window_state()["swimlane"]["orientation"], "vertical");
    select(&mut w, &[lanes[0]]);
    w.rest();
    press(&mut w, &format!("ribbon.{TAB}.SwimlaneLater"));
    w.rest();
    assert_eq!(lane_ids(&mut w), [lanes[1], lanes[0]], "the lane selected is one place on");
    run_command(&mut w, "window.swimlaneDo", json!({"op": "earlier"}));
    assert_eq!(lane_ids(&mut w), [lanes[0], lanes[1]]);
    let e = w.state_mut().execute("window.swimlaneDo", &json!({"op": "orientation"})).unwrap_err();
    assert!(e.to_string().contains("needs a `value`"), "{e}");
}

// Census F43: the tab's Arrange group holds Direction after Orientation, a menu of Left to Right and Right to Left, both
// enabled, with the way the structure runs marked; Right to Left mirrors the structure in one undo step, "Change Direction".
#[test]
fn the_direction_menu_marks_the_way_the_flowchart_runs_and_right_to_left_mirrors_it_in_one_step() {
    let tab = diacraft_ui_egui::ribbon::spec::tab_by_label(TAB).expect("the tab is in the tables");
    let arrange = tab.groups.iter().find(|g| g.id == "GroupSwimlaneArrange").expect("the Arrange group");
    let ids_there: Vec<&str> = arrange.top_level().iter().map(|c| c.id).take(3).collect();
    assert_eq!(ids_there, ["SwimlaneOrientation", "SwimlaneDirection", "ContainerMargins"]);

    let (mut w, made) = with_lanes();
    let frame = info(&mut w)["frame"].as_u64().expect("a frame") as u32;
    let lanes = ids(&made["lanes"]);
    select(&mut w, &[frame]);
    run_command(&mut w, "window.tab", json!({"tab": TAB}));
    w.rest();
    let marked = |w: &Window| -> Vec<&'static str> {
        ["Left to Right", "Right to Left"]
            .into_iter()
            .filter(|label| w.get_by_label(label).accesskit_node().toggled() == Some(egui::accesskit::Toggled::True))
            .collect()
    };
    press(&mut w, &format!("ribbon.{TAB}.SwimlaneDirection"));
    w.rest();
    assert!(enabled(&w, "menu.SwimlaneLeftToRight") && enabled(&w, "menu.SwimlaneRightToLeft"), "both rows are live");
    assert_eq!(marked(&w), ["Left to Right"]);
    let steps = undo_steps(&w);
    press(&mut w, "menu.SwimlaneRightToLeft");
    w.rest();
    assert_eq!(undo_steps(&w), steps + 1, "one step");
    assert_eq!(w.state().session().history().and_then(|h| h.next_undo_label().map(str::to_owned)).as_deref(), Some("Change Direction"));
    let st = info(&mut w);
    assert_eq!(st["direction"], "right_to_left");
    assert_eq!(st["lanes"][0]["heading"], "right", "the lane titles are at the right");
    assert_eq!(w.state().window_state()["swimlane"]["direction"], "right_to_left");
    // The menu marks the way it runs now, with a lane selected too, and choosing it makes no step.
    select(&mut w, &[lanes[1]]);
    w.rest();
    press(&mut w, &format!("ribbon.{TAB}.SwimlaneDirection"));
    w.rest();
    assert_eq!(marked(&w), ["Right to Left"]);
    press(&mut w, "menu.SwimlaneRightToLeft");
    w.rest();
    assert_eq!(undo_steps(&w), steps + 1, "the way it runs already makes no step");
    run_command(&mut w, "edit.undo", json!({}));
    w.rest();
    assert_eq!(info(&mut w)["direction"], "left_to_right", "one undo gives it back");
    // The window command says it in words when it has no value.
    let e = w.state_mut().execute("window.swimlaneDo", &json!({"op": "direction"})).unwrap_err();
    assert!(e.to_string().contains("needs a `value`"), "{e}");
    assert_eq!(w.state().ui_panics(), 0);
}

// Census answer: with a pool's frame selected the tab shows and Direction is enabled, Left to Right marked; Right to Left moves the pool's name strip to the right edge in
// one undo step, "Change Direction", and one Undo puts it back.
#[test]
fn the_direction_menu_is_live_for_a_pool_and_right_to_left_moves_its_name_strip_in_one_step() {
    let mut w = edit_window([1400.0, 900.0]);
    w.state_mut().execute("shape.drop", &json!({"master": "bpmn.pool", "page": 1, "x": 4.0, "y": 5.0})).unwrap();
    w.state_mut().execute("swimlane.insert", &json!({})).unwrap();
    settled(&mut w);
    let st = info(&mut w);
    let frame = st["frame"].as_u64().expect("a frame") as u32;
    let lane_boxes: Vec<Json> = st["lanes"].as_array().unwrap().iter().map(|l| l["rect"].clone()).collect();
    let frame_was = st["rect"].clone();
    select(&mut w, &[frame]);
    run_command(&mut w, "window.tab", json!({"tab": TAB}));
    w.rest();
    assert!(tabs(&w).iter().any(|t| t == TAB), "the pool brings the tab: {:?}", tabs(&w));
    let marked = |w: &Window| -> Vec<&'static str> {
        ["Left to Right", "Right to Left"]
            .into_iter()
            .filter(|label| w.get_by_label(label).accesskit_node().toggled() == Some(egui::accesskit::Toggled::True))
            .collect()
    };
    press(&mut w, &format!("ribbon.{TAB}.SwimlaneDirection"));
    w.rest();
    assert!(enabled(&w, "menu.SwimlaneLeftToRight") && enabled(&w, "menu.SwimlaneRightToLeft"), "both rows are live on a pool");
    assert_eq!(marked(&w), ["Left to Right"]);
    let steps = undo_steps(&w);
    press(&mut w, "menu.SwimlaneRightToLeft");
    w.rest();
    assert_eq!(undo_steps(&w), steps + 1, "one step");
    assert_eq!(w.state().session().history().and_then(|h| h.next_undo_label().map(str::to_owned)).as_deref(), Some("Change Direction"));
    let st = info(&mut w);
    assert_eq!(st["direction"], "right_to_left");
    assert_eq!(w.state().window_state()["swimlane"]["direction"], "right_to_left");
    let width = |r: &Json| r[2].as_f64().unwrap() - r[0].as_f64().unwrap();
    assert!((width(&st["rect"]) - width(&frame_was)).abs() < 1.0e-6, "the frame keeps its width");
    assert!(
        st["rect"][0].as_f64().unwrap() > frame_was[0].as_f64().unwrap() + 0.29,
        "the frame moved right by the strip: {:?} {:?}",
        st["rect"],
        frame_was
    );
    for (lane, was) in st["lanes"].as_array().unwrap().iter().zip(&lane_boxes) {
        for n in 0..4 {
            assert!(
                (lane["rect"][n].as_f64().unwrap() - was[n].as_f64().unwrap()).abs() < 1.0e-6,
                "a lane keeps its place and size: {:?} {was:?}",
                lane["rect"]
            );
        }
    }
    run_command(&mut w, "edit.undo", json!({}));
    w.rest();
    let st = info(&mut w);
    assert_eq!(st["direction"], "left_to_right", "one undo gives it back");
    assert_eq!(st["rect"], frame_was);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_lane_right_click_rows_name_the_master_in_quotes_while_the_tab_menu_keeps_its_words() {
    let lane_menu = diacraft_ui_egui::ribbon::spec::LANE_MENU;
    let inserts: Vec<(&str, &str)> =
        lane_menu.iter().filter(|c| matches!(c.id, "CanvasSwimlaneBefore" | "CanvasSwimlaneAfter")).map(|c| (c.id, c.label)).collect();
    assert_eq!(
        inserts,
        [("CanvasSwimlaneBefore", "Insert 'Swimlane' Before"), ("CanvasSwimlaneAfter", "Insert 'Swimlane' After"),],
        "M11: the master's name in straight single quotes, as rows of their own after the clipboard rows"
    );
    let tab = diacraft_ui_egui::ribbon::spec::tab_by_label(TAB).expect("the tab is in the tables");
    let insert = tab.groups.iter().flat_map(|g| g.top_level()).find(|c| c.id == "InsertSwimlane").expect("the tab's Swimlane button");
    assert_eq!(
        insert.items.iter().map(|c| c.label).collect::<Vec<_>>(),
        ["Insert Swimlane Before", "Insert Swimlane After"],
        "the tab's Swimlane button menu keeps the window's own words"
    );
}

#[test]
fn a_right_click_on_a_lane_has_the_swimlane_row_and_on_other_shapes_it_does_not() {
    let (mut w, made) = with_lanes();
    let lanes = ids(&made["lanes"]);
    select(&mut w, &[lanes[0]]);
    w.rest();
    for menu in [diacraft_ui_egui::ribbon::spec::LANE_MENU, diacraft_ui_egui::ribbon::spec::PHASE_MENU] {
        assert!(menu.iter().any(|c| c.id == "CanvasSwimlane"));
    }
    assert!(!diacraft_ui_egui::ribbon::spec::CANVAS_MENU.iter().any(|c| c.id == "CanvasSwimlane"));
    assert_eq!(w.state().window_state()["swimlane"]["selected"][0]["id"], lanes[0]);
}

// The tab's Arrange group holds Margins, a menu of the page's nine lengths, which sets the margin of the containers selected.
#[test]
fn the_margins_menu_of_the_tab_sets_the_frames_margin_to_the_length_chosen() {
    let (mut w, _made) = with_lanes();
    let frame = info(&mut w)["frame"].as_u64().expect("a frame") as u32;
    select(&mut w, &[frame]);
    run_command(&mut w, "window.tab", json!({"tab": TAB}));
    w.rest();
    press(&mut w, &format!("ribbon.{TAB}.ContainerMargins"));
    w.rest();
    let rows = elements_named(&w, "menu.ContainerMargin");
    assert_eq!(rows.len(), 9, "the US drawing's nine inch lengths: {rows:?}");
    for label in ["0 in", "0.0625 in", "0.125 in", "0.1875 in", "0.25 in", "0.375 in", "0.5 in", "0.75 in", "1 in"] {
        w.get_by_label(label);
    }
    press(&mut w, "menu.ContainerMargin6");
    w.rest();
    let margin = w.state_mut().execute("container.info", &json!({"ids": [frame]})).unwrap()["containers"][0]["margin"].as_f64().expect("a margin");
    assert!((margin - 0.375).abs() < 1.0e-6, "0.375 in is set on the frame: {margin}");
    press(&mut w, &format!("ribbon.{TAB}.ContainerMargins"));
    w.rest();
    assert_eq!(w.get_by_label("0.375 in").accesskit_node().toggled(), Some(egui::accesskit::Toggled::True), "the length the frame has is marked");
}

/// The number shape `id`'s `User` row `row` holds, in drawing units (paper inches on the default scale).
fn user_number(w: &Window, id: u32, row: &str) -> f64 {
    use diacraft_engine::doc::{CellAddr, Owner, Resolver, RowKey, SheetRef};
    let doc = w.state().session().document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let addr = CellAddr::in_row("User", None, RowKey::name(row), "Value");
    let found = Resolver::new(doc).resolve(&SheetRef::Shape(at), &addr).unwrap_or_else(|| panic!("shape {id} has no User.{row}"));
    found.value.cell.unwrap().value.as_ref().unwrap().text().parse::<f64>().unwrap()
}

/// The number shape `id`'s `User` row `row` holds on page `page`, in drawing units (paper inches on the default scale).
fn user_number_on(w: &Window, page: u32, id: u32, row: &str) -> f64 {
    use diacraft_engine::doc::{CellAddr, Owner, Resolver, RowKey, SheetRef};
    let doc = w.state().session().document().unwrap();
    let at = doc.find_shape(Owner::Page(page), id).unwrap();
    let addr = CellAddr::in_row("User", None, RowKey::name(row), "Value");
    let found = Resolver::new(doc).resolve(&SheetRef::Shape(at), &addr).unwrap_or_else(|| panic!("shape {id} has no User.{row}"));
    found.value.cell.unwrap().value.as_ref().unwrap().text().parse::<f64>().unwrap()
}

/// The labels of the Margins menu's rows that are marked.
fn marked_margins(w: &Window) -> Vec<&'static str> {
    ["0 in", "0.0625 in", "0.125 in", "0.1875 in", "0.25 in", "0.375 in", "0.5 in", "0.75 in", "1 in"]
        .into_iter()
        .filter(|label| w.get_by_label(label).accesskit_node().toggled() == Some(egui::accesskit::Toggled::True))
        .collect()
}

// Census: the tab's Margins marks the frame's User.visMargins, the length chosen goes to the frame's
// User.visMargins and to every lane's User.msvSDContainerMargin in one undo step, "Change Margin", and the length already marked makes no step.
#[test]
fn the_margins_menu_marks_the_frames_vis_margins_and_its_length_goes_to_every_lane_in_one_step() {
    let (mut w, made) = with_lanes();
    let frame = info(&mut w)["frame"].as_u64().expect("a frame") as u32;
    let lanes = ids(&made["lanes"]);
    select(&mut w, &[frame]);
    run_command(&mut w, "window.tab", json!({"tab": TAB}));
    w.rest();
    // A new US frame marks 0.25 in, and no other length; choosing it makes no step.
    press(&mut w, &format!("ribbon.{TAB}.ContainerMargins"));
    w.rest();
    assert_eq!(marked_margins(&w), ["0.25 in"]);
    let steps = undo_steps(&w);
    press(&mut w, "menu.ContainerMargin5");
    w.rest();
    assert_eq!(undo_steps(&w), steps, "the length marked makes no undo step");
    // The mark is the frame's User.visMargins, whatever wrote it.
    run_command(&mut w, "sheet.set_cell", json!({"id": frame, "cell": "User.visMargins.Value", "formula": "0.75"}));
    select(&mut w, &[frame]);
    w.rest();
    press(&mut w, &format!("ribbon.{TAB}.ContainerMargins"));
    w.rest();
    assert_eq!(marked_margins(&w), ["0.75 in"], "the menu marks the frame's visMargins");
    // 0.5 in goes to the frame and every lane, in one step.
    let steps = undo_steps(&w);
    press(&mut w, "menu.ContainerMargin7");
    w.rest();
    assert_eq!(undo_steps(&w), steps + 1);
    assert_eq!(w.state().session().history().and_then(|h| h.next_undo_label().map(str::to_owned)).as_deref(), Some("Change Margin"));
    assert!((user_number(&w, frame, "visMargins") - 0.5).abs() < 1.0e-9);
    assert!(user_number(&w, frame, "msvSDContainerMargin").abs() < 1.0e-12, "the frame's own msvSDContainerMargin stays 0");
    for lane in &lanes {
        assert!((user_number(&w, *lane, "msvSDContainerMargin") - 0.5).abs() < 1.0e-9, "lane {lane}");
    }
    press(&mut w, &format!("ribbon.{TAB}.ContainerMargins"));
    w.rest();
    assert_eq!(marked_margins(&w), ["0.5 in"]);
    w.key_press(egui::Key::Escape);
    w.rest();
    assert_eq!(w.state().ui_panics(), 0);
}

// The tab's Insert group holds Page, which adds a page like the one on view and shows it, in one undo step.
#[test]
fn the_page_button_of_the_tab_adds_a_page_like_the_one_on_view_and_shows_it() {
    let (mut w, _made) = with_lanes();
    let before = w.state().session().document().unwrap().pages.len();
    assert_eq!(before, 1, "the structure sits on the only page");
    run_command(&mut w, "window.tab", json!({"tab": TAB}));
    w.rest();
    press(&mut w, &format!("ribbon.{TAB}.InsertPage"));
    w.rest();
    let pages = w.state().session().document().unwrap().pages.clone();
    assert_eq!(pages.len(), 2, "Page added a page");
    let shown = w.state().window_state()["page"].as_u64().expect("a page on view");
    assert_eq!(Some(shown), pages.get(1).map(|p| u64::from(p.id)), "the new page is on view");
    // One undo takes the page away and leaves one.
    run_command(&mut w, "edit.undo", json!({}));
    w.rest();
    assert_eq!(w.state().session().document().unwrap().pages.len(), 1, "one undo leaves one page");
    assert_eq!(w.state().ui_panics(), 0);
}

// The tab's Page copies the lanes of the structure on view, in its orientation, and none of the authored shapes, in the same undo step.
#[test]
fn the_page_button_copies_the_lanes_and_orientation_of_the_structure_on_view() {
    let mut w = edit_window([1400.0, 900.0]);
    let made = w.state_mut().execute("swimlane.create", &json!({"x": 1.0, "y": 8.0, "lanes": 3, "phases": 0, "orientation": "vertical"})).unwrap();
    // A shape of the person's, which the new page does not take.
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0}));
    settled(&mut w);
    let lanes = ids(&made["lanes"]);
    select(&mut w, &[lanes[0]]);
    run_command(&mut w, "window.tab", json!({"tab": TAB}));
    w.rest();
    press(&mut w, &format!("ribbon.{TAB}.InsertPage"));
    w.rest();
    let pages = w.state().session().document().unwrap().pages.clone();
    assert_eq!(pages.len(), 2, "Page added a page");
    let new = pages.get(1).expect("the second page");
    let shown = w.state().window_state()["page"].as_u64().expect("a page on view");
    assert_eq!(u64::from(new.id), shown, "the new page is on view");
    let found = w.state_mut().execute("swimlane.info", &json!({"page": new.id})).unwrap();
    let structures = found["structures"].as_array().map(Vec::as_slice).unwrap_or_default();
    assert_eq!(structures.len(), 1, "the new page holds one structure: {found}");
    assert_eq!(structures[0]["lanes"].as_array().map(Vec::len), Some(3), "three lanes: {found}");
    assert_eq!(structures[0]["orientation"], "vertical", "the structure's orientation: {found}");
    assert_eq!(
        new.shapes.len(),
        7,
        "the frame, the lists of lanes and phases, the three lanes and the one phase the structure with none gets, and none of the authored shapes"
    );
    // One undo takes the page away and leaves the first page's structure as it was.
    run_command(&mut w, "edit.undo", json!({}));
    w.rest();
    assert_eq!(w.state().session().document().unwrap().pages.len(), 1, "one undo leaves one page");
    let still = w.state_mut().execute("swimlane.info", &json!({"page": 1})).unwrap();
    assert_eq!(still["structures"][0]["lanes"].as_array().map(Vec::len), Some(3), "the page keeps its three lanes");
    assert_eq!(w.state().ui_panics(), 0);
}

// Step B (census): the tab's Page always gives the new page one phase, whatever the structure on view has, so a structure of one
// phase gives the new page a list of phases holding one phase.
#[test]
fn the_page_button_gives_one_phase_when_the_structure_on_view_has_one() {
    let mut w = edit_window([1400.0, 900.0]);
    let made = w.state_mut().execute("swimlane.create", &json!({"x": 1.0, "y": 8.0, "lanes": 2, "phases": 1})).unwrap();
    settled(&mut w);
    let lanes = ids(&made["lanes"]);
    select(&mut w, &[lanes[0]]);
    run_command(&mut w, "window.tab", json!({"tab": TAB}));
    w.rest();
    press(&mut w, &format!("ribbon.{TAB}.InsertPage"));
    w.rest();
    let pages = w.state().session().document().unwrap().pages.clone();
    assert_eq!(pages.len(), 2, "Page added a page");
    let new = pages.get(1).expect("the second page").id;
    let found = w.state_mut().execute("swimlane.info", &json!({"page": new})).unwrap();
    let structures = found["structures"].as_array().map(Vec::as_slice).unwrap_or_default();
    assert_eq!(structures.len(), 1, "the new page holds one structure: {found}");
    assert!(structures[0]["phase_list"].as_u64().is_some(), "the new page has a list of phases: {found}");
    assert_eq!(structures[0]["phases"].as_array().map(Vec::len), Some(1), "the structure's one phase: {found}");
    assert_eq!(w.state().ui_panics(), 0);
}

// Step B (census): a structure of two phases still gives the new page one phase.
#[test]
fn the_page_button_gives_one_phase_when_the_structure_on_view_has_two() {
    let mut w = edit_window([1400.0, 900.0]);
    let made = w.state_mut().execute("swimlane.create", &json!({"x": 1.0, "y": 8.0, "lanes": 2, "phases": 2})).unwrap();
    settled(&mut w);
    let lanes = ids(&made["lanes"]);
    select(&mut w, &[lanes[0]]);
    run_command(&mut w, "window.tab", json!({"tab": TAB}));
    w.rest();
    press(&mut w, &format!("ribbon.{TAB}.InsertPage"));
    w.rest();
    let pages = w.state().session().document().unwrap().pages.clone();
    assert_eq!(pages.len(), 2, "Page added a page");
    let new = pages.get(1).expect("the second page").id;
    let found = w.state_mut().execute("swimlane.info", &json!({"page": new})).unwrap();
    let structures = found["structures"].as_array().map(Vec::as_slice).unwrap_or_default();
    assert_eq!(structures.len(), 1, "the new page holds one structure: {found}");
    assert_eq!(structures[0]["phases"].as_array().map(Vec::len), Some(1), "the new page's one phase: {found}");
    assert_eq!(w.state().ui_panics(), 0);
}

// Step B (census): the page and its structure, one phase, join in the one undo step, "New Page".
#[test]
fn one_undo_after_the_page_button_leaves_one_page() {
    let mut w = edit_window([1400.0, 900.0]);
    let made = w.state_mut().execute("swimlane.create", &json!({"x": 1.0, "y": 8.0, "lanes": 2, "phases": 2})).unwrap();
    settled(&mut w);
    let lanes = ids(&made["lanes"]);
    select(&mut w, &[lanes[0]]);
    run_command(&mut w, "window.tab", json!({"tab": TAB}));
    w.rest();
    press(&mut w, &format!("ribbon.{TAB}.InsertPage"));
    w.rest();
    let pages = w.state().session().document().unwrap().pages.clone();
    assert_eq!(pages.len(), 2, "Page added a page");
    let new = pages.get(1).expect("the second page").id;
    let found = w.state_mut().execute("swimlane.info", &json!({"page": new})).unwrap();
    assert_eq!(
        found["structures"][0]["phases"].as_array().map(Vec::len),
        Some(1),
        "the new page's structure is made in the same step, with one phase: {found}"
    );
    run_command(&mut w, "edit.undo", json!({}));
    w.rest();
    assert_eq!(w.state().session().document().unwrap().pages.len(), 1, "one undo leaves one page");
    let still = w.state_mut().execute("swimlane.info", &json!({"page": 1})).unwrap();
    assert_eq!(still["structures"][0]["phases"].as_array().map(Vec::len), Some(2), "the first page keeps its two phases");
    assert_eq!(w.state().ui_panics(), 0);
}

// The tab's Page copies each lane's title, the lanes' length and thickness (so the frame's size) and the
// structure's style, besides the lane count and the orientation, in the same one undo step. The new page's size is the printer paper's.
#[test]
fn the_page_button_copies_the_titles_the_sizes_and_the_style_of_the_structure_on_view() {
    let mut w = edit_window([1400.0, 900.0]);
    let made = w.state_mut().execute("swimlane.create", &json!({"x": 1.0, "y": 8.0, "lanes": 2, "phases": 2, "length": 7.0})).unwrap();
    let lanes = ids(&made["lanes"]);
    for (lane, title) in lanes.iter().zip(["censusone", "censustwo"]) {
        w.state_mut().execute("shape.set_text", &json!({"id": lane, "text": title})).unwrap();
    }
    w.state_mut().execute("swimlane.resize", &json!({"id": lanes[1], "size": 2.0})).unwrap();
    w.state_mut().execute("swimlane.style", &json!({"style": "side-fill-2"})).unwrap();
    settled(&mut w);
    let on_view = info(&mut w);
    select(&mut w, &[lanes[0]]);
    run_command(&mut w, "window.tab", json!({"tab": TAB}));
    w.rest();
    press(&mut w, &format!("ribbon.{TAB}.InsertPage"));
    w.rest();
    let pages = w.state().session().document().unwrap().pages.clone();
    assert_eq!(pages.len(), 2, "Page added a page");
    let new = pages.get(1).expect("the second page").id;
    assert_eq!(w.state().window_state()["page"].as_u64(), Some(u64::from(new)), "the new page is on view");
    let copied = w.state_mut().execute("swimlane.info", &json!({"page": new})).unwrap()["structures"][0].clone();
    let texts = |st: &Json| st["lanes"].as_array().unwrap().iter().map(|l| l["text"].as_str().unwrap().to_owned()).collect::<Vec<_>>();
    let thick = |st: &Json| st["lanes"].as_array().unwrap().iter().map(|l| (l["thickness"].as_f64().unwrap() * 1e6).round()).collect::<Vec<_>>();
    assert_eq!(texts(&copied), ["censusone", "censustwo"], "the lanes' titles: {copied}");
    assert_eq!(thick(&copied), thick(&on_view), "each lane's thickness: {copied}");
    assert!((copied["length"].as_f64().unwrap() - on_view["length"].as_f64().unwrap()).abs() < 1e-6, "the lanes' length: {copied}");
    assert_eq!(copied["style"], "side-fill-2", "the structure's style");
    let size = |st: &Json| {
        let r = st["rect"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect::<Vec<_>>();
        (((r[2] - r[0]) * 1e6).round(), ((r[3] - r[1]) * 1e6).round())
    };
    assert_eq!(size(&copied), size(&on_view), "the frame's size");
    // One undo takes the page away.
    run_command(&mut w, "edit.undo", json!({}));
    w.rest();
    assert_eq!(w.state().session().document().unwrap().pages.len(), 1, "one undo leaves one page");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Two lengths in paper inches are the same when they differ by less than a thousandth.
fn inches_are(got: f64, want: f64) {
    assert!((got - want).abs() < 1e-3, "{got} in is not {want} in");
}

/// Presses the tab's Page and reads the new page: its id, its setup, and the structure it holds.
fn press_page_on(w: &mut Window) -> (u32, Json, Json) {
    run_command(w, "window.tab", json!({"tab": TAB}));
    w.rest();
    press(w, &format!("ribbon.{TAB}.InsertPage"));
    w.rest();
    let pages = w.state().session().document().unwrap().pages.clone();
    assert_eq!(pages.len(), 2, "Page added a page");
    let new = pages.get(1).expect("the second page").id;
    let setup = w.state_mut().execute("page.setup", &json!({"page": new})).unwrap();
    let copied = w.state_mut().execute("swimlane.info", &json!({"page": new})).unwrap()["structures"][0].clone();
    (new, setup, copied)
}

// Census: the new page is the printer paper's size in landscape, and the new frame keeps
// the copied width when the page on view is wide enough.
#[test]
fn the_page_button_makes_the_printers_paper_size_a_letter_landscape_page() {
    let mut w = edit_window([1400.0, 900.0]);
    w.state_mut().execute("swimlane.create", &json!({"x": 1.0, "y": 8.0, "length": 10.5, "thickness": 1.5, "lanes": 2})).unwrap();
    settled(&mut w);
    let on_view = w.state_mut().execute("page.setup", &json!({"page": 1})).unwrap();
    assert_eq!((on_view["paper"]["width"].as_f64(), on_view["paper"]["height"].as_f64()), (Some(11.0), Some(8.5)), "Letter landscape: {on_view}");
    let (_new, setup, copied) = press_page_on(&mut w);
    inches_are(setup["width"].as_f64().unwrap(), 11.0);
    inches_are(setup["height"].as_f64().unwrap(), 8.5);
    assert_eq!(setup["orientation"], "landscape", "the new page: {setup}");
    inches_are(copied["length"].as_f64().unwrap(), 10.5);
    run_command(&mut w, "edit.undo", json!({}));
    w.rest();
    assert_eq!(w.state().session().document().unwrap().pages.len(), 1, "one undo leaves one page");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A window with a structure of two lanes 10.5 in long on a page of `size` (`page.size`'s params), held `orientation`, printing on Letter paper held `paper`: what the trials set
/// (census). → the window and the page on view's width in inches.
fn page_trial(size: Json, orientation: &str, paper: &str) -> (Window, f64) {
    let mut w = edit_window([1400.0, 900.0]);
    w.state_mut().execute("swimlane.create", &json!({"x": 1.0, "y": 8.0, "length": 10.5, "thickness": 1.5, "lanes": 2})).unwrap();
    run_command(&mut w, "page.size", size);
    run_command(&mut w, "page.orientation", json!({"orientation": orientation}));
    run_command(&mut w, "page.paper", json!({"preset": "letter", "orientation": paper}));
    settled(&mut w);
    let on_view = w.state_mut().execute("page.setup", &json!({"page": 1})).unwrap();
    assert_eq!(on_view["paper"]["orientation"], paper, "the printer paper: {on_view}");
    let width = on_view["width"].as_f64().unwrap();
    (w, width)
}

/// Presses the tab's Page on `w` and checks the new page's size and way round, the copied frame's width, and that one undo takes the page away.
fn page_gives(mut w: Window, (width, height, orientation): (f64, f64, &str), frame: f64) {
    let (_new, setup, copied) = press_page_on(&mut w);
    inches_are(setup["width"].as_f64().unwrap(), width);
    inches_are(setup["height"].as_f64().unwrap(), height);
    assert_eq!(setup["orientation"], orientation, "the new page: {setup}");
    inches_are(copied["length"].as_f64().unwrap(), frame);
    run_command(&mut w, "edit.undo", json!({}));
    w.rest();
    assert_eq!(w.state().session().document().unwrap().pages.len(), 1, "one undo leaves one page");
    assert_eq!(w.state().ui_panics(), 0);
}

// Census: an A4 portrait page printing on Letter landscape paper gives an
// 11 by 8.5 in landscape page, and the new frame is the narrower of the page on view's width and the paper's, less twice the new frame's margin: 8.268 - 0.5 = 7.768 in.
#[test]
fn the_page_button_makes_the_printers_paper_size_landscape_from_an_a4_portrait_page_and_caps_the_frame() {
    let (w, on_view) = page_trial(json!({"preset": "a4"}), "portrait", "landscape");
    inches_are(on_view, 8.268);
    page_gives(w, (11.0, 8.5, "landscape"), 7.768);
}

// Census: an A5 portrait page on Letter landscape paper: an 11 by 8.5 in page and a frame of 5.827 - 0.5 = 5.327 in.
#[test]
fn the_page_button_caps_the_frame_by_an_a5_portrait_page_on_view() {
    let (w, on_view) = page_trial(json!({"preset": "a5"}), "portrait", "landscape");
    inches_are(on_view, 5.827);
    page_gives(w, (11.0, 8.5, "landscape"), 5.327);
}

// Census: portrait printer paper under an 11 by 8.5 in landscape page gives a portrait page, 8.5 by 11 in, in the paper's own orientation, and a frame of
// 8.5 - 0.5 = 8 in, the paper's width as held less twice the margin.
#[test]
fn the_page_button_takes_portrait_paper_as_held_and_caps_the_frame_by_its_width() {
    let (w, on_view) = page_trial(json!({"width": 11.0, "height": 8.5}), "landscape", "portrait");
    inches_are(on_view, 11.0);
    page_gives(w, (8.5, 11.0, "portrait"), 8.0);
}

// Observed census: with the frame at 0.5 in, the tab's Page makes a
// new frame and the same number of lanes at 0.5 in, and the Margins menu marks 0.5 in on the new page.
#[test]
fn the_page_button_gives_the_new_frame_and_lanes_the_margin_of_the_structure_on_view() {
    let (mut w, made) = with_lanes();
    let frame = made["frame"].as_u64().unwrap() as u32;
    run_command(&mut w, "container.margin", json!({"ids": [frame], "margin": 0.5}));
    select(&mut w, &[frame]);
    settled(&mut w);
    let (new, _setup, copied) = press_page_on(&mut w);
    let new_frame = copied["frame"].as_u64().unwrap() as u32;
    let lanes: Vec<u32> = copied["lanes"].as_array().unwrap().iter().map(|l| l["id"].as_u64().unwrap() as u32).collect();
    assert_eq!(lanes.len(), 2, "the page on view's lane count: {copied}");
    inches_are(user_number_on(&w, new, new_frame, "visMargins"), 0.5);
    assert!(user_number_on(&w, new, new_frame, "msvSDContainerMargin").abs() < 1e-9, "the frame's own msvSDContainerMargin stays 0");
    for lane in &lanes {
        inches_are(user_number_on(&w, new, *lane, "msvSDContainerMargin"), 0.5);
    }
    // The Margins menu marks the copied margin on the new page.
    select(&mut w, &[new_frame]);
    run_command(&mut w, "window.tab", json!({"tab": TAB}));
    w.rest();
    press(&mut w, &format!("ribbon.{TAB}.ContainerMargins"));
    w.rest();
    assert_eq!(marked_margins(&w), ["0.5 in"], "the new frame marks the copied margin");
    w.key_press(egui::Key::Escape);
    w.rest();
    // One undo takes the page away.
    run_command(&mut w, "edit.undo", json!({}));
    w.rest();
    assert_eq!(w.state().session().document().unwrap().pages.len(), 1, "one undo leaves one page");
    assert_eq!(w.state().ui_panics(), 0);
}

// Census; DiaCraft's reading for the drawn bar: the frame on a page the tab's Page made holds a heading height of
// 0.5 in, as a new US frame does, and draws its title bar that thick above its lists, with the edge band, a third of it, to their left.
#[test]
fn the_page_buttons_new_frame_draws_its_title_bar_as_thick_as_its_heading_height() {
    let (mut w, made) = with_lanes();
    select(&mut w, &[made["frame"].as_u64().unwrap() as u32]);
    let (new, _setup, copied) = press_page_on(&mut w);
    let id = |key: &str| copied[key].as_u64().unwrap_or_else(|| panic!("no {key}: {copied}")) as u32;
    // The tab's Page gives the new page one phase whatever the structure on view has (step B, census), so the frame holds the lane list and the phase list.
    let (frame, lane_list, phase_list) = (id("frame"), id("lane_list"), id("phase_list"));
    inches_are(user_number_on(&w, new, frame, "visHeadingHeight"), 0.5);
    let doc = w.state().session().document().unwrap();
    let box_of = |shape: u32| diacraft_engine::draw::shape_frame(doc, new, shape).unwrap_or_else(|| panic!("no shape {shape} on page {new}"));
    let (f, lanes, phases) = (box_of(frame), box_of(lane_list), box_of(phase_list));
    // The lists' bottom and right are the frame's: the bar is what the frame is taller than its phase list, and the edge band what it is wider.
    inches_are(f.height - phases.height, 0.5);
    inches_are(f.width - lanes.width, 0.5 / 3.0);
    assert_eq!(w.state().ui_panics(), 0);
}

// Census: a custom 30 by 10 in page still gives a Letter landscape new page, not 30 by 10 in.
#[test]
fn the_page_button_makes_the_printers_paper_size_from_a_custom_page() {
    let mut w = edit_window([1400.0, 900.0]);
    w.state_mut().execute("swimlane.create", &json!({"x": 1.0, "y": 8.0, "length": 10.5, "thickness": 1.5, "lanes": 2})).unwrap();
    run_command(&mut w, "page.size", json!({"width": 30.0, "height": 10.0}));
    settled(&mut w);
    let on_view = w.state_mut().execute("page.setup", &json!({"page": 1})).unwrap();
    inches_are(on_view["width"].as_f64().unwrap(), 30.0);
    let (_new, setup, copied) = press_page_on(&mut w);
    inches_are(setup["width"].as_f64().unwrap(), 11.0);
    inches_are(setup["height"].as_f64().unwrap(), 8.5);
    assert_eq!(setup["orientation"], "landscape", "the new page: {setup}");
    inches_are(copied["length"].as_f64().unwrap(), 10.5);
    run_command(&mut w, "edit.undo", json!({}));
    w.rest();
    assert_eq!(w.state().session().document().unwrap().pages.len(), 1, "one undo leaves one page");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn every_control_of_the_tab_is_drawn_and_enabled_while_the_page_has_swimlanes_and_the_ribbon_folds_its_groups() {
    let tab = diacraft_ui_egui::ribbon::spec::tab_by_label(TAB).expect("the tab is in the tables");
    assert_eq!(tab.groups.iter().map(|g| g.label).collect::<Vec<_>>(), ["Insert", "Arrange", "Design"], "Names the first and the last");
    for width in [480.0_f32, 800.0, 1400.0] {
        let mut w = edit_window([width, 720.0]);
        w.state_mut().execute("swimlane.create", &json!({"x": 1.0, "y": 8.0, "lanes": 2, "phases": 1})).unwrap();
        settled(&mut w);
        // The tab's Margins changes the containers selected, so the frame is selected: its control is quiet with nothing selected, as `window.containerDo` is.
        let frame = info(&mut w)["frame"].as_u64().expect("a frame") as u32;
        select(&mut w, &[frame]);
        run_command(&mut w, "window.tab", json!({"tab": TAB}));
        w.rest();
        let groups = crate::support::elements_named(&w, &format!("ribbon.{TAB}.group."));
        assert_eq!(groups.len(), tab.groups.len(), "at {width}: a group is missing");
        if width >= 1400.0 {
            for group in tab.groups {
                for ctl in group.top_level() {
                    assert!(enabled(&w, &format!("ribbon.{TAB}.{}", ctl.id)), "{} is live", ctl.id);
                }
            }
        }
    }
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

// (owner ruling 2026-11-30, CFF Q3 (a)): the tab's Design group holds Style, a gallery of the engine's styles in its table's order, with the structure's own marked;
// a tile puts its style on the structure in one undo step, "Apply Style", and the mark moves to it.
#[test]
fn the_style_gallery_holds_a_tile_for_each_style_marks_the_structures_style_and_a_tile_applies_its_own_in_one_undo_step() {
    let (mut w, made) = with_lanes();
    let lanes = ids(&made["lanes"]);
    select(&mut w, &[lanes[0]]);
    run_command(&mut w, "window.tab", json!({"tab": TAB}));
    w.rest();
    assert!(enabled(&w, &format!("ribbon.{TAB}.SwimlaneStyles")), "Style is live while the page has swimlanes");
    press(&mut w, &format!("ribbon.{TAB}.SwimlaneStyles"));
    w.rest();
    // One tile for each style of the engine's table, in its order (the count and the list are the table's, not pinned here: lead, 2026-11-30).
    let table = diacraft_engine::draw::container::swimlane_style::FLOWCHART_STYLES;
    let tiles = elements_named(&w, "menu.swimlane.style.");
    let names: Vec<String> = tiles.iter().map(|t| t.0.clone()).collect();
    assert_eq!(names, table.iter().map(|st| format!("menu.swimlane.style.{}", st.id)).collect::<Vec<_>>(), "the table's order");
    assert!(tiles.iter().all(|t| t.2), "{tiles:?}");
    // A new structure has the start style, and its tile is marked; another, the first that fills, is not.
    let start = table.iter().find(|st| st.id == diacraft_engine::draw::container::swimlane_style::DEFAULT_FLOWCHART_STYLE).unwrap();
    let other = table.iter().find(|st| st.fill).unwrap();
    assert_eq!(w.get_by_label(start.name).accesskit_node().toggled(), Some(egui::accesskit::Toggled::True));
    assert_ne!(w.get_by_label(other.name).accesskit_node().toggled(), Some(egui::accesskit::Toggled::True));
    let steps = undo_steps(&w);
    press(&mut w, &format!("menu.swimlane.style.{}", other.id));
    w.rest();
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");
    assert_eq!(w.state().session().history().and_then(|h| h.next_undo_label().map(str::to_owned)).as_deref(), Some("Apply Style"));
    assert_eq!(info(&mut w)["style"], other.id);
    assert_eq!(w.state().window_state()["swimlane"]["style"], other.id);
    assert!(elements_named(&w, "menu.swimlane.style.").is_empty(), "the menu closes");
    // The mark moved.
    press(&mut w, &format!("ribbon.{TAB}.SwimlaneStyles"));
    w.rest();
    assert_eq!(w.get_by_label(other.name).accesskit_node().toggled(), Some(egui::accesskit::Toggled::True));
    assert_ne!(w.get_by_label(start.name).accesskit_node().toggled(), Some(egui::accesskit::Toggled::True));
    w.key_press(egui::Key::Escape);
    w.rest();
    // One undo gives the start style back.
    run_command(&mut w, "edit.undo", json!({}));
    settled(&mut w);
    assert_eq!(info(&mut w)["style"], start.id);
    assert_eq!(w.state().window_state()["swimlane"]["style"], start.id);
    // The window command says why when it cannot.
    let e = w.state_mut().execute("window.swimlaneDo", &json!({"op": "style", "value": "plaid"})).unwrap_err().to_string();
    assert!(table.iter().all(|st| e.contains(st.id)), "{e}");
    assert!(w.state_mut().execute("window.swimlaneDo", &json!({"op": "style"})).is_err(), "a value is needed");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Pictures of the Style gallery open and of a structure in two styles, written to the folder `CFF_STYLE_DUMP` names, for a person to look at. Not a test of anything.
#[test]
#[ignore = "writes pictures of the Style gallery to CFF_STYLE_DUMP, for a person to look at"]
fn a_look_at_the_style_gallery() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("CFF_STYLE_DUMP").expect("CFF_STYLE_DUMP names the folder to write to"));
    for (width, theme) in [(1400.0_f32, "light"), (800.0, "dark")] {
        let textures = Textures::default();
        let session = diacraft_testkit::fixtures::landscape_session();
        let app = diacraft_ui_egui::DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
        let mut w = egui_kittest::Harness::builder()
            .with_size([width, 900.0])
            .with_pixels_per_point(1.0)
            .with_step_dt(1.0 / 60.0)
            .renderer(textures.clone())
            .build_eframe(|_| app.with_clock(diacraft_ui_egui::clock::Clock::manual()));
        w.rest();
        run_command(&mut w, "window.theme", json!({ "theme": theme }));
        run_command(&mut w, "view.zoom", json!({"percent": 100}));
        w.state_mut().execute("swimlane.create", &json!({"x": 1.0, "y": 7.5, "length": 7.0, "thickness": 1.5, "lanes": 3, "phases": 2})).unwrap();
        settled(&mut w);
        run_command(&mut w, "view.fitPage", json!({}));
        run_command(&mut w, "window.tab", json!({"tab": TAB}));
        w.rest();
        save_png(&dir.join(format!("{theme}-{width}-no-fill-1.png")), paint(&w, &textures));
        press(&mut w, &format!("ribbon.{TAB}.SwimlaneStyles"));
        w.rest();
        save_png(&dir.join(format!("{theme}-{width}-gallery.png")), paint(&w, &textures));
        press(&mut w, "menu.swimlane.style.side-fill-1");
        w.rest();
        save_png(&dir.join(format!("{theme}-{width}-side-fill-1.png")), paint(&w, &textures));
        run_command(&mut w, "window.swimlaneDo", json!({"op": "style", "value": "fill-2"}));
        w.rest();
        save_png(&dir.join(format!("{theme}-{width}-fill-2.png")), paint(&w, &textures));
        // A "3": its "1" with lane title bands a fifth wider.
        run_command(&mut w, "window.swimlaneDo", json!({"op": "style", "value": "fill-3"}));
        w.rest();
        save_png(&dir.join(format!("{theme}-{width}-fill-3.png")), paint(&w, &textures));
    }
}

/// The colour of the first `Character` row of shape `id` on page 1 (`#RRGGBB`, upper case), or nothing.
fn words_colour(w: &Window, id: u32) -> String {
    use diacraft_engine::doc::{CellAddr, Owner, Resolver, RowKey, SheetRef};
    let doc = w.state().session().document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    Resolver::new(doc)
        .resolve(&SheetRef::Shape(at), &CellAddr::in_row("Character", None, RowKey::Ix(0), "Color"))
        .and_then(|f| f.value.cell.and_then(|c| c.value.as_ref().map(|v| v.text().to_ascii_uppercase())))
        .unwrap_or_default()
}

// (DiaCraft's reading: R260 leaves the title's colour open): a title typed in the window on a new flowchart's frame is white on its #115472 bar, as a style puts it on a
// title, in one undo step.
#[test]
fn a_title_typed_on_a_new_frame_in_the_window_is_white_on_its_bar() {
    let (mut w, made) = with_lanes();
    let frame = made["frame"].as_u64().unwrap() as u32;
    select(&mut w, &[frame]);
    w.rest();
    let steps = undo_steps(&w);
    crate::editing::type_text(&mut w, "Hiring process");
    crate::editing::key(&mut w, egui::Key::Escape, egui::Modifiers::NONE);
    assert_eq!(info(&mut w)["frame"].as_u64(), Some(u64::from(frame)));
    let text: String = {
        let doc = w.state().session().document().unwrap();
        let at = doc.find_shape(diacraft_engine::doc::Owner::Page(1), frame).unwrap();
        doc.shape(&at)
            .and_then(|shape| shape.text.as_ref())
            .map(|t| {
                t.parts.iter().filter_map(|p| if let diacraft_engine::doc::TextPart::Chars(c) = p { Some(c.to_string()) } else { None }).collect()
            })
            .unwrap_or_default()
    };
    assert_eq!(text, "Hiring process", "the title is typed on the frame");
    assert_eq!(words_colour(&w, frame), "#FFFFFF", "the title reads white on the bar");
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");
    assert_eq!(w.state().ui_panics(), 0);
}

// ---- no Container Format tab for a list that asks for none (seed) ---------------------------------------

fn has_container_tab(w: &Window) -> bool {
    tabs(w).iter().any(|t| t == "Container Format")
}

fn tab_selected(w: &Window) -> Json {
    w.state().window_state()["tab"].clone()
}

#[test]
fn a_selected_part_of_a_cross_functional_flowchart_brings_no_container_format_tab_and_its_commands_still_act() {
    for orientation in ["horizontal", "vertical"] {
        let mut w = edit_window([1400.0, 900.0]);
        let made = w
            .state_mut()
            .execute(
                "swimlane.create",
                &json!({"x": 1.0, "y": 8.0, "length": 6.0, "thickness": 1.5, "lanes": 2, "phases": 2, "orientation": orientation}),
            )
            .unwrap();
        settled(&mut w);
        let id = |v: &Json| v.as_u64().unwrap() as u32;
        let (frame, lane_list, phase_list) = (id(&made["frame"]), id(&made["lane_list"]), id(&made["phase_list"]));
        let (lane, phase) = (ids(&made["lanes"])[0], ids(&made["phases"])[0]);
        // The lists are no container to the window's commands (as built them); the frame, the lane and the phase hold the row too and bring no tab, though the commands act on them.
        for (list, shown) in [(lane_list, false), (phase_list, false), (frame, true), (lane, true), (phase, true)] {
            select(&mut w, &[list]);
            w.rest();
            assert!(!has_container_tab(&w), "{orientation}: {list}: {:?}", tabs(&w));
            let acts = if shown { json!([list]) } else { json!([]) };
            assert_eq!(w.state().window_state()["container"]["selected"], acts, "{orientation}: the tab's commands act on {list}: {shown}");
        }
        // The commands still act on a part with no tab: Select Contents on the frame selects what it holds.
        select(&mut w, &[frame]);
        w.rest();
        run_command(&mut w, "window.containerDo", json!({"op": "select_contents"}));
        let selection: Vec<u64> = w.state().window_state()["selection"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap()).collect();
        assert!(selection.contains(&u64::from(lane_list)) && !selection.contains(&u64::from(frame)), "{orientation}: {selection:?}");
        // An ordinary container brings the tab, and with a part beside it the tab acts on both, as before.
        let plain = w.state_mut().execute("container.add", &json!({"x": 12.0, "y": 2.0})).unwrap()["id"].as_u64().unwrap() as u32;
        select(&mut w, &[plain]);
        w.rest();
        assert!(has_container_tab(&w), "{orientation}: {:?}", tabs(&w));
        select(&mut w, &[lane_list, plain]);
        w.rest();
        assert!(has_container_tab(&w), "{orientation}: a container selected with a list");
        assert_eq!(w.state().window_state()["container"]["selected"], json!([plain]));
        select(&mut w, &[lane, plain]);
        w.rest();
        assert!(has_container_tab(&w), "{orientation}: a container selected with a lane");
        assert_eq!(w.state().window_state()["container"]["selected"], json!([lane, plain]));
        // The tab open when the selection moves to a part with none is not left open.
        for part in [lane_list, frame, lane, phase] {
            select(&mut w, &[plain]);
            w.rest();
            run_command(&mut w, "window.tab", json!({"tab": "Container Format"}));
            assert_eq!(tab_selected(&w), "Container Format", "{orientation}: the fixture");
            select(&mut w, &[part]);
            w.rest();
            assert!(!has_container_tab(&w), "{orientation}: {part}: {:?}", tabs(&w));
            assert_ne!(tab_selected(&w), "Container Format", "{orientation}: {part}");
        }
        assert_eq!(w.state().ui_panics(), 0);
    }
}

// The owner's ruling of 2026-12-10: a lane has Insert 'Swimlane' Before and Insert 'Swimlane' After as rows of its own, first in its menu, and DiaCraft keeps a Swimlane
// submenu, a deliberate addition of its own, holding Insert Separator and Rotate Lane Label, on a lane and on a phase.
#[test]
fn the_swimlane_submenu_is_diacrafts_deliberate_addition_holding_the_separator_and_the_label_turn_on_lanes_and_phases() {
    for menu in [diacraft_ui_egui::ribbon::spec::LANE_MENU, diacraft_ui_egui::ribbon::spec::PHASE_MENU] {
        let submenu = menu.iter().find(|c| c.id == "CanvasSwimlane").expect("DiaCraft's own Swimlane row");
        assert_eq!(
            submenu.items.iter().map(|c| (c.id, c.label)).collect::<Vec<_>>(),
            [("CanvasSwimlaneSeparator", "Insert Separator"), ("CanvasSwimlaneRotate", "Rotate Lane Label")],
            "the Insert rows are the lane's own, not the submenu's"
        );
    }
}

#[test]
fn a_phases_menu_is_a_lanes_without_the_two_insert_rows_of_its_own() {
    let lane: Vec<&str> = diacraft_ui_egui::ribbon::spec::LANE_MENU
        .iter()
        .filter(|c| !c.id.starts_with("CanvasSwimlaneDivide") && !matches!(c.id, "CanvasSwimlaneBefore" | "CanvasSwimlaneAfter"))
        .map(|c| c.id)
        .collect();
    let phase: Vec<&str> = diacraft_ui_egui::ribbon::spec::PHASE_MENU.iter().map(|c| c.id).collect();
    assert_eq!(lane, phase);
}

#[test]
fn the_lanes_first_row_inserts_a_lane_before_it_and_the_second_one_after_it() {
    for (row, at) in [("menu.CanvasSwimlaneBefore", 1), ("menu.CanvasSwimlaneAfter", 2)] {
        let (mut w, made) = with_lanes();
        let lanes = ids(&made["lanes"]);
        select(&mut w, &[lanes[1]]);
        w.rest();
        shift_f10(&mut w);
        press(&mut w, row);
        w.rest();
        let now = lane_ids(&mut w);
        assert_eq!(now.len(), 3, "{row}: a lane was added");
        assert!(!lanes.contains(&now[at]), "{row}: the new lane is the one at place {at} of {now:?}");
        assert_eq!(w.state().selection(), [now[at]], "{row}: and it is selected");
    }
}

#[test]
fn a_phases_menu_has_no_insert_row_and_its_swimlane_submenu_still_adds_a_separator() {
    let (mut w, made) = with_lanes();
    let phases = ids(&made["phases"]);
    select(&mut w, &[phases[0]]);
    w.rest();
    shift_f10(&mut w);
    assert!(w.state().element("menu.CanvasSwimlaneBefore").is_none() && w.state().element("menu.CanvasSwimlaneAfter").is_none());
    press(&mut w, "menu.CanvasSwimlane");
    w.rest();
    assert!(w.state().element("menu.CanvasSwimlaneRotate").is_some(), "the submenu is open");
    press(&mut w, "menu.CanvasSwimlaneSeparator");
    w.rest();
    assert_eq!(info(&mut w)["phases"].as_array().unwrap().len(), 3, "the separator split a phase");
}

/// Shift+F10 with the keyboard on the drawing: the menu of what is selected.
fn shift_f10(w: &mut Window) {
    crate::editing::key(w, egui::Key::F10, egui::Modifiers::SHIFT);
}
