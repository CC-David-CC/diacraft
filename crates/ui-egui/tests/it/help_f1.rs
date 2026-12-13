//! F1 and the help button of a dialog open the topic of what the person is on, and
//! the Help pane works while a dialog stays open.

use diacraft_help::tables::{MapTarget, Place};
use egui::{Event, Key, Modifiers, MouseWheelSource, MouseWheelUnit, PointerButton, Pos2, Rect, TouchPhase, vec2};
use egui_kittest::kittest::{By, NodeT, Queryable};
use serde_json::{Value, json};

use crate::editing::{edit_window, key};
use crate::support::{Rest, TempDir, Window, click, move_to, run_command};

const SIZE: [f32; 2] = [1280.0, 720.0];

/// Selects the shapes of the page, as a click on them would.
fn select_all_shapes(w: &mut Window) {
    let ids = crate::editing::shape_ids(w);
    run_command(w, "edit.select", json!({ "ids": ids }));
}

fn help(w: &Window) -> Value {
    w.state().window_state()["help"].clone()
}

fn rect_of(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

fn click_on(w: &mut Window, name: &str) {
    let at = rect_of(w, name).center();
    click(w, at);
    w.rest();
}

fn wheel(w: &mut Window, at: Pos2, lines: f32) {
    for _ in 0..3 {
        move_to(w, at);
    }
    w.input_mut().events.push(Event::MouseWheel {
        unit: MouseWheelUnit::Line,
        delta: vec2(0.0, lines),
        phase: TouchPhase::Move,
        modifiers: Modifiers::NONE,
        source: MouseWheelSource::Unknown,
    });
    for _ in 0..12 {
        w.step();
    }
    w.rest();
}

/// What the help map says of `place`: the topic and the anchor.
fn mapped(place: &str) -> Option<(String, Option<String>)> {
    let place = Place::parse(place).unwrap();
    match diacraft_help::embedded().map().get(&place) {
        Some(MapTarget::Topic { id, anchor }) => Some((id.clone(), anchor.clone())),
        _ => None,
    }
}

/// That the pane shows the topic the help map gives `place`, or the home when it gives none.
fn assert_shows_the_topic_of(w: &Window, place: &str) {
    let h = help(w);
    assert_eq!(h["open"], true, "the Help pane is open: {h}");
    match mapped(place) {
        Some((topic, anchor)) => {
            assert_eq!(h["topic"], topic.as_str(), "{place}: {h}");
            assert_eq!(h["anchor"], json!(anchor), "{place}: {h}");
        }
        None => assert_eq!(h["topic"], "home", "{place} has no topic of its own: {h}"),
    }
}

/// F1 with Snap & Glue on its Advanced tab opens the pane on that tab's section, the dialog stays with its state, and the pane takes the wheel and a click.
#[test]
fn f1_in_snap_and_glue_opens_the_tabs_topic_and_the_pane_works_while_the_dialog_stays() {
    let mut w = edit_window(SIZE);
    run_command(&mut w, "window.snapGlue", json!({"tab": "Advanced"}));
    // A choice made in the dialog, which it must still hold afterwards.
    click_on(&mut w, "snapglue.option.ext_alignment_box");
    let chosen = w.state().snap_dialog_shows("ext_alignment_box");
    key(&mut w, Key::F1, Modifiers::NONE);
    assert_eq!(help(&w)["context"], "dialog:snap_glue/advanced", "the place F1 resolved");
    assert_shows_the_topic_of(&w, "dialog:snap_glue/advanced");
    assert_eq!(w.state().window_state()["snapGlue"], "Advanced", "the dialog stays open on its tab");
    assert_eq!(w.state().snap_dialog_shows("ext_alignment_box"), chosen, "with what was chosen in it");
    // A link of the pane works while the dialog is up: the home, then a topic of it.
    click_on(&mut w, "help.home");
    assert_eq!(help(&w)["topic"], "home");
    assert_eq!(w.state().window_state()["snapGlue"], "Advanced");
    // The wheel scrolls the pane while the dialog is up.
    let before = rect_of(&w, "help.version").top();
    let at = rect_of(&w, "pane.help").center();
    wheel(&mut w, at, -5.0);
    let after = w.state().element("help.version").map(|e| e.rect.top());
    assert!(after.is_none_or(|t| t < before - 20.0), "the wheel scrolls the pane: {before} then {after:?}");
    assert_eq!(w.state().window_state()["snapGlue"], "Advanced");
    // A click in the dialog takes the keyboard back, and its controls answer.
    click_on(&mut w, "snapglue.tab.General");
    assert_eq!(w.state().window_state()["snapGlue"], "General");
    assert_eq!(help(&w)["keys"], false, "the pane no longer has the keyboard");
    // Closing the dialog leaves the pane where it is.
    click_on(&mut w, "snapglue.cancel");
    assert!(w.state().window_state()["snapGlue"].is_null());
    assert_eq!(help(&w)["open"], true);
}

/// V14, second half: the dialog's own help button opens the same topic.
#[test]
fn the_help_button_of_snap_and_glue_opens_the_tabs_topic() {
    let mut w = edit_window(SIZE);
    run_command(&mut w, "window.snapGlue", json!({"tab": "Advanced"}));
    assert!(w.state().element("dialog.help.snap_glue").is_some(), "the dialog has a help button");
    click_on(&mut w, "dialog.help.snap_glue");
    assert_eq!(help(&w)["context"], "dialog:snap_glue/advanced");
    assert_shows_the_topic_of(&w, "dialog:snap_glue/advanced");
    assert_eq!(w.state().window_state()["snapGlue"], "Advanced", "the dialog stays open");
}

/// F1 in a dialog names the page or tab on view, and F1 with the pane already there adds no step of the history.
#[test]
fn f1_follows_the_tab_on_view_and_adds_no_step_for_the_same_place() {
    let mut w = edit_window(SIZE);
    // The Text dialog opens for the shapes selected.
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 4.0}));
    select_all_shapes(&mut w);
    run_command(&mut w, "window.textDialog", json!({"tab": "Paragraph"}));
    key(&mut w, Key::F1, Modifiers::NONE);
    assert_eq!(help(&w)["context"], "dialog:text/paragraph");
    assert_eq!(help(&w)["topic"], "format-text");
    assert_eq!(help(&w)["anchor"], "paragraph");
    let history = help(&w)["history"].as_u64().unwrap();
    key(&mut w, Key::F1, Modifiers::NONE);
    assert_eq!(help(&w)["history"].as_u64().unwrap(), history, "F1 on the same place adds no step");
    click_on(&mut w, "textdialog.tab.Bullets");
    key(&mut w, Key::F1, Modifiers::NONE);
    assert_eq!(help(&w)["anchor"], "bullets");
}

/// With the pane holding the keyboard over a dialog, Escape gives the keyboard back to the dialog and closes nothing, and Enter does not press OK.
#[test]
fn the_panes_keys_do_not_reach_the_dialog() {
    let mut w = edit_window(SIZE);
    run_command(&mut w, "window.snapGlue", json!({"tab": "General"}));
    key(&mut w, Key::F1, Modifiers::NONE);
    // A press on the pane's title gives it the keyboard.
    click_on(&mut w, "pane.help.title");
    assert_eq!(help(&w)["keys"], true, "a click in the pane gives it the keyboard");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(w.state().window_state()["snapGlue"], "General", "Enter is the pane's, not OK");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(w.state().window_state()["snapGlue"], "General", "Escape gives the keyboard back and closes nothing");
    assert_eq!(help(&w)["keys"], false);
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(w.state().window_state()["snapGlue"].is_null(), "the next Escape is the dialog's");
}

/// A stencil file whose one master, "Valve", names a help file of its own.
fn valve_stencil(dir: &TempDir) -> std::path::PathBuf {
    let cells = r#"<Cell N="PinX" V="1"/><Cell N="PinY" V="0.5"/><Cell N="Width" V="2"/><Cell N="Height" V="1"/>
<Cell N="LocPinX" V="1"/><Cell N="LocPinY" V="0.5"/><Cell N="HelpTopic" V="guide.chm!valves"/>
<Section N="Geometry" IX="0"><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row>
<Row T="LineTo" IX="2"><Cell N="X" V="2"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="3"><Cell N="X" V="2"/><Cell N="Y" V="1"/></Row>
<Row T="LineTo" IX="4"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row></Section>"#;
    crate::stencil_files::write_one_master(dir, "Valves.vssx", "Valve", cells)
}

/// The `HelpTopic` of the first shape of the first master of the drawing in the window.
fn kept_help_topic(w: &Window) -> Option<String> {
    let doc = w.state().session().document()?;
    let master = doc.masters.iter().next()?;
    let cell = master.shapes.iter().next()?.sheet.cell("HelpTopic")?;
    cell.value.as_ref().map(|v| v.text().to_owned())
}

/// Help of a master with a `HelpTopic` opens DiaCraft's topic on masters with a line saying the master's own help file is not opened, and the
/// cell is kept by a save.
#[test]
fn a_masters_help_names_the_help_file_and_does_not_open_it() {
    let dir = TempDir::new("help-master");
    let mut w = crate::stencil_files::window(valve_stencil(&dir));
    crate::stencil_files::open_from_the_flyout(&mut w);
    let tile = rect_of(&w, "shapes.tile.Valve");
    // A right-click opens the tile's menu.
    for _ in 0..3 {
        move_to(&mut w, tile.center());
    }
    for pressed in [true, false] {
        w.input_mut().events.push(Event::PointerButton {
            pos: tile.center(),
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: Modifiers::NONE,
        });
        w.step();
    }
    w.rest();
    click_on(&mut w, "shapes.tileMenu.help");
    let h = help(&w);
    assert_eq!(h["open"], true, "{h}");
    assert_shows_the_topic_of(&w, "window:shapes");
    assert_eq!(h["masterHelp"], "guide.chm!valves");
    assert!(w.state().element("help.masterFile").is_some(), "the pane says the master's help file is not opened");
    // Going elsewhere in the pane takes the line away.
    run_command(&mut w, "window.help", json!({}));
    assert!(w.state().element("help.masterFile").is_none());
    assert!(help(&w)["masterHelp"].is_null());
    // The cell is kept: drop the master, save, and read the drawing again.
    let saved = dir.file("valves.vsdx");
    run_command(&mut w, "shape.drop", json!({"stencil": "file-1", "master": "Valve", "page": 1, "x": 3, "y": 3}));
    assert_eq!(kept_help_topic(&w).as_deref(), Some("guide.chm!valves"), "the drawing holds the master's cell");
    run_command(&mut w, "file.save_as", json!({"path": saved.to_str().unwrap()}));
    run_command(&mut w, "file.open", json!({"path": saved.to_str().unwrap()}));
    assert_eq!(kept_help_topic(&w).as_deref(), Some("guide.chm!valves"), "and a save keeps it");
}

/// `window.masterHelp` refuses a master that is not there, and answers no help file for a master of the program.
#[test]
fn window_master_help_refuses_an_unknown_master() {
    let mut w = edit_window(SIZE);
    for params in [json!({}), json!({"master": "no-such-master"}), json!({"master": "rectangle", "stencil": 4}), json!({"master": 7})] {
        assert!(w.state_mut().execute("window.masterHelp", &params).is_err(), "{params} is refused");
    }
    run_command(&mut w, "window.masterHelp", json!({"master": "rectangle"}));
    assert!(help(&w)["masterHelp"].is_null());
    assert_shows_the_topic_of(&w, "window:shapes");
}

/// Moves the pointer onto `at` and lets it rest there.
fn rest_at(w: &mut Window, at: Pos2) {
    for _ in 0..3 {
        move_to(w, at);
    }
    w.rest();
}

/// The topic the help shows after F1.
fn f1(w: &mut Window) -> Value {
    key(w, Key::F1, Modifiers::NONE);
    help(w)
}

/// F1 with the keyboard on the Home tab's Format Painter opens Format Painter's help, not the home.
#[test]
fn f1_with_the_keyboard_on_a_control_opens_its_help() {
    let mut w = edit_window([1600.0, 900.0]);
    let painter = rect_of(&w, "ribbon.Home.FormatPainter");
    // The button works on a shape, and a button that is greyed out takes no keyboard focus.
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 4.0}));
    select_all_shapes(&mut w);
    // Tab reaches the button, as a person's does.
    let mut seen = Vec::new();
    for _ in 0..150 {
        key(&mut w, Key::Tab, Modifiers::NONE);
        let label = w.query_all(By::new().predicate(|node| node.is_focused())).next().and_then(|node| node.accesskit_node().label());
        if label.as_deref() == Some("Format Painter") {
            break;
        }
        seen.push(label);
    }
    assert!(
        w.query_all(By::new().predicate(|node| node.is_focused())).next().and_then(|node| node.accesskit_node().label()).as_deref()
            == Some("Format Painter"),
        "Tab did not reach the Format Painter button; it went through {seen:?}"
    );
    // The pointer is elsewhere: what counts is the keyboard.
    rest_at(&mut w, painter.center() + vec2(300.0, 300.0));
    let h = f1(&mut w);
    let place = if mapped("ribbon:FormatPainter").is_some() { "ribbon:FormatPainter" } else { "group:GroupClipboard" };
    assert_eq!(h["context"], place, "{h}");
    assert_shows_the_topic_of(&w, place);
    assert_ne!(h["topic"], "home");
}

/// R52 3 and 4: the control under the pointer, else the area under it.
#[test]
fn f1_takes_the_control_then_the_area_under_the_pointer() {
    let mut w = edit_window([1600.0, 900.0]);
    let painter = rect_of(&w, "ribbon.Home.FormatPainter");
    rest_at(&mut w, painter.center());
    let h = f1(&mut w);
    assert_ne!(h["context"], "window:canvas", "{h}");
    assert_ne!(h["topic"], "home", "{h}");
    run_command(&mut w, "window.help", json!({"close": true}));
    let shapes = rect_of(&w, "shapes.pane");
    rest_at(&mut w, shapes.center());
    let h = f1(&mut w);
    assert_eq!(h["context"], "window:shapes", "{h}");
    assert_shows_the_topic_of(&w, "window:shapes");
    run_command(&mut w, "window.help", json!({"close": true}));
    let canvas = rect_of(&w, "canvas");
    rest_at(&mut w, canvas.center());
    assert_eq!(f1(&mut w)["context"], "window:canvas");
    // F1 over the Help pane is the topic on using help.
    let pane = rect_of(&w, "pane.help");
    rest_at(&mut w, pane.center());
    let h = f1(&mut w);
    assert_eq!((h["context"].as_str(), h["topic"].as_str()), (Some("pane:help"), Some("use-help")), "{h}");
}

/// A right click at `at`, with the pointer at rest there first.
fn right_click(w: &mut Window, at: Pos2) {
    rest_at(w, at);
    for pressed in [true, false] {
        w.input_mut().events.push(Event::PointerButton { pos: at, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        w.step();
    }
    w.rest();
}

/// F1 over a row of the Grid submenu, on the menu of a right click on no shape, opens the topic that the row's own line of the help map names, which is the one its tip
/// links to, and not the topic of the drawing area under the menu.
#[test]
fn f1_over_a_row_of_the_grid_submenu_opens_the_help_of_that_row() {
    for (row, topic, anchor) in [
        ("CanvasGridMenu", "use-the-grid", Some("grid-menu")),
        ("CanvasShowGrid", "use-the-grid", Some("grid-menu")),
        ("CanvasSnapToGrid", "use-the-grid", Some("grid-menu")),
        ("CanvasGridSettings", "ruler-and-grid", None),
    ] {
        let mut w = edit_window(SIZE);
        let blank = rect_of(&w, "canvas").center();
        right_click(&mut w, blank);
        click_on(&mut w, "menu.CanvasGridMenu");
        let at = rect_of(&w, &format!("menu.{row}")).center();
        rest_at(&mut w, at);
        let h = f1(&mut w);
        assert_eq!(h["context"], format!("ribbon:{row}"), "the place F1 resolved: {h}");
        assert_eq!((h["topic"].as_str(), h["anchor"].as_str()), (Some(topic), anchor), "{row}: {h}");
    }
}

/// R52 4 and 5: a page of the File view, and the help home where nothing under the pointer has a topic.
#[test]
fn f1_in_the_file_view_opens_the_pages_help() {
    let mut w = edit_window(SIZE);
    run_command(&mut w, "window.backstage", json!({"page": "Print"}));
    let h = f1(&mut w);
    assert_eq!(h["context"], "backstage:Print", "{h}");
    assert_shows_the_topic_of(&w, "backstage:Print");
    let mut w = edit_window(SIZE);
    let h = f1(&mut w);
    assert_eq!(h["topic"], "home", "nothing under the pointer or the keyboard: {h}");
}

/// F1 while a label is being typed keeps the edit open.
#[test]
fn f1_keeps_a_text_edit_open() {
    let mut w = edit_window(SIZE);
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 4.0}));
    select_all_shapes(&mut w);
    key(&mut w, Key::F2, Modifiers::NONE);
    assert_eq!(w.state().window_state()["editingText"], true, "F2 opens the box");
    w.input_mut().events.push(Event::Text("Pump".to_owned()));
    w.step();
    w.rest();
    f1(&mut w);
    assert_eq!(w.state().window_state()["editingText"], true, "the edit stays open");
}

/// `window.contextHelp` with a place of the map, and the places it refuses.
#[test]
fn window_context_help_takes_a_place() {
    let mut w = edit_window(SIZE);
    run_command(&mut w, "window.contextHelp", json!({"place": "dialog:text/bullets"}));
    assert_eq!((help(&w)["topic"].as_str(), help(&w)["anchor"].as_str()), (Some("format-text"), Some("bullets")));
    // A tab with no row of its own takes the dialog's, and a control with none takes its group's.
    run_command(&mut w, "window.contextHelp", json!({"place": "dialog:text/no-such-tab"}));
    assert_eq!(help(&w)["topic"], "format-text");
    run_command(&mut w, "window.contextHelp", json!({"place": "ribbon:FormatPainter"}));
    assert_ne!(help(&w)["topic"], "home");
    run_command(&mut w, "window.contextHelp", json!({"place": "ribbon:NoSuchControl"}));
    assert_eq!(help(&w)["topic"], "home");
    for params in [json!({"place": "nowhere"}), json!({"place": 4}), json!({"place": "dialog:"}), json!({"unknown": true})] {
        assert!(w.state_mut().execute("window.contextHelp", &params).is_err(), "{params} is refused");
    }
    // Without a place it takes what F1 would: the home here.
    run_command(&mut w, "window.contextHelp", json!({}));
    assert_eq!(help(&w)["open"], true);
}

/// A dialog over the File view keeps the File view, with the pane beside the dialog.
#[test]
fn a_dialog_over_the_file_view_keeps_it() {
    let mut w = edit_window(SIZE);
    run_command(&mut w, "window.backstage", json!({"page": "Home"}));
    run_command(&mut w, "window.options", json!({"tab": "Advanced"}));
    key(&mut w, Key::F1, Modifiers::NONE);
    assert_eq!(help(&w)["context"], "dialog:options/advanced");
    assert!(w.state().element("pane.help").is_some(), "the pane is drawn");
    assert!(w.state().element("dialog.help.options").is_some(), "and the dialog stays");
}

/// Enter on a focused link of the pane follows it, and a dialog that takes Enter for itself does not get it.
#[test]
fn enter_on_a_link_of_the_pane_is_not_the_dialogs() {
    let mut w = edit_window(SIZE);
    // Reorder Pages needs two pages.
    run_command(&mut w, "page.add", json!({}));
    run_command(&mut w, "window.reorderPages", json!({}));
    key(&mut w, Key::F1, Modifiers::NONE);
    click_on(&mut w, "help.home");
    // The keyboard on a link of the home.
    // The home lists the topic as a link; the pane's own title and the tab hold the words too.
    let link = w.get_all_by_label("Use help").find(|node| node.accesskit_node().role() == egui::accesskit::Role::Link).expect("a link to Use help");
    link.focus();
    w.rest();
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(help(&w)["topic"], "use-help", "{}", help(&w));
    assert!(w.state().element("reorder.close").is_some(), "the dialog stays");
}
