//! In the window: the Backgrounds and the Borders & Titles galleries show the current choice of the page on view (None, a design picked, and None again after an undo),
//! and a border's Hide Footer item is on the shortcut menu of the border. What is checked is what the window drew and the drawing the commands changed. The pictures of `a_look_at_the_galleries`
//! are for a person to look at.

use diacraft_engine::draw::shape_frame;
use egui::Shape as Paint;
use egui_kittest::kittest::Queryable;
use serde_json::json;

use crate::editing::edit_window;
use crate::support::{Rest, Window, click, move_to, press, run_command};

/// A window on a new drawing, on the Design tab.
fn design_window() -> Window {
    let mut w = edit_window([1400.0, 900.0]);
    run_command(&mut w, "window.tab", json!({"tab": "Design"}));
    w
}

fn open_gallery(w: &mut Window, control: &str) {
    let direct = format!("ribbon.Design.{control}");
    if w.state().element(&direct).is_none() {
        press(w, "ribbon.Design.fold.GroupBackgrounds");
        w.rest();
    }
    press(w, &direct);
    w.rest();
}

fn close_menu(w: &mut Window) {
    w.input_mut().events.push(egui::Event::Key {
        key: egui::Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    });
    w.step();
    w.rest();
}

/// A right click at `pos`: the pointer comes, the button goes down and up.
fn right_click(w: &mut Window, pos: egui::Pos2) {
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false] {
        w.input_mut().events.push(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
        w.step();
    }
    w.rest();
}

/// The widths, in tenths of a point, of the strokes drawn on the tile `name`.
fn ring_widths(w: &Window, name: &str) -> Vec<u32> {
    fn walk(shape: &Paint, tile: egui::Rect, out: &mut Vec<u32>) {
        match shape {
            Paint::Vec(list) => list.iter().for_each(|s| walk(s, tile, out)),
            Paint::Rect(r) if r.stroke.width > 0.0 && tile.expand(0.5).contains_rect(r.rect) => out.push((r.stroke.width * 10.0).round() as u32),
            _ => {}
        }
    }
    let tile = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect;
    let mut out = Vec::new();
    for clipped in &w.output().shapes {
        walk(&clipped.shape, tile, &mut out);
    }
    out
}

/// Whether the tile `name` is drawn as the current choice: the mark of 2 points.
fn is_current(w: &Window, name: &str) -> bool {
    ring_widths(w, name).contains(&20)
}

/// The galleries and their last design.
const GALLERIES: [(&str, &str, &str); 2] =
    [("BackgroundsGallery", "background", "sketch-paper"), ("BordersAndTitlesGallery", "border", "paper-anchorage")];

#[test]
fn each_gallery_shows_the_current_choice_of_the_page_none_a_design_and_none_again_after_an_undo() {
    for (control, family, last) in GALLERIES {
        let mut w = design_window();
        let none = format!("menu.design.{family}.none");
        let design = format!("menu.design.{family}.{last}");
        open_gallery(&mut w, control);
        assert!(is_current(&w, &none), "{control}: a new page shows None as its choice");
        assert!(!is_current(&w, &design), "{control}");
        let pos = w.state().element(&design).unwrap().rect.center();
        click(&mut w, pos);
        w.rest();
        open_gallery(&mut w, control);
        assert!(is_current(&w, &design), "{control}: the design picked is marked");
        assert!(!is_current(&w, &none), "{control}: None is not");
        close_menu(&mut w);
        run_command(&mut w, "edit.undo", json!({}));
        open_gallery(&mut w, control);
        assert!(is_current(&w, &none), "{control}: after the undo, None again");
        assert!(!is_current(&w, &design), "{control}");
    }
}

#[test]
fn a_borders_shortcut_menu_holds_hide_footer_and_choosing_it_hides_the_footer_in_one_step() {
    let mut w = design_window();
    open_gallery(&mut w, "BordersAndTitlesGallery");
    let pos = w.state().element("menu.design.border.harbor-docket").unwrap().rect.center();
    click(&mut w, pos);
    w.rest();
    let back = w.state().session().document().unwrap().page(1).unwrap().back_page.expect("a design page");
    let group = w.state().session().document().unwrap().page(back).unwrap().shapes.iter().find(|s| !s.children.is_empty()).unwrap().id;
    let hidden_footers = |w: &Window| {
        let doc = w.state().session().document().unwrap();
        let group = doc.page(back).unwrap().shapes.iter().find(|s| s.id == group).unwrap();
        group
            .children
            .iter()
            .filter(|member| member.sheet.cell("HideText").and_then(|c| c.value.as_ref()).and_then(|v| v.number()).is_some_and(|n| n != 0.0))
            .count()
    };
    assert_eq!(hidden_footers(&w), 0, "the footer shows before Hide Footer");
    // The border's own menu, opened by a right click on the border page.
    run_command(&mut w, "page.select", json!({"id": back}));
    w.rest();
    let frame = shape_frame(w.state().session().document().unwrap(), back, group).expect("the border's frame");
    let centre = w.state().screen_point_at((frame.x + frame.width / 2.0, frame.y + frame.height / 2.0)).expect("the border is drawn");
    right_click(&mut w, centre);
    assert!(w.state().element("menu.ShapeAction.HideFooter").is_some(), "the border's shortcut menu holds Hide Footer");
    w.get_by_label("Hide Footer");
    let steps = w.state().session().history().map_or(0, |h| h.undo_len());
    press(&mut w, "menu.ShapeAction.HideFooter");
    w.rest();
    assert_eq!(w.state().session().history().map_or(0, |h| h.undo_len()), steps + 1, "Hide Footer is one undo step");
    assert_eq!(hidden_footers(&w), 2, "the page number and the date are hidden");
    let items = w.state_mut().execute("shape.actions", &json!({"id": group, "page": back})).unwrap();
    assert_eq!(items["items"][0]["checked"], true, "{items}");
}

/// Pictures of the two galleries with a current choice, and of a page with a background and a border, written to the folder `GALLERY_DUMP` names, for a person to look at. Not a test of
/// anything.
#[test]
#[ignore = "writes pictures of the galleries to GALLERY_DUMP, for a person to look at"]
fn a_look_at_the_galleries() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("GALLERY_DUMP").expect("GALLERY_DUMP names the folder to write to"));
    for (control, family, last) in GALLERIES {
        let textures = Textures::default();
        let session = diacraft_testkit::fixtures::landscape_session();
        let app = diacraft_ui_egui::DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
        let mut w = crate::support::fast_window_with(app, [1400.0, 900.0], textures.clone());
        w.rest();
        run_command(&mut w, "view.zoom", json!({"percent": 100}));
        run_command(&mut w, "window.tab", json!({"tab": "Design"}));
        w.state_mut().execute(&format!("page.design_{family}"), &json!({"design": last, "page": 1})).unwrap();
        w.rest();
        open_gallery(&mut w, control);
        for _ in 0..10 {
            w.step();
        }
        save_png(&dir.join(format!("{family}-gallery-current.png")), paint(&w, &textures));
    }
    let textures = Textures::default();
    let session = diacraft_testkit::fixtures::landscape_session();
    let app = diacraft_ui_egui::DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
    let mut w = crate::support::fast_window_with(app, [1400.0, 900.0], textures.clone());
    w.rest();
    w.state_mut().execute("page.design_background", &json!({"design": "estuary-wash", "page": 1})).unwrap();
    w.state_mut().execute("page.design_border", &json!({"design": "beacon-notch", "page": 1})).unwrap();
    w.state_mut().execute("page.design_title", &json!({"text": "Quarterly plan", "page": 1})).unwrap();
    run_command(&mut w, "view.fitPage", json!({}));
    for _ in 0..10 {
        w.step();
    }
    w.rest();
    save_png(&dir.join("page-with-border-and-footer.png"), paint(&w, &textures));
}
