//! In the window: a locked or hidden layer's shapes are not picked by a click, a rubber band or Select All, the Layers menu opens the Layer Properties and Assign to
//! Layer dialogs, and OK sends one `command.batch` that is one undo step. The pointer is given to egui as a person's would be, and what is checked is the document the commands
//! changed.

use diacraft_engine::Session;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::accesskit::Toggled;
use egui::{Key, Modifiers};
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::{Value, json};

use crate::editing::{click_at, drag_with, edit_window, frame_of, key, shape_ids, three_shapes, type_text};
use crate::saving::ctrl;
use crate::support::{Rest, Window, press, run_command, window};

fn centre(w: &Window, id: u32) -> (f64, f64) {
    let (x, y, width, height) = frame_of(w, id);
    (x + width / 2.0, y + height / 2.0)
}

/// A click on the middle of shape `id`.
fn click_on(w: &mut Window, id: u32) {
    let (x, y) = centre(w, id);
    click_at(w, x, y);
}

fn selection(w: &Window) -> Vec<u32> {
    w.state().window_state()["selection"].as_array().unwrap().iter().map(|v| u32::try_from(v.as_u64().unwrap()).unwrap()).collect()
}

fn layers(w: &mut Window) -> Vec<Value> {
    w.state_mut().execute("layer.list", &json!({})).unwrap()["layers"].as_array().unwrap().clone()
}

/// The text of the `LayerMember` cell of shape `id` of the first page.
fn members(w: &Window, id: u32) -> Option<String> {
    let doc = w.state().session().document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    let at = doc.find_shape(diacraft_engine::doc::Owner::Page(page), id)?;
    doc.shape(&at)?.sheet.cell("LayerMember").and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned())
}

/// Whether the control named `name` is drawn and can be used.
fn usable(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

fn drawn(w: &Window, name: &str) -> bool {
    w.state().element(name).is_some()
}

/// Whether the New Layer dialog is open, as the window state says.
fn new_layer(w: &Window) -> bool {
    w.state().window_state()["newLayer"] == true
}

/// A press on a New... button, and the frames the New Layer dialog needs to come up and take the keyboard.
fn press_new(w: &mut Window, button: &str) {
    press(w, button);
    w.rest();
}

/// A name typed in the New Layer dialog, which has the keyboard, and its OK.
fn give_name(w: &mut Window, name: &str) {
    type_text(w, name);
    press(w, "new_layer.ok");
    w.rest();
}

/// A click in the New Layer dialog's name box and `name` in place of what it held, then OK.
fn replace_name(w: &mut Window, name: &str) {
    press(w, "new_layer.name");
    w.rest();
    key(w, Key::A, ctrl());
    give_name(w, name);
}

/// The Assign to Layer dialog's rows, as `[("L1", On)]`.
fn boxes(w: &Window) -> String {
    let rows = w.state().assign_layer_boxes();
    format!("{:?}", rows.iter().map(|(n, t)| (n.as_str(), *t)).collect::<Vec<_>>())
}

fn undo_len(w: &Window) -> usize {
    w.state().session().history().unwrap().undo_len()
}

fn undo_label(w: &Window) -> Option<String> {
    w.state().session().history().unwrap().next_undo_label().map(str::to_owned)
}

#[test]
fn a_shape_on_a_locked_or_hidden_layer_cannot_be_picked() {
    let mut w = edit_window([1280.0, 900.0]);
    let ids = three_shapes(&mut w);
    run_command(&mut w, "layer.add", json!({"name": "Held"}));
    run_command(&mut w, "layer.add", json!({"name": "Away"}));
    run_command(&mut w, "layer.assign", json!({"ids": [ids[0]], "layers": ["Held"]}));
    run_command(&mut w, "layer.assign", json!({"ids": [ids[1]], "layers": ["Away"]}));
    // Plain layers: a click picks the shape.
    click_on(&mut w, ids[0]);
    assert_eq!(selection(&w), [ids[0]]);
    // Locked: the click passes over it, and the rubber band and Select All leave it.
    run_command(&mut w, "layer.set", json!({"layer": "Held", "lock": true}));
    assert!(selection(&w).is_empty(), "a shape picked and then locked is no longer selected: {:?}", selection(&w));
    click_at(&mut w, 0.5, 0.5);
    click_on(&mut w, ids[0]);
    assert!(selection(&w).is_empty(), "a locked layer's shape is not selectable: {:?}", selection(&w));
    run_command(&mut w, "edit.selectAll", json!({}));
    assert_eq!(selection(&w), [ids[1], ids[2]], "Select All leaves the locked shape");
    // Hidden: the same, and it is not drawn either.
    run_command(&mut w, "layer.set", json!({"layer": "Away", "visible": false}));
    click_at(&mut w, 0.5, 0.5);
    click_on(&mut w, ids[1]);
    assert!(selection(&w).is_empty(), "a hidden layer's shape is not selectable: {:?}", selection(&w));
    drag_with(&mut w, (1.0, 7.5), (8.4, 2.0), egui::Modifiers::NONE);
    assert_eq!(selection(&w), [ids[2]], "a rubber band over the whole page picks the plain shape alone");
    // Unlocked and shown again, they are picked again.
    run_command(&mut w, "layer.set", json!({"layer": "Held", "lock": false}));
    run_command(&mut w, "layer.set", json!({"layer": "Away", "visible": true}));
    run_command(&mut w, "edit.selectAll", json!({}));
    assert_eq!(selection(&w), [ids[0], ids[1], ids[2]]);
}

#[test]
fn the_layers_menu_opens_the_two_dialogs_and_assign_needs_a_selection() {
    let mut w = edit_window([1280.0, 900.0]);
    let ids = three_shapes(&mut w);
    let properties = w.state().command_enabled("window.layerProperties");
    assert_eq!(properties, Ok(()));
    run_command(&mut w, "edit.select", json!({"ids": []}));
    assert!(w.state().command_enabled("window.assignLayer").is_err(), "nothing is selected");
    run_command(&mut w, "edit.select", json!({"ids": [ids[0]]}));
    assert_eq!(w.state().command_enabled("window.assignLayer"), Ok(()));
    run_command(&mut w, "window.layerProperties", json!({}));
    assert_eq!(w.state().window_state()["layerProperties"], true);
    run_command(&mut w, "window.layerProperties", json!({"close": true}));
    assert_eq!(w.state().window_state()["layerProperties"], false);
    run_command(&mut w, "window.assignLayer", json!({}));
    assert_eq!(w.state().window_state()["assignLayer"], true);
    run_command(&mut w, "window.assignLayer", json!({"close": true}));
    assert_eq!(w.state().window_state()["assignLayer"], false);
}

#[test]
fn layer_properties_makes_changes_and_removes_layers_in_one_undo_step() {
    let mut w = edit_window([1280.0, 900.0]);
    let ids = three_shapes(&mut w);
    run_command(&mut w, "layer.add", json!({"name": "Old"}));
    run_command(&mut w, "layer.assign", json!({"ids": [ids[0]], "layers": ["Old"]}));
    let undo_before = w.state().session().history().unwrap().undo_len();
    run_command(&mut w, "window.layerProperties", json!({}));
    assert_eq!(w.state().layer_properties_names(), ["Old"]);
    // New...: a name is typed in the New Layer dialog and OK adds it; the new row's boxes are the new layer's.
    press_new(&mut w, "layers.new");
    give_name(&mut w, "Notes");
    assert_eq!(w.state().layer_properties_names(), ["Old", "Notes"]);
    // Hide Old, lock Notes, then OK.
    press(&mut w, "layers.row.0.visible");
    press(&mut w, "layers.row.1.lock");
    press(&mut w, "layers.ok");
    w.rest();
    assert!(!w.state().layer_properties_open(), "OK closes the dialog");
    let now = layers(&mut w);
    assert_eq!(now.len(), 2);
    assert_eq!((now[0]["name"].clone(), now[0]["visible"].clone()), (json!("Old"), json!(false)));
    assert_eq!((now[1]["name"].clone(), now[1]["lock"].clone(), now[1]["active"].clone()), (json!("Notes"), json!(true), json!(false)));
    let history = w.state().session().history().unwrap();
    assert_eq!(history.undo_len(), undo_before + 1, "the whole dialog is one undo step");
    assert_eq!(history.next_undo_label(), Some("Layer Properties"));
    // Remove asks first for a layer that has shapes: keeping them leaves them on no layer.
    run_command(&mut w, "window.layerProperties", json!({}));
    press(&mut w, "layers.row.0.name");
    press(&mut w, "layers.remove");
    assert!(w.state().element("layers.remove_keep").is_some(), "the question is asked");
    press(&mut w, "layers.remove_keep");
    press(&mut w, "layers.ok");
    w.rest();
    assert_eq!(layers(&mut w).len(), 1);
    assert_eq!(members(&w, ids[0]).as_deref(), Some(""));
    assert!(w.state().session().document().unwrap().pages.get(0).unwrap().shapes.iter().any(|s| s.id == ids[0]), "the shape was kept");
}

#[test]
fn a_dialog_that_is_cancelled_sends_nothing_and_a_refused_name_is_said_in_it() {
    let mut w = edit_window([1280.0, 900.0]);
    three_shapes(&mut w);
    run_command(&mut w, "layer.add", json!({"name": "Old"}));
    let revision = w.state().session().revision();
    run_command(&mut w, "window.layerProperties", json!({}));
    press(&mut w, "layers.row.0.print");
    press(&mut w, "layers.cancel");
    w.rest();
    assert!(!w.state().layer_properties_open());
    assert_eq!(w.state().session().revision(), revision, "Cancel sends nothing");
    // A rename to another layer's name is refused by the engine at OK and said in the dialog, which stays open.
    run_command(&mut w, "layer.add", json!({"name": "Two"}));
    let revision = w.state().session().revision();
    run_command(&mut w, "window.layerProperties", json!({}));
    press(&mut w, "layers.row.1.name");
    press(&mut w, "layers.rename");
    w.rest();
    key(&mut w, Key::A, ctrl());
    type_text(&mut w, "Old");
    press(&mut w, "layers.ok");
    w.rest();
    assert!(w.state().layer_properties_open(), "the dialog stays open");
    assert!(w.state().layers_dialog_error().is_some_and(|e| e.contains("already")), "{:?}", w.state().layers_dialog_error());
    assert_eq!(w.state().session().revision(), revision, "and nothing was changed");
}

#[test]
fn assign_to_layer_ticks_the_layers_of_the_selection_and_sends_what_changed() {
    let mut w = edit_window([1280.0, 900.0]);
    let ids = three_shapes(&mut w);
    for name in ["Zero", "One"] {
        run_command(&mut w, "layer.add", json!({"name": name}));
    }
    run_command(&mut w, "layer.assign", json!({"ids": [ids[0]], "layers": ["Zero"]}));
    run_command(&mut w, "edit.select", json!({"ids": [ids[0], ids[1]]}));
    run_command(&mut w, "window.assignLayer", json!({}));
    let boxes = w.state().assign_layer_boxes();
    // Zero holds one of the two shapes: mixed; One holds none.
    assert_eq!(boxes.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(), ["Zero", "One"]);
    assert_eq!(format!("{:?}", boxes.iter().map(|(_, t)| *t).collect::<Vec<_>>()), "[Mixed, Off]");
    press(&mut w, "assign.layer.1");
    press(&mut w, "assign.ok");
    w.rest();
    assert!(!w.state().assign_layer_open());
    assert_eq!(members(&w, ids[0]).as_deref(), Some("0;1"), "Zero is kept on the shape that was on it, and One is added");
    assert_eq!(members(&w, ids[1]).as_deref(), Some("1"), "a mixed box left alone changes nothing");
    // New... adds a layer and puts the shapes on it.
    run_command(&mut w, "window.assignLayer", json!({}));
    assert!(!new_layer(&w), "a page that has a layer opens the Layer dialog alone");
    press_new(&mut w, "assign.new");
    give_name(&mut w, "Fresh");
    press(&mut w, "assign.ok");
    w.rest();
    assert_eq!(layers(&mut w).len(), 3);
    assert_eq!(members(&w, ids[1]).as_deref(), Some("1;2"));
}

/// The group of shapes `ids[0]` and `ids[1]`, selected.
fn selected_group(w: &mut Window, ids: &[u32]) -> u32 {
    let group = w.state_mut().execute("shape.group", &json!({"ids": &ids[..2]})).unwrap()["id"].as_u64().unwrap() as u32;
    run_command(w, "edit.select", json!({"ids": [group]}));
    group
}

/// Assign to Layer opens with Preserve group member layers clear for a selected group.
#[test]
fn assign_to_layer_opens_with_preserve_group_member_layers_clear() {
    let mut w = edit_window([1280.0, 900.0]);
    let ids = three_shapes(&mut w);
    selected_group(&mut w, &ids);
    run_command(&mut w, "window.assignLayer", json!({}));
    assert_eq!(
        w.get_by_label("Preserve group member layers").accesskit_node().toggled(),
        Some(Toggled::False),
        "the box opens clear, so a group assigned with it left alone takes its members along"
    );
}

/// OK with the box left as it opens puts the group's members on the layer too.
#[test]
fn assign_to_layer_left_as_it_opens_takes_the_groups_members_along() {
    let mut w = edit_window([1280.0, 900.0]);
    let ids = three_shapes(&mut w);
    let group = selected_group(&mut w, &ids);
    run_command(&mut w, "layer.add", json!({"name": "Grouped"}));
    run_command(&mut w, "window.assignLayer", json!({}));
    press(&mut w, "assign.layer.0");
    press(&mut w, "assign.ok");
    w.rest();
    assert!(!w.state().assign_layer_open());
    assert_eq!(members(&w, group).as_deref(), Some("0"), "the group takes the layer");
    assert_eq!(members(&w, ids[0]).as_deref(), Some("0"), "and its first member is on it");
    assert_eq!(members(&w, ids[1]).as_deref(), Some("0"), "and its second");
    assert_eq!(members(&w, ids[2]), None, "a shape outside the group is left alone");
}

/// The page's `Connect` rows: the connector, the end (9 begin, 12 end) and the shape.
fn connects(w: &Window) -> Vec<(u32, Option<u32>, u32)> {
    let page = w.state().session().document().unwrap().pages.get(0).unwrap();
    page.connects.iter().map(|c| (c.from_sheet, c.from_part, c.to_sheet)).collect()
}

/// The Connector tool's drag onto a shape whose layers allow no glue leaves that end free; the other end, on a shape on no layer, is glued.
#[test]
fn the_connector_tool_leaves_an_end_free_on_a_shape_whose_layers_allow_no_glue() {
    let mut w = edit_window([1280.0, 900.0]);
    let ids = three_shapes(&mut w);
    run_command(&mut w, "layer.add", json!({"name": "Bare", "glue": false}));
    run_command(&mut w, "layer.assign", json!({"ids": [ids[1]], "layers": ["Bare"]}));
    run_command(&mut w, "tool.connector", json!({}));
    w.rest();
    drag_with(&mut w, (3.0, 6.0), (7.0, 6.0), egui::Modifiers::NONE);
    let after = crate::editing::shape_ids(&w);
    assert_eq!(after.len(), 4, "a connector was added: {after:?}");
    let joins = connects(&w);
    assert_eq!(joins, [(after[3], Some(9), ids[0])], "the begin is glued and the end, on the shape whose layer takes no glue, is free: {joins:?}");
}

/// Deleting a shape deletes the connectors glued to it that can be picked, and leaves one on a locked layer (the engine would refuse a delete
/// that named it); the shape goes.
#[test]
fn a_shape_deleted_leaves_a_connector_glued_to_it_that_is_on_a_locked_layer() {
    let mut w = edit_window([1280.0, 900.0]);
    let ids = three_shapes(&mut w);
    let joined = w.state_mut().execute("connector.add", &json!({"from": {"id": ids[0]}, "to": {"id": ids[1]}})).unwrap();
    let connector = u32::try_from(joined["id"].as_u64().unwrap()).unwrap();
    run_command(&mut w, "layer.add", json!({"name": "Held"}));
    run_command(&mut w, "layer.assign", json!({"ids": [connector], "layers": ["Held"]}));
    run_command(&mut w, "layer.set", json!({"layer": "Held", "lock": true}));
    w.rest();
    click_on(&mut w, ids[0]);
    assert_eq!(selection(&w), [ids[0]]);
    crate::editing::key(&mut w, egui::Key::Delete, egui::Modifiers::NONE);
    let left = crate::editing::shape_ids(&w);
    assert_eq!(left, [ids[1], ids[2], connector], "the shape is gone and the locked connector stays");
}

/// R34 (a), V39: Assign to Layer on a page with no layer opens New Layer over the Layer dialog at once, whose list is empty and whose All and None are greyed. The prompt's OK
/// lists the layer ticked and the layer is made only by the Layer dialog's OK, in one step; the prompt's Cancel or Escape leaves the Layer dialog open with its empty list.
#[test]
fn assign_to_layer_on_a_page_with_no_layer_opens_new_layer_first() {
    let mut w = edit_window([1280.0, 900.0]);
    let ids = three_shapes(&mut w);
    run_command(&mut w, "edit.select", json!({"ids": [ids[0]]}));
    let steps = undo_len(&w);
    run_command(&mut w, "window.assignLayer", json!({}));
    assert!(w.state().assign_layer_open(), "the Layer dialog opens");
    assert!(new_layer(&w), "and New Layer over it");
    assert_eq!(boxes(&w), "[]", "the list is empty");
    assert!(!usable(&w, "assign.all"), "All is greyed with an empty list");
    assert!(!usable(&w, "assign.none"), "and None");
    for name in ["assign.new", "assign.ok", "assign.cancel"] {
        assert!(usable(&w, name), "{name} is live");
    }
    give_name(&mut w, "L1");
    assert!(!new_layer(&w) && !drawn(&w, "new_layer.ok"), "OK closes New Layer");
    assert_eq!(boxes(&w), r#"[("L1", On)]"#, "and lists the layer ticked");
    assert!(usable(&w, "assign.all") && usable(&w, "assign.none"));
    assert!(layers(&mut w).is_empty(), "the page has no layer until the Layer dialog's OK");
    press(&mut w, "assign.ok");
    w.rest();
    assert!(!w.state().assign_layer_open());
    assert_eq!(layers(&mut w).iter().map(|l| l["name"].clone()).collect::<Vec<_>>(), [json!("L1")]);
    assert_eq!(members(&w, ids[0]).as_deref(), Some("0"), "the rectangle is on it");
    assert_eq!((undo_len(&w), undo_label(&w).as_deref()), (steps + 1, Some("Assign to layer")), "in one step");
    run_command(&mut w, "edit.undo", json!({}));
    assert!(layers(&mut w).is_empty(), "one Undo takes the layer away");
    assert_ne!(members(&w, ids[0]).as_deref(), Some("0"), "and the rectangle off it");

    run_command(&mut w, "edit.select", json!({"ids": [ids[0]]}));
    for cancel in ["Cancel", "Escape"] {
        run_command(&mut w, "window.assignLayer", json!({}));
        assert!(new_layer(&w), "{cancel}: the prompt opens");
        if cancel == "Cancel" {
            press(&mut w, "new_layer.cancel");
            w.rest();
        } else {
            key(&mut w, Key::Escape, Modifiers::NONE);
        }
        assert!(!new_layer(&w), "{cancel} closes New Layer");
        assert!(w.state().assign_layer_open(), "{cancel} leaves the Layer dialog open");
        assert_eq!(boxes(&w), "[]", "{cancel}: with its empty list");
        assert!(!usable(&w, "assign.all") && !usable(&w, "assign.none"), "{cancel}");
        press(&mut w, "assign.cancel");
        w.rest();
        assert!(!w.state().assign_layer_open(), "{cancel}");
    }
    assert!(layers(&mut w).is_empty(), "nothing was made");
}

/// R34 (b), V40: New... in Layer Properties and in the Layer dialog opens the same New Layer dialog (a Layer name box, OK, Cancel and Help). A name the engine refuses is said
/// in it and it stays open.
#[test]
fn new_layer_is_a_dialog_of_its_own_and_a_refused_name_keeps_it_open() {
    let mut w = edit_window([1280.0, 900.0]);
    let ids = three_shapes(&mut w);
    run_command(&mut w, "layer.add", json!({"name": "Old"}));
    run_command(&mut w, "window.layerProperties", json!({}));
    assert!(!new_layer(&w));
    press_new(&mut w, "layers.new");
    assert!(new_layer(&w), "New... opens New Layer");
    for name in ["new_layer.name", "new_layer.ok", "new_layer.cancel", "dialog.help.new_layer"] {
        assert!(drawn(&w, name), "{name} is drawn");
    }
    assert!(!drawn(&w, "layers.new_name"), "and there is no name box under the list");
    give_name(&mut w, "Old");
    assert!(new_layer(&w), "a name the page has is refused, and the dialog stays");
    assert!(drawn(&w, "new_layer.error"));
    assert!(w.state().layers_dialog_error().is_some_and(|e| e.contains("already")), "{:?}", w.state().layers_dialog_error());
    assert_eq!(w.state().layer_properties_names(), ["Old"], "and nothing was added");
    replace_name(&mut w, "Notes");
    assert!(!new_layer(&w), "a free name closes it");
    assert_eq!(w.state().layer_properties_names(), ["Old", "Notes"]);
    assert!(w.state().layer_properties_open());

    // A name of spaces is an empty one; Cancel adds nothing.
    press_new(&mut w, "layers.new");
    give_name(&mut w, "   ");
    assert!(new_layer(&w) && w.state().layers_dialog_error().is_some_and(|e| e.contains("empty")), "{:?}", w.state().layers_dialog_error());
    press(&mut w, "new_layer.cancel");
    w.rest();
    assert!(!new_layer(&w));
    assert_eq!(w.state().layers_dialog_error(), None);
    assert_eq!(w.state().layer_properties_names(), ["Old", "Notes"]);

    // Enter is New Layer's OK and Escape its Cancel: neither reaches the dialog under it.
    press_new(&mut w, "layers.new");
    type_text(&mut w, "Third");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(!new_layer(&w));
    assert!(w.state().layer_properties_open(), "Enter in New Layer is not the OK of Layer Properties");
    assert_eq!(w.state().layer_properties_names(), ["Old", "Notes", "Third"]);
    press_new(&mut w, "layers.new");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(!new_layer(&w) && w.state().layer_properties_open(), "Escape ends New Layer alone");
    press(&mut w, "layers.cancel");
    w.rest();
    assert_eq!(layers(&mut w).len(), 1, "Cancel in Layer Properties makes none of them");

    // The same dialog from the Layer dialog; a layer made there is a name taken too.
    run_command(&mut w, "edit.select", json!({"ids": [ids[0]]}));
    run_command(&mut w, "window.assignLayer", json!({}));
    press_new(&mut w, "assign.new");
    assert!(new_layer(&w) && drawn(&w, "dialog.help.new_layer"));
    give_name(&mut w, "Old");
    assert!(new_layer(&w) && w.state().layers_dialog_error().is_some_and(|e| e.contains("already")));
    assert_eq!(boxes(&w), r#"[("Old", Off)]"#);
    replace_name(&mut w, "Fresh");
    assert!(!new_layer(&w));
    assert_eq!(boxes(&w), r#"[("Old", Off), ("Fresh", On)]"#);
    press_new(&mut w, "assign.new");
    give_name(&mut w, "Fresh");
    assert!(new_layer(&w) && w.state().layers_dialog_error().is_some_and(|e| e.contains("already")));
}

/// R34 (c), V41: Apply is greyed until the draft differs from the page, greyed again once it is applied, and the step it makes is named "Layer Properties".
#[test]
fn apply_is_greyed_until_the_draft_changes_and_the_step_is_named_layer_properties() {
    let mut w = edit_window([1280.0, 900.0]);
    three_shapes(&mut w);
    run_command(&mut w, "layer.add", json!({"name": "Old"}));
    let steps = undo_len(&w);
    run_command(&mut w, "window.layerProperties", json!({}));
    for name in ["layers.remove", "layers.rename", "layers.colour.none", "layers.transparency", "layers.transparency_box", "layers.apply"] {
        assert!(!usable(&w, name), "{name} is greyed with no row chosen and nothing changed");
    }
    assert_eq!(w.get_by_label("Remove unreferenced layers").accesskit_node().toggled(), Some(Toggled::False));
    press(&mut w, "layers.row.0.visible");
    assert!(usable(&w, "layers.apply"), "a change makes Apply live");
    press(&mut w, "layers.row.0.visible");
    assert!(!usable(&w, "layers.apply"), "and taking the change back greys it");
    press(&mut w, "layers.row.0.visible");
    press(&mut w, "layers.apply");
    w.rest();
    assert!(w.state().layer_properties_open(), "Apply keeps the dialog open");
    assert_eq!(layers(&mut w)[0]["visible"], false, "and the page has the change");
    assert!(!usable(&w, "layers.apply"), "Apply is greyed again");
    assert_eq!((undo_len(&w), undo_label(&w).as_deref()), (steps + 1, Some("Layer Properties")));
    press(&mut w, "layers.row.0.visible");
    assert!(usable(&w, "layers.apply"));
    press(&mut w, "layers.cancel");
    w.rest();
    assert_eq!(layers(&mut w)[0]["visible"], false, "Cancel keeps what was applied and drops the rest");
}

/// R34 (e), V42: with no drawing open Home, Editing, Layers is greyed. On a new blank drawing with nothing selected it is live, Layer Properties... is live and
/// Assign to Layer... greyed.
#[test]
fn the_layers_menu_is_greyed_with_no_drawing_and_assign_needs_a_selection() {
    let app = DiacraftApp::new(Session::new(), None).with_inline_pictures(bundled_drawer());
    let mut w = window(app, [1600.0, 900.0]);
    w.rest();
    assert!(!usable(&w, "ribbon.Home.LayersMenu"), "greyed with no drawing");
    run_command(&mut w, "file.new", json!({}));
    assert!(usable(&w, "ribbon.Home.LayersMenu"), "live on a new blank drawing");
    press(&mut w, "ribbon.Home.LayersMenu");
    w.rest();
    assert!(usable(&w, "menu.LayerPropertiesDialog"));
    assert!(!usable(&w, "menu.LayerDialog"), "Assign to Layer... needs a selection");
}

/// R34 (d) as the owner ruled it, V42: Remove on a layer with shapes asks three ways. Cancel keeps the layer, and deleting the layer with its shapes deletes only those that
/// are on that layer alone.
#[test]
fn delete_with_shapes_keeps_a_shape_that_is_on_another_layer_too() {
    let mut w = edit_window([1280.0, 900.0]);
    let ids = three_shapes(&mut w);
    for name in ["A", "B"] {
        run_command(&mut w, "layer.add", json!({"name": name}));
    }
    run_command(&mut w, "layer.assign", json!({"ids": [ids[0]], "layers": ["A"]}));
    run_command(&mut w, "layer.assign", json!({"ids": [ids[1]], "layers": ["A", "B"]}));
    let steps = undo_len(&w);
    run_command(&mut w, "window.layerProperties", json!({}));
    press(&mut w, "layers.row.0.name");
    press(&mut w, "layers.remove");
    for answer in ["layers.remove_with_shapes", "layers.remove_keep", "layers.remove_cancel"] {
        assert!(usable(&w, answer), "the question has its three answers: {answer}");
    }
    press(&mut w, "layers.remove_cancel");
    assert_eq!(w.state().layer_properties_names(), ["A", "B"], "Cancel keeps the layer");
    press(&mut w, "layers.remove");
    press(&mut w, "layers.remove_with_shapes");
    assert_eq!(w.state().layer_properties_names(), ["B"]);
    assert_eq!(shape_ids(&w), ids, "every shape is still on the page");
    press(&mut w, "layers.apply");
    w.rest();
    assert_eq!(layers(&mut w).iter().map(|l| l["name"].clone()).collect::<Vec<_>>(), [json!("B")]);
    assert_eq!(shape_ids(&w), [ids[1], ids[2]], "the shape on A alone is gone, the one on B too is kept");
    assert_eq!(members(&w, ids[1]).as_deref(), Some("0"), "on B alone");
    assert_eq!(undo_len(&w), steps + 1);
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(layers(&mut w).len(), 2);
    assert_eq!(shape_ids(&w), ids);
    assert_eq!(members(&w, ids[1]).as_deref(), Some("0;1"));
}

/// Pictures of the Layers dialogs, written to the folder `LAYERS_SHOTS` names, in a wide and a narrow window: New Layer over the Layer dialog on a page with no layer, the
/// Layer dialog with the layer it named, Layer Properties with Apply greyed, and New Layer refusing a name over it. Not a test of anything.
#[test]
#[ignore = "writes pictures of the Layers dialogs to LAYERS_SHOTS, for a person to look at"]
fn a_look_at_the_layers_dialogs() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("LAYERS_SHOTS").expect("LAYERS_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    for (size, wide) in [([1280.0_f32, 900.0], "wide"), ([640.0, 480.0], "narrow")] {
        let textures = Textures::default();
        let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None).with_inline_pictures(bundled_drawer());
        let mut w = crate::support::fast_window_with(app, size, textures.clone());
        w.rest();
        let ids = three_shapes(&mut w);
        let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{wide}-{name}.png")), paint(w, &textures));
        run_command(&mut w, "edit.select", json!({"ids": [ids[0]]}));
        run_command(&mut w, "window.assignLayer", json!({}));
        shot(&w, "1-prompt-on-a-page-with-no-layer");
        give_name(&mut w, "Walls");
        shot(&w, "2-layer-dialog-after-the-prompt");
        press(&mut w, "assign.cancel");
        w.rest();
        run_command(&mut w, "layer.add", json!({"name": "Walls"}));
        run_command(&mut w, "window.layerProperties", json!({}));
        shot(&w, "3-layer-properties-apply-greyed");
        press_new(&mut w, "layers.new");
        give_name(&mut w, "Walls");
        shot(&w, "4-new-layer-refuses-a-name");
        assert_eq!(w.state().ui_panics(), 0);
    }
}
