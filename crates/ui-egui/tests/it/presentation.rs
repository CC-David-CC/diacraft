//! Presentation Mode (and the vectors): F5, the ribbon's Presentation Mode and the
//! status bar's button show the drawing's pages one at a time, full screen and with nothing but the page; Esc and F5 bring back the window as it was. The desktop's
//! full screen is egui's viewport command, which the test harness does not carry out: the tests read the commands the window sent, and play the system's part by
//! setting the window's size and its full-screen state themselves. The browser version's side is in `page_host.rs`.

use diacraft_engine::Session;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::{Event, Key, Modifiers, PointerButton, Pos2, Vec2, ViewportCommand, ViewportId};
use egui_kittest::kittest::{By, NodeT, Queryable};
use serde_json::{Value as Json, json};

use crate::support::{Rest, Window, button, call, click, commands, controlled, elements_named, input, move_to, press, run_command, window};

/// The window size, restored (not maximised).
const RESTORED: [f32; 2] = [1200.0, 614.0];
/// The monitor the tests' window fills when the system puts it in full screen.
const MONITOR: [f32; 2] = [1920.0, 1080.0];

/// A window of `size` on a new drawing of three pages that are not backgrounds, page 1 on view, pictures drawn inline.
fn three_pages(size: [f32; 2]) -> Window {
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    session.execute("page.add", &json!({})).unwrap();
    session.execute("page.add", &json!({})).unwrap();
    let mut w = window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), size);
    w.rest();
    run_command(&mut w, "page.select", json!({"id": 1}));
    w
}

/// The mode as the window state says it: `null` when it is off.
fn mode(w: &Window) -> Json {
    w.state().window_state()["presentation"].clone()
}

/// The page the mode shows, when it is on.
fn shown(w: &Window) -> Option<u64> {
    mode(w)["page"].as_u64()
}

/// A press and release of `key` with `modifiers`, then the window to rest: → every viewport command sent on the way.
fn tap(w: &mut Window, key: Key, modifiers: Modifiers) -> Vec<ViewportCommand> {
    let mut sent = input(w, Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers });
    sent.extend(input(w, Event::Key { key, physical_key: None, pressed: false, repeat: false, modifiers }));
    w.rest();
    sent.extend(commands(w));
    sent
}

/// `lines` ticks of the wheel, downward when positive, then the window to rest.
fn wheel(w: &mut Window, lines: f32) {
    w.input_mut().events.push(Event::MouseWheel {
        unit: egui::MouseWheelUnit::Line,
        delta: egui::vec2(0.0, lines),
        modifiers: Modifiers::NONE,
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
    });
    w.rest();
}

/// The system answers the window's full-screen command: the window is now `size` and in full screen (`on`), or not.
fn system_full_screen(w: &mut Window, on: bool, size: [f32; 2]) {
    if let Some(viewport) = w.input_mut().viewports.get_mut(&ViewportId::ROOT) {
        viewport.fullscreen = Some(on);
    }
    w.set_size(Vec2::from(size));
    w.rest();
}

fn asked_full_screen(sent: &[ViewportCommand], on: bool) -> bool {
    sent.iter().any(|c| matches!(c, ViewportCommand::Fullscreen(f) if *f == on))
}

fn inner_size(sent: &[ViewportCommand]) -> Option<Vec2> {
    sent.iter().rev().find_map(|c| if let ViewportCommand::InnerSize(size) = c { Some(*size) } else { None })
}

/// The screen point of the point `(x, y)` of the page the mode shows, in inches from its lower left.
fn on_page(w: &Window, (x, y): (f64, f64)) -> Pos2 {
    let m = mode(w);
    let rect: Vec<f64> = m["pageRect"].as_array().expect("the mode says where the page is").iter().map(|v| v.as_f64().unwrap()).collect();
    let scale = m["pointsPerInch"].as_f64().expect("and its scale");
    egui::pos2((rect[0] + x * scale) as f32, (rect[1] + rect[3] - y * scale) as f32)
}

fn click_at(w: &mut Window, at: Pos2) {
    for _ in 0..3 {
        move_to(w, at);
    }
    button(w, at, true);
    button(w, at, false);
    w.rest();
}

fn right_click_at(w: &mut Window, at: Pos2) {
    for _ in 0..3 {
        move_to(w, at);
    }
    for pressed in [true, false] {
        input(w, Event::PointerButton { pos: at, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
    }
    w.rest();
}

fn undo_len(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn drop_shape(w: &mut Window, page: u32, master: &str, (x, y): (f64, f64)) -> u32 {
    let id = w.state_mut().execute("shape.drop", &json!({"master": master, "page": page, "x": x, "y": y})).unwrap()["id"].as_u64().unwrap();
    u32::try_from(id).unwrap()
}

/// The furniture of the window: what Presentation Mode takes away.
fn furniture(w: &Window) -> Vec<String> {
    ["ribbon.", "tab.", "status.", "shapes.", "page-tab", "canvas"]
        .iter()
        .flat_map(|prefix| elements_named(w, prefix).into_iter().map(|(name, ..)| name))
        .collect()
}

/// What the mode shows: nothing of the window's furniture, and the page whole, centred and fitted on a screen of [`MONITOR`].
fn the_page_alone_fills_the_screen(w: &Window) {
    let rest = furniture(w);
    assert!(rest.is_empty(), "no ribbon, tab row, status bar, Shapes window, page tabs or drawing area with its rulers: {rest:?}");
    let area = w.state().element("presentation").expect("the mode's surface is drawn").rect;
    assert_eq!(area, egui::Rect::from_min_size(Pos2::ZERO, Vec2::from(MONITOR)), "it fills the window");
    let page: Vec<f32> = mode(w)["pageRect"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap() as f32).collect();
    let page = egui::Rect::from_min_size(egui::pos2(page[0], page[1]), egui::vec2(page[2], page[3]));
    assert!(area.contains_rect(page), "the page is whole: {page:?} in {area:?}");
    assert!((page.center() - area.center()).length() < 1.0, "and centred: {page:?}");
    assert!(page.height() > area.height() * 0.8 || page.width() > area.width() * 0.8, "and fitted: {page:?}");
    assert!(mode(w)["picture"].is_object(), "the page's picture is drawn");
}

/// The window after the mode: at [`RESTORED`], with its ribbon, status bar, page tabs, drawing area, rulers and grid.
fn the_window_is_back(w: &Window) {
    assert_eq!(w.ctx.content_rect().size(), Vec2::from(RESTORED));
    for name in ["ribbon.", "status.", "page-tab", "canvas"] {
        assert!(!elements_named(w, name).is_empty(), "{name} is back");
    }
    assert!(w.state().canvas_report().rulers && w.state().canvas_report().grid_lines != (0, 0), "the rulers and the grid are back");
}

/// As observed on 2026-11-29: F5 on page 2 of three in a restored window of 1200 by 614 with a shape selected and the grid and
/// rulers on: the window goes to full screen showing page 2 fitted whole and nothing else; Page Down goes to page 3 and no further; Page Up twice to page 1; Down goes to
/// page 2 and Up back to page 1; Space, Backspace, Enter, Home, End and a wheel tick each leave page 1 shown and the mode on; Esc brings back the window at 1200 by 614 with
/// all its parts, page 1 current, nothing marked unsaved and the undo list as it was.
#[test]
fn pres_v1_f5_shows_the_page_alone_full_screen_the_page_keys_move_and_esc_brings_back_the_window() {
    let mut w = three_pages(RESTORED);
    run_command(&mut w, "page.select", json!({"id": 2}));
    let shape = drop_shape(&mut w, 2, "rectangle", (3.0, 4.0));
    run_command(&mut w, "edit.select", json!({"ids": [shape]}));
    run_command(&mut w, "view.grid", json!({"on": true}));
    run_command(&mut w, "view.rulers", json!({"on": true}));
    assert!(w.state().canvas_report().rulers && w.state().canvas_report().grid_lines != (0, 0), "the grid and the rulers show before");
    assert!(!furniture(&w).is_empty());
    let (dirty, undo, revision) = (w.state().is_dirty(), undo_len(&w), w.state().session().revision());
    let tab = w.state().window_state()["tab"].clone();

    let sent = tap(&mut w, Key::F5, Modifiers::NONE);
    assert!(asked_full_screen(&sent, true), "F5 asks the system for full screen: {sent:?}");
    system_full_screen(&mut w, true, MONITOR);
    assert_eq!(shown(&w), Some(2), "the page on view is the one shown");
    assert!(w.state().presenting());
    assert_eq!(mode(&w)["number"], 2);
    assert_eq!(mode(&w)["count"], 3);
    the_page_alone_fills_the_screen(&w);

    tap(&mut w, Key::PageDown, Modifiers::NONE);
    assert_eq!(shown(&w), Some(3));
    tap(&mut w, Key::PageDown, Modifiers::NONE);
    assert_eq!(shown(&w), Some(3), "at the last page, next does nothing");
    tap(&mut w, Key::PageUp, Modifiers::NONE);
    tap(&mut w, Key::PageUp, Modifiers::NONE);
    assert_eq!(shown(&w), Some(1));
    tap(&mut w, Key::ArrowDown, Modifiers::NONE);
    assert_eq!(shown(&w), Some(2), "Down goes on");
    tap(&mut w, Key::ArrowUp, Modifiers::NONE);
    assert_eq!(shown(&w), Some(1), "and Up back");
    assert!(w.state().presenting(), "the page keys never leave");

    // The keys the census saw do nothing, and the wheel with them: the page stays.
    for key in [Key::Space, Key::Backspace, Key::Enter, Key::Home, Key::End] {
        tap(&mut w, key, Modifiers::NONE);
        assert_eq!(shown(&w), Some(1), "{key:?} stays on the page");
        assert!(w.state().presenting(), "{key:?} does not leave");
    }
    wheel(&mut w, 1.0);
    assert_eq!(shown(&w), Some(1), "one wheel tick stays on the page");
    assert!(w.state().presenting());

    let sent = tap(&mut w, Key::Escape, Modifiers::NONE);
    assert!(!w.state().presenting(), "Esc leaves");
    assert!(asked_full_screen(&sent, false), "the window leaves full screen: {sent:?}");
    assert_eq!(inner_size(&sent), Some(Vec2::from(RESTORED)), "at the size it had: {sent:?}");
    system_full_screen(&mut w, false, RESTORED);
    the_window_is_back(&w);
    assert_eq!(w.state().window_state()["page"], 1, "the page last shown is the current page");
    assert_eq!(w.state().window_state()["tab"], tab, "the ribbon is on the tab it was");
    assert_eq!(w.state().is_dirty(), dirty, "the drawing is not marked unsaved");
    assert_eq!(undo_len(&w), undo, "the undo list is as it was");
    assert_eq!(w.state().session().revision(), revision, "nothing in the drawing changed");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The provisional target: each page's zoom and scroll, and a maximised window, come back as they were; a window that was in the system's full screen before stays in it.
#[test]
fn leaving_keeps_each_pages_zoom_and_brings_back_a_maximised_or_full_screen_window_as_it_was() {
    let mut w = three_pages(RESTORED);
    run_command(&mut w, "view.zoom", json!({"percent": 150}));
    let zoom = w.state().window_state()["zoomPercent"].clone();
    // Maximised.
    if let Some(viewport) = w.input_mut().viewports.get_mut(&ViewportId::ROOT) {
        viewport.maximized = Some(true);
    }
    w.rest();
    let sent = tap(&mut w, Key::F5, Modifiers::NONE);
    assert!(asked_full_screen(&sent, true));
    // The system takes the window into full screen: it is no longer maximised while the mode shows.
    system_full_screen(&mut w, true, MONITOR);
    if let Some(viewport) = w.input_mut().viewports.get_mut(&ViewportId::ROOT) {
        viewport.maximized = Some(false);
    }
    w.rest();
    let sent = tap(&mut w, Key::F5, Modifiers::NONE);
    assert!(!w.state().presenting(), "F5 again leaves, as Esc does");
    assert!(asked_full_screen(&sent, false));
    assert!(sent.iter().any(|c| matches!(c, ViewportCommand::Maximized(true))), "a maximised window is maximised again: {sent:?}");
    assert_eq!(inner_size(&sent), None, "and no size is asked for: {sent:?}");
    assert_eq!(w.state().window_state()["zoomPercent"], zoom, "the page's zoom is as it was");
    // In the system's full screen already: the mode asks for nothing, and leaves the window in it.
    if let Some(viewport) = w.input_mut().viewports.get_mut(&ViewportId::ROOT) {
        viewport.maximized = Some(false);
        viewport.fullscreen = Some(true);
    }
    w.rest();
    let sent = tap(&mut w, Key::F5, Modifiers::NONE);
    assert!(w.state().presenting());
    assert!(!sent.iter().any(|c| matches!(c, ViewportCommand::Fullscreen(_))), "{sent:?}");
    let sent = tap(&mut w, Key::Escape, Modifiers::NONE);
    assert!(!w.state().presenting());
    assert!(
        !sent.iter().any(|c| matches!(c, ViewportCommand::Fullscreen(_) | ViewportCommand::InnerSize(_))),
        "the window stays in full screen: {sent:?}"
    );
}

/// An end and a start in one pass (a program's `{on: false}` then `{on: true}`) never ask the system for full screen twice, and the window that comes back at the last end is
/// the one from before the first start.
#[test]
fn an_end_and_a_start_in_one_pass_keep_the_window_to_give_back() {
    let mut w = three_pages(RESTORED);
    let sent = tap(&mut w, Key::F5, Modifiers::NONE);
    assert!(asked_full_screen(&sent, true));
    system_full_screen(&mut w, true, MONITOR);
    w.state_mut().execute("window.presentation", &json!({"on": false})).unwrap();
    w.state_mut().execute("window.presentation", &json!({"on": true})).unwrap();
    w.step();
    let sent = commands(&w);
    w.rest();
    assert!(w.state().presenting());
    assert!(!sent.iter().any(|c| matches!(c, ViewportCommand::Fullscreen(_) | ViewportCommand::InnerSize(_))), "the window stays as it is: {sent:?}");
    let sent = tap(&mut w, Key::Escape, Modifiers::NONE);
    assert!(asked_full_screen(&sent, false), "{sent:?}");
    assert_eq!(inner_size(&sent), Some(Vec2::from(RESTORED)), "the size from before the first start: {sent:?}");
}

/// As observed on 2026-11-29: on page 2 of three, Space, Backspace, Enter, Home, End and one wheel tick each leave the mode on page 2; Page Down, Right, Down and a
/// click on a part of the page with no link go to page 3; Page Up, Left and Up go to page 1. Delete, the zoom keys and Ctrl+A do nothing, and Shift+F5 is not F5.
#[test]
fn the_observed_keys_move_between_pages_and_the_others_do_nothing() {
    let mut w = three_pages(RESTORED);
    let shape = drop_shape(&mut w, 1, "rectangle", (3.0, 4.0));
    run_command(&mut w, "edit.select", json!({"ids": [shape]}));
    let (undo, revision) = (undo_len(&w), w.state().session().revision());
    run_command(&mut w, "page.select", json!({"id": 2}));
    tap(&mut w, Key::F5, Modifiers::NONE);
    system_full_screen(&mut w, true, MONITOR);
    assert_eq!(shown(&w), Some(2), "the mode starts on the page on view");

    // These six keys and one wheel tick stay on page 2.
    for key in [Key::Space, Key::Backspace, Key::Enter, Key::Home, Key::End] {
        tap(&mut w, key, Modifiers::NONE);
        assert_eq!(shown(&w), Some(2), "{key:?} stays on the page");
        assert!(w.state().presenting(), "{key:?} does not leave");
    }
    wheel(&mut w, 1.0);
    assert_eq!(shown(&w), Some(2), "one wheel tick stays on the page");
    assert!(w.state().presenting());

    // Forward: Page Down, Right, Down.
    for key in [Key::PageDown, Key::ArrowRight, Key::ArrowDown] {
        tap(&mut w, key, Modifiers::NONE);
        assert_eq!(shown(&w), Some(3), "{key:?} goes on");
        tap(&mut w, Key::PageUp, Modifiers::NONE);
        assert_eq!(shown(&w), Some(2));
    }
    // Back: Page Up, Left, Up.
    for key in [Key::PageUp, Key::ArrowLeft, Key::ArrowUp] {
        tap(&mut w, key, Modifiers::NONE);
        assert_eq!(shown(&w), Some(1), "{key:?} goes back");
        tap(&mut w, Key::PageDown, Modifiers::NONE);
        assert_eq!(shown(&w), Some(2));
    }
    // A click on a part of the page with no link goes to the next page.
    let blank = on_page(&w, (9.0, 7.0));
    click_at(&mut w, blank);
    assert_eq!(shown(&w), Some(3), "a click on the page goes on");
    // At the last page, going on does nothing.
    tap(&mut w, Key::PageDown, Modifiers::NONE);
    assert_eq!(shown(&w), Some(3));

    // Delete, the zoom keys and Ctrl+A do nothing; Shift+F5 is not F5.
    let picture = mode(&w)["pageRect"].clone();
    tap(&mut w, Key::Delete, Modifiers::NONE);
    tap(&mut w, Key::Equals, Modifiers::COMMAND);
    tap(&mut w, Key::A, Modifiers::COMMAND);
    wheel(&mut w, 3.0);
    tap(&mut w, Key::F5, Modifiers::SHIFT);
    assert!(w.state().presenting(), "Shift+F5 is not F5");
    assert_eq!(shown(&w), Some(3));
    assert_eq!(mode(&w)["pageRect"], picture, "no zoom in the mode");
    assert_eq!(w.state().session().document().unwrap().page(1).unwrap().shapes.len(), 1, "Delete deleted nothing");
    assert_eq!((undo_len(&w), w.state().session().revision()), (undo, revision), "no undo step, no change");
    tap(&mut w, Key::Escape, Modifiers::NONE);
    assert!(!w.state().presenting());
    assert_eq!(w.state().ui_panics(), 0);
}

/// The F5 trap of the brief: egui's own match lets an extra Shift stand, and Shift+F5 is another command's key (Page Setup's). Shift+F5 never starts the mode.
#[test]
fn shift_f5_does_not_start_the_mode_and_f5_does() {
    let mut w = three_pages(RESTORED);
    tap(&mut w, Key::F5, Modifiers::SHIFT);
    assert!(!w.state().presenting(), "Shift+F5 is not Presentation Mode's");
    assert_eq!(w.state().window_state()["pageSetup"], "Page Size", "Shift+F5 is Page Setup's");
    run_command(&mut w, "window.pageSetup", json!({"close": true}));
    assert!(w.state().window_state()["pageSetup"].is_null());
    tap(&mut w, Key::F5, Modifiers::ALT);
    assert!(!w.state().presenting(), "nor Alt+F5");
    tap(&mut w, Key::F5, Modifiers::COMMAND);
    assert!(!w.state().presenting(), "nor Ctrl+F5");
    tap(&mut w, Key::F5, Modifiers::NONE);
    assert!(w.state().presenting(), "F5 alone is");
    let os = w.ctx.os();
    let key = diacraft_ui_egui::shortcuts::shortcut_of(os, "window.presentation", false).expect("the command has a key");
    assert_eq!(key, egui::KeyboardShortcut::new(Modifiers::NONE, Key::F5));
    assert!(!diacraft_ui_egui::shortcuts::press_matches(os, &key, Key::F5, Modifiers::SHIFT));
}

/// A plain click on a shape linked to page 3 shows page 3; one on a shape linked to an address hands it to the system (`openedUrl`, the test's record of
/// egui's `OpenUrl`) and the mode stays; a drag on a shape moves nothing and adds no undo step.
#[test]
fn pres_v2_a_plain_click_follows_a_link_and_a_drag_moves_nothing() {
    let mut w = three_pages(RESTORED);
    let to_page = drop_shape(&mut w, 1, "rectangle", (2.0, 6.0));
    let to_site = drop_shape(&mut w, 1, "ellipse", (6.0, 6.0));
    w.state_mut().execute("hyperlink.set", &json!({"id": to_page, "links": [{"sub_address": "Page-3"}]})).unwrap();
    w.state_mut().execute("hyperlink.set", &json!({"id": to_site, "links": [{"address": "https://example.com"}]})).unwrap();
    w.state_mut().execute("edit.select", &json!({"ids": []})).unwrap();
    w.rest();
    let (undo, revision) = (undo_len(&w), w.state().session().revision());
    tap(&mut w, Key::F5, Modifiers::NONE);
    system_full_screen(&mut w, true, MONITOR);
    assert_eq!(shown(&w), Some(1));
    // The address: handed to the system, and the mode stays on the page.
    let at = on_page(&w, (6.0, 6.0));
    click_at(&mut w, at);
    assert_eq!(w.state().window_state()["openedUrl"], "https://example.com");
    assert!(w.state().presenting(), "the mode stays");
    assert_eq!(shown(&w), Some(1), "a link to an address shows no other page");
    // A drag on a shape: nothing moves, no page changes.
    let from = on_page(&w, (2.0, 6.0));
    for _ in 0..3 {
        move_to(&mut w, from);
    }
    button(&mut w, from, true);
    for step in 1..=5 {
        move_to(&mut w, from + egui::vec2(30.0 * step as f32, 20.0 * step as f32));
    }
    button(&mut w, from + egui::vec2(150.0, 100.0), false);
    w.rest();
    assert_eq!(shown(&w), Some(1), "a drag is no click");
    assert_eq!((undo_len(&w), w.state().session().revision()), (undo, revision), "nothing moved and no undo step");
    // The page link: page 3, in the mode.
    let at = on_page(&w, (2.0, 6.0));
    click_at(&mut w, at);
    assert_eq!(shown(&w), Some(3));
    assert!(w.state().presenting());
    assert_eq!((undo_len(&w), w.state().session().revision()), (undo, revision));
    assert_eq!(w.state().ui_panics(), 0);
}

/// As observed on 2026-11-29: a background page holding a title shape and assigned to pages 1 and 2. With the background page on view, F5 starts on
/// that background page, alone. With page 1 on view instead, F5 starts on page 1, which shows the title, and Page Down shows page 2 and never the background page alone.
#[test]
fn pres_v3_a_mode_started_on_a_background_page_shows_it_and_one_started_on_a_page_shows_its_background_never_alone() {
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    session.execute("page.add", &json!({})).unwrap();
    session.execute("page.add", &json!({"background": true})).unwrap();
    session.execute("page.background", &json!({"background": 3, "page": 1})).unwrap();
    session.execute("page.background", &json!({"background": 3, "page": 2})).unwrap();
    session.execute("shape.drop", &json!({"master": "rectangle", "page": 3, "x": 5.5, "y": 7.5})).unwrap();
    let mut w = window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), RESTORED);
    w.rest();
    // The background page is the active tab: the mode starts on it (observed).
    run_command(&mut w, "page.select", json!({"id": 3}));
    assert!(w.state().session().document().unwrap().page(3).unwrap().background);
    tap(&mut w, Key::F5, Modifiers::NONE);
    system_full_screen(&mut w, true, MONITOR);
    assert_eq!(shown(&w), Some(3), "the mode starts on the background page on view");
    assert_eq!(mode(&w)["count"], 1, "and moves through the drawing's background pages");
    assert!(mode(&w)["picture"]["litPixels"].as_u64().unwrap_or(0) > 0, "the background page shows its title shape");
    tap(&mut w, Key::Escape, Modifiers::NONE);
    system_full_screen(&mut w, false, RESTORED);
    // Page 1 on view: the mode moves through the pages that are not backgrounds, each over its background.
    run_command(&mut w, "page.select", json!({"id": 1}));
    tap(&mut w, Key::F5, Modifiers::NONE);
    system_full_screen(&mut w, true, MONITOR);
    assert_eq!(shown(&w), Some(1), "page 1 is the page on view");
    assert_eq!(mode(&w)["count"], 2, "the mode counts the pages that are not backgrounds");
    assert!(mode(&w)["picture"]["litPixels"].as_u64().unwrap_or(0) > 0, "page 1 shows the background's title shape (it has none of its own)");
    tap(&mut w, Key::PageDown, Modifiers::NONE);
    assert_eq!(shown(&w), Some(2));
    assert!(mode(&w)["picture"]["litPixels"].as_u64().unwrap_or(0) > 0, "and so does page 2");
    tap(&mut w, Key::PageDown, Modifiers::NONE);
    assert_eq!(shown(&w), Some(2), "the background page is never shown alone");
    assert_eq!(w.state().ui_panics(), 0);
}

/// On the desktop: `window.fullScreen` is the browser version's and refuses in words, leaving the mode off; F5 starts the mode and leaves
/// `window.fullScreen`'s state as it was. **`window.fullScreen` is unchanged**: its id, label, place, parameters, its key (none) and its control.
#[test]
fn pres_v4_window_full_screen_is_unchanged_and_is_not_presentation_mode() {
    let spec = diacraft_ui_egui::commands::find_ui_command("window.fullScreen").expect("the command is still registered");
    assert_eq!(spec.label, "Full Screen");
    assert_eq!(spec.menu, &["View", "Views"]);
    assert_eq!(spec.shortcut, None, "it has no key: F5 is Presentation Mode's");
    assert_eq!(
        spec.params,
        "on: true or false, optional: true goes to full screen with the keyboard locked (a click is what lets the browser do it), false leaves it, and without it the window turns the other way from how it is"
    );
    let mut w = three_pages(RESTORED);
    let refusal = w.state_mut().execute("window.fullScreen", &json!({"on": true})).unwrap_err().to_string();
    assert!(refusal.contains("only the browser version has this"), "{refusal}");
    w.rest();
    assert!(!w.state().presenting(), "the Full Screen box never starts Presentation Mode");
    assert!(!w.state().is_full_screen());
    run_command(&mut w, "window.tab", json!({"tab": "View"}));
    let full = w.state().element("ribbon.View.BrowserFullScreen").expect("the box is on the View tab").enabled;
    assert!(!full, "on the desktop it cannot run");
    assert!(w.state().element("ribbon.View.ViewFullScreenView").expect("Presentation Mode is on the View tab").enabled, "Presentation Mode can");
    tap(&mut w, Key::F5, Modifiers::NONE);
    assert!(w.state().presenting());
    assert!(!w.state().is_full_screen(), "F5 does not change the Full Screen box's state");
    tap(&mut w, Key::Escape, Modifiers::NONE);
    assert!(!w.state().is_full_screen());
    assert!(!w.state().element("ribbon.View.BrowserFullScreen").unwrap().enabled);
}

/// `window.presentation {on: true}` through the control channel starts the mode, `window.state` (the answer and `ui.inspect`'s `ui`) says it is on and which
/// page it shows, and the drawing's unsaved mark and undo list are unchanged; `{on: false}` ends it.
#[test]
fn pres_v5_the_control_channel_starts_and_ends_the_mode_and_the_drawing_is_untouched() {
    let (mut w, tx) = controlled();
    call(&mut w, &tx, "engine.execute", json!({"command": "file.new", "params": {}})).unwrap();
    call(&mut w, &tx, "engine.execute", json!({"command": "page.add", "params": {}})).unwrap();
    call(&mut w, &tx, "engine.execute", json!({"command": "page.select", "params": {"id": 2}})).unwrap();
    w.rest();
    let (dirty, undo) = (w.state().is_dirty(), undo_len(&w));
    let answer = call(&mut w, &tx, "engine.execute", json!({"command": "window.presentation", "params": {"on": true}})).unwrap();
    w.rest();
    assert!(w.state().presenting());
    assert_eq!(answer["presentation"]["page"], 2, "the answer says the page shown: {answer}");
    let inspect = call(&mut w, &tx, "ui.inspect", json!({})).unwrap();
    assert_eq!(inspect["ui"]["presentation"]["page"], 2, "{}", inspect["ui"]["presentation"]);
    assert_eq!(inspect["ui"]["presentation"]["name"], "Page-2");
    // On again is no change; a program's page change follows.
    call(&mut w, &tx, "engine.execute", json!({"command": "window.presentation", "params": {"on": true}})).unwrap();
    assert!(w.state().presenting());
    assert_eq!((w.state().is_dirty(), undo_len(&w)), (dirty, undo), "the unsaved mark and the undo list are unchanged");
    let answer = call(&mut w, &tx, "engine.execute", json!({"command": "window.presentation", "params": {"on": false}})).unwrap();
    w.rest();
    assert!(!w.state().presenting());
    assert!(answer["presentation"].is_null(), "{answer}");
    assert_eq!((w.state().is_dirty(), undo_len(&w)), (dirty, undo));
}

/// With no drawing the mode cannot start, and its controls say why.
#[test]
fn with_no_drawing_the_mode_cannot_start() {
    let mut w = window(DiacraftApp::new(Session::new(), None), RESTORED);
    w.rest();
    let refused = w.state_mut().execute("window.presentation", &json!({"on": true})).unwrap_err().to_string();
    assert!(refused.contains("no document open"), "{refused}");
    tap(&mut w, Key::F5, Modifiers::NONE);
    assert!(!w.state().presenting());
}

/// A program's command that changes the drawing during the mode runs as it would outside it, and the page shown is drawn again; a drawing that replaces the
/// one shown (a program's `file.new`) ends the mode and gives back the window.
#[test]
fn a_programs_change_is_shown_and_a_new_drawing_ends_the_mode() {
    let mut w = three_pages(RESTORED);
    tap(&mut w, Key::F5, Modifiers::NONE);
    system_full_screen(&mut w, true, MONITOR);
    let before = mode(&w)["picture"]["litPixels"].as_u64().unwrap_or(0);
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 4.0}));
    assert!(mode(&w)["picture"]["litPixels"].as_u64().unwrap_or(0) > before, "the page shown is drawn again with the new shape");
    assert!(w.state().presenting());
    let sent = {
        w.state_mut().execute("file.new", &json!({})).unwrap();
        w.step();
        commands(&w)
    };
    w.rest();
    assert!(!w.state().presenting(), "the drawing shown is gone, and the mode with it");
    assert!(asked_full_screen(&sent, false), "{sent:?}");
}

/// Not from the File view nor with a dialog open; F5 while a shape's text is being edited ends the edit, keeping what was typed, then starts the mode. The ribbon's
/// button and the status bar's start it too.
#[test]
fn it_starts_from_the_ribbon_and_the_status_bar_but_not_from_the_file_view_or_a_dialog_and_f5_ends_a_text_edit() {
    let mut w = three_pages(RESTORED);
    // The status bar's button.
    assert!(w.state().element("status.presentation").expect("the status bar's button is drawn").enabled);
    press(&mut w, "status.presentation");
    w.rest();
    assert!(w.state().presenting(), "the status bar's button starts the mode");
    tap(&mut w, Key::Escape, Modifiers::NONE);
    // The ribbon's.
    run_command(&mut w, "window.tab", json!({"tab": "View"}));
    press(&mut w, "ribbon.View.ViewFullScreenView");
    w.rest();
    assert!(w.state().presenting(), "the ribbon's Presentation Mode starts it");
    tap(&mut w, Key::Escape, Modifiers::NONE);
    // The File view.
    run_command(&mut w, "window.backstage", json!({"page": "Home"}));
    let refused = w.state_mut().execute("window.presentation", &json!({"on": true})).unwrap_err().to_string();
    assert!(refused.contains("File view"), "{refused}");
    tap(&mut w, Key::F5, Modifiers::NONE);
    assert!(!w.state().presenting(), "F5 in the File view");
    run_command(&mut w, "window.backstage", json!({"page": "close"}));
    // A dialog.
    run_command(&mut w, "window.zoomDialog", json!({}));
    assert!(w.state_mut().execute("window.presentation", &json!({"on": true})).is_err(), "not with a dialog open");
    run_command(&mut w, "window.zoomDialog", json!({"close": true}));
    // A text edit: F5 sends what was typed and starts the mode.
    let shape = drop_shape(&mut w, 1, "rectangle", (3.0, 4.0));
    w.rest();
    run_command(&mut w, "edit.select", json!({"ids": [shape]}));
    tap(&mut w, Key::F2, Modifiers::NONE);
    assert!(w.state().window_state()["editingText"].as_bool().unwrap_or(false), "F2 opens the shape's text");
    w.input_mut().events.push(Event::Text("Hello".to_owned()));
    w.rest();
    tap(&mut w, Key::F5, Modifiers::NONE);
    assert!(w.state().presenting(), "F5 ends the edit and starts the mode");
    assert!(!w.state().window_state()["editingText"].as_bool().unwrap_or(true));
    let doc = w.state().session().document().unwrap();
    assert_eq!(diacraft_ui_egui::edit::plain_text(doc, 1, shape), "Hello", "what was typed is kept");
    tap(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(w.state().ui_panics(), 0);
}

/// The rows the last frame drew under `prefix`, top to bottom, with `prefix` cut off.
fn rows_named(w: &Window, prefix: &str) -> Vec<String> {
    let mut rows = elements_named(w, prefix);
    rows.sort_by(|a, b| a.1.min.y.total_cmp(&b.1.min.y));
    rows.into_iter().map(|(name, ..)| name.strip_prefix(prefix).unwrap_or(&name).to_owned()).collect()
}

/// Clicks the button named `name` and returns the viewport commands its frame sent.
fn press_commands(w: &mut Window, name: &str) -> Vec<ViewportCommand> {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    let sent = click(w, at);
    w.rest();
    sent
}

/// Whether the row of the menu or the list named `label` is ticked or selected, as a screen reader hears it.
fn ticked(w: &Window, label: &str) -> bool {
    w.get_by_label(label).accesskit_node().toggled() == Some(egui::accesskit::Toggled::True)
}

/// Whether the control named `name` was drawn in the last frame and can be used.
fn usable(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

/// The mode's Page dialog as the window state says it: `null` while it is closed.
fn page_dialog(w: &Window) -> Json {
    mode(w)["pageDialog"].clone()
}

/// The name of page `id` of the drawing.
fn page_name(w: &Window, id: u32) -> String {
    w.state().session().document().unwrap().page(id).unwrap().name.to_string()
}

/// A right click on the middle of the page, then Go To: its list open.
fn open_go_to(w: &mut Window) {
    let at = w.state().element("presentation").unwrap().rect.center();
    right_click_at(w, at);
    press(w, "presentation.menu.goto");
    w.rest();
}

/// Go To, then Page...: the Page dialog open.
fn open_page_dialog(w: &mut Window) {
    open_go_to(w);
    press(w, "presentation.menu.goto.dialog");
    w.rest();
    assert!(page_dialog(w).is_object(), "Page... opens the Page dialog");
    assert!(elements_named(w, "presentation.menu.").is_empty(), "and the menu closes");
}

/// The label of the control that has the keyboard focus, as the accessibility tree says it.
fn focused_label(w: &Window) -> Option<String> {
    w.query_all(By::new().predicate(|node| node.is_focused())).next().and_then(|node| node.accesskit_node().label())
}

/// The Page dialog's controls in the order Tab reaches them, the list counted as `list`: pressed `pressed` times. A label the dialog does
/// not own (the mode's surface, say) is passed over.
fn page_dialog_tab_order(w: &mut Window, pressed: usize) -> Vec<&'static str> {
    let mut order: Vec<&'static str> = Vec::new();
    for _ in 0..pressed {
        tap(w, Key::Tab, Modifiers::NONE);
        let Some(label) = focused_label(w) else { continue };
        let control = match label.as_str() {
            "Help" => "help",
            "OK" => "ok",
            "Cancel" => "cancel",
            _ if label.contains(", page") => "list",
            // The mode's own surface is behind the dialog, and the dialog owns no part of it.
            _ if label.starts_with("Presentation Mode") => continue,
            other => panic!("Tab left the Page dialog for `{other}`"),
        };
        if order.last().copied() != Some(control) {
            order.push(control);
        }
    }
    order
}

/// Two clicks at `at` in one frame: a double-click (the test window's frames are farther apart than egui's double-click time).
fn double_click_at(w: &mut Window, at: Pos2) {
    for _ in 0..3 {
        move_to(w, at);
    }
    for pressed in [true, false, true, false] {
        w.input_mut().events.push(Event::PointerButton { pos: at, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
    }
    w.step();
    w.rest();
}

/// The drawing of the census's Go To (msg_8a74e5c0597d, msg_79823897f81c): three foreground pages and one background page, page 4, with the window on page 2.
fn three_pages_and_a_background() -> Window {
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    session.execute("page.add", &json!({})).unwrap();
    session.execute("page.add", &json!({})).unwrap();
    session.execute("page.add", &json!({"background": true})).unwrap();
    let mut w = window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), RESTORED);
    w.rest();
    assert!(w.state().session().document().unwrap().page(4).unwrap().background);
    run_command(&mut w, "page.select", json!({"id": 2}));
    w
}

/// The drawing (census msg_ce52fee898ae): three foreground pages, Page-1 to Page-3, and two background pages, Background-1 and
/// Background-2, with the window on page 2.
fn three_pages_and_two_backgrounds() -> Window {
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    session.execute("page.add", &json!({})).unwrap();
    session.execute("page.add", &json!({})).unwrap();
    session.execute("page.add", &json!({"background": true, "name": "Background-1"})).unwrap();
    session.execute("page.add", &json!({"background": true, "name": "Background-2"})).unwrap();
    let mut w = window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), RESTORED);
    w.rest();
    let doc = w.state().session().document().unwrap();
    assert_eq!(doc.page(4).map(|p| (p.name.to_string(), p.background)), Some(("Background-1".to_owned(), true)));
    assert_eq!(doc.page(5).map(|p| (p.name.to_string(), p.background)), Some(("Background-2".to_owned(), true)));
    run_command(&mut w, "page.select", json!({"id": 2}));
    w
}

/// The menu on the last of three pages: exactly Previous Page, Next Page, Go To and Close, in that order, from the right click and from Shift+F10, with Next Page quiet;
/// Previous Page then shows page 2.
fn the_menu_has_its_four_items(w: &mut Window) {
    tap(w, Key::F10, Modifiers::SHIFT);
    assert_eq!(rows_named(w, "presentation.menu."), ["previous", "next", "goto", "close"], "Shift+F10 opens it");
    tap(w, Key::Escape, Modifiers::NONE);
    assert!(w.state().presenting(), "Esc closes the menu and the mode stays");
    let at = w.state().element("presentation").unwrap().rect.center();
    right_click_at(w, at);
    assert_eq!(rows_named(w, "presentation.menu."), ["previous", "next", "goto", "close"], "the four items, in that order");
    assert!(usable(w, "presentation.menu.previous"), "Previous Page works on the last page");
    assert!(!usable(w, "presentation.menu.next"), "Next Page is quiet on the last page");
    w.get_by_label_contains("Previous Page");
    press(w, "presentation.menu.previous");
    w.rest();
    assert_eq!(shown(w), Some(2));
    right_click_at(w, at);
    assert!(usable(w, "presentation.menu.previous") && usable(w, "presentation.menu.next"), "on page 2 both work");
    tap(w, Key::Escape, Modifiers::NONE);
}

/// The Go To on page 2 of three foreground pages and no background page: one flat list of Foreground, a divider, Background, the pages numbered 1 to 3 with page 2
/// ticked, and Page...; the labels and the divider stay with no background page, and a click on a label keeps the menu open and the page shown; choosing page 3 shows it.
fn go_to_is_one_flat_list(w: &mut Window) {
    open_go_to(w);
    let rows = ["foreground", "divider", "background", "page.1", "page.2", "page.3", "dialog"];
    assert_eq!(rows_named(w, "presentation.menu.goto."), rows, "Go To is one flat list, the labels and the divider kept with no background page");
    w.get_by_label("Foreground");
    w.get_by_label("Background");
    w.get_by_label("Page...");
    assert!(usable(w, "presentation.menu.goto.foreground") && usable(w, "presentation.menu.goto.background"), "the labels are inert, not quiet");
    assert!(ticked(w, "2 Page-2"), "the pages are numbered and by name, and the page shown is ticked");
    assert!(!ticked(w, "1 Page-1") && !ticked(w, "3 Page-3"));
    for label in ["presentation.menu.goto.foreground", "presentation.menu.goto.background"] {
        press(w, label);
        w.rest();
        assert_eq!(rows_named(w, "presentation.menu.goto."), rows, "a click on {label} keeps the menu open");
        assert_eq!(shown(w), Some(2), "and changes nothing");
    }
    press(w, "presentation.menu.goto.page.3");
    w.rest();
    assert_eq!(shown(w), Some(3), "a page chosen in Go To is shown at once");
    assert!(elements_named(w, "presentation.menu.").is_empty(), "and the menu closes");
    assert!(w.state().presenting());
}

/// On page 3 of three, a right-click opens exactly Previous Page, Next Page, Go To and Close in that order, Next Page quiet on the last page (observed).
/// Previous Page shows page 2; on page 2, Go To is one flat list: Foreground, a divider, Background, the numbered pages 1 to 3 with page 2 ticked, then Page... (with no
/// background page, the two labels and the divider stay); choosing page 3 shows it (observed, msg_79823897f81c); Close leaves as Esc does and gives the window back.
/// Nothing in the drawing changes.
#[test]
fn pres_v6_the_menu_is_previous_next_go_to_and_close_and_go_to_is_one_flat_list() {
    let mut w = three_pages(RESTORED);
    run_command(&mut w, "page.select", json!({"id": 3}));
    // A blank drawing starts with the grid off: it is put on, as, so that its coming back is seen.
    run_command(&mut w, "view.grid", json!({"on": true}));
    let (dirty, undo) = (w.state().is_dirty(), undo_len(&w));
    tap(&mut w, Key::F5, Modifiers::NONE);
    system_full_screen(&mut w, true, MONITOR);
    assert_eq!(shown(&w), Some(3));
    the_menu_has_its_four_items(&mut w);
    go_to_is_one_flat_list(&mut w);

    // Close leaves and gives the window back.
    let at = w.state().element("presentation").unwrap().rect.center();
    right_click_at(&mut w, at);
    let sent = press_commands(&mut w, "presentation.menu.close");
    assert!(!w.state().presenting(), "Close leaves");
    assert!(asked_full_screen(&sent, false), "the window leaves full screen: {sent:?}");
    assert_eq!(inner_size(&sent), Some(Vec2::from(RESTORED)), "at the size it had: {sent:?}");
    system_full_screen(&mut w, false, RESTORED);
    the_window_is_back(&w);
    assert_eq!(w.state().window_state()["page"], 3, "the page last shown is the current page");
    assert_eq!((w.state().is_dirty(), undo_len(&w)), (dirty, undo), "nothing in the drawing changed");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The Page dialog as it opens with `selected` selected: the rows `pages` in one column, Cancel and Help usable, and OK active unless the row selected is the page
/// shown.
fn the_page_dialog_opens_on(w: &Window, pages: &[&str], selected: u32) {
    assert_eq!(rows_named(w, "pageDialog.page."), pages, "every page in one column, in the drawing's order");
    assert_eq!(page_dialog(w)["selected"], selected);
    assert_eq!(usable(w, "pageDialog.ok"), shown(w) != Some(u64::from(selected)), "OK is inactive while the row selected is the page shown");
    assert!(usable(w, "pageDialog.cancel"));
    assert!(usable(w, "pageDialog.help"), "Help opens the dialog's topic");
    w.get_by_label("OK");
    w.get_by_label("Cancel");
}

/// The dialog from page 2 of three, part one: the first row selected and OK active, since page 1 is not on show; End selects the last row and Enter shows it; the
/// dialog opened again selects its first row again (the census saw the first row on every opening it sampled), with OK active because that row is not the page shown; End
/// selects the page shown and leaves OK inactive, so Enter does nothing; Home makes OK active; Cancel keeps the page shown and the mode on.
fn the_dialog_opens_on_the_first_row_and_ok_is_inactive_on_the_page_shown(w: &mut Window) {
    open_page_dialog(w);
    the_page_dialog_opens_on(w, &["1", "2", "3"], 1);
    assert!(ticked(w, "Page-1, page"), "the first row is selected, and says it is a page");
    w.get_by_label("Page-2, page, shown");
    tap(w, Key::End, Modifiers::NONE);
    assert_eq!(page_dialog(w)["selected"], 3, "End selects the last row");
    assert_eq!(shown(w), Some(2), "the list's keys show nothing by themselves");
    tap(w, Key::Enter, Modifiers::NONE);
    assert!(page_dialog(w).is_null(), "Enter closes the dialog");
    assert_eq!(shown(w), Some(3), "and shows the page selected");

    open_page_dialog(w);
    the_page_dialog_opens_on(w, &["1", "2", "3"], 1);
    assert!(ticked(w, "Page-1, page"), "opened again, the first row is the one selected");
    for (key, selected) in [(Key::ArrowUp, 1), (Key::ArrowDown, 2), (Key::Home, 1), (Key::End, 3), (Key::ArrowUp, 2)] {
        tap(w, key, Modifiers::NONE);
        assert_eq!(page_dialog(w)["selected"], selected, "{key:?}");
        assert!(w.state().presenting(), "{key:?} is the list's, not the mode's");
    }
    tap(w, Key::End, Modifiers::NONE);
    assert_eq!(page_dialog(w)["selected"], 3);
    assert!(!usable(w, "pageDialog.ok"), "OK is inactive while the row selected is the page shown");
    tap(w, Key::Enter, Modifiers::NONE);
    assert!(page_dialog(w).is_object(), "Enter does nothing while OK is inactive");
    tap(w, Key::Home, Modifiers::NONE);
    assert!(usable(w, "pageDialog.ok"), "a row that is not on show makes OK active");
    press(w, "pageDialog.cancel");
    w.rest();
    assert!(page_dialog(w).is_null(), "Cancel closes the dialog");
    assert!(w.state().presenting(), "and keeps the mode on");
    assert_eq!(shown(w), Some(3), "on the page shown");
}

/// The dialog, part two: a click selects and OK shows; a double-click shows; one Esc closes the dialog with the mode on, and a second Esc leaves the mode.
fn ok_and_a_double_click_show_the_page_and_two_escs_leave(w: &mut Window) {
    open_page_dialog(w);
    press(w, "pageDialog.page.1");
    w.rest();
    assert_eq!(page_dialog(w)["selected"], 1, "a click selects a row");
    press(w, "pageDialog.ok");
    w.rest();
    assert!(page_dialog(w).is_null(), "OK closes the dialog");
    assert_eq!(shown(w), Some(1), "and shows the page selected");
    open_page_dialog(w);
    let at = w.state().element("pageDialog.page.2").unwrap().rect.center();
    double_click_at(w, at);
    assert!(page_dialog(w).is_null(), "a double-click takes the page");
    assert_eq!(shown(w), Some(2));
    // A click on the page under the dialog goes nowhere: the dialog is modal.
    open_page_dialog(w);
    click_at(w, egui::pos2(40.0, 40.0));
    assert!(page_dialog(w).is_object() && shown(w) == Some(2), "a click outside the dialog moves nothing");
    tap(w, Key::Escape, Modifiers::NONE);
    assert!(page_dialog(w).is_null(), "one Esc closes the dialog");
    assert!(w.state().presenting(), "and the mode stays on");
    assert_eq!(shown(w), Some(2));
    tap(w, Key::Escape, Modifiers::NONE);
    assert!(!w.state().presenting(), "a second Esc leaves the mode");
}

/// Observed, msg_513ba5b0e5b7 and msg_79823897f81c: Page... opens the Page dialog with every page in one column and the first row selected, OK active
/// because page 1 is not on show; End selects the last row; Enter shows that page; opened again on the page shown, its row selected leaves OK inactive; Cancel and one Esc
/// keep the page shown and the mode on, and a second Esc leaves the mode; OK and a double-click show the page selected. Nothing in the drawing changes.
#[test]
fn pres_v6_page_opens_the_page_dialog_on_its_first_row_whose_ok_is_inactive_on_the_page_shown() {
    let mut w = three_pages(RESTORED);
    run_command(&mut w, "page.select", json!({"id": 2}));
    let (dirty, undo, revision) = (w.state().is_dirty(), undo_len(&w), w.state().session().revision());
    tap(&mut w, Key::F5, Modifiers::NONE);
    system_full_screen(&mut w, true, MONITOR);
    assert_eq!(shown(&w), Some(2));
    the_dialog_opens_on_the_first_row_and_ok_is_inactive_on_the_page_shown(&mut w);
    ok_and_a_double_click_show_the_page_and_two_escs_leave(&mut w);
    assert_eq!(w.state().window_state()["page"], 2, "the page last shown is the current page");
    assert_eq!(w.state().is_dirty(), dirty, "the drawing is not marked unsaved");
    assert_eq!(undo_len(&w), undo, "the undo list is as it was");
    assert_eq!(w.state().session().revision(), revision, "nothing in the drawing changed");
    assert_eq!(w.state().ui_panics(), 0);
}

/// In the mode on page 1, the Page dialog opens with page 1 selected and OK inactive, because the row selected is the page shown.
#[test]
fn the_page_dialog_opens_on_the_first_row_with_ok_inactive_on_page_1() {
    let mut w = three_pages(RESTORED);
    tap(&mut w, Key::F5, Modifiers::NONE);
    system_full_screen(&mut w, true, MONITOR);
    assert_eq!(shown(&w), Some(1));
    open_page_dialog(&mut w);
    the_page_dialog_opens_on(&w, &["1", "2", "3"], 1);
    assert!(ticked(&w, "Page-1, page, shown"), "the first row is the page shown");
    assert!(!usable(&w, "pageDialog.ok"), "OK is inactive while the row selected is the page shown");
    tap(&mut w, Key::Escape, Modifiers::NONE);
    assert!(page_dialog(&w).is_null(), "one Esc closes the dialog");
    assert!(w.state().presenting(), "and the mode stays on");
}

/// The census's drawing, from page 2: Go To lists the three pages and then the background page, numbered on through them; choosing the background page
/// shows it at once, and Page Down then stays on it; choosing page 1 goes back to the foreground pages.
fn go_to_reaches_the_background_page(w: &mut Window) {
    let background = page_name(w, 4);
    open_go_to(w);
    let rows = ["foreground", "divider", "background", "page.1", "page.2", "page.3", "page.4", "dialog"];
    assert_eq!(rows_named(w, "presentation.menu.goto."), rows, "the foreground pages, then the background pages");
    assert!(
        !ticked(w, &format!("4 {background}")),
        "the background page's number runs on from the three pages, and the page shown is not among them"
    );
    press(w, "presentation.menu.goto.page.4");
    w.rest();
    assert_eq!(shown(w), Some(4), "the background page is shown at once");
    assert_eq!((mode(w)["backgrounds"].as_bool(), mode(w)["count"].as_u64()), (Some(true), Some(1)), "the mode moves through the background pages");
    tap(w, Key::PageDown, Modifiers::NONE);
    assert_eq!(shown(w), Some(4), "Page Down stays on the background page");
    open_go_to(w);
    assert!(ticked(w, &format!("4 {background}")), "the background page shown is ticked");
    press(w, "presentation.menu.goto.page.1");
    w.rest();
    assert_eq!((shown(w), mode(w)["backgrounds"].as_bool(), mode(w)["count"].as_u64()), (Some(1), Some(false), Some(3)));
}

/// Observed, msg_513ba5b0e5b7 and msg_79823897f81c: in a drawing of three foreground pages and a background page, Go To reaches the
/// background page and back; the Page dialog lists the four pages in the drawing's order, each row marked by its kind; End selects the last row, the background page, OK
/// shows it in the mode, and Esc then leaves the mode with the background page the active page. Nothing in the drawing changes.
#[test]
fn pres_v6_end_in_the_page_dialog_shows_the_background_page_which_stays_current_after_leaving() {
    let mut w = three_pages_and_a_background();
    let (dirty, undo, revision) = (w.state().is_dirty(), undo_len(&w), w.state().session().revision());
    tap(&mut w, Key::F5, Modifiers::NONE);
    system_full_screen(&mut w, true, MONITOR);
    assert_eq!((shown(&w), mode(&w)["count"].as_u64()), (Some(2), Some(3)), "the mode moves through the three foreground pages");
    go_to_reaches_the_background_page(&mut w);

    open_page_dialog(&mut w);
    the_page_dialog_opens_on(&w, &["1", "2", "3", "4"], 1);
    assert!(ticked(&w, "Page-1, page, shown"), "the first row is the page shown: OK is inactive");
    w.get_by_label(&format!("{}, background page", page_name(&w, 4)));
    tap(&mut w, Key::End, Modifiers::NONE);
    assert_eq!(page_dialog(&w)["selected"], 4, "End selects the last row, the background page");
    assert!(usable(&w, "pageDialog.ok"), "and makes OK active");
    press(&mut w, "pageDialog.ok");
    w.rest();
    assert_eq!(shown(&w), Some(4), "OK shows the background page in the mode");
    assert_eq!(mode(&w)["backgrounds"], true, "the mode now moves through the background pages");

    tap(&mut w, Key::Escape, Modifiers::NONE);
    assert!(!w.state().presenting(), "Esc leaves the mode");
    assert_eq!(w.state().window_state()["page"], 4, "the background page shown is the active page after leaving");
    assert_eq!(w.state().is_dirty(), dirty, "the drawing is not marked unsaved");
    assert_eq!(undo_len(&w), undo, "the undo list is as it was");
    assert_eq!(w.state().session().revision(), revision, "nothing in the drawing changed");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Observed, census msg_ce52fee898ae, F387: in a drawing of three foreground and two background pages, Go To numbers the pages on
/// through the background pages: "1 Page-1", "2 Page-2", "3 Page-3", "4 Background-1", "5 Background-2". The shown background page stays ticked under its number.
#[test]
fn go_to_numbers_on_through_the_background_pages() {
    let mut w = three_pages_and_two_backgrounds();
    tap(&mut w, Key::F5, Modifiers::NONE);
    system_full_screen(&mut w, true, MONITOR);
    open_go_to(&mut w);
    for label in ["1 Page-1", "2 Page-2", "3 Page-3", "4 Background-1", "5 Background-2"] {
        w.get_by_label(label);
    }
    assert!(ticked(&w, "2 Page-2"), "the page shown is ticked");
    assert!(!ticked(&w, "4 Background-1") && !ticked(&w, "5 Background-2"));
    press(&mut w, "presentation.menu.goto.page.5");
    w.rest();
    assert_eq!(shown(&w), Some(5), "the second background page is shown");
    open_go_to(&mut w);
    assert!(ticked(&w, "5 Background-2"), "and ticked under the number it went on to");
    press(&mut w, "presentation.menu.goto.page.4");
    w.rest();
    assert_eq!(shown(&w), Some(4), "the first background page keeps its number too");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Observed, census msg_ce52fee898ae, F387: the Page dialog's Tab order is the list, Help, OK and Cancel, and back to the list; with OK
/// disabled it is the list, Help, Cancel, and back to the list.
#[test]
fn the_page_dialog_takes_its_controls_in_the_census_tab_order() {
    let mut w = three_pages(RESTORED);
    run_command(&mut w, "page.select", json!({"id": 2}));
    tap(&mut w, Key::F5, Modifiers::NONE);
    system_full_screen(&mut w, true, MONITOR);
    open_page_dialog(&mut w);
    assert!(usable(&w, "pageDialog.ok"), "page 1 is selected while page 2 is shown: OK works");
    let order = page_dialog_tab_order(&mut w, 5);
    assert_eq!(order, ["list", "help", "ok", "cancel", "list"], "with OK enabled: {order:?}");
    tap(&mut w, Key::Escape, Modifiers::NONE);
    assert!(w.state().presenting());

    run_command(&mut w, "page.select", json!({"id": 1}));
    w.rest();
    open_page_dialog(&mut w);
    assert!(!usable(&w, "pageDialog.ok"), "the first row is the page shown: OK is inactive");
    let order = page_dialog_tab_order(&mut w, 4);
    assert_eq!(order, ["list", "help", "cancel", "list"], "with OK disabled, OK is skipped: {order:?}");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The mode's surface tells a screen reader where it is: "Presentation Mode, {page name}, page {n} of {m}".
#[test]
fn the_mode_says_the_page_and_its_place_to_a_screen_reader() {
    let mut w = three_pages(RESTORED);
    tap(&mut w, Key::F5, Modifiers::NONE);
    w.get_by_label("Presentation Mode, Page-1, page 1 of 3");
    tap(&mut w, Key::PageDown, Modifiers::NONE);
    w.get_by_label("Presentation Mode, Page-2, page 2 of 3");
}

/// A close from the system (Alt+F4, the frame's button) leaves the mode first, then asks about unsaved changes as it always does.
#[test]
fn a_close_leaves_the_mode_and_then_asks_about_unsaved_changes() {
    let mut w = three_pages(RESTORED);
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 4.0}));
    assert!(w.state().is_dirty());
    tap(&mut w, Key::F5, Modifiers::NONE);
    system_full_screen(&mut w, true, MONITOR);
    w.input_mut().viewports.entry(ViewportId::ROOT).or_default().events.push(egui::ViewportEvent::Close);
    w.step();
    let sent = commands(&w);
    w.rest();
    assert!(!w.state().presenting(), "the close leaves the mode");
    assert!(asked_full_screen(&sent, false), "{sent:?}");
    assert!(sent.iter().any(|c| matches!(c, ViewportCommand::CancelClose)), "and the window asks before it closes: {sent:?}");
    assert!(w.state().is_modal_open(), "the question about unsaved changes is on the screen");
}

/// Pictures of the mode as DiaCraft draws it, written to the folder `PRESENTATION_DUMP` names, for a person to look at: the window before, the mode on a page with shapes
/// (in both themes), the right-click menu, a page over its background, and the window after. Not a test of anything.
#[test]
#[ignore = "writes pictures of Presentation Mode to PRESENTATION_DUMP, for a person to look at"]
fn a_look_at_presentation_mode() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("PRESENTATION_DUMP").expect("PRESENTATION_DUMP names the folder to write to"));
    for theme in ["light", "dark"] {
        let textures = Textures::default();
        let mut session = Session::new();
        session.execute("file.new", &json!({})).unwrap();
        session.execute("page.add", &json!({})).unwrap();
        session.execute("page.add", &json!({"background": true})).unwrap();
        session.execute("page.background", &json!({"background": 3, "page": 1})).unwrap();
        session.execute("page.background", &json!({"background": 3, "page": 2})).unwrap();
        let title = session.execute("shape.drop", &json!({"master": "rectangle", "page": 3, "x": 5.5, "y": 7.6})).unwrap()["id"].as_u64().unwrap();
        session.execute("shape.set_text", &json!({"id": title, "page": 3, "text": "Quarterly plan"})).unwrap();
        for (master, x, y, text) in [("rectangle", 2.5, 4.5, "Start"), ("diamond", 5.5, 4.5, "Decide"), ("ellipse", 8.5, 4.5, "Done")] {
            let id = session.execute("shape.drop", &json!({"master": master, "page": 1, "x": x, "y": y})).unwrap()["id"].as_u64().unwrap();
            session.execute("shape.set_text", &json!({"id": id, "page": 1, "text": text})).unwrap();
        }
        let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer());
        let mut w = egui_kittest::Harness::builder().with_size(RESTORED).with_step_dt(1.0 / 60.0).renderer(textures.clone()).build_eframe(|_| {
            app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline())
        });
        w.rest();
        run_command(&mut w, "window.theme", json!({ "theme": theme }));
        run_command(&mut w, "page.select", json!({"id": 1}));
        let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{theme}-{name}.png")), paint(w, &textures));
        shot(&w, "1-before");
        tap(&mut w, Key::F5, Modifiers::NONE);
        system_full_screen(&mut w, true, [1280.0, 720.0]);
        shot(&w, "2-mode-page-1");
        let at = w.state().element("presentation").unwrap().rect.center();
        right_click_at(&mut w, at);
        shot(&w, "3-menu");
        tap(&mut w, Key::Escape, Modifiers::NONE);
        assert!(w.state().presenting(), "Esc closes the menu and the mode stays");
        // Go To's list, then the Page dialog as it opens and with End pressed.
        open_go_to(&mut w);
        shot(&w, "3b-go-to");
        tap(&mut w, Key::Escape, Modifiers::NONE);
        open_page_dialog(&mut w);
        shot(&w, "3c-page-dialog");
        tap(&mut w, Key::End, Modifiers::NONE);
        shot(&w, "3d-page-dialog-end");
        // A small screen: the dialog and its list shrink, and nothing is cut.
        system_full_screen(&mut w, true, [420.0, 300.0]);
        shot(&w, "3e-page-dialog-small");
        system_full_screen(&mut w, true, [1280.0, 720.0]);
        tap(&mut w, Key::Escape, Modifiers::NONE);
        assert!(w.state().presenting(), "Esc closes the dialog and the mode stays");
        tap(&mut w, Key::PageDown, Modifiers::NONE);
        shot(&w, "4-mode-page-2-background-only");
        tap(&mut w, Key::Escape, Modifiers::NONE);
        system_full_screen(&mut w, false, RESTORED);
        shot(&w, "5-after");
    }
}

/// Deleting the page selected in the Page dialog moves the selection to the first page, and the list scrolls to it: a list left scrolled to the bottom would
/// leave the new row out of sight.
#[test]
fn deleting_the_selected_page_scrolls_the_page_dialog_to_the_first_page() {
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    for _ in 0..19 {
        session.execute("page.add", &json!({})).unwrap();
    }
    let mut w = window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), RESTORED);
    w.rest();
    run_command(&mut w, "page.select", json!({"id": 2}));
    tap(&mut w, Key::F5, Modifiers::NONE);
    system_full_screen(&mut w, true, MONITOR);
    open_page_dialog(&mut w);
    tap(&mut w, Key::End, Modifiers::NONE);
    assert_eq!(page_dialog(&w)["selected"], 20, "End selects the last page");
    run_command(&mut w, "page.delete", json!({"id": 20}));
    assert_eq!(page_dialog(&w)["selected"], 1, "the first page is selected when the selected one is gone");
    let list = w.state().element("pageDialog.list").unwrap_or_else(|| panic!("the list is drawn")).rect;
    let first = w.state().element("pageDialog.page.1").unwrap_or_else(|| panic!("the list did not scroll to the first page")).rect;
    assert!(first.min.y >= list.min.y - 0.5 && first.max.y <= list.max.y + 0.5, "the first page is in sight: {first:?} in {list:?}");
}

/// Presses Tab until the control named `label` has the focus.
fn tab_to(w: &mut Window, label: &str) {
    for _ in 0..8 {
        if focused_label(w).as_deref() == Some(label) {
            return;
        }
        tap(w, Key::Tab, Modifiers::NONE);
    }
    panic!("Tab did not reach {label}: the focus is on {:?}", focused_label(w));
}

/// CodeRabbit s5-13 #14: Enter presses the button that has the focus. On Cancel it closes the dialog and takes nothing; on Help, which is quiet, it does
/// nothing; on OK it takes the page selected.
#[test]
fn enter_on_a_button_of_the_page_dialog_presses_that_button() {
    let mut w = three_pages(RESTORED);
    run_command(&mut w, "page.select", json!({"id": 2}));
    tap(&mut w, Key::F5, Modifiers::NONE);
    system_full_screen(&mut w, true, MONITOR);

    open_page_dialog(&mut w);
    tap(&mut w, Key::End, Modifiers::NONE);
    tab_to(&mut w, "Cancel");
    tap(&mut w, Key::Enter, Modifiers::NONE);
    assert!(page_dialog(&w).is_null(), "Enter on Cancel closes the dialog");
    assert_eq!(shown(&w), Some(2), "and takes nothing");
    assert!(w.state().presenting());

    open_page_dialog(&mut w);
    tap(&mut w, Key::End, Modifiers::NONE);
    tab_to(&mut w, "Help");
    tap(&mut w, Key::Enter, Modifiers::NONE);
    assert!(page_dialog(&w).is_object(), "Help leaves the dialog open");
    assert_eq!(shown(&w), Some(2));
    assert_eq!(w.state().window_state()["help"]["context"], "dialog:page", "and takes the Page dialog's help");

    tab_to(&mut w, "OK");
    tap(&mut w, Key::Enter, Modifiers::NONE);
    assert!(page_dialog(&w).is_null(), "Enter on OK takes the page");
    assert_eq!(shown(&w), Some(3));
    assert_eq!(w.state().ui_panics(), 0);
}

/// CodeRabbit s5-13 #9: the list of the Page dialog is one Tab stop, and the arrows move the selection inside it.
#[test]
fn the_page_dialogs_list_is_one_tab_stop_and_the_arrows_move_inside_it() {
    let mut w = three_pages(RESTORED);
    run_command(&mut w, "page.select", json!({"id": 2}));
    tap(&mut w, Key::F5, Modifiers::NONE);
    system_full_screen(&mut w, true, MONITOR);
    open_page_dialog(&mut w);
    tap(&mut w, Key::Tab, Modifiers::NONE);
    assert!(focused_label(&w).is_some_and(|l| l.contains(", page")), "the first Tab reaches the list: {:?}", focused_label(&w));
    for (key, selected) in [(Key::ArrowDown, 2), (Key::ArrowDown, 3), (Key::Home, 1), (Key::End, 3), (Key::ArrowUp, 2)] {
        tap(&mut w, key, Modifiers::NONE);
        assert_eq!(page_dialog(&w)["selected"], selected, "{key:?}");
        assert!(focused_label(&w).is_some_and(|l| l.contains(", page")), "{key:?} keeps the focus in the list: {:?}", focused_label(&w));
    }
    tap(&mut w, Key::Tab, Modifiers::NONE);
    assert_eq!(focused_label(&w).as_deref(), Some("Help"), "one Tab leaves the list");
    assert_eq!(w.state().ui_panics(), 0);
}

/// CodeRabbit s5-14 #3: the answer of the state, asked before the next frame, gives the rect of the page it names.
#[test]
fn the_mode_gives_the_rect_of_the_page_it_names_before_the_next_frame() {
    let mut w = three_pages(RESTORED);
    run_command(&mut w, "page.size", json!({"width": 5, "height": 20, "page": 2}));
    run_command(&mut w, "page.select", json!({"id": 1}));
    tap(&mut w, Key::F5, Modifiers::NONE);
    system_full_screen(&mut w, true, MONITOR);
    w.rest();
    let before = mode(&w);
    w.state_mut().execute("page.select", &json!({"id": 2})).unwrap();
    let now = mode(&w);
    assert_eq!(now["page"], 2);
    let rect: Vec<f64> = now["pageRect"].as_array().expect("a rect").iter().map(|v| v.as_f64().unwrap()).collect();
    let ratio = rect[2] / rect[3];
    assert!((ratio - 0.25).abs() < 0.01, "the rect of page 2 (5 by 20), not of page 1 ({before}): {now}");
    // A frame later the answer is the same.
    w.rest();
    assert_eq!(mode(&w)["pageRect"], now["pageRect"]);
    assert_eq!(w.state().ui_panics(), 0);
}
