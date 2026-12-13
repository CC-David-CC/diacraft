//! In the window: Convert to Group from the Home tab's Group menu, the Developer tab's and the right-click menu, a file dropped on the desktop window and
//! `window.dropFiles`. The rows are; the engine's side is `engine/tests/it/svg_import.rs`.

use std::path::PathBuf;

use diacraft_testkit::picture::{SVG_BLURRED, SVG_GROUPED, SVG_SHAPES};
use diacraft_ui_egui::{DiacraftApp, DocumentOpens, start_session};
use egui::{Event, Modifiers, Pos2};
use serde_json::{Value, json};

use crate::editing::{at, edit_window, edit_window_with, shape_ids};
use crate::support::{Rest, TempDir, Window, call, click, controlled, move_to, run_command};

fn write(dir: &TempDir, name: &str, bytes: &[u8]) -> PathBuf {
    let path = dir.file(name);
    std::fs::write(&path, bytes).unwrap();
    path
}

fn png(w: u32, h: u32) -> Vec<u8> {
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, w, h);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(&vec![120u8; (w * h * 4) as usize]).unwrap();
    }
    out
}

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

fn hit(w: &mut Window, name: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, at);
    w.rest();
}

fn enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

/// A window on a US Letter landscape page with a picture of the SVG in the middle, selected as Insert, Pictures leaves it.
fn with_picture(dir: &TempDir, name: &str, svg: &[u8]) -> Window {
    let mut w = edit_window([1280.0, 900.0]);
    let path = write(dir, name, svg);
    run_command(&mut w, "window.insertPicture", json!({"path": path}));
    w.rest();
    assert_eq!(w.state().selection().len(), 1, "the picture is selected");
    w
}

fn kinds(w: &Window) -> Vec<diacraft_engine::doc::ShapeType> {
    w.state().session().document().unwrap().pages.get(0).unwrap().shapes.iter().map(|s| s.kind.clone()).collect()
}

#[test]
fn v37_the_group_menus_convert_a_selected_svg_picture() {
    let dir = TempDir::new("svg-menu");
    let mut w = with_picture(&dir, "grouped.svg", SVG_GROUPED);
    let picture = w.state().selection()[0];
    // Home, Arrange, Group.
    hit(&mut w, "ribbon.Home.ObjectsGroupMenu");
    assert!(enabled(&w, "menu.ObjectsConvertToGroup"));
    hit(&mut w, "menu.ObjectsConvertToGroup");
    assert_eq!(kinds(&w), [diacraft_engine::doc::ShapeType::Group]);
    assert_eq!(w.state().selection(), shape_ids(&w).as_slice(), "the group is selected");
    assert!(!shape_ids(&w).contains(&picture));
    run_command(&mut w, "edit.undo", json!({}));
    w.rest();
    // Developer, Shape Design, Group.
    run_command(&mut w, "edit.select", json!({"ids": [picture]}));
    run_command(&mut w, "window.developer", json!({"on": true}));
    run_command(&mut w, "window.tab", json!({"tab": "Developer"}));
    w.rest();
    hit(&mut w, "ribbon.Developer.ObjectsGroupMenu");
    assert!(enabled(&w, "menu.ObjectsConvertToGroup"));
    hit(&mut w, "menu.ObjectsConvertToGroup");
    assert_eq!(kinds(&w), [diacraft_engine::doc::ShapeType::Group]);
    run_command(&mut w, "edit.undo", json!({}));
    run_command(&mut w, "window.tab", json!({"tab": "Home"}));
    run_command(&mut w, "edit.select", json!({"ids": [picture]}));
    w.rest();
    // The right-click menu's Group submenu.
    let middle = at(&w, 5.5, 4.25);
    right_click(&mut w, middle);
    hit(&mut w, "menu.CanvasGroupMenu");
    assert!(enabled(&w, "menu.ObjectsConvertToGroup"));
    hit(&mut w, "menu.ObjectsConvertToGroup");
    assert_eq!(kinds(&w), [diacraft_engine::doc::ShapeType::Group]);
}

/// Convert to Group renders live for a rectangle, and a click makes it a group of no members, the very shape, still selected. For a PNG picture it renders
/// live too, and the click is refused in words and leaves the picture.
#[test]
fn v37_the_convert_row_converts_a_rectangle_alone_and_refuses_a_png_alone_in_words() {
    let dir = TempDir::new("svg-live");
    let mut w = with_picture(&dir, "a.png", &png(200, 100));
    let picture = w.state().selection()[0];
    hit(&mut w, "ribbon.Home.ObjectsGroupMenu");
    assert!(enabled(&w, "menu.ObjectsGroup"), "a PNG alone");
    assert!(enabled(&w, "menu.ObjectsConvertToGroup"), "a PNG alone");
    hit(&mut w, "menu.ObjectsConvertToGroup");
    let notice = w.state().notice().unwrap_or_default().to_owned();
    assert!(notice.contains("is a PNG: Convert to Group converts only SVG pictures"), "{notice}");
    assert_eq!(w.state().selection(), [picture]);
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[3.0, 3.0], [5.0, 5.0]]}));
    run_command(&mut w, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[6.0, 3.0], [8.0, 5.0]]}));
    let ids = shape_ids(&w);
    run_command(&mut w, "edit.select", json!({"ids": [ids[0]]}));
    w.rest();
    hit(&mut w, "ribbon.Home.ObjectsGroupMenu");
    assert!(enabled(&w, "menu.ObjectsGroup"), "a rectangle alone");
    assert!(enabled(&w, "menu.ObjectsConvertToGroup"), "a rectangle alone");
    hit(&mut w, "menu.ObjectsConvertToGroup");
    assert_eq!(shape_ids(&w), ids, "the very shapes, none added");
    assert_eq!(kinds(&w), [diacraft_engine::doc::ShapeType::Group, diacraft_engine::doc::ShapeType::Shape]);
    assert_eq!(w.state().selection(), [ids[0]], "still selected");
    // It is a group now, so the menu offers neither Group nor Convert to Group for it alone.
    hit(&mut w, "ribbon.Home.ObjectsGroupMenu");
    assert!(!enabled(&w, "menu.ObjectsGroup") && !enabled(&w, "menu.ObjectsConvertToGroup"), "a group alone");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn v37_a_refused_conversion_says_why_in_the_status_bar_and_keeps_the_picture() {
    let (mut w, tx) = controlled();
    call(&mut w, &tx, "engine.execute", json!({"command": "file.new", "params": {}})).unwrap();
    let dir = TempDir::new("svg-refused");
    let path = write(&dir, "blur.svg", SVG_BLURRED);
    call(&mut w, &tx, "engine.execute", json!({"command": "window.insertPicture", "params": {"path": path}})).unwrap();
    let picture = w.state().selection()[0];
    let said = call(&mut w, &tx, "engine.execute", json!({"command": "arrange.convert_to_group"})).unwrap_err();
    assert!(said.contains("cannot be converted") && said.contains("filter"), "{said}");
    w.rest();
    let notice = w.state().notice().unwrap_or_default().to_owned();
    assert!(notice.contains("cannot be converted"), "{notice}");
    assert_eq!(w.state().selection(), [picture]);
}

/// A window of the desktop's, with the queue that holds what is dropped on it.
fn dropped_window(opens: &DocumentOpens, size: [f32; 2]) -> Window {
    let mut w = egui_kittest::Harness::builder()
        .with_size(size)
        .build_eframe(|cc| DiacraftApp::new(start_session(), None).with_document_opens(opens.clone(), &cc.egui_ctx));
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    w.rest();
    w
}

fn pictures(w: &Window) -> Vec<(f64, f64, f64, f64)> {
    let doc = w.state().session().document().unwrap();
    doc.pages
        .get(0)
        .unwrap()
        .shapes
        .iter()
        .filter(|s| s.foreign.is_some())
        .map(|s| {
            let n = |name: &str| s.sheet.cells.get(name).and_then(|c| c.value.as_ref()).and_then(diacraft_engine::doc::Value::number).unwrap();
            (n("PinX"), n("PinY"), n("Width"), n("Height"))
        })
        .collect()
}

/// V27 on the desktop: a dropped picture is placed at the middle of the part of the page the window shows, selected, one undo step, asking nothing; a drawing among them opens in its turn.
#[test]
fn v27_a_picture_dropped_on_the_window_is_placed_and_a_drawing_opens_in_its_turn() {
    let dir = TempDir::new("svg-drop");
    let svg = write(&dir, "a.svg", SVG_SHAPES);
    let picture = write(&dir, "b.png", &png(200, 100));
    let drawing = dir.file("plan.diacraft");
    let opens = DocumentOpens::default();
    let mut w = dropped_window(&opens, [1280.0, 900.0]);
    // The drawing has an unsaved change, and a picture asks nothing about it.
    run_command(&mut w, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[0.5, 0.5], [1.5, 1.5]]}));
    let mut other = diacraft_engine::Session::new();
    other.execute("file.new", &json!({})).unwrap();
    other.execute("file.save_as", &json!({"path": drawing})).unwrap();
    let steps = w.state().session().history().unwrap().undo_len();
    let middle = {
        let (low, high) = w.state_mut().visible_page_part().expect("the page is drawn");
        ((low.0 + high.0) / 2.0, (low.1 + high.1) / 2.0)
    };
    opens.push_dropped(&svg);
    opens.push_dropped(&picture);
    w.rest();
    assert!(!w.state().prompt_open(), "no question about unsaved changes");
    let shown = pictures(&w);
    assert_eq!(shown.len(), 2, "{shown:?}");
    assert!((shown[0].2 - 400.0 / 96.0).abs() < 1e-6 && (shown[0].3 - 200.0 / 96.0).abs() < 1e-6, "{shown:?}");
    assert!((shown[1].2 - 200.0 / 96.0).abs() < 1e-6 && (shown[1].3 - 100.0 / 96.0).abs() < 1e-6, "{shown:?}");
    assert!((shown[0].0 - middle.0).abs() < 0.05 && (shown[0].1 - middle.1).abs() < 0.05, "{shown:?} {middle:?}");
    assert_eq!(w.state().session().history().unwrap().undo_len(), steps + 2, "one step each");
    assert_eq!(w.state().selection().len(), 1, "the last is selected");
    // A drawing is opened, with its question since there are unsaved changes.
    opens.push_dropped(&drawing);
    w.rest();
    assert!(w.state().prompt_open(), "the unsaved-changes question");
}

#[test]
fn v27_a_text_file_dropped_is_refused_in_the_opens_words() {
    let dir = TempDir::new("svg-drop-text");
    let text = write(&dir, "notes.txt", b"words");
    let opens = DocumentOpens::default();
    let mut w = dropped_window(&opens, [1280.0, 900.0]);
    opens.push_dropped(&text);
    let mut tries = 0;
    while w.state().open_error().is_none() && tries < 200 {
        w.step();
        std::thread::sleep(std::time::Duration::from_millis(5));
        tries += 1;
    }
    assert!(w.state().open_error().is_some(), "file.open's refusal");
    assert!(pictures(&w).is_empty());
}

/// `window.dropFiles` with no point.
#[test]
fn v30_drop_files_places_pictures_opens_drawings_and_refuses_past_eight() {
    let (mut w, tx) = controlled();
    call(&mut w, &tx, "engine.execute", json!({"command": "file.new", "params": {}})).unwrap();
    let dir = TempDir::new("svg-dropfiles");
    let svg = write(&dir, "a.svg", SVG_SHAPES);
    let vsdx = write(&dir, "plans.vsdx", &crate::fixture::two_pages_vsdx());
    let answer: Value = call(&mut w, &tx, "engine.execute", json!({"command": "window.dropFiles", "params": {"paths": [svg, vsdx]}})).unwrap();
    assert_eq!(answer["placed"].as_array().unwrap().len(), 1, "{answer}");
    assert!(answer["placed"][0]["id"].is_u64() && answer["placed"][0]["page"].is_u64(), "{answer}");
    assert_eq!(answer["opened"], json!([vsdx]), "{answer}");
    assert_eq!(answer["refused"], json!([]), "{answer}");
    // Nine paths: eight taken, the ninth refused.
    let nine: Vec<&PathBuf> = std::iter::repeat_n(&svg, 9).collect();
    let answer = call(&mut w, &tx, "engine.execute", json!({"command": "window.dropFiles", "params": {"paths": nine}})).unwrap();
    assert_eq!(answer["placed"].as_array().unwrap().len(), 8, "{answer}");
    assert_eq!(answer["refused"].as_array().unwrap().len(), 1, "{answer}");
    // A point goes with the other.
    let bad = call(&mut w, &tx, "engine.execute", json!({"command": "window.dropFiles", "params": {"paths": [svg], "x": 1.0}}));
    assert!(bad.is_err_and(|why| why.contains("together")));
}

/// A path outside the read roots is refused in the roots' words.
#[test]
fn v30_drop_files_keeps_to_the_read_roots() {
    let dir = TempDir::new("svg-roots");
    let inside = dir.path().join("in");
    std::fs::create_dir_all(&inside).unwrap();
    let outside = write(&dir, "out.svg", SVG_SHAPES);
    let roots = diacraft_engine::file_access::AutomationRoots::new(&[inside.as_path()], &[]).unwrap();
    let (mut w, tx) = crate::support::controlled_with(move |app| app.with_automation_roots(roots));
    call(&mut w, &tx, "engine.execute", json!({"command": "file.new", "params": {}})).unwrap();
    let answer = call(&mut w, &tx, "engine.execute", json!({"command": "window.dropFiles", "params": {"paths": [outside]}})).unwrap();
    assert_eq!(answer["placed"], json!([]), "{answer}");
    assert_eq!(answer["refused"].as_array().unwrap().len(), 1, "{answer}");
}

/// A point of the browser's drop: the middle of the picture goes under it.
#[test]
fn a_drop_with_a_point_puts_the_middle_under_it() {
    let dir = TempDir::new("svg-point");
    let svg = write(&dir, "a.svg", SVG_SHAPES);
    let mut w = edit_window_with([1280.0, 900.0], |app| app);
    let over = at(&w, 3.0, 6.0);
    run_command(&mut w, "window.dropFiles", json!({"paths": [svg], "x": over.x, "y": over.y}));
    w.rest();
    let shown = pictures(&w);
    assert!((shown[0].0 - 3.0).abs() < 0.02 && (shown[0].1 - 6.0).abs() < 0.02, "{shown:?}");
}

/// Pictures of the Group menu, the group made, a drop and a placeholder, written to the folder `SVGIMPORT_DUMP` names, for a person to look at. Not a test of anything.
#[test]
#[ignore = "writes pictures to SVGIMPORT_DUMP, for a person to look at"]
fn a_look_at_the_svg_picture_the_menu_and_the_group() {
    use crate::stencils::{Textures, paint, save_png};
    let out = PathBuf::from(std::env::var_os("SVGIMPORT_DUMP").expect("SVGIMPORT_DUMP names the folder to write to"));
    let dir = TempDir::new("svg-look");
    for theme in ["light", "dark"] {
        let textures = Textures::default();
        let session = diacraft_testkit::fixtures::landscape_session();
        let app = DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
        let mut w = crate::support::fast_window_with(app, [1280.0, 900.0], textures.clone());
        w.ctx.set_theme(if theme == "dark" { egui::Theme::Dark } else { egui::Theme::Light });
        w.rest();
        run_command(&mut w, "view.zoom", json!({"percent": 100}));
        let shot = |w: &Window, what: &str| save_png(&out.join(format!("{theme}-{what}.png")), paint(w, &textures));
        let svg = write(&dir, "grouped.svg", SVG_GROUPED);
        run_command(&mut w, "window.insertPicture", json!({"path": svg}));
        w.rest();
        shot(&w, "1-picture");
        let middle = at(&w, 5.5, 4.25);
        right_click(&mut w, middle);
        hit(&mut w, "menu.CanvasGroupMenu");
        shot(&w, "2-menu");
        hit(&mut w, "menu.ObjectsConvertToGroup");
        w.rest();
        shot(&w, "3-group");
        let blurred = write(&dir, "blur.svg", SVG_BLURRED);
        let point = at(&w, 2.0, 2.0);
        run_command(&mut w, "window.dropFiles", json!({"paths": [blurred], "x": point.x, "y": point.y}));
        w.rest();
        shot(&w, "4-placeholder");
        let said = w.state().notice().unwrap_or_default().to_owned();
        assert!(!said.is_empty());
    }
}

/// With two rectangles selected, Convert to Group makes each a group of its own, and both stay selected, in one step.
#[test]
fn v37_the_convert_row_makes_each_of_two_rectangles_a_group() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[3.0, 3.0], [5.0, 5.0]]}));
    run_command(&mut w, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[6.0, 3.0], [8.0, 5.0]]}));
    let ids = shape_ids(&w);
    run_command(&mut w, "edit.select", json!({"ids": ids}));
    w.rest();
    hit(&mut w, "ribbon.Home.ObjectsGroupMenu");
    assert!(enabled(&w, "menu.ObjectsConvertToGroup"), "two rectangles");
    hit(&mut w, "menu.ObjectsConvertToGroup");
    assert_eq!(shape_ids(&w), ids, "two shapes still");
    assert_eq!(kinds(&w), [diacraft_engine::doc::ShapeType::Group, diacraft_engine::doc::ShapeType::Group]);
    assert_eq!(w.state().selection(), ids.as_slice(), "both selected");
    assert_eq!(w.state().session().history().and_then(|h| h.next_undo_label()), Some("Convert to Group"));
    assert_eq!(w.state().ui_panics(), 0);
}

/// A window with one rectangle dropped from a stencil, selected.
fn with_a_stencil_rectangle() -> (Window, u32) {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 4.0}));
    let id = shape_ids(&w)[0];
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    w.rest();
    (w, id)
}

fn linked_to_a_master(w: &Window) -> bool {
    w.state().session().document().unwrap().pages.get(0).unwrap().shapes.iter().any(|s| s.master.is_some())
}

/// Convert to Group of a shape from a stencil asks first. Cancel changes nothing; OK converts it and breaks its link to the master, in one step.
#[test]
fn v37_converting_a_stencil_shape_asks_first_and_cancel_changes_nothing() {
    let (mut w, id) = with_a_stencil_rectangle();
    let before = w.state().session().revision();
    hit(&mut w, "ribbon.Home.ObjectsGroupMenu");
    assert!(enabled(&w, "menu.ObjectsConvertToGroup"));
    hit(&mut w, "menu.ObjectsConvertToGroup");
    assert!(w.state().element("breakmaster.ok").is_some() && w.state().element("breakmaster.cancel").is_some(), "the question is asked");
    assert_eq!(w.state().session().revision(), before, "nothing changed while it is asked");
    hit(&mut w, "breakmaster.cancel");
    assert!(w.state().element("breakmaster.ok").is_none(), "the question is gone");
    assert_eq!(w.state().session().revision(), before);
    assert_eq!(kinds(&w), [diacraft_engine::doc::ShapeType::Shape]);
    assert!(linked_to_a_master(&w));
    hit(&mut w, "ribbon.Home.ObjectsGroupMenu");
    hit(&mut w, "menu.ObjectsConvertToGroup");
    hit(&mut w, "breakmaster.ok");
    assert_eq!(kinds(&w), [diacraft_engine::doc::ShapeType::Group]);
    assert!(!linked_to_a_master(&w), "the link to the master is broken");
    assert_eq!(w.state().selection(), [id], "still selected");
    assert_eq!(w.state().session().history().and_then(|h| h.next_undo_label()), Some("Convert to Group"));
    run_command(&mut w, "edit.undo", json!({}));
    w.rest();
    assert!(linked_to_a_master(&w), "one Undo brings back the instance");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A program is not asked: it is refused in words that name `break_master`, and converts the shape when it says so.
#[test]
fn v37_a_program_converts_a_stencil_shape_only_when_it_says_break_master() {
    let (mut w, tx) = controlled();
    call(&mut w, &tx, "engine.execute", json!({"command": "file.new", "params": {}})).unwrap();
    call(&mut w, &tx, "engine.execute", json!({"command": "shape.drop", "params": {"master": "rectangle", "page": 1, "x": 4.0, "y": 4.0}})).unwrap();
    let id = shape_ids(&w)[0];
    call(&mut w, &tx, "engine.execute", json!({"command": "edit.select", "params": {"ids": [id]}})).unwrap();
    let said = call(&mut w, &tx, "engine.execute", json!({"command": "arrange.convert_to_group"})).unwrap_err();
    assert!(said.contains("break_master"), "{said}");
    w.rest();
    assert!(w.state().element("breakmaster.ok").is_none(), "no dialog for a program");
    assert!(linked_to_a_master(&w));
    call(&mut w, &tx, "engine.execute", json!({"command": "arrange.convert_to_group", "params": {"break_master": true}})).unwrap();
    assert!(!linked_to_a_master(&w));
    assert_eq!(kinds(&w), [diacraft_engine::doc::ShapeType::Group]);
}

/// Pictures of Group on one member and of Convert to Group on a rectangle, written to the folder `GROUPLIVE_DUMP` names, for a person to look at. Not a test of anything.
#[test]
#[ignore = "writes pictures to GROUPLIVE_DUMP, for a person to look at"]
fn a_look_at_group_on_one_member_and_convert_to_group_of_a_rectangle() {
    use crate::stencils::{Textures, paint, save_png};
    let out = PathBuf::from(std::env::var_os("GROUPLIVE_DUMP").expect("GROUPLIVE_DUMP names the folder to write to"));
    for theme in ["light", "dark"] {
        let textures = Textures::default();
        let session = diacraft_testkit::fixtures::landscape_session();
        let app = DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
        let mut w = crate::support::fast_window_with(app, [1280.0, 900.0], textures.clone());
        w.ctx.set_theme(if theme == "dark" { egui::Theme::Dark } else { egui::Theme::Light });
        w.rest();
        run_command(&mut w, "view.zoom", json!({"percent": 100}));
        let shot = |w: &Window, what: &str| save_png(&out.join(format!("{theme}-{what}.png")), paint(w, &textures));
        for points in [[[2.0, 5.0], [3.5, 6.0]], [[4.5, 5.0], [6.0, 6.0]], [[7.0, 5.0], [8.5, 6.0]], [[2.0, 2.0], [3.5, 3.0]]] {
            run_command(&mut w, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": points}));
        }
        w.rest();
        let ids = shape_ids(&w);
        run_command(&mut w, "edit.select", json!({"ids": [ids[0], ids[1], ids[2]]}));
        run_command(&mut w, "arrange.group", json!({}));
        run_command(&mut w, "edit.select", json!({"ids": [ids[1]]}));
        w.rest();
        hit(&mut w, "ribbon.Home.ObjectsGroupMenu");
        shot(&w, "1-one-member-menu");
        hit(&mut w, "menu.ObjectsGroup");
        shot(&w, "2-new-group-selected");
        run_command(&mut w, "edit.select", json!({"ids": [ids[3]]}));
        w.rest();
        hit(&mut w, "ribbon.Home.ObjectsGroupMenu");
        shot(&w, "3-rectangle-menu");
        hit(&mut w, "menu.ObjectsConvertToGroup");
        shot(&w, "4-converted-selected");
        hit(&mut w, "ribbon.Home.ObjectsGroupMenu");
        shot(&w, "5-converted-menu");
        hit(&mut w, "menu.ObjectsUngroup");
        run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 6.0, "y": 2.5}));
        let dropped = *shape_ids(&w).last().unwrap();
        run_command(&mut w, "edit.select", json!({"ids": [dropped]}));
        w.rest();
        hit(&mut w, "ribbon.Home.ObjectsGroupMenu");
        hit(&mut w, "menu.ObjectsConvertToGroup");
        shot(&w, "6-stencil-shape-question");
    }
}
