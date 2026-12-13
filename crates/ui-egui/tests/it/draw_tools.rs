//! The drawing tools in the window: Home, Tools, Drawing Tools. The pointer and the keyboard are given to egui as a person's would be, and what is checked is the
//! document they changed through `shape.draw`, which is one undo step each.

use diacraft_doc::{CellAddr, Owner, Resolver, SectionKey, SheetRef};
use diacraft_ui_egui::ribbon::spec::{Kind, all_tabs};
use egui::accesskit::Role;
use egui::{Key, Modifiers};
use egui_kittest::kittest::{By, NodeT, Queryable};
use serde_json::{Value, json};

use crate::editing::{at, drag_with, edit_window, frame_of, hold, key, shape_ids};
use crate::saving::ctrl;
use crate::support::{Rest, Window, button, move_to, press, run_command};

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-3
}

fn undo(w: &mut Window) {
    run_command(w, "edit.undo", json!({}));
}

fn tool(w: &Window) -> String {
    w.state().tool().name().to_owned()
}

/// The kinds of the rows of the first `Geometry` section of shape `id`.
fn kinds(w: &Window, id: u32) -> Vec<String> {
    let doc = w.state().session().document().unwrap();
    let at = doc.find_shape(Owner::Page(doc.pages.get(0).unwrap().id), id).unwrap();
    let rows = Resolver::new(doc).effective_rows(&SheetRef::Shape(at), &SectionKey::new("Geometry", Some(0))).unwrap();
    rows.iter().map(|r| r.row_type.as_deref().unwrap_or("").to_owned()).collect()
}

/// The first `Geometry` section's `NoFill`: 0 when the path takes the fill.
fn no_fill(w: &Window, id: u32) -> f64 {
    let doc = w.state().session().document().unwrap();
    let at = doc.find_shape(Owner::Page(doc.pages.get(0).unwrap().id), id).unwrap();
    Resolver::new(doc)
        .resolve(&SheetRef::Shape(at), &CellAddr::in_section("Geometry", Some(0), "NoFill"))
        .and_then(|found| found.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()))
        .unwrap_or(0.0)
}

/// A press at the first point of the page, the pointer taken through the others, and a release at the last, with `modifiers` held from the press.
fn stroke(w: &mut Window, points: &[(f64, f64)], modifiers: Modifiers) {
    let spots: Vec<_> = points.iter().map(|p| at(w, p.0, p.1)).collect();
    for _ in 0..3 {
        move_to(w, spots[0]);
    }
    hold(w, modifiers);
    button(w, spots[0], true);
    for spot in &spots[1..] {
        move_to(w, *spot);
    }
    if let Some(last) = spots.last() {
        button(w, *last, false);
    }
    hold(w, Modifiers::NONE);
    w.rest();
}

/// A straight run of `n` points on the page from `a` to `b`.
fn along(a: (f64, f64), b: (f64, f64), n: usize) -> Vec<(f64, f64)> {
    (0..n).map(|i| (a.0 + (b.0 - a.0) * i as f64 / (n - 1) as f64, a.1 + (b.1 - a.1) * i as f64 / (n - 1) as f64)).collect()
}

// ---- choosing a tool ----------------------------------------------------------------------------------------------------------------------

/// Each tool has its key (Ctrl+8 Rectangle, Ctrl+9 Ellipse, Ctrl+6 Line, Ctrl+5 Freeform, Ctrl+7 Arc, Ctrl+4 Pencil), is a mode that stays on, and Escape and Ctrl+1 end it.
#[test]
fn each_drawing_tool_has_its_key_and_stays_on_until_the_pointer_tool_or_escape() {
    let mut w = edit_window([1280.0, 900.0]);
    for (code, name) in
        [(Key::Num8, "rectangle"), (Key::Num9, "ellipse"), (Key::Num6, "line"), (Key::Num5, "freeform"), (Key::Num7, "arc"), (Key::Num4, "pencil")]
    {
        key(&mut w, code, ctrl());
        assert_eq!(tool(&w), name, "{name}");
        assert_eq!(w.state().window_state()["tool"], json!(name));
    }
    // The tool stays on after a drawing, and Ctrl+1 is the way back.
    key(&mut w, Key::Num8, ctrl());
    stroke(&mut w, &[(2.0, 2.0), (4.0, 3.0)], Modifiers::NONE);
    assert_eq!(tool(&w), "rectangle");
    key(&mut w, Key::Num1, ctrl());
    assert_eq!(tool(&w), "pointer");
    // Escape is the way back too, with the drag first: a drag dropped sends nothing.
    run_command(&mut w, "tool.pencil", json!({}));
    let before = w.state().session().revision();
    let (from, to) = (at(&w, 6.0, 6.0), at(&w, 8.0, 7.0));
    for _ in 0..3 {
        move_to(&mut w, from);
    }
    button(&mut w, from, true);
    move_to(&mut w, to);
    assert_eq!(w.state().window_state()["drawing"]["tool"], json!("pencil"), "a stroke is under way");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(w.state().window_state()["drawing"], Value::Null, "Escape drops the stroke");
    button(&mut w, to, false);
    w.rest();
    assert_eq!(w.state().session().revision(), before, "and nothing was sent");
    assert_eq!(tool(&w), "pencil", "the tool is still on after the drag Escape dropped");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(tool(&w), "pointer", "a second Escape leaves the tool");
}

/// The Drawing Tools menu lists the six, each a row that runs its tool's command, and its button shows the tool used last.
#[test]
fn the_drawing_tools_menu_lists_the_six_tools_and_its_button_shows_the_last_one_used() {
    let mut w = edit_window([1600.0, 900.0]);
    assert_eq!(w.state().last_drawing_tool(), None);
    assert!(w.state().element("ribbon.Home.DrawingToolsMenu").is_some_and(|e| e.enabled), "the menu works");
    // The button is a split button: its arrow opens the menu.
    press(&mut w, "ribbon.Home.DrawingToolsMenu.menu");
    w.rest();
    for name in ["RectangleTool", "EllipseTool", "LineTool", "FreeformTool", "ArcTool", "PencilTool"] {
        assert!(w.state().element(&format!("menu.{name}")).is_some_and(|e| e.enabled), "{name} is a row of the menu and works");
    }
    press(&mut w, "menu.EllipseTool");
    w.rest();
    assert_eq!(tool(&w), "ellipse");
    assert_eq!(w.state().last_drawing_tool(), Some(diacraft_engine::draw::pen::Tool::Ellipse));
    // The Pointer Tool is back, and the menu's button still shows the last drawing tool.
    run_command(&mut w, "tool.pointer", json!({}));
    assert_eq!(w.state().last_drawing_tool(), Some(diacraft_engine::draw::pen::Tool::Ellipse));
}

// ---- the split button: its own part is the tool picked last (ribbon map) -------------------------------------

/// What the part `part` (`main` or `menu`) of the split button `name` is called to assistive technology: the caption it shows.
pub(crate) fn part_caption(w: &Window, name: &str, part: &str) -> Option<String> {
    let rect = w.state().element(&format!("{name}.{part}"))?.rect;
    w.query_all(By::new().role(Role::Button))
        .filter(|n| rect.contains(n.rect().center()))
        .find_map(|n| n.accesskit_node().label().map(|l| l.to_string()))
}

/// Picks `row` (`EllipseTool`) from the menu of the Drawing Tools button `name`.
fn pick(w: &mut Window, name: &str, row: &str) {
    press(w, &format!("{name}.menu"));
    w.rest();
    press(w, &format!("menu.{row}"));
    w.rest();
}

const HOME: &str = "ribbon.Home.DrawingToolsMenu";
const DEVELOPER: &str = "ribbon.Developer.DeveloperDrawingTools";

/// The ribbon's table: on Home and on Developer, Drawing Tools is a split button whose own part runs the Rectangle tool until another is picked, over the
/// menu of the six tools in their order.
#[test]
fn both_drawing_tools_buttons_are_split_buttons_over_the_six_tools() {
    let mut seen = Vec::new();
    for tab in all_tabs() {
        for group in tab.groups {
            for ctl in group.top_level() {
                if matches!(ctl.id, "DrawingToolsMenu" | "DeveloperDrawingTools") {
                    assert_eq!(ctl.kind, Kind::Split, "{}", ctl.id);
                    assert_eq!(ctl.command, Some("tool.rectangle"), "{}: the own part starts at Rectangle", ctl.id);
                    assert_eq!(ctl.label, "Drawing Tools", "{}: the menu's name", ctl.id);
                    let rows: Vec<_> = ctl.items.iter().map(|i| (i.id, i.label, i.command)).collect();
                    assert_eq!(
                        rows,
                        [
                            ("RectangleTool", "Rectangle", Some("tool.rectangle")),
                            ("EllipseTool", "Ellipse", Some("tool.ellipse")),
                            ("LineTool", "Line", Some("tool.line")),
                            ("FreeformTool", "Freeform", Some("tool.freeform")),
                            ("ArcTool", "Arc", Some("tool.arc")),
                            ("PencilTool", "Pencil", Some("tool.pencil")),
                        ],
                        "{}: the menu is unchanged",
                        ctl.id
                    );
                    seen.push(ctl.id);
                }
            }
        }
    }
    seen.sort_unstable();
    assert_eq!(seen, ["DeveloperDrawingTools", "DrawingToolsMenu"]);
}

/// Choosing Ellipse from the menu makes the own part read Ellipse and run the Ellipse tool. Choosing is the window's state: the drawing does not change
/// and no undo step is taken.
#[test]
fn choosing_ellipse_makes_the_own_part_read_ellipse_and_run_the_ellipse_tool() {
    let mut w = edit_window([1600.0, 900.0]);
    assert!(w.state().element(&format!("{HOME}.main")).is_some_and(|e| e.enabled), "the own part works in a drawing");
    assert!(w.state().element(&format!("{HOME}.menu")).is_some_and(|e| e.enabled), "and so does its arrow");
    assert_eq!(part_caption(&w, HOME, "main").as_deref(), Some("Rectangle"), "a new window's own part is Rectangle");
    assert_eq!(part_caption(&w, HOME, "menu").as_deref(), Some("Drawing Tools"), "the arrow is the menu, Drawing Tools");
    assert_eq!(w.state().window_state()["drawingTool"], json!("rectangle"));
    let revision = w.state().session().revision();
    pick(&mut w, HOME, "EllipseTool");
    assert_eq!(tool(&w), "ellipse", "the row runs its tool");
    assert_eq!(part_caption(&w, HOME, "main").as_deref(), Some("Ellipse"), "the own part follows the tool picked");
    assert_eq!(w.state().window_state()["drawingTool"], json!("ellipse"));
    // The own part runs the tool it shows, and goes on showing it after the Pointer Tool.
    run_command(&mut w, "tool.pointer", json!({}));
    assert_eq!(part_caption(&w, HOME, "main").as_deref(), Some("Ellipse"));
    press(&mut w, &format!("{HOME}.main"));
    w.rest();
    assert_eq!(tool(&w), "ellipse", "the own part runs the Ellipse tool");
    assert_eq!(w.state().session().revision(), revision, "choosing and running a tool change nothing in the drawing");
    assert!(w.state().command_enabled("edit.undo").is_err(), "and take no undo step");
    // Every other row moves it too.
    for (row, caption, name) in [
        ("LineTool", "Line", "line"),
        ("FreeformTool", "Freeform", "freeform"),
        ("ArcTool", "Arc", "arc"),
        ("PencilTool", "Pencil", "pencil"),
        ("RectangleTool", "Rectangle", "rectangle"),
    ] {
        pick(&mut w, HOME, row);
        run_command(&mut w, "tool.pointer", json!({}));
        assert_eq!(part_caption(&w, HOME, "main").as_deref(), Some(caption), "{row}");
        press(&mut w, &format!("{HOME}.main"));
        w.rest();
        assert_eq!(tool(&w), name, "{row}");
    }
    assert_eq!(w.state().ui_panics(), 0);
}

/// A new window starts at Rectangle, whatever another window picked; and the tool picked is the window's, so a new drawing in the same window keeps it.
#[test]
fn a_new_window_starts_at_rectangle_and_the_last_tool_is_the_windows() {
    let mut first = edit_window([1600.0, 900.0]);
    pick(&mut first, HOME, "EllipseTool");
    assert_eq!(part_caption(&first, HOME, "main").as_deref(), Some("Ellipse"));
    let mut second = edit_window([1600.0, 900.0]);
    assert_eq!(part_caption(&second, HOME, "main").as_deref(), Some("Rectangle"), "another window is not changed");
    assert_eq!(second.state().window_state()["drawingTool"], json!("rectangle"));
    press(&mut second, &format!("{HOME}.main"));
    second.rest();
    assert_eq!(tool(&second), "rectangle", "a new window's own part runs the Rectangle tool");
    // A new drawing in the first window: the window keeps the tool it picked.
    run_command(&mut first, "file.new", json!({"units": "us"}));
    assert_eq!(part_caption(&first, HOME, "main").as_deref(), Some("Ellipse"), "the last tool is the window's, not the drawing's");
    assert_eq!(first.state().window_state()["drawingTool"], json!("ellipse"));
}

/// Developer's Drawing Tools shares the window's last tool with Home's: each follows a tool picked from the other.
#[test]
fn developers_drawing_tools_button_follows_homes() {
    let mut w = edit_window([1600.0, 900.0]);
    run_command(&mut w, "window.developer", json!({"on": true}));
    run_command(&mut w, "window.tab", json!({"tab": "Developer"}));
    assert_eq!(part_caption(&w, DEVELOPER, "main").as_deref(), Some("Rectangle"));
    run_command(&mut w, "window.tab", json!({"tab": "Home"}));
    pick(&mut w, HOME, "EllipseTool");
    run_command(&mut w, "tool.pointer", json!({}));
    run_command(&mut w, "window.tab", json!({"tab": "Developer"}));
    assert_eq!(part_caption(&w, DEVELOPER, "main").as_deref(), Some("Ellipse"), "Developer's follows Home's");
    press(&mut w, &format!("{DEVELOPER}.main"));
    w.rest();
    assert_eq!(tool(&w), "ellipse");
    // And the other way round.
    pick(&mut w, DEVELOPER, "ArcTool");
    assert_eq!(tool(&w), "arc");
    run_command(&mut w, "window.tab", json!({"tab": "Home"}));
    assert_eq!(part_caption(&w, HOME, "main").as_deref(), Some("Arc"), "Home's follows Developer's");
}

/// The keys choose a drawing tool too, and the own part shows the tool used last however it was chosen ("the button face shows the
/// last tool used").
#[test]
fn a_tool_chosen_by_its_key_moves_the_own_part_too() {
    let mut w = edit_window([1600.0, 900.0]);
    key(&mut w, Key::Num7, ctrl());
    assert_eq!(tool(&w), "arc");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(part_caption(&w, HOME, "main").as_deref(), Some("Arc"));
    press(&mut w, &format!("{HOME}.main"));
    w.rest();
    assert_eq!(tool(&w), "arc");
}

/// In a window too narrow for the labels (900 points wide: the Tools group is drawn as icons, and it does not fold), the own part and its arrow are still two
/// parts: the own part, an icon only, is still named after the tool picked last and runs it.
#[test]
fn the_split_works_as_an_icon_in_a_narrow_window() {
    let mut w = edit_window([900.0, 700.0]);
    let (main, menu) = (w.state().element(&format!("{HOME}.main")).unwrap(), w.state().element(&format!("{HOME}.menu")).unwrap());
    assert!(main.enabled && menu.enabled, "both parts work");
    assert!(main.rect.width() < 40.0, "an icon, not a labelled button: {:?}", main.rect);
    pick(&mut w, HOME, "PencilTool");
    assert_eq!(tool(&w), "pencil");
    run_command(&mut w, "tool.pointer", json!({}));
    assert_eq!(part_caption(&w, HOME, "main").as_deref(), Some("Pencil"));
    press(&mut w, &format!("{HOME}.main"));
    w.rest();
    assert_eq!(tool(&w), "pencil");
}

// ---- the tools that read the two ends of a drag --------------------------------------------------------------------------------------------

/// Rectangle: a drag draws one, on the grid, selects it and is one undo step; the tool is still on and the next drag draws another.
#[test]
fn a_drag_with_the_rectangle_tool_draws_a_rectangle_on_the_grid_and_selects_it() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "tool.rectangle", json!({}));
    let revision = w.state().session().revision();
    drag_with(&mut w, (2.04, 2.03), (5.02, 3.97), Modifiers::NONE);
    let ids = shape_ids(&w);
    assert_eq!(ids.len(), 1);
    assert_eq!(w.state().session().revision(), revision + 1, "one command");
    let (x, y, width, height) = frame_of(&w, ids[0]);
    assert!(near(x, 2.0) && near(y, 2.0) && near(width, 3.0) && near(height, 2.0), "on the grid: {x} {y} {width} {height}");
    assert_eq!(kinds(&w, ids[0]), ["MoveTo", "LineTo", "LineTo", "LineTo", "LineTo"]);
    assert_eq!(w.state().selection(), ids.as_slice(), "the new shape is selected");
    assert_eq!(w.state().window_state()["drawing"], Value::Null);
    assert_eq!(tool(&w), "rectangle");
    drag_with(&mut w, (7.0, 2.0), (9.0, 3.0), Modifiers::NONE);
    assert_eq!(shape_ids(&w).len(), 2, "the tool is still on");
    undo(&mut w);
    assert_eq!(shape_ids(&w).len(), 1, "one undo step takes the second back");
    undo(&mut w);
    assert!(shape_ids(&w).is_empty());
    assert_eq!(w.state().ui_panics(), 0);
}

/// The press and release of a click draw nothing, and the preview of a drag is the engine's outline of what the release will make.
#[test]
fn a_click_draws_nothing_and_a_drag_in_progress_is_shown_before_it_is_sent() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "tool.ellipse", json!({}));
    let revision = w.state().session().revision();
    let spot = at(&w, 4.0, 4.0);
    crate::support::click(&mut w, spot);
    w.rest();
    assert!(shape_ids(&w).is_empty() && w.state().session().revision() == revision, "a click draws nothing");
    let (from, to) = (at(&w, 3.0, 3.0), at(&w, 6.0, 5.0));
    for _ in 0..3 {
        move_to(&mut w, from);
    }
    button(&mut w, from, true);
    for step in 1..=5 {
        move_to(&mut w, from + (to - from) * (step as f32 / 5.0));
    }
    let drawing = w.state().window_state()["drawing"].clone();
    assert_eq!(
        (drawing["tool"].as_str(), drawing["continuing"].is_null(), drawing["closing"].as_bool()),
        (Some("ellipse"), true, Some(false)),
        "{drawing}"
    );
    let corners = w.state().window_state()["drag"]["corners"].clone();
    assert_eq!(corners, json!([[3.0, 3.0], [6.0, 5.0]]), "the box the drag has made so far, on the grid");
    assert!(shape_ids(&w).is_empty(), "nothing is sent while the button is down");
    button(&mut w, to, false);
    w.rest();
    assert_eq!(shape_ids(&w).len(), 1);
}

/// Shift makes the Rectangle a square and the Ellipse a circle, and holds the Line and the Arc to a step of 45 degrees (the end is the pointer's, not the grid's).
#[test]
fn shift_makes_a_square_a_circle_and_holds_a_line_to_a_step_of_45_degrees() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "tool.rectangle", json!({}));
    drag_with(&mut w, (2.0, 2.0), (6.0, 4.0), Modifiers::SHIFT);
    let (_, _, width, height) = frame_of(&w, shape_ids(&w)[0]);
    assert!(near(width, 4.0) && near(height, 4.0), "a square: {width} x {height}");
    run_command(&mut w, "tool.ellipse", json!({}));
    drag_with(&mut w, (7.0, 2.0), (9.0, 6.0), Modifiers::SHIFT);
    let (_, _, width, height) = frame_of(&w, shape_ids(&w)[1]);
    assert!(near(width, 4.0) && near(height, 4.0), "a circle: {width} x {height}");
    run_command(&mut w, "tool.line", json!({}));
    drag_with(&mut w, (2.0, 7.0), (6.0, 7.5), Modifiers::SHIFT);
    let (_, _, width, height) = frame_of(&w, shape_ids(&w)[2]);
    assert!(width > 3.9 && height < 1.0e-6, "a level line: {width} x {height}");
}

/// Line draws a segment; a press on the end vertex of the selected line goes on from it as one shape; Ctrl+Z takes the last segment away.
#[test]
fn a_press_on_the_end_vertex_of_the_selected_line_goes_on_from_it_as_one_shape() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "tool.line", json!({}));
    drag_with(&mut w, (2.0, 2.0), (5.0, 2.0), Modifiers::NONE);
    let id = shape_ids(&w)[0];
    assert_eq!(kinds(&w, id), ["MoveTo", "LineTo"]);
    // The next drag begins on the end vertex (a hair off it: within the reach of a handle) and goes up.
    drag_with(&mut w, (5.03, 2.03), (5.0, 5.0), Modifiers::NONE);
    assert_eq!(shape_ids(&w), vec![id], "still one shape");
    assert_eq!(kinds(&w, id), ["MoveTo", "LineTo", "LineTo"]);
    assert_eq!(w.state().selection(), [id].as_slice());
    let (x, y, width, height) = frame_of(&w, id);
    assert!(near(x, 2.0) && near(y, 2.0) && near(width, 3.0) && near(height, 3.0), "the box grew to take it in: {x} {y} {width} {height}");
    // A drag that begins elsewhere is a new line.
    drag_with(&mut w, (8.0, 2.0), (9.0, 4.0), Modifiers::NONE);
    assert_eq!(shape_ids(&w).len(), 2);
    undo(&mut w);
    assert_eq!(shape_ids(&w), vec![id]);
    undo(&mut w);
    assert_eq!(kinds(&w, id), ["MoveTo", "LineTo"], "Ctrl+Z takes the segments away in reverse order");
}

/// A stroke let go over the first vertex of the path it goes on from closes it, and it takes the fill.
#[test]
fn a_segment_let_go_over_the_first_vertex_closes_the_path_and_it_takes_the_fill() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "tool.line", json!({}));
    drag_with(&mut w, (2.0, 2.0), (6.0, 2.0), Modifiers::NONE);
    let id = shape_ids(&w)[0];
    drag_with(&mut w, (6.0, 2.0), (4.0, 5.0), Modifiers::NONE);
    assert_eq!(no_fill(&w, id), 1.0, "open so far");
    // Back to the first vertex, a hair off it.
    let (from, to) = (at(&w, 4.0, 5.0), at(&w, 2.03, 2.03));
    for _ in 0..3 {
        move_to(&mut w, from);
    }
    button(&mut w, from, true);
    for step in 1..=5 {
        move_to(&mut w, from + (to - from) * (step as f32 / 5.0));
    }
    assert_eq!(w.state().window_state()["drawing"]["closing"], json!(true), "the preview says it will close");
    button(&mut w, to, false);
    w.rest();
    assert_eq!(kinds(&w, id), ["MoveTo", "LineTo", "LineTo", "LineTo"]);
    assert_eq!(no_fill(&w, id), 0.0, "a closed shape is filled");
}

/// Arc draws a curved segment: a move and an ArcTo.
#[test]
fn a_drag_with_the_arc_tool_draws_an_arc() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "tool.arc", json!({}));
    drag_with(&mut w, (2.0, 3.0), (6.0, 3.0), Modifiers::NONE);
    let id = shape_ids(&w)[0];
    assert_eq!(kinds(&w, id), ["MoveTo", "ArcTo"]);
    let (_, _, width, height) = frame_of(&w, id);
    assert!(near(width, 4.0) && height > 0.5 && height < 1.0, "{width} x {height}");
}

// ---- the tools that read the stroke -------------------------------------------------------------------------------------------------------

/// Pencil: a stroke of a straight run and then a corner is lines, and a stroke round part of a circle is an arc.
#[test]
fn the_pencil_makes_lines_and_arcs_from_the_stroke() {
    let mut w = edit_window([1600.0, 900.0]);
    run_command(&mut w, "tool.pencil", json!({}));
    let mut corner = along((2.0, 2.0), (5.0, 2.0), 20);
    corner.extend(along((5.0, 2.0), (5.0, 4.0), 12).into_iter().skip(1));
    stroke(&mut w, &corner, Modifiers::NONE);
    let id = shape_ids(&w)[0];
    assert_eq!(kinds(&w, id), ["MoveTo", "LineTo", "LineTo"], "two lines");
    // A quarter of a circle of radius 2.5.
    let arc: Vec<(f64, f64)> =
        (0..=24).map(|i| (7.0 + 2.5 * (f64::from(i) * 3.75).to_radians().cos(), 3.0 + 2.5 * (f64::from(i) * 3.75).to_radians().sin())).collect();
    stroke(&mut w, &arc, Modifiers::NONE);
    let second = shape_ids(&w)[1];
    assert_eq!(kinds(&w, second), ["MoveTo", "ArcTo"], "an arc");
    assert!(w.state().window_state()["drawing"].is_null());
}

/// Freeform: a wavy stroke is one smooth curve, a NURBS row; its smoothing is a window setting on the 0 to 10 scale, refused in words when it is out of range.
#[test]
fn the_freeform_tool_makes_a_smooth_curve_and_its_smoothing_is_a_window_setting() {
    let mut w = edit_window([1600.0, 900.0]);
    run_command(&mut w, "tool.freeform", json!({}));
    let wave: Vec<(f64, f64)> = (0..50).map(|i| (2.0 + f64::from(i) * 0.12, 4.0 + (f64::from(i) * 0.25).sin())).collect();
    stroke(&mut w, &wave, Modifiers::NONE);
    let id = shape_ids(&w)[0];
    assert_eq!(kinds(&w, id), ["MoveTo", "NURBSTo"]);
    let doc = w.state().session().document().unwrap();
    assert!(diacraft_engine::draw::pen::is_drawn_line(doc, doc.pages.get(0).unwrap().id, id), "a freehand curve is a line with two ends");
    assert_eq!(w.state().window_state()["freeformSmoothing"], json!(5.0), "5 at first");
    run_command(&mut w, "window.freeformSmoothing", json!({"smoothing": 8}));
    assert_eq!(w.state().window_state()["freeformSmoothing"], json!(8.0));
    assert!(near(w.state().freeform_smoothing(), 0.8));
    for value in [-1.0, 11.0] {
        let e = w.state_mut().execute("window.freeformSmoothing", &json!({"smoothing": value})).unwrap_err();
        assert!(e.to_string().contains("0 to 10"), "{value}: {e}");
        assert!(near(w.state().freeform_smoothing(), 0.8), "a refusal changes nothing");
    }
    for (value, want) in [(0.0, 0.0), (10.0, 1.0)] {
        run_command(&mut w, "window.freeformSmoothing", json!({"smoothing": value}));
        assert!(near(w.state().freeform_smoothing(), want), "smoothing {value}");
        assert_eq!(w.state().window_state()["freeformSmoothing"], json!(value));
    }
}

/// A drawn line has two end handles, and its end let go on a connection point is glued to it.
#[test]
fn dragging_the_end_of_a_drawn_line_onto_a_connection_point_glues_it() {
    let mut w = edit_window([1600.0, 900.0]);
    let dropped = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 7.0, "y": 3.0})).unwrap();
    let rectangle = u32::try_from(dropped["id"].as_u64().unwrap()).unwrap();
    run_command(&mut w, "tool.line", json!({}));
    stroke(&mut w, &along((2.0, 5.0), (4.0, 5.0), 8), Modifiers::NONE);
    let line = *shape_ids(&w).last().unwrap();
    run_command(&mut w, "tool.pointer", json!({}));
    w.state_mut().select(&[line]);
    w.rest();
    let doc = w.state().session().document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    let points = diacraft_engine::draw::connection_points(doc, page, rectangle);
    let top = points.iter().max_by(|a, b| a.y.total_cmp(&b.y)).copied().unwrap();
    drag_with(&mut w, (4.0, 5.0), (top.x, top.y), Modifiers::NONE);
    let doc = w.state().session().document().unwrap();
    let glued: Vec<(Option<&str>, u32)> =
        doc.pages.get(0).unwrap().connects.iter().filter(|c| c.from_sheet == line).map(|c| (c.from_cell.as_deref(), c.to_sheet)).collect();
    assert_eq!(glued, [(Some("EndX"), rectangle)]);
    assert_eq!(kinds(&w, line), ["MoveTo", "LineTo"], "the glued line stays straight");
}

// ---- the ends glued as the shape is drawn ------------------------------------------------------------------------------------

/// The cell each glued end of shape `id` starts from, and the shape it goes to.
fn glued(w: &Window, id: u32) -> Vec<(String, u32)> {
    let doc = w.state().session().document().unwrap();
    let rows = doc.pages.get(0).unwrap().connects.iter().filter(|c| c.from_sheet == id);
    rows.map(|c| (c.from_cell.as_deref().unwrap_or("").to_owned(), c.to_sheet)).collect()
}

/// The glued ends in the order of their cells, so that a test need not know the order of the document's rows.
fn sorted(mut ends: Vec<(String, u32)>) -> Vec<(String, u32)> {
    ends.sort();
    ends
}

fn begin_of(shape: u32) -> (String, u32) {
    ("BeginX".to_owned(), shape)
}

fn end_of(shape: u32) -> (String, u32) {
    ("EndX".to_owned(), shape)
}

/// A connection point: its number and its place on the page.
type Spot = (u32, (f64, f64));

/// A rectangle dropped at (7, 3), nothing selected: its id, its right-side connection point and its middle one.
fn rectangle_with_points(w: &mut Window) -> (u32, Spot, Spot) {
    rectangle_with_points_at(w, (7.0, 3.0))
}

/// A rectangle dropped with its pin at `pin`, nothing selected: its id, its right-side connection point and its middle one.
fn rectangle_with_points_at(w: &mut Window, pin: (f64, f64)) -> (u32, Spot, Spot) {
    let dropped = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": pin.0, "y": pin.1})).unwrap();
    let id = u32::try_from(dropped["id"].as_u64().unwrap()).unwrap();
    clear_selection(w);
    let doc = w.state().session().document().unwrap();
    let points = diacraft_engine::draw::connection_points(doc, doc.pages.get(0).unwrap().id, id);
    let right = points.iter().max_by(|a, b| a.x.total_cmp(&b.x)).unwrap();
    let middle = points.iter().find(|p| near(p.x, pin.0) && near(p.y, pin.1)).unwrap();
    (id, (right.index, (right.x, right.y)), (middle.index, (middle.x, middle.y)))
}

/// Millimetres as paper inches.
fn mm(v: f64) -> f64 {
    v / 25.4
}

/// The number held in the direct cell `cell` of shape `id`.
fn number(w: &Window, id: u32, cell: &str) -> f64 {
    let doc = w.state().session().document().unwrap();
    let at = doc.find_shape(Owner::Page(doc.pages.get(0).unwrap().id), id).unwrap();
    Resolver::new(doc)
        .resolve(&SheetRef::Shape(at), &CellAddr::direct(cell))
        .and_then(|found| found.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()))
        .unwrap_or(f64::NAN)
}

/// The place of the begin or the end (`BeginX` and `BeginY`, or `EndX` and `EndY`) of shape `id`, in paper inches.
fn end_place(w: &Window, id: u32, end: &str) -> (f64, f64) {
    (number(w, id, &format!("{end}X")), number(w, id, &format!("{end}Y")))
}

/// A new metric drawing (A4 landscape) at 100% with the rectangle on it, its pin at (100, 100) mm: the window, the rectangle and its right-side and middle points.
fn metric_rectangle() -> (Window, u32, Spot, Spot) {
    let mut w = edit_window([1600.0, 900.0]);
    run_command(&mut w, "file.new", json!({"units": "metric"}));
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    let (rectangle, right, middle) = rectangle_with_points_at(&mut w, (mm(100.0), mm(100.0)));
    (w, rectangle, right, middle)
}

/// Nothing selected, so that the next stroke starts a shape of its own and goes on from none.
fn clear_selection(w: &mut Window) {
    w.state_mut().select(&[]);
    w.rest();
}

/// The stroke through `points` with `modifiers` held, begun with nothing selected: the id of the shape it drew.
fn drawn(w: &mut Window, points: &[(f64, f64)], modifiers: Modifiers) -> u32 {
    clear_selection(w);
    let before = shape_ids(w).len();
    stroke(w, points, modifiers);
    let (from, to) = (at(w, points[0].0, points[0].1), at(w, points[points.len() - 1].0, points[points.len() - 1].1));
    assert_eq!(shape_ids(w).len(), before + 1, "the stroke drew one shape (on the screen from {from:?} to {to:?})");
    *shape_ids(w).last().unwrap()
}

#[test]
fn d1d_v11_a_line_dragged_from_or_onto_a_connection_point_is_glued_there() {
    let mut w = edit_window([1600.0, 900.0]);
    let (rectangle, (_, right), (_, middle)) = rectangle_with_points(&mut w);
    run_command(&mut w, "tool.line", json!({}));
    // From the right-side point to empty paper: the begin is glued.
    let from = drawn(&mut w, &along(right, (right.0 + 1.5, right.1), 8), Modifiers::NONE);
    assert_eq!(glued(&w, from), [begin_of(rectangle)]);
    undo(&mut w);
    assert_eq!(shape_ids(&w), [rectangle], "one Undo takes the line");
    assert!(glued(&w, from).is_empty(), "and its glue");
    // From empty paper onto the middle: the end is glued.
    let onto = drawn(&mut w, &along((2.0, 6.0), middle, 8), Modifiers::NONE);
    assert_eq!(glued(&w, onto), [end_of(rectangle)]);
    assert_eq!(kinds(&w, onto), ["MoveTo", "LineTo"]);
}

#[test]
fn an_end_away_from_every_point_or_held_by_shift_is_not_glued() {
    let mut w = edit_window([1600.0, 900.0]);
    let (rectangle, (_, right), _) = rectangle_with_points(&mut w);
    let left = (14.0 - right.0, right.1);
    run_command(&mut w, "tool.line", json!({}));
    // Away from every point: off the shape, and on it.
    let off = drawn(&mut w, &along((2.0, 6.0), (3.5, 6.0), 8), Modifiers::NONE);
    assert!(glued(&w, off).is_empty());
    let on = drawn(&mut w, &along((2.0, 5.0), (7.35, 3.25), 8), Modifiers::NONE);
    assert!(glued(&w, on).is_empty(), "no glue to the whole of a shape as it is drawn");
    // Shift holds the end to a step of 45 degrees: it is not glued even when it is let go on a point.
    let level = drawn(&mut w, &along((2.0, left.1), left, 8), Modifiers::SHIFT);
    assert!(glued(&w, level).is_empty());
    // The begin, pressed on a point, is glued with Shift held too.
    let from = drawn(&mut w, &along(right, (right.0 + 1.5, right.1 + 0.05), 8), Modifiers::SHIFT);
    assert_eq!(glued(&w, from), [begin_of(rectangle)]);
}

// ---- the ends glued with Alt held -------------------------------------------------------------------------------

/// On a metric A4 page at 100% with a Rectangle 40 by 30 mm at (100, 100) mm, the Line, Arc and Pencil tools dragged from its right-side connection point (120, 100) mm to
/// (170, 100) mm **with Alt held** glue the begin by point glue, valued at the point, in one undo step. Dragged onto its middle, the end is glued as well.
#[test]
fn d1d_v12_with_alt_held_a_drawn_line_is_glued_to_a_connection_point_it_is_pressed_or_let_go_on() {
    for (name, samples) in [("tool.line", 8), ("tool.arc", 20), ("tool.pencil", 20)] {
        let (mut w, rectangle, (_, right), (_, middle)) = metric_rectangle();
        assert!(near(right.0, mm(120.0)) && near(right.1, mm(100.0)), "{name}: the rectangle is 40 mm wide: {right:?}");
        run_command(&mut w, name, json!({}));
        let from = drawn(&mut w, &along(right, (mm(170.0), right.1), samples), Modifiers::ALT);
        assert_eq!(glued(&w, from), [begin_of(rectangle)], "{name}: the begin is glued with Alt held");
        let begin = end_place(&w, from, "Begin");
        assert!(near(begin.0, right.0) && near(begin.1, right.1), "{name}: the begin is valued at the point: {begin:?}");
        let end = end_place(&w, from, "End");
        assert!((end.0 - mm(170.0)).abs() < 2.0e-3 && (end.1 - right.1).abs() < 2.0e-3, "{name}: the end is where the pointer let go: {end:?}");
        undo(&mut w);
        assert_eq!(shape_ids(&w), [rectangle], "{name}: one Undo takes the line");
        assert!(glued(&w, from).is_empty(), "{name}: and its glue");
        // From empty paper onto the middle: the end is glued, the begin is where it was pressed.
        let onto = drawn(&mut w, &along((mm(40.0), mm(130.0)), middle, samples), Modifiers::ALT);
        assert_eq!(glued(&w, onto), [end_of(rectangle)], "{name}: the end is glued with Alt held");
        let end = end_place(&w, onto, "End");
        assert!(near(end.0, middle.0) && near(end.1, middle.1), "{name}: the end is valued at the point: {end:?}");
        let begin = end_place(&w, onto, "Begin");
        assert!((begin.0 - mm(40.0)).abs() < 2.0e-3 && (begin.1 - mm(130.0)).abs() < 2.0e-3, "{name}: the begin is where it was pressed: {begin:?}");
    }
}

/// With Alt held nothing but a connection point the end is on pulls it: an end pressed 2 mm from a point (7.6 points at 100%, past the 5 points that hit it) is neither glued nor moved
/// onto it, and a side of the rectangle away from its points, 10 mm right of the middle of its top, is left a value (the pull of the grid, the guides and the other targets is off as well).
#[test]
fn with_alt_held_an_end_near_a_point_but_not_on_it_is_not_pulled_onto_it() {
    for name in ["tool.line", "tool.arc", "tool.pencil"] {
        let (mut w, rectangle, (_, right), _) = metric_rectangle();
        run_command(&mut w, name, json!({}));
        // 2 mm to the right of the right-side point, on the line of the stroke, at 100%: 7.6 points, past the reach that hits it, and within the 10 points the pull of a point reaches with
        // no Alt. On the line of the stroke, so that the pull a Pencil stroke has no Alt does not bend it into more than a line.
        let near_by = (right.0 + mm(2.0), right.1);
        let id = drawn(&mut w, &along(near_by, (mm(170.0), right.1), 20), Modifiers::ALT);
        assert!(glued(&w, id).is_empty(), "{name}: pressed 2 mm from the point, nothing is glued");
        let begin = end_place(&w, id, "Begin");
        assert!(
            (begin.0 - near_by.0).abs() < 2.0e-3 && (begin.1 - near_by.1).abs() < 2.0e-3,
            "{name}: the begin stays where it was pressed: {begin:?} for {near_by:?}"
        );
        // The same without Alt, the first line taken back: the pull of the point is what glues it.
        undo(&mut w);
        assert_eq!(shape_ids(&w), [rectangle], "{name}: one Undo takes the line");
        let pulled = drawn(&mut w, &along(near_by, (mm(170.0), right.1), 20), Modifiers::NONE);
        assert_eq!(glued(&w, pulled), [begin_of(rectangle)], "{name}: without Alt the point pulls and glues it");
    }
    // The Line tool from (40, 160) mm to (110, 115) mm, on the top side 10 mm right of its middle: the end is the place let go, and glued to nothing.
    let (mut w, _, _, _) = metric_rectangle();
    run_command(&mut w, "tool.line", json!({}));
    let id = drawn(&mut w, &along((mm(40.0), mm(160.0)), (mm(110.0), mm(115.0)), 12), Modifiers::ALT);
    assert!(glued(&w, id).is_empty());
    let end = end_place(&w, id, "End");
    assert!((end.0 - mm(110.0)).abs() < 2.0e-3 && (end.1 - mm(115.0)).abs() < 2.0e-3, "{end:?}");
}

/// Alt does not change what a connector's end is glued to: the Connector tool glues the begin it is pressed on and the end it is let go on, and an end handle dragged onto a
/// connection point glues it, as without Alt (connectors still snap to glue targets).
#[test]
fn with_alt_held_the_connector_tool_and_an_end_handle_glue_as_without() {
    let (mut w, first, (_, right), _) = metric_rectangle();
    let (second, _, (_, second_middle)) = rectangle_with_points_at(&mut w, (mm(200.0), mm(100.0)));
    run_command(&mut w, "tool.connector", json!({}));
    let before = shape_ids(&w).len();
    drag_with(&mut w, right, second_middle, Modifiers::ALT);
    assert_eq!(shape_ids(&w).len(), before + 1, "the Connector tool made one connector");
    let made = *shape_ids(&w).last().unwrap();
    assert_eq!(sorted(glued(&w, made)), [begin_of(first), end_of(second)], "both ends are glued with Alt held");
    undo(&mut w);
    assert_eq!(shape_ids(&w), [first, second], "one Undo takes the connector");
    // An end handle: a connector to bare paper, its end dragged onto the second rectangle's middle with Alt held.
    drag_with(&mut w, right, (right.0 + mm(40.0), right.1 + mm(40.0)), Modifiers::NONE);
    let loose = *shape_ids(&w).last().unwrap();
    assert_eq!(glued(&w, loose), [begin_of(first)]);
    run_command(&mut w, "tool.pointer", json!({}));
    w.state_mut().select(&[loose]);
    w.rest();
    let end = end_place(&w, loose, "End");
    drag_with(&mut w, end, second_middle, Modifiers::ALT);
    assert_eq!(sorted(glued(&w, loose)), [begin_of(first), end_of(second)], "the end handle let go on the point glues it with Alt held");
}

/// Pictures of a line drawn with Alt held, written to the folder `DRAWALTGLUE_SHOTS` names: pressed on the rectangle's right-side connection point (the drag with the point lit, then the
/// line drawn and glued), and pressed 2 mm from it (nothing lit, the line begins where it was pressed). Not a test of anything.
#[test]
#[ignore = "writes pictures of the Alt glue to DRAWALTGLUE_SHOTS, for a person to look at"]
fn a_look_at_the_alt_glue() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("DRAWALTGLUE_SHOTS").expect("DRAWALTGLUE_SHOTS names the folder to write to"));
    let textures = Textures::default();
    let mut session = diacraft_engine::Session::new();
    session.execute("file.new", &json!({"units": "metric"})).unwrap();
    let app = diacraft_ui_egui::DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
    let mut w: Window = egui_kittest::Harness::builder()
        .with_size([1600.0, 900.0])
        .with_pixels_per_point(1.0)
        .with_step_dt(1.0 / 60.0)
        .renderer(textures.clone())
        .build_eframe(|_| app.with_clock(diacraft_ui_egui::clock::Clock::manual()));
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    let (rectangle, (_, right), _) = rectangle_with_points_at(&mut w, (mm(100.0), mm(100.0)));
    run_command(&mut w, "tool.line", json!({}));
    for (name, pressed, ends) in [("on", right, mm(170.0)), ("near", (right.0, right.1 + mm(2.0)), mm(170.0))] {
        clear_selection(&mut w);
        let (from, to) = (at(&w, pressed.0, pressed.1), at(&w, ends, pressed.1));
        for _ in 0..3 {
            move_to(&mut w, from);
        }
        hold(&mut w, Modifiers::ALT);
        button(&mut w, from, true);
        for step in 1..=5 {
            move_to(&mut w, from + (to - from) * (step as f32 / 5.0));
        }
        save_png(&dir.join(format!("alt-{name}-drag.png")), paint(&w, &textures));
        button(&mut w, to, false);
        hold(&mut w, Modifiers::NONE);
        w.rest();
        save_png(&dir.join(format!("alt-{name}-drawn.png")), paint(&w, &textures));
        let made = *shape_ids(&w).last().unwrap();
        let held = glued(&w, made);
        assert_eq!(held, if name == "on" { vec![begin_of(rectangle)] } else { Vec::new() }, "{name}");
    }
}

#[test]
fn the_arc_the_pencil_and_the_freeform_tool_glue_an_end_as_the_line_tool_does() {
    for name in ["tool.arc", "tool.pencil", "tool.freeform"] {
        let mut w = edit_window([1600.0, 900.0]);
        let (rectangle, (_, right), _) = rectangle_with_points(&mut w);
        run_command(&mut w, name, json!({}));
        let onto = drawn(&mut w, &along((right.0 + 2.0, right.1), right, 20), Modifiers::NONE);
        assert_eq!(glued(&w, onto), [end_of(rectangle)], "{name}");
        let from = drawn(&mut w, &along(right, (right.0 + 2.0, right.1 + 1.0), 20), Modifiers::NONE);
        assert_eq!(glued(&w, from), [begin_of(rectangle)], "{name}");
    }
}

#[test]
fn a_pencil_stroke_of_two_segments_from_a_connection_point_is_not_glued() {
    let mut w = edit_window([1600.0, 900.0]);
    let (_, (_, right), _) = rectangle_with_points(&mut w);
    run_command(&mut w, "tool.pencil", json!({}));
    let corner = (right.0 + 1.5, right.1);
    let mut bent = along(right, corner, 15);
    bent.extend(along(corner, (corner.0, corner.1 + 1.5), 15).into_iter().skip(1));
    let id = drawn(&mut w, &bent, Modifiers::NONE);
    assert_eq!(kinds(&w, id).len(), 3, "a shape with a box: {:?}", kinds(&w, id));
    assert!(glued(&w, id).is_empty());
}

#[test]
fn the_window_says_which_ends_a_release_would_glue_while_the_line_is_drawn() {
    let mut w = edit_window([1600.0, 900.0]);
    let (rectangle, (right_index, right), (middle_index, middle)) = rectangle_with_points(&mut w);
    run_command(&mut w, "tool.line", json!({}));
    let (from, to, away) = (at(&w, right.0, right.1), at(&w, middle.0, middle.1), at(&w, 2.0, 6.0));
    for _ in 0..3 {
        move_to(&mut w, from);
    }
    button(&mut w, from, true);
    move_to(&mut w, to);
    let begin = json!({"id": rectangle, "point": right_index});
    assert_eq!(w.state().window_state()["drawing"]["glued"], json!({"begin": begin, "end": {"id": rectangle, "point": middle_index}}));
    move_to(&mut w, away);
    assert_eq!(w.state().window_state()["drawing"]["glued"], json!({"begin": begin, "end": null}));
    button(&mut w, away, false);
    w.rest();
    assert_eq!(glued(&w, *shape_ids(&w).last().unwrap()), [begin_of(rectangle)]);
}

/// The old `percent`, 0 to 100, stays an alias of the smoothing, and a call that gives both is refused.
#[test]
fn the_freeform_smoothing_still_takes_the_old_percent_and_refuses_both() {
    let mut w = edit_window([1600.0, 900.0]);
    assert_eq!(w.state().window_state()["freeformSmoothing"], json!(5.0), "a new window reads 5");
    run_command(&mut w, "window.freeformSmoothing", json!({"percent": 40}));
    assert!(near(w.state().freeform_smoothing(), 0.4));
    assert_eq!(w.state().window_state()["freeformSmoothing"], json!(4.0));
    let e = w.state_mut().execute("window.freeformSmoothing", &json!({"percent": 40, "smoothing": 5})).unwrap_err();
    assert!(e.to_string().contains("percent") && e.to_string().contains("smoothing"), "{e}");
    assert!(near(w.state().freeform_smoothing(), 0.4), "a refusal changes nothing");
    let e = w.state_mut().execute("window.freeformSmoothing", &json!({"percent": 150})).unwrap_err();
    assert!(e.to_string().contains("from 0 to 100"), "{e}");
}

/// A stroke of the Pencil that comes back to where it began closes: the shape is filled.
#[test]
fn a_pencil_stroke_that_comes_back_to_its_start_is_closed_and_takes_the_fill() {
    let mut w = edit_window([1600.0, 900.0]);
    run_command(&mut w, "tool.pencil", json!({}));
    let mut ring: Vec<(f64, f64)> =
        (0..=36).map(|i| (5.0 + 2.0 * (f64::from(i) * 10.0).to_radians().cos(), 4.0 + 1.5 * (f64::from(i) * 10.0).to_radians().sin())).collect();
    // Let go a hair from the first point.
    if let Some(last) = ring.last_mut() {
        *last = (7.02, 4.02);
    }
    stroke(&mut w, &ring, Modifiers::NONE);
    let id = shape_ids(&w)[0];
    assert_eq!(no_fill(&w, id), 0.0, "closed and filled");
}

// ---- the Draw tab ---------------------------------------------------------------------------------------------------------------------------

/// Close Shape (Draw, Create) closes the open path of the selected shape, and is greyed out with nothing selected.
#[test]
fn close_shape_on_the_draw_tab_closes_the_selected_open_path() {
    let mut w = edit_window([2400.0, 900.0]);
    run_command(&mut w, "window.tab", json!({"tab": "Draw"}));
    assert!(w.state().element("ribbon.Draw.InkShapeClose").is_some_and(|e| !e.enabled), "nothing is selected");
    run_command(&mut w, "tool.line", json!({}));
    drag_with(&mut w, (2.0, 2.0), (6.0, 2.0), Modifiers::NONE);
    drag_with(&mut w, (6.0, 2.0), (4.0, 5.0), Modifiers::NONE);
    let id = shape_ids(&w)[0];
    run_command(&mut w, "tool.pointer", json!({}));
    w.rest();
    assert!(w.state().element("ribbon.Draw.InkShapeClose").is_some_and(|e| e.enabled), "an open shape is selected");
    press(&mut w, "ribbon.Draw.InkShapeClose");
    w.rest();

    assert_eq!(kinds(&w, id), ["MoveTo", "LineTo", "LineTo", "LineTo"]);
    assert_eq!(no_fill(&w, id), 0.0);
    undo(&mut w);
    assert_eq!(no_fill(&w, id), 1.0, "one undo step");
}

/// The Snap switch decides "whether shapes pull into alignment while being drawn or moved". The drawing tools are
/// among the shapes being drawn: with Snap on a Rectangle starts and ends on the grid, and with the switch off (`snap.set {snap: false}`, the Snap & Glue dialog's box, View >
/// Visual Aids > Snap) it lands where the pointer put it. The tools' evidence said "if it must include the Draw tools, keep P": it does, and this is the test.
#[test]
fn the_snap_switch_decides_whether_a_drawing_tool_lands_on_the_grid() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "tool.rectangle", json!({}));
    drag_with(&mut w, (2.04, 2.03), (5.02, 3.97), Modifiers::NONE);
    let first = shape_ids(&w)[0];
    let (x, y, width, height) = frame_of(&w, first);
    assert!(near(x, 2.0) && near(y, 2.0) && near(width, 3.0) && near(height, 2.0), "Snap on: on the grid, {x} {y} {width} {height}");
    run_command(&mut w, "snap.set", json!({"snap": false}));
    drag_with(&mut w, (6.04, 2.03), (9.02, 3.97), Modifiers::NONE);
    let ids = shape_ids(&w);
    assert_eq!(ids.len(), 2);
    let (x, y, width, height) = frame_of(&w, ids[1]);
    assert!(
        near(x, 6.04) && near(y, 2.03) && near(x + width, 9.02) && near(y + height, 3.97),
        "Snap off: where the pointer put it, {x} {y} {width} {height}"
    );
    // The Ellipse and the Line read the same switch.
    run_command(&mut w, "tool.ellipse", json!({}));
    drag_with(&mut w, (2.04, 6.03), (4.02, 7.97), Modifiers::NONE);
    let ellipse = shape_ids(&w)[2];
    let (x, y, width, _) = frame_of(&w, ellipse);
    assert!(near(x, 2.04) && near(y, 6.03) && near(x + width, 4.02), "an Ellipse with Snap off is not on the grid: {x} {y} {width}");
    run_command(&mut w, "snap.set", json!({"snap": true}));
    drag_with(&mut w, (6.04, 6.03), (8.02, 7.97), Modifiers::NONE);
    let again = shape_ids(&w)[3];
    let (x, y, width, height) = frame_of(&w, again);
    assert!(near(x, 6.0) && near(y, 6.0) && near(width, 2.0) && near(height, 2.0), "Snap on again: on the grid, {x} {y} {width} {height}");
    assert_eq!(w.state().ui_panics(), 0);
}
