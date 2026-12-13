//! The Insert tab's Pictures, Link, Field and Symbol. The pointer and the keyboard are given to egui as a person's would be;
//! what is checked is the drawing the commands changed, the state of the dialogs and what the window did.

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use diacraft_doc::{Owner, SectionKey};
use diacraft_engine::Session;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::{DiacraftApp, FileHost, FilePicker};
use egui::{Key, Modifiers};
use egui_kittest::kittest::Queryable;
use serde_json::{Value as Json, json};

use crate::editing::{click_with, edit_window, edit_window_with, key, shape_ids, type_text};
use crate::support::{Rest, TempDir, Window, press, run_command, window};

/// A PNG of `w` by `h` pixels in `dir`.
fn png_file(dir: &TempDir, name: &str, w: u32, h: u32) -> PathBuf {
    let path = dir.file(name);
    let mut bytes = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut bytes, w, h);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(&vec![160u8; (w * h * 4) as usize]).unwrap();
    }
    std::fs::write(&path, bytes).unwrap();
    path
}

fn state(w: &Window) -> Json {
    w.state().window_state()
}

fn enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

/// A window on a new drawing with one rectangle at (3, 6) that holds `text`, selected, on the Insert tab. → the window and the shape.
fn with_shape(text: &str) -> (Window, u32) {
    let mut w = edit_window([1400.0, 900.0]);
    let id =
        w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 6.0})).unwrap()["id"].as_u64().unwrap() as u32;
    if !text.is_empty() {
        w.state_mut().execute("shape.set_text", &json!({"id": id, "text": text})).unwrap();
    }
    w.state_mut().execute("edit.select", &json!({"ids": [id]})).unwrap();
    run_command(&mut w, "window.tab", json!({"tab": "Insert"}));
    (w, id)
}

fn links_of(w: &mut Window, id: u32) -> Vec<Json> {
    w.state_mut().execute("hyperlink.list", &json!({"id": id})).unwrap()["links"].as_array().unwrap().clone()
}

fn shown_text(w: &Window, id: u32) -> (String, Vec<String>) {
    let v = diacraft_engine::draw::text_view(w.state().session().document().unwrap(), 1, id).unwrap();
    (v.chars, v.fields.iter().map(|f| f.text.clone()).collect())
}

#[test]
fn link_field_and_symbol_need_a_shape_and_pictures_need_only_a_drawing() {
    let mut w = edit_window([1400.0, 900.0]);
    run_command(&mut w, "window.tab", json!({"tab": "Insert"}));
    assert!(!enabled(&w, "ribbon.Insert.HyperlinkInsert"), "Link is greyed out with nothing selected");
    assert!(!enabled(&w, "ribbon.Insert.FieldInsert"), "so is the Field command");
    assert!(!enabled(&w, "ribbon.Insert.SymbolInsertGallery"), "and Symbol");
    assert!(enabled(&w, "ribbon.Insert.FlyoutAnchorInsertPictures"), "Pictures is live with nothing selected");
    let id =
        w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 6.0})).unwrap()["id"].as_u64().unwrap() as u32;
    w.state_mut().execute("edit.select", &json!({"ids": [id]})).unwrap();
    w.rest();
    assert!(
        enabled(&w, "ribbon.Insert.HyperlinkInsert") && enabled(&w, "ribbon.Insert.FieldInsert") && enabled(&w, "ribbon.Insert.SymbolInsertGallery")
    );
    // Two shapes: a field is for one, and a link is added to both.
    let second =
        w.state_mut().execute("shape.drop", &json!({"master": "ellipse", "page": 1, "x": 7.0, "y": 6.0})).unwrap()["id"].as_u64().unwrap() as u32;
    w.state_mut().execute("edit.select", &json!({"ids": [id, second]})).unwrap();
    w.rest();
    assert!(enabled(&w, "ribbon.Insert.HyperlinkInsert") && !enabled(&w, "ribbon.Insert.FieldInsert"));
    assert_eq!(w.state().ui_panics(), 0);
}

// ---- Link ----------------------------------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn the_hyperlinks_dialog_makes_a_link_with_one_hyperlink_set_and_one_undo_step() {
    let (mut w, id) = with_shape("Home");
    let steps = w.state().session().history().unwrap().undo_len();
    press(&mut w, "ribbon.Insert.HyperlinkInsert");
    w.rest();
    assert!(state(&w)["hyperlinks"].is_object(), "the dialog is open: {}", state(&w)["hyperlinks"]);
    assert_eq!(state(&w)["hyperlinks"]["rows"].as_array().unwrap().len(), 1, "a shape with no link starts with one empty row to type in");
    press(&mut w, "links.address");
    type_text(&mut w, "https://example.org/start");
    press(&mut w, "links.description");
    type_text(&mut w, "Start page");
    press(&mut w, "links.ok");
    w.rest();
    assert!(state(&w)["hyperlinks"].is_null(), "OK closes it");
    let links = links_of(&mut w, id);
    assert_eq!(links.len(), 1);
    assert_eq!(
        (links[0]["address"].as_str(), links[0]["description"].as_str(), links[0]["kind"].as_str()),
        (Some("https://example.org/start"), Some("Start page"), Some("web"))
    );
    assert_eq!(w.state().session().history().unwrap().undo_len(), steps + 1, "one step");
    // Opened again it shows the link, New adds a row, Default marks it, Delete takes one away.
    run_command(&mut w, "window.hyperlinks", json!({}));
    assert_eq!(state(&w)["hyperlinks"]["rows"][0]["address"], "https://example.org/start");
    press(&mut w, "links.new");
    press(&mut w, "links.sub_address");
    type_text(&mut w, "Page-1");
    press(&mut w, "links.default");
    assert_eq!(state(&w)["hyperlinks"]["rows"][1]["default"], true, "Default marks the row chosen");
    press(&mut w, "links.ok");
    let links = links_of(&mut w, id);
    assert_eq!(links.len(), 2);
    assert_eq!((links[1]["default"].as_bool(), links[1]["kind"].as_str()), (Some(true), Some("page")), "{links:?}");
    run_command(&mut w, "window.hyperlinks", json!({}));
    press(&mut w, "links.row.0");
    press(&mut w, "links.delete");
    press(&mut w, "links.ok");
    assert_eq!(links_of(&mut w, id).len(), 1, "the first link was taken away");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A row with nothing in it is named by its place in the list, Hyperlink1, and the row New adds is Hyperlink2.
#[test]
fn an_empty_hyperlink_row_is_named_by_its_place_in_the_list() {
    let (mut w, _) = with_shape("");
    run_command(&mut w, "window.hyperlinks", json!({}));
    w.get_by_label("Hyperlink1");
    press(&mut w, "links.new");
    w.get_by_label("Hyperlink2");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn cancel_and_escape_send_nothing_and_a_link_with_no_address_is_no_link() {
    let (mut w, id) = with_shape("");
    let revision = w.state().session().revision();
    run_command(&mut w, "window.hyperlinks", json!({}));
    press(&mut w, "links.address");
    type_text(&mut w, "https://example.org/");
    press(&mut w, "links.cancel");
    assert!(state(&w)["hyperlinks"].is_null());
    run_command(&mut w, "window.hyperlinks", json!({}));
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(state(&w)["hyperlinks"].is_null());
    // OK with the empty row sends a list of no link: nothing changes.
    run_command(&mut w, "window.hyperlinks", json!({}));
    press(&mut w, "links.ok");
    assert!(links_of(&mut w, id).is_empty());
    assert_eq!(w.state().session().revision(), revision, "nothing was changed in the drawing");
    // Ctrl+K opens the dialog.
    key(&mut w, Key::K, Modifiers::COMMAND);
    assert!(state(&w)["hyperlinks"].is_object(), "Ctrl+K");
    run_command(&mut w, "window.hyperlinks", json!({"close": true}));
    assert!(state(&w)["hyperlinks"].is_null());
}

#[test]
fn a_ctrl_click_follows_the_link_of_a_shape_when_nothing_is_selected_and_only_selects_otherwise() {
    let mut w = edit_window([1400.0, 900.0]);
    run_command(&mut w, "page.add", json!({"name": "Second"}));
    run_command(&mut w, "page.select", json!({"id": 1}));
    let page_one = w.state().session().document().unwrap().pages.get(0).unwrap().id;
    let a = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": page_one, "x": 3.0, "y": 6.0})).unwrap()["id"]
        .as_u64()
        .unwrap() as u32;
    let b = w.state_mut().execute("shape.drop", &json!({"master": "ellipse", "page": page_one, "x": 7.0, "y": 6.0})).unwrap()["id"].as_u64().unwrap()
        as u32;
    let c = w.state_mut().execute("shape.drop", &json!({"master": "diamond", "page": page_one, "x": 5.0, "y": 3.0})).unwrap()["id"].as_u64().unwrap()
        as u32;
    w.state_mut().execute("hyperlink.set", &json!({"id": a, "links": [{"sub_address": "Second"}]})).unwrap();
    w.state_mut().execute("hyperlink.set", &json!({"id": b, "links": [{"address": "https://example.org/a b", "description": "Site"}]})).unwrap();
    w.state_mut().execute("hyperlink.set", &json!({"id": c, "links": [{"address": "file:///usr/bin/something"}]})).unwrap();
    w.state_mut().execute("edit.select", &json!({"ids": []})).unwrap();
    w.rest();
    // A web address goes to the system through OpenUrl, spaces written as %20.
    click_with(&mut w, (7.0, 6.0), Modifiers::COMMAND);
    w.rest();
    assert_eq!(state(&w)["openedUrl"], "https://example.org/a%20b");
    assert!(w.state().selection().is_empty(), "a click that follows a link selects nothing");
    // A link of this drawing shows its page.
    click_with(&mut w, (3.0, 6.0), Modifiers::COMMAND);
    w.rest();
    assert_ne!(w.state().session().document().unwrap().pages.get(1).map(|p| p.id), Some(page_one));
    assert!(state(&w)["pageRect"].is_array());
    run_command(&mut w, "page.select", json!({"id": page_one}));
    // A file is not followed: the notice says so in words and nothing is opened.
    let before = state(&w)["openedUrl"].clone();
    click_with(&mut w, (5.0, 3.0), Modifiers::COMMAND);
    w.rest();
    assert_eq!(state(&w)["openedUrl"], before);
    assert!(w.state().notice().is_some_and(|n| n.contains("not followed")), "{:?}", w.state().notice());
    // With a shape selected, a Ctrl+click only adds to the selection.
    w.state_mut().execute("edit.select", &json!({"ids": [a]})).unwrap();
    w.rest();
    let before = state(&w)["openedUrl"].clone();
    click_with(&mut w, (7.0, 6.0), Modifiers::COMMAND);
    assert_eq!(state(&w)["openedUrl"], before, "nothing was opened");
    assert_eq!(w.state().selection(), [a, b].as_slice(), "the shape joined the selection");
    assert_eq!(w.state().ui_panics(), 0);
}

// ---- Link: the Hyperlink picker, Zoom, and the Address's Browse --------------------------------------------------------------------------------------------------------

/// A window on a drawing of Page-1 and Page-2 with a rectangle at (3, 6) of Page-2, selected (the drawing). → the window, the rectangle, and the ids of the two pages.
fn on_page_two() -> (Window, u32, u32, u32) {
    let mut w = edit_window([1400.0, 900.0]);
    run_command(&mut w, "page.add", json!({}));
    let pages: Vec<(u32, String)> = w.state().session().document().unwrap().pages.iter().map(|p| (p.id, p.name.to_string())).collect();
    assert_eq!(pages.iter().map(|p| p.1.as_str()).collect::<Vec<_>>(), ["Page-1", "Page-2"]);
    let (one, two) = (pages[0].0, pages[1].0);
    run_command(&mut w, "page.select", json!({"id": two}));
    let id =
        w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": two, "x": 3.0, "y": 6.0})).unwrap()["id"].as_u64().unwrap() as u32;
    w.state_mut().execute("edit.select", &json!({"ids": [id]})).unwrap();
    w.rest();
    (w, id, one, two)
}

fn links_on(w: &mut Window, page: u32, id: u32) -> Vec<Json> {
    w.state_mut().execute("hyperlink.list", &json!({"id": id, "page": page})).unwrap()["links"].as_array().unwrap().clone()
}

/// Whether a link's row of the shape holds a cell of this name.
fn holds_cell(w: &Window, page: u32, id: u32, name: &str) -> bool {
    let doc = w.state().session().document().unwrap();
    let at = doc.find_shape(Owner::Page(page), id).unwrap();
    let shape = doc.shape(&at).unwrap();
    shape.sheet.section(&SectionKey::new("Hyperlink", None)).unwrap().rows.iter().any(|r| r.cells.get(name).is_some())
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().unwrap().undo_len()
}

/// The Hyperlink picker as the window state says it, `null` when it is not open.
fn picker(w: &Window) -> Json {
    state(w)["hyperlinks"]["target"].clone()
}

fn first_row(w: &Window, key: &str) -> Json {
    state(w)["hyperlinks"]["rows"][0][key].clone()
}

/// Opens one of the picker's two lists and presses the item whose label is `label`.
fn choose(w: &mut Window, list: &str, label: &str) {
    let at = if list == "page" {
        picker(w)["pages"].as_array().unwrap().iter().position(|p| p == label)
    } else {
        picker(w)["zooms"].as_array().unwrap().iter().position(|z| z["label"] == label)
    }
    .unwrap_or_else(|| panic!("the {list} list has no {label}: {}", picker(w)));
    press(w, &format!("link_target.{list}"));
    w.rest();
    press(w, &format!("link_target.{list}.item.{at}"));
    w.rest();
}

fn browse_sub_address(w: &mut Window) {
    press(w, "links.sub_address.browse");
    w.rest();
}

#[test]
fn sub_address_browse_opens_the_hyperlink_picker_and_ok_writes_the_page() {
    let (mut w, id, one, two) = on_page_two();
    let steps = undo_steps(&w);
    key(&mut w, Key::K, Modifiers::COMMAND);
    assert!(picker(&w).is_null(), "the picker is not open yet");
    assert!(w.state().element("links.page").is_none(), "the Page list beside Sub-address is gone");
    browse_sub_address(&mut w);
    let shown = picker(&w);
    assert_eq!(
        (shown["page"].as_str(), shown["shape"].as_str(), shown["zoom"].as_str()),
        (Some("Page-1"), Some(""), Some("Default Zoom")),
        "{shown}"
    );
    assert_eq!(shown["pages"], json!(["Page-1", "Page-2"]), "the drawing's pages in order");
    assert!(w.state().element("dialog.help.hyperlink_target").is_some(), "with its help button");
    assert!(w.state().element("links.ok").is_some(), "the Hyperlinks dialog is open beneath");
    assert_eq!(first_row(&w, "sub_address"), "", "its draft is as it was");
    press(&mut w, "link_target.ok");
    w.rest();
    assert!(picker(&w).is_null(), "OK closes the picker");
    assert_eq!(first_row(&w, "sub_address"), "Page-1");
    assert_eq!(undo_steps(&w), steps, "the picker writes into the draft and sends nothing");
    press(&mut w, "links.ok");
    w.rest();
    let links = links_on(&mut w, two, id);
    assert_eq!(links.len(), 1);
    assert_eq!(
        (links[0]["address"].as_str(), links[0]["sub_address"].as_str(), links[0]["extra_info"].as_str()),
        (Some(""), Some("Page-1"), Some(""))
    );
    assert!(!holds_cell(&w, two, id, "ExtraInfo"), "Default Zoom writes no ExtraInfo");
    assert_eq!(undo_steps(&w), steps + 1, "one step");
    assert_eq!(w.state().session().history().unwrap().next_undo_label(), Some("Insert Hyperlinks"));
    run_command(&mut w, "edit.select", json!({"ids": []}));
    w.rest();
    click_with(&mut w, (3.0, 6.0), Modifiers::COMMAND);
    w.rest();
    assert_eq!(state(&w)["page"].as_u64(), Some(u64::from(one)), "a Ctrl+click on the rectangle shows Page-1");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_shape_name_gives_page_slash_shape_and_the_picker_reopens_on_it() {
    let (mut w, _, _, _) = on_page_two();
    key(&mut w, Key::K, Modifiers::COMMAND);
    browse_sub_address(&mut w);
    choose(&mut w, "page", "Page-2");
    press(&mut w, "link_target.shape");
    type_text(&mut w, "Rectangle");
    press(&mut w, "link_target.ok");
    w.rest();
    assert_eq!(first_row(&w, "sub_address"), "Page-2/Rectangle");
    browse_sub_address(&mut w);
    let shown = picker(&w);
    assert_eq!((shown["page"].as_str(), shown["shape"].as_str()), (Some("Page-2"), Some("Rectangle")), "{shown}");
    press(&mut w, "link_target.shape");
    type_text(&mut w, " and more");
    press(&mut w, "link_target.cancel");
    w.rest();
    assert!(picker(&w).is_null() && state(&w)["hyperlinks"].is_object(), "Cancel closes the picker only");
    assert_eq!(first_row(&w, "sub_address"), "Page-2/Rectangle", "and changes nothing");
    // Escape ends the picker first, then the dialog.
    browse_sub_address(&mut w);
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(picker(&w).is_null() && state(&w)["hyperlinks"].is_object(), "Escape ends the picker");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(state(&w)["hyperlinks"].is_null());
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_zoom_writes_extra_info_and_a_ctrl_click_shows_that_zoom() {
    let (mut w, id, _, two) = on_page_two();
    key(&mut w, Key::K, Modifiers::COMMAND);
    browse_sub_address(&mut w);
    let zooms: Vec<(String, bool)> =
        picker(&w)["zooms"].as_array().unwrap().iter().map(|z| (z["label"].as_str().unwrap().to_owned(), z["enabled"].as_bool().unwrap())).collect();
    let listed: Vec<&str> = zooms.iter().map(|z| z.0.as_str()).collect();
    assert_eq!(listed, ["Default Zoom", "Page", "Width", "50%", "75%", "100%", "150%", "200%", "400%"]);
    assert_eq!(zooms.iter().filter(|z| !z.1).map(|z| z.0.as_str()).collect::<Vec<_>>(), ["Page", "Width"], "greyed until the census reads them");
    press(&mut w, "link_target.zoom");
    w.rest();
    assert!(!enabled(&w, "link_target.zoom.item.1") && !enabled(&w, "link_target.zoom.item.2") && enabled(&w, "link_target.zoom.item.0"));
    key(&mut w, Key::Escape, Modifiers::NONE);
    choose(&mut w, "page", "Page-2");
    choose(&mut w, "zoom", "150%");
    press(&mut w, "link_target.ok");
    w.rest();
    assert_eq!(first_row(&w, "extra_info"), "zoom=150");
    press(&mut w, "links.ok");
    w.rest();
    let links = links_on(&mut w, two, id);
    assert_eq!((links[0]["sub_address"].as_str(), links[0]["extra_info"].as_str()), (Some("Page-2"), Some("zoom=150")));
    run_command(&mut w, "view.zoom", json!({"percent": 50}));
    run_command(&mut w, "edit.select", json!({"ids": []}));
    w.rest();
    click_with(&mut w, (3.0, 6.0), Modifiers::COMMAND);
    w.rest();
    assert_eq!((state(&w)["page"].as_u64(), state(&w)["zoomPercent"].as_f64()), (Some(u64::from(two)), Some(150.0)));
    // Default Zoom takes the zoom away, and the follow keeps the view's zoom.
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    run_command(&mut w, "window.hyperlinks", json!({}));
    browse_sub_address(&mut w);
    assert_eq!(picker(&w)["zoom"], "150%", "the picker shows the link's zoom");
    choose(&mut w, "zoom", "Default Zoom");
    press(&mut w, "link_target.ok");
    w.rest();
    press(&mut w, "links.ok");
    w.rest();
    assert_eq!(links_on(&mut w, two, id)[0]["extra_info"], "");
    run_command(&mut w, "view.zoom", json!({"percent": 75}));
    run_command(&mut w, "edit.select", json!({"ids": []}));
    w.rest();
    click_with(&mut w, (3.0, 6.0), Modifiers::COMMAND);
    w.rest();
    assert_eq!(state(&w)["zoomPercent"].as_f64(), Some(75.0), "no ExtraInfo: the view's zoom stays");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_zoom_with_a_shape_puts_the_shape_in_the_middle_of_the_view() {
    let (mut w, id, one, two) = on_page_two();
    run_command(&mut w, "page.select", json!({"id": one}));
    let from =
        w.state_mut().execute("shape.drop", &json!({"master": "diamond", "page": one, "x": 2.0, "y": 2.0})).unwrap()["id"].as_u64().unwrap() as u32;
    let link = json!({"sub_address": format!("Page-2/Sheet.{id}"), "extra_info": "zoom=200"});
    w.state_mut().execute("hyperlink.set", &json!({"id": from, "page": one, "links": [link]})).unwrap();
    w.state_mut().execute("edit.select", &json!({"ids": []})).unwrap();
    w.rest();
    click_with(&mut w, (2.0, 2.0), Modifiers::COMMAND);
    w.rest();
    assert_eq!((state(&w)["page"].as_u64(), state(&w)["zoomPercent"].as_f64()), (Some(u64::from(two)), Some(200.0)));
    assert_eq!(w.state().selection(), [id].as_slice(), "the shape the link names is selected, as before");
    let middle = w.state().element("canvas").unwrap().rect.center();
    let shape = w.state().screen_point_at((3.0, 6.0)).unwrap();
    assert!((shape - middle).length() < 2.0, "the shape is in the middle of the view: {shape:?} and {middle:?}");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_link_to_a_shape_the_page_does_not_hold_shows_the_page_and_says_so() {
    let (mut w, id, one, two) = on_page_two();
    w.state_mut().execute("hyperlink.set", &json!({"id": id, "page": two, "links": [{"sub_address": "Page-1/Nobody"}]})).unwrap();
    w.state_mut().execute("edit.select", &json!({"ids": []})).unwrap();
    w.rest();
    click_with(&mut w, (3.0, 6.0), Modifiers::COMMAND);
    w.rest();
    assert_eq!(state(&w)["page"].as_u64(), Some(u64::from(one)), "the page is shown");
    assert!(w.state().notice().is_some_and(|n| n.contains("no shape") && n.contains("Nobody")), "{:?}", w.state().notice());
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_links_extra_info_is_kept_unless_the_picker_changes_its_zoom() {
    let (mut w, id, _, two) = on_page_two();
    let set = |w: &mut Window, extra: &str| {
        let links = json!([{"name": "Row_1", "sub_address": "Page-1", "extra_info": extra}]);
        w.state_mut().execute("hyperlink.set", &json!({"id": id, "page": two, "links": links})).unwrap();
    };
    w.state_mut().execute("hyperlink.set", &json!({"id": id, "page": two, "links": [{"sub_address": "Page-1"}]})).unwrap();
    set(&mut w, "x=41&y=7");
    let stored = |w: &mut Window| links_on(w, two, id)[0]["extra_info"].as_str().unwrap().to_owned();
    // The dialog carries the cell and OK keeps it.
    run_command(&mut w, "window.hyperlinks", json!({}));
    assert_eq!(first_row(&w, "extra_info"), "x=41&y=7");
    press(&mut w, "links.description");
    type_text(&mut w, "Notes");
    press(&mut w, "links.ok");
    w.rest();
    assert_eq!(stored(&mut w), "x=41&y=7");
    // The picker opened and closed with OK, Zoom not touched, keeps what is no zoom.
    run_command(&mut w, "window.hyperlinks", json!({}));
    browse_sub_address(&mut w);
    assert_eq!(picker(&w)["zoom"], "Default Zoom");
    press(&mut w, "link_target.ok");
    w.rest();
    press(&mut w, "links.ok");
    w.rest();
    assert_eq!(stored(&mut w), "x=41&y=7");
    // A zoom that is not one of the list's is shown and kept.
    set(&mut w, "zoom=80");
    run_command(&mut w, "window.hyperlinks", json!({}));
    browse_sub_address(&mut w);
    assert_eq!(picker(&w)["zoom"], "80%");
    press(&mut w, "link_target.ok");
    w.rest();
    press(&mut w, "links.ok");
    w.rest();
    assert_eq!(stored(&mut w), "zoom=80");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn link_is_greyed_with_no_drawing() {
    let app = DiacraftApp::new(Session::new(), None).with_inline_pictures(bundled_drawer());
    let mut w = window(app, [1400.0, 900.0]);
    w.rest();
    run_command(&mut w, "window.tab", json!({"tab": "Insert"}));
    assert!(!enabled(&w, "ribbon.Insert.HyperlinkInsert"), "Link is greyed with no drawing open");
    assert!(w.state_mut().execute("window.hyperlinks", &json!({})).is_err(), "and the command is refused");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A chooser that answers each of `answers` in turn.
fn chooser_of(answers: Vec<Option<PathBuf>>) -> FilePicker {
    let answers = Mutex::new(VecDeque::from(answers));
    Arc::new(move || answers.lock().unwrap().pop_front().flatten())
}

fn choose_local_file(w: &mut Window) {
    press(w, "links.address.browse");
    w.rest();
    press(w, "links.address.browse.local");
    w.rest();
}

#[test]
fn local_file_puts_the_chosen_path_into_address_and_opens_nothing() {
    let dir = TempDir::new("link-file");
    let target = dir.file("target.txt");
    std::fs::write(&target, "words").unwrap();
    let picked = chooser_of(vec![Some(target.clone()), None]);
    let mut w = edit_window_with([1400.0, 900.0], |app| app.with_link_file_picker(picked));
    let id =
        w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 6.0})).unwrap()["id"].as_u64().unwrap() as u32;
    w.state_mut().execute("edit.select", &json!({"ids": [id]})).unwrap();
    w.rest();
    key(&mut w, Key::K, Modifiers::COMMAND);
    press(&mut w, "links.address.browse");
    w.rest();
    assert!(!enabled(&w, "links.address.browse.internet"), "Internet Address... is greyed until the census reads it");
    assert!(enabled(&w, "links.address.browse.local"));
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(state(&w)["hyperlinks"].is_object(), "Escape closed the menu and not the dialog");
    choose_local_file(&mut w);
    let path = target.to_str().unwrap();
    assert_eq!(first_row(&w, "address"), path, "the full path");
    assert!(state(&w)["hyperlinks"].is_object(), "the Hyperlinks dialog is still open");
    assert!(!enabled(&w, "links.relative_path"), "the box stays greyed");
    assert!(state(&w)["openedUrl"].is_null(), "nothing was opened");
    assert!(state(&w)["fileDialog"].is_null(), "the chooser is closed");
    // Cancel in the chooser changes nothing.
    choose_local_file(&mut w);
    assert_eq!(first_row(&w, "address"), path);
    press(&mut w, "links.ok");
    w.rest();
    let links = links_of(&mut w, id);
    assert_eq!((links.len(), links[0]["address"].as_str()), (1, Some(path)));
    assert!(state(&w)["openedUrl"].is_null());
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn local_file_is_greyed_in_the_browser_version() {
    let host: Arc<dyn FileHost> = crate::file_host::Page::new();
    let picked = chooser_of(Vec::new());
    let mut w = edit_window_with([1400.0, 900.0], |app| app.with_file_host(host).with_link_file_picker(picked));
    let id =
        w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 6.0})).unwrap()["id"].as_u64().unwrap() as u32;
    w.state_mut().execute("edit.select", &json!({"ids": [id]})).unwrap();
    w.rest();
    run_command(&mut w, "window.hyperlinks", json!({}));
    press(&mut w, "links.address.browse");
    w.rest();
    assert!(!enabled(&w, "links.address.browse.local"), "a browser gives no path");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_relative_path_box_is_greyed_on_a_drawing_never_saved() {
    let (mut w, _) = with_shape("");
    run_command(&mut w, "window.hyperlinks", json!({}));
    w.get_by_label("Use relative path for hyperlink");
    assert!(!enabled(&w, "links.relative_path"));
    run_command(&mut w, "window.hyperlinks", json!({"close": true}));
    // Provisional, until the census reads the box on a saved drawing: greyed there too.
    let dir = TempDir::new("link-relative");
    let path = dir.file("a.diacraft");
    w.state_mut().execute("file.save_as", &json!({"path": path.to_str().unwrap()})).unwrap();
    w.rest();
    run_command(&mut w, "window.hyperlinks", json!({}));
    assert!(!enabled(&w, "links.relative_path"));
    assert_eq!(w.state().ui_panics(), 0);
}

// ---- Field ---------------------------------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn the_field_dialog_lists_the_categories_shows_a_sample_and_puts_the_field_in_the_text() {
    let (mut w, id) = with_shape("Page ");
    press(&mut w, "ribbon.Insert.FieldInsert");
    w.rest();
    assert!(state(&w)["field"].is_object());
    for category in ["custom", "date_time", "document", "geometry", "object", "page", "shape_data", "user_cell"] {
        assert!(w.state().element(&format!("field.category.{category}")).is_some(), "{category}");
    }
    press(&mut w, "field.category.page");
    press(&mut w, "field.field.page_number");
    assert_eq!(
        (state(&w)["field"]["category"].as_str(), state(&w)["field"]["field"].as_str(), state(&w)["field"]["sample"].as_str()),
        (Some("page"), Some("page_number"), Some("1"))
    );
    let steps = w.state().session().history().unwrap().undo_len();
    press(&mut w, "field.ok");
    assert!(state(&w)["field"].is_null());
    assert_eq!(shown_text(&w, id), ("Page ".to_owned(), vec!["1".to_owned()]));
    assert_eq!(w.state().session().history().unwrap().undo_len(), steps + 1, "one step");
    // A custom formula shows its sample, and one that gives an error cannot be inserted.
    run_command(&mut w, "window.field", json!({}));
    press(&mut w, "field.category.custom");
    press(&mut w, "field.formula");
    type_text(&mut w, "2+3");
    assert_eq!(state(&w)["field"]["sample"], "5");
    type_text(&mut w, "/0");
    assert_eq!(state(&w)["field"]["sample"], "", "the sample of 2+3/0 is an error");
    assert!(state(&w)["field"]["sampleError"].as_str().unwrap().contains("#DIV/0!"), "{}", state(&w)["field"]);
    assert!(!enabled(&w, "field.ok"), "OK is greyed out while the sample is an error");
    press(&mut w, "field.cancel");
    assert!(state(&w)["field"].is_null());
    assert_eq!(shown_text(&w, id).1.len(), 1, "Cancel put nothing in");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Escape closes the innermost open thing first: an open Data Format list closes and the dialog stays, and a second Escape closes the dialog.
#[test]
fn escape_closes_the_open_format_list_before_the_field_dialog() {
    let (mut w, _) = with_shape("Page ");
    press(&mut w, "ribbon.Insert.FieldInsert");
    w.rest();
    assert!(state(&w)["field"].is_object());
    press(&mut w, "field.format");
    assert!(egui::Popup::is_any_open(&w.ctx), "the Data Format list is open");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(!egui::Popup::is_any_open(&w.ctx), "the list is closed");
    assert!(state(&w)["field"].is_object(), "the dialog stays");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(state(&w)["field"].is_null(), "the second Escape closes the dialog");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_field_goes_where_the_caret_of_the_open_text_box_is_and_the_box_opens_again() {
    let (mut w, id) = with_shape("ab");
    key(&mut w, Key::F2, Modifiers::NONE);
    assert_eq!(state(&w)["editingText"], true);
    // The box holds the text selected: Home puts the caret before the first letter, Right one after it.
    key(&mut w, Key::Home, Modifiers::NONE);
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    run_command(&mut w, "window.field", json!({}));
    assert_eq!(state(&w)["field"]["at"], 1, "the field goes where the caret was");
    press(&mut w, "field.category.page");
    press(&mut w, "field.field.page_number");
    press(&mut w, "field.ok");
    assert_eq!(shown_text(&w, id), ("ab".to_owned(), vec!["1".to_owned()]));
    let at = diacraft_engine::draw::text_view(w.state().session().document().unwrap(), 1, id).unwrap().fields[0].at;
    assert_eq!(at, 1, "between the two letters");
    assert_eq!(state(&w)["editingText"], true, "the box is open again");
}

// ---- Symbol --------------------------------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_symbol_of_the_menu_goes_in_at_the_end_of_the_text_of_the_shape_selected() {
    let (mut w, id) = with_shape("Cost 5");
    press(&mut w, "ribbon.Insert.SymbolInsertGallery");
    w.rest();
    press(&mut w, "menu.SymbolEuro");
    assert_eq!(shown_text(&w, id).0, "Cost 5\u{20ac}");
    run_command(&mut w, "window.symbol", json!({"text": "\u{b0}"}));
    assert_eq!(shown_text(&w, id).0, "Cost 5\u{20ac}\u{b0}");
    let refused = w.state_mut().execute("window.symbol", &json!({"text": ""})).unwrap_err().to_string();
    assert!(refused.contains("text"), "{refused}");
    // A text box that is open: the characters selected are replaced.
    key(&mut w, Key::F2, Modifiers::NONE);
    key(&mut w, Key::Home, Modifiers::NONE);
    key(&mut w, Key::ArrowRight, Modifiers::SHIFT);
    run_command(&mut w, "window.symbol", json!({"text": "\u{3a9}"}));
    assert_eq!(shown_text(&w, id).0, "\u{3a9}ost 5\u{20ac}\u{b0}", "the C was replaced");
    assert_eq!(state(&w)["editingText"], true);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_symbol_dialog_picks_a_character_of_a_set_and_inserts_it() {
    let (mut w, id) = with_shape("x");
    press(&mut w, "ribbon.Insert.SymbolInsertGallery");
    w.rest();
    press(&mut w, "menu.SymbolsDialog");
    assert!(state(&w)["symbols"].is_object());
    assert!(!enabled(&w, "symbol.insert"), "nothing is chosen");
    press(&mut w, "symbol.set.greek");
    press(&mut w, "symbol.char.03A9");
    assert_eq!(state(&w)["symbols"]["selected"], "\u{3a9}");
    press(&mut w, "symbol.insert");
    assert!(state(&w)["symbols"].is_null());
    assert_eq!(shown_text(&w, id).0, "x\u{3a9}");
    // Close and Escape put nothing in.
    run_command(&mut w, "window.symbols", json!({}));
    press(&mut w, "symbol.char.00A9");
    press(&mut w, "symbol.close");
    assert_eq!(shown_text(&w, id).0, "x\u{3a9}");
    run_command(&mut w, "window.symbols", json!({}));
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(state(&w)["symbols"].is_null());
    assert_eq!(w.state().ui_panics(), 0);
}

// ---- Pictures ------------------------------------------------------------------------------------------------------------------------------------------------------------

/// A chooser that answers `path` at once, as the native dialog does when a file is picked.
fn chooser(path: Option<PathBuf>) -> FilePicker {
    Arc::new(move || path.clone())
}

#[test]
fn pictures_shows_the_chooser_and_the_file_chosen_becomes_a_selected_picture() {
    let dir = TempDir::new("insert-picture");
    let file = png_file(&dir, "logo.png", 96, 48);
    let mut w = edit_window_with([1400.0, 900.0], |app| app.with_picture_picker(chooser(Some(file.clone()))));
    run_command(&mut w, "window.tab", json!({"tab": "Insert"}));
    press(&mut w, "ribbon.Insert.FlyoutAnchorInsertPictures");
    w.rest();
    press(&mut w, "menu.PictureInsertFromFile");
    w.rest();
    let ids = shape_ids(&w);
    assert_eq!(ids.len(), 1, "the picture is a shape");
    assert_eq!(w.state().selection(), ids.as_slice(), "and the selection");
    let shape = w.state().session().document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().clone();
    assert_eq!(shape.kind, diacraft_doc::ShapeType::Foreign);
    assert!(shape.foreign.as_ref().unwrap().picture.is_some());
    assert_eq!(state(&w)["pictureDialog"], false);
    // A chooser that was cancelled inserts nothing.
    let mut w = edit_window_with([1400.0, 900.0], |app| app.with_picture_picker(chooser(None)));
    run_command(&mut w, "window.insertPicture", json!({}));
    assert!(shape_ids(&w).is_empty());
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_picture_by_path_needs_no_dialog_and_what_cannot_be_inserted_is_said_in_words() {
    let dir = TempDir::new("insert-picture");
    let mut w = edit_window([1400.0, 900.0]);
    run_command(&mut w, "window.insertPicture", json!({"path": png_file(&dir, "a.png", 8, 8).to_str().unwrap()}));
    assert_eq!(shape_ids(&w).len(), 1);
    // A GIF is kept and drawn as a placeholder, and the notice says so.
    let gif = dir.file("a.gif");
    std::fs::write(&gif, [b"GIF89a".as_slice(), &[8, 0, 8, 0, 0, 0, 0, 0x3b]].concat()).unwrap();
    run_command(&mut w, "window.insertPicture", json!({"path": gif.to_str().unwrap()}));
    assert_eq!(shape_ids(&w).len(), 2);
    assert!(w.state().notice().is_some_and(|n| n.contains("GIF") && n.contains("placeholder")), "{:?}", w.state().notice());
    // A file that is no picture is refused in the engine's words, and the drawing is as it was.
    let text = dir.file("notes.png");
    std::fs::write(&text, "words, not a picture").unwrap();
    let refused = w.state_mut().execute("window.insertPicture", &json!({"path": text.to_str().unwrap()})).unwrap_err().to_string();
    assert!(refused.contains("not a picture"), "{refused}");
    assert_eq!(shape_ids(&w).len(), 2);
    // With no chooser in the build, the command without a path says so.
    let refused = w.state_mut().execute("window.insertPicture", &json!({})).unwrap_err().to_string();
    assert!(refused.contains("no file dialog"), "{refused}");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Pictures of the Hyperlinks dialog, the Address's Browse menu, the Hyperlink picker and its Zoom list, written to the folder `LINK_SHOTS` names, in a wide and a narrow window. Not a test
/// of anything.
#[test]
#[ignore = "writes pictures of the link dialogs to LINK_SHOTS, for a person to look at"]
fn a_look_at_the_link_dialogs() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = PathBuf::from(std::env::var_os("LINK_SHOTS").expect("LINK_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    for (size, wide) in [([1280.0, 900.0], "wide"), ([640.0, 480.0], "narrow")] {
        let textures = Textures::default();
        let picked = chooser_of(vec![Some(PathBuf::from("/home/someone/Documents/drawings and reports/a very long folder name/target.txt"))]);
        let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None)
            .with_inline_pictures(bundled_drawer())
            .with_link_file_picker(picked);
        let mut w = crate::support::fast_window_with(app, size, textures.clone());
        w.rest();
        run_command(&mut w, "page.add", json!({}));
        let id = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 4.0})).unwrap()["id"].as_u64().unwrap();
        run_command(&mut w, "edit.select", json!({"ids": [id]}));
        let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{wide}-{name}.png")), paint(w, &textures));
        run_command(&mut w, "window.hyperlinks", json!({}));
        w.rest();
        shot(&w, "1-hyperlinks-dialog");
        press(&mut w, "links.address.browse");
        w.rest();
        shot(&w, "2-address-browse-menu");
        press(&mut w, "links.address.browse.local");
        w.rest();
        shot(&w, "3-address-from-a-local-file");
        browse_sub_address(&mut w);
        shot(&w, "4-hyperlink-picker");
        press(&mut w, "link_target.zoom");
        w.rest();
        shot(&w, "5-zoom-list");
        assert_eq!(w.state().ui_panics(), 0);
    }
}
