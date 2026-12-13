//! In the window: the Org Chart tab shows while the drawing holds an org chart and goes when it does not, its Layout menu, Re-Layout, Arrange Subordinates and Picture group
//! send the engine's commands, and a position dropped on its manager from the Shapes window is linked. The pointer is given to egui as a person's would be; what is checked is the
//! drawing the commands changed and what the window showed.
//!
//! A position that is a group (`SelectMode` 1 from census G2). The first click on any of its members selects the group, the second the
//! member under the pointer; the tab works on the position whichever of the two is selected; a right click on it gives the position's own menu; and a picture put on a frame of no
//! size is said in the status bar. The group is [`with_group_position`], the engine's synthetic fixture rebuilt here to the cells after census CM11: the picture member
//! draws no frame (`NoShow` 1) and shrinks to 0 × 0 while the picture is hidden or deleted.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Owner, Row, Section, Shape, ShapeList, ShapeType, Sheet, Text, TextPart, Value};
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::format::Pressed;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::ribbon::spec::Press;
use egui::{Event, Key, Modifiers, PointerButton, Pos2};
use serde_json::{Value as Json, json};

use crate::editing::{at, click_at, drag_with, edit_window, frame_of, key, type_text};
use crate::support::{Rest, Window, elements_named, fast_window, move_to, press, run_command};

fn drop_at(w: &mut Window, master: &str, x: f64, y: f64) -> Json {
    w.state_mut().execute("shape.drop", &json!({"master": master, "page": 1, "x": x, "y": y})).unwrap()
}

fn id_of(answer: &Json) -> u32 {
    answer["id"].as_u64().unwrap() as u32
}

fn info(w: &mut Window, ids: &[u32]) -> Json {
    w.state_mut().execute("orgchart.info", &json!({"ids": ids})).unwrap()
}

fn tabs(w: &Window) -> Vec<String> {
    diacraft_ui_egui::ribbon::spec::tab_names(w.state().tab_context()).iter().map(|s| (*s).to_owned()).collect()
}

fn enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

fn select(w: &mut Window, ids: &[u32]) {
    run_command(w, "edit.select", json!({"ids": ids}));
}

/// A window with an executive and two managers under it (the second selected on the Org Chart tab). → the window and the three.
fn with_chart() -> (Window, u32, u32, u32) {
    let mut w = edit_window([1400.0, 900.0]);
    let boss = id_of(&drop_at(&mut w, "orgchart.executive", 7.0, 8.0));
    let m1 = id_of(&drop_at(&mut w, "orgchart.manager", 7.0, 8.0));
    let m2 = id_of(&drop_at(&mut w, "orgchart.manager", 7.0, 8.0));
    w.rest();
    (w, boss, m1, m2)
}

#[test]
fn the_org_chart_tab_shows_with_a_position_and_goes_when_the_chart_is_gone() {
    // Given an org chart in the document, Org Chart is after View and before Help.
    let mut w = edit_window([1400.0, 900.0]);
    drop_at(&mut w, "rectangle", 3.0, 4.0);
    w.rest();
    assert!(!tabs(&w).iter().any(|t| t == "Org Chart"), "a plain shape is no chart: {:?}", tabs(&w));
    drop_at(&mut w, "orgchart.manager", 6.0, 4.0);
    w.rest();
    let names = tabs(&w);
    assert_eq!(names[names.len() - 2..], ["Org Chart", "Help"], "{names:?}");
    assert_eq!(w.state().window_state()["orgChart"]["present"], true);
    // The tab is open, and one undo takes the chart away: the ribbon goes back to the first tab.
    run_command(&mut w, "window.tab", json!({"tab": "Org Chart"}));
    run_command(&mut w, "edit.undo", json!({}));
    w.rest();
    assert!(!tabs(&w).iter().any(|t| t == "Org Chart"));
    assert_eq!(w.state().window_state()["tab"], "Home", "the tab that went hands the ribbon back to the first tab");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_layout_menu_lays_the_whole_chart_out_and_marks_the_one_the_page_holds() {
    let (mut w, boss, m1, m2) = with_chart();
    run_command(&mut w, "window.tab", json!({"tab": "Org Chart"}));
    for control in [
        "OrgChartLayoutGallery",
        "OrgChartRelayout",
        "OrgChartArrangeSubordinates",
        "OrgChartPictureInsert",
        "OrgChartPictureChange",
        "OrgChartPictureDelete",
        "OrgChartPictureHide",
    ] {
        assert!(enabled(&w, &format!("ribbon.Org Chart.{control}")), "{control} is live on a chart");
    }
    assert!(enabled(&w, "ribbon.Org Chart.OrgChartDataImport"));
    assert!(!enabled(&w, "ribbon.Org Chart.OrgChartFitToPage"));
    press(&mut w, "ribbon.Org Chart.OrgChartLayoutGallery");
    w.rest();
    press(&mut w, "menu.OrgChartLayoutLeftToRight");
    w.rest();
    let layout = w.state_mut().execute("page.layout", &json!({})).unwrap();
    assert_eq!(layout["place_style"], 23, "{layout}");
    let (b, a) = {
        let doc = w.state().session().document().unwrap();
        let at = |id: u32| {
            let c = diacraft_engine::draw::shape_corners(doc, 1, id).unwrap();
            (c.iter().map(|p| p.0).sum::<f64>() / 4.0, c.iter().map(|p| p.1).sum::<f64>() / 4.0)
        };
        (at(boss), (at(m1), at(m2)))
    };
    assert!(b.0 < (a.0).0 && b.0 < (a.1).0, "a chart that flows to the right has its executive at the left: {b:?} {a:?}");
    assert_eq!(w.state().window_state()["orgChart"]["layout"], "left_to_right");
    press(&mut w, "ribbon.Org Chart.OrgChartLayoutGallery");
    w.rest();
    press(&mut w, "menu.OrgChartLayoutTopToBottom");
    w.rest();
    assert_eq!(w.state_mut().execute("page.layout", &json!({})).unwrap()["place_style"], 17);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn re_layout_puts_a_report_that_was_pulled_out_of_line_back() {
    let (mut w, _boss, m1, m2) = with_chart();
    let before = info(&mut w, &[m1, m2]);
    run_command(&mut w, "shape.move", json!({"ids": [m2], "dx": 3.0, "dy": -2.0}));
    run_command(&mut w, "window.tab", json!({"tab": "Org Chart"}));
    press(&mut w, "ribbon.Org Chart.OrgChartRelayout");
    w.rest();
    let doc = w.state().session().document().unwrap();
    let c = diacraft_engine::draw::shape_corners(doc, 1, m2).unwrap();
    let c1 = diacraft_engine::draw::shape_corners(doc, 1, m1).unwrap();
    let y = |c: &[(f64, f64); 4]| c.iter().map(|p| p.1).sum::<f64>() / 4.0;
    assert!((y(&c) - y(&c1)).abs() < 1.0e-6, "the two managers are in one row again");
    assert_eq!(before["links"], info(&mut w, &[])["links"]);
}

#[test]
fn arrange_subordinates_hangs_the_reports_of_the_position_selected_and_marks_its_choice() {
    let (mut w, _boss, m1, _m2) = with_chart();
    let kids: Vec<u32> = (0..2).map(|_| id_of(&drop_at(&mut w, "orgchart.position", 7.0, 8.0))).collect();
    // The two were dropped where the executive is: select the first manager and arrange its reports (there are none yet): link them first.
    for k in &kids {
        run_command(&mut w, "orgchart.link", json!({"id": k, "manager": m1}));
    }
    select(&mut w, &[m1]);
    w.rest();
    run_command(&mut w, "window.tab", json!({"tab": "Org Chart"}));
    press(&mut w, "ribbon.Org Chart.OrgChartArrangeSubordinates");
    w.rest();
    press(&mut w, "menu.OrgChartArrangeVerticalRight");
    w.rest();
    let doc = w.state().session().document().unwrap();
    let at = |id: u32| {
        let c = diacraft_engine::draw::shape_corners(doc, 1, id).unwrap();
        (c.iter().map(|p| p.0).sum::<f64>() / 4.0, c.iter().map(|p| p.1).sum::<f64>() / 4.0)
    };
    assert!((at(kids[0]).0 - at(kids[1]).0).abs() < 1.0e-6 && at(kids[0]).1 > at(kids[1]).1, "a column: {:?} {:?}", at(kids[0]), at(kids[1]));
    assert_eq!(w.state().window_state()["orgChart"]["selected"][0]["arrangement"], "vertical_right");
    // Nothing selected: refused in words.
    select(&mut w, &[]);
    w.rest();
    let e = w.state_mut().execute("window.orgChartDo", &json!({"op": "arrange", "value": "horizontal"})).unwrap_err();
    assert!(e.to_string().contains("select a position"), "{e}");
    let e = w.state_mut().execute("window.orgChartDo", &json!({"op": "wiggle"})).unwrap_err();
    assert!(e.to_string().contains("no operation `wiggle`"), "{e}");
    let e = w.state_mut().execute("window.orgChartDo", &json!({})).unwrap_err();
    assert!(e.to_string().contains("missing `op`"), "{e}");
}

#[test]
fn the_picture_group_puts_a_picture_on_the_position_selected_hides_it_and_deletes_it() {
    let (mut w, _boss, m1, _m2) = with_chart();
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, 12, 12);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header().unwrap().write_image_data(&[150u8; 12 * 12 * 4]).unwrap();
    let dir = std::env::temp_dir().join(format!("diacraft-orgchart-ui-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("face.png");
    std::fs::write(&file, &out).unwrap();
    select(&mut w, &[m1]);
    w.rest();
    run_command(&mut w, "window.tab", json!({"tab": "Org Chart"}));
    run_command(&mut w, "window.orgChartDo", json!({"op": "picture", "path": file.to_str().unwrap()}));
    w.rest();
    assert_eq!(w.state().window_state()["orgChart"]["selected"][0]["picture"], json!({"has": true, "hidden": false}));
    press(&mut w, "ribbon.Org Chart.OrgChartPictureHide");
    w.rest();
    assert_eq!(w.state().window_state()["orgChart"]["selected"][0]["picture"], json!({"has": true, "hidden": true}));
    press(&mut w, "ribbon.Org Chart.OrgChartPictureHide");
    w.rest();
    assert_eq!(w.state().window_state()["orgChart"]["selected"][0]["picture"]["hidden"], false, "pressed again it shows the picture");
    press(&mut w, "ribbon.Org Chart.OrgChartPictureDelete");
    w.rest();
    assert_eq!(w.state().window_state()["orgChart"]["selected"][0]["picture"], json!({"has": false, "hidden": false}));
    // A position needs to be selected, and a bad file is refused in words.
    select(&mut w, &[]);
    w.rest();
    let e = w.state_mut().execute("window.orgChartDo", &json!({"op": "picture", "path": file.to_str().unwrap()})).unwrap_err();
    assert!(e.to_string().contains("select a position"), "{e}");
    select(&mut w, &[m1]);
    w.rest();
    let e = w.state_mut().execute("window.orgChartDo", &json!({"op": "picture", "path": dir.join("missing.png").to_str().unwrap()})).unwrap_err();
    assert!(e.to_string().contains("no such file"), "{e}");
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_position_dropped_from_the_shapes_window_onto_its_manager_is_linked() {
    // The Shapes window's drop is `shape.drop` at the pointer's place: the manager's box takes the drop and the chart reflows.
    let mut w = edit_window([1400.0, 900.0]);
    let boss = id_of(&drop_at(&mut w, "orgchart.executive", 7.0, 8.0));
    let r = drop_at(&mut w, "orgchart.manager", 7.0, 8.0);
    assert_eq!(r["reports_to"].as_u64(), Some(u64::from(boss)), "{r}");
    w.rest();
    assert_eq!(info(&mut w, &[])["links"], 1);
}

// ---- a position that is a group ----------------------------------------------------------------------------------------

/// Where the group position of [`belt_session`] is, in inches of the page: its pin. The card is 1.8 by 0.8 inches (`orgchart.position`'s), so its box is (4.1, 4.6) to
/// (5.9, 5.4).
const CARD: (f64, f64) = (5.0, 5.0);
/// The frame member at the left of the card, 0.5 by 0.6 inches: its pin and size in the group.
const FRAME: Pose = (0.35, 0.4, 0.5, 0.6);
/// The middle of the frame member on the page.
const ON_FRAME: (f64, f64) = (4.45, 5.0);
/// The band along the top right of the card, 1.1 by 0.16 inches (4.7 to 5.8, 5.22 to 5.38), a group that holds the `name` member, which spans it: a point on both, on the
/// band's middle line a quarter inch left of its middle, clear of the handles of the band selected (at 100% the band is 15 points tall, and the handles at the middles of its
/// long sides cover its middle).
const ON_BAND: (f64, f64) = (5.0, 5.3);

/// A pin and a size in the parent's frame, in inches: x, y, width, height.
type Pose = (f64, f64, f64, f64);

/// A cell that holds a string.
fn string(text: &str) -> Cell {
    Cell::constant(Value::from_text(text)).with_unit("STR")
}

/// A length in inches.
fn inches(n: f64) -> Cell {
    Cell::constant(Value::from_text(&n.to_string())).with_unit("IN")
}

/// A shape of `kind` at `pose` of its parent, holding its part (`User.DiaCraftOrgPart`).
fn part(id: u32, kind: ShapeType, part: &str, (x, y, w, h): Pose) -> Shape {
    let mut shape = Shape::new(id);
    shape.kind = kind;
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (name, value) in [("PinX", x), ("PinY", y), ("Width", w), ("Height", h), ("LocPinX", w / 2.0), ("LocPinY", h / 2.0)] {
        sheet.cells.insert(CellName::new(name), inches(value));
    }
    let mut row = Row { name: Some(Arc::from("DiaCraftOrgPart")), ..Row::default() };
    row.cells.insert(CellName::new("Value"), string(part));
    let mut user = Section::new("User", None);
    user.rows.push(Arc::new(row));
    sheet.sections.push(Arc::new(user));
    shape
}

/// An instance member: tied to its master's member, and kept from moving apart from its group (`LockMoveX` and `LockMoveY` 1, provisional).
fn locked(mut shape: Shape, master_shape: u32) -> Shape {
    shape.master_shape = Some(master_shape);
    let sheet = Arc::make_mut(&mut shape.sheet);
    for lock in ["LockMoveX", "LockMoveY"] {
        sheet.cells.insert(CellName::new(lock), Cell::constant(Value::from_text("1")));
    }
    shape
}

/// An instance picture member after census CM11: tied to its master's member, taking no typing and no formatting given to the group, and **with no
/// move lock**, so a selected picture drags on its own.
fn frame_member(mut shape: Shape, master_shape: u32) -> Shape {
    shape.master_shape = Some(master_shape);
    let sheet = Arc::make_mut(&mut shape.sheet);
    for lock in ["LockTextEdit", "LockFromGroupFormat"] {
        sheet.cells.insert(CellName::new(lock), Cell::constant(Value::from_text("1")));
    }
    shape
}

/// Puts a row into the sheet's `User` section, which is made when the sheet has none (a second one would never be read).
fn add_user(sheet: &mut Sheet, name: &str, cell: Cell) {
    let at = sheet.sections.iter().position(|s| s.name.as_str() == "User" && s.ix.is_none());
    let section = match at {
        Some(at) => Arc::make_mut(&mut sheet.sections[at]),
        None => {
            sheet.sections.push(Arc::new(Section::new("User", None)));
            let last = sheet.sections.len() - 1;
            Arc::make_mut(&mut sheet.sections[last])
        }
    };
    let mut row = Row { name: Some(Arc::from(name)), ..Row::default() };
    row.cells.insert(CellName::new("Value"), cell);
    section.rows.push(Arc::new(row));
}

/// The picture member's outline and picture box after census CM11: it **draws no frame of its own** (`NoShow` 1 in every state), so an empty position
/// shows nothing where the picture would be, and it holds the picture box from the drop (`ImgOffsetX` 0, `ImgOffsetY` 0, `ImgWidth` `Width`, `ImgHeight` `Height`).
fn frame_look(shape: &mut Shape, (_, _, w, h): Pose) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    let mut section = Section::new("Geometry", Some(0));
    section.cells.insert(CellName::new("NoShow"), Cell::constant(Value::from_text("1")));
    let corners = [("MoveTo", 0.0, 0.0), ("LineTo", w, 0.0), ("LineTo", w, h), ("LineTo", 0.0, h), ("LineTo", 0.0, 0.0)];
    for (k, (kind, x, y)) in corners.into_iter().enumerate() {
        let mut row = Row { ix: Some(k as u32 + 1), row_type: Some(Arc::from(kind)), ..Row::default() };
        row.cells.insert(CellName::new("X"), inches(x));
        row.cells.insert(CellName::new("Y"), inches(y));
        section.rows.push(Arc::new(row));
    }
    sheet.sections.push(Arc::new(section));
    for (name, value) in [("ImgOffsetX", 0.0), ("ImgOffsetY", 0.0)] {
        sheet.cells.insert(CellName::new(name), inches(value));
    }
    sheet.cells.insert(CellName::new("ImgWidth"), Cell::with_formula("Width", Some(Value::from_text(&w.to_string()))).with_unit("IN"));
    sheet.cells.insert(CellName::new("ImgHeight"), Cell::with_formula("Height", Some(Value::from_text(&h.to_string()))).with_unit("IN"));
}

/// The picture member's size and place after census CM11: `Width`, `Height`, `PinX`, `PinY` and `LocPinY` are `IF(<the group's flag>=1,<hidden>,<shown>)`,
/// so Hide and Delete shrink it to 0 × 0 at the card's left edge half way up, and Show gives back the family's place.
fn frame_pose(shape: &mut Shape, group: u32, (x, y, w, h): Pose) {
    let flag = format!("Sheet.{group}!User.DiaCraftOrgPictureHidden=1");
    let tie = |hidden: &str, shown: f64| {
        Cell::with_formula(&format!("IF({flag},{hidden},{shown})"), Some(Value::from_text(&shown.to_string()))).with_unit("IN")
    };
    let half = format!("Sheet.{group}!Height*0.5");
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (name, hidden, shown) in [("Width", "0", w), ("Height", "0", h), ("PinX", "0", x), ("PinY", half.as_str(), y), ("LocPinY", "0", h / 2.0)] {
        sheet.cells.insert(CellName::new(name), tie(hidden, shown));
    }
    sheet.cells.insert(CellName::new("LocPinX"), Cell::with_formula("Width*0.5", Some(Value::from_text(&(w / 2.0).to_string()))).with_unit("IN"));
}

/// A text of one field, `Field` row `ix`, shown as `shown`, in `Character` row `cp`.
fn field_text(cp: u32, ix: u32, shown: &str) -> Arc<Text> {
    Arc::new(Text { parts: vec![TextPart::Cp(cp), TextPart::Fld { ix, text: Arc::from(shown) }], ..Text::default() })
}

/// The `ID`s of a position group of Belt's pattern.
#[derive(Clone, Copy, Debug)]
struct Belt {
    group: u32,
    band: u32,
    name: u32,
    frame: u32,
}

/// The synthetic position group, to the contract after census CM11 (Belt's pattern): a dropped `orgchart.position` whose master's shape and
/// whose instance become a group of **a band, a group that holds the `name` member** (its text the field `Sheet.<group>!Prop.Name`), and **the `frame`, a direct member**
/// that draws no frame of its own and shrinks to nothing while the group's picture is hidden; the group's own text is the title, the field `Prop.Title`. The
/// instance's members are tied to the master's and hold their own part rows (the drop copies them); the band keeps `LockMoveX` and `LockMoveY` 1 and the frame takes none
/// The group keeps the marker, the five data rows and the picture's flag at 0, with `DisplayMode` 1 and `SelectMode` 1 (census G2). The frame is at `frame`.
/// → the session and the `ID`s.
fn belt_session(frame: Pose) -> (diacraft_engine::Session, Belt) {
    let mut s = diacraft_testkit::fixtures::landscape_session();
    let made = s.execute("shape.drop", &json!({"master": "orgchart.position", "page": 1, "x": CARD.0, "y": CARD.1})).unwrap();
    let group = id_of(&made);
    let highest = {
        let mut most = 0;
        let mut stack: Vec<&Arc<Shape>> = s.document().unwrap().page(1).unwrap().shapes.iter().collect();
        while let Some(shape) = stack.pop() {
            most = most.max(shape.id);
            stack.extend(shape.children.iter());
        }
        most
    };
    let ids = Belt { group, band: highest + 1, name: highest + 2, frame: highest + 3 };
    let (band_pose, name_pose) = ((1.15, 0.7, 1.1, 0.16), (0.55, 0.08, 1.1, 0.16));
    s.edit("test: a position group of Belt's pattern", move |d| {
        let at = d.find_shape(Owner::Page(1), group).unwrap();
        let master = d.shape(&at).unwrap().master.unwrap();
        let m = d.masters.iter().position(|m| m.id == master).unwrap();
        let master = Arc::make_mut(d.masters.get_mut(m).unwrap());
        let shape = Arc::make_mut(master.shapes.get_mut(0).unwrap());
        let (band, name, framed) = (shape.id + 1, shape.id + 2, shape.id + 3);
        let mut in_master = part(band, ShapeType::Group, "look", band_pose);
        in_master.children = ShapeList::from_vec(vec![Arc::new(part(name, ShapeType::Shape, "name", name_pose))]);
        let mut in_frame = part(framed, ShapeType::Shape, "frame", frame);
        frame_look(&mut in_frame, frame);
        shape.kind = ShapeType::Group;
        add_user(Arc::make_mut(&mut shape.sheet), "DiaCraftOrgPictureHidden", Cell::constant(Value::from_text("0")));
        shape.children = ShapeList::from_vec(vec![Arc::new(in_master), Arc::new(in_frame)]);
        let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
        let instance = Arc::make_mut(page.shapes.get_mut(at.path[0] as usize).unwrap());
        instance.kind = ShapeType::Group;
        let sheet = Arc::make_mut(&mut instance.sheet);
        sheet.cells.insert(CellName::new("DisplayMode"), Cell::constant(Value::from_text("1")));
        sheet.cells.insert(CellName::new("SelectMode"), Cell::constant(Value::from_text("1")));
        add_user(sheet, "DiaCraftOrgPictureHidden", Cell::constant(Value::from_text("0")));
        // The group's own text is the title: the master's `Field` row 1 (`Prop.Title`) in its `Character` row 1 (the title's format).
        instance.text = Some(field_text(1, 1, "Position"));
        let mut own_name = locked(part(ids.name, ShapeType::Shape, "name", name_pose), name);
        let mut fields = Section::new("Field", None);
        let mut row = Row { ix: Some(0), ..Row::default() };
        row.cells
            .insert(CellName::new("Value"), Cell::with_formula(&format!("Sheet.{group}!Prop.Name"), Some(Value::from_text("Name"))).with_unit("STR"));
        fields.rows.push(Arc::new(row));
        Arc::make_mut(&mut own_name.sheet).sections.push(Arc::new(fields));
        own_name.text = Some(field_text(0, 0, "Name"));
        let mut own_band = locked(part(ids.band, ShapeType::Group, "look", band_pose), band);
        own_band.children = ShapeList::from_vec(vec![Arc::new(own_name)]);
        let mut own_frame = frame_member(part(ids.frame, ShapeType::Shape, "frame", frame), framed);
        frame_pose(&mut own_frame, group, frame);
        instance.children = ShapeList::from_vec(vec![Arc::new(own_band), Arc::new(own_frame)]);
        Ok(())
    })
    .unwrap();
    (s, ids)
}

/// A window at 100% on [`belt_session`] with the frame at `frame`.
fn window_on(frame: Pose) -> (Window, Belt) {
    let (session, ids) = belt_session(frame);
    let mut w = fast_window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), [1400.0, 900.0]);
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    (w, ids)
}

/// The group position, its frame at the left of the card: the window, the group, the band and the frame.
fn with_group_position() -> (Window, u32, u32, u32) {
    let (w, ids) = window_on(FRAME);
    (w, ids.group, ids.band, ids.frame)
}

/// Half a second of frames: the next click is not the second of a double click.
fn pause(w: &mut Window) {
    for _ in 0..30 {
        w.step();
    }
}

fn right_click(w: &mut Window, (x, y): (f64, f64)) {
    let pos: Pos2 = at(w, x, y);
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false] {
        w.input_mut().events.push(Event::PointerButton { pos, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        w.step();
    }
    w.rest();
}

/// A small picture file in a folder of the test's own. → the folder and the file.
fn face_file(name: &str) -> (std::path::PathBuf, std::path::PathBuf) {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, 12, 12);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header().unwrap().write_image_data(&[150u8; 12 * 12 * 4]).unwrap();
    let dir = std::env::temp_dir().join(format!("diacraft-orggroup-ui-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("face.png");
    std::fs::write(&file, &out).unwrap();
    (dir, file)
}

/// The shape `id` of page 1, at any depth.
fn shape_of(w: &Window, id: u32) -> Arc<Shape> {
    let doc = w.state().session().document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    doc.shape(&at).unwrap().clone()
}

/// The `ID`s of the positions the Org Chart tab says are selected.
fn tab_selected(w: &Window) -> Vec<u64> {
    w.state().window_state()["orgChart"]["selected"].as_array().unwrap().iter().map(|s| s["id"].as_u64().unwrap()).collect()
}

/// The Org Chart tab's controls that work on a chart and on the position selected.
const LIVE: [&str; 7] = [
    "OrgChartLayoutGallery",
    "OrgChartRelayout",
    "OrgChartArrangeSubordinates",
    "OrgChartPictureInsert",
    "OrgChartPictureChange",
    "OrgChartPictureDelete",
    "OrgChartPictureHide",
];

/// The first click on the frame member of a group position selects the group (`SelectMode` 1, census G2), the Org Chart tab serves it, and Insert Picture puts the picture
/// on its frame member: the member holds it, and the group is still the selection.
#[test]
fn the_first_click_on_a_group_positions_frame_selects_the_group_and_insert_picture_puts_the_picture_on_its_frame() {
    let (mut w, group, band, frame) = with_group_position();
    click_at(&mut w, ON_FRAME.0, ON_FRAME.1);
    assert_eq!(w.state().selection(), [group], "the first click selects the position, not the frame under the pointer");
    assert_eq!(tab_selected(&w), [u64::from(group)]);
    run_command(&mut w, "window.tab", json!({"tab": "Org Chart"}));
    for control in LIVE {
        assert!(enabled(&w, &format!("ribbon.Org Chart.{control}")), "{control} is live on a group position");
    }
    let (dir, file) = face_file("insert");
    run_command(&mut w, "window.orgChartDo", json!({"op": "picture", "path": file.to_str().unwrap()}));
    w.rest();
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(w.state().window_state()["orgChart"]["selected"][0]["picture"], json!({"has": true, "hidden": false}));
    let held = shape_of(&w, frame);
    assert!(
        held.kind == ShapeType::Foreign && held.foreign.as_ref().is_some_and(|f| f.picture.is_some()),
        "the frame member holds the picture: {:?}",
        held.kind
    );
    assert!(shape_of(&w, band).foreign.is_none() && shape_of(&w, group).foreign.is_none(), "neither the band nor the group does");
    assert_eq!(w.state().selection(), [group]);
    assert_eq!(w.state().ui_panics(), 0);
}

/// A second click at the same point selects the member under the pointer; the tab reads its position from it (`orgchart.info`'s `position_id`), so its controls
/// stay live and act on the position: Hide Picture hides the group's picture with the frame member selected. A click on the band, a sibling, selects the band at once.
#[test]
fn a_second_click_selects_the_member_and_the_tab_still_serves_its_position() {
    let (mut w, group, band, frame) = with_group_position();
    let (dir, file) = face_file("second");
    select(&mut w, &[group]);
    w.rest();
    run_command(&mut w, "window.orgChartDo", json!({"op": "picture", "path": file.to_str().unwrap()}));
    let _ = std::fs::remove_dir_all(&dir);
    select(&mut w, &[]);
    w.rest();
    click_at(&mut w, ON_FRAME.0, ON_FRAME.1);
    assert_eq!(w.state().selection(), [group]);
    pause(&mut w);
    click_at(&mut w, ON_FRAME.0, ON_FRAME.1);
    assert_eq!(w.state().selection(), [frame], "the second click selects the frame member");
    assert_eq!(tab_selected(&w), [u64::from(group)], "the tab names the position the member is part of");
    run_command(&mut w, "window.tab", json!({"tab": "Org Chart"}));
    for control in LIVE {
        assert!(enabled(&w, &format!("ribbon.Org Chart.{control}")), "{control} is live with a member of a position selected");
    }
    press(&mut w, "ribbon.Org Chart.OrgChartPictureHide");
    w.rest();
    assert_eq!(w.state().window_state()["orgChart"]["selected"][0]["picture"], json!({"has": true, "hidden": true}));
    assert_eq!(info(&mut w, &[group])["selected"][0]["picture"]["hidden"], true, "the group's picture is hidden");
    assert_eq!(w.state().selection(), [frame], "and the member is still selected");
    pause(&mut w);
    click_at(&mut w, ON_BAND.0, ON_BAND.1);
    assert_eq!(w.state().selection(), [band], "a click on a sibling selects it at once");
    assert_eq!(tab_selected(&w), [u64::from(group)]);
    // The group and its member both selected are one position: Arrange Subordinates has the one it needs.
    select(&mut w, &[group, band]);
    w.rest();
    assert_eq!(tab_selected(&w), [u64::from(group)], "one position, named once");
    run_command(&mut w, "window.orgChartDo", json!({"op": "arrange", "value": "vertical_left"}));
    assert_eq!(info(&mut w, &[group])["selected"][0]["arrangement"], "vertical_left");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The rows gives a position's menu, as the masters hold them (the group's own `Actions`; `menu.ShapeAction.<row>` in the window).
const MENU_ROWS: [(&str, &str); 6] = [
    ("ArrangeSubs", "Arrange Subordinates..."),
    ("InsertPicture", "Change Picture..."),
    ("DeletePicture", "Delete Picture"),
    ("ShowPicture", "Hide Picture"),
    ("ChangeType", "Change Position Type"),
    ("Row_18", "%Properties"),
];

/// Gives the group of the window the position's menu rows of [`MENU_ROWS`], unless its master gives it a menu already (the masters hold the rows). → the rows
/// of its own the position's right-click menu shows, in the order it shows them: those that head it, then those at its bottom.
fn with_menu_rows(w: &mut Window, group: u32) -> Vec<String> {
    let items = |w: &mut Window| -> Vec<(String, bool)> {
        let answer = w.state_mut().execute("shape.actions", &json!({"id": group, "page": 1})).unwrap();
        answer["items"].as_array().unwrap().iter().map(|i| (i["row"].as_str().unwrap().to_owned(), i["at_bottom"] == true)).collect()
    };
    if items(w).is_empty() {
        run_command(w, "sheet.add_section", json!({"id": group, "section": "Actions"}));
        for (row, label) in MENU_ROWS {
            run_command(w, "sheet.add_row", json!({"id": group, "section": "Actions", "name": row}));
            run_command(w, "sheet.set_cell", json!({"id": group, "cell": format!("Actions.{row}.Menu"), "formula": format!("\"{label}\"")}));
        }
        w.rest();
    }
    let listed = items(w);
    listed.iter().filter(|(_, bottom)| !bottom).chain(listed.iter().filter(|(_, bottom)| *bottom)).map(|(row, _)| row.clone()).collect()
}

fn menu_rows(w: &Window) -> Vec<String> {
    elements_named(w, "menu.ShapeAction.").into_iter().map(|e| e.0.trim_start_matches("menu.ShapeAction.").to_owned()).collect()
}

/// A right click on a group position gives the position's own menu (the items, the group's `Actions`): on its frame member with nothing selected (the click selects the
/// group, as a left click would), and with the group selected (the group stays selected, and the menu is not the member's under the pointer).
#[test]
fn the_right_click_menu_of_a_group_position_shows_its_own_items() {
    let (mut w, group, _band, _frame) = with_group_position();
    let wanted = with_menu_rows(&mut w, group);
    assert!(wanted.len() >= MENU_ROWS.len(), "the position has its menu: {wanted:?}");
    select(&mut w, &[]);
    w.rest();
    right_click(&mut w, ON_FRAME);
    assert_eq!(w.state().selection(), [group], "a right click with nothing selected selects the position");
    assert_eq!(menu_rows(&w), wanted, "the position's own items");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(menu_rows(&w).is_empty(), "the menu closes");
    // With the group selected, a right click on its frame keeps it and shows its items.
    right_click(&mut w, ON_FRAME);
    assert_eq!(w.state().selection(), [group]);
    assert_eq!(menu_rows(&w), wanted);
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(w.state().ui_panics(), 0);
}

/// A right click on the member a second click selected keeps the member selected (the menu is the member's), and one on a sibling selects the sibling, as a left click does
/// The selection is never taken back to the group by a right click on what is selected. The member is the picture, which a second click reaches where it
/// shows (an empty position's picture member draws nothing and is not met: after census CM11).
#[test]
fn a_right_click_on_a_selected_member_keeps_it_and_one_on_its_sibling_selects_the_sibling() {
    let (mut w, group, band, frame) = with_group_position();
    with_menu_rows(&mut w, group);
    let (dir, file) = face_file("right");
    select(&mut w, &[group]);
    w.rest();
    run_command(&mut w, "window.orgChartDo", json!({"op": "picture", "path": file.to_str().unwrap()}));
    let _ = std::fs::remove_dir_all(&dir);
    select(&mut w, &[]);
    w.rest();
    click_at(&mut w, ON_FRAME.0, ON_FRAME.1);
    pause(&mut w);
    click_at(&mut w, ON_FRAME.0, ON_FRAME.1);
    assert_eq!(w.state().selection(), [frame]);
    right_click(&mut w, ON_FRAME);
    assert_eq!(w.state().selection(), [frame], "the member stays selected");
    assert!(menu_rows(&w).is_empty(), "the member's own menu: the frame has no rows of its own: {:?}", menu_rows(&w));
    key(&mut w, Key::Escape, Modifiers::NONE);
    right_click(&mut w, ON_BAND);
    assert_eq!(w.state().selection(), [band], "a right click on a sibling selects it, as a left click would");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(tab_selected(&w), [u64::from(group)]);
    assert_eq!(w.state().ui_panics(), 0);
}

/// A picture put on a frame of no size (the Vacancy's) is kept and not drawn: the status bar says so in words that name no shape number.
#[test]
fn a_picture_on_a_frame_of_no_size_is_kept_and_the_status_bar_says_it_is_not_shown() {
    let (mut w, ids) = window_on((0.35, 0.4, 0.0, 0.0));
    let group = ids.group;
    select(&mut w, &[group]);
    w.rest();
    let (dir, file) = face_file("vacancy");
    run_command(&mut w, "window.orgChartDo", json!({"op": "picture", "path": file.to_str().unwrap()}));
    w.rest();
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(w.state().window_state()["orgChart"]["selected"][0]["picture"]["has"], true, "the picture is kept");
    assert!(shape_of(&w, ids.frame).foreign.is_some(), "on the frame member");
    assert_eq!(w.state().notice(), Some("The picture is kept and not shown: this position's picture frame has no size."));
    assert_eq!(w.state().ui_panics(), 0);
}

/// The Home tab's font controls and the Text dialog reach both homes of a position's words (after census CM9: the title on the group, the name on the nested
/// `name` member): with the position selected by a click, Bold and a size sent as the ribbon sends them format the group's own text and the `name` member's, and the Font
/// group reads them back (`shape.formatting`). The engine's part is the (its `text.format` follow-up and its CM9 delta); the window sends the selection as it
/// does for any shape.
#[test]
fn the_font_controls_and_the_text_dialog_reach_a_group_positions_own_words() {
    let (mut w, ids) = window_on(FRAME);
    click_at(&mut w, ON_FRAME.0, ON_FRAME.1);
    assert_eq!(w.state().selection(), [ids.group]);
    run_command(&mut w, "format.text", json!({"bold": true, "size": 14}));
    w.rest();
    for (home, id) in [("the title on the group", ids.group), ("the name on its member", ids.name)] {
        let look = formatting_of(&mut w, id, None);
        assert_eq!((look["bold"].as_bool(), look["size"].as_f64()), (Some(true), Some(14.0)), "{home}: {look}");
    }
    // The Text dialog opens for the position, and its OK sends the same command.
    run_command(&mut w, "window.textDialog", json!({"tab": "Font"}));
    w.rest();
    assert_eq!(w.state().window_state()["textDialog"], "Font");
    run_command(&mut w, "window.textDialog", json!({"close": true}));
    assert_eq!(w.state().ui_panics(), 0);
}

/// What `shape.formatting` says of the group position's own words, whole or the characters `from` to `to`.
fn formatting_of(w: &mut Window, id: u32, range: Option<(usize, usize)>) -> Json {
    let mut params = json!({"ids": [id], "page": 1});
    if let (Some((from, to)), Some(map)) = (range, params.as_object_mut()) {
        map.insert("start".to_owned(), json!(from));
        map.insert("end".to_owned(), json!(to));
    }
    let mut answer = w.state_mut().execute("shape.formatting", &params).unwrap();
    answer["shapes"][0].take()
}

/// The Home tab's Bold and Increase Font Size, pressed with a group position selected by a click, format the group's own words: Bold
/// shows pressed for it, a second press takes it off, and Increase Font Size makes the words larger, each one undo step.
#[test]
fn bold_and_increase_font_size_on_a_selected_group_position_format_its_own_words() {
    let (mut w, ids) = window_on(FRAME);
    click_at(&mut w, ON_FRAME.0, ON_FRAME.1);
    assert_eq!(w.state().selection(), [ids.group]);
    let (steps, before) = (undo_steps(&w), formatting_of(&mut w, ids.group, None)["size"].as_f64().unwrap());
    press(&mut w, "ribbon.Home.Bold");
    w.rest();
    assert_eq!(formatting_of(&mut w, ids.group, None)["bold"], true, "the group's own words are bold");
    assert_eq!(w.state().press_state(Press::Bold), Pressed::On, "Bold shows pressed for the position");
    assert_eq!(undo_steps(&w), steps + 1);
    press(&mut w, "ribbon.Home.FontSizeIncrease");
    w.rest();
    let after = formatting_of(&mut w, ids.group, None)["size"].as_f64().unwrap();
    assert!(after > before, "the words grew: {before} to {after}");
    assert_eq!(undo_steps(&w), steps + 2);
    press(&mut w, "ribbon.Home.Bold");
    w.rest();
    assert_eq!(formatting_of(&mut w, ids.group, None)["bold"], false, "a second press takes the bold off");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Italic on the characters selected in the open text box of a group position reaches those characters of the group's own words and no others: the box
/// stays open on the group with the same characters selected.
#[test]
fn italic_on_a_range_of_a_group_positions_open_text_box_formats_those_characters() {
    let (mut w, ids) = window_on(FRAME);
    run_command(&mut w, "shape.set_text", json!({"id": ids.group, "page": 1, "text": "Ada Lovelace\nChief"}));
    click_at(&mut w, ON_FRAME.0, ON_FRAME.1);
    assert_eq!(w.state().selection(), [ids.group]);
    key(&mut w, Key::F2, Modifiers::NONE);
    assert_eq!(w.state().edited_text(), Some("Ada Lovelace\nChief"), "the box is open on the group's own words");
    // Home goes to the start of the line the caret is on, the second: "Chi" of "Chief" is selected.
    key(&mut w, Key::Home, Modifiers::NONE);
    for _ in 0..3 {
        key(&mut w, Key::ArrowRight, Modifiers::SHIFT);
    }
    assert_eq!(w.state().edited_text_selection(), Some((13, 16)));
    press(&mut w, "ribbon.Home.Italic");
    w.rest();
    assert!(w.state().window_state()["editingText"].as_bool().unwrap(), "the box is still open");
    assert_eq!(w.state().edited_text_selection(), Some((13, 16)));
    assert_eq!(w.state().press_state(Press::Italic), Pressed::On, "Italic shows pressed for the characters selected");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(formatting_of(&mut w, ids.group, Some((13, 16)))["italic"], true, "the three characters");
    assert_eq!(formatting_of(&mut w, ids.group, Some((0, 12)))["italic"], false, "and not the rest");
    assert_eq!(w.state().ui_panics(), 0);
}

/// One click for each level: the first click on the band selects the position, the second the band (a direct member), the third the `name`
/// member inside the band; at each the Org Chart tab serves the position and its controls are live.
#[test]
fn one_click_for_each_level_reaches_the_name_member_and_the_tab_serves_the_position_at_each() {
    let (mut w, ids) = window_on(FRAME);
    run_command(&mut w, "window.tab", json!({"tab": "Org Chart"}));
    for (n, wanted) in [ids.group, ids.band, ids.name].into_iter().enumerate() {
        if n > 0 {
            pause(&mut w);
        }
        click_at(&mut w, ON_BAND.0, ON_BAND.1);
        assert_eq!(w.state().selection(), [wanted], "click {}", n + 1);
        assert_eq!(tab_selected(&w), [u64::from(ids.group)], "click {}: the tab names the position", n + 1);
        for control in LIVE {
            assert!(enabled(&w, &format!("ribbon.Org Chart.{control}")), "click {}: {control} is live", n + 1);
        }
    }
    assert_eq!(w.state().ui_panics(), 0);
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

/// The position's members do not move apart (owner ruling 2026-11-30): a drag of the selected band leaves it where it is and makes no undo step, and
/// the selection stays the band. A drag of the position moves it whole, in one step. The move lock is the engine's (`LockMoveX` and `LockMoveY` 1 on every member).
#[test]
fn a_drag_of_a_selected_member_moves_nothing_and_makes_no_undo_step() {
    let (mut w, ids) = window_on(FRAME);
    click_at(&mut w, ON_BAND.0, ON_BAND.1);
    pause(&mut w);
    click_at(&mut w, ON_BAND.0, ON_BAND.1);
    assert_eq!(w.state().selection(), [ids.band]);
    let (steps, band_before) = (undo_steps(&w), frame_of(&w, ids.band));
    pause(&mut w);
    drag_with(&mut w, ON_BAND, (ON_BAND.0 + 0.5, ON_BAND.1 - 0.5), Modifiers::NONE);
    assert_eq!(frame_of(&w, ids.band), band_before, "the band stays in its place");
    assert_eq!(undo_steps(&w), steps, "no undo step");
    assert_eq!(w.state().selection(), [ids.band]);
    // The whole position moves as one.
    select(&mut w, &[]);
    w.rest();
    pause(&mut w);
    click_at(&mut w, ON_FRAME.0, ON_FRAME.1);
    let group_before = frame_of(&w, ids.group);
    pause(&mut w);
    drag_with(&mut w, ON_FRAME, (ON_FRAME.0 + 1.0, ON_FRAME.1), Modifiers::NONE);
    assert!((frame_of(&w, ids.group).0 - group_before.0 - 1.0).abs() < 0.05, "the position moved an inch: {:?}", frame_of(&w, ids.group));
    assert_eq!(undo_steps(&w), steps + 1, "in one step");
    assert_eq!(w.state().ui_panics(), 0);
}

/// After Hide or Delete Picture the picture member is 0 × 0 at the card's left edge (after census CM11), so a click where it was meets the shape
/// under it: the first click selects the position, and a second click there does not reach the member.
#[test]
fn a_click_where_a_hidden_or_deleted_picture_member_was_does_not_select_it() {
    let (mut w, ids) = window_on(FRAME);
    let (dir, file) = face_file("gone");
    select(&mut w, &[ids.group]);
    w.rest();
    run_command(&mut w, "window.orgChartDo", json!({"op": "picture", "path": file.to_str().unwrap()}));
    w.rest();
    // Hide: the member is 0 × 0 at the card's left edge, half way up.
    run_command(&mut w, "window.orgChartDo", json!({"op": "picture_hide"}));
    w.rest();
    let (_, _, width, height) = frame_of(&w, ids.frame);
    assert!(width.abs() < 1.0e-6 && height.abs() < 1.0e-6, "hidden: {width} by {height}");
    select(&mut w, &[]);
    w.rest();
    click_at(&mut w, ON_FRAME.0, ON_FRAME.1);
    assert_eq!(w.state().selection(), [ids.group], "a click where the hidden picture was selects the position");
    pause(&mut w);
    click_at(&mut w, ON_FRAME.0, ON_FRAME.1);
    assert_eq!(w.state().selection(), [ids.group], "and the second click does not reach the picture member");
    // Show it again, then delete it: Delete leaves it 0 × 0 and the group's flag 1, as Hide does.
    run_command(&mut w, "window.orgChartDo", json!({"op": "picture_hide"}));
    w.rest();
    run_command(&mut w, "window.orgChartDo", json!({"op": "picture_delete"}));
    w.rest();
    let (_, _, width, height) = frame_of(&w, ids.frame);
    assert!(width.abs() < 1.0e-6 && height.abs() < 1.0e-6, "deleted: {width} by {height}");
    select(&mut w, &[]);
    w.rest();
    click_at(&mut w, ON_FRAME.0, ON_FRAME.1);
    assert_eq!(w.state().selection(), [ids.group], "a click where the deleted picture was selects the position");
    pause(&mut w);
    click_at(&mut w, ON_FRAME.0, ON_FRAME.1);
    assert_eq!(w.state().selection(), [ids.group], "and the second click does not reach the picture member");
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(w.state().ui_panics(), 0);
}

/// A picture that shows is selected by a second click (the position first, then the member) and drags on its own: the picture member carries no move lock,
/// so the band and the group's card stay where they are and its drag is one undo step.
#[test]
fn a_shown_picture_selected_by_a_second_click_drags_on_its_own() {
    let (mut w, ids) = window_on(FRAME);
    let (dir, file) = face_file("shown");
    select(&mut w, &[ids.group]);
    w.rest();
    run_command(&mut w, "window.orgChartDo", json!({"op": "picture", "path": file.to_str().unwrap()}));
    w.rest();
    let _ = std::fs::remove_dir_all(&dir);
    select(&mut w, &[]);
    w.rest();
    click_at(&mut w, ON_FRAME.0, ON_FRAME.1);
    assert_eq!(w.state().selection(), [ids.group], "the first click selects the position");
    pause(&mut w);
    click_at(&mut w, ON_FRAME.0, ON_FRAME.1);
    assert_eq!(w.state().selection(), [ids.frame], "the second click selects the picture member");
    let (group_before, band_before, frame_before) = (frame_of(&w, ids.group), frame_of(&w, ids.band), frame_of(&w, ids.frame));
    let steps = undo_steps(&w);
    pause(&mut w);
    // Alt held: the drag does not snap, so the picture goes exactly where the pointer takes it.
    drag_with(&mut w, ON_FRAME, (ON_FRAME.0 + 0.3, ON_FRAME.1 + 0.2), Modifiers::ALT);
    assert_eq!(w.state().selection(), [ids.frame], "the picture member stays selected");
    let moved = frame_of(&w, ids.frame);
    assert!(
        (moved.0 - frame_before.0 - 0.3).abs() < 0.05 && (moved.1 - frame_before.1 - 0.2).abs() < 0.05,
        "the picture moved alone: {frame_before:?} to {moved:?}"
    );
    assert_eq!(frame_of(&w, ids.group), group_before, "the position's card stays put");
    assert_eq!(frame_of(&w, ids.band), band_before, "and its band");
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");
    assert_eq!(w.state().ui_panics(), 0);
}

/// An empty position (no picture) shows no frame where the picture would be (after census CM11): the picture member's `Geometry` is hidden (`NoShow` 1) in
/// every state, so the page meets the position's card, not the member.
#[test]
fn an_empty_position_shows_no_frame_where_the_picture_would_be() {
    let (mut w, ids) = window_on(FRAME);
    let page = w.state().session().document().unwrap().pages.get(0).unwrap().id;
    let doc = w.state().session().document().unwrap();
    let scene = diacraft_ui_egui::edit::scene::Scene::build(doc, page, w.state().session().revision()).unwrap();
    let frame = scene.get(ids.frame).expect("the picture member is in the scene");
    assert!(frame.hidden, "the empty picture member draws no frame");
    assert!(frame.outline.is_empty(), "and has no outline at all");
    click_at(&mut w, ON_FRAME.0, ON_FRAME.1);
    assert_eq!(w.state().selection(), [ids.group], "a click where the picture would be selects the position");
    pause(&mut w);
    click_at(&mut w, ON_FRAME.0, ON_FRAME.1);
    assert_eq!(w.state().selection(), [ids.group], "and the second click does not reach the hidden member");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Pictures of the window on a group position, written to the folder `ORG_GROUP_DUMP` names, for a person to look at: the position selected by the first click with a picture
/// on its frame, its frame selected by the second, its right-click menu, and the status bar after a picture is put on a frame of no size. Not a test of anything.
#[test]
#[ignore = "writes pictures of the window on a group position to ORG_GROUP_DUMP, for a person to look at"]
fn a_look_at_a_group_position() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("ORG_GROUP_DUMP").expect("ORG_GROUP_DUMP names the folder to write to"));
    let look = |frame: Pose| {
        let textures = Textures::default();
        let (session, ids) = belt_session(frame);
        let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer());
        let mut w = egui_kittest::Harness::builder()
            .with_size([1400.0, 900.0])
            .with_pixels_per_point(1.0)
            .with_step_dt(1.0 / 60.0)
            .renderer(textures.clone())
            .build_eframe(|_| {
                app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline())
            });
        w.rest();
        run_command(&mut w, "view.zoom", json!({"percent": 150}));
        run_command(&mut w, "window.tab", json!({"tab": "Org Chart"}));
        (w, textures, ids.group)
    };
    let (face_dir, file) = face_file("look");
    let (mut w, textures, group) = look(FRAME);
    with_menu_rows(&mut w, group);
    select(&mut w, &[]);
    w.rest();
    save_png(&dir.join("0-empty-position-no-frame.png"), paint(&w, &textures));
    click_at(&mut w, ON_FRAME.0, ON_FRAME.1);
    run_command(&mut w, "window.orgChartDo", json!({"op": "picture", "path": file.to_str().unwrap()}));
    w.rest();
    save_png(&dir.join("1-group-selected-with-picture.png"), paint(&w, &textures));
    pause(&mut w);
    click_at(&mut w, ON_FRAME.0, ON_FRAME.1);
    save_png(&dir.join("2-frame-member-selected.png"), paint(&w, &textures));
    key(&mut w, Key::Escape, Modifiers::NONE);
    select(&mut w, &[group]);
    w.rest();
    right_click(&mut w, ON_FRAME);
    save_png(&dir.join("3-right-click-menu-of-the-position.png"), paint(&w, &textures));
    let (mut w, textures, group) = look((0.35, 0.4, 0.0, 0.0));
    select(&mut w, &[group]);
    w.rest();
    run_command(&mut w, "window.orgChartDo", json!({"op": "picture", "path": file.to_str().unwrap()}));
    w.rest();
    save_png(&dir.join("4-status-bar-picture-on-a-frame-of-no-size.png"), paint(&w, &textures));
    let _ = std::fs::remove_dir_all(&face_dir);
}

/// Owner ruling Q48 (a), 2026-12-07: a position's name opens for typing in every family. With the `name` member of a dropped Position selected,
/// F2 and typing open its text box on the member, and the name keeps its field; the position's own words, the title, open too.
#[test]
fn the_selected_name_member_opens_its_text_editor_and_keeps_the_name_field() {
    let mut w = edit_window([1400.0, 900.0]);
    let group = id_of(&drop_at(&mut w, "orgchart.position", 4.0, 5.0));
    let name = {
        let doc = w.state().session().document().unwrap();
        let at = doc.find_shape(Owner::Page(1), group).unwrap();
        diacraft_engine::draw::relayout::org_group::parts(doc, &at).name().expect("the name member").id
    };
    let editing = |w: &Window| w.state().window_state()["editingText"].as_bool().unwrap();
    let field_kept = |w: &Window| shape_of(w, name).text.as_ref().is_some_and(|t| t.parts.iter().any(|p| matches!(p, TextPart::Fld { .. })));
    select(&mut w, &[name]);
    w.rest();
    // F2.
    key(&mut w, Key::F2, Modifiers::NONE);
    assert!(editing(&w), "F2 opens the name member's text box");
    assert_eq!(w.state().edited_text_shape(), Some(name), "the box is the name member's own words");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(!editing(&w));
    assert!(field_kept(&w), "the name keeps its field");
    // Typing.
    type_text(&mut w, "R");
    assert!(editing(&w), "typing opens the name member's box");
    assert_eq!(w.state().edited_text_shape(), Some(name));
    key(&mut w, Key::Escape, Modifiers::NONE);
    // The position selected: F2 opens its own words, the title.
    select(&mut w, &[group]);
    w.rest();
    key(&mut w, Key::F2, Modifiers::NONE);
    assert!(editing(&w), "F2 on the position opens the title");
    assert_eq!(w.state().edited_text_shape(), Some(group), "the box is the group's own words");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(w.state().ui_panics(), 0);
}

/// The page point (inches) of the card whose `name` member shows `name`.
fn card_named(w: &Window, name: &str) -> (f64, f64) {
    let doc = w.state().session().document().unwrap();
    let page = doc.page(1).unwrap();
    for shape in page.shapes.iter().filter(|s| s.kind == ShapeType::Group) {
        let at = doc.find_shape(Owner::Page(1), shape.id).unwrap();
        let parts = diacraft_engine::draw::relayout::org_group::parts(doc, &at);
        let Some(member) = parts.name() else { continue };
        let shown: String =
            diacraft_engine::draw::text_view(doc, 1, member.id).map(|v| v.fields.into_iter().map(|f| f.text).collect()).unwrap_or_default();
        if shown == name {
            let n = |c: &str| shape.sheet.cell(c).and_then(|c| c.value.as_ref()).and_then(Value::number).unwrap();
            return (n("PinX"), n("PinY"));
        }
    }
    panic!("no card shows {name}");
}

/// Pictures of the Organization Chart Wizard's cards as the window draws them, written to the folder `ORG_CARDS_DUMP` names, for a person to look at:
/// in six families, the page fitted to the window and two cards at 300%, one with a title of two lines. Not a test of anything.
#[test]
#[ignore = "writes pictures of the wizard's cards to ORG_CARDS_DUMP, for a person to look at"]
fn a_look_at_the_wizards_cards() {
    use crate::stencils::{Textures, paint, save_png};
    use crate::support::{TempDir, fast_window_with};
    let out = std::path::PathBuf::from(std::env::var_os("ORG_CARDS_DUMP").expect("ORG_CARDS_DUMP names the folder to write to"));
    let dir = TempDir::new("org-cards-look");
    let csv = dir.file("staff.csv");
    let people = "ID,Manager,Name,Title\n1,,Rita Moreau,Director\n2,1,Bruno Alves,Head of Engineering\n3,1,Carla Nunes,Head of Design\n4,2,Eva Costa,Engineer\n5,3,Hugo Teixeira,Account Manager\n";
    std::fs::write(&csv, people).unwrap();
    let settle = |w: &mut Window| {
        w.rest();
        w.advance(diacraft_ui_egui::canvas::picture::REST_AFTER + std::time::Duration::from_millis(1));
        w.rest();
    };
    for family in ["outline", "shaded", "tab", "underline", "stack", "split"] {
        let mut session = diacraft_engine::Session::new();
        let mapping = json!({"identifier": 0, "reports_to": 1, "name": 2, "title": 3});
        session
            .execute(
                "file.new",
                &json!({"template": "organization_chart_wizard", "units": "us", "wizard": {"input": {"path": csv, "mapping": mapping}}}),
            )
            .unwrap();
        session.execute("orgchart.change_family", &json!({"family": family, "page": 1})).unwrap();
        let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer());
        let textures = Textures::default();
        let mut w = fast_window_with(app, [1440., 900.], textures.clone());
        settle(&mut w);
        run_command(&mut w, "view.fitPage", json!({}));
        settle(&mut w);
        save_png(&out.join(format!("{family}-page.png")), paint(&w, &textures));
        for (tag, who) in [("bruno", "Bruno Alves"), ("hugo", "Hugo Teixeira")] {
            run_command(&mut w, "view.fitPage", json!({}));
            settle(&mut w);
            let (x, y) = card_named(&w, who);
            let p = at(&w, x, y);
            run_command(&mut w, "view.zoom", json!({"percent": 300, "x": p.x, "y": p.y}));
            settle(&mut w);
            save_png(&out.join(format!("{family}-{tag}.png")), paint(&w, &textures));
        }
        assert_eq!(w.state().ui_panics(), 0);
    }
}
